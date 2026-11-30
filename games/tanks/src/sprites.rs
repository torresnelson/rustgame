//! The Tanks art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures. A tank's
//! hull is as wide as its hit circle and drawn centred on it; its turret
//! and gun go on top, the gun at the tank's exact angle.

/// A tank's hull with tracks, in four lines (each good for two headings
/// that face opposite ways): along x, down-right, along y, down-left.
/// Two frames each, the treads a pixel apart, 14 x 14.
#[rustfmt::skip]
pub const HULLS: [[[&str; 14]; 2]; 4] = [
    [
        [
            "aaaaaaaaaaaaaa",
            "aababababababa",
            "aaaaaaaaaaaaaa",
            ".ccccccccccca.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".aaaaaaaaaaaa.",
            "aaaaaaaaaaaaaa",
            "aababababababa",
            "aaaaaaaaaaaaaa",
        ],
        [
            "aaaaaaaaaaaaaa",
            "ababababababaa",
            "aaaaaaaaaaaaaa",
            ".ccccccccccca.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".cbbbbbbbbbba.",
            ".aaaaaaaaaaaa.",
            "aaaaaaaaaaaaaa",
            "ababababababaa",
            "aaaaaaaaaaaaaa",
        ],
    ],
    [
        [
            "......aaaa....",
            ".....caabba...",
            "....cbbaaaba..",
            "...cbbbbaaaaa.",
            "..cbbbbbbaabaa",
            ".cbbbbbbbbaaaa",
            "aabbbbbbbbbaaa",
            "aaabbbbbbbbbaa",
            "abaabbbbbbbba.",
            "abaaabbbbbba..",
            ".abbaabbbba...",
            "..aabaabba....",
            "...aaaaaa.....",
            "....aaaa......",
        ],
        [
            "......aaaa....",
            ".....caaaaa...",
            "....cbbaabaa..",
            "...cbbbbaabba.",
            "..cbbbbbbaaaba",
            ".cbbbbbbbbaaba",
            "aabbbbbbbbbaaa",
            "aaabbbbbbbbbaa",
            "aaaabbbbbbbba.",
            "aabaabbbbbba..",
            ".aaaaabbbba...",
            "..abaaabba....",
            "...abbaaa.....",
            "....aaaa......",
        ],
    ],
    [
        [
            "aaa........aaa",
            "aaacccccccaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abaaaaaaaaaaba",
            "aaa........aaa",
        ],
        [
            "aaa........aaa",
            "abacccccccaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaacbbbbbbaaaa",
            "abacbbbbbbaaba",
            "aaaaaaaaaaaaaa",
            "aaa........aaa",
        ],
    ],
    [
        [
            "....aaaa......",
            "...abbaca.....",
            "..abaacbba....",
            ".aabacbbbba...",
            "aabacbbbbbba..",
            "aaacbbbbbbbba.",
            "aacbbbbbbbbbaa",
            "acbbbbbbbbbaaa",
            ".abbbbbbbbaaba",
            "..abbbbbbaaaba",
            "...abbbbaaaba.",
            "....abbaabaa..",
            ".....aaaaaa...",
            "......aaaa....",
        ],
        [
            "....aaaa......",
            "...aaaaca.....",
            "..aabacbba....",
            ".abaacbbbba...",
            "abaacbbbbbba..",
            "abacbbbbbbbba.",
            "aacbbbbbbbbbaa",
            "acbbbbbbbbbaaa",
            ".abbbbbbbbaaaa",
            "..abbbbbbaabaa",
            "...abbbbaabaa.",
            "....abbaaaba..",
            ".....aaabba...",
            "......aaaa....",
        ],
    ],
];

/// The turret dome over the middle of the hull, 6 x 6.
#[rustfmt::skip]
pub const TURRET: [&str; 6] = [
    ".ccbb.",
    "ccbbba",
    "cbbbba",
    "cbbbaa",
    "bbbaaa",
    ".aaaa.",
];

/// A shell in flight, pulsing (two frames), 3 x 3: as wide as its hit
/// circle.
#[rustfmt::skip]
pub const SHELL: [[&str; 3]; 2] = [
    [
        "aba",
        "bcb",
        "aba",
    ],
    [
        ".b.",
        "bcb",
        ".b.",
    ],
];

/// The flash at the muzzle just after a shot, 5 x 5.
#[rustfmt::skip]
pub const MUZZLE: [&str; 5] = [
    "..a..",
    ".aba.",
    "abcba",
    ".aba.",
    "..a..",
];

/// A round won (or still to win) in the HUD, 7 x 7.
#[rustfmt::skip]
pub const MEDAL: [&str; 7] = [
    "..aaa..",
    ".accba.",
    "acbbbba",
    "acbbbba",
    "abbbbaa",
    ".abbaa.",
    "..aaa..",
];

/// A tile of grass: a few blades and shaded tufts, 16 x 16.
#[rustfmt::skip]
pub const GRASS: [&str; 16] = [
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbbbbb",
    "bbcbcbbbbbbbbbbb",
    "bbbabbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbcbbbb",
    "bbbbbbbbbbcacbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bbbbbabbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "bcbbbbbbbbbbbbcb",
    "cbcbbbbbbbbbbcbc",
    "babbbbbbbbbbbbab",
    "bbbbbbbbbbbbbbbb",
];
