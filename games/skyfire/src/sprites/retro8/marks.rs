//! Retro8 marks and icons: the 31 item icons, the HUD's life, bomb and
//! shield icons and the shield pips, the route nodes, the hangar's bay
//! icons, medals, win marks and goal flag, the fracture and synergy
//! sigils and their rank pip, the assist tag, the beacon icon, the
//! NO-HIT lamp, the armour pip, the SURGE band and the champion crown.
//!
//! Owner: F6 (marks and icons), `plans/claude/skyfire-retro8.md`
//! phase 1. Palettes in `palette::retro8::marks`. They draw through the
//! shared helpers' twin lookup (`sprites::retro8::twin`, dispatched in
//! `game::draw::retro8`); the marks with state (sigils, lamp, tag, band,
//! crown) through `game::draw::retro8::screens`.

use super::{Class, Entry};
use crate::palette::retro8::marks as pal;
use crate::sprites::{hibit_cast, hibit_marks, hibit_r17, hibit_scene};
use skyfire_core::Node;

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

/// The item icons (on their pods, in the CARGO box and the build lists).
/// A power cell with a spark down it.
#[rustfmt::skip]
pub const ICON_FUSION: [&str; 12] = [
    "....cccc....",
    "...cbbbba...",
    "..cbbbbbba..",
    "..cbbcbbba..",
    "..cbccbbba..",
    "..cbbccbba..",
    "..cbbbccba..",
    "..cbbcbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "...abbbba...",
    "....aaaa....",
];

/// A loop of cooling pipe.
#[rustfmt::skip]
pub const ICON_COOLANT: [&str; 12] = [
    "...cccccc...",
    "..cbbbbbba..",
    ".cba....aba.",
    "cba......aba",
    "cb........ba",
    "cb........ba",
    "cb........ba",
    "cb........ba",
    "cbc......aba",
    ".cbc....aba.",
    "..abbbbbba..",
    "...aaaaaa...",
];

/// One big round-nosed slug.
#[rustfmt::skip]
pub const ICON_HEAVY: [&str; 12] = [
    ".....cc.....",
    "....cbba....",
    "...cbbbba...",
    "...cbbbba...",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..aaaaaaaa..",
    "..cbbbbbba..",
    "..aaaaaaaa..",
];

/// Three thin needles.
#[rustfmt::skip]
pub const ICON_NEEDLE: [&str; 12] = [
    "..c...c...c.",
    "..c...c...c.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".ab..ab..ab.",
    ".ab..ab..ab.",
    ".aa..aa..aa.",
    "............",
];

/// A shell bursting into shards.
#[rustfmt::skip]
pub const ICON_SHATTER: [&str; 12] = [
    "c....c....c.",
    ".c...c...c..",
    "..c..b..c...",
    "............",
    "....cbba....",
    "...cbbbba...",
    "cb.cbbbba.ba",
    "...cbbbba...",
    "....abba....",
    "............",
    "..a..b..a...",
    ".a...a...a..",
];

/// A guidance chip with a target eye.
#[rustfmt::skip]
pub const ICON_SEEKER: [&str; 12] = [
    "..b..b..b...",
    ".cccccccccb.",
    ".cbbbbbbbba.",
    "bcbbcccbbbab",
    ".cbcbaacbba.",
    "bcbcaaacbbab",
    ".cbcbaacbba.",
    "bcbbcccbbbab",
    ".cbbbbbbbba.",
    ".abbbbbbbba.",
    ".aaaaaaaaaa.",
    "..b..b..b...",
];

/// Rings spreading out.
#[rustfmt::skip]
pub const ICON_PULSE: [&str; 12] = [
    "...cccccc...",
    "..cb....ba..",
    ".cb.cccc.ba.",
    "cb.cb..ba.ba",
    "c.cb.cc.ba.a",
    "c.c.cbba.a.a",
    "c.c.cbba.a.a",
    "c.ca.aa.aa.a",
    "cb.ca..aa.ba",
    ".cb.aaaa.ba.",
    "..cb....ba..",
    "...aaaaaa...",
];

/// An hourglass.
#[rustfmt::skip]
pub const ICON_DILATOR: [&str; 12] = [
    "cccccccccccc",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...cbbbba...",
    "....cbba....",
    ".....ca.....",
    ".....ca.....",
    "....c..a....",
    "...c.bb.a...",
    "..c.bbbb.a..",
    ".cbbbbbbbba.",
    "aaaaaaaaaaaa",
];

/// A beam going up from its emitter.
#[rustfmt::skip]
pub const ICON_LANCE: [&str; 12] = [
    ".....cc.....",
    ".....cb.....",
    ".....cb.....",
    "....ccba....",
    ".....cb.....",
    ".....cb.....",
    "....ccba....",
    ".....cb.....",
    "..cbbbbbba..",
    ".cbbccbbbba.",
    ".cbbbbbbbba.",
    "..aaaaaaaa..",
];

/// A dotted outline of the fighter.
#[rustfmt::skip]
pub const ICON_DECOY: [&str; 12] = [
    ".....cb.....",
    ".....cb.....",
    "....c..a....",
    "....c..a....",
    ".c.c....a.b.",
    ".cc......bb.",
    ".c........b.",
    ".c.c.cb.a.b.",
    "..c..cb..a..",
    "....c..a....",
    "...c....a...",
    "....aaaa....",
];

/// Three missiles in a rack.
#[rustfmt::skip]
pub const ICON_MISSILE: [&str; 12] = [
    ".c...c...c..",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "aba.aba.aba.",
    "c.a.c.a.c.a.",
    "............",
    "bbbbbbbbbbbb",
    "aaaaaaaaaaaa",
];

/// A rail wound with a coil.
#[rustfmt::skip]
pub const ICON_RAIL: [&str; 12] = [
    "....cccc....",
    "...c.bb.a...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...c.bb.a...",
    "....aaaa....",
    "............",
];

/// A shield's rim over a hull.
#[rustfmt::skip]
pub const ICON_DEFLECTOR: [&str; 12] = [
    "...cccccc...",
    ".ccbbbbbbaa.",
    "cbb......bba",
    "cb........ba",
    "c..........a",
    "............",
    "....cbba....",
    "...cbbbba...",
    "...cbbbba...",
    "....abba....",
    "............",
    "............",
];

/// A wing with a gun pod at each tip.
#[rustfmt::skip]
pub const ICON_WING: [&str; 12] = [
    "............",
    ".c........c.",
    "cba......cba",
    "cba..cb..cba",
    "cbbbcbbabbba",
    "cbbbbbbbbbba",
    "abbbbbbbbbba",
    ".a..abba..a.",
    ".....aa.....",
    "............",
    "............",
    "............",
];

/// A round drone with a lit eye.
#[rustfmt::skip]
pub const ICON_DRONE: [&str; 12] = [
    "............",
    "....cccc....",
    "...cbbbba...",
    "..cbbccbba..",
    "ccbbcaacbbaa",
    "cbbbcaacbbba",
    "..cbbccbba..",
    "...cbbbba...",
    "....aaaa....",
    "...a....a...",
    "..a......a..",
    "............",
];

/// A jet flame.
#[rustfmt::skip]
pub const ICON_AFTERBURNER: [&str; 12] = [
    ".....c......",
    "....cb......",
    "....cba.....",
    "...cbbba....",
    "...cbcba....",
    "..cbcccba...",
    "..cbcccbba..",
    ".cbbcccbba..",
    ".cbbbcbbba..",
    "..cbbbbba...",
    "...abbba....",
    "....aaa.....",
];

/// A small fighter between corner marks.
#[rustfmt::skip]
pub const ICON_MICRO: [&str; 12] = [
    "cc........aa",
    "c..........a",
    ".....cb.....",
    "....cbba....",
    "...cbbbba...",
    "..cbbaabba..",
    "..cbbaabba..",
    "...ab..ba...",
    "............",
    "............",
    "c..........a",
    "cc........aa",
];

/// A lightning bolt.
#[rustfmt::skip]
pub const ICON_ARC: [&str; 12] = [
    "......ccc...",
    ".....cbba...",
    "....cbba....",
    "...cbba.....",
    "..cbbbbbba..",
    "...aacbba...",
    ".....cba....",
    "....cba.....",
    "...cba......",
    "..cba.......",
    ".cba........",
    ".a..........",
];

/// A shot's tip over a flame.
#[rustfmt::skip]
pub const ICON_THERMITE: [&str; 12] = [
    ".....c......",
    "....cba.....",
    "....cba.....",
    "...cbbba....",
    "...cbbba....",
    "...cbbba....",
    "...aaaaa....",
    "..c.b.b.a...",
    "...cb.ba....",
    "..c.cba.a...",
    "....cba.....",
    ".....a......",
];

/// An armour plate throwing sparks.
#[rustfmt::skip]
pub const ICON_PLATING: [&str; 12] = [
    "c....c....c.",
    ".c...c...c..",
    "............",
    "cbbbbbbbbbba",
    "cbccbbccbbba",
    "cbbbbbbbbbba",
    "cbccbbccbbba",
    "cbbbbbbbbbba",
    "aaaaaaaaaaaa",
    "............",
    ".a...a...a..",
    "a....a....a.",
];

/// A dial turned up.
#[rustfmt::skip]
pub const ICON_OVERCLOCK: [&str; 12] = [
    "...cccccc...",
    "..cbbbbbba..",
    ".cbbbcbbbba.",
    ".cbbbcbbbba.",
    "cbbbbcbbbbba",
    "cbbbbccccbba",
    "cbbbbbbbbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..abbbbbba..",
    "...aaaaaa...",
    "............",
];

/// A hull and its shifted ghost.
#[rustfmt::skip]
pub const ICON_PHASE: [&str; 12] = [
    "............",
    "cccccc......",
    "cb..ba......",
    "cb..ba......",
    "cb.cccccc...",
    "cb.cbbbbba..",
    "aaacbbbbba..",
    "...cbbbbba..",
    "...cbbbbba..",
    "...aaaaaaa..",
    "............",
    "............",
];

/// WRECK SCANNER: rings that sweep for wrecks (round fourteen; a first
/// drawing, the ui-expert may redraw it).
#[rustfmt::skip]
pub const ICON_SCANNER: [&str; 12] = [
    "...cccccc...",
    "..cb....ba..",
    ".cb.cccc.ba.",
    ".c.cb..ba.a.",
    ".c.c.cc.a.a.",
    ".c.c.ca.a.a.",
    ".c.cb..ba.a.",
    ".cb.aaaa.ba.",
    "..cb....ba..",
    "...aaaaaa...",
    ".....cb.....",
    "....cbba....",
];

/// A grabbing claw.
#[rustfmt::skip]
pub const ICON_SALVAGE: [&str; 12] = [
    "....cccc....",
    "....cbba....",
    ".....cb.....",
    ".....cb.....",
    "..ccccbbaa..",
    ".cb......ba.",
    "cb........ba",
    "cb........ba",
    "ca........aa",
    ".c........a.",
    "............",
    "............",
];

/// Two crossed spanners.
#[rustfmt::skip]
pub const ICON_SPARE: [&str; 12] = [
    "..c......c..",
    ".cba....cba.",
    "..cba..cba..",
    "...cbacba...",
    "....cbba....",
    "....cbba....",
    "...cbacba...",
    "..cba..cba..",
    ".cba....cba.",
    "cba......cba",
    "aa........aa",
    "............",
];

/// A horseshoe magnet.
#[rustfmt::skip]
pub const ICON_MAGNET: [&str; 12] = [
    "cccc....cccc",
    "cbba....cbba",
    "cbba....cbba",
    "cbba....cbba",
    "cbba....cbba",
    "cbbba..cbbba",
    ".cbbbccbbba.",
    "..cbbbbbba..",
    "...aaaaaa...",
    "............",
    "..c..c..c...",
    "............",
];

/// A shield refit (a service).
#[rustfmt::skip]
pub const ICON_REFIT: [&str; 12] = [
    ".cccccaaaaa.",
    "cbbbbbbbbbba",
    "cbbbbcabbbba",
    "cbbbcbbabbba",
    "cbbbcbbabbba",
    "cbbbbcabbbba",
    "cbbbbbbbbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...cbbbba...",
    "....caaa....",
];

/// GLASS REACTOR (a curse): a cracked crystal.
#[rustfmt::skip]
pub const ICON_GLASS: [&str; 12] = [
    ".....cc.....",
    "....cbba....",
    "...cbcbba...",
    "..cbbcbbba..",
    ".cbbbbcbbba.",
    "cbbbbacbbbba",
    "cbbbacbbbbba",
    ".cbbbacbbba.",
    "..cbbbacba..",
    "...cbbbca...",
    "....cbba....",
    ".....aa.....",
];

/// HOT CORE (a curse): a reactor core with its heat rising.
#[rustfmt::skip]
pub const ICON_HOT_CORE: [&str; 12] = [
    "..c..c..c...",
    ".c..c..c....",
    "..c..c..c...",
    "............",
    "..cbbbbbba..",
    ".cbccccccba.",
    ".cbcbbbbcba.",
    ".cbcbccbcba.",
    ".cbcbbbbcba.",
    ".cbaaaaaaba.",
    "..abbbbbba..",
    "...aaaaaa...",
];

/// BLACK MARKET (a curse): a hooded crate with a coin slot.
#[rustfmt::skip]
pub const ICON_MARKET: [&str; 12] = [
    "....cccc....",
    "...cbbbba...",
    "..cbbaabba..",
    "..cbaccaba..",
    "..cbbaabba..",
    "cccccccccccc",
    "cbbbbbbbbbba",
    "cbbbaaaabbba",
    "cbbbbbbbbbba",
    "cbbcbbbbcbba",
    "cbbbbbbbbbba",
    "aaaaaaaaaaaa",
];

/// A bomb refill (a service).
#[rustfmt::skip]
pub const ICON_REFILL: [&str; 12] = [
    ".....ca.....",
    "....caaa....",
    "...cbbbba...",
    "..cbbbbbba..",
    ".cbbbbbbbba.",
    "cbbbccaabbba",
    "cbbbbcabbbba",
    "cbbbbcabbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...aaaaaa...",
];

/// A ship left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "...c...",
    "..cab..",
    "..cab..",
    ".cbbbb.",
    "cbbbbba",
    "ab.b.ba",
    "...a...",
];

/// A bomb left, for the BOMB button.
#[rustfmt::skip]
pub const BOMB_ICON: [&str; 7] = [
    "....ca.",
    "...a...",
    ".cbbba.",
    "cbcbbba",
    "cbbbbba",
    "cbbbbaa",
    ".aaaaa.",
];

/// A shield held, for the status row.
#[rustfmt::skip]
pub const SHIELD_ICON: [&str; 7] = [
    "ccccccb",
    "cbbbbba",
    "cbcbbba",
    "cbbbbba",
    ".cbbba.",
    "..cba..",
    "...a...",
];

/// A route card: a patrol, a plain fight.
#[rustfmt::skip]
pub const NODE_PATROL: [&str; 16] = [
    ".......ca.......",
    ".......ca.......",
    "......cbba......",
    "......cbba......",
    ".....cbbbba.....",
    ".....cbcaba.....",
    "....cbbcabba....",
    "...cbbbbbbbba...",
    "..cbbbbbbbbbba..",
    ".cbbbaabbaabbba.",
    "cbbba.cbba.abbba",
    "cba...cbba...aba",
    "ca....cbba....aa",
    "......cbba......",
    ".....cbbbba.....",
    ".....aaaaaa.....",
];

/// A hard fight: a warning sign.
#[rustfmt::skip]
pub const NODE_HARD: [&str; 16] = [
    "................",
    ".......ca.......",
    "......cbba......",
    "......cbba......",
    ".....cbbbba.....",
    ".....cbaaba.....",
    "....cbbaabba....",
    "....cbbaabba....",
    "...cbbbaabbba...",
    "...cbbbbbbbba...",
    "..cbbbbaabbbba..",
    "..cbbbbbbbbbba..",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
];

/// A nest: a hive full of cells.
#[rustfmt::skip]
pub const NODE_NEST: [&str; 16] = [
    "................",
    ".....cbbbba.....",
    "....cbbbbbba....",
    "...cbaabbaaba...",
    "...cbaabbaaba...",
    "..cbbbbbbbbbba..",
    ".cbbbbbbbbbbbba.",
    ".cbaabbbbbbaaba.",
    ".cbaabbbbbbaaba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    "..cbbaabbaabba..",
    "..cbbaabbaabba..",
    "...cbbbbbbbba...",
    "....cbbbbbba....",
    ".....aaaaaa.....",
];

/// Treasure: a cargo chest.
#[rustfmt::skip]
pub const NODE_TREASURE: [&str; 16] = [
    "................",
    "................",
    "................",
    "..ccccccaaaaaa..",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    ".cbbbbbcabbbbba.",
    ".cbbbbbcabbbbba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
    "................",
];

/// A shop: a credit chip.
#[rustfmt::skip]
pub const NODE_SHOP: [&str; 16] = [
    "................",
    ".....cccaaa.....",
    "...ccbbbbbbaa...",
    "..cbbbbbbbbbba..",
    ".cbbaaaaaaaabba.",
    ".cbbabbbbbbabba.",
    "cbbbabbbbbbabbba",
    "cbbbaaaaaaaabbba",
    "cbbbbbbaabbbbbba",
    "cbbbbbbaabbbbbba",
    ".cbbaaaaaaaabba.",
    ".cbbbbbbbbbbbba.",
    "..cbbbbbbbbbba..",
    "...aabbbbbbaa...",
    ".....aaaaaa.....",
    "................",
];

/// A derelict: a cracked hull.
#[rustfmt::skip]
pub const NODE_DERELICT: [&str; 16] = [
    "................",
    ".c............a.",
    ".cb..........ba.",
    ".cbb........bba.",
    ".cbbb..ca..bbba.",
    ".cbbbbcbbabbbba.",
    ".cbabbbbbbbbaba.",
    ".cbbabbbbbbabba.",
    ".cbbbabbbbabbba.",
    ".cbbabbbbbbabba.",
    ".cbabbbbbbbbaba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
];

/// A repair yard: a cross.
#[rustfmt::skip]
pub const NODE_REPAIR: [&str; 16] = [
    "................",
    "................",
    ".....cccaaa.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    "..ccccbbbbaaaa..",
    "..cbbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..aaaabbbbaaaa..",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// The final: a skull.
#[rustfmt::skip]
pub const NODE_FINAL: [&str; 16] = [
    "................",
    "................",
    "....ccccaaaa....",
    "...cbbbbbbbba...",
    "..cbbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..cbaaabbaaaba..",
    "..cbaaabbaaaba..",
    "..cbbbbbbbbbba..",
    "...cbbbaabbba...",
    "...cbbbbbbbba...",
    "....cbcbbaba....",
    "....cbcbbaba....",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// The MEDALS bay: a disc on a ribbon.
#[rustfmt::skip]
pub const MEDAL_ICON: [&str; 16] = [
    "..cbba....cbba..",
    "...cbba..cbba...",
    "....cbbacbba....",
    ".....cbbbba.....",
    "......cbba......",
    ".....cccbbb.....",
    "....ccbbbbba....",
    "...ccbbccbbba...",
    "...cbbcbbcbba...",
    "...cbbbccbbba...",
    "...cbbcbbcbba...",
    "...cbbbbbbbba...",
    "....bbbbbbbaa...",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// The LOG bay: rising bars on a base line.
#[rustfmt::skip]
pub const LOG_ICON: [&str; 14] = [
    "............cb..",
    "............cba.",
    "........cb..cba.",
    "........cba.cba.",
    "........cba.cba.",
    "....cb..cba.cba.",
    "....cba.cba.cba.",
    "....cba.cba.cba.",
    "cb..cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cccccccccccccccc",
    "aaaaaaaaaaaaaaaa",
];

/// The SETUP bay: a speaker and its waves.
#[rustfmt::skip]
pub const SETUP_ICON: [&str; 14] = [
    "......c.........",
    ".....cb.........",
    "....cbb.....c...",
    "...cbbb..c...c..",
    "ccccbbb...c..c..",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "aaaabbb...c..c..",
    "...abbb..c...c..",
    "....abb.....c...",
    ".....ab.........",
    "......a.........",
];

/// The DAILY bay: a day's page with today marked.
#[rustfmt::skip]
pub const DAILY_ICON: [&str; 14] = [
    "...cb.....cb....",
    ".aacbaaaaacbaaa.",
    ".abbbbbbbbbbbba.",
    ".abbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    ".acccccccccccca.",
    ".acaacaacaacaca.",
    ".acccccccccccca.",
    ".acaacaacaacaca.",
    ".acccccccccccca.",
    ".acaacaabbacaca.",
    ".accccccbbcccca.",
    ".acccccccccccca.",
    ".aaaaaaaaaaaaaa.",
];

/// The CHART bay: a branching route, node to node.
#[rustfmt::skip]
pub const CHART_ICON: [&str; 15] = [
    "......cbb.......",
    "......cba.......",
    "......aaa.......",
    ".......a........",
    "......a.a.......",
    ".....a...a......",
    "...cbb...cbb....",
    "...cba...cba....",
    "...aaa...aaa....",
    "....a.....a.....",
    ".....a...a......",
    "......a.a.......",
    "......cbb.......",
    "......cba.......",
    "......aaa.......",
];

/// A win on the launch deck: an upward chevron.
#[rustfmt::skip]
pub const WIN_MARK: [&str; 5] = [
    "...c...",
    "..cbc..",
    ".cb.bc.",
    "cb...ba",
    "a.....a",
];

/// The pinned goal's flag.
#[rustfmt::skip]
pub const GOAL_FLAG: [&str; 12] = [
    "cb.......",
    "cbccccc..",
    "cbbbbbbcc",
    "cbbbbbbba",
    "cbbbbbaa.",
    "cbaaaa...",
    "cb.......",
    "cb.......",
    "cb.......",
    "cb.......",
    "cb.......",
    "aa.......",
];

/// A medal tile's disc, earned (gold) or not (an outline).
#[rustfmt::skip]
pub const MEDAL_DISC: [&str; 12] = [
    "...cccbb....",
    "..ccbbbbba..",
    ".ccbbccbbba.",
    "ccbbcbbcbbba",
    "cbbbcbbcbbba",
    "cbbbbccbbbba",
    "cbbbcbbcbbba",
    "cbbbcbbcbbba",
    ".bbbbccbbba.",
    ".abbbbbbbaa.",
    "..aabbbbaa..",
    "....aaaa....",
];

// Script drafts (phase 0): placeholders until the family redraws
// them by hand; each is named in `DRAFTS`.

/// Script draft (phase 0) of the hi-bit `CROWDED`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const CROWDED: [&str; 9] = [
    "cccccccccccb",
    "cccacbccacbb",
    "caccbaaccbab",
    "caacaaaacaab",
    "caaaaaaaaaab",
    "caaacaacaaab",
    "caaacccbaaab",
    "caaaacbaaaab",
    "cbbbbbbbbbbb",
];

/// Script draft (phase 0) of the hi-bit `HEAVY_SKY`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const HEAVY_SKY: [&str; 9] = [
    "cccccccccccb",
    "cbccccccccbb",
    "caaaaccaaaab",
    "caaacccbaaab",
    "caccccccccab",
    "caaccccccaab",
    "caaaccccaaab",
    "caaaaccaaaab",
    "cbbbbbbbbbbb",
];

/// Script draft (phase 0) of the hi-bit `SECOND_WIND`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SECOND_WIND: [&str; 9] = [
    "cccccccccccb",
    "cacaaaaaabab",
    "caacaaaacaab",
    "caaaaccaaaab",
    "ccccccccccbb",
    "caaaaccbaaab",
    "caacaaaacaab",
    "cacaaaaaabab",
    "cbbbbbbbbbbb",
];

/// Script draft (phase 0) of the hi-bit `THIN_HULL`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const THIN_HULL: [&str; 9] = [
    "cccccccccccb",
    "cacccbcccbab",
    "caccccaccbab",
    "cacccbaccbab",
    "cacccacccbab",
    "caaccbacbaab",
    "caaacbabaaab",
    "caaaacbaaaab",
    "cbbbbbbbbbbb",
];

/// Script draft (phase 0) of the hi-bit `SKEWER`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SKEWER: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "cccaaccaaccb",
    "caaacbbcaaab",
    "caacbbbbcaab",
    "caaabcbbbaab",
    "caccacbbccab",
    "caabacbbabab",
    "caccacbbccab",
    "bbbbacbbabbb",
    "..bbbabbbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `PACK`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PACK: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "cccaaccaaccb",
    "caaacbbcaaab",
    "caacbbbccaab",
    "cacbbccbccab",
    "caabcbbcbbab",
    "caacbbbccaab",
    "cacbbaaaccab",
    "bbbbaaaaabbb",
    "..bbbaabbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `HALO`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const HALO: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "cccccccccccb",
    "caacbaaacbab",
    "caaacccbbaab",
    "caaaaccaaaab",
    "caaacbbcaaab",
    "caacbcbccaab",
    "cacbbcbacbab",
    "bbbbaabaabbb",
    "..bbbaabbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `FORK_STORM`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const FORK_STORM: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "cccaaaccbccb",
    "caaaabbbaaab",
    "caaabbbcbaab",
    "caaacbbbaaab",
    "caacbbccaaab",
    "caabbaacbaab",
    "caabaaaabaab",
    "bbbaaaaaabbb",
    "..bbbaabbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `WILDFIRE`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const WILDFIRE: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "cccaacaaaccb",
    "caaaaccaaaab",
    "caaacbbbcaab",
    "caacbbbcbbab",
    "cacbbbcbbcab",
    "cacbbaacbbbb",
    "cacbbaacbbab",
    "bbbccccbbbbb",
    "..bbbbbbbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `BACKLASH`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const BACKLASH: [&str; 12] = [
    "....cccc....",
    "..cccaaccc..",
    "ccccaaaacccb",
    "cacbaccaacab",
    "cacbcbbcacbb",
    "cacbcbbbbcbb",
    "cacbcbbbbcbb",
    "cacbacbbacbb",
    "caacaabacbab",
    "bbbaaaaaabbb",
    "..bbbaabbb..",
    "....bbbb....",
];

/// Script draft (phase 0) of the hi-bit `ASSIST_TAG`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const ASSIST_TAG: [&str; 8] = [
    "...ccccccccb",
    "..cccccccccb",
    ".ccccbcccbcb",
    "cccccacccacb",
    "bccccacccacb",
    ".bcccacccacb",
    "..bccccccccb",
    "...bbbbbbbbb",
];

/// Script draft (phase 0) of the hi-bit `BEACON_ICON`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const BEACON_ICON: [&str; 16] = [
    "................",
    "......ccca......",
    "ca...cbbbaa...ca",
    "cbbcacbccbacccba",
    "cbbbbcbccbcbbbba",
    "cbbbbcbbbbabbbba",
    "caaaaaacaaaaaaaa",
    "aa....ccaa....aa",
    "......ccca......",
    "......ccca......",
    "......ccca......",
    "......ccca......",
    "...ccccccccca...",
    "...ccccccccca...",
    "..caaaaaaaaaaa..",
    "................",
];

/// Script draft (phase 0) of the hi-bit `PIP`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const RANK_PIP: [&str; 2] = [
    "ccb",
    "bba",
];

/// Script draft (phase 0) of the hi-bit `LAMP_LIT`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const LAMP_LIT: [&str; 10] = [
    "bb......bb",
    ".bb.cb.bb.",
    "...ccbb...",
    "..ccbbbb..",
    ".cbbbbbbb.",
    ".bbbbbbaa.",
    "..bbbbaa..",
    "...bbaa...",
    ".bb.ba.bb.",
    "bb......bb",
];

/// Script draft (phase 0) of the hi-bit `LAMP_OUT`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const LAMP_OUT: [&str; 10] = [
    "..........",
    "....cc....",
    "...ccbc...",
    "..ccabac..",
    ".caaaaaac.",
    ".caabaaab.",
    "..cabaab..",
    "...caab...",
    "....cb....",
    "..........",
];

/// Script draft (phase 0) of the hi-bit `PIP`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const ARMOUR_PIP: [&str; 7] = [
    "bbbba",
    "aaaaa",
    "ccccb",
    "cbbbb",
    "cccca",
    "cbbbb",
    "bbbba",
];

/// Script draft (phase 0) of the hi-bit `BAND`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SURGE_BAND: [[&str; 10]; 4] = [
    [
        "cccccccccccc",
        "aacaaaaaacaa",
        "aaccaaaaccaa",
        "aacccaacccaa",
        "aaaccccccbaa",
        "aaaaccccbaaa",
        "aaaaaccbaaaa",
        "aaaaaabaaaaa",
        "aaaaaaaaaaaa",
        "bbbbbbbbbbbb",
    ],
    [
        "cccccccccccc",
        "aaaaaaaaaaaa",
        "aacaaaaaacaa",
        "aaccaaaaccaa",
        "aabccaaccbaa",
        "aaabccccbaaa",
        "aaaabccbaaaa",
        "aaaaabbaaaaa",
        "aaaaaaaaaaaa",
        "bbbbbbbbbbbb",
    ],
    [
        "cccccccccccc",
        "aaaaaaaaaaaa",
        "aacaaaaaacaa",
        "aaccaaaaccaa",
        "aacccaacccaa",
        "aaaccccccbaa",
        "aaaaccccbaaa",
        "aaaaaccbaaaa",
        "aaaaaabaaaaa",
        "bbbbbbbbbbbb",
    ],
    [
        "cccccccccccc",
        "aaaaaaaaaaaa",
        "aaaaaaaaaaaa",
        "aacaaaaaacaa",
        "aaccaaaaccaa",
        "aabccaaccbaa",
        "aaabccccbaaa",
        "aaaabccbaaaa",
        "aaaaabbaaaaa",
        "bbbbbbbbbbbb",
    ],
];

/// Script draft (phase 0) of the hi-bit `CROWN`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const CHAMPION_CROWN: [&str; 7] = [
    "c....c....c",
    "cb..ccb..cb",
    "cb..ccb..cb",
    "ccbcccbbcbb",
    "ccccccccccc",
    "cbbbbbbbbbb",
    "bbbbbbbbbba",
];

/// Script draft (phase 0) of the hi-bit `SHIELD_PIP`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SHIELD_PIP: [[&str; 7]; 2] = [
    [
        "aca",
        "ccb",
        "ccb",
        "ccb",
        "ccb",
        "cbb",
        "aba",
    ],
    [
        "bbb",
        "bab",
        "bab",
        "bab",
        "bab",
        "bab",
        "bbb",
    ],
];

/// One-frame art in one palette, standing for one hi-bit sprite.
macro_rules! one {
    ($name:ident, $class:expr, $palette:expr, $twin:expr) => {
        Entry {
            name: stringify!($name),
            class: $class,
            frames: plain!($palette; $name),
            twin: &[&$twin],
        }
    };
}

/// An item's icon.
macro_rules! icon {
    ($name:ident, $palette:expr) => {
        one!($name, Class::Icon, $palette, hibit_cast::$name)
    };
}

/// The marks family's registry.
pub const ALL: &[Entry] = &[
    icon!(ICON_FUSION, pal::FUSION),
    icon!(ICON_COOLANT, pal::COOLANT),
    icon!(ICON_HEAVY, pal::HEAVY),
    icon!(ICON_NEEDLE, pal::NEEDLE),
    icon!(ICON_SHATTER, pal::SHATTER),
    icon!(ICON_SEEKER, pal::SEEKER),
    icon!(ICON_PULSE, pal::PULSE),
    icon!(ICON_DILATOR, pal::DILATOR),
    icon!(ICON_LANCE, pal::LANCE),
    icon!(ICON_DECOY, pal::DECOY),
    icon!(ICON_MISSILE, pal::MISSILE),
    icon!(ICON_RAIL, pal::RAIL),
    icon!(ICON_DEFLECTOR, pal::DEFLECTOR),
    icon!(ICON_WING, pal::WING),
    icon!(ICON_DRONE, pal::DRONE),
    icon!(ICON_AFTERBURNER, pal::AFTERBURNER),
    icon!(ICON_MICRO, pal::MICRO),
    icon!(ICON_ARC, pal::ARC),
    icon!(ICON_THERMITE, pal::THERMITE),
    icon!(ICON_PLATING, pal::PLATING),
    icon!(ICON_OVERCLOCK, pal::OVERCLOCK),
    icon!(ICON_PHASE, pal::PHASE),
    icon!(ICON_SCANNER, pal::SCANNER),
    icon!(ICON_SALVAGE, pal::SALVAGE),
    icon!(ICON_SPARE, pal::SPARE),
    icon!(ICON_MAGNET, pal::MAGNET),
    icon!(ICON_REFIT, pal::REFIT),
    icon!(ICON_GLASS, pal::GLASS),
    icon!(ICON_HOT_CORE, pal::HOT_CORE),
    icon!(ICON_MARKET, pal::MARKET),
    icon!(ICON_REFILL, pal::REFILL),
    one!(LIFE_ICON, Class::Icon, pal::LIFE, hibit_cast::LIFE_ICON),
    one!(BOMB_ICON, Class::Icon, pal::BOMB, hibit_cast::BOMB_ICON),
    Entry {
        name: "SHIELD_ICON",
        class: Class::Icon,
        frames: &[
            &[sandbox_ui::pixel::SpriteLayer::new(
                &SHIELD_ICON,
                pal::SHIELD,
                (0, 0),
            )],
            &[sandbox_ui::pixel::SpriteLayer::new(
                &SHIELD_ICON,
                pal::SHIELD_EMPTY,
                (0, 0),
            )],
        ],
        twin: &[&hibit_cast::SHIELD_ICON[0], &hibit_cast::SHIELD_ICON[1]],
    },
    Entry {
        name: "SHIELD_PIP",
        class: Class::Icon,
        frames: &[
            &[sandbox_ui::pixel::SpriteLayer::new(
                &SHIELD_PIP[0],
                pal::SHIELD,
                (0, 0),
            )],
            &[sandbox_ui::pixel::SpriteLayer::new(
                &SHIELD_PIP[1],
                pal::SHIELD_EMPTY,
                (0, 0),
            )],
        ],
        twin: &[&hibit_cast::SHIELD_PIP[0], &hibit_cast::SHIELD_PIP[1]],
    },
    one!(
        NODE_PATROL,
        Class::Icon,
        pal::node(Node::Normal),
        hibit_scene::NODE_PATROL
    ),
    one!(
        NODE_HARD,
        Class::Icon,
        pal::node(Node::Hard),
        hibit_scene::NODE_HARD
    ),
    one!(
        NODE_NEST,
        Class::Icon,
        pal::node(Node::Nest),
        hibit_scene::NODE_NEST
    ),
    one!(
        NODE_TREASURE,
        Class::Icon,
        pal::node(Node::Treasure),
        hibit_scene::NODE_TREASURE
    ),
    one!(
        NODE_SHOP,
        Class::Icon,
        pal::node(Node::Shop),
        hibit_scene::NODE_SHOP
    ),
    one!(
        NODE_DERELICT,
        Class::Icon,
        pal::node(Node::Derelict),
        hibit_scene::NODE_DERELICT
    ),
    one!(
        NODE_REPAIR,
        Class::Icon,
        pal::node(Node::Repair),
        hibit_scene::NODE_REPAIR
    ),
    one!(
        NODE_FINAL,
        Class::Icon,
        pal::node(Node::Boss),
        hibit_scene::NODE_FINAL
    ),
    one!(
        BEACON_ICON,
        Class::Icon,
        pal::BEACON_ICON,
        hibit_marks::BEACON_ICON
    ),
    one!(
        MEDAL_ICON,
        Class::Icon,
        pal::ICON_METAL,
        hibit_scene::MEDAL_ICON
    ),
    one!(LOG_ICON, Class::Icon, pal::ICON_COOL, hibit_scene::LOG_ICON),
    one!(
        SETUP_ICON,
        Class::Icon,
        pal::ICON_METAL,
        hibit_scene::SETUP_ICON
    ),
    one!(
        DAILY_ICON,
        Class::Icon,
        pal::ICON_COOL,
        hibit_scene::DAILY_ICON
    ),
    one!(
        CHART_ICON,
        Class::Icon,
        pal::ICON_COOL,
        hibit_scene::CHART_ICON
    ),
    one!(WIN_MARK, Class::Icon, pal::WIN_MARK, hibit_scene::WIN_MARK),
    one!(
        GOAL_FLAG,
        Class::Icon,
        pal::MEDAL_GOLD,
        hibit_scene::GOAL_FLAG
    ),
    one!(
        MEDAL_DISC,
        Class::Icon,
        pal::MEDAL_GOLD,
        hibit_scene::MEDAL_DISC
    ),
    one!(CROWDED, Class::Mark, pal::FRACTURE, hibit_marks::CROWDED),
    one!(
        HEAVY_SKY,
        Class::Mark,
        pal::FRACTURE,
        hibit_marks::HEAVY_SKY
    ),
    one!(
        SECOND_WIND,
        Class::Mark,
        pal::FRACTURE,
        hibit_marks::SECOND_WIND
    ),
    one!(
        THIN_HULL,
        Class::Mark,
        pal::FRACTURE,
        hibit_marks::THIN_HULL
    ),
    one!(RANK_PIP, Class::Mark, pal::FRACTURE, hibit_marks::PIP),
    one!(SKEWER, Class::Mark, pal::SYNERGY, hibit_marks::SKEWER),
    one!(PACK, Class::Mark, pal::SYNERGY, hibit_marks::PACK),
    one!(HALO, Class::Mark, pal::SYNERGY, hibit_marks::HALO),
    one!(
        FORK_STORM,
        Class::Mark,
        pal::SYNERGY,
        hibit_marks::FORK_STORM
    ),
    one!(WILDFIRE, Class::Mark, pal::SYNERGY, hibit_marks::WILDFIRE),
    one!(BACKLASH, Class::Mark, pal::SYNERGY, hibit_marks::BACKLASH),
    one!(
        ASSIST_TAG,
        Class::Mark,
        pal::ASSIST,
        hibit_marks::ASSIST_TAG
    ),
    one!(LAMP_LIT, Class::Mark, pal::LAMP_LIT, hibit_r17::LAMP_LIT),
    one!(LAMP_OUT, Class::Mark, pal::LAMP_OUT, hibit_r17::LAMP_OUT),
    one!(ARMOUR_PIP, Class::Mark, pal::ARMOUR, hibit_r17::PIP),
    Entry {
        name: "SURGE_BAND",
        class: Class::Mark,
        frames: plain!(pal::SURGE; SURGE_BAND[0], SURGE_BAND[1], SURGE_BAND[2], SURGE_BAND[3]),
        twin: &[
            &hibit_r17::BAND[0],
            &hibit_r17::BAND[1],
            &hibit_r17::BAND[2],
            &hibit_r17::BAND[3],
        ],
    },
    one!(CHAMPION_CROWN, Class::Mark, pal::CROWN, hibit_r17::CROWN),
];

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &[
    "SHIELD_PIP",
    "BEACON_ICON",
    "CROWDED",
    "HEAVY_SKY",
    "SECOND_WIND",
    "THIN_HULL",
    "RANK_PIP",
    "SKEWER",
    "PACK",
    "HALO",
    "FORK_STORM",
    "WILDFIRE",
    "BACKLASH",
    "ASSIST_TAG",
    "LAMP_LIT",
    "LAMP_OUT",
    "ARMOUR_PIP",
    "SURGE_BAND",
    "CHAMPION_CROWN",
];
