//! Tanks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left,
//! the dark step leaning blue or purple and the light one warm.
//!
//! Value first: the tanks' bodies (sky and salmon) are the light middle
//! of the field, the grass a step darker, the shells a dark magenta rim
//! round a white core inside a black keyline, so each reads apart in
//! plain grey (`grey_pairs`, in tests). Magenta and purple are the shells'
//! alone ([`DANGER`]). Player one's tank is blue, player two's (or the
//! computer's) salmon, and the two differ by shape as well.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The grass: dusk shade under the tufts, grass, teal blade tips.
pub const GRASS: Palette = [DUSK, FOREST, TEAL];
/// The brick walls' tops: the shadowed edge and joints, brick, the lit
/// edge.
pub const BRICK: Palette = [RUST, SAND, CREAM];
/// The mortar between the courses.
pub const MORTAR: Rgb = BRONZE;
/// Each tank's hull and tracks, by player.
pub const HULLS: [Palette; 2] = [[NAVY, SKY, ICE], [MAROON, SALMON, CREAM]];
/// Each tank's turret and gun, a step lighter than its hull.
pub const TURRETS: [Palette; 2] = [[BLUE, ICE, WHITE], [RUST, CREAM, WHITE]];
/// A burnt-out tank: hull, then turret (a palette swap of the live one).
pub const WRECK: [Palette; 2] = [[BLACK, NIGHT, GUNMETAL], [BLACK, GUNMETAL, GREY]];
/// The flash at a muzzle.
pub const MUZZLE: Palette = [SCARLET, GOLD, WHITE];
/// A shell in flight: purple shade, magenta rim, white-hot core.
pub const SHELL: Palette = [PURPLE, MAGENTA, WHITE];
/// The shells' reserved hues: no other art on the field wears them.
pub const DANGER: [Rgb; 2] = [PURPLE, MAGENTA];
/// Brick chips off a wall where a shell turns.
pub const CHIPS: Palette = [RUST, SAND, CREAM];
/// Smoke rising from a wreck.
pub const SMOKE: Palette = [NIGHT, GUNMETAL, GREY];
/// A tank going up.
pub const FIRE: BlastTones = sandbox_ui::pixel::blast::RETRO_FIRE;
/// Round wins in the HUD: won and still to win.
pub const MEDAL: Palette = [BROWN, GOLD, CREAM];
pub const NO_MEDAL: Palette = [DUSK, NIGHT, DIM];
/// Banner plates: a violet band with a lavender edge, unlike any wall.
pub const PLATE: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
/// The TANKS logo: brass letters, graded light to dark, an umber
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, GOLD, BROWN, BROWN],
    outline: UMBER,
    shadow: BLACK,
};

/// Every tone of the ground a tank or a shell crosses: grass, its shade
/// and blade tips, and the walls' black shadow.
#[cfg(test)]
pub const GROUNDS: [Rgb; 4] = [FOREST, DUSK, TEAL, BLACK];

/// The pairs a player must tell apart at a glance in plain grey (WCAG
/// luminance, `cvd::check_grey_pairs`, 1.5:1): each tank's body against
/// a shell's rim and core, the only hazard, and against every ground it
/// drives over. The two tanks part by shape (round turret and one gun,
/// square turret and two) and by hue, not by value.
#[cfg(test)]
pub fn grey_pairs() -> Vec<(&'static str, Rgb, &'static str, Rgb)> {
    let mut pairs = Vec::new();
    for (tank, body) in [("p1 body", HULLS[0][1]), ("p2 body", HULLS[1][1])] {
        pairs.push((tank, body, "shell rim", SHELL[1]));
        pairs.push((tank, body, "shell core", SHELL[2]));
        for (name, ground) in ["grass", "shade", "blade", "shadow"]
            .into_iter()
            .zip(GROUNDS)
        {
            pairs.push((tank, body, name, ground));
        }
    }
    pairs
}

/// Every named colour, for the test that they are master colours.
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let mut all = vec![("mortar", MORTAR)];
    let palettes = [
        ("grass", GRASS),
        ("brick", BRICK),
        ("p1 hull", HULLS[0]),
        ("p2 hull", HULLS[1]),
        ("p1 turret", TURRETS[0]),
        ("p2 turret", TURRETS[1]),
        ("wreck hull", WRECK[0]),
        ("wreck turret", WRECK[1]),
        ("muzzle", MUZZLE),
        ("shell", SHELL),
        ("chips", CHIPS),
        ("smoke", SMOKE),
        ("medal", MEDAL),
        ("no medal", NO_MEDAL),
        ("plate", PLATE),
    ];
    for (name, palette) in palettes {
        all.extend(palette.map(|c| (name, c)));
    }
    all.extend(LOGO.rows.map(|c| ("logo", c)));
    all.push(("logo outline", LOGO.outline));
    all
}
