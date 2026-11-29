//! The Defend art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures.

/// A dome: a glass half disc as wide as its hit radius both ways, with
/// navy ribs and a ring, sitting on its plinth on the ground.
#[rustfmt::skip]
pub const DOME: [&str; 10] = [
    ".......ccbbba.......",
    ".....ccbbbabbba.....",
    "...ccbbbbabbbbbba...",
    "..cbbbbbbabbbbbbba..",
    "..aaaaaaaaaaaaaaaa..",
    ".cbbbbbbbabbbbbbbba.",
    ".cbbbbbbbabbbbbbbba.",
    "cbbbbbbbbabbbbbbbbba",
    "aaaaaaaaaaaaaaaaaaaa",
    "abbbbbbbbbbbbbbbbbba",
];

/// The lights in a dome's windows, two frames (some go out and on).
#[rustfmt::skip]
pub const WINDOWS: [[&str; 10]; 2] = [
    [
        "....................",
        "....................",
        "....................",
        ".....b......c.......",
        "....................",
        "...bc...cb....cb....",
        "...bb...bb....bb....",
        "....................",
        "....................",
        "....................",
    ],
    [
        "....................",
        "....................",
        "....................",
        ".....c......b.......",
        "....................",
        "...bc.........cb....",
        "...bb.........bb....",
        "....................",
        "....................",
        "....................",
    ],
];

/// A lost dome: a heap of broken glass and ribs.
#[rustfmt::skip]
pub const DOME_RUBBLE: [&str; 10] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".........c..........",
    "....c...cba....c....",
    "...cba.cbbba..cba...",
    "..cbbbacbbbbacbbba..",
    ".abbbbaabbbbaabbbaa.",
];

/// A launch tower: a steel lattice with its launch rail on top (the rail's
/// tip is the launch point).
#[rustfmt::skip]
pub const TOWER: [&str; 12] = [
    ".......cb.......",
    ".......cb.......",
    "......cbba......",
    "......cbba......",
    ".....cbaaba.....",
    ".....cabbaa.....",
    "....cbaaaaba....",
    "....cabbbbaa....",
    "...cbaaaaaaba...",
    "..ccbbbbbbbbba..",
    ".cbbbabbbbabbba.",
    "aaaaaaaaaaaaaaaa",
];

/// A lost tower: a twisted stump.
#[rustfmt::skip]
pub const TOWER_RUBBLE: [&str; 12] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "........c.......",
    ".......cba......",
    "....c..cbba.....",
    "...cba.cbbba.c..",
    "..cbbbacbbbbcba.",
    "aaaaaaaaaaaaaaaa",
];

/// One interceptor in a tower's rack.
#[rustfmt::skip]
pub const AMMO: [&str; 4] = [
    ".c",
    "cb",
    "cb",
    "aa",
];

/// A threat's glowing head, pulsing (drawn centred on it).
#[rustfmt::skip]
pub const HEAD: [[&str; 5]; 2] = [
    [
        ".aba.",
        "abcba",
        "bcccb",
        "abcba",
        ".aba.",
    ],
    [
        ".....",
        ".bcb.",
        ".ccc.",
        ".bcb.",
        ".....",
    ],
];

/// A drone: a small saucer as wide as its hit circle, its band of lights
/// running (two frames).
#[rustfmt::skip]
pub const DRONE: [[&str; 8]; 2] = [
    [
        "....cbba....",
        "...cbccba...",
        ".ccbbbbbbaa.",
        "cbbbbbbbbbba",
        "acaacaacaaca",
        ".abbbbbbbba.",
        "..a......a..",
        "............",
    ],
    [
        "....cbba....",
        "...cbccba...",
        ".ccbbbbbbaa.",
        "cbbbbbbbbbba",
        "aacaacaacaaa",
        ".abbbbbbbba.",
        "...a....a...",
        "............",
    ],
];

/// The crosshair (white, drawn centred on the aim).
#[rustfmt::skip]
pub const CROSSHAIR: [&str; 11] = [
    ".....c.....",
    ".....c.....",
    ".....c.....",
    "...........",
    "...........",
    "ccc.....ccc",
    "...........",
    "...........",
    ".....c.....",
    ".....c.....",
    ".....c.....",
];
