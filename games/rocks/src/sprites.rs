//! The Rocks art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! The ship is drawn nose up here and turned to its heading when drawn.
//! The rocks have no rows: they are shaded from their outline in the
//! rules (see `game::draw`). Kept one row per line (no rustfmt) so they
//! read as pictures.

/// The ship, nose up: an arrowhead with a dark glass cockpit and panel
/// lines on its swept wings. Its middle is between columns 7 and 8 and
/// rows 9 and 10.
#[rustfmt::skip]
pub const SHIP: [&str; 20] = [
    ".......cb.......",
    ".......cb.......",
    "......ccba......",
    "......cbba......",
    ".....ccaaba.....",
    ".....cacaba.....",
    ".....cbaaba.....",
    "....ccbbbbba....",
    "....cbbbbbba....",
    "...ccbbccbbba...",
    "...cbbbbbbbba...",
    "..ccbbbbbbbbba..",
    "..cbbcbbbbabba..",
    ".ccbbcbbbbabbba.",
    ".cbbbcbbbbabbba.",
    "ccbbbbbaabbbbbba",
    "cbbbbba..abbbbba",
    "cbbba......abbba",
    "cba..........aba",
    "ca............aa",
];

/// The thrust flame (two frames), drawn under the ship from its row 15
/// so it shows through the notch in the tail.
#[rustfmt::skip]
pub const FLAME: [[&str; 8]; 2] = [
    [
        "................",
        ".......cb.......",
        "......bccb......",
        "......bccb......",
        ".......cb.......",
        ".......ab.......",
        ".......a........",
        "................",
    ],
    [
        "................",
        ".......cb.......",
        ".......cb.......",
        "......abba......",
        ".......ba.......",
        "................",
        "................",
        "................",
    ],
];

/// Where the flame's top-left sits on the ship's rows.
pub const FLAME_ROW: i32 = 15;

/// A ship left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "...c...",
    "..cba..",
    "..cab..",
    ".cbbba.",
    "cbbbbba",
    "cba.cba",
    "a.....a",
];
