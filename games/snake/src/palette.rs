//! Snake's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The snake's scales, and the lighter bands every fourth segment.
pub const SCALES: Palette = [FOREST, GREEN, LIME];
pub const BAND: Palette = [FOREST, LIME, CREAM];
/// The head once it has crashed.
pub const HURT: Palette = [MAROON, RED, SALMON];
/// Eyes: black pupils, white whites.
pub const EYE: Palette = [BLACK, SILVER, WHITE];
pub const TONGUE: Palette = [MAROON, RED, SALMON];
pub const FRUIT: Palette = [MAROON, RED, SALMON];
pub const STALK: Palette = [FOREST, GREEN, LEAF];
pub const SPARKLE: Palette = [BROWN, GOLD, WHITE];
/// The flagstones, two shades in a checkerboard, and the moss.
pub const STONE: Palette = [DUSK, MIDNIGHT, NIGHT];
pub const STONE_DARK: Palette = [SPACE, DUSK, MIDNIGHT];
pub const MOSS: Palette = [BLACK, SLATE, FOREST];

/// The SNAKE logo: lime to green from the top, a dark teal outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [MINT, LIME, LIME, LEAF, LEAF, GREEN, GREEN],
    outline: SLATE,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 11] = [
    SCALES, BAND, HURT, EYE, TONGUE, FRUIT, STALK, SPARKLE, STONE, STONE_DARK, MOSS,
];
