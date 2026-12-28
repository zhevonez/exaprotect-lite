use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, PoisonError, RwLock, Weak};
use std::time::Duration;

use exa_core::prelude::*;
use pumpkin_plugin_api::command::CommandSender;
use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::{TextComponent, scheduler};

use crate::actions::{ProtectAction, format_block_label};
use crate::config::ProtectConfig;

#[derive(Debug, Clone)]
pub struct CachedPage {
    pub header: String,
    pub records: Vec<JournalRecord>,
    pub show_coords: bool,
}

type DedupKey = (u32, i32, i32, i32, u8);

/// Общее разделяемое состояние плагина ExaProtect Lite.
///
/// Все методы синхронны и держат блокировки минимальное время (никогда через `.await`).
pub struct ProtectState {
    pub app: Arc<ExaApp<ProtectConfig>>,
    pub journal: Arc<SpatialJournal>,
    pub name_cache: Arc<PlayerNameCache>,
    inspector_count: AtomicUsize,
    inspectors: RwLock<HashSet<ExaUuid>>,
    inspect_cooldowns: CooldownMap<ExaUuid>,
    event_dedup: CooldownMap<DedupKey>,
    last_pages: RwLock<HashMap<ExaUuid, CachedPage>>,
}

impl ProtectState {
    #[must_use]
    pub fn new(
        app: Arc<ExaApp<ProtectConfig>>,
        journal: Arc<SpatialJournal>,
        name_cache: Arc<PlayerNameCache>,
    ) -> Arc<Self> {
        Arc::new(Self {
            app,
            journal,
            name_cache,
            inspector_count: AtomicUsize::new(0),
            inspectors: RwLock::new(HashSet::new()),
            inspect_cooldowns: CooldownMap::new(),
            event_dedup: CooldownMap::new(),
            last_pages: RwLock::new(HashMap::new()),
        })
    }

    /// Запускает лёгкий тикер (раз в 1 сек), напоминающий активным инспекторам через Action Bar.
    /// Когда активных инспекторов 0, тикер мгновенно возвращается на первой инструкции.
    #[must_use]
    pub fn start_inspector_hud_task(self: &Arc<Self>) -> AutoSaveHandle {
        let weak: Weak<Self> = Arc::downgrade(self);
        let task_id = scheduler::schedule_repeating_task(20, 20, move |server| {
            let weak = weak.clone();
            async move {
                let Some(st) = weak.upgrade() else {
                    return;
                };
                if !st.has_any_inspector() {
                    return;
                }
                if !st.app.config.read(|c| c.show_inspector_actionbar) {
                    return;
                }
                let uuids: Vec<ExaUuid> = st
                    .inspectors
                    .read()
                    .unwrap_or_else(PoisonError::into_inner)
                    .iter()
                    .copied()
                    .collect();

                for uuid in uuids {
                    if let Some(player) = server.get_player_by_uuid(uuid.to_wit()) {
                        let txt = st.tr_player(&player, "inspect.actionbar", &[]);
                        player.send_system_message(legacy(&txt), true);
                    }
                }
            }
        });
        AutoSaveHandle::from_task_id(task_id)
    }

    /// Быстрая lock-free проверка наличия хотя бы одного активного инспектора на сервере.
    #[inline]
    #[must_use]
    pub fn has_any_inspector(&self) -> bool {
        self.inspector_count.load(Ordering::Relaxed) > 0
    }

    /// Количество игроков в режиме инспектора.
    #[must_use]
    pub fn inspector_count(&self) -> usize {
        self.inspector_count.load(Ordering::Relaxed)
    }

    /// Проверяет, включён ли режим инспектора у игрока.
    #[inline]
    #[must_use]
    pub fn is_inspecting(&self, uuid: ExaUuid) -> bool {
        if !self.has_any_inspector() {
            return false;
        }
        self.inspectors
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&uuid)
    }

    /// Переключает режим инспектора. Возвращает `true`, если режим стал включён.
    pub fn toggle_inspector(&self, player: &Player) -> bool {
        let uuid = ExaUuid::from_wit(player.get_id());
        let enabled = {
            let mut guard = self
                .inspectors
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            let now_on = if guard.remove(&uuid) {
                false
            } else {
                guard.insert(uuid);
                true
            };
            self.inspector_count.store(guard.len(), Ordering::Relaxed);
            now_on
        };

        if self.app.config.read(|c| c.show_inspector_actionbar) {
            if enabled {
                let txt = self.tr_player(player, "inspect.actionbar", &[]);
                player.send_system_message(legacy(&txt), true);
            } else {
                player.send_system_message(TextComponent::text(""), true);
            }
        }
        enabled
    }

    /// Анти-спам и дедупликация срабатываний инспектора (`MainHand` + `OffHand` в один тик).
    #[must_use]
    pub fn check_inspect_cooldown(&self, uuid: ExaUuid) -> bool {
        let ms = self.app.config.read(|c| c.inspect_cooldown_ms.max(50));
        self.inspect_cooldowns
            .check_and_set(uuid, Duration::from_millis(ms))
            .is_ok()
    }

    /// Дедупликация повторяющихся кликов/воронок `(actor, pos, action)` в окне `dedup_window_ms`.
    #[must_use]
    pub fn should_log_dedup(&self, actor_id: u32, x: i32, y: i32, z: i32, action: u8) -> bool {
        let window_ms = self.app.config.read(|c| c.dedup_window_ms);
        if window_ms == 0 {
            return true;
        }
        self.event_dedup
            .check_and_set((actor_id, x, y, z, action), Duration::from_millis(window_ms))
            .is_ok()
    }

    /// Гарантирует, что ник онлайн-игрока присутствует в `PlayerNameCache`
    /// (защищает от короткого UUID при hot-reload плагина без перезахода игрока).
    pub fn ensure_player_cached(&self, player: &Player) {
        let uuid = ExaUuid::from_wit(player.get_id());
        if self.name_cache.name_by_uuid(uuid).is_none() {
            let name = player.get_name();
            self.name_cache.record(uuid, &name);
        }
    }

    /// Очищает все временные данные игрока при выходе с сервера (без утечек памяти).
    pub fn clear_player(&self, uuid: ExaUuid) {
        {
            let mut guard = self
                .inspectors
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            if guard.remove(&uuid) {
                self.inspector_count.store(guard.len(), Ordering::Relaxed);
            }
        }
        self.inspect_cooldowns.clear(&uuid);
        self.last_pages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&uuid);
    }

    #[must_use]
    pub fn player_locale(&self, player: &Player) -> String {
        self.app.player_langs.resolve_for_player(player)
    }

    #[must_use]
    pub fn tr_player(&self, player: &Player, key: &str, args: &[(&str, &str)]) -> String {
        let loc = self.player_locale(player);
        self.app.i18n.tr(&loc, key, args)
    }

    #[must_use]
    pub fn tr_sender(&self, sender: &CommandSender, key: &str, args: &[(&str, &str)]) -> String {
        self.app
            .i18n
            .tr_sender(sender, Some(&self.app.player_langs), key, args)
    }

    pub fn send_player_msg(&self, player: &Player, key: &str, args: &[(&str, &str)]) {
        let body = self.tr_player(player, key, args);
        self.app.prefix().send(player, &body);
    }

    pub fn send_sender_msg(&self, sender: &CommandSender, key: &str, args: &[(&str, &str)]) {
        let body = self.tr_sender(sender, key, args);
        send_reply(sender, self.app.prefix().legacy(&body));
    }

    /// Разрешает `actor_id` в человекочитаемое имя (ник из кэша, короткий UUID или `#explosion`).
    #[must_use]
    pub fn resolve_actor_name(&self, actor_id: u32) -> String {
        match self.journal.resolve_actor(actor_id) {
            Some(JournalActor::Player(uuid)) => self.name_cache.name_by_uuid(uuid).unwrap_or_else(
                || {
                    let s = uuid.to_string();
                    s.chars().take(8).collect()
                },
            ),
            Some(JournalActor::System(name)) => name,
            None => "#unknown".to_owned(),
        }
    }

    /// Собирает богатый `TextComponent` для одной записи журнала:
    /// - hover-подсказка с точным UTC-временем, полным ID блока и координатами;
    /// - при `show_coords = true` кликабельные координаты `(x, y, z)` для `/tp <x> <y+1> <z>`.
    #[must_use]
    pub fn format_record_component(
        &self,
        locale: &str,
        rec: &JournalRecord,
        now_secs: u64,
        show_coords: bool,
    ) -> TextComponent {
        let time_label = if now_secs.saturating_sub(rec.ts_secs) == 0 {
            self.app.i18n.tr(locale, "entry.time_now", &[])
        } else {
            let diff = format_time_diff(rec.ts_secs, now_secs);
            self.app
                .i18n
                .tr(locale, "entry.time_ago", &[("time", &diff)])
        };

        let action = ProtectAction::from_u8(rec.action);
        let (badge, verb) = match action {
            Some(act) => (
                act.badge_legacy(),
                self.app.i18n.tr(locale, act.verb_i18n_key(), &[]),
            ),
            None => ("&7?", "?".to_owned()),
        };

        let actor = self.resolve_actor_name(rec.actor_id);
        let raw_target = self
            .journal
            .resolve_symbol(rec.target_id)
            .unwrap_or_else(|| "unknown".to_owned());
        let target = format_block_label(&raw_target);

        let qty_suffix = match action {
            Some(ProtectAction::HopperOut | ProtectAction::HopperIn) if rec.flags > 1 => {
                format!(" &7x{}", rec.flags)
            }
            _ => String::new(),
        };

        let utc = format_utc_datetime(rec.ts_secs);
        let x_s = rec.x.to_string();
        let y_s = rec.y.to_string();
        let z_s = rec.z.to_string();

        let hover_text = self.app.i18n.tr(
            locale,
            "hover.entry",
            &[
                ("utc", &utc),
                ("raw_target", &raw_target),
                ("x", &x_s),
                ("y", &y_s),
                ("z", &z_s),
            ],
        );

        let base = legacy(&format!(
            "&7{time_label} {badge} &f{actor} &7{verb} &b{target}{qty_suffix}"
        ))
        .hover_show_text(legacy(&hover_text));

        if show_coords {
            let tp_cmd = format!("/tp {} {} {}", rec.x, rec.y.saturating_add(1), rec.z);
            let tp_hover = self
                .app
                .i18n
                .tr(locale, "hover.tp", &[("x", &x_s), ("y", &y_s), ("z", &z_s)]);
            let coords_comp = clickable_command(
                &format!(" &8({}, {}, {})", rec.x, rec.y, rec.z),
                &tp_cmd,
                false,
                Some(&tp_hover),
            );
            base.add_child(coords_comp)
        } else {
            base
        }
    }

    /// Сохраняет результат запроса для `/ep page <n>` и отправляет нужную страницу игроку.
    pub fn send_paged_records_to_player(
        &self,
        player: &Player,
        header: String,
        records: Vec<JournalRecord>,
        show_coords: bool,
        page: usize,
    ) {
        let uuid = ExaUuid::from_wit(player.get_id());
        let cached = CachedPage {
            header,
            records,
            show_coords,
        };
        self.render_page_for_player(player, &cached, page);
        self.last_pages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(uuid, cached);
    }

    /// Отображает страницу `page` из последнего сохранённого результата игрока.
    #[must_use]
    pub fn send_cached_page(&self, player: &Player, page: usize) -> bool {
        let uuid = ExaUuid::from_wit(player.get_id());
        let cached = self
            .last_pages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&uuid)
            .cloned();
        let Some(cached) = cached else {
            return false;
        };
        self.render_page_for_player(player, &cached, page);
        true
    }

    fn render_page_for_player(&self, player: &Player, cached: &CachedPage, page: usize) {
        let locale = self.player_locale(player);
        let now = unix_timestamp_secs();
        let paginator = self.build_paginator(&locale);
        paginator.send_player_mapped(player, Some(&cached.header), &cached.records, page, |rec| {
            self.format_record_component(&locale, rec, now, cached.show_coords)
        });
    }

    fn build_paginator(&self, locale: &str) -> ChatPaginator {
        let per_page = self.app.config.read(|c| c.results_per_page.max(1));
        let theme = self.app.theme();

        let prev = self.app.i18n.tr(locale, "paginator.prev", &[]);
        let next = self.app.i18n.tr(locale, "paginator.next", &[]);
        let mid = self.app.i18n.tr(locale, "paginator.page", &[]);
        let prev_hover = self.app.i18n.tr(locale, "paginator.prev_hover", &[]);
        let next_hover = self.app.i18n.tr(locale, "paginator.next_hover", &[]);

        ChatPaginator::with_theme(per_page, "/ep page {page}", &theme)
            .labels(prev, mid, next)
            .hover_hints(Some(prev_hover), Some(next_hover))
    }

    /// Выполняет точечную инспекцию блока `(world, pos)` и выводит историю в чат игрока.
    pub fn inspect_block(&self, player: &Player, world: &str, pos: BlockPos) {
        let max_results = self.app.config.read(|c| c.max_query_results.clamp(1, 500));
        let x_str = pos.x.to_string();
        let y_str = pos.y.to_string();
        let z_str = pos.z.to_string();

        let records = match self
            .journal
            .query_block(world, pos.x, pos.y, pos.z, 0, max_results)
        {
            Ok(list) => list,
            Err(err) => {
                let err_str = err.to_string();
                self.send_player_msg(player, "lookup.failed", &[("error", &err_str)]);
                return;
            }
        };

        if records.is_empty() {
            self.send_player_msg(
                player,
                "inspect.empty",
                &[("x", &x_str), ("y", &y_str), ("z", &z_str)],
            );
            return;
        }

        let locale = self.player_locale(player);
        let header = self.app.i18n.tr(
            &locale,
            "inspect.header",
            &[("x", &x_str), ("y", &y_str), ("z", &z_str)],
        );
        self.send_paged_records_to_player(player, header, records, false, 1);
    }
}
