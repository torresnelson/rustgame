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
/// The moon: its dark side (cool gunmetal, so the bat's fur keeps
/// 1.5:1 off it in grey), face and lit edge.
pub const MOON: Palette = [GUNMETAL, CREAM, WHITE];
/// Far hills, then near hills: body, rim (the darker, the nearer).
pub const FAR_HILLS: Palette = [SPACE, MIDNIGHT, NIGHT];
pub const NEAR_HILLS: Palette = [SPACE, DUSK, DEEP_VIOLET];
/// The bat: purple shadow, lavender fur and wings, a white rim light.
pub const BAT: Palette = [PURPLE, LAVENDER, WHITE];
/// Its face: inner ears, eyes, a fang.
pub const FACE: Palette = [MAROON, RED, CREAM];
/// Sandstone columns: mortar and shade, stone, lit faces. The stone
/// is pale sand, so the lavender bat reads apart from every face of a
/// column in plain grey (1.61:1 on the stone, 3.62:1 on the shade).
pub const STONE: Palette = [UMBER, SAND, CREAM];
/// The capitals at each side of a gap: a lighter cap stone in the
/// low sun.
pub const SLAB: Palette = [UMBER, CREAM, WHITE];
/// The rock roof.
pub const ROCK: Palette = [BLACK, UMBER, RUST];
/// The ground: grass and soil.
pub const GRASS: Palette = [BLACK, FOREST, LIME];
pub const SOIL: Palette = [BLACK, UMBER, BROWN];
/// The stars a dazed bat sees.
pub const DAZE: Palette = [UMBER, GOLD, CREAM];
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

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The bat's fur against everything that can knock it out of the air
/// and everything it flies across, for `cvd::check_grey_pairs` (1.5:1
/// in plain grey). The stone counts with all three faces, since a
/// column shows its shade side as widely as its lit one; the capitals
/// with their body and lit top; the roof, grass and soil by their body;
/// the sky bands, the hills and the moon's face and dark side as
/// grounds.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let bat = BAT[1];
    let mut pairs = vec![
        ("bat", bat, "stone shade", STONE[0]),
        ("bat", bat, "stone", STONE[1]),
        ("bat", bat, "stone lit", STONE[2]),
        ("bat", bat, "capital", SLAB[1]),
        ("bat", bat, "capital lit", SLAB[2]),
        ("bat", bat, "roof", ROCK[1]),
        ("bat", bat, "grass", GRASS[1]),
        ("bat", bat, "soil", SOIL[1]),
        ("bat", bat, "moon dark side", MOON[0]),
        ("bat", bat, "moon", MOON[1]),
    ];
    pairs.extend(GROUNDS.iter().map(|&g| ("bat", bat, "sky", g)));
    pairs
}
