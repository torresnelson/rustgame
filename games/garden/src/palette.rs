//! Garden's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left. The
//! gnome-bot is cool blue, the vine worm green with a gold flower on its
//! head, each creature keeps its own colours, and the toadstools change
//! colour every wave; a poisoned one turns the snail's purple.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::Blast;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The gnome-bot: navy outline, azure coat and hat, ice beard and lights.
pub const BOT: Palette = [NAVY, AZURE, ICE];
/// Its seed shots: a white tip on a gold seed.
pub const SEED: Palette = [BROWN, GOLD, WHITE];
/// The vine worm's body, and its head's leafy bulb.
pub const VINE: Palette = [FOREST, GREEN, LIME];
pub const BULB: Palette = [FOREST, LEAF, MINT];
/// The flower on the head, and the eyes.
pub const FLOWER: Palette = [BROWN, GOLD, CREAM];
pub const EYES: Palette = [BLACK, SILVER, WHITE];
/// The jumper (a cricket), the dropper (a seed beetle) and the crosser
/// (a snail: its shell, then its body).
pub const CRICKET: Palette = [SLATE, TEAL, MINT];
pub const BEETLE: Palette = [RUST, COPPER, SAND];
pub const SHELL: Palette = [PURPLE, MAGENTA, ORCHID];
pub const SNAIL: Palette = [UMBER, SAND, CREAM];

/// Toadstool caps, one scheme per wave, round and round.
pub const CAPS: [Palette; 6] = [
    [MAROON, RED, SALMON],
    [RUST, COPPER, SAND],
    [SLATE, TEAL, MINT],
    [BROWN, GOLD, CREAM],
    [NAVY, BLUE, SKY],
    [INDIGO, LAVENDER, ICE],
];
/// A poisoned cap: the snail's purple.
pub const POISON: Palette = [PURPLE, MAGENTA, ORCHID];
/// Toadstool stems and spots.
pub const STEM: Palette = [UMBER, SAND, CREAM];

/// The caps of a wave (0 is the first).
pub fn caps(wave: u32) -> Palette {
    CAPS[wave as usize % CAPS.len()]
}

/// The soil: dark earth, furrows in the patch, and the pebbles.
pub const SOIL: [Rgb; 3] = [BLACK, UMBER, BROWN];
/// The fence along the top of the patch.
pub const FENCE: Palette = [UMBER, BROWN, SAND];
/// Grass tufts on the field, darker than anything you can hit.
pub const TUFT: [Rgb; 2] = [SLATE, FOREST];

/// A segment bursting into leaves.
pub const LEAVES: Blast = Blast {
    hot: [FOREST, LIME, WHITE],
    cool: [SLATE, GREEN, LEAF],
    sparks: [LIME, GREEN],
    pieces: 6,
};

/// The GARDEN logo: cream to toadstool red from the top, a maroon outline
/// and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SALMON, SALMON, RED, RED],
    outline: MAROON,
    shadow: BLACK,
};

/// Banner plates: a new wave in green, an extra life in gold, a hit in red.
pub const PLATE_WAVE: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_LIFE: Palette = [BROWN, GOLD, CREAM];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 23] = [
    BOT, SEED, VINE, BULB, FLOWER, EYES, CRICKET, BEETLE, SHELL, SNAIL, CAPS[0], CAPS[1], CAPS[2],
    CAPS[3], CAPS[4], CAPS[5], POISON, STEM, SOIL, FENCE, PLATE_WAVE, PLATE_LIFE, PLATE_HIT,
];
