//! Skyfire's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): sprites take three of them each
//! ([`Palette`]: dark, mid, light, plus clear), and each kind of station
//! has a tile palette of two such sub-palettes ([`Tiles`]). Everything is
//! lit from the top left.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;
use skyfire_core::Theme;

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

pub const SHIP: Palette = [BLUE, SILVER, WHITE];
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
pub const DART: Palette = [MAROON, RED, SALMON];
pub const SWEEPER: Palette = [FOREST, LEAF, LIME];
pub const GUNSHIP: Palette = [SLATE, TEAL, MINT];
pub const TURRET: Palette = [BLACK, SCARLET, CREAM];
/// Marked enemies, which drop an item.
pub const MARKED: Palette = [BROWN, GOLD, CREAM];
pub const ITEM_SPREAD: Palette = [MAROON, SCARLET, WHITE];
pub const ITEM_SHIELD: Palette = [NAVY, SKY, WHITE];
pub const ITEM_BOMB: Palette = [RUST, GOLD, WHITE];
pub const PELLET: Palette = [RED, ORCHID, WHITE];
/// The ship's shots: twin bolts, gold edges round a white core.
pub const BOLT: Palette = [SAND, GOLD, WHITE];
pub const PORT: Palette = [MAROON, SCARLET, CREAM];
pub const FIRE: Palette = [BLACK, SCARLET, GOLD];
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
pub const BOMB_ICON: Palette = [RUST, GOLD, WHITE];

/// The item icons: each item keeps its own colours everywhere.
pub const FUSION: Palette = [UMBER, GOLD, CREAM];
pub const COOLANT: Palette = [NAVY, AZURE, ICE];
pub const HEAVY: Palette = [SLATE, GREY, SILVER];
pub const NEEDLE: Palette = [FOREST, LEAF, LIME];
pub const SHATTER: Palette = [MAROON, SCARLET, SALMON];
pub const SEEKER: Palette = [PURPLE, MAGENTA, ORCHID];
pub const PULSE: Palette = [BLUE, SKY, ICE];
pub const DILATOR: Palette = [INDIGO, LAVENDER, WHITE];
/// The lance's icon and its beam.
pub const LANCE: Palette = [NAVY, SKY, WHITE];
/// The decoy's icon and the decoy itself.
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
pub const MISSILE: Palette = [RUST, RED, WHITE];
pub const RAIL: Palette = [SLATE, TEAL, MINT];
pub const DEFLECTOR: Palette = [BLUE, AZURE, ICE];
pub const WING: Palette = [GREY, SILVER, WHITE];
pub const DRONE_ICON: Palette = [FOREST, GREEN, MINT];
pub const AFTERBURNER: Palette = [RUST, COPPER, GOLD];
pub const MICRO: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
pub const ARC: Palette = [NAVY, AZURE, WHITE];
pub const THERMITE: Palette = [RUST, SCARLET, GOLD];
pub const PLATING: Palette = [UMBER, BROWN, SAND];
pub const OVERCLOCK: Palette = [MAROON, MAGENTA, ORCHID];
pub const PHASE: Palette = [PURPLE, ORCHID, WHITE];
pub const SALVAGE: Palette = [UMBER, COPPER, SAND];
pub const SPARE: Palette = [SLATE, GREY, GOLD];
pub const MAGNET: Palette = [MAROON, RED, SILVER];

/// The cargo freighter, scrap, and the escort drones (the fighter's
/// colours).
pub const FREIGHTER: Palette = [UMBER, COPPER, CREAM];
pub const SCRAP: Palette = [RUST, SAND, WHITE];
pub const DRONE: Palette = SHIP;

/// An item pod by its item's quality (1 to 3): grey hull, its lights
/// blue, gold or red.
pub fn pod(quality: u8) -> Palette {
    let light = match quality {
        0 | 1 => SKY,
        2 => GOLD,
        _ => SALMON,
    };
    [SLATE, GREY, light]
}

/// The band behind an item's name when it is taken.
pub const ITEM_BANNER: Palette = [MIDNIGHT, INDIGO, LAVENDER];

/// A station's tile palette: the hull's colours and the glow of its
/// windows and lights, each a sub-palette of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    pub hull: Palette,
    pub glow: Palette,
}

/// The tile palette of each kind of station.
pub fn tiles(theme: Theme) -> Tiles {
    match theme {
        // Grey plates, blue shadows, cyan windows.
        Theme::Outpost => Tiles {
            hull: [SLATE, GREY, SILVER],
            glow: [NAVY, AZURE, SKY],
        },
        // Copper plates, amber lights.
        Theme::Refinery => Tiles {
            hull: [UMBER, RUST, COPPER],
            glow: [UMBER, BROWN, GOLD],
        },
        // Dark violet armour, cold cyan core light.
        Theme::Fortress => Tiles {
            hull: [BLACK, DEEP_VIOLET, INDIGO],
            glow: [NAVY, SKY, ICE],
        },
    }
}

/// The boss's armour, a colour apart from its station's hull.
pub fn boss(theme: Theme) -> Palette {
    match theme {
        Theme::Outpost => [BLACK, MAROON, SALMON],
        Theme::Refinery => [BLACK, BLUE, ICE],
        Theme::Fortress => [BLACK, PURPLE, ORCHID],
    }
}

/// A distant planet's colours (dark, mid, lit) over each station.
pub fn planet(theme: Theme) -> Palette {
    match theme {
        Theme::Outpost => [MIDNIGHT, INDIGO, LAVENDER],
        Theme::Refinery => [UMBER, RUST, SAND],
        Theme::Fortress => [SLATE, TEAL, MINT],
    }
}

/// The SKYFIRE logo: chunky letters graded cream to copper from the
/// top, a maroon outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: MAROON,
    shadow: BLACK,
};
