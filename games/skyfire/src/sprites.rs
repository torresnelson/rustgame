//! The Skyfire art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Animated ones have two or more frames. Kept one row per line (no
//! rustfmt) so they read as pictures.
//!
//! The hi-bit look redraws them at twice the density, sprite by sprite,
//! as ramp art: [`hibit_field`] (ship, shots, bullets),
//! [`hibit_cast`] (enemies, pods, icons), [`hibit_bosses`] (hulls,
//! parts, damage), [`hibit_late`] (round sixteen's late kinds and
//! wardens) and [`hibit_marks`] (its HUD and card marks).

pub mod hibit_bosses;

pub mod hibit_cast;

pub mod hibit_field;
pub mod hibit_late;
pub mod hibit_marks;
pub mod hibit_scene;

/// An item pod left by a fallen boss: an open cradle the item floats in,
/// with lights along its keel (`c`, in the colour of the item's quality).
#[rustfmt::skip]
pub const POD: [&str; 16] = [
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cbb..........bba",
    "cbbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    ".bcbbcbbcbbcbba.",
    "..abbbbbbbbbba..",
    "...aaaaaaaaaa...",
    "......abba......",
];

/// A dock's exit beacon: a landing ring, its core blinking.
#[rustfmt::skip]
pub const BEACON: [[&str; 16]; 2] = [
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...ccaa...ba.",
        "cba..cbbbba..aba",
        "cb...cbbbba...ba",
        "cb...cbbbba...ba",
        "cba..cbbbba..aba",
        ".cb...ccaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...aaaa...ba.",
        "cba..abbbba..aba",
        "cb...abbbba...ba",
        "cb...abbbba...ba",
        "cba..abbbba..aba",
        ".cb...aaaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
];
