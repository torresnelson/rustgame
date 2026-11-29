//! The Dive art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from above. Enemies
//! have two frames: wing beats. Kept one row per line (no rustfmt) so
//! they read as pictures.

/// The two bottom rows: a glowing moth, wings open and folded down.
#[rustfmt::skip]
pub const MOTH: [[&str; 16]; 2] = [
    [
        "..a..........a..",
        "...a........a...",
        "c...a.cbbc.a...c",
        "cc...cbccbc...cc",
        "cbc..cbbbbc..cbc",
        "cbbccbabbabccbbc",
        "cbcbbbabbabbbcbc",
        "cbbbbbabbabbbbbc",
        ".cbbbbabbabbbbc.",
        "..abbbabbabbba..",
        "...aabbaabbaa...",
        ".....abbbba.....",
        "......abba......",
        ".....a.aa.a.....",
        "....a......a....",
        "................",
    ],
    [
        "...a........a...",
        "....a......a....",
        ".....acbbca.....",
        "......bccb......",
        ".....cbbbbc.....",
        "....cbabbabc....",
        "..ccbbabbabbcc..",
        ".cbcbbabbabbcbc.",
        "cbbbbbabbabbbbbc",
        "cbbbbbabbabbbbbc",
        "cbbaabbaabbaabbc",
        "cba..abbbba..abc",
        "ca....abba....ac",
        "a....a.aa.a....a",
        "....a......a....",
        "................",
    ],
];

/// The second row: a wasp with a striped body and a sting, wings up and
/// down.
#[rustfmt::skip]
pub const WASP: [[&str; 16]; 2] = [
    [
        "....a......a....",
        ".....a....a.....",
        "cc....cbbc....cc",
        "ccc..cbaabc..ccc",
        ".ccc.cbbbbc.ccc.",
        "..ccbbbbbbbbcc..",
        "...cbbbbbbbbc...",
        "....aaaaaaaa....",
        "....bbbbbbbb....",
        "....aaaaaaaa....",
        ".....bbbbbb.....",
        ".....aaaaaa.....",
        "......bbbb......",
        "......abba......",
        ".......aa.......",
        "................",
    ],
    [
        "....a......a....",
        ".....a....a.....",
        "......cbbc......",
        ".....cbaabc.....",
        "....cbbbbbbc....",
        ".cccbbbbbbbbccc.",
        "ccc.cbbbbbbc.ccc",
        "cc..aaaaaaaa..cc",
        "c...bbbbbbbb...c",
        "....aaaaaaaa....",
        ".....bbbbbb.....",
        ".....aaaaaa.....",
        "......bbbb......",
        "......abba......",
        ".......aa.......",
        "................",
    ],
];

/// The top row: a horned beetle commander with glowing eyes, walking.
#[rustfmt::skip]
pub const BEETLE: [[&str; 16]; 2] = [
    [
        "..c..........c..",
        "..cb........bc..",
        "...cb......bc...",
        "...cbccbbccbc...",
        "..cbbbbbbbbbbc..",
        ".cbbbbbbbbbbbbc.",
        "cbbcbbbaabbbcbbc",
        "cbcbbbbaabbbbcbc",
        "cbbbbbbaabbbbbbc",
        "abbbbbbaabbbbbba",
        ".abbbbbaabbbbba.",
        "a.abbbbaabbbba.a",
        ".a..abbaabba..a.",
        "a....a....a....a",
        "................",
        "................",
    ],
    [
        "..c..........c..",
        "..cb........bc..",
        "...cb......bc...",
        "...cbccbbccbc...",
        "..cbbbbbbbbbbc..",
        ".cbbbbbbbbbbbbc.",
        "cbbcbbbaabbbcbbc",
        "cbcbbbbaabbbbcbc",
        "cbbbbbbaabbbbbbc",
        "abbbbbbaabbbbbba",
        ".abbbbbaabbbbba.",
        "..abbbbaabbbba..",
        "a..aabbaabbaa..a",
        ".a...a....a...a.",
        "a..............a",
        "................",
    ],
];

/// The player's ship, nose up: a dark glass cockpit, wing guns and twin
/// engines.
#[rustfmt::skip]
pub const SHIP: [&str; 16] = [
    ".......cc.......",
    ".......cc.......",
    "......cbbc......",
    "......caac......",
    "......caac......",
    "..c...cbbc...c..",
    "..c..cbbbbc..c..",
    ".cb..cbbbbc..bc.",
    ".cb.cbbbbbbc.bc.",
    ".cbcbbaaaabbcbc.",
    "cbbbbbabbabbbbbc",
    "cbbbbbbbbbbbbbbc",
    "cba.abbbbbba.abc",
    "ca...cbbbbc...ac",
    "a....aabbaa....a",
    ".....a....a.....",
];

/// The engine flames under the ship (two frames).
#[rustfmt::skip]
pub const FLAME: [[&str; 4]; 2] = [
    [
        ".....cc..cc.....",
        ".....bc..cb.....",
        ".....ba..ab.....",
        "......a..a......",
    ],
    [
        ".....cc..cc.....",
        ".....bb..bb.....",
        ".....a....a.....",
        "................",
    ],
];

/// An enemy bullet, pulsing (drawn centred on its hit box).
#[rustfmt::skip]
pub const BULLET: [[&str; 6]; 2] = [
    [
        ".aa.",
        "abba",
        "bccb",
        "bccb",
        "abba",
        ".aa.",
    ],
    [
        "....",
        ".bb.",
        "bccb",
        "bccb",
        ".bb.",
        "....",
    ],
];

/// A ship left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "...c...",
    "..cac..",
    "c.cbc.c",
    "cbbbbbc",
    "cbbabbc",
    "ab.b.ba",
    "a.....a",
];
