//! The Blast art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the layer's three colours (dark, mid,
//! light; see `palette`), one grid pixel each, lit from the top left.
//! Cells (floor, wall, pillars, blocks, flames) are one 16 x 16 layer.
//! Actors are stacks of two layers ([`SpriteLayer`]) the size of a cell
//! on a 10 x 10 hit box (`hit_box`): a miner's overalls and its head
//! (player 1's gold lamp helmet, player 2's cream bobble cap, so the two
//! differ by shape as well as colour), an enemy's body and its eyes, a
//! lantern's cage and its flame, a pickup's tablet and its sign. The
//! black keyline comes from the blitter, never from the art. Nothing is
//! rotated or scaled at run time: upward flames are drawn upward, left
//! and up are mirrors. Kept one row per line (no rustfmt) so they read
//! as pictures.

use crate::palette;
use blast_core::{Dir, Kind, Part, Power};
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};
use sandbox_ui::pixel::{Look, SpriteLayer};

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

/// A granite pillar seen from above and a little in front: its cut top
/// lit on the top and left edges, flecked, and its front face in shadow
/// with a seam, so it reads as standing up out of the gravel.
#[rustfmt::skip]
pub const PILLAR: [&str; 16] = [
    ".cccccccccccccb.",
    "ccbbbbbbbbbbbbba",
    "cbbbcbbbbbbbbbba",
    "cbbbbbbbbbcbbbba",
    "cbbbbbbbbbbbbbba",
    "cbcbbbbbbbbbbbba",
    "cbbbbbbbcbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbcbbbbbbcbba",
    "cbbbbbbbbbbbbbba",
    "bbbbbbbbbbbbbbaa",
    "aaaaaaaaaaaaaaaa",
    "abbaaaaaabbaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaabaaaaaaabaa",
    ".aaaaaaaaaaaaaa.",
];

/// Crumbly sandstone, lower than a pillar: a pitted top lit from the top
/// left, and a front face in bands of strata.
#[rustfmt::skip]
pub const BLOCK: [&str; 16] = [
    "................",
    ".cccccccccccccb.",
    "ccccbbbbcccbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbcbbbbbbbacbba",
    "cbbbbbbabbbbbbba",
    "ccbbbbbbbbbbbbba",
    "cbbbbcbbbbbbbaba",
    "bbbbbbbbbbbbbbaa",
    "aaaaaaaaaaaaaaaa",
    "abbbabbbbbabbbba",
    "aaaaaaaaaaaaaaaa",
    "abbabbbbabbbabba",
    "abbbbabbbbbbbbba",
    "aaaaaaaaaaaaaaaa",
    ".aaaaaaaaaaaaaa.",
];

/// A burst block: cracking along its strata, falling in pieces, dust.
#[rustfmt::skip]
pub const CRUMBLE: [[&str; 16]; 3] = [
    [
        "................",
        ".ccccccc.cccccb.",
        "ccccbbb..ccbbbba",
        "cbbbbbb.bbbbbbba",
        "cbbc..bbbbbacbba",
        "cbb..bbab..bbbba",
        "ccb.bbbbbb.bbbba",
        "cbb.bcbbbbb.baba",
        "bbb.bbbbbbb.bbaa",
        "aaa.aaaaaaaa.aaa",
        "abb.abbbbbab.bba",
        "aa.aaaaaaaaa.aaa",
        "ab.abbbbabbb.bba",
        "abb.babbbbbb.bba",
        "aaa.aaaaaaaa.aaa",
        ".aa.aaaaaaaa.aa.",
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

#[rustfmt::skip]
pub const P1_DOWN_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......cc.......",
    ".......cc.......",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P1_DOWN_0_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...cccc..ccca...",
    "...cccc..ccaa...",
    "..aaaaaaaaaaaa..",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_DOWN_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......cc.......",
    ".......cc.......",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "....bbbbbbbaa...",
    "....bbbaabba....",
    "....cba..aaaa...",
    "....aaaa........",
];

#[rustfmt::skip]
pub const P1_DOWN_1_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...cccc..ccca...",
    "...cccc..ccaa...",
    "..aaaaaaaaaaaa..",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "...b.........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_DOWN_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......cc.......",
    ".......cc.......",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbba....",
    "....bbbaabba....",
    "...aaaa..cba....",
    ".........aaaa...",
];

#[rustfmt::skip]
pub const P1_DOWN_2_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...cccc..ccca...",
    "...cccc..ccaa...",
    "..aaaaaaaaaaaa..",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b.........b...",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_DOWN_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......cc.......",
    ".......cc.......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P1_DOWN_3_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...cccc..ccca...",
    "...cccc..ccaa...",
    "..aaaaaaaaaaaa..",
    "....bbbbbbbb....",
    "....bbbbbbba....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_UP_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P1_UP_0_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...ccccccccca...",
    "...ccccccccaa...",
    "..aaaaaaaaaaaa..",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_UP_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "....bbcbbcbaa...",
    "....bbbaabba....",
    "....cba..aaaa...",
    "....aaaa........",
];

#[rustfmt::skip]
pub const P1_UP_1_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...ccccccccca...",
    "...ccccccccaa...",
    "..aaaaaaaaaaaa..",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "...b.........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_UP_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcba....",
    "....bbbaabba....",
    "...aaaa..cba....",
    ".........aaaa...",
];

#[rustfmt::skip]
pub const P1_UP_2_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...ccccccccca...",
    "...ccccccccaa...",
    "..aaaaaaaaaaaa..",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b.........b...",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_UP_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P1_UP_3_L1: [&str; 16] = [
    "................",
    "......cccc......",
    "....ccccccca....",
    "...ccccccccca...",
    "...ccccccccaa...",
    "..aaaaaaaaaaaa..",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_SIDE_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "..c.............",
    "..c.............",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    ".....cbbbba.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cba.cba.....",
    "...aaaa.aaa.....",
];

#[rustfmt::skip]
pub const P1_SIDE_0_L1: [&str; 16] = [
    "................",
    ".....cccc.......",
    "...ccccccca.....",
    "...cccccccca....",
    "...cccccccaa....",
    ".aaaaaaaaaaaa...",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "....b...........",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_SIDE_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "..c.............",
    "..c.............",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    "....cbbbbba.....",
    "....cbbbbba.....",
    "...cbbbbaaaa....",
    "..aaaa...cba....",
    ".........aaa....",
];

#[rustfmt::skip]
pub const P1_SIDE_1_L1: [&str; 16] = [
    "................",
    ".....cccc.......",
    "...ccccccca.....",
    "...cccccccca....",
    "...cccccccaa....",
    ".aaaaaaaaaaaa...",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "...b............",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_SIDE_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "..c.............",
    "..c.............",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    "....cbbbb.a.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cbacba......",
    "....aaaaaa......",
];

#[rustfmt::skip]
pub const P1_SIDE_2_L1: [&str; 16] = [
    "................",
    ".....cccc.......",
    "...ccccccca.....",
    "...cccccccca....",
    "...cccccccaa....",
    ".aaaaaaaaaaaa...",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    ".........b......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P1_SIDE_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "..c.............",
    "..c.............",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....cbbbbba.....",
    ".....cbbbba.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cba.cba.....",
    "...aaaa.aaa.....",
];

#[rustfmt::skip]
pub const P1_SIDE_3_L1: [&str; 16] = [
    "................",
    ".....cccc.......",
    "...ccccccca.....",
    "...cccccccca....",
    "...cccccccaa....",
    ".aaaaaaaaaaaa...",
    "...bbbbbaaaa....",
    "...bbbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "....b...........",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_DOWN_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P2_DOWN_0_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_DOWN_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "....bbbbbbbaa...",
    "....bbbaabba....",
    "....cba..aaaa...",
    "....aaaa........",
];

#[rustfmt::skip]
pub const P2_DOWN_1_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "...b.........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_DOWN_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....a....a.....",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbba....",
    "....bbbaabba....",
    "...aaaa..cba....",
    ".........aaaa...",
];

#[rustfmt::skip]
pub const P2_DOWN_2_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....bbbbbbbb....",
    "....b.bbbb.a....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b.........b...",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_DOWN_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbccbbba...",
    "...cbbbbbbbba...",
    "...abbbbbbbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P2_DOWN_3_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....bbbbbbbb....",
    "....bbbbbbba....",
    "....bbbbbbaa....",
    ".....abbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_UP_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P2_UP_0_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_UP_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "....bbcbbcbaa...",
    "....bbbaabba....",
    "....cba..aaaa...",
    "....aaaa........",
];

#[rustfmt::skip]
pub const P2_UP_1_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "...b.........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_UP_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcba....",
    "....bbbaabba....",
    "...aaaa..cba....",
    ".........aaaa...",
];

#[rustfmt::skip]
pub const P2_UP_2_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b.........b...",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_UP_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...cbbbbbbbba...",
    "...cbcbbbbcba...",
    "...abbcbbcbaa...",
    "....bbbaabba....",
    "....cba..cba....",
    "....aaaa.aaaa...",
];

#[rustfmt::skip]
pub const P2_UP_3_L1: [&str; 16] = [
    ".......cc.......",
    "......ccca......",
    ".....ccccaa.....",
    "....ccccccaa....",
    "....ccccccaa....",
    "...aaaaaaaaaa...",
    "....aaaaaaaa....",
    "....abaaaaaa....",
    "....aaaaaaaa....",
    ".....bbbbba.....",
    "................",
    "..b..........b..",
    "..b..........b..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_SIDE_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    ".....cbbbba.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cba.cba.....",
    "...aaaa.aaa.....",
];

#[rustfmt::skip]
pub const P2_SIDE_0_L1: [&str; 16] = [
    "......cc........",
    ".....ccca.......",
    "....ccccaa......",
    "...ccccccaa.....",
    "...ccccccaa.....",
    "..aaaaaaaaaa....",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "....b...........",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_SIDE_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    "....cbbbbba.....",
    "....cbbbbba.....",
    "...cbbbbaaaa....",
    "..aaaa...cba....",
    ".........aaa....",
];

#[rustfmt::skip]
pub const P2_SIDE_1_L1: [&str; 16] = [
    "......cc........",
    ".....ccca.......",
    "....ccccaa......",
    "...ccccccaa.....",
    "...ccccccaa.....",
    "..aaaaaaaaaa....",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "...b............",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_SIDE_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...a............",
    "................",
    "................",
    "....cbbbbba.....",
    "....cbbbb.a.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cbacba......",
    "....aaaaaa......",
];

#[rustfmt::skip]
pub const P2_SIDE_2_L1: [&str; 16] = [
    "......cc........",
    ".....ccca.......",
    "....ccccaa......",
    "...ccccccaa.....",
    "...ccccccaa.....",
    "..aaaaaaaaaa....",
    "...bbbbbaaaa....",
    "....bbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    ".........b......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const P2_SIDE_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....cbbbbba.....",
    ".....cbbbba.....",
    "....cbbbbba.....",
    "....bbbbaaa.....",
    "....cba.cba.....",
    "...aaaa.aaa.....",
];

#[rustfmt::skip]
pub const P2_SIDE_3_L1: [&str; 16] = [
    "......cc........",
    ".....ccca.......",
    "....ccccaa......",
    "...ccccccaa.....",
    "...ccccccaa.....",
    "..aaaaaaaaaa....",
    "...bbbbbaaaa....",
    "...bbbbbbaaa....",
    "..bbbbbbbaa.....",
    "....abbbba......",
    "................",
    "....b...........",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const SLIME_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "......ccbb......",
    "....cccbbbba....",
    "...ccbbbbbbba...",
    "..ccb..bb..baa..",
    "..cbb..bb..bba..",
    ".cbbbbbbbbbbbaa.",
    ".cbbbbbbbbbbbaa.",
    ".bbbbbaaabbbbaa.",
    ".bbbbbbbbbbbaaa.",
    "babbbbbbbbbbaaaa",
    "aaabaaabbaaaaaa.",
    ".aaaaaaaaaaaaa..",
];

#[rustfmt::skip]
pub const SLIME_0_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cc..cc.....",
    ".....ca..ca.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const SLIME_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".......ccbb.....",
    "....cccbbbbba...",
    "..ccb..bbb..ba..",
    ".ccbb..bbb..baa.",
    ".cbbbbbbbbbbbaa.",
    "cbbbbbbaaabbbaaa",
    "bbbbbbbbbbbbbaaa",
    "babbbbbbbbbbaaaa",
    "aaaabaaabaaaaaa.",
    ".aaaaaaaaaaaaaa.",
];

#[rustfmt::skip]
pub const SLIME_1_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cc...cc....",
    ".....ca...ca....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const SLIME_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "......ccbb......",
    "....cccbbbba....",
    "...ccbbbbbbba...",
    "..ccb..bb..baa..",
    "..cbb..bb..bba..",
    ".cbbbbbbbbbbbaa.",
    ".cbbbbbbbbbbbaa.",
    ".bbbbbaaabbbbaa.",
    ".bbbbbbbbbbbaaa.",
    "babbbbbbbbbbaaaa",
    "aaabaaabbaaaaaa.",
    ".aaaaaaaaaaaaa..",
];

#[rustfmt::skip]
pub const SLIME_2_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cc..cc.....",
    ".....ac..ac.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const SLIME_3_L0: [&str; 16] = [
    "................",
    "................",
    ".......cb.......",
    "......ccbba.....",
    ".....ccbbbba....",
    "....cbbbbbbba...",
    "....c..bb..ba...",
    "....c..bb..ba...",
    "...cbbbbbbbbaa..",
    "...cbbbbbbbbaa..",
    "...bbbbaabbbaa..",
    "...bbbbbbbbbaa..",
    "..bbbbbbbbbbaaa.",
    "..babbbbbbbaaaa.",
    "..aaaabbaaaaa...",
    "...aaaaaaaaa....",
];

#[rustfmt::skip]
pub const SLIME_3_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cc..cc.....",
    ".....ca..ca.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_0_L0: [&str; 16] = [
    "a..............a",
    "aa............aa",
    "aba....aa....aba",
    "abba..acca..abba",
    "abbba.cccba.bbba",
    "abbbbccccbbabbba",
    ".abbbc.cc.bbbba.",
    ".abbbccccbbbbba.",
    "..abbbcbbbbbba..",
    "..ababb.b.bbaba.",
    "..a..abbbbba..a.",
    "......abbba.....",
    ".......aa.......",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_0_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......b..b......",
    "................",
    "................",
    ".......c.c......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......aa.......",
    "......acca......",
    ".....ccccba.....",
    ".acccc.cc.bbbba.",
    "acbbbccccbbbbbba",
    "abbbbbcbbbbbbbaa",
    "abababb.b.bababa",
    "a..a.abbbbba.a.a",
    "......abbba.....",
    ".......aa.......",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_1_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......b..b......",
    "................",
    "................",
    ".......c.c......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_2_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......aa.......",
    "......acca......",
    ".....ccccba.....",
    "...acc.cc.bba...",
    "..abbccccbbbba..",
    ".abbbbcbbbbbbba.",
    "abbbbbb.b.bbbbba",
    "abbbaabbbbbaabba",
    "abba..abbba..aba",
    "aba....aa.....aa",
    "aa.............a",
    "a...............",
    "................",
];

#[rustfmt::skip]
pub const BAT_2_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......b..b......",
    "................",
    "................",
    ".......c.c......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_3_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    ".......aa.......",
    "......acca......",
    ".....ccccba.....",
    ".acccc.cc.bbbba.",
    "acbbbccccbbbbbba",
    "abbbbbcbbbbbbbaa",
    "abababb.b.bababa",
    "a..a.abbbbba.a.a",
    "......abbba.....",
    ".......aa.......",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const BAT_3_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......b..b......",
    "................",
    "................",
    ".......c.c......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const WISP_0_L0: [&str; 16] = [
    ".......c........",
    "......cb........",
    ".....ccb...c....",
    ".....cbba.cb....",
    "....ccbbbabb....",
    "...ccbbbbbbba...",
    "..ccb.....bbba..",
    "..cb........ba..",
    "..cb........ba..",
    "..cb........ba..",
    "..cbb......bba..",
    "..bbbbb..bbbba..",
    "..bbbbbbbbbbaa..",
    "..babbabbbabba..",
    "..a.aba.aba.a...",
    ".....a...a......",
];

#[rustfmt::skip]
pub const WISP_0_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....bbbbb......",
    "....bccbbccb....",
    "....bcabbcab....",
    "....bbbbbbbb....",
    ".....bbbbbb.....",
    ".......bb.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const WISP_1_L0: [&str; 16] = [
    "........c.......",
    "........bc......",
    "...c....bcc.....",
    "...bc..abbc.....",
    "...bbabbbbcc....",
    "...abbbbbbbcc...",
    "..abbb.....bcc..",
    "..ab........bc..",
    "..ab........bc..",
    "..ab........bc..",
    "..abb......bbc..",
    "..abbbb..bbbbb..",
    "..aabbbbbbbbbb..",
    "..abbabbbabbab..",
    "...a.aba.aba.a..",
    "......a...a.....",
];

#[rustfmt::skip]
pub const WISP_1_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......bbbbb.....",
    "....bccbbccb....",
    "....bcabbcab....",
    "....bbbbbbbb....",
    ".....bbbbbb.....",
    ".......bb.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const WISP_2_L0: [&str; 16] = [
    ".......c........",
    "......cb...c....",
    ".....ccb..cb....",
    ".....cbba.bb....",
    "....ccbbbabb....",
    "...ccbbbbbbba...",
    "..ccb.....bbba..",
    "..cb........ba..",
    "..cb........ba..",
    "..cb........ba..",
    "..cbb......bba..",
    "..bbbbb..bbbba..",
    "..bbbbbbbbbbaa..",
    "..bbabbbabbaba..",
    "...aba.aba.a.a..",
    "....a...a.......",
];

#[rustfmt::skip]
pub const WISP_2_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....bbbbb......",
    "....bccbbccb....",
    "....bacbbacb....",
    "....bbbbbbbb....",
    ".....bbbbbb.....",
    ".......bb.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const WISP_3_L0: [&str; 16] = [
    "........c.......",
    "....c...bc......",
    "....bc..bcc.....",
    "....bbabbbc.....",
    "...abbbbbbcc....",
    "...abbbbbbbcc...",
    "..abbb.....bcc..",
    "..ab........bc..",
    "..ab........bc..",
    "..ab........bc..",
    "..abb......bbc..",
    "..abbbb..bbbbb..",
    "..aabbbbbbbbbb..",
    "..babbbabbabba..",
    "..a.aba.aba.a...",
    ".....a...a......",
];

#[rustfmt::skip]
pub const WISP_3_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......bbbbb.....",
    "....bccbbccb....",
    "....bcabbcab....",
    "....bbbbbbbb....",
    ".....bbbbbb.....",
    ".......bb.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_0_L0: [&str; 16] = [
    "................",
    "................",
    "......aaaa......",
    ".....ac..ba.....",
    "....acccbbba....",
    "...acbbbbbbba...",
    "..acb......bba..",
    "..ac........ba..",
    ".acb........bba.",
    ".acb........bba.",
    ".acb........bba.",
    "..acb......bba..",
    "..abbb.....bba..",
    "...acbbbbbbba...",
    "....aaaaaaaa....",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_0_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cccbba.....",
    "....ccccbbba....",
    "....cccbbbba....",
    "....ccbbbbba....",
    "....cbbbbbaa....",
    ".....bbbbaa.....",
    "......aaaaa.....",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_1_L0: [&str; 16] = [
    "................",
    "................",
    "......aaaa......",
    ".....ac..ba.....",
    "....acccbbba....",
    "...acbbbbbbba...",
    "..acb......bba..",
    "..ac........ba..",
    ".acb........bba.",
    ".acb........bba.",
    ".acb........bba.",
    "..acb......bba..",
    "..abbb.....bba..",
    "...acbbbbbbba...",
    "....aaaaaaaa....",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_1_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....ccccbb.....",
    "....cccccbba....",
    "....ccccbbba....",
    "....cccbbbba....",
    "....ccbbbbba....",
    ".....cbbbba.....",
    "......baaaa.....",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_2_L0: [&str; 16] = [
    "................",
    "................",
    "......aaaa......",
    ".....ac..ba.....",
    "....acccbbba....",
    "..aacbbbbbbbaa..",
    ".acb........ba..",
    ".ac..........ba.",
    "acb..........bba",
    "acb..........bba",
    "acb..........bba",
    ".acb.........ba.",
    ".abb........bba.",
    "..aacbbbbbbbaa..",
    "....aaaaaaaa....",
    "................",
];

#[rustfmt::skip]
pub const LANTERN_2_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....cccccbba....",
    "...ccccccbbba...",
    "...cccccbbbba...",
    "...ccccbbbbba...",
    "...cccbbbbbba...",
    "....cbbbbbbaa...",
    "....bbaaaaaa....",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_BOMB_L0: [&str; 16] = [
    "................",
    "..cccccccccccb..",
    ".ccbbbbbbbbbbba.",
    ".cbaaaaaaaaaaba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cbaaaaaaaaaaba.",
    ".bbbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_BOMB_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "........cb......",
    ".......bb.......",
    "......bccb......",
    ".....bccccb.....",
    ".....bcccbb.....",
    ".....bbcbbb.....",
    "......bbbb......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_RANGE_L0: [&str; 16] = [
    "................",
    "..cccccccccccb..",
    ".ccbbbbbbbbbbba.",
    ".cbaaaaaaaaaaba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cbaaaaaaaaaaba.",
    ".bbbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_RANGE_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".......cb.......",
    ".......cb.......",
    ".......cb.......",
    "....cccccbbb....",
    "....bbbbcbbb....",
    ".......cb.......",
    ".......cb.......",
    ".......bb.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_SPEED_L0: [&str; 16] = [
    "................",
    "..cccccccccccb..",
    ".ccbbbbbbbbbbba.",
    ".cbaaaaaaaaaaba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cba........aba.",
    ".cbaaaaaaaaaaba.",
    ".bbbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
    "................",
];

#[rustfmt::skip]
pub const PICKUP_SPEED_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "........ccb.....",
    ".......ccb......",
    "......ccb.......",
    ".....cccccb.....",
    "........ccb.....",
    ".......ccb......",
    "......cb........",
    ".....b..........",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_ARM_H_0: [&str; 16] = [
    "................",
    "................",
    "a....a....a....a",
    "baaaabaaaabaaaab",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbbbb",
    "aaabaaaabaaaabaa",
    "...a....a....a..",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_ARM_V_0: [&str; 16] = [
    "...abbccccbbba..",
    "...abbccccbba...",
    "..abbbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbbba..",
    "...abbccccbba...",
    "..abbbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbbba..",
    "...abbccccbba...",
    "..abbbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbbba..",
];

#[rustfmt::skip]
pub const FLAME_END_H_0: [&str; 16] = [
    "................",
    "................",
    "a....a....a.....",
    "baaaabaaaabaa...",
    "bbbbbbbbbbbbbba.",
    "bbbbbbbbbbbbbba.",
    "ccccccccccccccba",
    "ccccccccccccccba",
    "ccccccccccccccba",
    "ccccccccccccccba",
    "bbbbbbbbbbbbbba.",
    "bbbbbbbbbbbbbba.",
    "aaabaaaabaaaa...",
    "...a....a.......",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_END_V_0: [&str; 16] = [
    "...abbccccbbba..",
    "...abbccccbba...",
    "..abbbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbbba..",
    "...abbccccbba...",
    "..abbbccccbba...",
    "...abbccccbba...",
    "...abbccccbba...",
    "...abbccccbbba..",
    "...abbccccbba...",
    "...abbccccbba...",
    "....bbccccbb....",
    "....aabbbbaa....",
    "......aaaa......",
];

#[rustfmt::skip]
pub const FLAME_CENTRE_0: [&str; 16] = [
    "...abbccccbbba..",
    "...abbccccbba...",
    "a.abbccccccba..a",
    "baaccccccccccaab",
    "bbbccccccccccbbb",
    "bbccccccccccccbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbccccccccccccbb",
    "bbbccccccccccbbb",
    "aaaccccccccccbaa",
    "...abccccccbaa..",
    "...abbccccbba...",
    "...abbccccbbba..",
];

#[rustfmt::skip]
pub const FLAME_ARM_H_1: [&str; 16] = [
    "................",
    "................",
    "................",
    "a....a....a....a",
    "baaaabaaaabaaaab",
    "bbbbbbbbbbbbbbbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "aaabaaaabaaaabaa",
    "...a....a....a..",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_ARM_V_1: [&str; 16] = [
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
];

#[rustfmt::skip]
pub const FLAME_END_H_1: [&str; 16] = [
    "................",
    "................",
    "................",
    "a....a....a.....",
    "baaaabaaaabaa...",
    "bbbbbbbbbbbbba..",
    "cccccccccccccba.",
    "cccccccccccccba.",
    "cccccccccccccba.",
    "cccccccccccccba.",
    "bbbbbbbbbbbbba..",
    "aaabaaaabaaaa...",
    "...a....a.......",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_END_V_1: [&str; 16] = [
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
    "....abccccba....",
    "....abccccba....",
    ".....abbbba.....",
    "......aaaa......",
    "................",
];

#[rustfmt::skip]
pub const FLAME_CENTRE_1: [&str; 16] = [
    "....abccccbba...",
    "....abccccba....",
    "...abbccccba....",
    "a...acccccca...a",
    "baaaccccccccaaab",
    "bbbccccccccccbbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbccccccccccbbb",
    "aaabccccccccabaa",
    "...abcccccca.a..",
    "....abccccba....",
    "....abccccba....",
    "....abccccbba...",
];

#[rustfmt::skip]
pub const FLAME_ARM_H_2: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "a....a....a....a",
    "baaaabaaaabaaaab",
    "bbbbbbbbbbbbbbbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbbbbbbbbbbbbb",
    "aaabaaaabaaaabaa",
    "...a....a....a..",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_ARM_V_2: [&str; 16] = [
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
];

#[rustfmt::skip]
pub const FLAME_END_H_2: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "a....a....a.....",
    "baaaabaaaabaa...",
    "bbbbbbbbbbbbba..",
    "ccccccccccccba..",
    "ccccccccccccba..",
    "bbbbbbbbbbbbba..",
    "aaabaaaabaaaa...",
    "...a....a.......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_END_V_2: [&str; 16] = [
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
    ".....abccba.....",
    ".....abbbba.....",
    "......aaaa......",
    "................",
    "................",
];

#[rustfmt::skip]
pub const FLAME_CENTRE_2: [&str; 16] = [
    ".....abccbba....",
    ".....abccba.....",
    "....abbccba.....",
    ".....abccba.....",
    "a....acccca....a",
    "baaaaccccccaaaab",
    "bbbbccccccccbbbb",
    "cccccccccccccccc",
    "cccccccccccccccc",
    "bbbbccccccccbbbb",
    "aaabaccccccaabaa",
    "...a.acccca..a..",
    "....abbccba.....",
    ".....abccba.....",
    ".....abccba.....",
    ".....abccbba....",
];

/// Player 1, lamp helmet walking down: stand, two steps, and a blink.
pub const P1_DOWN: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P1_DOWN_0_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_DOWN_0_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_DOWN_1_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_DOWN_1_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_DOWN_2_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_DOWN_2_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_DOWN_3_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_DOWN_3_L1, palette::P1_HEAD, (0, 0)),
    ],
];

/// Player 1, lamp helmet walking up: stand, two steps, and a blink.
pub const P1_UP: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P1_UP_0_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_UP_0_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_UP_1_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_UP_1_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_UP_2_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_UP_2_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_UP_3_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_UP_3_L1, palette::P1_HEAD, (0, 0)),
    ],
];

/// Player 1, lamp helmet walking left (flipped for right): stand, two steps, and a blink.
pub const P1_SIDE: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P1_SIDE_0_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_SIDE_0_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_SIDE_1_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_SIDE_1_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_SIDE_2_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_SIDE_2_L1, palette::P1_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P1_SIDE_3_L0, palette::P1, (0, 0)),
        SpriteLayer::new(&P1_SIDE_3_L1, palette::P1_HEAD, (0, 0)),
    ],
];

/// Player 2, bobble cap walking down: stand, two steps, and a blink.
pub const P2_DOWN: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P2_DOWN_0_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_DOWN_0_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_DOWN_1_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_DOWN_1_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_DOWN_2_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_DOWN_2_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_DOWN_3_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_DOWN_3_L1, palette::P2_HEAD, (0, 0)),
    ],
];

/// Player 2, bobble cap walking up: stand, two steps, and a blink.
pub const P2_UP: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P2_UP_0_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_UP_0_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_UP_1_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_UP_1_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_UP_2_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_UP_2_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_UP_3_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_UP_3_L1, palette::P2_HEAD, (0, 0)),
    ],
];

/// Player 2, bobble cap walking left (flipped for right): stand, two steps, and a blink.
pub const P2_SIDE: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&P2_SIDE_0_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_SIDE_0_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_SIDE_1_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_SIDE_1_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_SIDE_2_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_SIDE_2_L1, palette::P2_HEAD, (0, 0)),
    ],
    &[
        SpriteLayer::new(&P2_SIDE_3_L0, palette::P2, (0, 0)),
        SpriteLayer::new(&P2_SIDE_3_L1, palette::P2_HEAD, (0, 0)),
    ],
];

/// A slime on four beats: rest, squash, rest (a blink), stretch.
pub const SLIME: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&SLIME_0_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_0_L1, palette::SLIME_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_1_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_1_L1, palette::SLIME_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_2_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_2_L1, palette::SLIME_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_3_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_3_L1, palette::SLIME_EYES, (0, 0)),
    ],
];

/// A bat on four beats: wings up, gliding, down, gliding.
pub const BAT: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&BAT_0_L0, palette::BAT, (0, 0)),
        SpriteLayer::new(&BAT_0_L1, palette::BAT_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BAT_1_L0, palette::BAT, (0, 0)),
        SpriteLayer::new(&BAT_1_L1, palette::BAT_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BAT_2_L0, palette::BAT, (0, 0)),
        SpriteLayer::new(&BAT_2_L1, palette::BAT_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BAT_3_L0, palette::BAT, (0, 0)),
        SpriteLayer::new(&BAT_3_L1, palette::BAT_EYES, (0, 0)),
    ],
];

/// A wisp on four beats, its flame swaying and its eyes blinking.
pub const WISP: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&WISP_0_L0, palette::WISP, (0, 0)),
        SpriteLayer::new(&WISP_0_L1, palette::WISP_CORE, (0, 0)),
    ],
    &[
        SpriteLayer::new(&WISP_1_L0, palette::WISP, (0, 0)),
        SpriteLayer::new(&WISP_1_L1, palette::WISP_CORE, (0, 0)),
    ],
    &[
        SpriteLayer::new(&WISP_2_L0, palette::WISP, (0, 0)),
        SpriteLayer::new(&WISP_2_L1, palette::WISP_CORE, (0, 0)),
    ],
    &[
        SpriteLayer::new(&WISP_3_L0, palette::WISP, (0, 0)),
        SpriteLayer::new(&WISP_3_L1, palette::WISP_CORE, (0, 0)),
    ],
];

/// A lantern-bomb: two flickers, and swollen white-hot as it bursts.
pub const LANTERN: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&LANTERN_0_L0, palette::CAGE, (0, 0)),
        SpriteLayer::new(&LANTERN_0_L1, palette::GLOW, (0, 0)),
    ],
    &[
        SpriteLayer::new(&LANTERN_1_L0, palette::CAGE, (0, 0)),
        SpriteLayer::new(&LANTERN_1_L1, palette::GLOW, (0, 0)),
    ],
    &[
        SpriteLayer::new(&LANTERN_2_L0, palette::CAGE, (0, 0)),
        SpriteLayer::new(&LANTERN_2_L1, palette::GLOW_HOT, (0, 0)),
    ],
];

/// A pickup: the gold tablet and its sign.
pub const PICKUP_BOMB: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_BOMB_L0, palette::TABLET, (0, 0)),
    SpriteLayer::new(&PICKUP_BOMB_L1, palette::PICK_BOMB, (0, 0)),
]];

/// A pickup: the gold tablet and its sign.
pub const PICKUP_RANGE: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_RANGE_L0, palette::TABLET, (0, 0)),
    SpriteLayer::new(&PICKUP_RANGE_L1, palette::PICK_RANGE, (0, 0)),
]];

/// A pickup: the gold tablet and its sign.
pub const PICKUP_SPEED: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_SPEED_L0, palette::TABLET, (0, 0)),
    SpriteLayer::new(&PICKUP_SPEED_L1, palette::PICK_SPEED, (0, 0)),
]];

/// A small helmet for the LIVES box.
pub const LIFE_ICON: &[&[SpriteLayer]] = &[&[SpriteLayer::new(&HELMET, palette::HELMET, (0, 0))]];

/// Steps of walking (in grid px) each step frame holds.
pub const STRIDE: u32 = 4;

/// A miner's frames for the way it faces, and the look that mirrors
/// them (side frames face left).
pub fn miner_frames(p: usize, facing: Dir) -> (&'static [&'static [SpriteLayer<'static>]], Look) {
    let [down, up, side] = if p == 0 {
        [P1_DOWN, P1_UP, P1_SIDE]
    } else {
        [P2_DOWN, P2_UP, P2_SIDE]
    };
    match facing {
        Dir::Down => (down, Look::PLAIN),
        Dir::Up => (up, Look::PLAIN),
        Dir::Left => (side, Look::PLAIN),
        Dir::Right => (side, Look::FLIP_X),
    }
}

/// A standing miner blinks for this many steps of every [`BLINK_EVERY`].
pub const BLINK_STEPS: u64 = 6;
pub const BLINK_EVERY: u64 = 150;

/// The frame a miner shows: walking through step, stand, other step,
/// stand as it covers ground (`walked_px`); standing, a blink now and
/// then (`idle` counts steps, offset per miner).
pub fn walk_frame(moving: bool, walked_px: u32, idle: u64) -> usize {
    if moving {
        [1, 0, 2, 0][(walked_px / STRIDE % 4) as usize]
    } else if idle % BLINK_EVERY < BLINK_STEPS {
        3
    } else {
        0
    }
}

/// An enemy kind's four idle beats.
pub fn enemy_frames(kind: Kind) -> &'static [&'static [SpriteLayer<'static>]] {
    match kind {
        Kind::Slime => SLIME,
        Kind::Bat => BAT,
        Kind::Wisp => WISP,
    }
}

/// A pickup's art.
pub fn pickup_art(power: Power) -> &'static [&'static [SpriteLayer<'static>]] {
    match power {
        Power::Bomb => PICKUP_BOMB,
        Power::Range => PICKUP_RANGE,
        Power::Speed => PICKUP_SPEED,
    }
}

/// A power's small HUD sign and its colours.
pub fn power_icon(power: Power) -> (&'static [&'static str], palette::Palette) {
    match power {
        Power::Bomb => (&ICON_BOMB, palette::ICON_BOMB),
        Power::Range => (&ICON_RANGE, palette::ICON_RANGE),
        Power::Speed => (&ICON_SPEED, palette::ICON_SPEED),
    }
}

/// The flames' widths: fresh, burning, dying.
pub const FLAME_WIDTHS: usize = 3;

/// A flame piece at `width` (0 fresh and fat to 2 thin) and how it is
/// mirrored: ends are drawn going right and down.
pub fn flame_art(part: Part, width: usize) -> (&'static [&'static str], Look) {
    const CENTRE: [&[&str]; FLAME_WIDTHS] = [&FLAME_CENTRE_0, &FLAME_CENTRE_1, &FLAME_CENTRE_2];
    const ARM_H: [&[&str]; FLAME_WIDTHS] = [&FLAME_ARM_H_0, &FLAME_ARM_H_1, &FLAME_ARM_H_2];
    const ARM_V: [&[&str]; FLAME_WIDTHS] = [&FLAME_ARM_V_0, &FLAME_ARM_V_1, &FLAME_ARM_V_2];
    const END_H: [&[&str]; FLAME_WIDTHS] = [&FLAME_END_H_0, &FLAME_END_H_1, &FLAME_END_H_2];
    const END_V: [&[&str]; FLAME_WIDTHS] = [&FLAME_END_V_0, &FLAME_END_V_1, &FLAME_END_V_2];
    let w = width.min(FLAME_WIDTHS - 1);
    let up = Look {
        flip_y: true,
        ..Look::PLAIN
    };
    match part {
        Part::Centre => (CENTRE[w], Look::PLAIN),
        Part::Arm(true) => (ARM_H[w], Look::PLAIN),
        Part::Arm(false) => (ARM_V[w], Look::PLAIN),
        Part::End(Dir::Right) => (END_H[w], Look::PLAIN),
        Part::End(Dir::Left) => (END_H[w], Look::FLIP_X),
        Part::End(Dir::Down) => (END_V[w], Look::PLAIN),
        Part::End(Dir::Up) => (END_V[w], up),
    }
}

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    let flames =
        |name, rows: [&'static [&'static str]; 3]| Art::plain(name, &rows, palette::FLAME_HOT);
    vec![
        Art::new("p1_down", Budget::LARGE, P1_DOWN),
        Art::new("p1_up", Budget::LARGE, P1_UP),
        Art::new("p1_side", Budget::LARGE, P1_SIDE),
        Art::new("p2_down", Budget::LARGE, P2_DOWN),
        Art::new("p2_up", Budget::LARGE, P2_UP),
        Art::new("p2_side", Budget::LARGE, P2_SIDE),
        Art::new("slime", Budget::SMALL, SLIME),
        Art::new("bat", Budget::SMALL, BAT),
        Art::new("wisp", Budget::SMALL, WISP),
        Art::new("lantern", Budget::SMALL, LANTERN),
        Art::new("pickup_bomb", Budget::SMALL, PICKUP_BOMB),
        Art::new("pickup_range", Budget::SMALL, PICKUP_RANGE),
        Art::new("pickup_speed", Budget::SMALL, PICKUP_SPEED),
        Art::plain("spark", &[&SPARK[0], &SPARK[1]], palette::SPARK),
        flames(
            "flame_centre",
            [&FLAME_CENTRE_0, &FLAME_CENTRE_1, &FLAME_CENTRE_2],
        ),
        flames(
            "flame_arm_h",
            [&FLAME_ARM_H_0, &FLAME_ARM_H_1, &FLAME_ARM_H_2],
        ),
        flames(
            "flame_arm_v",
            [&FLAME_ARM_V_0, &FLAME_ARM_V_1, &FLAME_ARM_V_2],
        ),
        flames(
            "flame_end_h",
            [&FLAME_END_H_0, &FLAME_END_H_1, &FLAME_END_H_2],
        ),
        flames(
            "flame_end_v",
            [&FLAME_END_V_0, &FLAME_END_V_1, &FLAME_END_V_2],
        ),
        Art::plain("floor", &[&FLOOR, &FLOOR_CRACKED], palette::FLOOR),
        Art::plain("wall", &[&WALL], palette::WALL),
        Art::plain("pillar", &[&PILLAR], palette::PILLAR),
        Art::plain("block", &[&BLOCK], palette::BLOCK),
        Art::plain(
            "crumble",
            &[&CRUMBLE[0], &CRUMBLE[1], &CRUMBLE[2]],
            palette::HOT_BLOCK,
        ),
        Art::plain("stone", &[&STONE], palette::STONE),
        Art::plain("exit", &[&EXIT], palette::EXIT_OPEN),
        Art::plain("icon_bomb", &[&ICON_BOMB], palette::ICON_BOMB),
        Art::plain("icon_range", &[&ICON_RANGE], palette::ICON_RANGE),
        Art::plain("icon_speed", &[&ICON_SPEED], palette::ICON_SPEED),
        Art::new("life_icon", Budget::FLAT, LIFE_ICON),
    ]
}

/// The hit box of a named piece of art, if it has one: miners and
/// enemies the rules' body (twice [`blast_core::BODY`]), lanterns,
/// pickups, flames and cells a whole cell.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    let body = 2 * blast_core::BODY / blast_core::SUB;
    let cell = blast_core::TILE;
    match name {
        "p1_down" | "p1_up" | "p1_side" | "p2_down" | "p2_up" | "p2_side" | "slime" | "bat"
        | "wisp" => Some((body, body)),
        "spark" | "icon_bomb" | "icon_range" | "icon_speed" | "life_icon" => None,
        _ => Some((cell, cell)),
    }
}
