# 🛡️ ExaProtect Lite

**Know who broke it, opened it, or blew it up — without slowing down your server.**

**ExaProtect Lite** is a lightweight, fast logging and anti-grief plugin built natively for **Pumpkin MC**. Track block changes, container access, explosions, and more, then quickly investigate anything right in-game with an interactive inspector and powerful search commands.

---

## ✨ Why ExaProtect Lite?

- ⚡ **Zero-Lag Performance** — Uses compact binary storage saved quietly in the background instead of bulky text logs. Your server stays smooth even on busy worlds, with built-in safeguards so big searches won't cause lag spikes.
- 🔍 **Click-to-Inspect Mode** — Turn on Inspector Mode, click a block, and instantly see its history.
- 🎯 **Fast, Flexible Search** — Find exact events in seconds using simple filters with full tab-completion.
- 🌍 **Bilingual Out of the Box** — Includes **English** and **Russian** translations. Every player can pick their own language!
- 🧹 **Hands-Off Maintenance** — Old logs are automatically cleaned up to save disk space.
- 🔒 **Safe & Minimal** — Only asks for access to its own data folder — nothing more.

---

## 🚀 Key Features

### 🕵️ Interactive Inspector
Run `/ep inspect` to toggle Inspector Mode (a handy **Action Bar** indicator reminds you when it's active):
- **Left-click** any block to view its history.
- **Right-click** a chest, door, or other interactive block to inspect it directly.
- **Right-click** a solid block to inspect the *empty space next to it* — perfect for finding out who broke a missing block!
- Want to check a spot from afar? Use `/ep inspect <x> <y> <z>`.

### 🔎 Smart History Lookup
Search your server's history with `/ep lookup` by combining up to 5 easy filters (with smart tab-completion):

| Filter | What it does | Examples |
| :--- | :--- | :--- |
| `u:` | Player name or world event | `u:Steve`, `u:#explosion`, `u:#fire`, `u:#hopper`, `u:#world` |
| `r:` | Search radius in blocks | `r:10`, `r:50`, `r:global`* |
| `t:` | How far back to search | `t:15m`, `t:1h`, `t:24h`, `t:7d`, `t:30d` |
| `a:` | Specific action(s) | `a:break,place`, `a:container`, `a:explosion` |
| `b:` | Block or item name (supports `*` wildcards) | `b:chest`, `b:diamond_ore`, `b:*_door`, `b:*_shulker_box` |

*\*`r:global` requires the `ExaProtect:admin` permission.*

**Example searches:**
```text
/ep lookup u:Alex t:2h a:break
/ep lookup r:20 t:24h b:chest,barrel
/ep lookup u:#explosion r:30 t:3d
```

**Built-in quality of life:**
- **Hover** over any timestamp to see the exact UTC date and time.
- **Click** any coordinates to teleport straight there.
- Need a quick check around you? Just run `/ep near [radius]`.

### 📋 What Gets Logged?
Almost everything griefers love to touch:
- 🧱 Block placing & breaking
- 🔥 Fire damage & indirect block destruction
- 💥 Explosions (TNT, creepers, and exploding blocks)
- 📦 Container openings
- 🚪 Doors, trapdoors, fence gates, buttons, levers, redstone & other interactive blocks
- 🪣 Lava & water buckets (emptying and filling)
- 🔄 Hopper transfers
- 🪧 Sign edits & lectern book removals
- 🖼️ Armor stands, paintings & item frames

Plus smart **spam protection** (so rapid clicks or hoppers don't flood your logs) and easy options to **ignore specific worlds or blocks** (with wildcard support).

---

## 💬 Quick Command Guide

| Command | Description |
| :--- | :--- |
| `/ep inspect` | Toggle click-to-inspect mode |
| `/ep inspect <x> <y> <z>` | Check history at exact coordinates |
| `/ep lookup <filters...>` | Search history using filters (`u:`, `r:`, `t:`, `a:`, `b:`) |
| `/ep near [radius]` | Quickly view recent events near you |
| `/ep page <number>` | Browse through search result pages |
| `/ep tp <x> <y> <z>` | Teleport to a logged event |
| `/ep lang` | Switch your personal language (`en_us` / `ru_ru`) |
| `/ep purge <duration>` | Manually delete logs older than the specified time |

---

## 📦 Installation

1. Download **`ExaProtect-Lite.wasm`**.
2. Drop it into your Pumpkin server's **`plugins/`** folder.
3. Start or reload your server and approve the plugin's folder access when prompted.
4. That's it! Configuration (`config.json`) and language files (`locales/`) are created automatically.

---

> **ℹ️ Good to know (About Rollbacks):**  
> ExaProtect Lite currently focuses on super-fast logging, inspecting, and searching. Rollback functionality isn't included yet — it will be considered once Pumpkin's Plugin API supports full block states and container contents.
```
