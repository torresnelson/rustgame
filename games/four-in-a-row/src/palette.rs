//! Four in a Row's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

/// Player one's discs: a dark rim, a scarlet face, a salmon glint.
pub const RED_DISC: Palette = [MAROON, SCARLET, SALMON];
/// Player two's discs.
pub const YELLOW_DISC: Palette = [BROWN, GOLD, CREAM];
/// The board: shadowed hole lips, the blue face, lit hole lips.
pub const BOARD: Palette = [NAVY, BLUE, SKY];
/// Behind the holes.
pub const HOLLOW: Rgb = SPACE;
/// The table under the board: seams and grain, the planks, knots.
pub const TABLE: Palette = [BLACK, UMBER, RUST];
/// An empty slot on the menu: an unlit disc.
pub const UNLIT: Palette = [MIDNIGHT, NIGHT, STAR_FAR];
/// The winning line, glowing on and dimmed off: outer glow, core.
pub const GLOW_ON: [Rgb; 2] = [GOLD, WHITE];
pub const GLOW_OFF: [Rgb; 2] = [BROWN, GOLD];
/// Result banners.
pub const WIN_PLATE: Palette = [FOREST, GREEN, LIME];
pub const LOSE_PLATE: Palette = [MAROON, RED, SALMON];
pub const DRAW_PLATE: Palette = [SLATE, TEAL, MINT];
/// The tagline under the title logo.
pub const TAGLINE: Rgb = CREAM;
/// Help text on the table.
pub const HELP: Rgb = SILVER;

/// The title logo: the board's blues, white at the top, navy outline.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, SKY, SKY, AZURE, BLUE, BLUE],
    outline: NAVY,
    shadow: BLACK,
};

/// Every sub-palette, for the palette test.
#[cfg(test)]
pub const ALL: [Palette; 9] = [
    UNLIT,
    RED_DISC,
    YELLOW_DISC,
    BOARD,
    TABLE,
    WIN_PLATE,
    LOSE_PLATE,
    DRAW_PLATE,
    [HOLLOW, TAGLINE, HELP],
];
