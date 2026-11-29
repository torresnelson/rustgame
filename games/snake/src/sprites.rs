//! The Snake art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one board pixel each, lit from the top left.
//! The head comes facing right and facing up (flips give left and down),
//! with its eyes as a second sprite on top. Kept one row per line (no
//! rustfmt) so they read as pictures.

/// The head facing right (the snout on the right).
#[rustfmt::skip]
pub const HEAD_RIGHT: [&str; 16] = [
    "................",
    "...aaaaaaa......",
    "..acccccccaaa...",
    ".acccbbbbbbbbaa.",
    ".accbbbbbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbabbbbbbbbca",
    "abbbaabbbbbbbbca",
    "abbbaabbbbbbbbba",
    "abbbbabbbbbbbbba",
    "abbbbbbbbbbbbbba",
    ".abbbbbbbbbbbbba",
    ".aabbbbbbbbbbaa.",
    "..aabbbbbbbaaa..",
    "...aaaaaaaaa....",
    "................",
];

/// The head facing up (the snout on top).
#[rustfmt::skip]
pub const HEAD_UP: [&str; 16] = [
    "....aaaaaaaa....",
    "...accccccbba...",
    "...acbbbbbbbaa..",
    "..acbbbbbbbbba..",
    "..acbbbbbbbbbaa.",
    "..acbbbbbbbbbba.",
    ".acbbbbbbbbbbba.",
    ".acbbbbbbbbbbba.",
    ".acbbbbbbbbbbba.",
    ".abbbbbbbbbbbba.",
    ".abbbbaaaabbbba.",
    ".abbbbbaabbbbba.",
    ".abbbbbbbbbbbaa.",
    "..abbbbbbbbbaa..",
    "...aabbbbbbaa...",
    ".....aaaaaa.....",
];

/// Where the two eyes go on `HEAD_RIGHT` and on `HEAD_UP` (top-left of
/// each 4 x 4 eye).
pub const EYES_RIGHT: [(i32, i32); 2] = [(9, 3), (9, 10)];
pub const EYES_UP: [(i32, i32); 2] = [(3, 3), (10, 3)];

/// An eye looking right: open, shut (a blink) and crossed out (dead).
#[rustfmt::skip]
pub const EYE_RIGHT: [[&str; 4]; 3] = [
    [
        ".cc.",
        "ccca",
        "ccaa",
        ".ca.",
    ],
    [
        "....",
        "....",
        "aaaa",
        "....",
    ],
    [
        "a..a",
        ".aa.",
        ".aa.",
        "a..a",
    ],
];

/// An eye looking up: open, shut and crossed out.
#[rustfmt::skip]
pub const EYE_UP: [[&str; 4]; 3] = [
    [
        ".aa.",
        "caac",
        "cccc",
        ".cc.",
    ],
    [
        "..a.",
        "..a.",
        "..a.",
        "..a.",
    ],
    [
        "a..a",
        ".aa.",
        ".aa.",
        "a..a",
    ],
];

/// The forked tongue, flicking out in front of a head facing right or up.
#[rustfmt::skip]
pub const TONGUE_RIGHT: [&str; 3] = [
    "....b",
    "bbbb.",
    "....b",
];
#[rustfmt::skip]
pub const TONGUE_UP: [&str; 5] = [
    "b.b",
    ".b.",
    ".b.",
    ".b.",
    ".b.",
];

/// One scaly body segment, centred on its cell.
#[rustfmt::skip]
pub const BODY: [&str; 14] = [
    "....aaaaaa....",
    "..aacccccbaa..",
    ".acccbbbbbbba.",
    ".accbbbbbbbba.",
    "acbbbbbabbbbba",
    "acbbbbacabbbba",
    "acbbbacccabbba",
    "abbbbbacabbbba",
    "abbbbbbabbbbba",
    "abbbbbbbbbbbba",
    ".abbbbbbbbbbaa",
    ".aabbbbbbbbaa.",
    "..aaabbbbaaa..",
    "....aaaaaa....",
];

/// The tip of the tail, smaller than a segment.
#[rustfmt::skip]
pub const TAIL: [&str; 10] = [
    "...aaaa...",
    ".aaccbbaa.",
    ".acbbbbba.",
    "acbbbbbbba",
    "acbbbbbbba",
    "abbbbbbbba",
    "abbbbbbbba",
    ".abbbbbba.",
    ".aabbbbaa.",
    "...aaaa...",
];

/// The neck between two segments side by side, and one above the other.
#[rustfmt::skip]
pub const JOINT_H: [&str; 12] = [
    "aaaaaa",
    "cccccc",
    "bbbbbb",
    "bbabbb",
    "babbab",
    "bbbabb",
    "bbbbbb",
    "babbbb",
    "bbbabb",
    "bbbbbb",
    "abbbba",
    "aaaaaa",
];
#[rustfmt::skip]
pub const JOINT_V: [&str; 6] = [
    "acbbbbbbbbba",
    "acbabbbabbba",
    "acbbbabbbbaa",
    "acbbbbbbabba",
    "acbabbbbbbba",
    "acbbbbabbbba",
];

/// The fruit (centre pixel `b`, the fruit's own red).
#[rustfmt::skip]
pub const FRUIT: [&str; 12] = [
    "............",
    "..aaaa.aaa..",
    ".accbbabbbba",
    "accbbbbbbbba",
    "acbbbbbbbbba",
    "acbbbbbbbbba",
    "abbbbbbbbbba",
    "abbbbbbbbbaa",
    "abbbbbbbbbaa",
    ".abbbbbbbaa.",
    "..aabbbaaa..",
    "...aa.aa....",
];

/// The fruit's stalk and leaf, swaying between two frames.
#[rustfmt::skip]
pub const LEAF: [[&str; 4]; 2] = [
    [
        "...cbb",
        "..cba.",
        "..a...",
        "..a...",
    ],
    [
        "bbc...",
        ".abc..",
        "...a..",
        "...a..",
    ],
];

/// A sparkle where a fruit was eaten: small, then big.
#[rustfmt::skip]
pub const SPARKLE: [[&str; 7]; 2] = [
    [
        ".......",
        "...b...",
        "..bcb..",
        ".bcccb.",
        "..bcb..",
        "...b...",
        ".......",
    ],
    [
        "...c...",
        "...b...",
        "...a...",
        "cba.abc",
        "...a...",
        "...b...",
        "...c...",
    ],
];

/// The garden floor: a flagstone, the same one cracked, and one with
/// pebbles, each one board cell (16 x 16).
#[rustfmt::skip]
pub const STONE: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const STONE_CRACKED: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbabbbbbba",
    "cbbbbbbbabbbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbbbaabbba",
    "cbbbbbbbbbbbabba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const STONE_PEBBLES: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbcbbbbbbbbbba",
    "cbbbabbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbcbbba",
    "cbbbbbbbbbbabbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbcbbbbbbbba",
    "cbbbbbabbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];

/// A tuft of moss in the joints between flagstones.
#[rustfmt::skip]
pub const MOSS: [&str; 4] = [
    ".c..c.",
    ".bc.b.",
    "bbabbc",
    "aaaaab",
];
