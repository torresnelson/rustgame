//! The Runner art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.

/// The robot running right: a four-frame stride (front leg out,
/// passing, back leg out, passing with a knee up), 12 x 18 like its
/// standing box.
#[rustfmt::skip]
pub const RUN: [[&str; 18]; 4] = [
    [
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        "....abba....",
        "...cbbbbba..",
        "..cbbbbbbba.",
        ".cabbbbbbaab",
        ".a.abbbbba.a",
        "...cba.cba..",
        "..cba...cba.",
        ".cba.....ba.",
        ".ba......ba.",
        "aa.......aaa",
    ],
    [
        "............",
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        "...cbbbbba..",
        "..cbbbbbbba.",
        "..cabbbbbab.",
        "...abbbbba..",
        "....cbbba...",
        "....cba.....",
        "....cba.....",
        "....cba.....",
        "....caaaa...",
    ],
    [
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        "....abba....",
        "...cbbbbba..",
        "..cbbbbbbba.",
        "..abbbbbbab.",
        ".cbabbbbba..",
        ".a.cba.cba..",
        "...ba...cba.",
        "..cba....cba",
        "..ba......ba",
        ".aaa......aa",
    ],
    [
        "............",
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        "...cbbbbba..",
        "..cbbbbbbba.",
        "..cabbbbbab.",
        "...abbbbba..",
        "....cbbba...",
        "....cba.cba.",
        "....cba..ba.",
        "....cba.....",
        "....caaaa...",
    ],
];

/// In the air: legs tucked on the way up, reaching down on the way down.
#[rustfmt::skip]
pub const JUMP: [[&str; 18]; 2] = [
    [
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        "c...abba...c",
        "ba.cbbbbba.b",
        ".acbbbbbbba.",
        "...bbbbbbb..",
        "...abbbbba..",
        "..cbba.cbba.",
        "..cba...cba.",
        "...aa....aa.",
        "............",
        "............",
    ],
    [
        "............",
        "......c.....",
        "......b.....",
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..cbbbbbbba.",
        "...abbbbaa..",
        ".c.cbbbbba.c",
        ".bcbbbbbbbab",
        "..abbbbbbba.",
        "...abbbbba..",
        "...cba.cba..",
        "...cba.cba..",
        "...cba.cba..",
        "..aaa..aaa..",
        "............",
    ],
];

/// Ducking: head pulled in, knees bent, 12 x 10 like the ducking box.
#[rustfmt::skip]
pub const DUCK: [[&str; 10]; 2] = [
    [
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..abbbbbbaa.",
        ".cbbbbbbbbba",
        ".cabbbbbbaab",
        "..abbbbbba..",
        ".cba...cba..",
        "aaa....aaaa.",
    ],
    [
        "...ccccbb...",
        "..cbbbbbbba.",
        "..cbbbaaaaa.",
        "..cbbbaaaaa.",
        "..abbbbbbaa.",
        ".cbbbbbbbbba",
        ".cabbbbbbaab",
        "..abbbbbba..",
        "..cba.cba...",
        ".aaa..aaaa..",
    ],
];

/// The eye glowing on the visor, and blinking.
#[rustfmt::skip]
pub const EYE: [[&str; 2]; 2] = [
    [
        "cb.",
        "bba",
    ],
    [
        "...",
        "aaa",
    ],
];
/// Where the eye sits on a standing frame (on a ducking one it is two
/// rows higher).
pub const EYE_AT: (i32, i32) = (7, 4);

/// A flyer, wings up and down, 16 x 9 like its box.
#[rustfmt::skip]
pub const FLYER: [[&str; 9]; 2] = [
    [
        "c..............c",
        "bc............cb",
        "abc..aabbaa..cba",
        ".abcabbbbbbacba.",
        "..abbbcbbcbbba..",
        "...abbbbbbbba...",
        "....abbbbbba....",
        ".....ab..ba.....",
        "......a..a......",
    ],
    [
        "................",
        "................",
        ".....aabbaa.....",
        "....abbbbbba....",
        "..aabbcbbcbbaa..",
        ".abbbbbbbbbbbba.",
        "abc.abbbbbba.cba",
        "bc...ab..ba...cb",
        "c.....a..a.....c",
    ],
];

/// A gem, 8 x 8 like its box: a cut stone with a glint.
#[rustfmt::skip]
pub const GEM: [&str; 8] = [
    "..cccb..",
    ".ccbbba.",
    "cbcbbbba",
    "bbbbbbaa",
    ".bbbbaa.",
    "..bbaa..",
    "...ba...",
    "...a....",
];

/// A sparkle, growing and shrinking.
#[rustfmt::skip]
pub const SPARKLE: [[&str; 5]; 3] = [
    [
        ".....",
        ".....",
        "..c..",
        ".....",
        ".....",
    ],
    [
        ".....",
        "..b..",
        ".bcb.",
        "..b..",
        ".....",
    ],
    [
        "..a..",
        "..b..",
        "abcba",
        "..b..",
        "..a..",
    ],
];

/// A cloud, lit on top, shaded underneath.
#[rustfmt::skip]
pub const CLOUD: [&str; 9] = [
    "..........bbbb..........",
    "........bbbbbbb.........",
    "...bbb.bbbbbbbbb..bb....",
    "..bbbbbbbbbbbbbbbbbbbb..",
    ".bbbbbbbbbbbbbbbbbbbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbabbbbbbbaabbbbbbbbbabb",
    ".aaaabbbaaaaaabbbbaaaaa.",
    "...aaaaa....aaaaaaa.....",
];

/// The grass along the top of the ground, one 16 px tile.
#[rustfmt::skip]
pub const GRASS: [&str; 6] = [
    "c.c.....c.c...c.",
    "bcbc.c.cbcbc.cbc",
    "bbbbcbcbbbbbcbbb",
    "bbbbbbbbbbbbbbbb",
    "abbbabbbbbabbbab",
    "aaba.aabaa.aaba.",
];

/// The soil under the grass, one 16 x 8 tile.
#[rustfmt::skip]
pub const SOIL: [&str; 8] = [
    "aaaaaaaaaaaaaaaa",
    "aaabaaaaaaaaaaba",
    "aabcbaaaaaaaaaaa",
    "aaabaaaaaabbaaaa",
    "aaaaaaaaabccbaaa",
    "aaaaaaaaaabbaaaa",
    "abaaaaaaaaaaaaaa",
    "aaaaabaaaaaaabaa",
];

/// A stone block's 8 x 8 tile, lit on its top and left edges.
#[rustfmt::skip]
pub const STONE: [&str; 8] = [
    "cccccccb",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "baaaaaaa",
];
