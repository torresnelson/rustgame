//! Snake's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite layer's three as `[dark,
//! mid, light]` ([`Palette`]). Everything is lit from the top left, and
//! every ramp leans cool in its shadows and warm in its lights: the
//! snake runs SLATE (a blue green) up to LIME (a yellow green), each
//! fruit from a cool dark to a warm light, over a near-black violet
//! garden kept at or under MIDNIGHT, so the snake and every fruit stand
//! 3:1 off it by their body or their black keyline.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The snake's scales and the lit band over them: SLATE, GREEN, LEAF
/// (the body the player sees, its `c`), LIME and a CREAM glint.
pub const SCALES: Palette = [SLATE, GREEN, LEAF];
pub const LIGHT: Palette = [GREEN, LIME, CREAM];
/// Every fourth segment, a step darker (the markings), so the body's
/// movement reads.
pub const BAND_SCALES: Palette = [SLATE, FOREST, GREEN];
pub const BAND_LIGHT: Palette = [FOREST, LEAF, LIME];
/// The face over the head: black pupils, the lit top, white eyes.
pub const FACE: Palette = [BLACK, LIME, WHITE];
/// The head once it has crashed, and its face.
pub const HURT: Palette = [RUST, MAROON, RED];
pub const HURT_FACE: Palette = [BLACK, SALMON, WHITE];
/// After a crash the snake turns to stone, head to tail.
pub const STONE_SCALES: Palette = [DUSK, STAR_FAR, GUNMETAL];
pub const STONE_LIGHT: Palette = [STAR_FAR, GREY, SILVER];
pub const TONGUE: Palette = [MAROON, RED, SALMON];

/// The three fruits the snake eats in turn, each a body and a stalk,
/// leaf and glint layer (the stalk is the body's dark, so each fruit
/// keeps to five colours).
pub const APPLE: Palette = [MAROON, SCARLET, SALMON];
pub const APPLE_TOP: Palette = [MAROON, LEAF, WHITE];
/// A russet pear: copper, so it keeps off the snake's LEAF under
/// every colour blindness (a gold one would not).
pub const PEAR: Palette = [RUST, COPPER, SAND];
pub const PEAR_TOP: Palette = [RUST, LEAF, WHITE];
pub const PLUM: Palette = [PURPLE, MAGENTA, ORCHID];
pub const PLUM_TOP: Palette = [PURPLE, LEAF, WHITE];
/// The juice a fruit throws when it is eaten: dark point, streak, cross.
pub const JUICE: [Palette; 3] = [
    [MAROON, SALMON, WHITE],
    [RUST, SAND, WHITE],
    [PURPLE, ORCHID, WHITE],
];

/// The bump where the head hit a wall or the body.
pub const BUMP: Palette = [GOLD, CREAM, WHITE];
/// The crash's screen flash: white, then dithered steps down.
pub const FLASH: [Rgb; 3] = [WHITE, CREAM, SALMON];

/// The flagstones, two shades in a checkerboard, and the weeds in their
/// joints, all at or under MIDNIGHT.
pub const STONE: Palette = [SPACE, DUSK, MIDNIGHT];
pub const STONE_DARK: Palette = [BLACK, SPACE, DUSK];
pub const MOSS: Palette = [BLACK, DUSK, MIDNIGHT];
/// Every tone of the garden under the snake and the fruit.
#[cfg(test)]
pub const GROUNDS: [Rgb; 4] = [BLACK, SPACE, DUSK, MIDNIGHT];

/// The arrows on the portrait thumb pad.
pub const ARROW: Palette = [GREY, SILVER, WHITE];

/// The SNAKE logo: lime to green from the top, a dark teal outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [MINT, LIME, LIME, LEAF, LEAF, GREEN, GREEN],
    outline: SLATE,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 24] = [
    ARROW,
    SCALES,
    LIGHT,
    BAND_SCALES,
    BAND_LIGHT,
    FACE,
    HURT,
    HURT_FACE,
    STONE_SCALES,
    STONE_LIGHT,
    TONGUE,
    APPLE,
    APPLE_TOP,
    PEAR,
    PEAR_TOP,
    PLUM,
    PLUM_TOP,
    JUICE[0],
    JUICE[1],
    JUICE[2],
    BUMP,
    STONE,
    STONE_DARK,
    MOSS,
];

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The snake against what kills it and what it crosses, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey), since hue alone does
/// not part them on a greyscale screen, a dim phone or to a player who
/// reads by value: its body and its band (the scales' light step, the
/// widest tone) against every garden tone and the walls that end the
/// game (the frame's white and blue lining); the lit band, a 2 px
/// stripe along its top, against the garden only (it never meets a
/// wall); and the fruits against the garden, so a meal is found by
/// value.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let mut pairs = Vec::new();
    for (name, colour) in [("snake", SCALES[2]), ("band", BAND_SCALES[2])] {
        pairs.extend(GROUNDS.iter().map(|&g| (name, colour, "garden", g)));
        pairs.push((name, colour, "wall", WHITE));
        pairs.push((name, colour, "wall lining", BLUE));
    }
    pairs.extend(GROUNDS.iter().map(|&g| ("lit band", LIGHT[1], "garden", g)));
    for (name, colour) in [("apple", APPLE[1]), ("pear", PEAR[1]), ("plum", PLUM[1])] {
        pairs.extend(GROUNDS.iter().map(|&g| (name, colour, "garden", g)));
    }
    pairs
}
