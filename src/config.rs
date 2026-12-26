use serde::{Deserialize, Serialize};

/// Конфигурация плагина ExaProtect Lite (`config.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProtectConfig {
    pub default_language: String,
    pub prefix: String,

    pub log_block_place: bool,
    pub log_block_break: bool,
    pub log_block_burn: bool,
    pub log_block_destroy: bool,
    pub log_container_open: bool,
    pub log_interactions: bool,
    pub log_explosions: bool,
    pub log_buckets: bool,
    pub log_hopper_moves: bool,
    pub log_signs: bool,
    pub log_lectern_books: bool,
    pub log_armor_stands: bool,
    pub log_hangings: bool,

    /// Миры, в которых события не логируются (например, `"lobby"`, `"pvp_arena"`).
    pub ignored_worlds: Vec<String>,

    /// Блоки, исключённые из логирования (поддерживает wildcard вида `"*_torch"`).
    pub ignored_blocks: Vec<String>,

    /// Список интерактивных блоков (поддерживает суффикс-паттерны вида `"*_door"`),
    /// взаимодействия с которыми (ПКМ) логируются через `PlayerInteractEvent`.
    pub interactive_blocks: Vec<String>,

    /// Блоки-контейнеры, при ПКМ по которым в режиме `/inspect` проверяется сам блок,
    /// а не соседний блок по направлению `clicked_face`.
    pub container_blocks: Vec<String>,

    pub max_lookup_radius: i32,
    pub default_lookup_radius: i32,
    pub default_near_radius: i32,
    pub results_per_page: usize,
    pub max_query_results: usize,
    /// Максимум регион-файлов за один `lookup` (защита TPS при `r:global`).
    pub max_scan_regions: usize,
    /// Максимум мегабайт чтения с диска за один `lookup` (защита TPS).
    pub max_scan_bytes_mb: u64,

    pub max_buffer_records: usize,
    pub flush_period_ticks: u64,
    pub flush_budget_per_tick: usize,
    pub retention_days: u64,
    pub inspect_cooldown_ms: u64,
    /// Окно дедупликации повторяющихся кликов/воронок `(actor, pos, action)` в миллисекундах (`0` = выкл).
    pub dedup_window_ms: u64,
    /// Показывать ли action-bar напоминание, пока активен режим `/ep inspect`.
    pub show_inspector_actionbar: bool,
}

impl Default for ProtectConfig {
    fn default() -> Self {
        Self {
            default_language: "en_us".to_owned(),
            prefix: "&8[&6&lExaProtect&8] &r".to_owned(),

            log_block_place: true,
            log_block_break: true,
            log_block_burn: true,
            log_block_destroy: true,
            log_container_open: true,
            log_interactions: true,
            log_explosions: true,
            log_buckets: true,
            log_hopper_moves: true,
            log_signs: true,
            log_lectern_books: true,
            log_armor_stands: true,
            log_hangings: true,

            ignored_worlds: Vec::new(),
            ignored_blocks: Vec::new(),

            interactive_blocks: vec![
                "*_door".to_owned(),
                "*_trapdoor".to_owned(),
                "*_fence_gate".to_owned(),
                "*_button".to_owned(),
                "lever".to_owned(),
                "note_block".to_owned(),
                "repeater".to_owned(),
                "comparator".to_owned(),
                "jukebox".to_owned(),
                "bell".to_owned(),
                "lectern".to_owned(),
                "respawn_anchor".to_owned(),
                "lodestone".to_owned(),
                "dragon_egg".to_owned(),
                "cake".to_owned(),
                "campfire".to_owned(),
                "soul_campfire".to_owned(),
            ],

            container_blocks: vec![
                "chest".to_owned(),
                "trapped_chest".to_owned(),
                "ender_chest".to_owned(),
                "barrel".to_owned(),
                "shulker_box".to_owned(),
                "*_shulker_box".to_owned(),
                "hopper".to_owned(),
                "dropper".to_owned(),
                "dispenser".to_owned(),
                "furnace".to_owned(),
                "blast_furnace".to_owned(),
                "smoker".to_owned(),
                "brewing_stand".to_owned(),
                "chiseled_bookshelf".to_owned(),
                "crafter".to_owned(),
                "decorated_pot".to_owned(),
                "beacon".to_owned(),
                "anvil".to_owned(),
                "chipped_anvil".to_owned(),
                "damaged_anvil".to_owned(),
                "crafting_table".to_owned(),
                "enchanting_table".to_owned(),
                "grindstone".to_owned(),
                "loom".to_owned(),
                "smithing_table".to_owned(),
                "stonecutter".to_owned(),
                "cartography_table".to_owned(),
            ],

            max_lookup_radius: 30,
            default_lookup_radius: 10,
            default_near_radius: 5,
            results_per_page: 7,
            max_query_results: 200,
            max_scan_regions: 64,
            max_scan_bytes_mb: 16,

            max_buffer_records: 4096,
            flush_period_ticks: 40,
            flush_budget_per_tick: 512,
            retention_days: 30,
            inspect_cooldown_ms: 250,
            dedup_window_ms: 2500,
            show_inspector_actionbar: true,
        }
    }
}

impl ProtectConfig {
    /// Проверяет, исключён ли мир из логирования.
    #[must_use]
    pub fn is_world_ignored(&self, world: &str) -> bool {
        let trimmed = world.trim();
        self.ignored_worlds
            .iter()
            .any(|w| w.trim().eq_ignore_ascii_case(trimmed))
    }

    /// Проверяет, исключён ли блок из логирования.
    #[must_use]
    pub fn is_block_ignored(&self, raw_block: &str) -> bool {
        matches_block_list(raw_block, &self.ignored_blocks)
    }

    /// Проверяет, подходит ли блок под список интерактивных блоков для логирования ПКМ.
    #[must_use]
    pub fn is_interactive_block(&self, raw_block: &str) -> bool {
        matches_block_list(raw_block, &self.interactive_blocks)
    }

    /// Проверяет, является ли блок контейнером или интерактивным блоком
    /// (для определения цели ПКМ в режиме инспектора: сам блок вместо соседнего).
    #[must_use]
    pub fn is_inspect_self_block(&self, raw_block: &str) -> bool {
        matches_block_list(raw_block, &self.container_blocks)
            || matches_block_list(raw_block, &self.interactive_blocks)
    }
}

fn matches_block_list(raw_block: &str, patterns: &[String]) -> bool {
    let trimmed = raw_block.trim();
    if trimmed.is_empty() {
        return false;
    }
    let short = trimmed.strip_prefix("minecraft:").unwrap_or(trimmed);

    for pat in patterns {
        let p = pat.trim();
        if p.is_empty() {
            continue;
        }
        let p_short = p.strip_prefix("minecraft:").unwrap_or(p);
        if let Some(suffix) = p_short.strip_prefix('*') {
            if short.ends_with(suffix) {
                return true;
            }
        } else if let Some(prefix) = p_short.strip_suffix('*') {
            if short.starts_with(prefix) {
                return true;
            }
        } else if short.eq_ignore_ascii_case(p_short) || trimmed.eq_ignore_ascii_case(p) {
            return true;
        }
    }
    false
}
