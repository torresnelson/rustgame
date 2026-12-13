//! Bricks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each layer's three as `[dark, mid,
//! light]` ([`Palette`]), lit from the top left. The enamel ramps shift
//! hue: shadows toward blue or purple, lights toward yellow, about 15
//! to 35 degrees a step. The sled is brass and copper, the ball white
//! hot (the lightest thing on the field, with a black keyline), the
//! workshop wall behind dark and calm: every tone of it is one the ball
//! and the sled keep 3:1 on.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The tiles' enamels per row, top first.
pub const ROWS: [Palette; 7] = [
    [PURPLE, RED, SALMON],
    [RUST, COPPER, GOLD],
    [COPPER, GOLD, CREAM],
    [TEAL, GREEN, LIME],
    [INDIGO, BLUE, SKY],
    [INDIGO, LAVENDER, ORCHID],
    [SLATE, TEAL, MINT],
];

/// A tile's body in row `row`'s enamel and its detail layer: black
/// cracks, gunmetal straps, the glaze's and the rivets' white spark.
pub const fn tile(row: usize) -> (Palette, Palette) {
    (ROWS[row % ROWS.len()], STRAP)
}

/// A tough tile's iron straps: black shade, gunmetal, white rivets (and
/// the black of the cracks).
pub const STRAP: Palette = [BLACK, GUNMETAL, WHITE];

/// The cast-iron block that never breaks, and its rivets.
pub const IRON: Palette = [NIGHT, GUNMETAL, SILVER];
pub const IRON_TRIM: Palette = [BLACK, NIGHT, WHITE];

/// The sled: a brass hull, copper bumpers, firebox and jets.
pub const HULL: Palette = [RUST, GOLD, CREAM];
pub const COPPER_TRIM: Palette = [MAROON, COPPER, SAND];
/// Brass sparks off the sled when the ball bounces.
pub const BRASS_SPARKS: Palette = [BROWN, GOLD, CREAM];

/// The ball: white hot, ice on its shaded side, a lavender rim (the
/// shade leans to violet); its trail cools through the blues.
pub const BALL: Palette = [LAVENDER, ICE, WHITE];
pub const TRAIL: [Rgb; 3] = [NAVY, AZURE, SKY];

/// The ball lost below the sled: a cold fizzle.
pub const FIZZLE: BlastTones = BlastTones {
    flash: [SKY, ICE, WHITE],
    hot: [AZURE, SKY, ICE],
    cool: [NAVY, AZURE, SKY],
    smoke: [SPACE, DUSK, NIGHT],
    debris: [AZURE, SKY, ICE],
    debris_cool: [NAVY, AZURE, SKY],
};

/// A cleared wall's flash: white, then cream and gold dithered.
pub const FLASH: [Rgb; 3] = [WHITE, CREAM, GOLD];

/// The points a hit pops up in.
pub const POINTS: Rgb = CREAM;

/// The backdrop of each level, darker than anything you can hit.
pub const BACKDROPS: [Palette; 4] = [
    [SPACE, DUSK, MIDNIGHT],
    [BLACK, SPACE, SLATE],
    [SPACE, DUSK, DEEP_VIOLET],
    [BLACK, SPACE, NIGHT],
];

/// Every tone of the wall behind the play.
#[cfg(test)]
pub const GROUNDS: [Rgb; 7] = [BLACK, SPACE, DUSK, MIDNIGHT, SLATE, DEEP_VIOLET, NIGHT];

/// Banner plates: good news on copper, a lost ball red.
pub const PLATE_GOOD: Palette = [UMBER, RUST, COPPER];
pub const PLATE_BAD: Palette = [MAROON, RED, SALMON];

/// The BRICKS logo: cast brass, white hot at the top to copper at the
/// bottom, a maroon outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, CREAM, CREAM, GOLD, GOLD, SAND, COPPER],
    outline: MAROON,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = vec![
        IRON,
        IRON_TRIM,
        HULL,
        COPPER_TRIM,
        BRASS_SPARKS,
        BALL,
        TRAIL,
        FLASH,
        PLATE_GOOD,
        PLATE_BAD,
    ];
    all.extend(ROWS);
    all.push(STRAP);
    all.extend(BACKDROPS);
    for p in [
        FIZZLE.flash,
        FIZZLE.hot,
        FIZZLE.cool,
        FIZZLE.smoke,
        FIZZLE.debris,
        FIZZLE.debris_cool,
    ] {
        all.push(p);
    }
    all
}

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The pairs that must part in plain grey (`cvd::check_grey_pairs`,
/// 1.5:1): Bricks has no hazard but losing the ball, so the player's
/// two things are the sled and the ball. The sled's brass against every
/// tone of the wall behind it (it must be found at a glance); the
/// ball's white against every wall tone, every tile's enamel and the
/// iron (it flies among them and must never vanish into one), and
/// against the sled it lands on. Hue alone does not part them on a
/// greyscale screen, a dim phone or to a player who reads by value.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let (sled, ball) = (HULL[1], BALL[2]);
    let mut pairs: Vec<GreyPair> = GROUNDS.iter().map(|&g| ("sled", sled, "wall", g)).collect();
    pairs.extend(GROUNDS.iter().map(|&g| ("ball", ball, "wall", g)));
    pairs.extend(ROWS.iter().map(|r| ("ball", ball, "tile", r[1])));
    pairs.push(("ball", ball, "iron", IRON[1]));
    pairs.push(("ball", ball, "sled", sled));
    pairs
}
