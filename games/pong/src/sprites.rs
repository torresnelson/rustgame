//! The Pong art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! A bat is its top, ten middle pieces and its bottom: 10 x 100, exactly
//! the paddle of `pong_core`; the ball is 20 x 20, its diameter. Kept one
//! row per line (no rustfmt) so they read as pictures.

/// A bat's rounded top with a lamp socket.
#[rustfmt::skip]
pub const BAT_TOP: [&str; 10] = [
    "...cccc...",
    ".ccccccbb.",
    ".cbbbbbbba",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "cbbaaaabaa",
    "cbbabbabaa",
    "cbbabbabaa",
    "cbbaaaabaa",
    "ccbbbbbbaa",
];

/// A middle piece of a bat (ten make its grip).
#[rustfmt::skip]
pub const BAT_MID: [&str; 8] = [
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "ccbbbbbbaa",
    "caaaaaaaaa",
];

/// A bat's rounded bottom with a lamp socket.
#[rustfmt::skip]
pub const BAT_BOTTOM: [&str; 10] = [
    "ccbbbbbbaa",
    "cbbaaaabaa",
    "cbbabbabaa",
    "cbbabbabaa",
    "cbbaaaabaa",
    "cbbbbbbbaa",
    ".bbbbbbbaa",
    ".abbbbbaa.",
    "..aaaaaa..",
    "...aaaa...",
];

/// Where the two lamps sit on a bat (top-left of each 2 x 2 light).
pub const LAMPS: [(i32, i32); 2] = [(4, 6), (4, 92)];

/// The ball, two frames of its seam turning.
#[rustfmt::skip]
pub const BALL: [[&str; 20]; 2] = [
    [
        ".......bbbbbb.......",
        ".....bbcccccbba.....",
        "...bbccccccbbbbaa...",
        "..bbccccccbbbbbbaa..",
        "..bccccccbbbbbbaba..",
        ".bccccccbbbbbbbabba.",
        ".bcccccbbbbbbbaabba.",
        "bcccccbbbbbbbaabbaaa",
        "bccccbbbbbbbbaabaaaa",
        "bcccbbbbbbbbaabaaaaa",
        "bccbbbbbbbbbabaaaaaa",
        "bcbbbbbbbbbaaaaaaaaa",
        "bbbbbbbbbbbaaaaaaaaa",
        ".bbbbbbbbbaaaaaaaaa.",
        ".abbbbbbbaaaaaaaaaa.",
        "..abbbbbbaaaaaaaaa..",
        "..aabbbbaaaaaaaaaa..",
        "...aabbaaaaaaaaaa...",
        ".....aaaaaaaaaa.....",
        ".......aaaaaa.......",
    ],
    [
        ".......bbbbbb.......",
        ".....bbcccccbba.....",
        "...bbccccccbbbbaa...",
        "..bbccccccbbbbbbaa..",
        "..bccccccbbbbbbbba..",
        ".bccccccbbbbbbbbbba.",
        ".bcccccbbbbbbbbbbba.",
        "bcccccbbbbbbbbbbbaaa",
        "bcbbcbbbbbbbbbbbaaaa",
        "bccbaabbbbbbbbbaaaaa",
        "bccbaaabbbbbbbaaaaaa",
        "bcbbbbaaabbbbaaaaaaa",
        "bbbbbbbbaaabaaaaaaaa",
        ".bbbbbbbbbaaaaaaaaa.",
        ".abbbbbbbbaaaaaaaaa.",
        "..abbbbbbaaaaaaaaa..",
        "..aabbbbaaaaaaaaaa..",
        "...aabbaaaaaaaaaa...",
        ".....aaaaaaaaaa.....",
        ".......aaaaaa.......",
    ],
];

/// A post of the net (one every 16 pixels down the middle).
#[rustfmt::skip]
pub const NET: [&str; 10] = [
    "..cb..",
    ".cbbb.",
    ".cbba.",
    ".cbba.",
    ".cbba.",
    ".cbba.",
    ".cbba.",
    ".bbaa.",
    "..aa..",
    "......",
];

/// A spark where the ball hits a bat: a cross, then flying points.
#[rustfmt::skip]
pub const SPARK: [[&str; 7]; 2] = [
    [
        "...c...",
        "...b...",
        "...c...",
        "cbcccbc",
        "...c...",
        "...b...",
        "...c...",
    ],
    [
        "c.....c",
        ".b...b.",
        "..a.a..",
        ".......",
        "..a.a..",
        ".b...b.",
        "c.....c",
    ],
];

/// A won match, under each score.
#[rustfmt::skip]
pub const PIP: [&str; 5] = [
    ".ccb.",
    "ccbba",
    "cbbba",
    "bbbaa",
    ".baa.",
];
