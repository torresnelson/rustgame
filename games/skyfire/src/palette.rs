//! Skyfire's colours. A master palette of NES-like colours (the values
//! the other games' `widgets` colours come from), plus a few deep shades
//! for space; sprites take three of them each ([`Palette`]: dark, mid,
//! light, plus clear), and each kind of station has a tile palette of two
//! such sub-palettes ([`Tiles`]). Everything is lit from the top left.

use sandbox_ui::Rgb;
use skyfire_core::Theme;

/// The master palette: every colour Skyfire draws with.
pub mod master {
    use sandbox_ui::Rgb;

    pub const BLACK: Rgb = (0, 0, 0);
    pub const GREY: Rgb = (124, 124, 124);
    pub const SILVER: Rgb = (188, 188, 188);
    pub const WHITE: Rgb = (252, 252, 252);
    pub const NAVY: Rgb = (0, 0, 188);
    pub const BLUE: Rgb = (0, 88, 248);
    pub const AZURE: Rgb = (0, 120, 248);
    pub const SKY: Rgb = (60, 188, 252);
    pub const ICE: Rgb = (164, 228, 252);
    pub const INDIGO: Rgb = (68, 40, 188);
    pub const LAVENDER: Rgb = (152, 120, 248);
    pub const PURPLE: Rgb = (148, 0, 132);
    pub const ORCHID: Rgb = (248, 120, 248);
    pub const MAROON: Rgb = (168, 0, 32);
    pub const RED: Rgb = (228, 0, 88);
    pub const SCARLET: Rgb = (248, 56, 0);
    pub const SALMON: Rgb = (248, 120, 88);
    pub const RUST: Rgb = (136, 20, 0);
    pub const COPPER: Rgb = (228, 92, 16);
    pub const UMBER: Rgb = (80, 48, 0);
    pub const BROWN: Rgb = (172, 124, 0);
    pub const GOLD: Rgb = (248, 184, 0);
    pub const SAND: Rgb = (252, 160, 68);
    pub const CREAM: Rgb = (252, 224, 168);
    pub const FOREST: Rgb = (0, 120, 0);
    pub const LEAF: Rgb = (88, 216, 84);
    pub const LIME: Rgb = (184, 248, 24);
    pub const SLATE: Rgb = (0, 64, 88);
    pub const TEAL: Rgb = (0, 136, 136);
    pub const MINT: Rgb = (184, 248, 216);
    /// Deep shades for space (outside the NES set, darker than it goes).
    pub const SPACE: Rgb = (8, 8, 24);
    pub const DUSK: Rgb = (20, 16, 52);
    pub const MIDNIGHT: Rgb = (32, 24, 76);
    pub const DEEP_VIOLET: Rgb = (40, 16, 72);
    /// Star colours: far, mid and near.
    pub const STAR_FAR: Rgb = (72, 72, 120);
}

use master::*;

/// A sprite's colours for its letters `a` (dark), `b` (mid), `c` (light).
pub type Palette = [Rgb; 3];

pub const SHIP: Palette = [BLUE, SILVER, WHITE];
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
pub const DART: Palette = [MAROON, RED, SALMON];
pub const SWEEPER: Palette = [FOREST, LEAF, LIME];
pub const GUNSHIP: Palette = [SLATE, TEAL, MINT];
pub const TURRET: Palette = [BLACK, SCARLET, CREAM];
/// Marked enemies, which drop an item.
pub const MARKED: Palette = [BROWN, GOLD, CREAM];
/// Anything just hit: its own colours a step lighter.
pub fn flash(palette: Palette) -> Palette {
    [palette[1], palette[2], WHITE]
}
pub const ITEM_SPREAD: Palette = [MAROON, SCARLET, WHITE];
pub const ITEM_SHIELD: Palette = [NAVY, SKY, WHITE];
pub const ITEM_BOMB: Palette = [RUST, GOLD, WHITE];
pub const PELLET: Palette = [RED, ORCHID, WHITE];
/// The ship's shots: twin bolts, gold edges round a white core.
pub const BOLT: Palette = [SAND, GOLD, WHITE];
pub const BLAST_HOT: Palette = [SCARLET, GOLD, WHITE];
pub const BLAST_COOL: Palette = [RUST, SCARLET, GOLD];
pub const PORT: Palette = [MAROON, SCARLET, CREAM];
pub const FIRE: Palette = [BLACK, SCARLET, GOLD];
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
pub const BOMB_ICON: Palette = [RUST, GOLD, WHITE];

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

/// Every colour of the master palette, for tests.
#[cfg(test)]
pub const MASTER: [Rgb; 35] = [
    BLACK,
    GREY,
    SILVER,
    WHITE,
    NAVY,
    BLUE,
    AZURE,
    SKY,
    ICE,
    INDIGO,
    LAVENDER,
    PURPLE,
    ORCHID,
    MAROON,
    RED,
    SCARLET,
    SALMON,
    RUST,
    COPPER,
    UMBER,
    BROWN,
    GOLD,
    SAND,
    CREAM,
    FOREST,
    LEAF,
    LIME,
    SLATE,
    TEAL,
    MINT,
    SPACE,
    DUSK,
    MIDNIGHT,
    DEEP_VIOLET,
    STAR_FAR,
];
