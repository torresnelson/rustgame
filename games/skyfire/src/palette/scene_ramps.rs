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
use sandbox_ui::pixel::ramp::{
    BRONZE, CHROME, CRIMSON, DECK, EMBER, GILT, GLASS, GOLD, PLATE, Ramp, SKY, SMOKE, STEEL, TEAL,
    THORN, TOXIC, WHITE,
};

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

/// A dock's exit beacon: a plate steel pad, its lamps toxic green (the
/// old beacon's green, LEAVE's lime beside it).
pub const EXIT_BEACON: Inks = [PLATE, TOXIC, TOXIC];

/// A route card's icon by its node (`hibit_scene::NODE_*`): fights
/// warm, docks cool or gold; the body's ramp, then its accent's.
pub const NODE_PATROL: Inks = [CRIMSON, STEEL, STEEL];
pub const NODE_HARD: Inks = [BRONZE, GOLD, GOLD];
pub const NODE_NEST: Inks = [THORN, CRIMSON, CRIMSON];
pub const NODE_TREASURE: Inks = [GOLD, BRONZE, BRONZE];
pub const NODE_SHOP: Inks = [TEAL, GOLD, GOLD];
pub const NODE_DERELICT: Inks = [SMOKE, BRONZE, BRONZE];
pub const NODE_REPAIR: Inks = [GLASS, STEEL, STEEL];
pub const NODE_FINAL: Inks = [PLATE, CRIMSON, CRIMSON];
/// The challenge beacon (`hibit_marks::BEACON_ICON`): a chrome mast,
/// gilt light, an ember heart: the champion's tints.
pub const NODE_BEACON: Inks = [CHROME, GILT, EMBER];

/// The hangar's bay icons: cool glass and steel for "yours", gold (on
/// a crimson ribbon) for a full rack of medals.
pub const MEDAL_METAL: Inks = [CHROME, GLASS, GLASS];
pub const MEDAL_GOLD: Inks = [GOLD, CRIMSON, CRIMSON];
pub const LOG_BARS: Inks = [GLASS, STEEL, STEEL];
pub const SETUP_SPEAKER: Inks = [CHROME, GLASS, GLASS];
pub const DAILY_PAGE: Inks = [STEEL, GLASS, GOLD];
pub const CHART_ROUTE: Inks = [GLASS, STEEL, STEEL];
/// A win's chevron on the launch deck.
pub const WIN_MARK: Inks = [GLASS, GLASS, GLASS];
/// The pinned goal's flag: a gold pennant, a steel pole.
pub const GOAL_FLAG: Inks = [GOLD, STEEL, STEEL];
/// An earned medal's disc.
pub const DISC_GOLD: Inks = [GOLD, GOLD, GOLD];

/// A bay's sign plate (the shape of a banner's plate): a smooth body,
/// a lit rim and the mid line under it. WHITE (or DIM, shut) reads
/// 4.5:1 on its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign {
    pub body: [Rgb; 2],
    pub rim: Rgb,
    pub mid: Rgb,
}

/// A lit bay's sign and a panel's head: deep glass, "yours".
pub const SIGN_LIT: Sign = Sign {
    body: [GLASS[1], GLASS[0]],
    rim: GLASS[5],
    mid: GLASS[3],
};
/// The bay with the keyboard's focus: a white rim.
pub const SIGN_FOCUS: Sign = Sign {
    body: [GLASS[1], GLASS[0]],
    rim: WHITE,
    mid: GLASS[6],
};
/// A shut bay's sign: the night sky, a dim steel rim.
pub const SIGN_SHUT: Sign = Sign {
    body: [SKY[1], SKY[0]],
    rim: STEEL[3],
    mid: STEEL[2],
};

/// A broken shield's shards: GLASS, a step darker for each third of
/// their flight.
pub const SHARD: Inks = [GLASS, GLASS, GLASS];

/// An elite's pip by its kind: armour chrome, a ward glass, a gunner
/// crimson (each its own shape too).
pub const PIP_ARMOURED: Inks = [CHROME, CHROME, CHROME];
pub const PIP_SHIELDED: Inks = [GLASS, GLASS, GLASS];
pub const PIP_GUNNER: Inks = [CRIMSON, CRIMSON, CRIMSON];
