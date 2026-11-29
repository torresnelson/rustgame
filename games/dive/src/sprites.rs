//! The Dive sprites, drawn for this game: one string per row, `#` in the
//! sprite's colour, `o` in its accent colour, `.` clear; each cell `PX`
//! field pixels square. Enemies have two frames: wing beats. Kept one row
//! per line (no rustfmt) so they read as pictures.

/// The two bottom rows: a glowing moth, wings open and folded.
#[rustfmt::skip]
pub const MOTH: [[&str; 8]; 2] = [
    [
        ".#....#.",
        "..#..#..",
        "#..oo..#",
        "##.##.##",
        "########",
        ".#.##.#.",
        "#..##..#",
        "...##...",
    ],
    [
        ".#....#.",
        "..#..#..",
        "...oo...",
        "#.####.#",
        "########",
        "##.##.##",
        "...##...",
        "...##...",
    ],
];

/// The second row: a wasp with a striped body.
#[rustfmt::skip]
pub const WASP: [[&str; 8]; 2] = [
    [
        "#..##..#",
        "##.##.##",
        ".######.",
        "..#oo#..",
        "..####..",
        "..#oo#..",
        "...##...",
        "...##...",
    ],
    [
        "...##...",
        ".#.##.#.",
        "########",
        "..#oo#..",
        "..####..",
        "..#oo#..",
        "...##...",
        "...##...",
    ],
];

/// The top row: a horned beetle commander with glowing eyes.
#[rustfmt::skip]
pub const BEETLE: [[&str; 8]; 2] = [
    [
        "#.#..#.#",
        ".#.##.#.",
        ".######.",
        "##o##o##",
        "########",
        "#.####.#",
        ".#.##.#.",
        "#......#",
    ],
    [
        "#.#..#.#",
        ".#.##.#.",
        ".######.",
        "##o##o##",
        "########",
        "#.####.#",
        "#..##..#",
        ".#....#.",
    ],
];

/// The player's ship, its cockpit in the accent colour.
#[rustfmt::skip]
pub const SHIP: [&str; 8] = [
    "...##...",
    "...##...",
    "..####..",
    "..#oo#..",
    ".######.",
    "########",
    "##.##.##",
    "#..##..#",
];

/// A burst where something was hit.
#[rustfmt::skip]
pub const BURST: [&str; 8] = [
    "#..#...#",
    ".#.#..#.",
    "...o.#..",
    "##.oo...",
    "...oo.##",
    "..#.o...",
    ".#..#.#.",
    "#...#..#",
];
