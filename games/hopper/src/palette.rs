//! Hopper's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite layer's three as `[dark,
//! mid, light]` ([`Palette`]), lit from the top left. Ramps lean cool in
//! their shadows and warm in their lights where the master allows (the
//! frog runs TEAL to LIME, the carts MAROON to SALMON). The value order is
//! the reading order: the frog brightest, the carts and trains next and
//! warm, barges and crates mid and wooden, the yard (water, ballast,
//! paving, the warehouse wall) dark and calm under it all, so the frog
//! and every hazard keep 3:1 off the ground by body or black keyline.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The clockwork frog's tin shell: teal shadow, leaf body, lime light.
pub const SHELL: Palette = [TEAL, LEAF, LIME];
/// Its trim: black pupils, the brass winding key, white eyes.
pub const TRIM: Palette = [BLACK, GOLD, WHITE];
/// A frog whose mainspring ran down: bare silver tin, the key dulled.
pub const STOPPED: Palette = [GUNMETAL, SILVER, WHITE];
pub const STOPPED_TRIM: Palette = [BLACK, BROWN, GREY];

/// Rail carts: red ore tubs, the danger red the engines share, apart
/// from the wood and gold of what the frog rides.
pub const CART: Palette = [MAROON, RED, SALMON];
/// Iron on every vehicle and lift: wheels, bands, rims, cables.
pub const IRON: Palette = [BLACK, GUNMETAL, SILVER];
/// The little engines: a red boiler and cab ...
pub const ENGINE: Palette = [MAROON, RED, SALMON];
/// ... with brass dome, bands and lamp.
pub const BRASS: Palette = [BROWN, GOLD, CREAM];

/// Barges: a bronze hull and deck boards ...
pub const HULL: Palette = [UMBER, BRONZE, SAND];
/// ... and floating crates in plain boards.
pub const CRATE: Palette = [UMBER, BROWN, SAND];

/// The nests on the lifts: woven twigs, umber in the shade, bronze, and
/// gold where the light catches.
pub const NEST: Palette = [UMBER, BRONZE, GOLD];
/// A lift's lamp: lit over an empty nest, dark over a filled one.
pub const LAMP_ON: Palette = [BLACK, LIME, WHITE];
pub const LAMP_OFF: Palette = [BLACK, STAR_FAR, GUNMETAL];

/// A splash in the canal: deep, spray, foam.
pub const SPLASH: Palette = [SKY, ICE, WHITE];
/// Steam from the engines and the whistle.
pub const STEAM: Palette = [GREY, SILVER, WHITE];
/// Sparks: a hit's clang, gold where a nest fills.
pub const SPARK: Palette = [BROWN, GOLD, WHITE];
/// The points that rise from a filled nest.
pub const POINTS: Rgb = WHITE;

/// The canal: deep troughs, the water, the glints on it.
pub const WATER: Palette = [SPACE, SLATE, TEAL];
/// The rail bed: ballast, its stones, the sleepers.
pub const BALLAST: Palette = [SPACE, DUSK, WINE];
/// The rails: shade under, the iron, the worn top.
pub const RAIL: Palette = [SPACE, STAR_FAR, GUNMETAL];
/// Platforms: joints, slabs, the edge stones.
pub const PAVING: Palette = [MIDNIGHT, NIGHT, STAR_FAR];
/// The warehouse wall behind the lifts: mortar, brick, the girder.
pub const WALL: Palette = [EMBER, WINE, STAR_FAR];

/// Banner plates: good news, a lost frog.
pub const PLATE: Palette = [UMBER, BRONZE, SAND];
pub const PLATE_LOST: Palette = [MAROON, RED, SALMON];
/// The arrows on the hop buttons.
pub const ARROW: Palette = [GREY, SILVER, WHITE];

/// A hit's screen flash: white, then dithered steps down.
pub const FLASH: [Rgb; 3] = [WHITE, CREAM, SALMON];

/// The HOPPER logo: cream to brass from the top, an umber outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, LIME, LIME, LEAF, LEAF, TEAL, TEAL],
    outline: SLATE,
    shadow: BLACK,
};

/// Every tone of the yard under the frog, the carts and the trains.
#[cfg(test)]
pub const GROUNDS: [Rgb; 11] = [
    BLACK, SPACE, DUSK, SLATE, TEAL, UMBER, STAR_FAR, GUNMETAL, MIDNIGHT, NIGHT, WINE,
];

/// The tones of the rail bed under the carts and engines: ballast,
/// stones, sleepers, the rails' iron (the keyline carries them there).
#[cfg(test)]
pub const RAIL_GROUNDS: [Rgb; 5] = [SPACE, DUSK, WINE, GUNMETAL, BLACK];

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 25] = [
    SHELL,
    TRIM,
    STOPPED,
    STOPPED_TRIM,
    CART,
    IRON,
    ENGINE,
    BRASS,
    HULL,
    CRATE,
    NEST,
    LAMP_ON,
    LAMP_OFF,
    SPLASH,
    STEAM,
    SPARK,
    WATER,
    BALLAST,
    RAIL,
    PAVING,
    WALL,
    PLATE,
    PLATE_LOST,
    ARROW,
    [POINTS, POINTS, POINTS],
];

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The frog against what loses it and what it crosses, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey), since hue alone does
/// not part them on a greyscale screen, a dim phone or to a player who
/// reads by value: its shell (LEAF, the widest tone) against the carts'
/// and engines' bodies and lights (what knocks it over, which it must
/// see coming), against the barges' and crates' boards it rides (it
/// must see itself on them), and against every tone of the yard under
/// it; and the carts and engines against the yard, so a hazard is
/// found by value too.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let frog = SHELL[1];
    let mut pairs = vec![
        ("frog", frog, "cart", CART[1]),
        ("frog", frog, "cart shade", CART[0]),
        ("frog", frog, "engine", ENGINE[1]),
        ("frog", frog, "engine shade", ENGINE[0]),
        ("frog", frog, "engine iron", IRON[1]),
        ("frog", frog, "barge", HULL[1]),
        ("frog", frog, "crate", CRATE[1]),
    ];
    for &ground in &GROUNDS {
        pairs.push(("frog", frog, "yard", ground));
    }
    for (name, colour) in [("cart", CART[1]), ("engine", ENGINE[1])] {
        for ground in [SPACE, DUSK, WINE] {
            pairs.push((name, colour, "rail bed", ground));
        }
    }
    pairs
}
