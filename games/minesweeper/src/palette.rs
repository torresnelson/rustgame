//! Minesweeper's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// A covered tile: dark lower-right edge, face, lit upper-left edge.
pub const TILE: Palette = [SLATE, TEAL, MINT];
/// An opened cell, sunk into the board: shadowed upper-left edge, floor,
/// lip on the lower-right.
pub const OPEN: Palette = [SPACE, DUSK, MIDNIGHT];
/// The opened cell under the mine that went off.
pub const SCORCH: Palette = [RUST, MAROON, RED];
/// The mine: black shell and spikes, grey body, white glint.
pub const MINE: Palette = [BLACK, GREY, WHITE];
/// The fuse cord and its spark.
pub const FUSE: Palette = [UMBER, BROWN, CREAM];
pub const SPARK: Palette = [SCARLET, GOLD, WHITE];
/// The flag's cloth, and its pole and foot.
pub const FLAG: Palette = [MAROON, RED, SALMON];
pub const POLE: Palette = [BLACK, GREY, SILVER];
/// The cross on a flag that was wrong, shown after a loss.
pub const CROSS: Palette = [BLACK, GOLD, WHITE];
/// A clock face for the TIME panel.
pub const CLOCK: Palette = [BLACK, SILVER, WHITE];
/// The brass frame round the board: dark, face, lit.
pub const BRASS: Palette = [UMBER, BROWN, GOLD];
/// The backdrop: studs on a dark plate.
pub const BACKDROP: Palette = [SPACE, DUSK, MIDNIGHT];
/// Banner plates for a loss and a win.
pub const LOST: Palette = [MAROON, RED, SALMON];
pub const WON: Palette = [FOREST, GREEN, LEAF];

/// The numbers 1 to 8, each its own colour, all outlined in [`BLACK`] on
/// the dark floor of an opened cell.
pub const NUMBERS: [Rgb; 8] = [SKY, LEAF, SCARLET, LAVENDER, GOLD, MINT, ORCHID, WHITE];

/// The MINESWEEPER logo: cream to copper from the top, a rust outline and
/// a black drop shadow, the colours of a lit fuse.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: RUST,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 14] = [
    TILE, OPEN, SCORCH, MINE, FUSE, SPARK, FLAG, POLE, CROSS, CLOCK, BRASS, BACKDROP, LOST, WON,
];
