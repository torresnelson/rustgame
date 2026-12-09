//! The hi-bit scene's inks (`plans/claude/ui/skyfire-hibit-look.md`,
//! sections 3 and 6): the sky's line colours by mood, the panels' and
//! plates' fills, the station decks' ramps by theme and the hangar's
//! signs, each named for its role.
//!
//! The sky and the fills are the era's line colours: a few 15-bit stops,
//! one colour a fine row between them (`backdrop::smooth_rows`), never
//! brighter than SKY step 3 (the backdrop's ceiling for the sky).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Inks;
use sandbox_ui::pixel::ramp::{CHROME, DECK, GLASS, GOLD, Ramp, SKY};

/// The calm sky, top to bottom: SKY step 3 down to step 0 (the old
/// four bands, now one colour a fine row).
pub const SKY_CALM: [Rgb; 5] = [SKY[3], (16, 16, 49), SKY[2], SKY[1], SKY[0]];
/// Tense (danger 3 to 5): the top turns violet.
pub const SKY_TENSE: [Rgb; 5] = [(33, 8, 57), (24, 8, 49), (16, 8, 41), SKY[1], (8, 0, 8)];
/// Hot (6 to 8): wine through the middle.
pub const SKY_HOT: [Rgb; 5] = [
    (41, 8, 33),
    (33, 8, 33),
    (24, 0, 24),
    (16, 0, 16),
    (8, 0, 8),
];
/// Fury (9 and 10): an ember top over a wine field.
pub const SKY_FURY: [Rgb; 5] = [(49, 8, 0), (41, 8, 16), (33, 0, 16), (16, 0, 8), (8, 0, 0)];

/// A panel's fill, top to bottom: SKY step 1 to step 0, smooth (DIM
/// text keeps 4.5:1 on every row: SKY step 2 would not).
pub const PANEL: [Rgb; 2] = [SKY[1], SKY[0]];

/// A station's deck: five steps of a ramp, darkest first (seam, shade,
/// plate, lit plate, lip), the whole tile set drawn in symbols `0` to
/// `4`; its lights in the second ramp (`e`). Each theme's steps sit at
/// or under DECK's luminance, step for step, so the backdrop's ceiling
/// and every contrast test hold for all three stations.
/// The outpost: DECK's gunmetal. Steps 0 to 3 (seam to lit plate) stay
/// dark, at or under 0.03 in luminance, where every body of the cast
/// stands 3:1 off them; step 4, the lit lip, is DECK step 4, where the
/// black keyline does. Nothing falls between (the dead band where
/// neither would: `the_cast_stands_out_on_every_deck_and_sky`).
pub const DECK_OUTPOST: Ramp = [
    DECK[0],
    (24, 33, 41),
    DECK[1],
    (33, 49, 57),
    DECK[4],
    DECK[5],
    DECK[6],
    DECK[7],
];
/// The refinery: the same values, warmed toward bronze.
pub const DECK_REFINERY: Ramp = [
    (24, 16, 24),
    (41, 24, 33),
    (49, 33, 33),
    (57, 41, 41),
    (115, 90, 74),
    (140, 115, 99),
    (156, 140, 123),
    (173, 156, 140),
];
/// The fortress: the same values, cooled toward violet.
pub const DECK_FORTRESS: Ramp = [
    (16, 16, 33),
    (24, 24, 49),
    (33, 33, 57),
    (41, 41, 66),
    (90, 90, 123),
    (115, 107, 148),
    (140, 132, 165),
    (165, 156, 181),
];

/// Station tiles draw in symbols `0`-`4`: these steps of the theme's
/// deck ramp.
pub const DECK_STEPS: usize = 5;
/// A light (`e`, at most 2 x 2 field px, square, steady: rule B7) is
/// this step of the theme's light ramp.
pub const LIGHT_STEP: usize = 4;

/// The deck ramps, for the tests.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 3] = [
    ("DECK_OUTPOST", DECK_OUTPOST),
    ("DECK_REFINERY", DECK_REFINERY),
    ("DECK_FORTRESS", DECK_FORTRESS),
];

/// The deck's inks by station: the plate ramp, its lights' ramp (only
/// `LIGHT_STEP` is drawn, as square points).
pub const OUTPOST_INKS: Inks = [DECK_OUTPOST, GLASS, GLASS];
pub const REFINERY_INKS: Inks = [DECK_REFINERY, GOLD, GOLD];
pub const FORTRESS_INKS: Inks = [DECK_FORTRESS, CHROME, CHROME];
