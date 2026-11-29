//! Game of Life's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). The board is a dim circuit board; live cells
//! glow green, lit from the top left; cells that just died cool to teal.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// A cell born this generation: a bright spark.
pub const NEWBORN: Palette = [GREEN, LIME, WHITE];
/// A cell that has lived at least one generation.
pub const STEADY: Palette = [FOREST, GREEN, LIME];
/// The afterglow of a cell that just died.
pub const AFTERGLOW: Palette = [SLATE, TEAL, MINT];

/// The board: its base, the fine grid between cells, the bold line
/// every tenth cell, the pads where bold lines cross, and the frame.
pub const BOARD: Rgb = SPACE;
pub const GRID: Rgb = DUSK;
pub const GRID_BOLD: Rgb = SLATE;
pub const PAD: Palette = [DUSK, SLATE, TEAL];
pub const FRAME: Rgb = GREY;

/// The selected row in the pattern list.
pub const SELECTED: Rgb = MIDNIGHT;

/// The GAME OF LIFE logo: white to green from the top, a dark teal
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, MINT, LIME, LIME, LEAF, GREEN, GREEN],
    outline: SLATE,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 4] = [NEWBORN, STEADY, AFTERGLOW, PAD];

/// Every single colour, for tests.
#[cfg(test)]
pub const COLOURS: [Rgb; 5] = [BOARD, GRID, GRID_BOLD, FRAME, SELECTED];
