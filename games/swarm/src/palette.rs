//! Swarm's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! An actor stacks up to two layers (the collection kit's budgets). The
//! garden's defender is cool blue and silver; the bugs are warm (gold
//! wasps, copper beetles, red mites); the queen moth is violet with a
//! gold body; the hedges are green. PURPLE and MAGENTA belong to the
//! bugs' acid drops alone (`DANGER`).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sprayer's tank: ice blue, the brightest cool thing on the field
/// and lighter than any bug even to colour-blind eyes.
pub const SPRAYER: Palette = [SKY, ICE, WHITE];
/// The sprayer's nozzle, band, gauge and wheels.
pub const SPRAYER_TRIM: Palette = [GUNMETAL, SILVER, WHITE];
/// The sprayer's jets: a white head on a sky stream.
pub const SHOT: Palette = [AZURE, SKY, WHITE];

/// A wasp's striped body (brown and gold, darker than the sprayer's
/// sky blue even to colour-blind eyes) and its wings.
pub const WASP: Palette = [UMBER, BROWN, GOLD];
pub const WASP_WINGS: Palette = [GREY, SILVER, WHITE];
/// A beetle's copper shell, and its seam, collar and glints.
pub const BEETLE: Palette = [RUST, COPPER, SAND];
pub const BEETLE_DETAIL: Palette = [UMBER, COPPER, WHITE];
/// A mite's red body, and its eyes.
pub const MITE: Palette = [MAROON, RED, SALMON];
pub const MITE_EYES: Palette = [BLACK, MAROON, WHITE];
/// The queen moth's wings, and her furry body, feelers and eyespots.
pub const QUEEN_WINGS: Palette = [INDIGO, LAVENDER, ICE];
pub const QUEEN: Palette = [BROWN, GOLD, CREAM];

/// The bugs' acid drops: a white-hot core in a magenta drop with a
/// purple rim. Round, small and the only things in these hues.
pub const DROP: Palette = [PURPLE, MAGENTA, WHITE];
/// The hues only the drops wear (`check_reserved`).
#[cfg(test)]
pub const DANGER: [Rgb; 2] = [PURPLE, MAGENTA];

/// Hedge leaves: deep shade, leaf, sunlit edges.
pub const LEAVES: Palette = [FOREST, LEAF, LIME];
/// Where a hedge was chewed: bare twigs.
pub const TWIGS: Palette = [UMBER, BROWN, SAND];
/// The lawn on top of the ground, then the soil and its pebbles.
pub const GRASS: Palette = [FOREST, GREEN, LEAF];
pub const SOIL: Palette = [BLACK, UMBER, BROWN];

/// The night sky from the top down, darkest first. Every tone behind
/// the swarm is either this dark (a bug's body stands out 3:1) or as
/// light as the moon (its black keyline does): none in between.
pub const SKY_BANDS: [Rgb; 3] = [SPACE, DUSK, MIDNIGHT];
/// The moon behind the swarm: grey, the one light in the sky.
pub const MOON: Palette = [GUNMETAL, DIM, GREY];
/// The far trees and the garden fence, dark against the sky.
pub const TREES: Rgb = DUSK;
pub const FENCE: Palette = [BLACK, SPACE, DUSK];

/// A bug squashed: a cream flash, gold and brown goo, dusk smoke.
pub const SQUASH: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [BROWN, GOLD, CREAM],
    cool: [UMBER, BROWN, GOLD],
    smoke: [DUSK, MIDNIGHT, NIGHT],
    debris: [UMBER, BROWN, GOLD],
    debris_cool: [UMBER, UMBER, BROWN],
};

/// The sprayer bursting: a white splash, sky and blue water, its metal
/// flying.
pub const SPLASH: BlastTones = BlastTones {
    flash: [SKY, ICE, WHITE],
    hot: [AZURE, SKY, ICE],
    cool: [BLUE, AZURE, SKY],
    smoke: [NIGHT, GUNMETAL, GREY],
    debris: [GUNMETAL, SILVER, WHITE],
    debris_cool: [NIGHT, GUNMETAL, SILVER],
};

/// The tones the bugs and drops fly over: the sky's bands, the moon and
/// the hedge leaves.
#[cfg(test)]
pub const GROUNDS: [Rgb; 7] = [SPACE, DUSK, MIDNIGHT, GUNMETAL, DIM, GREY, LEAF];

/// The SWARM logo: cream to copper from the top like a wasp's stripes,
/// an umber outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: UMBER,
    shadow: BLACK,
};

/// The points the queen pops up in.
pub const QUEEN_POINTS: Rgb = GOLD;

/// Banner plates: a new wave in leaf green, an extra sprayer in sky
/// blue, a sting in red with stripes.
pub const PLATE_WAVE: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_LIFE: Palette = [NAVY, AZURE, SKY];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];

/// Every colour the game draws with outside its registered art, by name
/// (for the master-colour check).
#[cfg(test)]
pub fn named() -> Vec<(&'static str, Rgb)> {
    let mut colors = Vec::new();
    let mut add = |name: &'static str, palette: &[Rgb]| {
        colors.extend(palette.iter().map(|&c| (name, c)));
    };
    add("TWIGS", &TWIGS);
    add("GRASS", &GRASS);
    add("SOIL", &SOIL);
    add("SKY_BANDS", &SKY_BANDS);
    add("MOON", &MOON);
    add("TREES", &[TREES]);
    add("FENCE", &FENCE);
    add("GROUNDS", &GROUNDS);
    add("LOGO", &LOGO.rows);
    add("QUEEN_POINTS", &[QUEEN_POINTS]);
    add("PLATE_WAVE", &PLATE_WAVE);
    add("PLATE_LIFE", &PLATE_LIFE);
    add("PLATE_HIT", &PLATE_HIT);
    for tones in [SQUASH, SPLASH] {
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
