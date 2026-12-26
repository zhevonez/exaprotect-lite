#![forbid(unsafe_code)]

mod actions;
mod commands;
mod config;
mod events;
mod locales;
mod state;

use std::sync::{Arc, OnceLock};

use exa_core::prelude::*;
use pumpkin_plugin_api::permission::PermissionLevel;
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, register_plugin};

use crate::config::ProtectConfig;
use crate::state::ProtectState;

const META: ExaMeta = ExaMeta {
    name: "ExaProtect",
    version: env!("CARGO_PKG_VERSION"),
};

pub struct ExaProtectPlugin {
    state: OnceLock<Arc<ProtectState>>,
}

impl Plugin for ExaProtectPlugin {
    fn new() -> Self {
        Self {
            state: OnceLock::new(),
        }
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: META.name.into(),
            version: META.version.into(),
            authors: vec![
                "Exa Ecosystem".into(),
                "distrector".into(),
                "zhevonez".into(),
                "kaizu".into(),
            ],
            description: "High-performance block & container event logger, inspector, and lookup plugin (Lite)".into(),
            dependencies: Vec::new(),
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        let perms = PermRegistry::new(META.name);
        let app = ExaAppBuilder::<ProtectConfig>::new(META, |c| c.default_language.clone())
            .root_command("exaprotect")
            .info(
                "ExaProtect Lite — block/container logger, inspector & lookup",
                "Exa Ecosystem, distrector, zhevonez, kaizu",
            )
            .locales(&[("en_us", locales::EN_US), ("ru_ru", locales::RU_RU)])
            .prefix_from_config(|c| c.prefix.clone())
            .permissions([
                perms
                    .builder("use")
                    .description("Base access to /exaprotect help, about, lang, page")
                    .default_allow(),
                perms
                    .builder("inspect")
                    .description("Use block inspector mode (/ep inspect)")
                    .default_op(PermissionLevel::Two),
                perms
                    .builder("lookup")
                    .description("Search event history (/ep lookup)")
                    .default_op(PermissionLevel::Two),
                perms
                    .builder("admin")
                    .description("Admin commands (/ep status, purge, reload, r:global)")
                    .default_op(PermissionLevel::Three)
                    .child(META.name, "use", true)
                    .child(META.name, "inspect", true)
                    .child(META.name, "lookup", true),
            ])
            .init(&context)
            .map_err(|e| e.to_string())?;

        let (max_buffer, flush_period, flush_budget, retention_days) = app.config.read(|c| {
            (
                c.max_buffer_records,
                c.flush_period_ticks.max(1),
                c.flush_budget_per_tick.max(1),
                c.retention_days,
            )
        });

        let journal = SpatialJournal::open(Arc::clone(&app.fs), "journal", max_buffer);
        app.track_spatial_journal(&journal, Some(flush_period), flush_budget);

        if retention_days > 0 {
            let cutoff = unix_timestamp_secs().saturating_sub(retention_days.saturating_mul(86_400));
            match journal.prune_older_than(cutoff) {
                Ok(pruned) if pruned.removed_records > 0 => {
                    tracing::info!(
                        plugin = META.name,
                        removed = pruned.removed_records,
                        files_removed = pruned.files_removed,
                        retention_days,
                        "startup retention prune completed"
                    );
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(
                        plugin = META.name,
                        error = %err,
                        "startup retention prune failed"
                    );
                }
            }
        }

        let name_cache = PlayerNameCache::load_default(Arc::clone(&app.fs));
        app.track_name_cache(&name_cache, Some(20 * 60));

        let state = ProtectState::new(Arc::clone(&app), journal, name_cache);
        app.track_autosave(state.start_inspector_hud_task());
        let _ = self.state.set(Arc::clone(&state));

        events::register_all(&context, Arc::clone(&state));

        let root_cmd = commands::build_root_command(Arc::clone(&state));
        app.register_command(&context, root_cmd, "use").await;

        tracing::info!(
            plugin = META.name,
            version = META.version,
            "ExaProtect Lite loaded"
        );
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        if let Some(st) = self.state.get() {
            st.app.shutdown();
        }
        Ok(())
    }
}

register_plugin!(ExaProtectPlugin);
