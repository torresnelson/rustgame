//! Merge's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each a [`Palette`] of dark, mid and
//! light. Tiles climb a ramp from warm earth through reds and violets to
//! cool blues and greens, and the goal tile is gold.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// One palette per tile, 2 to 2048 (exponents 1 to 11).
pub const TILES: [Palette; 11] = [
    [UMBER, BROWN, SAND],
    [RUST, COPPER, SAND],
    [RUST, SCARLET, SALMON],
    [MAROON, RED, SALMON],
    [PURPLE, MAGENTA, ORCHID],
    [INDIGO, LAVENDER, ICE],
    [NAVY, BLUE, SKY],
    [NAVY, AZURE, ICE],
    [SLATE, TEAL, MINT],
    [FOREST, GREEN, LEAF],
    [BROWN, GOLD, CREAM],
];
/// Tiles past the goal: polished silver.
pub const BEYOND: Palette = [GREY, SILVER, WHITE];
/// The board's raised frame.
pub const FRAME: Palette = [INDIGO, LAVENDER, ICE];
/// The tray inside the frame and its empty slots.
pub const TRAY: Palette = [SPACE, DUSK, NIGHT];
/// The diamond pattern behind everything.
pub const BACKDROP: Palette = [SPACE, DUSK, MIDNIGHT];
/// Sparks round a merged tile.
pub const SPARK: Palette = [GOLD, CREAM, WHITE];

/// The MERGE logo: cream to magenta from the top, a purple outline.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, SALMON, ORCHID, MAGENTA],
    outline: PURPLE,
    shadow: BLACK,
};

/// Every palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = TILES.to_vec();
    all.extend([BEYOND, FRAME, TRAY, BACKDROP, SPARK]);
    all
}
