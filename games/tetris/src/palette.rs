//! Tetris' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each a [`Palette`] of dark, mid and
//! light. Every piece has a three-colour palette of its own, picked for
//! this game; the rules crate's piece colours only say which is which.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;
use tetris_core::SHAPE_COLORS;

pub use sandbox_ui::pixel::Palette;

/// One palette per piece, in the order of `tetris_core::SHAPE_COLORS`.
pub const PIECES: [Palette; 7] = [
    [SLATE, TEAL, MINT],
    [PURPLE, MAGENTA, ORCHID],
    [RUST, COPPER, SAND],
    [NAVY, AZURE, ICE],
    [FOREST, GREEN, LIME],
    [MAROON, RED, SALMON],
    [UMBER, BROWN, GOLD],
];
/// Rows about to clear, flashing.
pub const CLEAR: Palette = [SILVER, WHITE, WHITE];
/// The well's brick frame: mortar, brick, lit edge.
pub const BRICK: Palette = [BLACK, GREY, SILVER];
/// The well's floor and its faint grid.
pub const WELL: Palette = [BLACK, SPACE, DUSK];
/// The quilted backdrop.
pub const BACKDROP: Palette = [SPACE, DUSK, MIDNIGHT];

/// The title logo: white-hot to copper, a rust outline.
pub const LOGO: Logo = Logo {
    rows: [WHITE, CREAM, SAND, SAND, COPPER, COPPER, RUST],
    outline: BLACK,
    shadow: DEEP_VIOLET,
};

/// The palette of a piece by its rules colour (unknown colours: grey).
pub fn piece(color: Rgb) -> Palette {
    SHAPE_COLORS
        .iter()
        .position(|&c| c == color)
        .map_or([GREY, SILVER, WHITE], |i| PIECES[i])
}

/// Every palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = PIECES.to_vec();
    all.extend([CLEAR, BRICK, WELL, BACKDROP]);
    all
}
