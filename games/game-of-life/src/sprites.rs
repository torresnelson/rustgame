//! The Game of Life art, drawn for this game. Sprites are rows of
//! palette letters: `.` clear, `a` `b` `c` the sprite's three colours
//! (dark, mid, light; see `palette`), one board pixel each, lit from the
//! top left. A cell is 10 x 10, inside its 12 x 12 slot, so a pixel of
//! board shows round every cell. Kept one row per line (no rustfmt) so
//! they read as pictures.

/// A live cell: a rounded glowing bead with a highlight at the top left.
#[rustfmt::skip]
pub const CELL: [&str; 10] = [
    "..aaaaaa..",
    ".acccbbba.",
    "accbbbbbba",
    "acbbbbbbba",
    "abbbbbbbba",
    "abbbbbbbba",
    "abbbbbbbba",
    "abbbbbbbaa",
    ".abbbbbaa.",
    "..aaaaaa..",
];

/// The afterglow of a dead cell, shrinking as it fades: the first
/// generation after it died, then the second.
#[rustfmt::skip]
pub const GLOW: [[&str; 10]; 2] = [
    [
        "..........",
        "..........",
        "...aaaa...",
        "..abbbba..",
        "..abcbba..",
        "..abbbba..",
        "..abbbba..",
        "...aaaa...",
        "..........",
        "..........",
    ],
    [
        "..........",
        "..........",
        "..........",
        "....aa....",
        "...abba...",
        "...abba...",
        "....aa....",
        "..........",
        "..........",
        "..........",
    ],
];

/// A pad where two bold grid lines cross (centred on the crossing).
#[rustfmt::skip]
pub const PAD: [&str; 3] = [
    "aba",
    "bcb",
    "aba",
];
