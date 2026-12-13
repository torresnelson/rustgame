//! Rocks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! An actor stacks up to two layers (the collection kit's budgets): the
//! ship's hull and its trim, a rock's body and its craters and glints.

use rocks_core::Size;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The ship's hull: blue shadow, sky plates, ice where the light falls:
/// the brightest thing on the field after the shots.
pub const SHIP: Palette = [AZURE, SKY, ICE];
/// The ship's trim: scarlet engine glow, a navy canopy, a white glint.
pub const SHIP_TRIM: Palette = [SCARLET, NAVY, WHITE];
/// The thrust flame.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The ship's shots: a white core with sky arms.
pub const SHOT: Palette = [AZURE, SKY, WHITE];
/// The shield ring while a new ship cannot be hit.
pub const SHIELD: Palette = [NAVY, AZURE, ICE];
/// A far planet behind the belt, dim so it stays behind.
pub const PLANET: Palette = [DUSK, MIDNIGHT, INDIGO];

/// A rock's body: big ones dusty brown, medium ones cold grey stone,
/// small ones hot red, so each size reads at a glance (and by value,
/// not hue alone: the medium ones are the coolest, the small the
/// warmest). The lit faces are pale (cream on the warm rocks, ice on
/// the cold one), well above the ship's sky hull in grey, so the ship
/// never melts into a rock's light (1.5:1 or more, `grey_pairs`).
pub const ROCK_LARGE: Palette = [RUST, BROWN, CREAM];
pub const ROCK_MEDIUM: Palette = [SLATE, GUNMETAL, ICE];
pub const ROCK_SMALL: Palette = [MAROON, RED, CREAM];

/// A rock's second layer: the deep floor of its craters (`a`) and its
/// glint (`c`); `b` repeats the body's mid.
pub const ROCK_LARGE_DETAIL: Palette = [RUST, BROWN, WHITE];
pub const ROCK_MEDIUM_DETAIL: Palette = [NIGHT, GUNMETAL, WHITE];
pub const ROCK_SMALL_DETAIL: Palette = [RUST, RED, WHITE];

/// A rock's body colours by size.
#[cfg(test)]
pub fn rock(size: Size) -> Palette {
    match size {
        Size::Large => ROCK_LARGE,
        Size::Medium => ROCK_MEDIUM,
        Size::Small => ROCK_SMALL,
    }
}

/// The points a broken rock pops up in: the light of its own colours.
pub fn pop(size: Size) -> Rgb {
    match size {
        Size::Large => SAND,
        Size::Medium => SILVER,
        Size::Small => SALMON,
    }
}

/// A rock going to dust: a cream flash, sand and brown grit, umber and
/// night smoke, chips of the rock flying.
pub const DUST: BlastTones = BlastTones {
    flash: [SAND, CREAM, WHITE],
    hot: [BROWN, SAND, CREAM],
    cool: [UMBER, BROWN, SAND],
    smoke: [NIGHT, GUNMETAL, GREY],
    debris: [UMBER, BROWN, SAND],
    debris_cool: [UMBER, UMBER, BROWN],
};

/// The tones things on the field stand on: deep space and the nebula's
/// haze and heart.
#[cfg(test)]
pub const GROUNDS: [Rgb; 3] = [SPACE, DUSK, DEEP_VIOLET];

/// The ROCKS logo: cream to copper from the top, an umber outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, BROWN, COPPER, COPPER],
    outline: UMBER,
    shadow: BLACK,
};

/// Banner plates: a wave in deep blue, an extra ship in green.
pub const PLATE_WAVE: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE_LIFE: Palette = [FOREST, GREEN, LEAF];

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The ship's hull against every rock and everything it flies across,
/// for `cvd::check_grey_pairs` (1.5:1 in plain grey). A rock counts
/// with its body and its lit face: lit from the top left, the lit face
/// is a wide crescent, as wide as the ship, so a ship over a rock's
/// light must not melt into it. Space, the nebula and the planet are
/// the grounds.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let ship = SHIP[1];
    let mut pairs = vec![
        ("ship", ship, "large rock", ROCK_LARGE[1]),
        ("ship", ship, "large rock lit", ROCK_LARGE[2]),
        ("ship", ship, "medium rock", ROCK_MEDIUM[1]),
        ("ship", ship, "medium rock lit", ROCK_MEDIUM[2]),
        ("ship", ship, "small rock", ROCK_SMALL[1]),
        ("ship", ship, "small rock lit", ROCK_SMALL[2]),
        ("ship", ship, "planet", PLANET[1]),
        ("ship", ship, "planet lit", PLANET[2]),
    ];
    pairs.extend(GROUNDS.iter().map(|&g| ("ship", ship, "space", g)));
    pairs
}

/// Every colour the game draws with outside its registered art, by name
/// (for the master-colour check).
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let mut colors = Vec::new();
    let mut add = |name: &'static str, palette: &[Rgb]| {
        colors.extend(palette.iter().map(|&c| (name, c)));
    };
    add("FLAME", &FLAME);
    add("SHIELD", &SHIELD);
    add("PLANET", &PLANET);
    add("GROUNDS", &GROUNDS);
    add("LOGO", &LOGO.rows);
    add("PLATE_WAVE", &PLATE_WAVE);
    add("PLATE_LIFE", &PLATE_LIFE);
    for tones in [DUST.flash, DUST.hot, DUST.cool, DUST.smoke, DUST.debris] {
        add("DUST", &tones);
    }
    for size in Size::ALL {
        add("POP", &[pop(size)]);
    }
    colors
}
