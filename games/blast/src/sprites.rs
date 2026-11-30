//! The Blast art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), lit from the top left. Cell sprites are a cell
//! (16 x 16) and drawn on it; walkers are a cell too, as in the rules.
//! Kept one row per line (no rustfmt) so they read as pictures; the
//! vertical flames are the across ones turned, and each miner is a body
//! with a head (helmet and face) drawn over it.

/// Quarry gravel, a dark seam on the bottom and right.
#[rustfmt::skip]
pub const FLOOR: [&str; 16] = [
    "bbbbbbbbbbbbbbba",
    "bcbbbbbbbbbbbbba",
    "bbbbbbbbbacbbbba",
    "bbbbbbbbbbabbbba",
    "bbbcbbbbbbbbbbba",
    "bbbabbbbbbbbbbba",
    "bbbbbbbbbbbbcbba",
    "bbbbbbbbbbbbabba",
    "bbbbbbcbbbbbbbba",
    "bbbbbbabbbbbbbba",
    "bcbbbbbbbbbbbbba",
    "babbbbbbbbbcbbba",
    "bbbbbbbbbbbabbba",
    "bbbbbcbbbbbbbbba",
    "bbbbbabbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];

/// Gravel with a crack.
#[rustfmt::skip]
pub const FLOOR_CRACKED: [&str; 16] = [
    "bbbbbbbbbbbbbbba",
    "bbbbbbbbbbbbbbba",
    "bbbbbbbbbbcbbbba",
    "bbbbbbbbbaabbbba",
    "bbbbbbbbabbbbbba",
    "bbcbbbbabbbbbbba",
    "bbabbbabbbbbbbba",
    "bbbbbaabbbbbbbba",
    "bbbbabbbbbbbcbba",
    "bbbbabbbbbbbabba",
    "bbbabbbbbbbbbbba",
    "bbbabbbbbbbbbbba",
    "bbbbbbbbcbbbbbba",
    "bbbbbbbbabbbbbba",
    "bbbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
];

/// The quarry wall round the grid: courses of cut granite.
#[rustfmt::skip]
pub const WALL: [&str; 16] = [
    "cccccccbcccccccb",
    "cbbbbbbacbbbbbba",
    "cbbbbbbacbbbbbba",
    "cbbbbbbacbbbbbba",
    "baaaaaaabaaaaaaa",
    "cccbcccccccbcccc",
    "bbbacbbbbbbacbbb",
    "bbbacbbbbbbacbbb",
    "bbbacbbbbbbacbbb",
    "aaaabaaaaaaabaaa",
    "cccccccbcccccccb",
    "cbbbbbbacbbbbbba",
    "cbbbbbbacbbbbbba",
    "cbbbbbbacbbbbbba",
    "baaaaaaabaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// A granite pillar standing out of the floor, bevelled.
#[rustfmt::skip]
pub const PILLAR: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbcccccccccccbba",
    "cbcbbbbbbbbbabba",
    "cbcbbbbbbbbbabba",
    "cbcbbbcbbbbbabba",
    "cbcbbbbbbbbbabba",
    "cbcbbbbbbcbbabba",
    "cbcbbbbbbbbbabba",
    "cbcbbcbbbbbbabba",
    "cbcbbbbbbbbbabba",
    "cbcbbbbbbbbbabba",
    "cbbaaaaaaaaaabba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// Crumbly sandstone in layers.
#[rustfmt::skip]
pub const BLOCK: [&str; 16] = [
    ".cccccccccccccb.",
    "ccbbbbbbbbbbbbba",
    "cbbbbcbbbbbbbbba",
    "cbaaabbbbbaaabba",
    "cccccccccccccbba",
    "cbbbbbbbbcbbbbba",
    "cbbbabbbbbbbbbba",
    "cbaaaaaabbbbaaba",
    "ccccccccccccccba",
    "cbbcbbbbbbbbbbba",
    "cbbbbbbbbbbcbbba",
    "cbaabbbaaaaaabba",
    "cccccccccccccbba",
    "cbbbbbbcbbbbbbba",
    "bbbbbbbbbbbbbbaa",
    ".aaaaaaaaaaaaaa.",
];

/// A burst block: cracking, falling in pieces, dust.
#[rustfmt::skip]
pub const CRUMBLE: [[&str; 16]; 3] = [
    [
        ".ccccccc.cccccb.",
        "ccbbbbbb.bbbbbba",
        "cbbbbcb..bbbbbba",
        "cbaaabb.bbaaabba",
        "ccccc.cc.cccbba.",
        "cbbb..bbbcbbbba.",
        "cbbba.bbbbbbbbba",
        "cba...aabbbb.aba",
        ".cccc.ccccc..cba",
        "cbbc..bbbbbbbbba",
        "cbb.bbbbbb.cbbba",
        "cba.bbbaa..aabba",
        "ccc.cccccc.ccbba",
        "cbb.bbbcbb.bbbba",
        "bbb.bbbbbb.bbbaa",
        ".aa.aaaaaa.aaaa.",
    ],
    [
        "................",
        "..cb......cb....",
        "..ba.....cba....",
        "......cb........",
        ".cb...ba....cb..",
        ".ba.........ba..",
        "......cbb.......",
        "..cb..baa...cb..",
        "..ba........ba..",
        ".......cb.......",
        ".cbb...ba..cb...",
        ".baa.......ba...",
        ".....cb.........",
        "..cb.ba....cbb..",
        "..ba.......baa..",
        "................",
    ],
    [
        "................",
        "................",
        "....a......a....",
        "................",
        "..a....a........",
        "...........a....",
        "......a.........",
        ".a...........a..",
        "........a.......",
        "...a............",
        "..........a.....",
        "......a.........",
        "..a.........a...",
        "................",
        ".......a........",
        "................",
    ],
];

/// A boulder dropped by the squeeze.
#[rustfmt::skip]
pub const STONE: [&str; 16] = [
    "....aaaaaaaa....",
    "..aacccccbbbaa..",
    ".acccbbbbbbbbba.",
    ".accbbbbbbbbbba.",
    "acbbbbbcbbbbbbba",
    "acbbbbbbbbbbbbba",
    "acbbbbbbbbbaabba",
    "abbbbbbbbbbbbbba",
    "abbbcbbbbbbbbbba",
    "abbbbbbbbbbbbbaa",
    "abbbbbbbbabbbbaa",
    "abbbbbbbbbbbbbaa",
    ".abbbbbbbbbbbaa.",
    ".aabbbbbbbbbaaa.",
    "..aaaaaaaaaaaa..",
    "....aaaaaaaa....",
];

/// The exit: a hatch with a ladder going down.
#[rustfmt::skip]
pub const EXIT: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbaaaaaaaaaaaaba",
    "cbacaaaaaaaacaba",
    "cbaccccccccccaba",
    "cbacaaaaaaaacaba",
    "cbacaaaaaaaacaba",
    "cbaccccccccccaba",
    "cbacaaaaaaaacaba",
    "cbacaaaaaaaacaba",
    "cbaccccccccccaba",
    "cbacaaaaaaaacaba",
    "cbacaaaaaaaacaba",
    "cbaaaaaaaaaaaaba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];

/// A lantern-bomb's iron cage and handle.
#[rustfmt::skip]
pub const CAGE: [&str; 16] = [
    "................",
    "................",
    "......aaaa......",
    ".....ac..ba.....",
    "....aaaaaaaa....",
    "...acbbbbbbba...",
    "..ac.b..b..bba..",
    "..ac.b..b..bba..",
    ".acb.b..b..bbba.",
    ".acb.b..b..bbba.",
    ".acb.b..b..bbba.",
    "..ac.b..b..bba..",
    "..ab.b..b..bba..",
    "...abbbbbbbba...",
    "....aaaaaaaa....",
    "................",
];

/// The flame inside the lantern, flickering.
#[rustfmt::skip]
pub const GLOW: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....cccbbbaa....",
        "....ccbbbbba....",
        "...cccbbbbbaa...",
        "...ccbbbbbbaa...",
        "...cbbbbbbbaa...",
        "....bbbbbbaa....",
        "....abbbbaaa....",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....ccccbbba....",
        "....cccbbbbb....",
        "...cccccbbbba...",
        "...cccbbbbbba...",
        "...ccbbbbbbba...",
        "....cbbbbbba....",
        "....bbbbbbaa....",
        "................",
        "................",
        "................",
    ],
];

/// The fizzing wick on the lantern's handle (4 x 4).
#[rustfmt::skip]
pub const SPARK: [[&str; 4]; 2] = [
    [
        ".c..",
        "cbc.",
        ".ba.",
        "..a.",
    ],
    [
        "..c.",
        ".cbc",
        ".ba.",
        ".a..",
    ],
];

/// Flames: where a bomb burst or arms cross.
#[rustfmt::skip]
pub const CENTRE: [&str; 16] = [
    "...abbccccbba...",
    "...abbccccbba...",
    "...aabccccbba...",
    "aaaabbbccbbbaaaa",
    "bbabbbccccbbbbbb",
    "bbbbbccccccbbbbb",
    "cccbccccccccbccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccbccccccccbccc",
    "bbbbbccccccbbbbb",
    "bbbbbbccccbbbabb",
    "aaaabbbccbbbaaaa",
    "...abbccccbaa...",
    "...abbccccbba...",
    "...abbccccbba...",
];

/// Flames: the middle of an arm, across.
#[rustfmt::skip]
pub const ARM_H: [&str; 16] = [
    "................",
    "................",
    "................",
    "aaaaaaaaaaaaaaaa",
    "bbabbbbbbabbbbbb",
    "bbbbbbbbbbbbbbbb",
    "cccbccccccccbccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccbccccccccbccc",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbabbbbbabb",
    "aaaaaaaaaaaaaaaa",
    "................",
    "................",
    "................",
];

/// Flames: the middle of an arm, up and down.
#[rustfmt::skip]
pub const ARM_V: [&str; 16] = [
    "...abbccccbba...",
    "...abbccccbba...",
    "...aabccccbba...",
    "...abbbccbbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbaa...",
    "...abbccccbba...",
    "...aabccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbbccbbba...",
    "...abbccccbaa...",
    "...abbccccbba...",
    "...abbccccbba...",
];

/// Flames: an arm's tip going right (flipped for left).
#[rustfmt::skip]
pub const END_H: [&str; 16] = [
    "................",
    "................",
    "................",
    "aaaaaaaaaaa.....",
    "bbabbbbbbbbaa...",
    "bbbbbbbbbbbbba..",
    "cccbccccccccbba.",
    "ccccccccccccccba",
    "ccccccccccccccba",
    "cccbcccccccccbba",
    "bbbbbbbbbbbbba..",
    "bbbbbbbabbbaa...",
    "aaaaaaaaaaa.....",
    "................",
    "................",
    "................",
];

/// Flames: an arm's tip going down (flipped for up).
#[rustfmt::skip]
pub const END_V: [&str; 16] = [
    "...abbccccbba...",
    "...abbccccbba...",
    "...aabccccbba...",
    "...abbbccbbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbaa...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "....abccccba....",
    "....abbcccba....",
    ".....abccba.....",
    "......abbb......",
    ".......aaa......",
];

/// A miner walking towards you: overalls and boots.
#[rustfmt::skip]
pub const MINER_DOWN: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....accbbbba....",
        "...acbbccbbba...",
        "...a.bbccbb.a...",
        "....abbbbbba....",
        "....abbaabba....",
        "....aca..aca....",
        "....aaa..aaa....",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....accbbbba....",
        "...acbbccbbba...",
        "...a.bbccbb.a...",
        "....abbbbbba....",
        "....abbaabba....",
        "....aaa..aca....",
        ".........aaa....",
    ],
];

/// Its helmet and face from the front.
#[rustfmt::skip]
pub const HEAD_DOWN: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "....acccccca....",
    "...acccccccca...",
    "...aaaaaaaaaa...",
    "....abbbbbba....",
    "....ababbaba....",
    "....abbbbbba....",
    ".....abbbba.....",
    "................",
    "................",
    "....b......b....",
    "................",
    "................",
    "................",
    "................",
];

/// A miner walking away.
#[rustfmt::skip]
pub const MINER_UP: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....accbbbba....",
        "...acbbbbbbba...",
        "...a.bcbbcb.a...",
        "....abbbbbba....",
        "....abbaabba....",
        "....aca..aca....",
        "....aaa..aaa....",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....accbbbba....",
        "...acbbbbbbba...",
        "...a.bcbbcb.a...",
        "....abbbbbba....",
        "....abbaabba....",
        "....aaa..aca....",
        ".........aaa....",
    ],
];

/// Its helmet from behind.
#[rustfmt::skip]
pub const HEAD_UP: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "....acccccca....",
    "...acccccccca...",
    "...acccccccca...",
    "....aaaaaaaa....",
    "....abbbbbba....",
    "....abbbbbba....",
    ".....abbbba.....",
    "................",
    "................",
    "....b......b....",
    "................",
    "................",
    "................",
    "................",
];

/// A miner walking left (flipped for right).
#[rustfmt::skip]
pub const MINER_SIDE: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....accba......",
        "....acbbbba.....",
        ".....bbbbba.....",
        ".....abbbba.....",
        ".....abbba......",
        ".....acca.......",
        ".....aaaa.......",
    ],
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....accba......",
        "....acbbbba.....",
        ".....bbbbba.....",
        ".....abbbba.....",
        ".....abbba......",
        "....aca.aca.....",
        "...aaa..aaa.....",
    ],
];

/// Its helmet, lamp forward, and face from the side.
#[rustfmt::skip]
pub const HEAD_SIDE: [&str; 16] = [
    "................",
    "....aaaaaa......",
    "...acccccca.....",
    "..acccccccca....",
    ".ccaaaaaaaaa....",
    "...abbbbba......",
    "...aabbbba......",
    "...abbbbba......",
    "....abbba.......",
    "................",
    "................",
    "...bb...........",
    "................",
    "................",
    "................",
    "................",
];

/// A slime, squashing and stretching.
#[rustfmt::skip]
pub const SLIME: [[&str; 16]; 2] = [
    [
        "................",
        "................",
        "................",
        "................",
        "................",
        "......aaaa......",
        "....aaccbbaa....",
        "...acccbbbbba...",
        "..acbbbbbbbbba..",
        "..abbabbbbabba..",
        ".abbbabbbbabbba.",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        "abbbbbbbbbbbbbba",
        "abababbbbbbababa",
        ".aaaaaaaaaaaaaa.",
    ],
    [
        "................",
        "................",
        "................",
        "......aaaa......",
        ".....accbba.....",
        "....acccbbba....",
        "...acbbbbbbba...",
        "...abbabbabba...",
        "...abbabbabba...",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        ".abbbbbbbbbbbba.",
        ".abbbbbbbbbbbba.",
        ".abababbbbababa.",
        "..aaaaaaaaaaaa..",
    ],
];

/// A cave bat, wings up and down.
#[rustfmt::skip]
pub const BAT: [[&str; 16]; 2] = [
    [
        "................",
        "a..............a",
        "aa............aa",
        "aba....aa....aba",
        "abba..abba..abba",
        "abbba.acca.abbba",
        "abbbbaccccabbbba",
        ".abbbcaccacbbba.",
        ".abbbccccccbbba.",
        "..abbbccccbbba..",
        "..ab.abccba.ba..",
        "..a...abba...a..",
        "......a..a......",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "......a..a......",
        "......abba......",
        ".....acccca.....",
        "...aacaccacaa...",
        ".aabbccccccbbaa.",
        "abbbbbccccbbbbba",
        "abbbbabccbabbbba",
        "abbba.abba.abbba",
        "abba...aa...abba",
        "aba..........aba",
        "aa............aa",
        "a..............a",
        "................",
    ],
];

/// A wisp, a flickering ghost light with eyes.
#[rustfmt::skip]
pub const WISP: [[&str; 16]; 2] = [
    [
        "................",
        "......a.........",
        ".....aca........",
        "....acca..a.....",
        "....accbaaca....",
        "...acccbbbca....",
        "..acccbbbbbba...",
        "..accbbbbbbba...",
        "..acbaabbaabba..",
        "..acbaabbaabba..",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        "..abbabbbbabba..",
        "..aba.abba.aba..",
        "..a....aa....a..",
    ],
    [
        "................",
        ".........a......",
        "........aca.....",
        ".....a..acca....",
        "....acaabcca....",
        "....acbbbccca...",
        "...abbbbbbccca..",
        "...abbbbbbbcca..",
        "..acbaabbaabba..",
        "..acbaabbaabba..",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        "..abbbbbbbbbba..",
        "..abbbabbabbba..",
        "...abba.abba.a..",
        "....aa...aa.....",
    ],
];

/// A pickup's gold tablet (12 x 12), an icon on it.
#[rustfmt::skip]
pub const TABLET: [&str; 12] = [
    ".cccccccccb.",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "cbbbbbbbbbba",
    "bbbbbbbbbbba",
    ".aaaaaaaaaa.",
];

/// Pickup icon: one more lantern (8 x 8).
#[rustfmt::skip]
pub const ICON_BOMB: [&str; 8] = [
    "....ca..",
    "...a....",
    "..aaaa..",
    ".abbbba.",
    ".abcbba.",
    ".abbbba.",
    "..aaaa..",
    "........",
];

/// Pickup icon: longer flames.
#[rustfmt::skip]
pub const ICON_RANGE: [&str; 8] = [
    "...a....",
    "..ab....",
    "..abb.a.",
    ".abbbab.",
    ".abccbb.",
    "abcccbba",
    "abcccbba",
    ".aaaaaa.",
];

/// Pickup icon: a fast boot.
#[rustfmt::skip]
pub const ICON_SPEED: [&str; 8] = [
    "..aaa...",
    "..abca..",
    "..abca..",
    "..abca..",
    "..abbaa.",
    ".abbbbba",
    ".abbbbba",
    ".aaaaaa.",
];

/// A life in the HUD: a miner's helmeted head (8 x 8).
#[rustfmt::skip]
pub const HELMET: [&str; 8] = [
    "..aaaa..",
    ".acccca.",
    "acccccca",
    "aaaaaaaa",
    ".abbbba.",
    ".babbab.",
    ".abbbba.",
    "..aaaa..",
];
