//! Tool icons as rows of `.abc` letters (clear, dark, mid, light), lit
//! from the top left: 8 x 8, drawn at 2 or 4 times.

/// A sand pile.
#[rustfmt::skip]
pub const PILE: [&str; 8] = [
    "........",
    "...c....",
    "..cbb...",
    "..bcba..",
    ".cbbbba.",
    ".bbabcba",
    "cbcbbbab",
    "aaaaaaaa",
];

/// A water drop.
#[rustfmt::skip]
pub const DROP: [&str; 8] = [
    "...aa...",
    "...ba...",
    "..abba..",
    "..cbba..",
    ".acbbba.",
    ".acbbba.",
    "..abba..",
    "...aa...",
];

/// Two courses of stone blocks.
#[rustfmt::skip]
pub const BLOCKS: [&str; 8] = [
    "ccccbccc",
    "cbbbacbb",
    "cbbbacbb",
    "aaaaaaaa",
    "bcccbccc",
    "acbbbacb",
    "acbbbacb",
    "aaaaaaaa",
];

/// A rubber eraser, tilted.
#[rustfmt::skip]
pub const ERASER: [&str; 8] = [
    "........",
    "...ccccc",
    "..cbbbba",
    ".cbbbbaa",
    "cbbbbaa.",
    "caaaaa..",
    "aaaaa...",
    "........",
];

/// Every sprite by name, for tests.
#[cfg(test)]
pub const ALL: [(&str, &[&str]); 4] = [
    ("PILE", &PILE),
    ("DROP", &DROP),
    ("BLOCKS", &BLOCKS),
    ("ERASER", &ERASER),
];
