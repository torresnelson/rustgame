//! The Swarm art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from above. Creatures
//! have two frames that swap on every beat of the march. Kept one row per
//! line (no rustfmt) so they read as pictures.

/// Top row (30 points): a moth with feelers, beating its wings.
#[rustfmt::skip]
pub const MOTH: [[&str; 16]; 2] = [
    [
        "...a............a...",
        "....a..........a....",
        "cc...a..cbbc..a...cc",
        "cbc...acbbbbca...cbc",
        "cbbc..cbcaacbc..cbbc",
        "cbbbccbbcaacbbccbbbc",
        "cbbbbbbbbbbbbbbbbbbc",
        ".cbbbbbabbbbabbbbbc.",
        "..abbbbabbbbabbbba..",
        "...aabbbbbbbbbbaa...",
        ".....abbbbbbbba.....",
        "......abbbbbba......",
        ".......abbbba.......",
        "......a.abba.a......",
        ".....a...aa...a.....",
        "....................",
    ],
    [
        "....a..........a....",
        ".....a........a.....",
        "......a.cbbc.a......",
        ".......cbbbbc.......",
        "......cbcaacbc......",
        "....ccbbcaacbbcc....",
        "..ccbbbbbbbbbbbbcc..",
        ".cbbbbbabbbbabbbbbc.",
        "cbbbbbbabbbbabbbbbbc",
        "cbbbbaabbbbbbaabbbbc",
        "cbbaa.abbbbbba.aabbc",
        "cba....abbbba....abc",
        "ca.....a.bb.a.....ac",
        "a.....a..aa..a.....a",
        ".....a........a.....",
        "....................",
    ],
];

/// Middle row (20 points): a shelled beetle with horns, walking.
#[rustfmt::skip]
pub const BEETLE: [[&str; 16]; 2] = [
    [
        ".....a........a.....",
        "......a......a......",
        ".......cbbbba.......",
        "......cbcbbcba......",
        "......cbbbbbba......",
        "....ccbbbbbbbbcc....",
        "a..cbbbbbaabbbbbc..a",
        ".a.cbccbbaabbccbc.a.",
        "..acbbbbbaabbbbbca..",
        "...abbbbbaabbbbba...",
        "..a.abbbbaabbbba.a..",
        ".a...aabbaabbaa...a.",
        "....a..a....a..a....",
        "...a..a......a..a...",
        "....................",
        "....................",
    ],
    [
        ".....a........a.....",
        "......a......a......",
        ".......cbbbba.......",
        "......cbcbbcba......",
        "......cbbbbbba......",
        "....ccbbbbbbbbcc....",
        ".a.cbbbbbaabbbbbc.a.",
        "a..cbccbbaabbccbc..a",
        "a.acbbbbbaabbbbbca.a",
        ".a.abbbbbaabbbbba.a.",
        "....abbbbaabbbba....",
        ".....aabbaabbaa.....",
        "...a..a......a..a...",
        "....a..a....a..a....",
        "....................",
        "....................",
    ],
];

/// The two bottom rows (10 points): a one-eyed jelly, its eye glancing
/// about and its tentacles curling.
#[rustfmt::skip]
pub const BLOB: [[&str; 16]; 2] = [
    [
        "....................",
        ".......ccbbbb.......",
        ".....ccbbbbbbbb.....",
        "....cbbbbbbbbbbb....",
        "...cbbbbccccbbbbb...",
        "..cbbbbccccccbbbbb..",
        "..cbbbbccaaccbbbbb..",
        ".cbbbbbccaaccbbbbbb.",
        ".cbbbbbbccccbbbbbbb.",
        ".cbbbbbbbbbbbbbbbba.",
        ".abbbbbbbbbbbbbbbba.",
        "..abbbabbbbbbabbba..",
        "..ab.ab.abba.ba.ba..",
        ".ab..ab..ab..ba..ba.",
        ".a...a....a...a...a.",
        "....................",
    ],
    [
        "....................",
        ".......ccbbbb.......",
        ".....ccbbbbbbbb.....",
        "....cbbbbbbbbbbb....",
        "...cbbbbccccbbbbb...",
        "..cbbbbccccccbbbbb..",
        "..cbbbbcccaacbbbbb..",
        ".cbbbbbcccaacbbbbbb.",
        ".cbbbbbbccccbbbbbbb.",
        ".cbbbbbbbbbbbbbbbba.",
        ".abbbbbbbbbbbbbbbba.",
        "..abbbabbbbbbabbba..",
        "..ab.ba.abba.ab.ba..",
        "..a..ba..ab..ab..a..",
        "...a...a..a..a...a..",
        "....................",
    ],
];

/// The player's cannon on its treads: a barrel, a hull with two lamps.
#[rustfmt::skip]
pub const CANNON: [&str; 12] = [
    ".........cb.........",
    ".........cb.........",
    "........ccba........",
    "........cbba........",
    "...cccccbbbbbbbba...",
    "..cbbbbbbbbbbbbbba..",
    ".cbbccbbbbbbbbccbba.",
    "cbbbbbbbbbbbbbbbbbba",
    "cbaaaaaaaaaaaaaaaaba",
    "abcbcbcbcbcbcbcbcbca",
    ".aaaaaaaaaaaaaaaaaa.",
    "....................",
];

/// A cannon left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 6] = [
    "....c....",
    "...cba...",
    ".cbbbbba.",
    "cbbbbbbba",
    "abcbcbcba",
    ".aaaaaaa.",
];

/// The bonus flyer: a saucer under a glass dome, its band of lights
/// running (two frames).
#[rustfmt::skip]
pub const FLYER: [[&str; 12]; 2] = [
    [
        "............................",
        "............cccc............",
        "..........ccbbbbba..........",
        ".........cbcbbbbbba.........",
        ".....cccbbbbbbbbbbbbbba.....",
        "..cbbbbbbbbbbbbbbbbbbbbbba..",
        "caacaaacaaacaaacaaacaaacaaaa",
        ".abbbbbbbbbbbbbbbbbbbbbbbba.",
        "...aaabbbbbbbbbbbbbbbbaaa...",
        "......aaa..aaaaaa..aaa......",
        ".......c..............c.....",
        "............................",
    ],
    [
        "............................",
        "............cccc............",
        "..........ccbbbbba..........",
        ".........cbcbbbbbba.........",
        ".....cccbbbbbbbbbbbbbba.....",
        "..cbbbbbbbbbbbbbbbbbbbbbba..",
        "caaaacaaacaaacaaacaaacaaacaa",
        ".abbbbbbbbbbbbbbbbbbbbbbbba.",
        "...aaabbbbbbbbbbbbbbbbaaa...",
        "......aaa..aaaaaa..aaa......",
        "........b............b......",
        "............................",
    ],
];

/// A falling bomb: a glowing drop with a white core at its head (the
/// bottom) and a flickering tail (two frames).
#[rustfmt::skip]
pub const BOMB: [[&str; 8]; 2] = [
    [
        ".a..",
        "..a.",
        ".b..",
        ".bb.",
        "bccb",
        "bccb",
        ".bb.",
        "....",
    ],
    [
        "..a.",
        ".a..",
        "..b.",
        ".bb.",
        "bccb",
        "bccb",
        "abba",
        ".aa.",
    ],
];
