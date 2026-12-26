use std::sync::Arc;

use exa_core::prelude::*;
use pumpkin_plugin_api::events::{
    BlockBreakEvent, BlockBurnEvent, BlockDestroyEvent, BlockExplodeEvent, BlockPlaceEvent,
    EntityExplodeEvent, EventHandler, EventPriority, EventRef, HangingPlaceEvent,
    InventoryMoveItemEvent, InventoryOpenEvent, PlayerArmorStandManipulateEvent,
    PlayerBucketEmptyEvent, PlayerBucketFillEvent, PlayerInteractEvent, PlayerLeaveEvent,
    PlayerTakeLecternBookEvent, SignChangeEvent,
};
use pumpkin_plugin_api::host::event::InteractAction;
use pumpkin_plugin_api::{Context, Server};

use crate::actions::{ProtectAction, offset_by_face};
use crate::state::ProtectState;

/// Регистрирует все обработчики событий:
/// - `PlayerNameCache` (`PlayerJoinEvent`)
/// - Перехватчики режима инспектора (`EventPriority::Highest`, `blocking = true`)
/// - Пассивные логгеры событий мира (`EventPriority::Lowest`, `blocking = false`, O(1) без дискового I/O)
/// - Очистку сессии при выходе игрока (`PlayerLeaveEvent`)
pub fn register_all(context: &Context, state: Arc<ProtectState>) {
    state.name_cache.register_events(context);

    // --- 1. Перехватчики инспектора (Highest, blocking = true) ---
    context.register_event_handler::<PlayerInteractEvent, _>(
        InspectorInteractHandler(Arc::clone(&state)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<BlockBreakEvent, _>(
        InspectorBreakCancelHandler(Arc::clone(&state)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<BlockPlaceEvent, _>(
        InspectorPlaceCancelHandler(Arc::clone(&state)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<InventoryOpenEvent, _>(
        InspectorOpenCancelHandler(Arc::clone(&state)),
        EventPriority::Highest,
        true,
    );

    // --- 2. Пассивные логгеры (Lowest, blocking = false) ---
    context.register_event_handler::<BlockPlaceEvent, _>(
        LogBlockPlaceHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<BlockBreakEvent, _>(
        LogBlockBreakHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<BlockBurnEvent, _>(
        LogBlockBurnHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<BlockDestroyEvent, _>(
        LogBlockDestroyHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<InventoryOpenEvent, _>(
        LogInventoryOpenHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<PlayerInteractEvent, _>(
        LogPlayerInteractHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<EntityExplodeEvent, _>(
        LogEntityExplodeHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<BlockExplodeEvent, _>(
        LogBlockExplodeHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<PlayerBucketEmptyEvent, _>(
        LogBucketEmptyHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<PlayerBucketFillEvent, _>(
        LogBucketFillHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<InventoryMoveItemEvent, _>(
        LogInventoryMoveItemHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<SignChangeEvent, _>(
        LogSignChangeHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<PlayerTakeLecternBookEvent, _>(
        LogLecternTakeHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<PlayerArmorStandManipulateEvent, _>(
        LogArmorStandHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );
    context.register_event_handler::<HangingPlaceEvent, _>(
        LogHangingPlaceHandler(Arc::clone(&state)),
        EventPriority::Lowest,
        false,
    );

    // --- 3. Очистка памяти при выходе игрока ---
    context.register_event_handler::<PlayerLeaveEvent, _>(
        LeaveCleanupHandler(state),
        EventPriority::Lowest,
        false,
    );
}

// ============================================================================
// Перехватчики режима инспектора
// ============================================================================

struct InspectorInteractHandler(Arc<ProtectState>);

impl EventHandler<PlayerInteractEvent> for InspectorInteractHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEvent>) {
        if !self.0.has_any_inspector() {
            return;
        }
        let Ok(mut ev) = event.get() else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if !self.0.is_inspecting(uuid) {
            return;
        }

        let target_pos = match ev.action {
            InteractAction::LeftClickBlock => ev.clicked_pos,
            InteractAction::RightClickBlock => {
                if let Some(pos) = ev.clicked_pos {
                    let inspect_self = ev.player.is_sneaking()
                        || self.0.app.config.read(|c| c.is_inspect_self_block(&ev.block));
                    if inspect_self {
                        Some(pos)
                    } else if let Some(face) = ev.clicked_face {
                        Some(offset_by_face(pos, face))
                    } else {
                        Some(pos)
                    }
                } else {
                    None
                }
            }
            InteractAction::LeftClickAir | InteractAction::RightClickAir => None,
        };

        let Some(pos) = target_pos else {
            return;
        };

        if self.0.check_inspect_cooldown(uuid) {
            let world = ev.player.get_world().get_name();
            self.0.inspect_block(&ev.player, &world, pos);
        }

        ev.cancelled = true;
        let _ = event.set(ev);
    }
}

struct InspectorBreakCancelHandler(Arc<ProtectState>);

impl EventHandler<BlockBreakEvent> for InspectorBreakCancelHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBreakEvent>) {
        if !self.0.has_any_inspector() {
            return;
        }
        let Ok(mut ev) = event.get() else {
            return;
        };
        let Some(ref player) = ev.player else {
            return;
        };
        let uuid = ExaUuid::from_wit(player.get_id());
        if !self.0.is_inspecting(uuid) {
            return;
        }

        if self.0.check_inspect_cooldown(uuid) {
            let world = ev.target_world.get_name();
            self.0.inspect_block(player, &world, ev.block_pos);
        }

        ev.cancelled = true;
        let _ = event.set(ev);
    }
}

struct InspectorPlaceCancelHandler(Arc<ProtectState>);

impl EventHandler<BlockPlaceEvent> for InspectorPlaceCancelHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockPlaceEvent>) {
        if !self.0.has_any_inspector() {
            return;
        }
        let Ok(mut ev) = event.get() else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if !self.0.is_inspecting(uuid) {
            return;
        }

        if self.0.check_inspect_cooldown(uuid) {
            let world = ev.player.get_world().get_name();
            self.0.inspect_block(&ev.player, &world, ev.block_pos);
        }

        ev.cancelled = true;
        let _ = event.set(ev);
    }
}

struct InspectorOpenCancelHandler(Arc<ProtectState>);

impl EventHandler<InventoryOpenEvent> for InspectorOpenCancelHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryOpenEvent>) {
        if !self.0.has_any_inspector() {
            return;
        }
        let Ok(mut ev) = event.get() else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if !self.0.is_inspecting(uuid) {
            return;
        }

        if let Some(pos) = ev.block_pos
            && self.0.check_inspect_cooldown(uuid)
        {
            let world = ev.target_world.get_name();
            self.0.inspect_block(&ev.player, &world, pos);
        }

        ev.cancelled = true;
        let _ = event.set(ev);
    }
}

// ============================================================================
// Пассивные логгеры событий мира (O(1) в память, без дискового I/O)
// ============================================================================

struct LogBlockPlaceHandler(Arc<ProtectState>);

impl EventHandler<BlockPlaceEvent> for LogBlockPlaceHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockPlaceEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.player.get_world().get_name();
        let allowed = self.0.app.config.read(|c| {
            c.log_block_place
                && !c.is_world_ignored(&world)
                && !c.is_block_ignored(&ev.block_placed)
        });
        if !allowed {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol(&ev.block_placed);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::Place.as_u8(),
            target_id,
        );
    }
}

struct LogBlockBreakHandler(Arc<ProtectState>);

impl EventHandler<BlockBreakEvent> for LogBlockBreakHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBreakEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self.0.app.config.read(|c| {
            c.log_block_break && !c.is_world_ignored(&world) && !c.is_block_ignored(&ev.block)
        });
        if !allowed {
            return;
        }

        let actor_id = if let Some(ref player) = ev.player {
            let uuid = ExaUuid::from_wit(player.get_id());
            if self.0.is_inspecting(uuid) {
                return;
            }
            self.0.ensure_player_cached(player);
            self.0.journal.intern_player(uuid)
        } else {
            self.0.journal.intern_system("#world")
        };

        let target_id = self.0.journal.intern_symbol(&ev.block);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::Break.as_u8(),
            target_id,
        );
    }
}

struct LogBlockBurnHandler(Arc<ProtectState>);

impl EventHandler<BlockBurnEvent> for LogBlockBurnHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBurnEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self.0.app.config.read(|c| {
            c.log_block_burn && !c.is_world_ignored(&world) && !c.is_block_ignored(&ev.block)
        });
        if !allowed {
            return;
        }

        let actor_id = self.0.journal.intern_system("#fire");
        let target_id = self.0.journal.intern_symbol(&ev.block);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::Burn.as_u8(),
            target_id,
        );
    }
}

struct LogBlockDestroyHandler(Arc<ProtectState>);

impl EventHandler<BlockDestroyEvent> for LogBlockDestroyHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockDestroyEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self.0.app.config.read(|c| {
            c.log_block_destroy && !c.is_world_ignored(&world) && !c.is_block_ignored(&ev.block)
        });
        if !allowed {
            return;
        }

        let actor_id = self.0.journal.intern_system("#world");
        let target_id = self.0.journal.intern_symbol(&ev.block);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::Destroy.as_u8(),
            target_id,
        );
    }
}

struct LogInventoryOpenHandler(Arc<ProtectState>);

impl EventHandler<InventoryOpenEvent> for LogInventoryOpenHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryOpenEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let Some(pos) = ev.block_pos else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_container_open && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let block = ev.target_world.get_block(pos);
        let target_name = if block.name.is_empty() {
            "container"
        } else {
            block.name.as_str()
        };
        if self.0.app.config.read(|c| c.is_block_ignored(target_name)) {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol(target_name);
        self.0.journal.record(
            &world,
            pos.x,
            pos.y,
            pos.z,
            actor_id,
            ProtectAction::Open.as_u8(),
            target_id,
        );
    }
}

struct LogPlayerInteractHandler(Arc<ProtectState>);

impl EventHandler<PlayerInteractEvent> for LogPlayerInteractHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled || ev.action != InteractAction::RightClickBlock {
            return;
        }
        let Some(pos) = ev.clicked_pos else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.player.get_world().get_name();
        let allowed = self.0.app.config.read(|c| {
            c.log_interactions
                && !c.is_world_ignored(&world)
                && !c.is_block_ignored(&ev.block)
                && c.is_interactive_block(&ev.block)
        });
        if !allowed {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let action = ProtectAction::Interact.as_u8();
        if !self.0.should_log_dedup(actor_id, pos.x, pos.y, pos.z, action) {
            return;
        }

        let target_id = self.0.journal.intern_symbol(&ev.block);
        self.0
            .journal
            .record(&world, pos.x, pos.y, pos.z, actor_id, action, target_id);
    }
}

struct LogEntityExplodeHandler(Arc<ProtectState>);

impl EventHandler<EntityExplodeEvent> for LogEntityExplodeHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityExplodeEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled || ev.affected_blocks.is_empty() {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_explosions && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let actor_id = self.0.journal.intern_system("#explosion");
        let now = unix_timestamp_secs();
        let mut batch = Vec::with_capacity(ev.affected_blocks.len());

        for pos in ev.affected_blocks {
            let blk = ev.target_world.get_block(pos);
            if blk.is_air || self.0.app.config.read(|c| c.is_block_ignored(&blk.name)) {
                continue;
            }
            let target_id = self.0.journal.intern_symbol(&blk.name);
            batch.push(JournalRecord {
                ts_secs: now,
                x: pos.x,
                y: pos.y,
                z: pos.z,
                actor_id,
                target_id,
                action: ProtectAction::Explode.as_u8(),
                flags: 0,
            });
        }

        if !batch.is_empty() {
            self.0.journal.record_batch(&world, batch);
        }
    }
}

struct LogBlockExplodeHandler(Arc<ProtectState>);

impl EventHandler<BlockExplodeEvent> for LogBlockExplodeHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockExplodeEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled || ev.affected_blocks.is_empty() {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_explosions && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let actor_id = self.0.journal.intern_system("#explosion");
        let now = unix_timestamp_secs();
        let mut batch = Vec::with_capacity(ev.affected_blocks.len());

        for pos in ev.affected_blocks {
            let blk = ev.target_world.get_block(pos);
            if blk.is_air || self.0.app.config.read(|c| c.is_block_ignored(&blk.name)) {
                continue;
            }
            let target_id = self.0.journal.intern_symbol(&blk.name);
            batch.push(JournalRecord {
                ts_secs: now,
                x: pos.x,
                y: pos.y,
                z: pos.z,
                actor_id,
                target_id,
                action: ProtectAction::Explode.as_u8(),
                flags: 0,
            });
        }

        if !batch.is_empty() {
            self.0.journal.record_batch(&world, batch);
        }
    }
}

struct LogBucketEmptyHandler(Arc<ProtectState>);

impl EventHandler<PlayerBucketEmptyEvent> for LogBucketEmptyHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerBucketEmptyEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_buckets && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol(&ev.bucket);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::BucketEmpty.as_u8(),
            target_id,
        );
    }
}

struct LogBucketFillHandler(Arc<ProtectState>);

impl EventHandler<PlayerBucketFillEvent> for LogBucketFillHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerBucketFillEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_buckets && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol(&ev.bucket);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::BucketFill.as_u8(),
            target_id,
        );
    }
}

struct LogInventoryMoveItemHandler(Arc<ProtectState>);

impl EventHandler<InventoryMoveItemEvent> for LogInventoryMoveItemHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryMoveItemEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_hopper_moves && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let actor_id = self.0.journal.intern_system("#hopper");
        let target_id = self.0.journal.intern_symbol(&ev.item_id);
        let amount = u8::try_from(ev.item_amount.min(255)).unwrap_or(255);

        let out_act = ProtectAction::HopperOut.as_u8();
        if self
            .0
            .should_log_dedup(actor_id, ev.source_pos.x, ev.source_pos.y, ev.source_pos.z, out_act)
        {
            self.0.journal.record_with_flags(
                &world,
                ev.source_pos.x,
                ev.source_pos.y,
                ev.source_pos.z,
                actor_id,
                out_act,
                target_id,
                amount,
            );
        }

        let in_act = ProtectAction::HopperIn.as_u8();
        if self
            .0
            .should_log_dedup(actor_id, ev.target_pos.x, ev.target_pos.y, ev.target_pos.z, in_act)
        {
            self.0.journal.record_with_flags(
                &world,
                ev.target_pos.x,
                ev.target_pos.y,
                ev.target_pos.z,
                actor_id,
                in_act,
                target_id,
                amount,
            );
        }
    }
}

struct LogSignChangeHandler(Arc<ProtectState>);

impl EventHandler<SignChangeEvent> for LogSignChangeHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, SignChangeEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_signs && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let joined: String = ev
            .lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" | ");
        let label = if joined.is_empty() {
            "sign (empty)".to_owned()
        } else {
            let truncated: String = joined.chars().take(64).collect();
            format!("sign: \"{truncated}\"")
        };

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol(&label);
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::SignEdit.as_u8(),
            target_id,
        );
    }
}

struct LogLecternTakeHandler(Arc<ProtectState>);

impl EventHandler<PlayerTakeLecternBookEvent> for LogLecternTakeHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerTakeLecternBookEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.player.get_world().get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_lectern_books && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let target_id = self.0.journal.intern_symbol("minecraft:lectern");
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::LecternTake.as_u8(),
            target_id,
        );
    }
}

struct LogArmorStandHandler(Arc<ProtectState>);

impl EventHandler<PlayerArmorStandManipulateEvent> for LogArmorStandHandler {
    async fn handle(
        &self,
        _server: Server,
        event: EventRef<'_, PlayerArmorStandManipulateEvent>,
    ) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        if self.0.is_inspecting(uuid) {
            return;
        }
        let world = ev.player.get_world().get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_armor_stands && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let (px, py, pz) = ev.player.get_position();
        let x = px.floor() as i32;
        let y = py.floor() as i32;
        let z = pz.floor() as i32;

        self.0.ensure_player_cached(&ev.player);
        let actor_id = self.0.journal.intern_player(uuid);
        let action = ProtectAction::ArmorStand.as_u8();
        if !self.0.should_log_dedup(actor_id, x, y, z, action) {
            return;
        }

        let target_id = self.0.journal.intern_symbol("minecraft:armor_stand");
        self.0
            .journal
            .record_with_flags(&world, x, y, z, actor_id, action, target_id, ev.slot);
    }
}

struct LogHangingPlaceHandler(Arc<ProtectState>);

impl EventHandler<HangingPlaceEvent> for LogHangingPlaceHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, HangingPlaceEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        if ev.cancelled {
            return;
        }
        let world = ev.target_world.get_name();
        let allowed = self
            .0
            .app
            .config
            .read(|c| c.log_hangings && !c.is_world_ignored(&world));
        if !allowed {
            return;
        }

        let actor_id = if let Some(ref player) = ev.player {
            let uuid = ExaUuid::from_wit(player.get_id());
            if self.0.is_inspecting(uuid) {
                return;
            }
            self.0.ensure_player_cached(player);
            self.0.journal.intern_player(uuid)
        } else {
            self.0.journal.intern_system("#world")
        };

        let target_id = self.0.journal.intern_symbol("hanging");
        self.0.journal.record(
            &world,
            ev.block_pos.x,
            ev.block_pos.y,
            ev.block_pos.z,
            actor_id,
            ProtectAction::Place.as_u8(),
            target_id,
        );
    }
}

// ============================================================================
// Очистка состояния при выходе игрока
// ============================================================================

struct LeaveCleanupHandler(Arc<ProtectState>);

impl EventHandler<PlayerLeaveEvent> for LeaveCleanupHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(ev) = event.get() else {
            return;
        };
        let uuid = ExaUuid::from_wit(ev.player.get_id());
        self.0.clear_player(uuid);
    }
}
