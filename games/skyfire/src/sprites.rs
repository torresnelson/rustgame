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
//! wardens), [`hibit_marks`] (its HUD and card marks) and [`hibit_r17`]
//! (round seventeen's plate lamp, armour pips and surge band).
//!
//! The retro 8-bit look (`plans/claude/skyfire-retro8.md`) draws from
//! [`retro8`]: layered `.abc` art, one module per family, restored from
//! the last 8-bit set and redrawn by the phase 1 families.

pub mod hibit_bosses;

pub mod hibit_cast;

pub mod hibit_field;
pub mod hibit_late;
pub mod hibit_marks;
pub mod hibit_r17;
pub mod hibit_scene;
pub mod retro8;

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
