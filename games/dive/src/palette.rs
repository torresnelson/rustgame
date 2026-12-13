//! Dive's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! An actor stacks up to two layers (the collection kit's budgets). The
//! ship is silver with blue trim, the coolest and lightest thing that
//! moves; the swarm is warm or toxic (teal moths, brown and gold wasps,
//! crimson beetle commanders that crack gold when hit), every body at
//! least 1.5:1 off the ship's steel in grey. Ramps shift hue: shadows
//! toward blue or purple where the master palette has a neighbour,
//! lights toward yellow. PURPLE, MAGENTA and
//! ORCHID belong to the enemy bullets alone (`DANGER`). The sky stays
//! dark: every tone behind the swarm is one a body stands out on 3:1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The ship's hull: steel, the lightest thing on the field after a
/// bullet's core.
pub const SHIP: Palette = [GUNMETAL, SILVER, WHITE];
/// Its canopy, wing stripes and nozzles.
pub const SHIP_TRIM: Palette = [NAVY, AZURE, SKY];
/// The engine flames under it.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The ship's shots: a white tip on a sky blue needle.
pub const SHOT: Palette = [AZURE, SKY, WHITE];

/// A moth's glowing wings, and its furry body.
pub const MOTH_WINGS: Palette = [SLATE, TEAL, MINT];
pub const MOTH: Palette = [SLATE, BROWN, CREAM];
/// A wasp's striped body, and its wings.
pub const WASP: Palette = [UMBER, BROWN, GOLD];
pub const WASP_WINGS: Palette = [UMBER, SILVER, WHITE];
/// A beetle's crimson wing cases, its pincers, eyes and legs, and the
/// gold glowing through the cracks of one hit once.
pub const BEETLE: Palette = [MAROON, RED, SALMON];
pub const BEETLE_DETAIL: Palette = [UMBER, GOLD, WHITE];
pub const CRACKS: Palette = [UMBER, GOLD, CREAM];

/// Enemy bullets: a white-hot core in a magenta glow with a purple rim.
/// Round, small and the only things in these hues.
pub const BULLET: Palette = [PURPLE, MAGENTA, WHITE];
/// The hues only the enemy bullets wear (`check_reserved`).
#[cfg(test)]
pub const DANGER: [Rgb; 3] = [PURPLE, MAGENTA, ORCHID];

/// The sky from the top down, darkest first, seams dithered.
pub const SKY_BANDS: [Rgb; 3] = [SPACE, DUSK, MIDNIGHT];
/// Far gas clouds drifting by, dithered over the sky.
pub const NEBULA: [Rgb; 2] = [DEEP_VIOLET, WINE];
/// The planets far behind, one a stage in turn: a violet giant with a
/// ring, a rust world with a small moon. None lighter than MIDNIGHT or
/// WINE, so the swarm keeps 3:1 over them. The giant's middle is no sky
/// band's tone (DUSK vanished into its band and split the disc in two);
/// its night side sinks into the dark sky and its lit edge warms to WINE.
pub const GIANT: Palette = [SPACE, DEEP_VIOLET, WINE];
pub const RING: Palette = [DUSK, MIDNIGHT, DEEP_VIOLET];
pub const RUST_WORLD: Palette = [SPACE, EMBER, WINE];
pub const MOON: Palette = [SPACE, DUSK, MIDNIGHT];

/// The tones the swarm and the bullets fly over: the sky's bands, the
/// gas clouds and the planets.
#[cfg(test)]
pub const GROUNDS: [Rgb; 6] = [SPACE, DUSK, MIDNIGHT, DEEP_VIOLET, WINE, EMBER];

/// An insect shot down: a cream flash, a gold and copper burst, dusk
/// smoke.
pub const POP: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [COPPER, GOLD, CREAM],
    cool: [RUST, COPPER, GOLD],
    smoke: [DUSK, MIDNIGHT, NIGHT],
    debris: [UMBER, BROWN, GOLD],
    debris_cool: [UMBER, UMBER, BROWN],
};

/// A beetle's shell bursting: crimson shards and copper fire.
pub const SHELL_POP: BlastTones = BlastTones {
    flash: [SAND, CREAM, WHITE],
    hot: [COPPER, SAND, CREAM],
    cool: [RUST, COPPER, SAND],
    smoke: [DUSK, MIDNIGHT, NIGHT],
    debris: [MAROON, RED, SALMON],
    debris_cool: [WINE, MAROON, RED],
};

/// The ship going up: a blue-white flash, its metal flying.
pub const ION: BlastTones = BlastTones {
    flash: [SKY, ICE, WHITE],
    hot: [AZURE, SKY, ICE],
    cool: [NAVY, BLUE, AZURE],
    smoke: [NIGHT, GUNMETAL, GREY],
    debris: [GUNMETAL, SILVER, WHITE],
    debris_cool: [NIGHT, GUNMETAL, SILVER],
};

/// Sparks off a beetle's shell when a shot cracks it.
pub const SHELL_SPARKS: Palette = [GOLD, CREAM, WHITE];

/// The DIVE logo: ice to blue from the top, a navy outline and a black
/// drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, ICE, SKY, SKY, AZURE, BLUE],
    outline: NAVY,
    shadow: BLACK,
};

/// The points a big kill pops up in.
pub const POINTS: Rgb = GOLD;

/// Banner plates: a stage in indigo, a bonus stage in gold, a hit in red,
/// an extra ship in green.
pub const PLATE_STAGE: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE_BONUS: Palette = [UMBER, BROWN, GOLD];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];
pub const PLATE_LIFE: Palette = [FOREST, GREEN, LEAF];

/// Every colour the game draws with outside its registered art, by name
/// (for the master-colour check).
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let mut colors = Vec::new();
    let mut add = |name: &'static str, palette: &[Rgb]| {
        colors.extend(palette.iter().map(|&c| (name, c)));
    };
    add("SKY_BANDS", &SKY_BANDS);
    add("NEBULA", &NEBULA);
    add("GIANT", &GIANT);
    add("RING", &RING);
    add("RUST_WORLD", &RUST_WORLD);
    add("MOON", &MOON);
    add("GROUNDS", &GROUNDS);
    add("SHELL_SPARKS", &SHELL_SPARKS);
    add("LOGO", &LOGO.rows);
    add("POINTS", &[POINTS]);
    add("PLATE_STAGE", &PLATE_STAGE);
    add("PLATE_BONUS", &PLATE_BONUS);
    add("PLATE_HIT", &PLATE_HIT);
    add("PLATE_LIFE", &PLATE_LIFE);
    for tones in [POP, SHELL_POP, ION] {
        for p in [
            tones.flash,
            tones.hot,
            tones.cool,
            tones.smoke,
            tones.debris,
            tones.debris_cool,
        ] {
            add("BLAST", &p);
        }
    }
    colors
}

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The ship's steel against every hazard and every sky tone, for
/// `cvd::check_grey_pairs` (1.5:1 in plain grey): hue alone does not
/// part ship from swarm on a greyscale screen, a dim phone or to a
/// player who reads by value. Each insect counts by its widest tones
/// (the moth's wings and body, the wasp's and the beetle's bodies), the
/// bullets by their rim, and every backdrop tone as a ground.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let ship = SHIP[1];
    let mut pairs = vec![
        ("ship", ship, "moth", MOTH_WINGS[1]),
        ("ship", ship, "moth body", MOTH[1]),
        ("ship", ship, "wasp", WASP[1]),
        ("ship", ship, "beetle", BEETLE[1]),
        ("ship", ship, "bullet", BULLET[1]),
    ];
    pairs.extend(GROUNDS.iter().map(|&g| ("ship", ship, "sky", g)));
    pairs
}
