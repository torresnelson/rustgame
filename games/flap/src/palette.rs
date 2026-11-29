//! Flap's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A dusk sky going dark, sandstone columns warm in the last light.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sky, top to horizon.
pub const SKY_BANDS: [Rgb; 5] = [SPACE, DUSK, MIDNIGHT, DEEP_VIOLET, PURPLE];
/// The moon: its dark side, face and lit edge.
pub const MOON: Palette = [GREY, CREAM, WHITE];
/// Far hills, then near hills: body, rim.
pub const FAR_HILLS: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const NEAR_HILLS: Palette = [SPACE, DUSK, DEEP_VIOLET];
/// The bat: a purple outline, lavender wings, white highlights.
pub const BAT: Palette = [PURPLE, LAVENDER, WHITE];
/// Its eyes.
pub const EYES: Palette = [MAROON, RED, GOLD];
/// Sandstone columns: mortar, stone, lit faces.
pub const STONE: Palette = [UMBER, BROWN, SAND];
/// The slabs at each side of a gap.
pub const SLAB: Palette = [UMBER, SAND, CREAM];
/// The rock roof.
pub const ROCK: Palette = [BLACK, UMBER, RUST];
/// The ground: grass and soil.
pub const GRASS: Palette = [BLACK, FOREST, GREEN];
pub const SOIL: Palette = [BLACK, UMBER, BROWN];
/// The puff when the bat hits something.
pub const PUFF: Palette = [LAVENDER, WHITE, WHITE];
/// Banner plates.
pub const PLATE: Palette = [PURPLE, MAGENTA, ORCHID];

/// The FLAP logo: letters graded white to violet, a deep violet
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ORCHID, ORCHID, MAGENTA, MAGENTA, PURPLE, PURPLE],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};
