//! The Burrow art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), lit from the top left. Actors are 16 x 16, one
//! cell; the mole is three layers (body, helmet, snout and paws) drawn on
//! top of each other so it can have more than three colours. Kept one
//! row per line (no rustfmt) so they read as pictures.

/// A beetle seen from the side, facing right, two steps of its legs.
#[rustfmt::skip]
pub const BEETLE: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "....aaaaa.......",
        "..aacccbbaa.....",
        ".acccbbbbbba....",
        ".acbbbbbbbbaaa..",
        "acbbbbbbbbbacca.",
        "abbbbbbbbbbabbba",
        "abbbbbbbbbbabba.",
        ".aabbbbbbbbaaa..",
        "..aaaaaaaaaa....",
        ".a..a...a...a...",
        "a...a...a....a..",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "....aaaaa.......",
        "..aacccbbaa.....",
        ".acccbbbbbba....",
        ".acbbbbbbbbaaa..",
        "acbbbbbbbbbacca.",
        "abbbbbbbbbbabbba",
        "abbbbbbbbbbabba.",
        ".aabbbbbbbbaaa..",
        "..aaaaaaaaaa....",
        "..a...a...a.a...",
        "..a...a...a..a..",
        "................",
        "................",
    ],
];

/// A beetle's eye, over [`BEETLE`].
#[rustfmt::skip]
pub const EYE: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".............ca.",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// A digger's steel pincers, over [`BEETLE`].
#[rustfmt::skip]
pub const PINCERS: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..............ac",
    ".............abc",
    "................",
    "................",
    "..............ab",
    ".............abc",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// A boulder: a lumpy stone lit from the top left, a crack or two.
#[rustfmt::skip]
pub const BOULDER: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "...aaccbbbbaa...",
    "..acccbbbbbbba..",
    ".accbbbbbbbbbba.",
    ".acbbbbbbabbbba.",
    "acbbbbbbbbabbbba",
    "acbbbbbbbbbbbbba",
    "abbbbabbbbbbbbba",
    "abbbbbabbbbbbaba",
    "abbbbbbbbbbbbaba",
    ".abbbbbbbbbbaaa.",
    ".abbbbbbbbbaaaa.",
    "..aabbbbbaaaaa..",
    "....aaaaaaaa....",
    "................",
];

/// A crystal set in the dirt, 12 x 11.
#[rustfmt::skip]
pub const CRYSTAL: [&str; 11] = [
    "....aaaa....",
    "...acccba...",
    "..accbbbba..",
    ".accbbbbbba.",
    "aaaaaaaaaaaa",
    "abccbbbbbbba",
    ".abcbbbbbba.",
    "..abcbbbba..",
    "...abcbba...",
    "....abba....",
    ".....aa.....",
];

/// A pile of gold where a boulder broke.
#[rustfmt::skip]
pub const GOLD: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......aaa.......",
    ".....abcba......",
    "....abbcbba.aa..",
    "..aabbbbbbaabca.",
    ".abcbbaabbbbbbba",
    "abbbbabcbbabbbba",
    "abbbbbbbbbbbbbba",
    ".aaaaaaaaaaaaaa.",
];

/// The lamp's bolt, pulsing (6 x 6).
#[rustfmt::skip]
pub const SHOT: [[&str; 6]; 2] = [
    [
        ".abba.",
        "abccba",
        "bccccb",
        "bccccb",
        "abccba",
        ".abba.",
    ],
    [
        "..aa..",
        ".abba.",
        "abccba",
        "abccba",
        ".abba.",
        "..aa..",
    ],
];

/// The den: a dark hole framed in old timber.
#[rustfmt::skip]
pub const DEN: [&str; 16] = [
    "cccccccccccccccc",
    "cbbbbbbbbbbbbbba",
    "cbaaaaaaaaaaaaba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
    "cba..........aba",
];

/// A life: the mole's head in its helmet (8 x 8).
#[rustfmt::skip]
pub const ICON: [&str; 8] = [
    "..bbbb..",
    ".bbbbbb.",
    "aaaaaaaa",
    ".acccca.",
    "acaccaca",
    "acccccca",
    ".acccca.",
    "..aaaa..",
];

/// Soil: a cell of earth with grit lit from the top left.
#[rustfmt::skip]
pub const DIRT: [&str; 16] = [
    "bbbbbbbbbbbbbbbb",
    "bbcbbbbbbbbbbbbb",
    "bbbabbbbbbbcbbbb",
    "bbbbbbbbbbbbabbb",
    "bbbbbbcbbbbbbbbb",
    "bbbbbbbabbbbbbcb",
    "bcbbbbbbbbbbbbba",
    "bbabbbbbbbbbbbbb",
    "bbbbbbbbbcbbbbbb",
    "bbbbbbbbbbabbbbb",
    "bbbbcbbbbbbbbbbb",
    "bbbbbabbbbbbbcbb",
    "bbbbbbbbbbbbbbab",
    "bcbbbbbbbbbbbbbb",
    "bbabbbbbcbbbbbbb",
    "bbbbbbbbbabbbbbb",
];

/// Grass along the surface (16 x 6).
#[rustfmt::skip]
pub const GRASS: [&str; 6] = [
    "..c.......c...c.",
    ".cb..c...cb..cb.",
    "cbbccbc.cbbccbbc",
    "bbbbbbbbbbbbbbbb",
    "abbabbbabbabbbab",
    "aaaaaaaaaaaaaaaa",
];

/// The mole facing right, two steps (body layer).
#[rustfmt::skip]
pub const SIDE_BODY: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "...aacccccccaa..",
        "..acccbbbbbbb.a.",
        ".acbbbbbbbbbb...",
        ".abbbbbbbbbbb...",
        "acbbbbbbbbbbbaa.",
        "abbbbbbbbbbbba..",
        "abbbbbbbbbbb....",
        ".abbbbbbbbb.....",
        "..aabbbbbbaa....",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "...aacccccccaa..",
        "..acccbbbbbbb.a.",
        ".acbbbbbbbbbb...",
        ".abbbbbbbbbbb...",
        "acbbbbbbbbbbbaa.",
        "abbbbbbbbbbbb...",
        "abbbbbbbbbbb....",
        ".abbbbbbbbbbba..",
        "..aabbbbbbaa....",
        "................",
        "................",
    ],
];

/// The mole facing right, two steps (helmet layer).
#[rustfmt::skip]
pub const SIDE_HELMET: [[&str; 16]; 2] = [
    [
        "................",
        "......aaaaa.....",
        ".....abbbbba....",
        "....abbbbbbbc...",
        "...aaaaaaaaaaa..",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "......aaaaa.....",
        ".....abbbbba....",
        "....abbbbbbbc...",
        "...aaaaaaaaaaa..",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// The mole facing right, two steps (snout layer).
#[rustfmt::skip]
pub const SIDE_SNOUT: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".............a..",
        ".............bba",
        ".............bbb",
        "................",
        "................",
        "............bc..",
        "...........bbcc.",
        "................",
        "..bcc....bcc....",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".............a..",
        ".............bba",
        ".............bbb",
        "................",
        ".............bc.",
        "............bbcc",
        "................",
        "................",
        "...bcc..bcc.....",
        "................",
    ],
];

/// The mole facing the viewer, two beats (body layer).
#[rustfmt::skip]
pub const FRONT_BODY: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "..aacccccccbaa..",
        ".acc.cccccc.bba.",
        ".acbbbb..bbbbba.",
        ".abbbbb..bbbbba.",
        "..abbbbbbbbbba..",
        "..bbbbbbbbbbbb..",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "..aacccccccbaa..",
        ".acc.cccccc.bba.",
        ".acbbbb..bbbbba.",
        "..abbbb..bbbba..",
        "..bbbbbbbbbbbb..",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "................",
        "................",
    ],
];

/// The mole facing the viewer, two beats (helmet layer).
#[rustfmt::skip]
pub const FRONT_HELMET: [[&str; 16]; 2] = [
    [
        "................",
        ".....aaaaaa.....",
        "....abbccbba....",
        "...abbbccbbba...",
        "..aaaaaaaaaaaa..",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        ".....aaaaaa.....",
        "....abbccbba....",
        "...abbbccbbba...",
        "..aaaaaaaaaaaa..",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// The mole facing the viewer, two beats (snout layer).
#[rustfmt::skip]
pub const FRONT_SNOUT: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....a......a....",
        ".......bb.......",
        ".......bb.......",
        "bc............bc",
        "bb............bb",
        "................",
        "................",
        "................",
        "...bcc....bcc...",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....a......a....",
        ".......bb.......",
        "cb.....bb.....bc",
        "bb............bb",
        "................",
        "................",
        "................",
        "................",
        "..bcc......bcc..",
        "................",
    ],
];
