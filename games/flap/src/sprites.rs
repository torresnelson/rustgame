//! The Flap art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.

/// The bat with its wings up, level and down, 16 x 10: the body is 10
/// px across like its hit circle, the wings reach 3 px past it.
#[rustfmt::skip]
pub const BAT: [[&str; 10]; 3] = [
    [
        "aa............aa",
        "aca..........aba",
        "acba..a..a..abba",
        ".abba.aaaa.abba.",
        "..abbacbbbabba..",
        "...abbbbbbbba...",
        "....abbbbbba....",
        ".....abbbba.....",
        "......a..a......",
        "................",
    ],
    [
        "................",
        "................",
        "......a..a......",
        "......aaaa......",
        "aaaaaacbbbaaaaaa",
        "acccbbbbbbbbbbba",
        ".abcbbbbbbbbbba.",
        "..a.abbbbbba.a..",
        ".....abbbba.....",
        "......a..a......",
    ],
    [
        "................",
        "................",
        "......a..a......",
        "......aaaa......",
        "....aacbbbaa....",
        "...acbbbbbbba...",
        "..acbbbbbbbbba..",
        ".acba.abba.abba.",
        "aca...abba...aba",
        "aa.....aa.....aa",
    ],
];

/// The bat stunned after a hit, wings folded.
#[rustfmt::skip]
pub const BAT_HIT: [&str; 10] = [
    "................",
    "................",
    "......a..a......",
    "....a.aaaa.a....",
    "...abaacbbaba...",
    "...abbbbbbbba...",
    "....abbbbbba....",
    "....abbbbbba....",
    ".....abbbba.....",
    "......aaaa......",
];

/// Its eyes (red, a gold glint), and dazed after a hit.
#[rustfmt::skip]
pub const EYES: [[&str; 10]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        ".......cb.cb....",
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
        "................",
        ".......c..c.....",
        "................",
        "................",
        "................",
        "................",
    ],
];
/// Where the bat's centre (its hit circle's) is on its sprite.
pub const BAT_CENTER: (i32, i32) = (8, 5);

/// A puff of fur and stars when the bat hits something, three frames.
#[rustfmt::skip]
pub const PUFF: [[&str; 12]; 3] = [
    [
        "............",
        "............",
        "............",
        "....a..a....",
        "...abbbba...",
        "....bccb....",
        "....bccb....",
        "...abbbba...",
        "....a..a....",
        "............",
        "............",
        "............",
    ],
    [
        "............",
        ".c........c.",
        "..a..a.a.a..",
        "...abbbba...",
        ".abb.cc.bba.",
        "..b.c..c.b..",
        "..b.c..c.b..",
        ".abb.cc.bba.",
        "...abbbba...",
        "..a.a..a.a..",
        ".c........c.",
        "............",
    ],
    [
        "c....a.....c",
        "..a.....a...",
        ".a........a.",
        "............",
        "a..........a",
        "............",
        "............",
        "a..........a",
        "............",
        ".a........a.",
        "...a....a...",
        "c.....a....c",
    ],
];

/// The rock roof, one 16 x 6 tile.
#[rustfmt::skip]
pub const ROCK: [&str; 6] = [
    "bbbcbbbbbbbcbbbb",
    "bcbbbbabcbbbbabb",
    "bbbbcbbbbbbbcbbb",
    "abbbbbabbbbabbba",
    "aabbaaaabbaaabaa",
    "aaaaaaaaaaaaaaaa",
];

/// The grass along the ground, one 16 x 6 tile.
#[rustfmt::skip]
pub const GRASS: [&str; 6] = [
    "..c.....c...c...",
    ".cbc.c.cbc.cbc.c",
    "cbbbcbcbbbcbbbcb",
    "bbbbbbbbbbbbbbbb",
    "abbbabbbbabbbabb",
    "aaba.aaba.aabaa.",
];

/// The soil under the grass, one 16 x 8 tile.
#[rustfmt::skip]
pub const SOIL: [&str; 8] = [
    "bbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbabbb",
    "bbcbabbbbbbbbbbb",
    "bbbabbbbbbcbbbbb",
    "bbbbbbbbbcbabbbb",
    "abbbbbbbbbabbbbb",
    "bbbbbbabbbbbbbab",
    "bbbbbbbbbbbbbbbb",
];

/// A column's capital: the wide slab at each side of a gap, 32 x 6.
#[rustfmt::skip]
pub const SLAB: [&str; 6] = [
    "cccccccccccccccccccccccccccccccb",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "cbbcbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
];
