//! Crates' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The warehouse floor: dark tiles with a lighter top-left seam.
pub const FLOOR: Palette = [SPACE, DUSK, MIDNIGHT];
/// Brick walls: dark mortar, brick, lit brick edges.
pub const WALL: Palette = [UMBER, RUST, COPPER];
/// A crate's planks and nails.
pub const WOOD: Palette = [UMBER, BROWN, SAND];
/// A crate standing on a goal: the same planks, lit up.
pub const WOOD_LIT: Palette = [UMBER, GOLD, CREAM];
/// The goal pads and the lamp stripe a crate shows once on one, in two
/// steps of their glow.
pub const PAD: Palette = [SLATE, TEAL, MINT];
pub const PAD_GLOW: Palette = [TEAL, MINT, WHITE];
/// The worker's cap, shirt, overalls and boots (cool: the player).
pub const WORKER: Palette = [NAVY, AZURE, SKY];
/// The worker's face and hands.
pub const SKIN: Palette = [RUST, SALMON, CREAM];
/// Padlocks on the level select.
pub const LOCK: Palette = [GREY, SILVER, WHITE];

/// The CRATES logo: cream to copper from the top like lit wood, an umber
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, GOLD, COPPER, COPPER],
    outline: UMBER,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 9] = [
    FLOOR, WALL, WOOD, WOOD_LIT, PAD, PAD_GLOW, WORKER, SKIN, LOCK,
];
