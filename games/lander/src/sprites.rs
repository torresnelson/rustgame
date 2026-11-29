//! The Lander art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.
//!
//! The craft is drawn in layers on one 13 x 13 grid, the box of the
//! hull in `lander_core::HULL` (nose at the top row, feet at the bottom
//! corners), centred on the craft at [`CRAFT_PIVOT`], and turned with it.

/// Where the craft's centre is on its 13 x 13 grid (in letters): the
/// hull runs 6.5 either side and from 7 above to 6 below.
pub const CRAFT_PIVOT: (f32, f32) = (6.5, 7.0);

/// The cabin: an antenna, a domed hull and its shadowed underside.
#[rustfmt::skip]
pub const CABIN: [&str; 13] = [
    "......c......",
    "......b......",
    "....ccbbb....",
    "...cbbbbbba..",
    "..cbbbbbbbba.",
    ".cbbbbbbbbbba",
    ".cbbbbbbbbbba",
    "..aaaaaaaaaa.",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
];

/// The cabin's window.
#[rustfmt::skip]
pub const WINDOW: [&str; 13] = [
    ".............",
    ".............",
    ".............",
    ".............",
    ".....cb......",
    ".....bba.....",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
];

/// The descent stage in gold foil, with the engine bell under it.
#[rustfmt::skip]
pub const STAGE: [&str; 13] = [
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    "...cccbbbb...",
    "...cbbbbba...",
    "....aaaaa....",
    ".....aba.....",
    ".............",
];

/// The landing legs, struts out to a pad at each foot.
#[rustfmt::skip]
pub const LEGS: [&str; 13] = [
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    ".............",
    "..cc.....bb..",
    ".cc.......bb.",
    ".cc.......bb.",
    "cc.........bb",
    "cc.........bb",
];

/// The engine flame under the bell, three flickering frames; its top
/// row sits [`FLAME_TOP`] below the craft's centre.
#[rustfmt::skip]
pub const FLAME: [[&str; 8]; 3] = [
    [
        "..cbc..",
        "..bcb..",
        "..aba..",
        "...a...",
        "...a...",
        ".......",
        ".......",
        ".......",
    ],
    [
        ".acbca.",
        "..bcb..",
        "..bcb..",
        "..aba..",
        "...b...",
        "...a...",
        "...a...",
        ".......",
    ],
    [
        "..cbc..",
        ".abcba.",
        "..bcb..",
        "..aba..",
        "...a...",
        "...a...",
        ".......",
        "...a...",
    ],
];
pub const FLAME_TOP: f32 = 5.0;

/// The planet's land and clouds, laid over a 24 px lit sphere.
#[rustfmt::skip]
pub const LAND: [&str; 24] = [
    "........................",
    "........................",
    ".........cccc...........",
    ".......cccc.............",
    "......bbb...............",
    ".....bbbbb......bb......",
    "....bbbbbbb....bbbb.....",
    "....bbbbbbbb...bbb......",
    "...bbbbbbbb.....b.......",
    "...bbbbbbb..............",
    "....bbbbb.......cc......",
    ".....bbbb.....cccc......",
    "......bbb...............",
    "......bbbb.........aa...",
    ".......bbb........aaaa..",
    ".......bb.........aaaa..",
    "........b..........aaa..",
    ".....cc.............a...",
    "...cccc.................",
    "...............aa.......",
    "..............aaa.......",
    "........................",
    "........................",
    "........................",
];

/// A crater in the ground: the shadowed bowl, its lit far wall.
#[rustfmt::skip]
pub const CRATER: [&str; 4] = [
    "...aaaaa...",
    ".aaaaaaaab.",
    "aaaaaaaabcc",
    ".abbbcccc..",
];
#[rustfmt::skip]
pub const CRATER_SMALL: [&str; 3] = [
    ".aaaaa.",
    "aaaaabc",
    ".bcccc.",
];

/// A beacon lamp on its post, beside a pad: the lamp lit (on) or dark.
#[rustfmt::skip]
pub const BEACON: [[&str; 6]; 2] = [
    [
        ".cb.",
        "cbba",
        ".ba.",
        "..a.",
        "..a.",
        ".aaa",
    ],
    [
        ".aa.",
        "aaaa",
        ".aa.",
        "..a.",
        "..a.",
        ".aaa",
    ],
];

/// Dust blown off the ground by the engine, two frames.
#[rustfmt::skip]
pub const DUST: [[&str; 4]; 2] = [
    [
        "..bb....",
        ".bccb.b.",
        "bbcbbbb.",
        "........",
    ],
    [
        "...b..b.",
        ".bbcb...",
        "bcccbbb.",
        "........",
    ],
];

/// A small craft for the CRAFT box and the legend.
#[rustfmt::skip]
pub const ICON: [&str; 8] = [
    "...cb...",
    "..cbba..",
    ".cbbbba.",
    "..aaaa..",
    ".c.bb.b.",
    "c......b",
    "c......b",
    "........",
];
