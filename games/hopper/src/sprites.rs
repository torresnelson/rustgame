//! The Hopper art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures. A field
//! cell is 20 px.

/// The hopper facing up, sitting and mid-hop, 12 x 12 like its hit box;
/// facing down is the same flipped.
#[rustfmt::skip]
pub const HOP_UP: [[&str; 12]; 2] = [
    [
        "..cb....cb..",
        ".cbba..cbba.",
        ".bbbbbbbbba.",
        "c.bbbbbbba.c",
        "bc.bbbbbb.cb",
        ".bbbbcbbbba.",
        "..bbbbbbbb..",
        ".abbbbbbbba.",
        "abbabbbbabba",
        "ab..abba..ba",
        "aa...aa...aa",
        "............",
    ],
    [
        "..cb....cb..",
        ".cbba..cbba.",
        "cbbbbbbbbbac",
        "b.bbbbbbba.b",
        "..bbbbbbbb..",
        "..bbbcbbbb..",
        "..abbbbbba..",
        "...abbbba...",
        "..ab.aa.ba..",
        ".ab......ba.",
        ".a........a.",
        "aa........aa",
    ],
];

/// Its eyes facing up (whites and pupils), drawn over [`HOP_UP`].
#[rustfmt::skip]
pub const EYES_UP: [&str; 12] = [
    "..cc....cc..",
    "..ac....ca..",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// The hopper facing left, sitting and mid-hop; facing right is the
/// same flipped.
#[rustfmt::skip]
pub const HOP_SIDE: [[&str; 12]; 2] = [
    [
        "............",
        "..cc........",
        ".cbbbb......",
        "cbbbbbbbb...",
        "bbbbbbbbbbb.",
        ".bbbcbbbbbba",
        "..bbbbbbbbba",
        ".abbbbbbbaba",
        "cb.abbbbabba",
        "ba..aaaabbba",
        ".....aaaaaa.",
        "............",
    ],
    [
        "............",
        "..cc........",
        ".cbbbb......",
        "cbbbbbbbbb..",
        "bbbbbbbbbbbb",
        ".bbbcbbbbbab",
        "c.bbbbbbba.a",
        "b..abbbba...",
        "b....aa.....",
        "............",
        "............",
        "............",
    ],
];

/// Its eye facing left, drawn over [`HOP_SIDE`].
#[rustfmt::skip]
pub const EYES_SIDE: [&str; 12] = [
    "............",
    "..cc........",
    "..ac........",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// A car seen from above facing right (flipped to face left), 20 x 14
/// in its 20 px cell.
#[rustfmt::skip]
pub const CAR: [&str; 14] = [
    "....................",
    "..cccccccccccccccc..",
    ".cbbbbbbbbbbbbbbbbb.",
    ".cbbbbbbbbccccbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".cbbbbbbbcbbbbbbbbba",
    ".abbbbbbbbaaaabbbbba",
    ".abbbbbbbbbbbbbbbbb.",
    "..aaaaaaaaaaaaaaaa..",
    "....................",
];

/// A car's tyres, windows and headlights.
#[rustfmt::skip]
pub const CAR_GLASS: [&str; 14] = [
    "...aaaa.....aaaa....",
    "....................",
    "....................",
    "....................",
    "....bb.....bbb......",
    "....bb.....bbbb...c.",
    "....bb.....bbbb.....",
    "....bb.....bbbb.....",
    "....bb.....bbbb...c.",
    "....bb.....bbb......",
    "....................",
    "....................",
    "....................",
    "...aaaa.....aaaa....",
];

/// A truck facing right: a long box trailer and a cab, 40 x 14.
#[rustfmt::skip]
pub const TRUCK: [&str; 14] = [
    "........................................",
    ".ccccccccccccccccccccccccccc..ccccccc...",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbba.cbbbbbbbb..",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbba.cbbbbbbbba.",
    ".cbaaaaaaaaaaaaaaaaaaaaaabba.cbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbba.cbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbbaacbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbbaacbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbba.cbbbbbbbba.",
    ".cbaaaaaaaaaaaaaaaaaaaaaabba.cbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbbbbbbbbbbba.cbbbbbbbba.",
    ".abbbbbbbbbbbbbbbbbbbbbbbbba.abbbbbbbb..",
    "..aaaaaaaaaaaaaaaaaaaaaaaaa...aaaaaaa...",
    "........................................",
];

/// The truck's tyres, windscreen and headlights.
#[rustfmt::skip]
pub const TRUCK_GLASS: [&str; 14] = [
    "...aaaa....aaaa.......aaaa......aaaa....",
    "........................................",
    "........................................",
    "....................................b...",
    "...................................bb...",
    "...................................bb.c.",
    "...................................bb...",
    "...................................bb...",
    "...................................bb.c.",
    "...................................bb...",
    "....................................b...",
    "........................................",
    "........................................",
    "...aaaa....aaaa.......aaaa......aaaa....",
];

/// A log's left end, a stretch of bark (repeated) and its right end,
/// 14 px tall.
#[rustfmt::skip]
pub const LOG_LEFT: [&str; 14] = [
    "..aaaa",
    ".acccb",
    "accbcb",
    "acbacb",
    "acbacb",
    "acbacb",
    "acbacb",
    "acbacb",
    "acbacb",
    "acbacb",
    "acbacb",
    "accbcb",
    ".abbbb",
    "..aaaa",
];
#[rustfmt::skip]
pub const LOG_BARK: [&str; 14] = [
    "aaaaaaaa",
    "cccbcccc",
    "bbbbbbbb",
    "bbabbbba",
    "abbbbabb",
    "bbbbbbbb",
    "bbbbabbb",
    "abbbbbbb",
    "bbbabbbb",
    "bbbbbbab",
    "babbbbbb",
    "bbbbbbbb",
    "abbbabba",
    "aaaaaaaa",
];
#[rustfmt::skip]
pub const LOG_RIGHT: [&str; 14] = [
    "aaaa..",
    "bbbba.",
    "bbbbba",
    "bbbbba",
    "abbbba",
    "bbbbba",
    "bbbbba",
    "bbbbba",
    "bbabba",
    "bbbbba",
    "bbbbba",
    "bbbbba",
    "abbba.",
    "aaaa..",
];

/// A lily pad, rocking a little (two frames), 18 x 16.
#[rustfmt::skip]
pub const LILY: [[&str; 16]; 2] = [
    [
        "......cccc.cc.....",
        "....ccbbbb.bbcc...",
        "...cbbbbbb.bbbbc..",
        "..cbbbbbbba.bbbba.",
        ".cbbbbbbbba.bbbbba",
        ".cbbbbbbbbb.bbbbba",
        "cbbbbbbbbbbbbbbbba",
        "cbbbbbbcbbbbbbbbba",
        "cbbbbbbbcbbbbbbbba",
        "cbbbbbbbbcbbbbbbba",
        ".bbbbbbbbbbbbbbbba",
        ".abbbbbbbbbbbbbba.",
        "..abbbbbbbbbbbba..",
        "...aabbbbbbbbaa...",
        ".....aaaaaaaa.....",
        "..................",
    ],
    [
        "..................",
        ".....cccc.cc......",
        "...ccbbbb.bbcc....",
        "..cbbbbbb.bbbbc...",
        ".cbbbbbbba.bbbba..",
        "cbbbbbbbba.bbbbba.",
        "cbbbbbbbbb.bbbbba.",
        "cbbbbbbbbbbbbbbbba",
        "cbbbbbbcbbbbbbbbba",
        "cbbbbbbbcbbbbbbbba",
        ".bbbbbbbbcbbbbbbba",
        ".abbbbbbbbbbbbbba.",
        "..abbbbbbbbbbbba..",
        "...aabbbbbbbbaa...",
        ".....aaaaaaaa.....",
        "..................",
    ],
];

/// A flower on some lily pads.
#[rustfmt::skip]
pub const FLOWER: [&str; 5] = [
    ".c.c.",
    "cbcbc",
    ".bab.",
    "cbcbc",
    ".c.c.",
];

/// River water, two frames of waves, one 16 x 10 tile.
#[rustfmt::skip]
pub const WATER: [[&str; 10]; 2] = [
    [
        "aaaaaaaaaaaaaaaa",
        "aaabbaaaaaaaaaaa",
        "aabaabaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaacaaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaabbaa",
        "aaaaaaaaaaabaaba",
        "aaaaaaaaaaaaaaaa",
        "aaacaaaaaaaaaaaa",
    ],
    [
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaabbaaaaaaaaaaa",
        "aabaabaaaaacaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaabbaa",
        "aaacaaaaaaabaaba",
        "aaaaaaaaaaaaaaaa",
    ],
];

/// The hedge's leaves, one 10 x 10 tile.
#[rustfmt::skip]
pub const HEDGE: [&str; 10] = [
    "bbcbbbbcbb",
    "bcccbbcccb",
    "bbcbabbcba",
    "abbbbabbbb",
    "bbbcbbbbcb",
    "bbcccbbccc",
    "abbcbabbcb",
    "bbbbbbabbb",
    "bcbbabbbba",
    "aabbbbaabb",
];

/// Sand on the banks, one 20 x 20 tile.
#[rustfmt::skip]
pub const SAND: [&str; 20] = [
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbcbbbbb",
    "bbbcbbbbbbbbbbabbbbb",
    "bbbabbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbccbbbbbbbbb",
    "bbbbbbbbcbbabbbbbbcb",
    "bbbbbbbbbaabbbbbbbab",
    "bcbbbbbbbbbbbbbbbbbb",
    "babbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbcbbbb",
    "bbbbbbbbbbbbbbbabbbb",
    "bbbbbcbbbbbbbbbbbbbb",
    "bbbbbabbbbbbbbbbbbbb",
    "bbbbbbbbbbbbcbbbbbbb",
    "bbbbbbbbbbbbabbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbcbbbbbbbbbbbbbbcbb",
    "bbabbbbbbbbbbbbbbabb",
    "bbbbbbbbbbbbbbbbbbbb",
];

/// Asphalt, one 20 x 20 tile.
#[rustfmt::skip]
pub const ASPHALT: [&str; 20] = [
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbcbbbbbb",
    "bbbabbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbab",
    "bbbbbbbcbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "babbbbbbbbbbbabbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbcbbb",
    "bbbbbbabbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbcbbbbbbbb",
    "bbcbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbabb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbabbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbcbbbb",
    "bbbbabbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbbbbbb",
];

/// A splash where the hopper went in, four frames growing out.
#[rustfmt::skip]
pub const SPLASH: [[&str; 16]; 4] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "......c..c......",
        ".....cbccbc.....",
        "......cbbc......",
        ".....abbbba.....",
        "......aaaa......",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "......c...c.....",
        "...c..cb.bc..c..",
        "....cb.c..c.bc..",
        "...c.cbccbbc..c.",
        "....cbbcbbccb...",
        "...abbbccbbbba..",
        "....abbbbbbba...",
        ".....aabbbaa....",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "..c.....c....c..",
        "....c........c..",
        ".c.....c..c.....",
        "...c..........c.",
        "....aaaaaaaa....",
        "..aab......baa..",
        ".ab..........ba.",
        ".a............a.",
        ".ab..........ba.",
        "..aab......baa..",
        "....aaaaaaaa....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "...aaaaaaaaaa...",
        ".aa..........aa.",
        "a..............a",
        "a......bb......a",
        "a.....b..b.....a",
        "a......bb......a",
        ".aa..........aa.",
        "...aaaaaaaaaa...",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// A squashed hopper, flat on the road.
#[rustfmt::skip]
pub const SPLAT: [&str; 16] = [
    "................",
    "...b.......b....",
    "....b..cc.b.....",
    ".b...bbbbbb..b..",
    "..bbbbbbbbbbbb..",
    "...bbcbbbbcbb...",
    ".bbbbbbbbbbbbbb.",
    "..abbbbbbbbbbba.",
    "...abbbbbbbbba..",
    ".bbbbbbbbbbbbbb.",
    "..abbbbbbbbbba..",
    "...ab.abbba.ba..",
    "..a...aaaa...a..",
    ".a....a..a....a.",
    "................",
    "................",
];

/// A small hopper for the LIVES box and the legend.
#[rustfmt::skip]
pub const ICON: [&str; 8] = [
    ".cb..cb.",
    "cbbbbbba",
    "bbbbbbba",
    ".bbcbba.",
    "abbbbbba",
    "ab.aa.ba",
    "a......a",
    "........",
];
