//! Pitch's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! Every club wears two kit colours, indices into [`KIT_COLORS`] (named
//! like `pitch_core::teams::COLORS`, in the same order); the park changes
//! with the home team's grass or turf and with day or night ([`Park`]).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The colours a kit can use, by name, in the order of
/// `pitch_core::teams::COLORS` (a test checks the names match).
pub const KIT_COLORS: [(&str, Rgb); 31] = [
    ("GREY", GREY),
    ("SILVER", SILVER),
    ("WHITE", WHITE),
    ("NAVY", NAVY),
    ("BLUE", BLUE),
    ("AZURE", AZURE),
    ("SKY", SKY),
    ("ICE", ICE),
    ("INDIGO", INDIGO),
    ("LAVENDER", LAVENDER),
    ("PURPLE", PURPLE),
    ("MAGENTA", MAGENTA),
    ("ORCHID", ORCHID),
    ("MAROON", MAROON),
    ("RED", RED),
    ("SCARLET", SCARLET),
    ("SALMON", SALMON),
    ("RUST", RUST),
    ("COPPER", COPPER),
    ("UMBER", UMBER),
    ("BROWN", BROWN),
    ("GOLD", GOLD),
    ("SAND", SAND),
    ("CREAM", CREAM),
    ("FOREST", FOREST),
    ("GREEN", GREEN),
    ("LEAF", LEAF),
    ("LIME", LIME),
    ("SLATE", SLATE),
    ("TEAL", TEAL),
    ("MINT", MINT),
];

/// A kit's jersey and trim colours.
pub fn kit_colors(kit: [u8; 2]) -> (Rgb, Rgb) {
    let color = |i: u8| KIT_COLORS[i as usize % KIT_COLORS.len()].1;
    (color(kit[0]), color(kit[1]))
}

/// A kit as a sprite palette: black outline, jersey, trim.
pub fn kit(kit: [u8; 2]) -> Palette {
    let (jersey, trim) = kit_colors(kit);
    [BLACK, jersey, trim]
}

/// Skin tones, one per batter in the order so the lineup varies.
pub const SKINS: [Palette; 3] = [
    [UMBER, BROWN, SAND],
    [BROWN, SAND, CREAM],
    [RUST, COPPER, SALMON],
];
/// The bat: dark grain, wood, a shine.
pub const BAT: Palette = [UMBER, BROWN, SAND];
/// The ball: seams, leather, white.
pub const BALL: Palette = [RED, SILVER, WHITE];
/// The umpire in dark blue with a grey chest protector.
pub const UMPIRE: Palette = [BLACK, NIGHT, GREY];
/// Bases and chalk.
pub const CHALK: Rgb = WHITE;
/// The infield dirt: dark, mid, light.
pub const DIRT: Palette = [UMBER, BROWN, SAND];
/// The banner plates: calls and big plays.
pub const PLATE: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
pub const BIG_PLATE: Palette = [MAROON, RED, GOLD];
/// The PITCH logo: white to gold letters, a maroon outline.
pub const LOGO: Logo = Logo {
    rows: [WHITE, WHITE, CREAM, CREAM, GOLD, GOLD, SAND],
    outline: MAROON,
    shadow: BLACK,
};

/// The colours of a park for one game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Park {
    /// Sky from the top down.
    pub sky: [Rgb; 3],
    /// Crowd colours: the stands, then shirts.
    pub stands: Rgb,
    pub crowd: [Rgb; 4],
    /// Two grass shades for the mown stripes (turf: the same).
    pub grass: [Rgb; 2],
    /// The infield dirt.
    pub dirt: Palette,
    /// Foul ground.
    pub foul: Rgb,
}

/// The park for a day or night game, on grass or turf.
pub fn park(night: bool, turf: bool) -> Park {
    let grass = match (night, turf) {
        (false, false) => [GREEN, LEAF],
        (false, true) => [GREEN, GREEN],
        (true, false) => [FOREST, GREEN],
        (true, true) => [FOREST, FOREST],
    };
    if night {
        Park {
            sky: [SPACE, DUSK, MIDNIGHT],
            stands: DUSK,
            crowd: [NIGHT, STAR_FAR, DIM, SALMON],
            grass,
            dirt: [UMBER, BROWN, BROWN],
            foul: FOREST,
        }
    } else {
        Park {
            sky: [AZURE, SKY, ICE],
            stands: SLATE,
            crowd: [SILVER, SALMON, GOLD, WHITE],
            grass,
            dirt: DIRT,
            foul: if turf { FOREST } else { GREEN },
        }
    }
}

/// Every sub-palette, for the test that they are master colours.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all: Vec<Palette> = (0..KIT_COLORS.len() as u8).map(|c| kit([c, c])).collect();
    all.extend(SKINS);
    all.extend([BAT, BALL, UMPIRE, DIRT, PLATE, BIG_PLATE]);
    all.push([LOGO.rows[0], LOGO.rows[2], LOGO.rows[4]]);
    all.push([LOGO.rows[6], LOGO.outline, LOGO.shadow]);
    for night in [false, true] {
        for turf in [false, true] {
            let p = park(night, turf);
            all.push(p.sky);
            all.push([p.stands, p.crowd[0], p.crowd[1]]);
            all.push([p.crowd[2], p.crowd[3], p.foul]);
            all.push([p.grass[0], p.grass[1], CHALK]);
            all.push(p.dirt);
        }
    }
    all
}
