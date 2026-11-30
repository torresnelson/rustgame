//! The Shield art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.

/// A city: three towers of different heights on a shared footing, as
/// wide as the city's reach on the ground, a mast on the tallest.
#[rustfmt::skip]
pub const CITY: [&str; 14] = [
    "..........c...........",
    "..........a...........",
    ".......cccccca........",
    ".......cbbbbba........",
    ".cccccacbbbbba........",
    ".cbbbbacbbbbba........",
    ".cbbbbacbbbbbacccccca.",
    ".cbbbbacbbbbbacbbbbba.",
    ".cbbbbacbbbbbacbbbbba.",
    ".cbbbbacbbbbbacbbbbba.",
    ".cbbbbacbbbbbacbbbbba.",
    ".cbbbbacbbbbbacbbbbba.",
    ".cbbbbacbbbbbacbbbbba.",
    "aaaaaaaaaaaaaaaaaaaaaa",
];

/// The lights in a city's windows, two frames (some go out and on).
#[rustfmt::skip]
pub const WINDOWS: [[&str; 14]; 2] = [
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "........b..c..........",
        "......................",
        "..c.b...c..b..........",
        "......................",
        "..b.....b..c...c.b....",
        "......................",
        "..c.c.....b....b..c...",
        "......................",
        "......................",
        "......................",
    ],
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "........b.............",
        "......................",
        "..c.b...c..b..........",
        "......................",
        "..........c....c......",
        "......................",
        "..c.c...c.b.......c...",
        "......................",
        "......................",
        "......................",
    ],
];

/// A lost city: broken stumps and a heap of rubble.
#[rustfmt::skip]
pub const CITY_RUBBLE: [&str; 14] = [
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "......................",
    "........c.............",
    "........ca............",
    "..c.....ba.......c.a..",
    "..ca...cba......cbaa..",
    ".cba..cbbba....cbbbba.",
    "cbbbaabbbbbaa.cbbbbbba",
    "aaaaaaaaaaaaaaaaaaaaaa",
];

/// A laser battery: a turret on a footing, its barrel pointing up (the
/// barrel's tip is the launch point).
#[rustfmt::skip]
pub const BATTERY: [&str; 10] = [
    ".......cb.......",
    ".......cb.......",
    ".......ca.......",
    ".....ccbbaa.....",
    "....cbb..bba....",
    "...cbbbbbbbba...",
    "..cccccccccccaa.",
    ".cbbbbbbbbbbbbba",
    ".cbbaabbbbaabbba",
    "aaaaaaaaaaaaaaaa",
];

/// A lost battery: a cracked footing and its bent barrel.
#[rustfmt::skip]
pub const BATTERY_RUBBLE: [&str; 10] = [
    "................",
    "................",
    "................",
    "................",
    "...........c....",
    "..........ca....",
    "....c....ca.....",
    "...cba..cba.c...",
    ".cbbbaacbbacbba.",
    "aaaaaaaaaaaaaaaa",
];

/// One bolt left in a battery, shown as a pip under it.
#[rustfmt::skip]
pub const AMMO: [&str; 4] = [
    ".c.",
    "cba",
    "cba",
    "aaa",
];

/// A falling threat's head, pulsing.
#[rustfmt::skip]
pub const HEAD: [[&str; 3]; 2] = [
    [
        ".b.",
        "bcb",
        ".b.",
    ],
    [
        "aba",
        "bcb",
        "aba",
    ],
];

/// A bomber, nose to the right, as wide as its hit circle; its tail light
/// blinks.
#[rustfmt::skip]
pub const BOMBER: [[&str; 7]; 2] = [
    [
        "....cc........",
        "...cbba.......",
        ".ccbbbbbbbcc..",
        "cbbbbbbbbbbbba",
        ".abbbbbbbbbaa.",
        "...abba.......",
        "....aa........",
    ],
    [
        "....cc........",
        "...cbba.......",
        "cccbbbbbbbcc..",
        "cbbbbbbbbbbbba",
        "aabbbbbbbbbaa.",
        "...abba.......",
        "....aa........",
    ],
];

/// A satellite between two solar panels, as wide as its hit circle; its
/// beacon blinks.
#[rustfmt::skip]
pub const SATELLITE: [[&str; 6]; 2] = [
    [
        "....cb....",
        "cbb.ab.cbb",
        "cbbaccabba",
        "abbabbabba",
        "....ab....",
        "....a.....",
    ],
    [
        "....cc....",
        "cbb.ab.cbb",
        "cbbaccabba",
        "abbabbabba",
        "....ab....",
        "....c.....",
    ],
];

/// The crosshair: four corner brackets round a dot.
#[rustfmt::skip]
pub const CROSSHAIR: [&str; 9] = [
    "aa.....aa",
    "a.......a",
    ".........",
    ".........",
    "....a....",
    ".........",
    ".........",
    "a.......a",
    "aa.....aa",
];
