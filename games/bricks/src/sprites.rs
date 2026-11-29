//! The Bricks art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Bricks, the paddle and the ball are exactly their hit boxes in
//! `bricks_core`; backdrop tiles are 16 x 16 and repeat. Kept one row
//! per line (no rustfmt) so they read as pictures.

/// The paddle's rounded end with its lamp (the left one; the right one
/// is it flipped).
#[rustfmt::skip]
pub const CAP: [&str; 8] = [
    "..cccccc",
    ".ccbbbbb",
    "cbbccbbb",
    "cbccccbb",
    "cbbccbbb",
    "cbbbbbbb",
    ".abbbbbb",
    "..aaaaaa",
];

/// The ball (6 x 6), a white-hot core.
#[rustfmt::skip]
pub const BALL: [&str; 6] = [
    ".cccb.",
    "cccbbb",
    "ccbbba",
    "cbbbba",
    "bbbbaa",
    ".baaa.",
];

/// A stud on a brick that takes three hits.
#[rustfmt::skip]
pub const STUD: [&str; 4] = [
    "..cb..",
    ".ccbb.",
    ".bbba.",
    "..ba..",
];

/// A paddle left, in the LIVES box.
#[rustfmt::skip]
pub const LIFE: [&str; 4] = [
    ".cccccccccc.",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    ".aaaaaaaaaa.",
];

/// A plain brick, one hit (36 x 14, mortar gap right and below).
#[rustfmt::skip]
pub const BRICK: [&str; 14] = [
    "ccccccccccccccccccccccccccccccccccb.",
    "cbccccbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbcbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
];

/// A tough brick with a raised panel: two or three hits.
#[rustfmt::skip]
pub const BRICK_TOUGH: [&str; 14] = [
    "ccccccccccccccccccccccccccccccccccb.",
    "cbccccbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbcbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbaaaaaaaaaaaaaaaaaaaaaaaaaaabbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbaccccccccccccccccccccccccccbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
];

/// A steel brick, riveted and brushed: it never breaks.
#[rustfmt::skip]
pub const STEEL: [&str; 14] = [
    "ccccccccccccccccccccccccccccccccccb.",
    "cbccccbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbcbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbcbbbbbbbbbbbbbbbbbbbbbbbbbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbbabaa.",
    "cbbbbbbbbcccbcccbcccbcccbccbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "cbbcbbbbbaaabaaabaaabaaabaabbbcbbaa.",
    "cbbbabbbbbbbbbbbbbbbbbbbbbbbbbbabaa.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
];

/// The paddle's silver body (64 x 8), a groove for its lights.
#[rustfmt::skip]
pub const PADDLE: [&str; 8] = [
    "........cccccccccccccccccccccccccccccccccccccccccccccccc........",
    "........cccccccccccccccccccccccccccccccccccccccccccccccc........",
    "........bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb........",
    "........bbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbb........",
    "........bbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbb........",
    "........bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb........",
    "........aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa........",
    "........aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa........",
];

/// Backdrop of level 1: raised diamonds.
#[rustfmt::skip]
pub const TILE_DIAMOND: [&str; 16] = [
    "aaaaaaabaaaaaaaa",
    "aaaaaabcbaaaaaaa",
    "aaaaabcbbbaaaaaa",
    "aaaabcbbbbbaaaaa",
    "aaabcbbbbbbbaaaa",
    "aabcbbbbbbbbbaaa",
    "abcbbbbbbbbbbbaa",
    "bcbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbaa",
    "aabbbbbbbbbbbaaa",
    "aaabbbbbbbbbaaaa",
    "aaaabbbbbbbaaaaa",
    "aaaaabbbbbaaaaaa",
    "aaaaaabbbaaaaaaa",
    "aaaaaaabaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 2: circuit traces and pads.
#[rustfmt::skip]
pub const TILE_CIRCUIT: [&str; 16] = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbaaaaaaaa",
    "abaaaaabaaaaaaaa",
    "abaccaabaaaaaaaa",
    "abaccaabbbbbbbaa",
    "abaaaaabaaaaabaa",
    "abbbbbbbaaaaabaa",
    "aaaabaaaaaaaabaa",
    "aaaabaaaaaaaabaa",
    "aaaabaaaaacaabaa",
    "aaaabbbbbbbbbbaa",
    "aaaaaaaaaacaaaaa",
    "aacaaaaaaaaaaaaa",
    "aabaaaaaaaaaaaaa",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 3: rolling waves.
#[rustfmt::skip]
pub const TILE_WAVES: [&str; 16] = [
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaabbbbaaaaaaaa",
    "aabbccccbbaaaaaa",
    "abccbbbbccbaaaab",
    "bcbbaaaabbcbaabc",
    "cbaaaaaaaabcbbcb",
    "baaaaaaaaaabccba",
    "aaaaaaaaaaaabbaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 4: a honeycomb.
#[rustfmt::skip]
pub const TILE_HEX: [&str; 16] = [
    "aaabcccccbaaaaaa",
    "aabcaaaaabcaaaaa",
    "abcaaaaaaabcaaaa",
    "bcaaaaaaaaabcccc",
    "baaaaaaaaaaabaaa",
    "baaaaaaaaaaabaaa",
    "abaaaaaaaaabaaaa",
    "aabaaaaaaabaaaaa",
    "aaabbbbbbbaaaaaa",
    "aabaaaaaaabaaaaa",
    "abaaaaaaaaabaaaa",
    "baaaaaaaaaaabaaa",
    "baaaaaaaaaaabaaa",
    "bcaaaaaaaaabcccc",
    "abcaaaaaaabcaaaa",
    "aabcaaaaabcaaaaa",
];
