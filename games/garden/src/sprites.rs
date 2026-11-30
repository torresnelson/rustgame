//! The Garden art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Parts that need more than three colours are a second sprite drawn on
//! top (the worm's flower and eyes, the toadstools' stems and spots, the
//! snail's shell). Creatures face right; flips give left. Kept one row
//! per line (no rustfmt) so they read as pictures.

/// The gnome-bot: a pointed hat, a lit visor, a white beard and a coat,
/// 10 x 12 like its hit box.
#[rustfmt::skip]
pub const BOT: [&str; 12] = [
    "....ca....",
    "...cba....",
    "...cbba...",
    "..cbbba...",
    "..cbbbba..",
    ".aaaaaaaa.",
    ".abcbbcba.",
    ".acccccca.",
    "abccccccba",
    "abbcccbbba",
    "abbbcbbbba",
    ".aa....aa.",
];

/// A small bot for the lives box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 8] = [
    "...c...",
    "..cba..",
    ".cbbba.",
    "aaaaaaa",
    ".acbca.",
    ".accca.",
    "abbcbba",
    ".a...a.",
];

/// A vine worm segment: a leafy pod on little legs that step in turn.
#[rustfmt::skip]
pub const SEGMENT: [[&str; 12]; 2] = [
    [
        "....aaaa....",
        "..aacccbaa..",
        ".acccbbbbba.",
        ".accbbbbbba.",
        "acbbbbbbbbba",
        "acbbabbbabba",
        "abbbbabbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..aabbbbaa..",
        ".a..aaaa..a.",
        "a..a....a..a",
    ],
    [
        "....aaaa....",
        "..aacccbaa..",
        ".acccbbbbba.",
        ".accbbbbbba.",
        "acbbbbbbbbba",
        "acbbabbbabba",
        "abbbbabbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..aabbbbaa..",
        "..a.aaaa.a..",
        "..a.a..a.a..",
    ],
];

/// The worm's head facing right: a round bulb with a mouth.
#[rustfmt::skip]
pub const HEAD: [&str; 12] = [
    "............",
    "............",
    "...aaaaaa...",
    "..acccbbbaa.",
    ".accbbbbbbba",
    "acbbbbbbbbba",
    "acbbbbbbbbba",
    "abbbbbbbbbba",
    "abbbbbbbaaba",
    ".abbbbbbbbaa",
    "..aabbbbbaa.",
    "....aaaaa...",
];

/// The flower on the head's crown, drawn over `HEAD`.
#[rustfmt::skip]
pub const FLOWER: [&str; 12] = [
    "..cb.cb.....",
    ".cbbcbbb....",
    "..bbabb.....",
    ".cbbbbbb....",
    "..bb.bb.....",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// The head's eyes, drawn over `HEAD` (facing right).
#[rustfmt::skip]
pub const EYES: [&str; 12] = [
    "............",
    "............",
    "............",
    "............",
    "......cc.cc.",
    "......ca.ca.",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// Toadstool caps by hits left (1 to 4): a stub, half a cap, a bitten
/// cap, a whole one.
#[rustfmt::skip]
pub const CAP: [[&str; 12]; 4] = [
    [
        "............",
        "............",
        "............",
        "............",
        "...aaa......",
        "..acbbaa....",
        ".aaaaaaaa...",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
    [
        "............",
        "..aaaa......",
        ".acbbba.....",
        "acbbbbba....",
        "abbbbbbba...",
        "abbbbbbbbaa.",
        ".aaaaaaaaaa.",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
    [
        "...aaaa.....",
        ".aacbbba....",
        "acccbbbba...",
        "acbbbbbbaa..",
        "abbbbbbbbbba",
        "abbbbbbbbbaa",
        ".aaaaaaaaaa.",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
    [
        "...aaaaaa...",
        ".aacbbbbbaa.",
        "acccbbbbbbba",
        "acbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbaa",
        ".aaaaaaaaaa.",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
];

/// Toadstool stems with the cap's spots, by hits left like `CAP` (the
/// spots go as the cap is shot away).
#[rustfmt::skip]
pub const STEM: [[&str; 12]; 4] = [
    [
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "....acbba...",
        "....acbba...",
        "....acbba...",
        "...acbbbba..",
        "...aaaaaaa..",
    ],
    [
        "............",
        "............",
        "............",
        "..c.........",
        "....c.......",
        "............",
        "............",
        "....acbba...",
        "....acbba...",
        "....acbba...",
        "...acbbbba..",
        "...aaaaaaa..",
    ],
    [
        "............",
        "............",
        "..cc........",
        "..c.........",
        "......c.....",
        "............",
        "............",
        "....acbba...",
        "....acbba...",
        "....acbba...",
        "...acbbbba..",
        "...aaaaaaa..",
    ],
    [
        "............",
        ".....c......",
        "..cc....c...",
        "..c....cc...",
        "......c.....",
        "............",
        "............",
        "....acbba...",
        "....acbba...",
        "....acbba...",
        "...acbbbba..",
        "...aaaaaaa..",
    ],
];

/// The jumper, a cricket facing right: crouched, then legs out.
#[rustfmt::skip]
pub const CRICKET: [[&str; 10]; 2] = [
    [
        "............a..a",
        ".....aaa.....aa.",
        "...aacccbbaaba..",
        "..acbbbbbbbbbba.",
        ".acbbbaabbbbcaba",
        "abbbbabbabbbbbba",
        ".aabbabbbabbbaa.",
        "...aa.a.a..a....",
        "..a..a...a..a...",
        ".a...a....a..a..",
    ],
    [
        "............a..a",
        ".....aaa.....aa.",
        "...aacccbbaaba..",
        "..acbbbbbbbbbba.",
        ".acbbbaabbbbcaba",
        "abbbbabbabbbbbba",
        ".aabbbbbbbbbbaa.",
        "a...a..a..a.....",
        ".a...a..a..a....",
        "..a...a..a..a...",
    ],
];

/// The dropper, a seed beetle falling head first, beating its wings.
#[rustfmt::skip]
pub const BEETLE: [[&str; 12]; 2] = [
    [
        "..a....a..",
        "a.aa..aa.a",
        ".acccbbba.",
        "acccbbbbba",
        "acbbbabbba",
        "acbbbabbba",
        "abbbbabbba",
        "abbbbabbba",
        ".abbbabba.",
        "..aabbaa..",
        "...acca...",
        "..a.aa.a..",
    ],
    [
        "a........a",
        ".aa....aa.",
        ".acccbbba.",
        "acccbbbbba",
        "acbbbabbba",
        "acbbbabbba",
        "abbbbabbba",
        "abbbbabbba",
        ".abbbabba.",
        "..aabbaa..",
        "...acca...",
        ".a..aa..a.",
    ],
];

/// The crosser's body, a snail facing right: its foot ripples as it
/// slides and its eye stalks sway.
#[rustfmt::skip]
pub const SNAIL: [[&str; 10]; 2] = [
    [
        "............c.c.",
        "............a.a.",
        "............a.a.",
        "...........acbba",
        "...........cbbba",
        "...........abba.",
        "...........abba.",
        "..........acbba.",
        ".acccccccccbbbba",
        "aabbbbbbbbbbbbaa",
    ],
    [
        ".............c.c",
        ".............a.a",
        "............a.a.",
        "...........acbba",
        "...........cbbba",
        "...........abba.",
        "...........abba.",
        "..........acbba.",
        "acccccccccccbbba",
        ".abbbbbbbbbbbbaa",
    ],
];

/// The snail's spiral shell, drawn over `SNAIL`.
#[rustfmt::skip]
pub const SHELL: [&str; 10] = [
    "....aaaaa.......",
    "..aacccbbaa.....",
    ".acccbbaabba....",
    ".accbabbbaba....",
    "acbbabcabbaba...",
    "acbbabbabbba....",
    "abbbbaaabbba....",
    ".abbbbbbbbba....",
    "..aaaaaaaaa.....",
    "................",
];
