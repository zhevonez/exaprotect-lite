use std::sync::Arc;

use exa_core::prelude::*;
use pumpkin_plugin_api::Server;
use pumpkin_plugin_api::command::{
    ArgumentType, Command, CommandError, CommandNode, CommandSender, CommandSuggestion,
    CommandSuggestions, ConsumedArgs, StringType, SuggestionRequest,
};
use pumpkin_plugin_api::commands::{CommandHandler, CommandSuggestionHandler};
use pumpkin_plugin_api::common::BlockPos;

use crate::actions::ProtectAction;
use crate::state::ProtectState;

/// Собирает корневую команду `/exaprotect` (алиас `/ep`) со всеми подкомандами.
#[must_use]
pub fn build_root_command(state: Arc<ProtectState>) -> Command {
    let kit = &state.app.kit;
    let help_entries = vec![
        HelpEntry::new("/ep inspect [x y z]", "Toggle inspector or inspect coords")
            .desc_key("help.inspect")
            .perm("inspect"),
        HelpEntry::new("/ep lookup <u: r: t: a: b:>", "Search block/container history")
            .desc_key("help.lookup")
            .perm("lookup"),
        HelpEntry::new("/ep near [radius]", "Quick lookup of nearby changes")
            .desc_key("help.near")
            .perm("lookup"),
        HelpEntry::new("/ep page <number>", "Switch page of last results")
            .desc_key("help.page")
            .perm("use"),
        HelpEntry::new("/ep tp <x> <y> <z>", "Teleport to entry coordinates")
            .desc_key("help.tp")
            .perm("lookup"),
        HelpEntry::new("/ep status", "Show journal storage statistics")
            .desc_key("help.status")
            .perm("admin"),
        HelpEntry::new("/ep flush", "Force-flush buffer to disk")
            .desc_key("help.flush")
            .perm("admin"),
        HelpEntry::new("/ep purge <duration>", "Delete records older than duration")
            .desc_key("help.purge")
            .perm("admin"),
        HelpEntry::new("/ep reload", "Reload config and locales")
            .desc_key("help.reload")
            .perm("admin"),
        HelpEntry::new("/ep lang [auto|locale]", "Change personal display language")
            .desc_key("help.lang"),
        HelpEntry::new("/ep about", "Plugin information").desc_key("help.about"),
    ];

    let single_word = ArgumentType::String(StringType::SingleWord);

    let inspect_node = |literal: &str| {
        CommandNode::literal(literal)
            .execute(kit.player_cmd(
                Arc::clone(&state),
                Some("inspect"),
                |st, player, _server, _args| async move {
                    let enabled = st.toggle_inspector(&player);
                    let key = if enabled {
                        "inspect.enabled"
                    } else {
                        "inspect.disabled"
                    };
                    st.send_player_msg(&player, key, &[]);
                    Ok(1)
                },
            ))
            .then(
                CommandNode::argument("x", &single_word).then(
                    CommandNode::argument("y", &single_word).then(
                        CommandNode::argument("z", &single_word).execute(kit.player_cmd(
                            Arc::clone(&state),
                            Some("inspect"),
                            |st, player, _server, args| async move {
                                let Some(pos) = parse_xyz_args(&args) else {
                                    st.send_player_msg(&player, "inspect.invalid_coords", &[]);
                                    return Ok(0);
                                };
                                let world = player.get_world().get_name();
                                st.inspect_block(&player, &world, pos);
                                Ok(1)
                            },
                        )),
                    ),
                ),
            )
    };

    let lookup_node = |literal: &str| {
        // 5 вложенных SingleWord-токенов (u:, r:, t:, a:, b:) дают нативный per-token tab-complete
        // в Brigadier без зависимости от greedy-вариантов StringType.
        let f5 = CommandNode::argument("f5", &single_word)
            .suggest(LookupSuggest(Arc::clone(&state)))
            .execute(LookupCmd(Arc::clone(&state)));
        let f4 = CommandNode::argument("f4", &single_word)
            .suggest(LookupSuggest(Arc::clone(&state)))
            .execute(LookupCmd(Arc::clone(&state)))
            .then(f5);
        let f3 = CommandNode::argument("f3", &single_word)
            .suggest(LookupSuggest(Arc::clone(&state)))
            .execute(LookupCmd(Arc::clone(&state)))
            .then(f4);
        let f2 = CommandNode::argument("f2", &single_word)
            .suggest(LookupSuggest(Arc::clone(&state)))
            .execute(LookupCmd(Arc::clone(&state)))
            .then(f3);
        let f1 = CommandNode::argument("f1", &single_word)
            .suggest(LookupSuggest(Arc::clone(&state)))
            .execute(LookupCmd(Arc::clone(&state)))
            .then(f2);

        CommandNode::literal(literal)
            .execute(kit.player_cmd(
                Arc::clone(&state),
                Some("lookup"),
                |st, player, _server, _args| async move {
                    st.send_player_msg(&player, "lookup.usage", &[]);
                    Ok(0)
                },
            ))
            .then(f1)
    };

    let near_node = |literal: &str| {
        CommandNode::literal(literal)
            .execute(NearCmd {
                state: Arc::clone(&state),
                has_arg: false,
            })
            .then(
                CommandNode::argument("radius", &single_word).execute(NearCmd {
                    state: Arc::clone(&state),
                    has_arg: true,
                }),
            )
    };

    let page_node = |literal: &str| {
        CommandNode::literal(literal).then(
            CommandNode::argument("page", &single_word).execute(kit.player_cmd(
                Arc::clone(&state),
                Some("use"),
                |st, player, _server, args| async move {
                    let raw = get_arg_str(&args, "page").unwrap_or_default();
                    let Ok(page) = raw.trim().parse::<usize>() else {
                        st.send_player_msg(&player, "page.invalid", &[("value", &raw)]);
                        return Ok(0);
                    };
                    if page == 0 {
                        st.send_player_msg(&player, "page.invalid", &[("value", &raw)]);
                        return Ok(0);
                    }
                    if !st.send_cached_page(&player, page) {
                        st.send_player_msg(&player, "page.none", &[]);
                        return Ok(0);
                    }
                    Ok(1)
                },
            )),
        )
    };

    let tp_node = CommandNode::literal("tp").then(
        CommandNode::argument("x", &single_word).then(
            CommandNode::argument("y", &single_word).then(
                CommandNode::argument("z", &single_word).execute(kit.player_cmd(
                    Arc::clone(&state),
                    Some("lookup"),
                    |st, player, _server, args| async move {
                        let Some(pos) = parse_xyz_args(&args) else {
                            st.send_player_msg(&player, "tp.invalid_coords", &[]);
                            return Ok(0);
                        };
                        let world = player.get_world();
                        let yaw = player.get_yaw();
                        let pitch = player.get_pitch();
                        player
                            .teleport(
                                (
                                    f64::from(pos.x) + 0.5,
                                    f64::from(pos.y) + 1.0,
                                    f64::from(pos.z) + 0.5,
                                ),
                                Some(yaw),
                                Some(pitch),
                                world,
                            )
                            .await;
                        let x_s = pos.x.to_string();
                        let y_s = pos.y.to_string();
                        let z_s = pos.z.to_string();
                        st.send_player_msg(
                            &player,
                            "tp.done",
                            &[("x", &x_s), ("y", &y_s), ("z", &z_s)],
                        );
                        Ok(1)
                    },
                )),
            ),
        ),
    );

    let status_node = CommandNode::literal("status").execute(StatusCmd(Arc::clone(&state)));
    let flush_node = CommandNode::literal("flush").execute(FlushCmd(Arc::clone(&state)));

    let purge_node = CommandNode::literal("purge").then(
        CommandNode::argument("duration", &single_word)
            .suggest(PurgeSuggest)
            .execute(PurgeCmd(Arc::clone(&state))),
    );

    Command::new(
        &["exaprotect".into(), "ep".into()],
        "ExaProtect Lite — block & container history inspector",
    )
    .then(kit.about_node("about"))
    .then(kit.help_node("help", help_entries))
    .then(kit.reload_node("reload", "admin"))
    .then(kit.lang_node("lang", None))
    .then(inspect_node("inspect"))
    .then(inspect_node("i"))
    .then(lookup_node("lookup"))
    .then(lookup_node("l"))
    .then(near_node("near"))
    .then(near_node("n"))
    .then(page_node("page"))
    .then(page_node("p"))
    .then(tp_node)
    .then(status_node)
    .then(flush_node)
    .then(purge_node)
}

fn parse_xyz_args(args: &ConsumedArgs) -> Option<BlockPos> {
    let x = get_arg_str(args, "x")?.trim().parse::<i32>().ok()?;
    let y = get_arg_str(args, "y")?.trim().parse::<i32>().ok()?;
    let z = get_arg_str(args, "z")?.trim().parse::<i32>().ok()?;
    Some(BlockPos { x, y, z })
}

// ============================================================================
// /ep near [radius]
// ============================================================================

struct NearCmd {
    state: Arc<ProtectState>,
    has_arg: bool,
}

impl CommandHandler for NearCmd {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_perm(&sender, self.state.app.perms, "lookup").await?;
        let prefix = self.state.app.prefix();
        let player = require_player(&sender, "&cOnly players can use this command.", Some(&prefix))?;

        let (max_radius, default_near, max_results, max_regions, max_scan_bytes) =
            self.state.app.config.read(|c| {
                (
                    c.max_lookup_radius.max(1),
                    c.default_near_radius.max(1),
                    c.max_query_results.clamp(1, 500),
                    c.max_scan_regions.max(1),
                    c.max_scan_bytes_mb.max(1).saturating_mul(1024 * 1024),
                )
            });

        let radius = if self.has_arg {
            let raw = get_arg_str(&args, "radius").unwrap_or_default();
            let Ok(parsed) = raw.trim().parse::<i32>() else {
                let max_s = max_radius.to_string();
                self.state.send_player_msg(
                    &player,
                    "lookup.invalid_radius",
                    &[("value", &raw), ("max", &max_s)],
                );
                return Ok(0);
            };
            if parsed <= 0 {
                let max_s = max_radius.to_string();
                self.state.send_player_msg(
                    &player,
                    "lookup.invalid_radius",
                    &[("value", &raw), ("max", &max_s)],
                );
                return Ok(0);
            }
            if parsed > max_radius {
                let max_s = max_radius.to_string();
                self.state
                    .send_player_msg(&player, "lookup.radius_clamped", &[("max", &max_s)]);
                max_radius
            } else {
                parsed
            }
        } else {
            default_near.min(max_radius)
        };

        let (px, py, pz) = player.get_position();
        let world = player.get_world().get_name();
        let mut query = RadiusQuery::new(
            px.floor() as i32,
            py.floor() as i32,
            pz.floor() as i32,
            Some(radius),
            max_results,
        );
        query.max_regions = Some(max_regions);
        query.max_scan_bytes = Some(max_scan_bytes);

        let summary = format!("r:{radius}");
        run_radius_query(&self.state, &player, &world, &query, &summary)
    }
}

// ============================================================================
// /ep lookup <query>
// ============================================================================

struct LookupCmd(Arc<ProtectState>);

impl CommandHandler for LookupCmd {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_perm(&sender, self.0.app.perms, "lookup").await?;
        let prefix = self.0.app.prefix();
        let player = require_player(&sender, "&cOnly players can use this command.", Some(&prefix))?;

        let tokens: Vec<String> = ["f1", "f2", "f3", "f4", "f5"]
            .into_iter()
            .filter_map(|key| get_arg_str(&args, key))
            .filter(|s| !s.trim().is_empty())
            .collect();
        if tokens.is_empty() {
            self.0.send_player_msg(&player, "lookup.usage", &[]);
            return Ok(0);
        }

        let (max_radius, default_radius, max_results, max_regions, max_scan_bytes) =
            self.0.app.config.read(|c| {
                (
                    c.max_lookup_radius.max(1),
                    c.default_lookup_radius.max(1),
                    c.max_query_results.clamp(1, 500),
                    c.max_scan_regions.max(1),
                    c.max_scan_bytes_mb.max(1).saturating_mul(1024 * 1024),
                )
            });
        let is_admin = self.0.app.perms.has(&player, "admin").await;

        let now = unix_timestamp_secs();
        let (px, py, pz) = player.get_position();
        let cx = px.floor() as i32;
        let cy = py.floor() as i32;
        let cz = pz.floor() as i32;
        let world = player.get_world().get_name();

        let mut radius: Option<i32> = Some(default_radius.min(max_radius));
        let mut radius_set = false;
        let mut since_secs: u64 = 0;
        let mut actor_id: Option<u32> = None;
        let mut target_ids: Vec<u32> = Vec::new();
        let mut action_mask: u64 = 0;
        let mut summary_parts: Vec<String> = Vec::new();

        for token in &tokens {
            let token = token.as_str();
            let Some((key, val)) = token.split_once(':') else {
                self.0
                    .send_player_msg(&player, "lookup.invalid_token", &[("token", token)]);
                return Ok(0);
            };
            if val.is_empty() {
                self.0
                    .send_player_msg(&player, "lookup.invalid_token", &[("token", token)]);
                return Ok(0);
            }

            match key.to_ascii_lowercase().as_str() {
                "u" | "user" | "p" | "player" => {
                    if val.starts_with('#') {
                        let Some(id) = self.0.journal.lookup_system_id(val) else {
                            self.0.send_player_msg(
                                &player,
                                "lookup.unknown_player",
                                &[("player", val)],
                            );
                            return Ok(0);
                        };
                        actor_id = Some(id);
                        summary_parts.push(format!("u:{val}"));
                    } else {
                        let Some((uuid, display)) =
                            self.0.name_cache.resolve_online_or_cached(&server, val)
                        else {
                            self.0.send_player_msg(
                                &player,
                                "lookup.unknown_player",
                                &[("player", val)],
                            );
                            return Ok(0);
                        };
                        let Some(id) = self.0.journal.lookup_player_id(uuid) else {
                            self.0.send_player_msg(
                                &player,
                                "lookup.unknown_player",
                                &[("player", &display)],
                            );
                            return Ok(0);
                        };
                        actor_id = Some(id);
                        summary_parts.push(format!("u:{display}"));
                    }
                }
                "r" | "radius" => {
                    radius_set = true;
                    if val.eq_ignore_ascii_case("global") || val == "*" {
                        if !is_admin {
                            self.0
                                .send_player_msg(&player, "lookup.radius_global_denied", &[]);
                            return Ok(0);
                        }
                        radius = None;
                        summary_parts.push("r:global".to_owned());
                    } else {
                        let Ok(parsed) = val.parse::<i32>() else {
                            let max_s = max_radius.to_string();
                            self.0.send_player_msg(
                                &player,
                                "lookup.invalid_radius",
                                &[("value", val), ("max", &max_s)],
                            );
                            return Ok(0);
                        };
                        if parsed <= 0 {
                            let max_s = max_radius.to_string();
                            self.0.send_player_msg(
                                &player,
                                "lookup.invalid_radius",
                                &[("value", val), ("max", &max_s)],
                            );
                            return Ok(0);
                        }
                        let effective = if parsed > max_radius {
                            let max_s = max_radius.to_string();
                            self.0.send_player_msg(
                                &player,
                                "lookup.radius_clamped",
                                &[("max", &max_s)],
                            );
                            max_radius
                        } else {
                            parsed
                        };
                        radius = Some(effective);
                        summary_parts.push(format!("r:{effective}"));
                    }
                }
                "t" | "time" => {
                    let Some(dur) = parse_duration(val) else {
                        self.0
                            .send_player_msg(&player, "lookup.invalid_time", &[("value", val)]);
                        return Ok(0);
                    };
                    since_secs = now.saturating_sub(dur.as_secs());
                    summary_parts.push(format!("t:{val}"));
                }
                "a" | "action" => {
                    let Some(bits) = ProtectAction::parse_filter_mask(val) else {
                        self.0
                            .send_player_msg(&player, "lookup.invalid_action", &[("value", val)]);
                        return Ok(0);
                    };
                    action_mask |= bits;
                    summary_parts.push(format!("a:{val}"));
                }
                "b" | "block" | "include" => {
                    let mut matched_any = false;
                    for part in val.split(',') {
                        let p = part.trim();
                        if p.is_empty() {
                            continue;
                        }
                        let ids = self.0.journal.lookup_symbol_ids_matching(p);
                        if !ids.is_empty() {
                            matched_any = true;
                            for id in ids {
                                if !target_ids.contains(&id) {
                                    target_ids.push(id);
                                }
                            }
                        }
                    }
                    if !matched_any {
                        self.0
                            .send_player_msg(&player, "lookup.unknown_block", &[("block", val)]);
                        return Ok(0);
                    }
                    summary_parts.push(format!("b:{val}"));
                }
                _ => {
                    self.0
                        .send_player_msg(&player, "lookup.invalid_token", &[("token", token)]);
                    return Ok(0);
                }
            }
        }

        if !radius_set
            && let Some(r) = radius
        {
            summary_parts.push(format!("r:{r}"));
        }

        let summary = summary_parts.join(" ");
        let query = RadiusQuery {
            cx,
            cy,
            cz,
            radius,
            since_secs,
            actor_id,
            target_ids,
            action_mask: if action_mask == 0 {
                u64::MAX
            } else {
                action_mask
            },
            max_regions: Some(max_regions),
            max_scan_bytes: Some(max_scan_bytes),
            skip: 0,
            limit: max_results,
        };

        run_radius_query(&self.0, &player, &world, &query, &summary)
    }
}

fn run_radius_query(
    state: &ProtectState,
    player: &pumpkin_plugin_api::player::Player,
    world: &str,
    query: &RadiusQuery,
    summary: &str,
) -> Result<i32, CommandError> {
    let report = match state.journal.query_radius_report(world, query) {
        Ok(r) => r,
        Err(err) => {
            let err_str = err.to_string();
            state.send_player_msg(player, "lookup.failed", &[("error", &err_str)]);
            return Ok(0);
        }
    };

    if report.scan_limit_hit {
        let reg_s = report.regions_scanned.to_string();
        let bytes_s = format_bytes(report.bytes_scanned);
        state.send_player_msg(
            player,
            "lookup.scan_limited",
            &[("regions", &reg_s), ("bytes", &bytes_s)],
        );
    }

    if report.records.is_empty() {
        state.send_player_msg(player, "lookup.empty", &[("summary", summary)]);
        return Ok(1);
    }

    let locale = state.player_locale(player);
    let header = state
        .app
        .i18n
        .tr(&locale, "lookup.header", &[("summary", summary)]);
    state.send_paged_records_to_player(player, header, report.records, true, 1);
    Ok(1)
}

struct LookupSuggest(Arc<ProtectState>);

impl CommandSuggestionHandler for LookupSuggest {
    async fn suggest(
        &self,
        _sender: CommandSender,
        server: Server,
        request: SuggestionRequest,
    ) -> CommandSuggestions {
        let raw = request.remaining;
        let lower = raw.trim().to_ascii_lowercase();
        let mut candidates: Vec<String> = Vec::new();

        if let Some(user_prefix) = lower.strip_prefix("u:") {
            for p in server.get_all_players() {
                let name = p.get_name();
                if name.to_ascii_lowercase().starts_with(user_prefix) {
                    candidates.push(format!("u:{name}"));
                }
            }
            for cached in self.0.name_cache.suggest_names(user_prefix, 15) {
                let entry = format!("u:{cached}");
                if !candidates.iter().any(|c| c.eq_ignore_ascii_case(&entry)) {
                    candidates.push(entry);
                }
            }
            for sys in ["#explosion", "#fire", "#hopper", "#world"] {
                if sys.starts_with(user_prefix) {
                    candidates.push(format!("u:{sys}"));
                }
            }
        } else if let Some(act_prefix) = lower.strip_prefix("a:") {
            for act in [
                "break",
                "place",
                "open",
                "container",
                "interact",
                "explosion",
                "burn",
                "bucket",
                "hopper",
                "sign",
                "lectern",
                "armor",
                "block",
            ] {
                if act.starts_with(act_prefix) {
                    candidates.push(format!("a:{act}"));
                }
            }
        } else if let Some(blk_prefix) = lower.strip_prefix("b:") {
            for blk in [
                "chest",
                "barrel",
                "diamond_ore",
                "deepslate_diamond_ore",
                "ancient_debris",
                "tnt",
                "lava_bucket",
                "hopper",
                "*_door",
                "*_shulker_box",
            ] {
                if blk.starts_with(blk_prefix) {
                    candidates.push(format!("b:{blk}"));
                }
            }
        } else if let Some(rad_prefix) = lower.strip_prefix("r:") {
            for r in ["5", "10", "20", "30", "global"] {
                if r.starts_with(rad_prefix) {
                    candidates.push(format!("r:{r}"));
                }
            }
        } else if let Some(time_prefix) = lower.strip_prefix("t:") {
            for t in ["15m", "1h", "6h", "24h", "7d", "30d"] {
                if t.starts_with(time_prefix) {
                    candidates.push(format!("t:{t}"));
                }
            }
        } else {
            for base in [
                "u:",
                "r:10",
                "t:1h",
                "b:chest",
                "a:break",
                "a:place",
                "a:container",
                "a:bucket",
                "a:explosion",
            ] {
                if base.starts_with(&lower) {
                    candidates.push(base.to_owned());
                }
            }
        }

        let values = candidates
            .into_iter()
            .take(20)
            .map(|value| CommandSuggestion {
                value,
                tooltip: None,
            })
            .collect();

        CommandSuggestions {
            start: request.start,
            length: raw.len() as u32,
            values,
        }
    }
}

// ============================================================================
// /ep status & /ep flush
// ============================================================================

struct StatusCmd(Arc<ProtectState>);

impl CommandHandler for StatusCmd {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_perm(&sender, self.0.app.perms, "admin").await?;

        let stats = match self.0.journal.stats() {
            Ok(s) => s,
            Err(err) => {
                let err_str = err.to_string();
                self.0
                    .send_sender_msg(&sender, "status.failed", &[("error", &err_str)]);
                return Ok(0);
            }
        };

        let (ticks, budget) = self
            .0
            .app
            .config
            .read(|c| (c.flush_period_ticks, c.flush_budget_per_tick));
        let records = format_compact(stats.total_disk_records);
        let regions = stats.region_files.to_string();
        let worlds = stats.worlds.to_string();
        let bytes = format_bytes(stats.total_disk_bytes);
        let buffered = stats.buffered_records.to_string();
        let ticks_s = ticks.to_string();
        let budget_s = budget.to_string();
        let actors = stats.interned_actors.to_string();
        let symbols = stats.interned_symbols.to_string();
        let inspectors = self.0.inspector_count().to_string();

        let header = self.0.tr_sender(&sender, "status.header", &[]);
        send_reply(&sender, legacy(&header));
        self.0.send_sender_msg(
            &sender,
            "status.storage",
            &[
                ("records", &records),
                ("regions", &regions),
                ("worlds", &worlds),
                ("bytes", &bytes),
            ],
        );
        self.0.send_sender_msg(
            &sender,
            "status.buffer",
            &[
                ("buffered", &buffered),
                ("ticks", &ticks_s),
                ("budget", &budget_s),
            ],
        );
        self.0.send_sender_msg(
            &sender,
            "status.tables",
            &[("actors", &actors), ("symbols", &symbols)],
        );
        self.0
            .send_sender_msg(&sender, "status.inspectors", &[("count", &inspectors)]);

        Ok(1)
    }
}

struct FlushCmd(Arc<ProtectState>);

impl CommandHandler for FlushCmd {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_perm(&sender, self.0.app.perms, "admin").await?;

        match self.0.journal.flush() {
            Ok(flushed) => {
                let count = flushed.to_string();
                self.0
                    .send_sender_msg(&sender, "flush.done", &[("count", &count)]);
                Ok(1)
            }
            Err(err) => {
                let err_str = err.to_string();
                self.0
                    .send_sender_msg(&sender, "flush.failed", &[("error", &err_str)]);
                Ok(0)
            }
        }
    }
}

// ============================================================================
// /ep purge <duration>
// ============================================================================

struct PurgeCmd(Arc<ProtectState>);

impl CommandHandler for PurgeCmd {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        require_perm(&sender, self.0.app.perms, "admin").await?;

        let raw = get_arg_str(&args, "duration").unwrap_or_default();
        let Some(dur) = parse_duration(&raw) else {
            self.0
                .send_sender_msg(&sender, "purge.invalid_duration", &[("value", &raw)]);
            return Ok(0);
        };
        if dur.as_secs() == 0 {
            self.0
                .send_sender_msg(&sender, "purge.invalid_duration", &[("value", &raw)]);
            return Ok(0);
        }

        let cutoff = unix_timestamp_secs().saturating_sub(dur.as_secs());
        let pruned = match self.0.journal.prune_older_than(cutoff) {
            Ok(p) => p,
            Err(err) => {
                let err_str = err.to_string();
                self.0
                    .send_sender_msg(&sender, "purge.failed", &[("error", &err_str)]);
                return Ok(0);
            }
        };

        let removed = pruned.removed_records.to_string();
        let kept = pruned.kept_records.to_string();
        let rewritten = pruned.files_rewritten.to_string();
        let deleted = pruned.files_removed.to_string();

        self.0.send_sender_msg(
            &sender,
            "purge.done",
            &[
                ("removed", &removed),
                ("kept", &kept),
                ("rewritten", &rewritten),
                ("deleted", &deleted),
            ],
        );
        Ok(1)
    }
}

struct PurgeSuggest;

impl CommandSuggestionHandler for PurgeSuggest {
    async fn suggest(
        &self,
        _sender: CommandSender,
        _server: Server,
        request: SuggestionRequest,
    ) -> CommandSuggestions {
        let prefix = request.remaining.trim().to_ascii_lowercase();
        let values = ["7d", "14d", "30d", "60d", "90d"]
            .into_iter()
            .filter(|v| v.starts_with(&prefix))
            .map(|v| CommandSuggestion {
                value: v.to_owned(),
                tooltip: None,
            })
            .collect();

        CommandSuggestions {
            start: request.start,
            length: request.remaining.len() as u32,
            values,
        }
    }
}
