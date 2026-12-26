# ExaProtect Lite

> **English** | [Русский](./README.ru.md) | [Commands Reference (EN / RU)](./COMMANDS.md)

**ExaProtect Lite** is a high-performance block, container, and anti-grief event logger, interactive inspector (`/ep inspect`), and spatial history lookup (`/ep lookup`) plugin built natively in Rust/WASM for **Pumpkin MC** (`pumpkin:plugin@0.2.1`, WASI Preview 3 Async ABI).

---

## Features

- **Zero-TPS-impact binary storage (`SpatialJournal`)**:
  - Region-partitioned binary files (`journal/<world>/r.<rx>.<rz>.bin`, 32×32 chunks per region) instead of slow JSON logs.
  - Compact **32-byte fixed-size frames** with interned binary `ActorTable` and `SymbolTable`.
  - O(1) in-memory event capture on the hot path with budgeted periodic background flushing (`flush_period_ticks`, `flush_budget_per_tick`) and zero synchronous disk I/O inside event listeners.
  - Reverse chunk scanning with configurable TPS safety caps (`max_scan_regions`, `max_scan_bytes_mb`).
- **Interactive Inspector Mode (`/ep inspect`)**:
  - **Left-click** a block to view its history.
  - **Right-click** a container/interactive block to inspect it directly, or any solid block to inspect the adjacent block on the clicked face (ideal for checking who broke a block in an empty spot).
  - Live **Action Bar HUD** indicator while inspector mode is active.
  - Inspect coordinates directly with `/ep inspect <x> <y> <z>`.
- **Powerful Spatial Lookup (`/ep lookup`)**:
  - Combine up to 5 filter tokens with native per-token Brigadier tab-completion:
    - `u:<player|#system>` — player name (online or cached offline) or system actor (`#explosion`, `#fire`, `#hopper`, `#world`)
    - `r:<radius|global>` — search radius in blocks (`r:global` requires `ExaProtect:admin`)
    - `t:<duration>` — time window (`15m`, `1h`, `24h`, `7d`, `30d`, etc.)
    - `a:<actions>` — comma-separated actions (`break`, `place`, `block`, `open`, `container`, `interact`, `explosion`, `burn`, `destroy`, `bucket`, `hopper`, `sign`, `lectern`, `armor`)
    - `b:<blocks>` — comma-separated block/item names with wildcard support (`chest`, `diamond_ore`, `*_door`, `*_shulker_box`)
  - Quick nearby check via `/ep near [radius]`.
  - Hover any timestamp for the exact **UTC datetime**, click any coordinates to teleport (`/ep tp <x> <y> <z>`), and paginate cached results via `/ep page <n>`.
- **Comprehensive Anti-Grief Coverage**:
  - Block place & break, fire burn, indirect block destruction, explosions (TNT/creepers/blocks)
  - Container opens, interactive blocks (doors, trapdoors, fence gates, buttons, levers, redstone, etc.)
  - Lava/water bucket empty & fill, hopper transfers, sign edits, lectern book removals, armor stands, and hanging entities (paintings/item frames)
  - Event deduplication (`dedup_window_ms`) to prevent click/hopper spam
  - Configurable `ignored_worlds` and wildcard `ignored_blocks`
- **Bilingual & Customizable**:
  - Built-in **English (`en_us`)** and **Russian (`ru_ru`)** localization with per-player `/ep lang` selection.
  - Automatic old-record pruning (`retention_days`) on startup and on-demand via `/ep purge <duration>`.
  - Least-privilege sandbox permissions: only requests `fs.read.data` and `fs.write.data`.

> **Note on Rollback:** ExaProtect Lite focuses on fast, reliable logging, inspection, and lookup. Block/container rollback is intentionally omitted until Pumpkin's Plugin API exposes full block-state IDs and container NBT snapshots.

---

## Installation

1. Download or build `ExaProtect-Lite.wasm`.
2. Place `ExaProtect-Lite.wasm` into your Pumpkin server's `plugins/` directory.
3. Start or reload Pumpkin and approve the requested filesystem capabilities (`fs.read.data`, `fs.write.data`).
4. Configuration and locale files are generated automatically inside the plugin's data directory (`config.json`, `locales/`).

### Building from Source

```bash
rustup target add wasm32-wasip3
cd Plugins/ExaProtect
cargo build --release --target wasm32-wasip3
```

*(If your Rust toolchain uses WASI Preview 2, substitute `wasm32-wasip2`.)*
The compiled artifact will be written to `target/wasm32-wasip3/release/exa_protect.wasm`.

---

## Commands

Root command: `/exaprotect` (alias: `/ep`)

| Command | Aliases | Permission | Description |
| :--- | :--- | :--- | :--- |
| `/exaprotect inspect [x y z]` | `/ep i` | `ExaProtect:inspect` | Toggle interactive inspector mode or inspect specific coordinates |
| `/exaprotect lookup <filters...>` | `/ep l` | `ExaProtect:lookup` | Search event history using `u:`, `r:`, `t:`, `a:`, `b:` filters |
| `/exaprotect near [radius]` | `/ep n` | `ExaProtect:lookup` | Quick lookup of recent changes around your position |
| `/exaprotect page <number>` | `/ep p` | `ExaProtect:use` | Switch page of your last inspect/lookup results |
| `/exaprotect tp <x> <y> <z>` | `/ep tp` | `ExaProtect:lookup` | Teleport to coordinates from a lookup entry |
| `/exaprotect status` | `/ep status` | `ExaProtect:admin` | Show binary journal storage, buffer, and active inspector stats |
| `/exaprotect flush` | `/ep flush` | `ExaProtect:admin` | Force-flush buffered records to disk immediately |
| `/exaprotect purge <duration>` | `/ep purge` | `ExaProtect:admin` | Permanently delete records older than the given duration (e.g. `30d`) |
| `/exaprotect reload` | `/ep reload` | `ExaProtect:admin` | Reload `config.json` and locale files |
| `/exaprotect lang [auto\|locale]` | `/ep lang` | `ExaProtect:use` | Set your personal display language (`en_us`, `ru_ru`, or `auto`) |
| `/exaprotect help` | `/ep help` | `ExaProtect:use` | Show available commands |
| `/exaprotect about` | `/ep about` | `ExaProtect:use` | Show plugin version and information |

### Lookup Examples

```text
/ep l u:Steve r:20 t:6h
/ep l a:explosion,burn r:30 t:24h
/ep l a:container b:chest,barrel r:15 t:7d
/ep l u:#hopper a:hopper r:10 t:1h
/ep l b:*_shulker_box r:global t:30d
```

---

## Permissions

| Permission Node | Default | Description |
| :--- | :--- | :--- |
| `ExaProtect:use` | Allow (all players) | Base access to `/ep help`, `about`, `lang`, and `page` |
| `ExaProtect:inspect` | OP Level 2 | Toggle inspector mode and inspect block coordinates |
| `ExaProtect:lookup` | OP Level 2 | Use `/ep lookup`, `/ep near`, and `/ep tp` |
| `ExaProtect:admin` | OP Level 3 | Full admin access (`status`, `flush`, `purge`, `reload`, `r:global`) — inherits `use`, `inspect`, `lookup` |

---

## Configuration (`config.json`)

| Key | Default | Description |
| :--- | :--- | :--- |
| `default_language` | `"en_us"` | Fallback language (`en_us` or `ru_ru`) |
| `prefix` | `"&8[&6&lExaProtect&8] &r"` | Chat message prefix |
| `log_block_place` / `log_block_break` | `true` | Log player block placement and breaking |
| `log_block_burn` / `log_block_destroy` | `true` | Log fire burn and indirect block destruction |
| `log_container_open` / `log_interactions` | `true` | Log container opens and right-click interactions |
| `log_explosions` / `log_buckets` | `true` | Log explosions and lava/water bucket usage |
| `log_hopper_moves` / `log_signs` | `true` | Log hopper item moves and sign edits |
| `log_lectern_books` / `log_armor_stands` / `log_hangings` | `true` | Log lectern book takes, armor stands, paintings/frames |
| `ignored_worlds` | `[]` | List of world names excluded from logging |
| `ignored_blocks` | `[]` | Block patterns excluded from logging (supports `*` wildcards) |
| `interactive_blocks` / `container_blocks` | *(preset lists)* | Wildcard lists for right-click logging and inspector targeting |
| `max_lookup_radius` / `default_lookup_radius` / `default_near_radius` | `30` / `10` / `5` | Radius limits and defaults |
| `results_per_page` / `max_query_results` | `7` / `200` | Pagination size and max records per query |
| `max_scan_regions` / `max_scan_bytes_mb` | `64` / `16` | TPS safety scan caps per lookup |
| `max_buffer_records` / `flush_period_ticks` / `flush_budget_per_tick` | `4096` / `40` / `512` | In-memory write buffer and background flush tuning |
| `retention_days` | `30` | Auto-prune records older than N days on startup (`0` = disabled) |
| `inspect_cooldown_ms` / `dedup_window_ms` | `250` / `2500` | Inspector anti-double-fire cooldown & event deduplication window |
| `show_inspector_actionbar` | `true` | Display Action Bar indicator while inspector mode is enabled |

---

## License

Dual-licensed under `MIT OR Apache-2.0`.
