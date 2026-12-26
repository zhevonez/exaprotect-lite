use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::world::BlockDirection;

/// Типы действий, сохраняемые в 1-байтном поле `JournalRecord::action`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProtectAction {
    Place = 1,
    Break = 2,
    Open = 3,
    Interact = 4,
    Burn = 5,
    Destroy = 6,
    Explode = 7,
    BucketEmpty = 8,
    BucketFill = 9,
    HopperOut = 10,
    HopperIn = 11,
    SignEdit = 12,
    LecternTake = 13,
    ArmorStand = 14,
}

impl ProtectAction {
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    #[must_use]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            1 => Some(Self::Place),
            2 => Some(Self::Break),
            3 => Some(Self::Open),
            4 => Some(Self::Interact),
            5 => Some(Self::Burn),
            6 => Some(Self::Destroy),
            7 => Some(Self::Explode),
            8 => Some(Self::BucketEmpty),
            9 => Some(Self::BucketFill),
            10 => Some(Self::HopperOut),
            11 => Some(Self::HopperIn),
            12 => Some(Self::SignEdit),
            13 => Some(Self::LecternTake),
            14 => Some(Self::ArmorStand),
            _ => None,
        }
    }

    #[must_use]
    pub const fn bit(self) -> u64 {
        1u64 << (self as u32)
    }

    /// Короткий цветовой символ для вывода в чат (`+`, `-`, `*`).
    #[must_use]
    pub const fn badge_legacy(self) -> &'static str {
        match self {
            Self::Place => "&a+",
            Self::Break | Self::Destroy => "&c-",
            Self::Burn => "&6-",
            Self::Explode => "&4-",
            Self::Open => "&e*",
            Self::Interact => "&b*",
            Self::BucketEmpty => "&6+",
            Self::BucketFill => "&3-",
            Self::HopperOut => "&d-",
            Self::HopperIn => "&d+",
            Self::SignEdit => "&f*",
            Self::LecternTake => "&e-",
            Self::ArmorStand => "&5*",
        }
    }

    /// Ключ перевода глагола действия в `locales.rs`.
    #[must_use]
    pub const fn verb_i18n_key(self) -> &'static str {
        match self {
            Self::Place => "action.place",
            Self::Break => "action.break",
            Self::Open => "action.open",
            Self::Interact => "action.interact",
            Self::Burn => "action.burn",
            Self::Destroy => "action.destroy",
            Self::Explode => "action.explode",
            Self::BucketEmpty => "action.bucket_empty",
            Self::BucketFill => "action.bucket_fill",
            Self::HopperOut => "action.hopper_out",
            Self::HopperIn => "action.hopper_in",
            Self::SignEdit => "action.sign_edit",
            Self::LecternTake => "action.lectern_take",
            Self::ArmorStand => "action.armor_stand",
        }
    }

    /// Разбирает строку фильтра `a:<value>` (поддерживает запятые, например `a:break,place,bucket`).
    #[must_use]
    pub fn parse_filter_mask(raw: &str) -> Option<u64> {
        let mut mask = 0u64;
        for part in raw.split(',') {
            let token = part.trim().to_ascii_lowercase();
            if token.is_empty() {
                continue;
            }
            let bits = match token.as_str() {
                "place" | "p" | "+block" => Self::Place.bit(),
                "break" | "b" | "-block" => Self::Break.bit(),
                "block" | "blocks" => {
                    Self::Place.bit()
                        | Self::Break.bit()
                        | Self::Burn.bit()
                        | Self::Destroy.bit()
                        | Self::Explode.bit()
                }
                "open" | "chest" => Self::Open.bit(),
                "container" | "c" => Self::Open.bit() | Self::HopperOut.bit() | Self::HopperIn.bit(),
                "interact" | "click" | "use" | "i" => Self::Interact.bit(),
                "burn" | "fire" => Self::Burn.bit(),
                "destroy" => Self::Destroy.bit(),
                "explosion" | "explode" | "tnt" | "e" => Self::Explode.bit(),
                "bucket" | "fluid" | "lava" | "water" => {
                    Self::BucketEmpty.bit() | Self::BucketFill.bit()
                }
                "hopper" | "move" => Self::HopperOut.bit() | Self::HopperIn.bit(),
                "sign" => Self::SignEdit.bit(),
                "lectern" | "book" => Self::LecternTake.bit(),
                "armor" | "armor_stand" | "stand" => Self::ArmorStand.bit(),
                _ => return None,
            };
            mask |= bits;
        }
        if mask == 0 { None } else { Some(mask) }
    }
}

/// Смещает координаты блока на 1 в сторону грани `clicked_face` (для ПКМ-инспектора).
#[must_use]
pub const fn offset_by_face(pos: BlockPos, face: BlockDirection) -> BlockPos {
    match face {
        BlockDirection::Down => BlockPos {
            x: pos.x,
            y: pos.y.saturating_sub(1),
            z: pos.z,
        },
        BlockDirection::Up => BlockPos {
            x: pos.x,
            y: pos.y.saturating_add(1),
            z: pos.z,
        },
        BlockDirection::North => BlockPos {
            x: pos.x,
            y: pos.y,
            z: pos.z.saturating_sub(1),
        },
        BlockDirection::South => BlockPos {
            x: pos.x,
            y: pos.y,
            z: pos.z.saturating_add(1),
        },
        BlockDirection::West => BlockPos {
            x: pos.x.saturating_sub(1),
            y: pos.y,
            z: pos.z,
        },
        BlockDirection::East => BlockPos {
            x: pos.x.saturating_add(1),
            y: pos.y,
            z: pos.z,
        },
    }
}

/// Убирает префикс `minecraft:` для лаконичного отображения имени блока в чате.
#[must_use]
pub fn format_block_label(raw: &str) -> &str {
    let trimmed = raw.trim();
    let short = trimmed.strip_prefix("minecraft:").unwrap_or(trimmed);
    if short.is_empty() { "unknown" } else { short }
}
