//! Flap's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A dusk sky going dark over a last warm glow, sandstone columns warm
//! in that light, a lavender bat that reads on every band.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sky, top to horizon: night above, the last light low down (dark
/// enough that the bat and the stone keep 3:1 on every band).
pub const SKY_BANDS: [Rgb; 5] = [SPACE, DUSK, MIDNIGHT, DEEP_VIOLET, WINE];
/// The moon: its dark side, face and lit edge.
pub const MOON: Palette = [GREY, CREAM, WHITE];
/// Far hills, then near hills: body, rim (the darker, the nearer).
pub const FAR_HILLS: Palette = [SPACE, MIDNIGHT, NIGHT];
pub const NEAR_HILLS: Palette = [SPACE, DUSK, DEEP_VIOLET];
/// The bat: purple shadow, lavender fur and wings, a white rim light.
pub const BAT: Palette = [PURPLE, LAVENDER, WHITE];
/// Its face: inner ears, eyes, a fang.
pub const FACE: Palette = [MAROON, RED, CREAM];
/// Sandstone columns: mortar and shade, stone, lit faces.
pub const STONE: Palette = [UMBER, BROWN, SAND];
/// The capitals at each side of a gap.
pub const SLAB: Palette = [UMBER, SAND, CREAM];
/// The rock roof.
pub const ROCK: Palette = [BLACK, UMBER, RUST];
/// The ground: grass and soil.
pub const GRASS: Palette = [BLACK, FOREST, GREEN];
pub const SOIL: Palette = [BLACK, UMBER, BROWN];
/// The stars a dazed bat sees.
pub const DAZE: Palette = [BROWN, GOLD, CREAM];
/// Banner plates.
pub const PLATE: Palette = [PURPLE, MAGENTA, ORCHID];

/// The knock when the bat hits: a gold star of impact, a puff of fur,
/// sandstone dust and chips.
pub const KNOCK: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [PURPLE, LAVENDER, WHITE],
    cool: [DEEP_VIOLET, PURPLE, LAVENDER],
    smoke: [UMBER, BROWN, SAND],
    debris: [UMBER, BROWN, SAND],
    debris_cool: [BLACK, UMBER, BROWN],
};
/// The crash's screen flash: cream, then lavender, then purple, dithered
/// (gated by `juice::FlashGate`).
pub const FLASH: [Rgb; 3] = [CREAM, LAVENDER, PURPLE];

/// The tones the bat and the stone are seen against: every sky band and
/// the hills' bodies and rims.
#[cfg(test)]
pub const GROUNDS: [Rgb; 9] = [
    SPACE,
    DUSK,
    MIDNIGHT,
    DEEP_VIOLET,
    WINE,
    FAR_HILLS[1],
    FAR_HILLS[2],
    NEAR_HILLS[1],
    NEAR_HILLS[2],
];

/// The FLAP logo: letters graded white to violet, a deep violet
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ORCHID, ORCHID, MAGENTA, MAGENTA, PURPLE, PURPLE],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};
