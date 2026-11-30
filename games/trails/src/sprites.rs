//! The Trails art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one board pixel each, lit from the top left.
//! The bike comes facing right and facing up (flips give left and down),
//! with its canopy and boost flame as second sprites. Kept one row per
//! line (no rustfmt) so they read as pictures.

/// A light bike seen from above, facing right (the nose on the right).
#[rustfmt::skip]
pub const BIKE_RIGHT: [&str; 8] = [
    "..aaaaaaaaa...",
    ".acccccccccaa.",
    "acbbbbbbbbbbca",
    "acbbbbbbbbbbbc",
    "abbbbbbbbbbbbc",
    "abbbbbbbbbbbaa",
    ".aabbbbbbbbaa.",
    "..aaaaaaaaa...",
];

/// The bike facing up (the nose on top).
#[rustfmt::skip]
pub const BIKE_UP: [&str; 14] = [
    "..acca..",
    ".acbbaa.",
    ".abbbba.",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbba",
    "acbbbbaa",
    ".accbba.",
    "..aaaa..",
];

/// The rider's glass canopy, on the bike facing right and facing up, and
/// where its top-left goes on each.
#[rustfmt::skip]
pub const CANOPY_RIGHT: [&str; 4] = [
    ".aaa.",
    "abbca",
    "abbba",
    ".aaa.",
];
#[rustfmt::skip]
pub const CANOPY_UP: [&str; 5] = [
    ".aa.",
    "acba",
    "abba",
    "abba",
    ".aa.",
];
pub const CANOPY_AT: [(i32, i32); 2] = [(6, 2), (2, 3)];

/// The boost flame out of the back of a bike facing right and facing up
/// (two flickering frames each), and where its top-left goes.
#[rustfmt::skip]
pub const FLAME_RIGHT: [[&str; 4]; 2] = [
    [
        "...bcc",
        "abbccc",
        "abbccc",
        "...bcc",
    ],
    [
        "..abcc",
        ".abbcc",
        ".abbcc",
        "..abcc",
    ],
];
#[rustfmt::skip]
pub const FLAME_UP: [[&str; 6]; 2] = [
    [
        "cccc",
        "cccc",
        "bccb",
        ".bb.",
        ".bb.",
        ".aa.",
    ],
    [
        "cccc",
        "cccc",
        "bbbb",
        "abba",
        ".aa.",
        "....",
    ],
];
pub const FLAME_AT: [(i32, i32); 2] = [(-5, 2), (2, 13)];

/// A round pip in a score box: lit for a round won.
#[rustfmt::skip]
pub const PIP: [&str; 8] = [
    "...aa...",
    "..acca..",
    ".acbbba.",
    "acbbbbba",
    "abbbbbba",
    ".abbbba.",
    "..abba..",
    "...aa...",
];

/// A pad where two bold floor traces cross.
#[rustfmt::skip]
pub const PAD: [&str; 3] = [
    "aba",
    "bcb",
    "aba",
];

/// A little chip on the floor: a dark body with pins along two sides.
#[rustfmt::skip]
pub const CHIP: [&str; 5] = [
    ".b.b.",
    "aaaaa",
    "aaaaa",
    "aaaaa",
    ".b.b.",
];
