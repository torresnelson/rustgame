//! Shield's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! The cities are teal, the batteries steel with sky-blue bolts and the
//! shields green; each kind of threat keeps its own warm or toxic colours
//! over a dusk sky and red canyon.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;
use shield_core::Kind;

pub use sandbox_ui::pixel::Palette;

/// Cities: teal towers, mint lit edges.
pub const CITY: Palette = [SLATE, TEAL, MINT];
/// Lit windows in the towers.
pub const WINDOW: Palette = [BROWN, GOLD, CREAM];
/// Laser batteries: a steel turret.
pub const BATTERY: Palette = [GREY, SILVER, WHITE];
/// A battery's lens and its bolts left, as pips.
pub const LENS: Palette = [NAVY, AZURE, SKY];
pub const AMMO: Palette = [NAVY, SKY, ICE];
/// Broken towers and turrets.
pub const RUBBLE: Palette = [UMBER, GREY, SILVER];
/// Smoke over rubble.
pub const SMOKE: [Rgb; 2] = [DIM, NIGHT];
/// The sky from the top down to the horizon, and the sunset glow dithered
/// into its bottom.
pub const SKY_BANDS: [Rgb; 4] = [SPACE, DUSK, MIDNIGHT, DEEP_VIOLET];
pub const GLOW: Rgb = MAROON;
/// The mesas against the glow, and the last light on their tops.
pub const MESA: Rgb = SPACE;
pub const MESA_RIM: Rgb = RUST;
/// The pale moon.
pub const MOON: Palette = [NIGHT, DIM, SILVER];
/// The canyon floor: red sand lit on top, dark strata.
pub const GROUND: Palette = [UMBER, RUST, COPPER];
/// A bolt's beam and head, and its aim mark.
pub const BOLT: Palette = [AZURE, SKY, WHITE];
/// A shield: green energy rings.
pub const SHIELD: Palette = [FOREST, GREEN, LIME];
/// A destroyed threat's spark blast: fire.
pub const SPARK: Palette = [SCARLET, GOLD, WHITE];

/// A threat's colours: a falling one's trail runs dark to mid into its
/// head; a crosser's sprite takes all three.
pub fn threat(kind: Kind) -> Palette {
    match kind {
        Kind::Warhead => [RUST, COPPER, SAND],
        Kind::Splitter => [PURPLE, MAGENTA, ORCHID],
        Kind::Fast => [BROWN, GOLD, CREAM],
        Kind::Bomber => [MAROON, RED, SALMON],
        Kind::Satellite => [INDIGO, LAVENDER, WHITE],
    }
}

/// A falling threat's glowing head: its two light colours round a white
/// core.
pub fn head(kind: Kind) -> Palette {
    let [_, mid, light] = threat(kind);
    [mid, light, WHITE]
}

/// The SHIELD logo: lime to green from the top, a forest outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, LIME, LIME, LEAF, LEAF, GREEN, GREEN],
    outline: FOREST,
    shadow: BLACK,
};

/// Banner plates: a wave in canyon brown, a bonus city in green.
pub const PLATE_WAVE: Palette = [UMBER, BROWN, SAND];
pub const PLATE_CITY: Palette = [FOREST, GREEN, LEAF];
