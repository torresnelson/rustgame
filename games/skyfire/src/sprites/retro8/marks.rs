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
//!
//! Every sprite is hand-placed, lit from the top left, in the house's
//! three colours a layer:
//! - **Icons** (one layer): a light cluster on the upper left of each
//!   form (`c`), its body (`b`), a shade cluster and the shaded edges
//!   on the lower right (`a`). No outline of their own: the shaded
//!   edge melts into a black panel and the lit edge carries the shape,
//!   so every icon of the set has the same light and weight.
//! - **Sigils** (a plate and a glyph, two layers): the plate is the
//!   kind (a dark chamfered square for a fracture, an aqua hexagon for
//!   a synergy), the glyph its meaning, embossed in the well: a lit top
//!   and left, its body, and a black drop shadow one px down and right.
//!   Every glyph is at least 3 px across and sits in its plate's well,
//!   never on the rim (`retro8_marks::glyphs_sit_in_their_wells`).
//! - **Marks** (the tag, the lamp, the pips, the band, the crown): the
//!   same light, each at least 3 px across where the player reads it.
//!
//! The state of a mark reads by shape and value, never by colour
//! alone: an empty shield is a hollow outline, the lamp out is a
//! cracked dark lens with no rays, a rank is a count of pips in fixed
//! places.

use super::{Class, Entry};
use crate::palette::retro8::marks as pal;
use crate::sprites::{hibit_cast, hibit_marks, hibit_r17, hibit_scene};
use sandbox_ui::pixel::SpriteLayer;
use skyfire_core::{Node, Tint};

// The item icons (on their pods, in the CARGO box and the build lists),
// 12 x 12.

/// A power cell, a bolt struck down its face.
#[rustfmt::skip]
pub const ICON_FUSION: [&str; 12] = [
    ".....cb.....",
    "..cccbbbba..",
    ".cbbbbbccba.",
    ".cbbbbccbba.",
    ".cbbbccbbba.",
    ".cbbccccbba.",
    ".cbbbbccbba.",
    ".cbbbccbbba.",
    ".cbbccbbbba.",
    ".cbbbbbbbba.",
    ".abbbbbbbaa.",
    "..aaaaaaaa..",
];

/// A loop of cooling pipe, lit on its outer top and its inner foot.
#[rustfmt::skip]
pub const ICON_COOLANT: [&str; 12] = [
    "....cccc....",
    "..ccaaaabb..",
    ".cba....cba.",
    "cba......cba",
    "ca........ca",
    "ca........ca",
    "ca........ca",
    "ca........ca",
    "bbc......cba",
    ".bbc....cba.",
    "..abccccba..",
    "....aaaa....",
];

/// One big round-nosed slug, a lit stripe down it and a band at its
/// base.
#[rustfmt::skip]
pub const ICON_HEAVY: [&str; 12] = [
    ".....cb.....",
    "....cbbb....",
    "...bcbbba...",
    "..bcbbbbba..",
    "..bcbbbbaa..",
    "..bcbbbbaa..",
    "..bcbbbbaa..",
    "..bcbbbbaa..",
    "..aaaaaaaa..",
    "..ccccccca..",
    "..bcbbbbaa..",
    "..aaaaaaaa..",
];

/// Three thin needles, the middle one leading, lit at their tips.
#[rustfmt::skip]
pub const ICON_NEEDLE: [&str; 12] = [
    ".....c......",
    ".....cb.....",
    ".c...cb..c..",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..bb..cb.",
    ".bb..bb..bb.",
    ".bb..ba..bb.",
    ".ba..aa..ba.",
    ".aa......aa.",
];

/// A shell bursting into shards.
#[rustfmt::skip]
pub const ICON_SHATTER: [&str; 12] = [
    "b....c....b.",
    ".b...c...b..",
    "..b.....b...",
    "....cccb....",
    "...ccbbba...",
    "cc.cbbbbaa.b",
    "...cbbbbaa..",
    "....bbaaa...",
    "..b.....b...",
    ".b...a...b..",
    "a....a....a.",
    "............",
];

/// A guidance chip on its pins with a target ring on its face.
#[rustfmt::skip]
pub const ICON_SEEKER: [&str; 12] = [
    "..a.a..a.a..",
    ".cccccccccb.",
    "acbbbbbbbbaa",
    ".cbbcccbbba.",
    "acbcbbbcbbaa",
    ".cbcbcbcbba.",
    "acbcbbbcbbaa",
    ".cbbcccbbba.",
    "acbbbbbbbbaa",
    ".cbbbbbbbba.",
    ".aaaaaaaaaa.",
    "..a.a..a.a..",
];

/// Rings spreading out from a core.
#[rustfmt::skip]
pub const ICON_PULSE: [&str; 12] = [
    "...cccccc...",
    "..cb....ba..",
    ".cb.cccc.ba.",
    "cb.cb..ba.ba",
    "c.cb.cc.ba.a",
    "c.c.cbba.a.a",
    "c.c.cbba.a.a",
    "c.cb.aa.ba.a",
    "cb.ba..ba.ba",
    ".cb.aaaa.ba.",
    "..cb....ba..",
    "...aaaaaa...",
];

/// An hourglass, its sand running down.
#[rustfmt::skip]
pub const ICON_DILATOR: [&str; 12] = [
    "cccccccccccb",
    ".abbbbbbbba.",
    "..bccbbbba..",
    "...abbbba...",
    "....abba....",
    ".....ca.....",
    ".....ca.....",
    "....c.ba....",
    "...c..bba...",
    "..c.cbbbba..",
    ".cbbbbbbbba.",
    "caaaaaaaaaaa",
];

/// A beam going up from its emitter dome.
#[rustfmt::skip]
pub const ICON_LANCE: [&str; 12] = [
    ".....cb.....",
    ".....cb.....",
    "....ccbb....",
    ".....cb.....",
    ".....cb.....",
    "....ccbb....",
    ".....cb.....",
    "...ccccba...",
    "..cbbbbbba..",
    ".cbbccbbbba.",
    ".cbbbbbbbaa.",
    "..aaaaaaaa..",
];

/// The fighter as a hologram: its outline cut by scan gaps.
#[rustfmt::skip]
pub const ICON_DECOY: [&str; 12] = [
    ".....cb.....",
    ".....cb.....",
    "....cbba....",
    "............",
    "...cbbbba...",
    "..cbbccbba..",
    "............",
    "cbbbbccbbbba",
    "cbbbbbbbbbba",
    "............",
    "...ca..ca...",
    "...aa..aa...",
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
    "cba.cba.cba.",
    "abaaabaaabaa",
    "cccccccccccb",
    "abbbbbbbbbba",
    ".aaaaaaaaaa.",
];

/// A rail coil: rings wound round a core.
#[rustfmt::skip]
pub const ICON_RAIL: [&str; 12] = [
    "....cccb....",
    "...cbbbba...",
    "..ccccccba..",
    "...abbbba...",
    "..ccccccba..",
    "...abbbba...",
    "..ccccccba..",
    "...abbbba...",
    "..ccccccba..",
    "...abbbba...",
    "...cbbbba...",
    "....aaaa....",
];

/// A deflecting rim arched over a core.
#[rustfmt::skip]
pub const ICON_DEFLECTOR: [&str; 12] = [
    "...cccccb...",
    ".ccbbbbbbba.",
    "cbba....abba",
    "cba......aba",
    "ca........aa",
    "ca........aa",
    "............",
    "....cccb....",
    "...cbbbba...",
    "...cbbbaa...",
    "....aaaa....",
    "............",
];

/// The fighter with a pod on each wing.
#[rustfmt::skip]
pub const ICON_WING: [&str; 12] = [
    "............",
    ".....cb.....",
    ".....cb.....",
    "cb..cbba..cb",
    "cb..cbba..cb",
    "cbcccbbbbcba",
    "cbbbbbbbbbba",
    "cb.cbbbba.ba",
    "ab..cbba..aa",
    "....a..a....",
    "............",
    "............",
];

/// An escort drone: an eye on its legs.
#[rustfmt::skip]
pub const ICON_DRONE: [&str; 12] = [
    "............",
    "....cccb....",
    "..ccbbbbba..",
    ".cbbbaabbba.",
    "cbbbaccabbba",
    "cbbbacbabbba",
    ".cbbbaabbba.",
    "..abbbbbbaa.",
    "...aaaaaaa..",
    "..a..a.a..a.",
    ".a...a.a...a",
    "............",
];

/// A flame with a white-hot heart.
#[rustfmt::skip]
pub const ICON_AFTERBURNER: [&str; 12] = [
    ".....c......",
    ".....cb.....",
    "....cbb.....",
    "....cbba....",
    "...cbbbba...",
    "..cbbccbba..",
    "..cbccccba..",
    ".cbcccccbba.",
    ".cbbcccbbba.",
    ".abbbcbbbaa.",
    "..abbbbbaa..",
    "...aaaaaa...",
];

/// A small fighter between shrinking corner marks.
#[rustfmt::skip]
pub const ICON_MICRO: [&str; 12] = [
    "cc........cb",
    "c..........b",
    ".....cb.....",
    ".....cb.....",
    "....cbba....",
    "...cbbbba...",
    "..cbbccbba..",
    "..cbbbbbba..",
    "....ab.ba...",
    "............",
    "a..........a",
    "ab........aa",
];

/// An arc of lightning striking down.
#[rustfmt::skip]
pub const ICON_ARC: [&str; 12] = [
    ".......cccb.",
    "......cbba..",
    ".....cbba...",
    "....cbba....",
    "...cbbbbbb..",
    "..ccccbba...",
    ".....cba....",
    "....cba.....",
    "...cba......",
    "..cba.......",
    ".cba........",
    ".aa.........",
];

/// A shell tip burning, sparks falling off it.
#[rustfmt::skip]
pub const ICON_THERMITE: [&str; 12] = [
    ".....cb.....",
    "....cbba....",
    "....cbba....",
    "...cbbbba...",
    "...cbbbba...",
    "...cbbbba...",
    "...aaaaaa...",
    "...cbbbba...",
    "..c.ccbb.b..",
    ".c.c.cb.b.b.",
    "..c.c..b.b..",
    ".....a......",
];

/// A riveted plate, sparks flying off its top.
#[rustfmt::skip]
pub const ICON_PLATING: [&str; 12] = [
    ".b...c...b..",
    "..b.....b...",
    "............",
    ".ccccccccccb",
    ".cbbbbbbbbba",
    ".cbccbbccbba",
    ".cbbbbbbbbba",
    ".aaaaaaaaaaa",
    ".cbbbbbbbbba",
    ".cbbbbbbbbaa",
    ".aaaaaaaaaaa",
    "............",
];

/// A clock face, its hands at a quarter past.
#[rustfmt::skip]
pub const ICON_OVERCLOCK: [&str; 12] = [
    "...ccccbb...",
    "..cbbbbbbb..",
    ".cbbbcbbbba.",
    "cbbbbcbbbbba",
    "cbbbbcbbbbba",
    "cbbbbcccbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    ".bbbbbbbbba.",
    "..bbbbbbba..",
    "...aaaaaa...",
    "............",
];

/// Two squares, one a ghost of the other.
#[rustfmt::skip]
pub const ICON_PHASE: [&str; 12] = [
    "cccccc......",
    "c....a......",
    "c....a......",
    "c..cccccccb.",
    "c..cbbbbbba.",
    "caacbbbbbba.",
    "...cbbbbbba.",
    "...cbbbbbba.",
    "...cbbbbbba.",
    "...aaaaaaaa.",
    "............",
    "............",
];

/// A salvage claw closing on a chunk of scrap.
#[rustfmt::skip]
pub const ICON_SALVAGE: [&str; 12] = [
    "....cccb....",
    ".....cb.....",
    "..cccbbbba..",
    ".cba....aba.",
    "cba......aba",
    "cb...cb...ba",
    "cb..cbba..ba",
    ".cb.abaa.ba.",
    "..cb....ba..",
    "...c....a...",
    "............",
    "............",
];

/// A scanner dish on its mast, its rings round a core.
#[rustfmt::skip]
pub const ICON_SCANNER: [&str; 12] = [
    "..cccccccb..",
    ".cbbbbbbbba.",
    "cbbcccccbbba",
    "cbcbbbbbcbba",
    "cbcbcccbcbba",
    "cbcbcaabcbba",
    "cbcbbaabcbba",
    "cbbccccbbbba",
    ".abbbbbbbaa.",
    "..aaabbaaa..",
    ".....ba.....",
    "...cbbbba...",
];

/// Two spanners crossed.
#[rustfmt::skip]
pub const ICON_SPARE: [&str; 12] = [
    "cb........bc",
    "ccb......bcc",
    ".cba....bca.",
    "..cba..bca..",
    "...cbaabc...",
    "....cbbc....",
    "....bccb....",
    "...bca.cba..",
    "..bca...cba.",
    ".bca.....cba",
    "ccb.......bb",
    "ca.........a",
];

/// A horseshoe magnet, its pull dotted under it.
#[rustfmt::skip]
pub const ICON_MAGNET: [&str; 12] = [
    ".cbba..cbba.",
    ".cbba..cbba.",
    ".cbba..cbba.",
    ".cbba..cbba.",
    ".cbba..cbba.",
    ".cbbba.cbbba",
    ".cbbbacbbbba",
    "..cbbbbbbba.",
    "...aaaaaaa..",
    "............",
    ".a.a....a.a.",
    "............",
];

/// A glass reactor crystal, a crack of light down it.
#[rustfmt::skip]
pub const ICON_GLASS: [&str; 12] = [
    ".....cb.....",
    "....ccbb....",
    "...ccbbbb...",
    "..ccbbbcbb..",
    ".ccbbbbcbba.",
    "ccbbbbcbbbaa",
    ".cbbbbcbbba.",
    "..cbbcbbba..",
    "...cbbbbaa..",
    "....cbbaa...",
    ".....aa.....",
    "............",
];

/// A reactor core with heat rising off it.
#[rustfmt::skip]
pub const ICON_HOT_CORE: [&str; 12] = [
    ".c..c..c..c.",
    "..c..c..c..c",
    "............",
    "..cccccccb..",
    ".cbbbbbbbba.",
    ".cbbccccbba.",
    ".cbcbbbbcba.",
    ".cbcbaabcba.",
    ".cbbccccbba.",
    ".cbbbbbbbba.",
    "..aaaaaaaa..",
    "............",
];

/// A padlock, open: the black market.
#[rustfmt::skip]
pub const ICON_MARKET: [&str; 12] = [
    "....cccb....",
    "...ca..ba...",
    "...c....a...",
    "...c....a...",
    ".cccccccccb.",
    ".cbbbbbbbba.",
    ".cbbbccbbba.",
    ".cbbbcabbba.",
    ".cbbbbabbba.",
    ".cbbbbbbbba.",
    ".aaaaaaaaaa.",
    "............",
];

/// A shield with a gem set in it.
#[rustfmt::skip]
pub const ICON_REFIT: [&str; 12] = [
    "cccccccccccb",
    "cbbbbbbbbbba",
    "cbbbbcbbbbba",
    "cbbbccbbbbba",
    "cbbbcbabbbba",
    "cbbbbaabbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...cbbbba...",
    "....abaa....",
    ".....aa.....",
];

/// A bomb, its fuse lit.
#[rustfmt::skip]
pub const ICON_REFILL: [&str; 12] = [
    "..........c.",
    ".........c..",
    ".......bba..",
    ".......ba...",
    "...ccbbbb...",
    "..ccbbbbbb..",
    ".cccbbbbbba.",
    ".ccbbbbbbba.",
    ".cbbbbbbbba.",
    ".bbbbbbbbaa.",
    "..bbbbbbaa..",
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

/// A bomb left.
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

/// A shield held.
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

/// A shield slot with none: the crest as a hollow outline.
#[rustfmt::skip]
pub const SHIELD_ICON_EMPTY: [&str; 7] = [
    "ccccccc",
    "c.....c",
    "c.....c",
    "c.....c",
    ".c...c.",
    "..c.c..",
    "...c...",
];

/// A fight: an enemy fighter, its cockpit lit.
#[rustfmt::skip]
pub const NODE_PATROL: [&str; 16] = [
    ".......cb.......",
    ".......cb.......",
    "......cbba......",
    "......cbba......",
    ".....cbccba.....",
    ".....cbcaba.....",
    "....cbbaabba....",
    "...cbbbbbbbba...",
    "..ccbbbbbbbbaa..",
    ".cbbbaabbaabbba.",
    "cbbba.cbba.abbba",
    "cba...cbba...aba",
    "ca....cbba....aa",
    "......cbba......",
    ".....cbbbba.....",
    ".....aaaaaa.....",
];

/// A harder fight: a warning sign.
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

/// A nest: a spotted pod.
#[rustfmt::skip]
pub const NODE_NEST: [&str; 16] = [
    "................",
    ".....cccbba.....",
    "....ccbbbbba....",
    "...ccaabbaaba...",
    "...cbaabbaaba...",
    "..cbbbbbbbbbba..",
    ".ccbbbbbbbbbbba.",
    ".cbaabbbbbbaaba.",
    ".cbaabbbbbbaaba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbaa.",
    "..cbbaabbaabbaa.",
    "..cbbaabbaabba..",
    "...abbbbbbbbaa..",
    "....aabbbbaa....",
    ".....aaaaaa.....",
];

/// Treasure: a chest bound in straps, its lock lit.
#[rustfmt::skip]
pub const NODE_TREASURE: [&str; 16] = [
    "................",
    "................",
    "................",
    "..ccccccccccccb.",
    ".ccacbbbbbbbabba",
    ".cbacbbbbbbbabba",
    ".aaaaaaaaaaaaaaa",
    ".cbacbbccbbbabba",
    ".cbacbbcabbbabba",
    ".cbacbbbbbbbabba",
    ".cbacbbbbbbbabaa",
    ".cbacbbbbbbbabaa",
    ".aaaaaaaaaaaaaaa",
    "................",
    "................",
    "................",
];

/// A shop: a coin with a stall on it.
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

/// A derelict: a broken hull.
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

/// A repair dock: a cross.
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

/// The boss: a skull.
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

/// MEDALS: a medal on its ribbon.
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

/// LOG: bars of a record.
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

/// SETUP: a speaker.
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

/// DAILY: a calendar page.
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

/// CHART: a route of stops.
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

/// A win on the launch deck.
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

/// An earned medal.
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

/// A fracture sigil's plate: a dark chamfered square, its rim lit on
/// the top and left (`c`) and paler on the shaded side (`b`) so it
/// stands off a black panel. The glyphs below sit in its well (`a`).
#[rustfmt::skip]
pub const FRACTURE_PLATE: [&str; 9] = [
    ".cccccccccc.",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    ".bbbbbbbbbb.",
];

/// CROWDED's glyph: a formation of four darts diving, more foes a wave.
#[rustfmt::skip]
pub const CROWDED: [&str; 9] = [
    "............",
    ".c..b.c..b..",
    ".cbbbacbbba.",
    "..bba..bba..",
    "...aa...aa..",
    ".c..b.c..b..",
    ".cbbbacbbba.",
    "..bba..bba..",
    "............",
];

/// HEAVY SKY's glyph: a weight bearing down from a bar, a slower ship.
#[rustfmt::skip]
pub const HEAVY_SKY: [&str; 9] = [
    "............",
    ".cccccccccb.",
    "..aaacbaaaa.",
    ".....cba....",
    "..cccbbbbb..",
    "...cbbbbbaa.",
    "....cbbbaa..",
    ".....cbaa...",
    "............",
];

/// SECOND WIND's glyph: an elite bursting, its shots flying out.
#[rustfmt::skip]
pub const SECOND_WIND: [&str; 9] = [
    "............",
    ".c........b.",
    "..b..cb..b..",
    "....cbbb....",
    ".cb.cbbbacb.",
    "....cbbba...",
    "..b..bba.b..",
    ".b.....a..b.",
    "............",
];

/// THIN HULL's glyph: the ship's shield split by a crack, no shields.
#[rustfmt::skip]
pub const THIN_HULL: [&str; 9] = [
    "............",
    "..cccccacc..",
    "..cbbbbabba.",
    "..cbbbabbba.",
    "..cbbabbbba.",
    "...cabbbba..",
    "....abbba...",
    ".....bba....",
    "............",
];

/// A fracture's rank pip, 3 x 2: lit top and left, shaded bottom right.
#[rustfmt::skip]
pub const RANK_PIP: [&str; 2] = [
    "ccb",
    "bba",
];

/// A synergy sigil's plate: a hexagon pointed top and bottom (clean 2:1
/// slopes), its rim lit on the top and left, shaded on the right and
/// below, round a dark well (`a`).
#[rustfmt::skip]
pub const HEX_PLATE: [&str; 12] = [
    "....cccc....",
    "..ccaaaacc..",
    "ccaaaaaaaacb",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "caaaaaaaaaab",
    "bbaaaaaaaabb",
    "..bbaaaabb..",
    "....bbbb....",
];

/// SKEWER's glyph: a bolt driven up through two plates.
#[rustfmt::skip]
pub const SKEWER: [&str; 12] = [
    "............",
    ".....cb.....",
    "....cbbb....",
    "...cbbbbb...",
    "....acbaaa..",
    ".ccb.cbaccb.",
    "..aaacba.aa.",
    ".ccb.cbaccb.",
    "..aaacba.aa.",
    ".....cba....",
    "......aa....",
    "............",
];

/// PACK's glyph: two chevrons hunting in file.
#[rustfmt::skip]
pub const PACK: [&str; 12] = [
    "............",
    ".....cb.....",
    "....cbbb....",
    "...cbaabb...",
    "..cba...bb..",
    "...aacb...a.",
    "....cbbb....",
    "...cbaabb...",
    "..cba...bb..",
    "...aa.......",
    "............",
    "............",
];

/// HALO's glyph: a ring over a fan of wing shots spreading up.
#[rustfmt::skip]
pub const HALO: [&str; 12] = [
    "............",
    "....cccc....",
    "...c....b...",
    "....bbbb....",
    ".c...cb...b.",
    "..c..cb..b..",
    "...c.cb.b...",
    "....cbbba...",
    "....cbbba...",
    "...cb..bba..",
    "....a.......",
    "............",
];

/// FORK STORM's glyph: a lightning bolt forking in two.
#[rustfmt::skip]
pub const FORK_STORM: [&str; 12] = [
    "............",
    "............",
    "......cbb...",
    ".....cbbaa..",
    "....cbbbb...",
    ".....cbbaa..",
    "....cbbaa...",
    "...cbaba....",
    "..cbaa.b....",
    "..ca....b...",
    "............",
    "............",
];

/// WILDFIRE's glyph: a flame with a hollow heart.
#[rustfmt::skip]
pub const WILDFIRE: [&str; 12] = [
    "............",
    ".....c......",
    ".....cb.....",
    "....cbbac...",
    "...cbbbbba..",
    "..cbbbbbbb..",
    "..cbbaabbba.",
    "..cbaaaabba.",
    "..cbbaabbba.",
    "...cbbbbba..",
    "....aaaa....",
    "............",
];

/// BACKLASH's glyph: a core with its pulse thrown wide round it.
#[rustfmt::skip]
pub const BACKLASH: [&str; 12] = [
    "............",
    "............",
    "..c......b..",
    ".c...cb...b.",
    ".c..cbbba.b.",
    ".c..cbbba.b.",
    ".c..bbbba.b.",
    ".c...bba..b.",
    "..c...aa.b..",
    "............",
    "............",
    "............",
];

/// The assist tag's label: a light tag pointing left, lit on its top
/// and upper point, shaded on its lower point, bottom and right.
#[rustfmt::skip]
pub const ASSIST_TAG: [&str; 8] = [
    "...cccccccca",
    "..cbbbbbbbba",
    ".cbbbbbbbbba",
    "cbbbbbbbbbba",
    "abbbbbbbbbba",
    ".abbbbbbbbba",
    "..abbbbbbbba",
    "...aaaaaaaaa",
];

/// The assist tag's ink: the eyelet punched in its point and the A on
/// its face, in black.
#[rustfmt::skip]
pub const ASSIST_A: [&str; 8] = [
    "............",
    "............",
    "......aa....",
    ".....a..a...",
    "..a..aaaa...",
    "..a..a..a...",
    ".....a..a...",
    "............",
];

/// The beacon card's icon: a lamp on a lattice mast, its light thrown
/// out both ways.
#[rustfmt::skip]
pub const BEACON_ICON: [&str; 16] = [
    "................",
    ".......cb.......",
    "......cbba......",
    "b.....cccb.....b",
    ".bb...cccb...bb.",
    "...bb.cccb.bb...",
    "......abba......",
    "......c..b......",
    "......cbbb......",
    ".....c....b.....",
    ".....cbbbba.....",
    "....c......b....",
    "....cbbbbbba....",
    "...c........b...",
    "..cbbbbbbbbbba..",
    "................",
];

/// The NO-HIT lamp's bezel: a diamond rim lit on its upper left.
#[rustfmt::skip]
pub const LAMP_BEZEL: [&str; 10] = [
    "..........",
    "....cc....",
    "...c..b...",
    "..c....b..",
    ".c......b.",
    ".b......b.",
    "..b....b..",
    "...b..b...",
    "....bb....",
    "..........",
];

/// The NO-HIT lamp's lens, lit: a gold diamond with a white glint, four
/// rays standing off its corners.
#[rustfmt::skip]
pub const LAMP_LENS_LIT: [&str; 10] = [
    "b........b",
    ".b......b.",
    "....cb....",
    "...ccbb...",
    "..cbbbba..",
    "..bbbbba..",
    "...bbaa...",
    "....ba....",
    ".b......b.",
    "b........b",
];

/// The NO-HIT lamp's lens, out: dead dark glass cracked from its upper
/// right to its lower left, no rays.
#[rustfmt::skip]
pub const LAMP_LENS_OUT: [&str; 10] = [
    "..........",
    "..........",
    "....bb....",
    "...bbba...",
    "..bbbaab..",
    "..bbabbb..",
    "...abbb...",
    "....bb....",
    "..........",
    "..........",
];

/// The boss plate's armour pip, 5 x 7 (a capital's height): three lames
/// of plate stacked down, the nearest lit.
#[rustfmt::skip]
pub const ARMOUR_PIP: [&str; 7] = [
    ".bbb.",
    "aaaaa",
    "bbbbb",
    "aaaaa",
    "ccccb",
    "cbbba",
    ".aaa.",
];

/// The champion crown, 10 x 6 (keyed, it fills the mark's 12 x 8
/// plate): three points on a band, the middle one tallest, each at
/// least 3 px across its foot and 3 tall; the points' left faces lit,
/// the band's rim lit over its dark foot.
#[rustfmt::skip]
pub const CHAMPION_CROWN: [&str; 6] = [
    "....cb....",
    "c...cb...c",
    "cb.cbbb.cb",
    "cbbcbbbbcb",
    "cccccccccb",
    "aaaaaaaaaa",
];

/// The SURGE warning band's tile, 12 x 10, in 4 frames: a dark strip
/// between a lit top rail and a shaded foot, one bold chevron pointing
/// down, dropping a px a frame (a march down). Every frame lights as
/// many px.
#[rustfmt::skip]
pub const SURGE_BAND: [[&str; 10]; 4] = [
    [
        "cccccccccccc",
        "accaaaaaacca",
        "abccaaaaccba",
        "aabccaaccbaa",
        "aaabccccbaaa",
        "aaaabccbaaaa",
        "aaaaabbaaaaa",
        "aaaaaaaaaaaa",
        "aaaaaaaaaaaa",
        "bbbbbbbbbbbb",
    ],
    [
        "cccccccccccc",
        "aaaaaaaaaaaa",
        "accaaaaaacca",
        "abccaaaaccba",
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
        "aaaaaaaaaaaa",
        "accaaaaaacca",
        "abccaaaaccba",
        "aabccaaccbaa",
        "aaabccccbaaa",
        "aaaabccbaaaa",
        "aaaaabbaaaaa",
        "bbbbbbbbbbbb",
    ],
    [
        "cccccccccccc",
        "aaaaaaaaaaaa",
        "aaaaaaaaaaaa",
        "aaaaaaaaaaaa",
        "accaaaaaacca",
        "abccaaaaccba",
        "aabccaaccbaa",
        "aaabccccbaaa",
        "aaaabccbaaaa",
        "bbbbbbbbbbbb",
    ],
];

/// A shield pip, held (a lit capsule) and empty (a hollow slot).
#[rustfmt::skip]
pub const SHIELD_PIP: [[&str; 7]; 2] = [
    [
        "ccb",
        "cbb",
        "cbb",
        "cbb",
        "cbb",
        "cba",
        "bba",
    ],
    [
        "ccc",
        "c.c",
        "c.c",
        "c.c",
        "c.c",
        "c.c",
        "ccc",
    ],
];
/// One-frame art in one palette, standing for one hi-bit sprite.
macro_rules! one {
    ($name:ident, $class:expr, $palette:expr, $twin:expr) => {
        Entry {
            name: stringify!($name),
            class: $class,
            frames: sandbox_ui::layers!($palette; $name),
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

/// A route node's icon.
macro_rules! node {
    ($name:ident, $node:expr) => {
        one!($name, Class::Icon, pal::node($node), hibit_scene::$name)
    };
}

/// A two-layer mark: `$plate` in `$under`, `$glyph` in `$over` on top.
macro_rules! plated {
    ($name:expr, $plate:expr, $under:expr, $glyph:expr, $over:expr, $twin:expr) => {
        Entry {
            name: $name,
            class: Class::Mark,
            frames: &[&[
                SpriteLayer::new(&$plate, $under, (0, 0)),
                SpriteLayer::new(&$glyph, $over, (0, 0)),
            ]],
            twin: &[&$twin],
        }
    };
}

/// A fracture's sigil: the square plate and its glyph.
macro_rules! fracture {
    ($name:ident) => {
        plated!(
            stringify!($name),
            FRACTURE_PLATE,
            pal::FRACTURE_PLATE,
            $name,
            pal::FAULT,
            hibit_marks::$name
        )
    };
}

/// A synergy's sigil: the hexagon and its glyph.
macro_rules! synergy {
    ($name:ident) => {
        plated!(
            stringify!($name),
            HEX_PLATE,
            pal::SYNERGY_PLATE,
            $name,
            pal::LINK,
            hibit_marks::$name
        )
    };
}

/// The champion crown's palette in the registry: GILT's gold. The tint
/// a plate shows is a swap to `pal::crown(tint)` where it is drawn.
const CROWN_SHOWN: sandbox_ui::pixel::Palette = pal::crown(Some(Tint::Gilt));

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
            &[SpriteLayer::new(&SHIELD_ICON, pal::SHIELD, (0, 0))],
            &[SpriteLayer::new(
                &SHIELD_ICON_EMPTY,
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
            &[SpriteLayer::new(&SHIELD_PIP[0], pal::SHIELD, (0, 0))],
            &[SpriteLayer::new(&SHIELD_PIP[1], pal::SHIELD_EMPTY, (0, 0))],
        ],
        twin: &[&hibit_cast::SHIELD_PIP[0], &hibit_cast::SHIELD_PIP[1]],
    },
    node!(NODE_PATROL, Node::Normal),
    node!(NODE_HARD, Node::Hard),
    node!(NODE_NEST, Node::Nest),
    node!(NODE_TREASURE, Node::Treasure),
    node!(NODE_SHOP, Node::Shop),
    node!(NODE_DERELICT, Node::Derelict),
    node!(NODE_REPAIR, Node::Repair),
    node!(NODE_FINAL, Node::Boss),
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
    fracture!(CROWDED),
    fracture!(HEAVY_SKY),
    fracture!(SECOND_WIND),
    fracture!(THIN_HULL),
    one!(RANK_PIP, Class::Mark, pal::RANK, hibit_marks::PIP),
    synergy!(SKEWER),
    synergy!(PACK),
    synergy!(HALO),
    synergy!(FORK_STORM),
    synergy!(WILDFIRE),
    synergy!(BACKLASH),
    plated!(
        "ASSIST_TAG",
        ASSIST_TAG,
        pal::ASSIST,
        ASSIST_A,
        pal::ASSIST_INK,
        hibit_marks::ASSIST_TAG
    ),
    plated!(
        "LAMP_LIT",
        LAMP_BEZEL,
        pal::LAMP_BEZEL,
        LAMP_LENS_LIT,
        pal::LAMP_LIT,
        hibit_r17::LAMP_LIT
    ),
    plated!(
        "LAMP_OUT",
        LAMP_BEZEL,
        pal::LAMP_BEZEL,
        LAMP_LENS_OUT,
        pal::LAMP_OUT,
        hibit_r17::LAMP_OUT
    ),
    one!(ARMOUR_PIP, Class::Mark, pal::ARMOUR, hibit_r17::PIP),
    Entry {
        name: "SURGE_BAND",
        class: Class::Mark,
        frames: sandbox_ui::layers!(pal::SURGE; SURGE_BAND[0], SURGE_BAND[1], SURGE_BAND[2], SURGE_BAND[3]),
        twin: &[
            &hibit_r17::BAND[0],
            &hibit_r17::BAND[1],
            &hibit_r17::BAND[2],
            &hibit_r17::BAND[3],
        ],
    },
    one!(CHAMPION_CROWN, Class::Mark, CROWN_SHOWN, hibit_r17::CROWN),
];

/// Entries still holding a phase 0 script draft: none, every mark is
/// hand-finished.
pub const DRAFTS: &[&str] = &[];
