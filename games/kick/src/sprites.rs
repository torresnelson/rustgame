//! The Kick art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one pitch pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.
//!
//! A player is a kit sprite (shirt, shorts, socks and boots) as wide as
//! their body circle, with a head sprite on top in their hair and skin
//! colours; they stand in a three-quarter view, feet on their circle.

/// A player's kit seen from the front or back, standing and in stride,
/// 10 x 10.
#[rustfmt::skip]
pub const BODY_FRONT: [[&str; 10]; 2] = [
    [
        "...cccc...",
        "..cbbbbb..",
        ".cbbbbbbb.",
        ".cbbbbbba.",
        ".bb.bbb.ba",
        "...bbbb...",
        "...aaaa...",
        "...a..a...",
        "...a..a...",
        "..aa..aa..",
    ],
    [
        "...cccc...",
        "..cbbbbb..",
        ".cbbbbbbb.",
        ".cbbbbbba.",
        ".bb.bbb.ba",
        "...bbbb...",
        "...aaaa...",
        "..a....a..",
        "..a....a..",
        ".aa.....aa",
    ],
];

/// A player's kit seen side on, facing right, standing and in stride,
/// 10 x 10.
#[rustfmt::skip]
pub const BODY_SIDE: [[&str; 10]; 2] = [
    [
        "...ccc....",
        "..cbbbb...",
        "..cbbbbb..",
        "..cbbbba..",
        "..cbbbba..",
        "...bbbb...",
        "...aaaa...",
        "....aa....",
        "....aa....",
        "....aaa...",
    ],
    [
        "...ccc....",
        "..cbbbb...",
        "..cbbbbb..",
        "..cbbbba..",
        "..cbbbba..",
        "...bbbb...",
        "...aaaa...",
        "..a...a...",
        ".a.....a..",
        "aa.....aa.",
    ],
];

/// Heads: from the front (a face), from behind (all hair) and side on
/// facing right, 6 x 5.
#[rustfmt::skip]
pub const HEAD_FRONT: [&str; 5] = [
    ".aaaa.",
    "aaaaaa",
    "acccba",
    ".cbbb.",
    "..bb..",
];
#[rustfmt::skip]
pub const HEAD_BACK: [&str; 5] = [
    ".aaaa.",
    "aaaaaa",
    "aaaaaa",
    ".aaaa.",
    "..bb..",
];
#[rustfmt::skip]
pub const HEAD_SIDE: [&str; 5] = [
    ".aaaa.",
    "aaaaab",
    "aaaccb",
    ".acbb.",
    "..bb..",
];

/// A player flat on the grass (sliding, diving or brought down), boots to
/// the left and the head to go on the right, 12 x 6.
#[rustfmt::skip]
pub const LYING: [&str; 6] = [
    "....cccccc..",
    "aa.cbbbbbbb.",
    "aaaabbbbbbbb",
    "aaaabbbbbbba",
    "aa..aabbbba.",
    "......aaaa..",
];

/// The same, head to go at the bottom, boots at the top, 6 x 12.
#[rustfmt::skip]
pub const LYING_UP: [&str; 12] = [
    "aa..a.",
    "aa..aa",
    ".aaaa.",
    ".aaaa.",
    ".bbbac",
    "cbbbbc",
    "cbbbbc",
    "cbbbbc",
    "cbbbbc",
    "cbbbbc",
    "abbbba",
    ".aaaa.",
];

/// The ball, two frames of it rolling, 5 x 5 (as wide as it is).
#[rustfmt::skip]
pub const BALL: [[&str; 5]; 2] = [
    [
        ".ccb.",
        "ccacb",
        "caaab",
        "bcabb",
        ".bbb.",
    ],
    [
        ".cab.",
        "ccaab",
        "ccccb",
        "abcab",
        ".bbb.",
    ],
];

/// A shadow on the grass under a player or the ball, 8 x 3.
#[rustfmt::skip]
pub const SHADOW: [&str; 3] = [
    ".aaaaaa.",
    "aaaaaaaa",
    ".aaaaaa.",
];

/// The small shadow of the ball, 5 x 2.
#[rustfmt::skip]
pub const BALL_SHADOW: [&str; 2] = [
    ".aaa.",
    "aaaaa",
];

/// The marker bobbing over the human's player, 7 x 4.
#[rustfmt::skip]
pub const MARKER: [&str; 4] = [
    "accccca",
    ".abbba.",
    "..aba..",
    "...a...",
];
