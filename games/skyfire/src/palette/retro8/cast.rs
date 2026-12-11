//! Retro8 cast palettes: the enemies, the escort and decoy, the pods
//! and their letters, scrap, the elite and plate marks, the exit
//! beacon.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{Elite, Family, Kind, Pickup};

pub const DART: Palette = [MAROON, RED, SALMON];
pub const SWEEPER: Palette = [FOREST, LEAF, LIME];
pub const GUNSHIP: Palette = [SLATE, TEAL, MINT];
pub const TURRET: Palette = [BLACK, SCARLET, CREAM];
pub const LAYER: Palette = [RUST, COPPER, SAND];
/// The hunter (15d6c57 wore MAGENTA and ORCHID, now reserved for enemy
/// bullets: F2 picks its own).
pub const HUNTER: Palette = [BLACK, MAGENTA, ORCHID];
pub const FREIGHTER: Palette = [UMBER, COPPER, CREAM];
/// Placeholder (no 8-bit base): the stacker's jade plates.
pub const STACKER: Palette = [SLATE, TEAL, MINT];
/// Placeholder (no 8-bit base): the waller's moss slab.
pub const WALLER: Palette = [FOREST, GREEN, LIME];
/// An enemy carrying a pod: gold.
pub const MARKED: Palette = [BROWN, GOLD, CREAM];
/// An elite's rim outside its keyline.
pub const ELITE_RIM: Rgb = LAVENDER;
/// A plated heavy's rim along its underside.
pub const PLATE_RIM: Rgb = SILVER;
pub const SCRAP: Palette = [RUST, SAND, WHITE];
/// The escort drone and the decoy: the ship's colours.
pub const DRONE: Palette = [BLUE, SILVER, WHITE];
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
/// The gun pods by family, the S and B pods.
pub const POD_FAN: Palette = [UMBER, GOLD, CREAM];
pub const POD_RAY: Palette = [NAVY, BLUE, SKY];
pub const POD_HOUND: Palette = [SLATE, SILVER, WHITE];
pub const POD_SHIELD: Palette = [NAVY, SKY, WHITE];
pub const POD_BOMB: Palette = [UMBER, BRONZE, SAND];
/// A pod's letter: dark on its light face.
pub const LETTER: Palette = [BLACK, BLACK, BLACK];
/// The dock's exit beacon.
pub const BEACON: Palette = [FOREST, GREEN, LIME];

/// An enemy's palette by kind.
pub fn enemy(kind: Kind) -> Palette {
    match kind {
        Kind::Dart => DART,
        Kind::Sweeper => SWEEPER,
        Kind::Hunter => HUNTER,
        Kind::Gunship => GUNSHIP,
        Kind::Turret => TURRET,
        Kind::Freighter => FREIGHTER,
        Kind::Layer => LAYER,
        Kind::Stacker => STACKER,
        Kind::Waller => WALLER,
    }
}

/// A pickup's pod palette.
pub fn pod(item: Pickup) -> Palette {
    match item {
        Pickup::Gun(Family::Fan) => POD_FAN,
        Pickup::Gun(Family::Ray) => POD_RAY,
        Pickup::Gun(Family::Hound) => POD_HOUND,
        Pickup::Shield => POD_SHIELD,
        Pickup::Bomb => POD_BOMB,
        Pickup::Scrap => SCRAP,
    }
}

/// An item cradle's palette by its item's quality (1 to 3): grey hull,
/// its lights blue, gold or salmon.
pub const fn cradle(quality: u8) -> Palette {
    let light = match quality {
        0 | 1 => SKY,
        2 => GOLD,
        _ => SALMON,
    };
    [SLATE, GREY, light]
}

/// An elite's pip: grey for armour, blue for a ward, red for a gunner.
pub const fn elite(elite: Elite) -> Palette {
    match elite {
        Elite::Armoured => [SLATE, SILVER, WHITE],
        Elite::Shielded => [NAVY, SKY, WHITE],
        Elite::Gunner => [MAROON, RED, SALMON],
    }
}
