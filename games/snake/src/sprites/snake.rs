//! The snake, drawn for this game: body pieces on a 14 x 14 box centred
//! on their cell (straight, bent four ways, swollen with a meal, the
//! tail four ways), the necks between cells, and the head facing four
//! ways with its mouth shut or open and its face (eyes and the lit top
//! of the head) open, blinking, pleased or crossed out. Every piece is
//! two layers: the scales (`a` `b` `c` = dark, mid, light) and the lit
//! band or face over them; lit from the top left, so each bend is
//! drawn (not flipped) and the light crosses over where a bend turns
//! away from it. Kept one row per line (no rustfmt).

/// A straight piece, left to right: the scales.
#[rustfmt::skip]
pub const STRAIGHT_H_SCALES: [&str; 14] = [
    "..............",
    "..............",
    "bbbbbbbbbbbbbb",
    "cccccccccccccc",
    "cccccccccccccc",
    "cccbccccccbccc",
    "ccbbbccccbbbcc",
    "ccbbbccccbbbcc",
    "cccbccccccbccc",
    "bbbbbbbbbbbbbb",
    "bbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaa",
    "..............",
    "..............",
];

/// A straight piece, left to right: the lit band.
#[rustfmt::skip]
pub const STRAIGHT_H_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "bbbbbbcccbbbbb",
    "bbbbbbbbbbbbbb",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// A straight piece, top to bottom: the scales.
#[rustfmt::skip]
pub const STRAIGHT_V_SCALES: [&str; 14] = [
    "..bccccccbba..",
    "..bccccccbba..",
    "..bcccbbcbba..",
    "..bccbbbbbba..",
    "..bcccbbcbba..",
    "..bccccccbba..",
    "..bccccccbba..",
    "..bccccccbba..",
    "..bccccccbba..",
    "..bcccbbcbba..",
    "..bccbbbbbba..",
    "..bcccbbcbba..",
    "..bccccccbba..",
    "..bccccccbba..",
];

/// A straight piece, top to bottom: the lit band.
#[rustfmt::skip]
pub const STRAIGHT_V_LIGHT: [&str; 14] = [
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...cb.........",
    "...cb.........",
    "...cb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
];

/// A straight piece swollen with a meal, left to right: the scales.
#[rustfmt::skip]
pub const FULL_H_SCALES: [&str; 14] = [
    "..............",
    "..bbbbbbbbbb..",
    "bbccccccccccbb",
    "cccccccccccccc",
    "cccccccccccccc",
    "cccbccccccbccc",
    "ccbbbccccbbbcc",
    "ccbbbccccbbbcc",
    "cccbccccccbccc",
    "bbccccccccccbb",
    "bbbbbbbbbbbbbb",
    "aabbbbbbbbbbaa",
    "..aaaaaaaaaa..",
    "..............",
];

/// A straight piece swollen with a meal, left to right: the lit band.
#[rustfmt::skip]
pub const FULL_H_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..bbbbbbbbbb..",
    "bbbbbccccbbbbb",
    "bb..........bb",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// A straight piece swollen with a meal, top to bottom: the scales.
#[rustfmt::skip]
pub const FULL_V_SCALES: [&str; 14] = [
    "..bccccccbba..",
    "..bccccccbba..",
    ".bccccbbccbba.",
    ".bcccbbbbcbba.",
    ".bccccbbccbba.",
    ".bccccccccbba.",
    ".bccccccccbba.",
    ".bccccccccbba.",
    ".bccccccccbba.",
    ".bccccbbccbba.",
    ".bcccbbbbcbba.",
    ".bccccbbccbba.",
    "..bccccccbba..",
    "..bccccccbba..",
];

/// A straight piece swollen with a meal, top to bottom: the lit band.
#[rustfmt::skip]
pub const FULL_V_LIGHT: [&str; 14] = [
    "...bb.........",
    "...bb.........",
    "..bb..........",
    "..bb..........",
    "..bb..........",
    "..bc..........",
    "..bc..........",
    "..bc..........",
    "..bc..........",
    "..bb..........",
    "..bb..........",
    "..bb..........",
    "...bb.........",
    "...bb.........",
];

/// A bend joining the right and bottom edges: the scales.
#[rustfmt::skip]
pub const BEND_RD_SCALES: [&str; 14] = [
    "..............",
    "..............",
    "...........bbb",
    "........bbbccc",
    ".......bcccccc",
    "......bccccccc",
    ".....bcccccccc",
    "....bcccbccccc",
    "...bcccbbbcccc",
    "...bcccbbbccbb",
    "...bccccbcbbbb",
    "..bcccccccbbaa",
    "..bccccccbbaa.",
    "..bccccccbba..",
];

/// A bend joining the right and bottom edges: the lit band.
#[rustfmt::skip]
pub const BEND_RD_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "...........bbb",
    "........bbbbbb",
    ".......bcbb...",
    "......bcb.....",
    ".....bbb......",
    "....bbb.......",
    "....bb........",
    "....bb........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
];

/// A bend joining the left and top edges: the scales.
#[rustfmt::skip]
pub const BEND_LU_SCALES: [&str; 14] = [
    "..bccccccbba..",
    ".bbccccccbba..",
    "bbcccccccbba..",
    "ccccbcccbba...",
    "cccbbbccbba...",
    "cccbbbcbbba...",
    "ccccbcbbba....",
    "cccccbbba.....",
    "cccbbbba......",
    "bbbbbba.......",
    "bbbaaa........",
    "aaa...........",
    "..............",
    "..............",
];

/// A bend joining the left and top edges: the lit band.
#[rustfmt::skip]
pub const BEND_LU_LIGHT: [&str; 14] = [
    "...bb.........",
    "...cb.........",
    "..cb..........",
    "bbbb..........",
    "bb............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// A bend joining the bottom and left edges: the scales.
#[rustfmt::skip]
pub const BEND_DL_SCALES: [&str; 14] = [
    "..............",
    "..............",
    "bbb...........",
    "cccbbb........",
    "ccccccb.......",
    "ccccccca......",
    "cccccccba.....",
    "ccccccccba....",
    "cccccccccba...",
    "bccccccccba...",
    "bccccccbcba...",
    "aaccccbbbcba..",
    ".abccccbcbba..",
    "..bccccccbba..",
];

/// A bend joining the bottom and left edges: the lit band.
#[rustfmt::skip]
pub const BEND_DL_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "bbb...........",
    "bbbb..........",
    ".bcb..........",
    "...cb.........",
    "...bb.........",
    "....bb........",
    "....bb........",
    ".....b........",
    "....bb........",
    "...bb.........",
    "...bb.........",
];

/// A bend joining the top and right edges: the scales.
#[rustfmt::skip]
pub const BEND_UR_SCALES: [&str; 14] = [
    "..bccccccbba..",
    "..bccccccbbaa.",
    "..bcccccccccbb",
    "...bcccccccccc",
    "...bcccccccccc",
    "...bcccccccccc",
    "....bcccccbccc",
    ".....acccbbbcc",
    "......abbbbccc",
    ".......abbbbbb",
    "........aaabbb",
    "...........aaa",
    "..............",
    "..............",
];

/// A bend joining the top and right edges: the lit band.
#[rustfmt::skip]
pub const BEND_UR_LIGHT: [&str; 14] = [
    "...bb.........",
    "...bb.........",
    "....bb........",
    ".....bcb....bb",
    "......bcb..bbb",
    "........bbbb..",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// The tail joined on its left, tip to the right: the scales.
#[rustfmt::skip]
pub const TAIL_L_SCALES: [&str; 14] = [
    "..............",
    "..............",
    "bbbbb.........",
    "cccccbbb......",
    "ccccccccbb....",
    "cccbccccccbb..",
    "ccbbbcccccccc.",
    "ccbbbccccccba.",
    "cccbcbbbbbaa..",
    "bbbbbbbbaa....",
    "bbbbbaaa......",
    "aaaaa.........",
    "..............",
    "..............",
];

/// The tail joined on its left, tip to the right: the lit band.
#[rustfmt::skip]
pub const TAIL_L_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "bbbbb.........",
    "bbbbbbbb......",
    ".....bbbbb....",
    "..........bb..",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// The tail joined on its right, tip to the left: the scales.
#[rustfmt::skip]
pub const TAIL_R_SCALES: [&str; 14] = [
    "..............",
    "..............",
    ".........bbbbb",
    "......bbbccccc",
    "....bbcccccccc",
    "..bcccccccbccc",
    ".ccccccccbbbcc",
    ".bcccccccbbbcc",
    "..aabbbbbcbccc",
    "....aabbbbbbbb",
    "......aaabbbbb",
    ".........aaaaa",
    "..............",
    "..............",
];

/// The tail joined on its right, tip to the left: the lit band.
#[rustfmt::skip]
pub const TAIL_R_LIGHT: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    ".........bbbbb",
    "......bbbbbbbb",
    "...bbbbbb.....",
    ".bbb..........",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// The tail joined on its top, tip down: the scales.
#[rustfmt::skip]
pub const TAIL_U_SCALES: [&str; 14] = [
    "..bccccccbba..",
    "..bccccccbba..",
    "..bcccbbcbba..",
    "..bccbbbbbba..",
    "..bcccbbcbba..",
    "...bccccbba...",
    "...bccccbba...",
    "...bccccbba...",
    "....bcccba....",
    "....bcccba....",
    ".....bcca.....",
    ".....bcba.....",
    "......ca......",
    "..............",
];

/// The tail joined on its top, tip down: the lit band.
#[rustfmt::skip]
pub const TAIL_U_LIGHT: [&str; 14] = [
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "....bb........",
    "....bb........",
    "....bb........",
    ".....b........",
    ".....b........",
    "......b.......",
    "......b.......",
    "..............",
    "..............",
];

/// The tail joined on its bottom, tip up: the scales.
#[rustfmt::skip]
pub const TAIL_D_SCALES: [&str; 14] = [
    "..............",
    "......cb......",
    ".....bcca.....",
    ".....ccca.....",
    "....bcccba....",
    "....bcccba....",
    "...bccccbba...",
    "...bccccbba...",
    "...bccccbba...",
    "..bcccbbcbba..",
    "..bccbbbbbba..",
    "..bcccbbcbba..",
    "..bccccccbba..",
    "..bccccccbba..",
];

/// The tail joined on its bottom, tip up: the lit band.
#[rustfmt::skip]
pub const TAIL_D_LIGHT: [&str; 14] = [
    "..............",
    "......b.......",
    "......b.......",
    ".....bb.......",
    ".....b........",
    ".....b........",
    "....bb........",
    "....bb........",
    "....bb........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
];

/// The neck between two cells side by side (4 px wide): the scales.
#[rustfmt::skip]
pub const NECK_H_SCALES: [&str; 14] = [
    "....",
    "....",
    "bbbb",
    "cccc",
    "cccc",
    "cccc",
    "cccc",
    "cccc",
    "cccc",
    "bbbb",
    "bbbb",
    "aaaa",
    "....",
    "....",
];

/// The neck between two cells side by side (4 px wide): the lit band.
#[rustfmt::skip]
pub const NECK_H_LIGHT: [&str; 14] = [
    "....",
    "....",
    "....",
    "bbbb",
    "bbbb",
    "....",
    "....",
    "....",
    "....",
    "....",
    "....",
    "....",
    "....",
    "....",
];

/// The neck between two cells one above the other: the scales.
#[rustfmt::skip]
pub const NECK_V_SCALES: [&str; 4] = [
    "..bccccccbba..",
    "..bccccccbba..",
    "..bccccccbba..",
    "..bccccccbba..",
];

/// The neck between two cells one above the other: the lit band.
#[rustfmt::skip]
pub const NECK_V_LIGHT: [&str; 4] = [
    "...bb.........",
    "...bb.........",
    "...bb.........",
    "...bb.........",
];

/// The head facing right, left, up and down, mouth shut then open: its
/// scales. 16 x 16, the neck on the edge behind it.
#[rustfmt::skip]
pub const HEAD: [[[&str; 16]; 2]; 4] = [
    // right
    [
        [
            "................",
            "......bbbbbb....",
            "....bbccccccbb..",
            "bbbbccccccccccb.",
            "cccccccccccccca.",
            "ccccccccccccccba",
            "ccccccccccccacba",
            "cccccccccccccbaa",
            "cccccccccccccbaa",
            "ccccccccccccacba",
            "bbbbccccccccccba",
            "bbbbbbccccccbba.",
            "aaaabbbbbbbbbba.",
            "....aabbbbbbaa..",
            "......aaaaaa....",
            "................",
        ],
        [
            "................",
            "......bbbbbb....",
            "....bbccccccbb..",
            "bbbbccccccccccb.",
            "cccccccccccccca.",
            "ccccccccccccccba",
            "cccccccccccccaa.",
            "cccccccccccaaaa.",
            "cccccccccccaaaa.",
            "cccccccccccccaa.",
            "bbbbccccccccccba",
            "bbbbbbccccccbba.",
            "aaaabbbbbbbbbba.",
            "....aabbbbbbaa..",
            "......aaaaaa....",
            "................",
        ],
    ],
    // left
    [
        [
            "................",
            "....bbbbbb......",
            "..bbccccccbb....",
            ".bccccccccccbbbb",
            ".bcccccccccccccc",
            "bccccccccccccccc",
            "bccacccccccccccc",
            "aabccccccccccccc",
            "aabccccccccccccc",
            "bccacccccccccccc",
            "acccccccccccbbbb",
            ".bbbccccccbbbbbb",
            ".abbbbbbbbbbaaaa",
            "..aabbbbbbaa....",
            "....aaaaaa......",
            "................",
        ],
        [
            "................",
            "....bbbbbb......",
            "..bbccccccbb....",
            ".bccccccccccbbbb",
            ".bcccccccccccccc",
            "bccccccccccccccc",
            ".aaccccccccccccc",
            ".aaaaccccccccccc",
            ".aaaaccccccccccc",
            ".aaccccccccccccc",
            "acccccccccccbbbb",
            ".bbbccccccbbbbbb",
            ".abbbbbbbbbbaaaa",
            "..aabbbbbbaa....",
            "....aaaaaa......",
            "................",
        ],
    ],
    // up
    [
        [
            ".....bbaaba.....",
            "...bbccaaccba...",
            "..bccccbbccbba..",
            "..bcccaccacbba..",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            "..bccccccccbba..",
            "..bccccccccbba..",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
        ],
        [
            ".....b....a.....",
            "...bbcaaaacba...",
            "..bcccaaaacbba..",
            "..bccccaaccbba..",
            ".bcccccaacccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            "..bccccccccbba..",
            "..bccccccccbba..",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
        ],
    ],
    // down
    [
        [
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "..bccccccccbba..",
            "..bccccccccbba..",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            "..bcccaccacbba..",
            "..bccccbbccbba..",
            "...babbaabbaa...",
            ".....aaaaaa.....",
        ],
        [
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "...bccccccbba...",
            "..bccccccccbba..",
            "..bccccccccbba..",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bccccccccccbba.",
            ".bcccccaacccbba.",
            "..bccccaaccbba..",
            "..bcccaaaacbba..",
            "...babaaaabaa...",
            ".....a....a.....",
        ],
    ],
];

/// The face over [`HEAD`] for each way: the lit top of the head and the
/// eyes open, blinking, pleased (a meal) and crossed out (a crash).
#[rustfmt::skip]
pub const FACE: [[[&str; 16]; 4]; 4] = [
    // right
    [
        [
            "................",
            "................",
            "......bbbccb....",
            "....bbbbcccab...",
            "bbbbbbbbccaa....",
            "bbbbbbb..ca.....",
            "................",
            "................",
            "................",
            "................",
            ".........cc.....",
            "........ccca....",
            "........ccaa....",
            ".........ca.....",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "......bbbbbb....",
            "....bbbbbbbbb...",
            "bbbbbbbbaaaa....",
            "bbbbbbb.........",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "........aaaa....",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "......bbbaab....",
            "....bbbbabbab...",
            "bbbbbbbbb.......",
            "bbbbbbb.........",
            "................",
            "................",
            "................",
            "................",
            ".........aa.....",
            "........a..a....",
            "................",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "......bbabba....",
            "....bbbbbaabb...",
            "bbbbbbbbbaa.....",
            "bbbbbbb.a..a....",
            "................",
            "................",
            "................",
            "................",
            "........a..a....",
            ".........aa.....",
            ".........aa.....",
            "........a..a....",
            "................",
            "................",
        ],
    ],
    // left
    [
        [
            "................",
            "................",
            "....bccbbb......",
            "..bbacccbbbb....",
            "..bbaaccbbbbbbbb",
            ".bbbbac.....bbbb",
            "................",
            "................",
            "................",
            "................",
            ".....cc.........",
            "....accc........",
            "....aacc........",
            ".....ac.........",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "....bbbbbb......",
            "..bbbbbbbbbb....",
            "..bbaaaabbbbbbbb",
            ".bbbbbb.....bbbb",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "....aaaa........",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "....baabbb......",
            "..bbabbabbbb....",
            "..bbbbbbbbbbbbbb",
            ".bbbbbb.....bbbb",
            "................",
            "................",
            "................",
            "................",
            ".....aa.........",
            "....a..a........",
            "................",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "....abbabb......",
            "..bbbaabbbbb....",
            "..bbbaabbbbbbbbb",
            ".bbbabba....bbbb",
            "................",
            "................",
            "................",
            "................",
            "....a..a........",
            ".....aa.........",
            ".....aa.........",
            "....a..a........",
            "................",
            "................",
        ],
    ],
    // up
    [
        [
            "................",
            ".....b..........",
            "...bbb..........",
            "...bbb..........",
            "..baab.....aa...",
            "..caac....caac..",
            "..cccc....cccc..",
            "..bcc......cc...",
            "..bbb...........",
            "..bbb...........",
            "...bb...........",
            "...bb...........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
        ],
        [
            "................",
            ".....b..........",
            "...bbb..........",
            "...bbb..........",
            "..bbab......a...",
            "..bbab......a...",
            "..bbab......a...",
            "..bba.......a...",
            "..bbb...........",
            "..bbb...........",
            "...bb...........",
            "...bb...........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
        ],
        [
            "................",
            ".....b..........",
            "...bbb..........",
            "...bbb..........",
            "..baab.....aa...",
            "..abba....a..a..",
            "..bbbb..........",
            "..bbb...........",
            "..bbb...........",
            "..bbb...........",
            "...bb...........",
            "...bb...........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
        ],
        [
            "................",
            ".....b..........",
            "...bbb..........",
            "...bbb..........",
            "..abba....a..a..",
            "..baab.....aa...",
            "..baab.....aa...",
            "..abba....a..a..",
            "..bbb...........",
            "..bbb...........",
            "...bb...........",
            "...bb...........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
        ],
    ],
    // down
    [
        [
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "...bbb..........",
            "...bbb..........",
            "..bbbb..........",
            "..bbb...........",
            "..bcc......cc...",
            "..cccc....cccc..",
            "..caac....caac..",
            "..baa......aa...",
            "...b............",
            "................",
            "................",
            "................",
        ],
        [
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "...bbb..........",
            "...bbb..........",
            "..bbbb..........",
            "..bbb...........",
            "..bab......a....",
            "..ba.......a....",
            "..ba.......a....",
            "..ba.......a....",
            "...b............",
            "................",
            "................",
            "................",
        ],
        [
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "...bbb..........",
            "...bbb..........",
            "..bbbb..........",
            "..bbb...........",
            "..baa......aa...",
            "..ab.a....a..a..",
            "..bb............",
            "..bb............",
            "...b............",
            "................",
            "................",
            "................",
        ],
        [
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "....bb..........",
            "...bbb..........",
            "...bbb..........",
            "..bbbb..........",
            "..bbb...........",
            "..abba....a..a..",
            "..baa......aa...",
            "..baa......aa...",
            "..ab.a....a..a..",
            "...b............",
            "................",
            "................",
            "................",
        ],
    ],
];
