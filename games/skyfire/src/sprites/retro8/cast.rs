//! Retro8 cast art: the eleven enemy kinds and the escort and decoy,
//! the pods, their letters and the item cradle, scrap, the elite pips,
//! the dock's exit beacon.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1. Palettes
//! in `palette::retro8::cast`; drawn by `game::draw::retro8::cast`.

use super::{Class, Entry};
use crate::palette::retro8::cast as pal;
use crate::sprites::{POD, hibit_cast, hibit_late, hibit_scene};
use skyfire_core::{Elite, Kind};

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

/// A dart: an arrowhead drone diving nose down (fins beat).
#[rustfmt::skip]
pub const DART: [[&str; 12]; 2] = [
    [
        "cc..........cc",
        "cbc........cba",
        ".cbc......cba.",
        ".cbbc.cc.cbba.",
        "..cbbcbbcbba..",
        "..cbbbaabbba..",
        "...cbaccaba...",
        "...cbbbbbba...",
        "....cbbbba....",
        "....cbbbba....",
        ".....cbba.....",
        "......ca......",
    ],
    [
        "..............",
        "cc..........cc",
        "cbcc......ccba",
        ".cbbc.cc.cbba.",
        "..cbbcbbcbba..",
        "..cbbbaabbba..",
        "...cbaaaaba...",
        "...cbbbbbba...",
        "....cbbbba....",
        "....cbbbba....",
        ".....cbba.....",
        "......ca......",
    ],
];

/// A sweeper: a spinning disc craft (its rim lights run).
#[rustfmt::skip]
pub const SWEEPER: [[&str; 12]; 2] = [
    [
        "..............",
        ".....cccc.....",
        "....cbbbbc....",
        "...cbaaabbc...",
        "..cbbbbbbbbc..",
        ".cbbbbbbbbbbc.",
        "cbabcbabcbabcb",
        "cbbbbbbbbbbbba",
        ".cbbbbbbbbbba.",
        "..caaaaaaaaa..",
        "..............",
        "..............",
    ],
    [
        "..............",
        ".....cccc.....",
        "....cbbbbc....",
        "...cbaaabbc...",
        "..cbbbbbbbbc..",
        ".cbbbbbbbbbbc.",
        "abcbabcbabcbab",
        "cbbbbbbbbbbbba",
        ".cbbbbbbbbbba.",
        "..caaaaaaaaa..",
        "..............",
        "..............",
    ],
];

/// A hunter: a small pronged drone with a staring eye (it blinks).
#[rustfmt::skip]
pub const HUNTER: [[&str; 12]; 2] = [
    [
        "c....cc....c",
        "cb..cbba..ba",
        ".cbcbbbbaba.",
        "..cbbccbba..",
        "..cbcaacba..",
        "..cbcaacba..",
        "..cbbccbba..",
        ".cbabbbbaba.",
        "cb..abba..ba",
        "c....aa....a",
        "............",
        "............",
    ],
    [
        "............",
        "c....cc....c",
        "cb..cbba..ba",
        ".cbcbbbbaba.",
        "..cbbccbba..",
        "..cbcccbba..",
        "..cbbccbba..",
        ".cbabbbbaba.",
        "cb..abba..ba",
        "c....aa....a",
        "............",
        "............",
    ],
];

/// A gunship: a heavy armoured craft, its gun ports glowing.
#[rustfmt::skip]
pub const GUNSHIP: [[&str; 20]; 2] = [
    [
        "....cbb..............cbb....",
        "...cbbba.....cb.....cbbba...",
        "...cabba....cbba....cabba...",
        "...cbbba..ccbbbbba..cbbba...",
        "..ccbbbbccbbbbbbbbbbcbbbba..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbaaaaaabbbbbbbbbbaaaaaabba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbcbbcbbcbbbaaaaabbcbbcbbcba",
        "cbabbabbabbaccccbabbabbabbba",
        ".cbbbbbbbbbacbbbbabbbbbbbba.",
        ".caabbbbbbbacbbbbabbbbbaaba.",
        "..cba.cbbbbbaaaaaabbbba.aba.",
        "..cba..cbbbbbbbbbbbbba..aba.",
        "..cba...cbbbbaabbbbba...aba.",
        "..cba....cbbbaabbbba....aba.",
        "...a......cbbbbbbba......a..",
        "...........cbbbbba..........",
        "............cbaba...........",
        ".............a.a............",
    ],
    [
        "....cbb..............cbb....",
        "...cbbba.....cb.....cbbba...",
        "...cabba....cbba....cabba...",
        "...cbbba..ccbbbbba..cbbba...",
        "..ccbbbbccbbbbbbbbbbcbbbba..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbaaaaaabbbbbbbbbbaaaaaabba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbbbbbbbbbbaaaaabbbbbbbbbba",
        "cbabbabbabbacbbbbabbabbabbba",
        ".cbbbbbbbbbacbccbabbbbbbbba.",
        ".caabbbbbbbacbbbbabbbbbaaba.",
        "..cba.cbbbbbaaaaaabbbba.aba.",
        "..cba..cbbbbbbbbbbbbba..aba.",
        "..cba...cbbbbaabbbbba...aba.",
        "..cba....cbbbaabbbba....aba.",
        "...a......cbbbbbbba......a..",
        "...........cbbbbba..........",
        "............cbaba...........",
        ".............a.a............",
    ],
];

/// A turret: a gun emplacement built into the hull, its core pulsing.
#[rustfmt::skip]
pub const TURRET: [[&str; 16]; 2] = [
    [
        "......aaaa......",
        "....aaaaaaaa....",
        "..aaacccccbaaa..",
        "..aacccbbcbbaa..",
        ".aaccbbbbbbbbaa.",
        ".accbbaaaabbbba.",
        "aaccbaccccabbbaa",
        "aacbbaccccabbaaa",
        "aacbbaccccabbaaa",
        "aaccbaccccabaaaa",
        ".abbbbaaaabbaaa.",
        ".aabbbbbbbbaaaa.",
        "..aabbbbbaaaaa..",
        "..aaabbaaaaaaa..",
        "....aaaaaaaa....",
        "......aaaa......",
    ],
    [
        "......aaaa......",
        "....aaaaaaaa....",
        "..aaacccccbaaa..",
        "..aacccbbcbbaa..",
        ".aaccbbbbbbbbaa.",
        ".accbbaaaabbbba.",
        "aaccbaccccabbbaa",
        "aacbbacbbcabbaaa",
        "aacbbacbbcabbaaa",
        "aaccbaccccabaaaa",
        ".abbbbaaaabbaaa.",
        ".aabbbbbbbbaaaa.",
        "..aabbbbbaaaaa..",
        "..aaabbaaaaaaa..",
        "....aaaaaaaa....",
        "......aaaa......",
    ],
];

/// A cargo freighter: a slow box of containers, its running lights blinking.
#[rustfmt::skip]
pub const FREIGHTER: [[&str; 20]; 2] = [
    [
        "....cbbba..............cbbba....",
        "....cbaba..............cbaba....",
        "....cbbba....cbbbba....cbbba....",
        "..cccbbbbcccccbbbbbccccbbbbaa...",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..abbcbbbbbbbbbbbbbbbbbbbcbbba..",
        "....abbbbbbbbbbbbbbbbbbbbbba....",
        ".........abbbbbccbbbbba.........",
        "...........abbcccbbba...........",
        ".............aabbaa.............",
    ],
    [
        "....cbbba..............cbbba....",
        "....cbaba..............cbaba....",
        "....cbbba....cbbbba....cbbba....",
        "..cccbbbbcccccbbbbbccccbbbbaa...",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..abbabbbbbbbbbbbbbbbbbbbabbba..",
        "....abbbbbbbbbbbbbbbbbbbbbba....",
        ".........abbbbbccbbbbba.........",
        "...........abbbbbbbba...........",
        ".............aabbaa.............",
    ],
];

/// A mine layer: a flat craft with a lit mine bay underneath.
#[rustfmt::skip]
pub const LAYER: [[&str; 14]; 2] = [
    [
        "....cccccccc....",
        "..ccbbbbbbbbba..",
        ".cbbbaaaaaabbba.",
        "cbbbacccccabbbba",
        "cbbbbbbbbbbbbbba",
        "cbcbbcbbbbcbbcba",
        ".cbbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....abbbbbba....",
        "....acccccca....",
        "....abaaaaba....",
        ".....abbbba.....",
        "......aaaa......",
        "................",
    ],
    [
        "....cccccccc....",
        "..ccbbbbbbbbba..",
        ".cbbbaaaaaabbba.",
        "cbbbacccccabbbba",
        "cbbbbbbbbbbbbbba",
        "cbbcbbcbbcbbcbba",
        ".cbbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....abbbbbba....",
        "....acbcbcba....",
        "....abaccaba....",
        ".....abbbba.....",
        "......aaaa......",
        "................",
    ],
];

/// An escort drone: a small round craft with a lit eye.
#[rustfmt::skip]
pub const DRONE: [&str; 8] = [
    "..cbba..",
    ".cbbbba.",
    "cbbccbba",
    "cbcaacba",
    "cbbccbba",
    ".abbbba.",
    "..a..a..",
    ".a....a.",
];

/// The decoy: a hollow outline of the fighter.
#[rustfmt::skip]
pub const DECOY: [&str; 10] = [
    "....cb....",
    "...c..a...",
    "...c..a...",
    "..c....a..",
    "cc......bb",
    "c..cbba..a",
    "..c....a..",
    "...c..a...",
    "..c.aa.a..",
    "..........",
];

/// A gun pod: a diamond (the item pods are round) in its family's
/// colours, its outline pulsing; its letter is drawn on top
/// ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const GUN_POD: [[&str; 12]; 2] = [
    [
        ".....aa.....",
        "....acba....",
        "...acbbba...",
        "..acbbbbba..",
        ".acbbbbbbba.",
        "acbbbbbbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..abbbbbba..",
        "...abbbba...",
        "....abba....",
        ".....aa.....",
    ],
    [
        ".....cc.....",
        "....ccbc....",
        "...ccbbbc...",
        "..ccbbbbbc..",
        ".ccbbbbbbbc.",
        "ccbbbbbbbbbc",
        "cbbbbbbbbbbc",
        ".cbbbbbbbbc.",
        "..cbbbbbbc..",
        "...cbbbbc...",
        "....cbbc....",
        ".....cc.....",
    ],
];

/// The pods' letters, the font's 5 x 7 capitals: F, R and H (in
/// `Family::ALL` order), then S and B. Drawn white with a black keyline
/// at `LETTER_AT` on the pod, they are the pod's main shape.
#[rustfmt::skip]
pub const POD_LETTERS: [[&str; 7]; 5] = [
    ["ccccc", "c....", "c....", "cccc.", "c....", "c....", "c...."],
    ["cccc.", "c...c", "c...c", "cccc.", "c.c..", "c..c.", "c...c"],
    ["c...c", "c...c", "c...c", "ccccc", "c...c", "c...c", "c...c"],
    [".cccc", "c....", "c....", ".ccc.", "....c", "....c", "cccc."],
    ["cccc.", "c...c", "c...c", "cccc.", "c...c", "c...c", "cccc."],
];

/// The S and B letters' places in `POD_LETTERS`.
pub const LETTER_S: usize = 3;

pub const LETTER_B: usize = 4;

/// A letter's top left on its pod: rows 3 to 9, columns 3 to 7 of the
/// 12 x 12 pod; its keyline (one more each side) inside the round pod,
/// on the diamond's rim at its corners.
pub const LETTER_AT: (i32, i32) = (3, 3);

/// The S and B items' round pod (the gun pods are diamonds), its outline
/// pulsing; its letter is drawn on top ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const ITEM_POD: [[&str; 12]; 2] = [
    [
        "..aaaaaaaa..",
        ".acccccbbba.",
        "acbbbbbbbbba",
        "acbbbbbbbbba",
        "acbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccc..",
        ".cbbbbbbbbc.",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        ".cbbbbbbbbc.",
        "..cccccccc..",
    ],
];

/// A bit of scrap: a twisted plate, its glint moving.
#[rustfmt::skip]
pub const SCRAP: [[&str; 6]; 2] = [
    [
        "..cb..",
        ".cbba.",
        "cbbcba",
        ".abba.",
        "..ba..",
        "...a..",
    ],
    [
        "..cc..",
        ".cbba.",
        "cbbbba",
        ".abca.",
        "..ba..",
        "...a..",
    ],
];

/// An elite's pip, at its top right, in the colours of its kind.
#[rustfmt::skip]
pub const ELITE_PIP: [&str; 5] = [
    "..c..",
    ".cba.",
    "cbbba",
    ".bba.",
    "..a..",
];

/// A dock's exit beacon: a landing ring, its core blinking.
#[rustfmt::skip]
pub const BEACON: [[&str; 16]; 2] = [
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...ccaa...ba.",
        "cba..cbbbba..aba",
        "cb...cbbbba...ba",
        "cb...cbbbba...ba",
        "cba..cbbbba..aba",
        ".cb...ccaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...aaaa...ba.",
        "cba..abbbba..aba",
        "cb...abbbba...ba",
        "cb...abbbba...ba",
        "cba..abbbba..aba",
        ".cb...aaaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
];

// Script drafts (phase 0): placeholders until the family redraws
// them by hand; each is named in `DRAFTS`.

/// Script draft (phase 0) of the hi-bit `STACKER`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const STACKER: [[&str; 16]; 2] = [
    [
        "......ccbb......",
        ".cccccccccccccc.",
        "ccbbccccbbbbbbbb",
        "ba....cbba....aa",
        "......cbba......",
        "...cccccccccc...",
        "...baacbbaaaa...",
        "...a..cbba..a...",
        "......cbba......",
        "....cccccccc....",
        "....bbcbbaaa....",
        "......cbba......",
        "......cbba......",
        ".......cb.......",
        "......bbba......",
        "......aaaa......",
    ],
    [
        "......ccbb......",
        ".cccccccccccccc.",
        "ccaaccccbbbbaabb",
        "ba....cbba....aa",
        "......cbba......",
        "...cccccccccc...",
        "...baacbbaaaa...",
        "...a..cbba..a...",
        "......cbba......",
        "....cccccccc....",
        "....bbcbbaaa....",
        "......cbba......",
        "......cbba......",
        ".......cb.......",
        "......bbba......",
        "......aaaa......",
    ],
];

/// Script draft (phase 0) of the hi-bit `STACKER_LEAD`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const STACKER_LEAD: [[&str; 16]; 2] = [
    [
        "......ccbb......",
        ".cccccccccccbbb.",
        "bbccbbbbbbbbccbb",
        "ba....cbba....aa",
        "......cbba......",
        "...ccccccccbb...",
        "...bbccbbacaa...",
        "...a..cbba..a...",
        "......cbba......",
        "....ccccccbb....",
        "....bbcbbaaa....",
        "......cbba......",
        "......cbba......",
        ".......cb.......",
        "......cccc......",
        "......cccb......",
    ],
    [
        "......ccbb......",
        ".cccccccccccbbb.",
        "bbccbbbbbbbbccbb",
        "ba....cbba....aa",
        "......cbba......",
        "...ccccccccbb...",
        "...bbccbbacaa...",
        "...a..cbba..a...",
        "......cbba......",
        "....ccccccbb....",
        "....bbcbbaaa....",
        "......cbba......",
        "......cbba......",
        ".......cb.......",
        "......cccc......",
        "......cccc......",
    ],
];

/// Script draft (phase 0) of the hi-bit `WALLER`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const WALLER: [[&str; 16]; 2] = [
    [
        "ccccb......................ccccb",
        "cbbbb......................bbbba",
        "cbabb......................bbaba",
        "cbabbccccccccccccccccccccccbbaba",
        "cbcbbccccccccccccccccccccccbbcba",
        "cbbbbccccccccccccccccccccccbbbba",
        "ccccbccccccccccccccccccccccbccca",
        "cbbbbaabbbaabbbaabbbaabbbaabbbba",
        "cbbbbccbbbaabbbccbbbaabbbccbbbba",
        "cbbbbaaaaaaaaaaaaaaaaaaaaaabbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb...a....a....a....a...bbbba",
        ".aaa........................aaa.",
    ],
    [
        "ccccb......................ccccb",
        "cbbbb......................bbbba",
        "cbabb......................bbaba",
        "cbabbccccccccccccccccccccccbbaba",
        "cbcbbccccccccccccccccccccccbbcba",
        "cbbbbccccccccccccccccccccccbbbba",
        "ccccbccccccccccccccccccccccbccca",
        "cbbbbaabbbaabbbaabbbaabbbaabbbba",
        "cbbbbaabbbccbbbaabbbccbbbaabbbba",
        "cbbbbaaaaaaaaaaaaaaaaaaaaaabbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb..bba..bba..bba..bba..bbbba",
        "cbbbb...a....a....a....a...bbbba",
        ".aaa........................aaa.",
    ],
];

/// One idle entry of a kind: two beats of `rows` in `palette`.
macro_rules! kind {
    ($name:expr, $class:expr, $palette:expr, $art:ident, $twin:expr) => {
        Entry {
            name: $name,
            class: $class,
            frames: plain!($palette; $art[0], $art[1]),
            twin: &[&$twin[0], &$twin[1]],
        }
    };
}

/// The cast family's registry.
pub const ALL: &[Entry] = &[
    kind!("DART", Class::Small, pal::DART, DART, hibit_cast::DART),
    kind!(
        "SWEEPER",
        Class::Small,
        pal::SWEEPER,
        SWEEPER,
        hibit_cast::SWEEPER
    ),
    kind!(
        "HUNTER",
        Class::Small,
        pal::HUNTER,
        HUNTER,
        hibit_cast::HUNTER
    ),
    kind!(
        "GUNSHIP",
        Class::Big,
        pal::GUNSHIP,
        GUNSHIP,
        hibit_cast::GUNSHIP
    ),
    kind!(
        "TURRET",
        Class::Small,
        pal::TURRET,
        TURRET,
        hibit_cast::TURRET
    ),
    kind!(
        "FREIGHTER",
        Class::Big,
        pal::FREIGHTER,
        FREIGHTER,
        hibit_cast::FREIGHTER
    ),
    kind!("LAYER", Class::Small, pal::LAYER, LAYER, hibit_cast::LAYER),
    kind!(
        "STACKER",
        Class::Small,
        pal::STACKER,
        STACKER,
        hibit_late::STACKER
    ),
    kind!(
        "STACKER_LEAD",
        Class::Small,
        pal::STACKER,
        STACKER_LEAD,
        hibit_late::STACKER_LEAD
    ),
    kind!(
        "WALLER",
        Class::Big,
        pal::WALLER,
        WALLER,
        hibit_late::WALLER
    ),
    Entry {
        name: "DRONE",
        class: Class::Small,
        frames: plain!(pal::DRONE; DRONE),
        twin: &[&hibit_cast::DRONE],
    },
    Entry {
        name: "DECOY",
        class: Class::Small,
        frames: plain!(pal::DECOY; DECOY),
        twin: &[&hibit_cast::DECOY],
    },
    kind!(
        "GUN_POD",
        Class::Pickup,
        pal::POD_FAN,
        GUN_POD,
        hibit_cast::GUN_POD
    ),
    kind!(
        "ITEM_POD",
        Class::Pickup,
        pal::POD_SHIELD,
        ITEM_POD,
        hibit_cast::ITEM_POD
    ),
    kind!("SCRAP", Class::Pickup, pal::SCRAP, SCRAP, hibit_cast::SCRAP),
    Entry {
        name: "POD_LETTERS",
        class: Class::Icon,
        frames: plain!(pal::POD_FAN; POD_LETTERS[0], POD_LETTERS[1], POD_LETTERS[2], POD_LETTERS[3], POD_LETTERS[4]),
        twin: &[
            &hibit_cast::POD_LETTERS[0],
            &hibit_cast::POD_LETTERS[1],
            &hibit_cast::POD_LETTERS[2],
            &hibit_cast::POD_LETTERS[3],
            &hibit_cast::POD_LETTERS[4],
        ],
    },
    Entry {
        name: "CRADLE",
        class: Class::Pickup,
        frames: plain!(pal::cradle(1); POD),
        twin: &[],
    },
    Entry {
        name: "PIP_ARMOURED",
        class: Class::Icon,
        frames: plain!(pal::elite(Elite::Armoured); ELITE_PIP),
        twin: &[&hibit_scene::PIP_ARMOURED],
    },
    Entry {
        name: "PIP_SHIELDED",
        class: Class::Icon,
        frames: plain!(pal::elite(Elite::Shielded); ELITE_PIP),
        twin: &[&hibit_scene::PIP_SHIELDED],
    },
    Entry {
        name: "PIP_GUNNER",
        class: Class::Icon,
        frames: plain!(pal::elite(Elite::Gunner); ELITE_PIP),
        twin: &[&hibit_scene::PIP_GUNNER],
    },
    kind!(
        "EXIT_BEACON",
        Class::Pickup,
        pal::BEACON,
        BEACON,
        hibit_scene::EXIT_BEACON
    ),
];

/// An enemy kind's entry: its idle beats.
pub fn enemy(kind: Kind) -> &'static Entry {
    let name = match kind {
        Kind::Dart => "DART",
        Kind::Sweeper => "SWEEPER",
        Kind::Hunter => "HUNTER",
        Kind::Gunship => "GUNSHIP",
        Kind::Turret => "TURRET",
        Kind::Freighter => "FREIGHTER",
        Kind::Layer => "LAYER",
        Kind::Stacker => "STACKER",
        Kind::Waller => "WALLER",
    };
    entry(name)
}

/// The entry called `name` in this family (a name the code knows; the
/// registry test walks them all).
pub fn entry(name: &str) -> &'static Entry {
    ALL.iter().find(|e| e.name == name).unwrap_or(&ALL[0])
}

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &["STACKER", "STACKER_LEAD", "WALLER"];
