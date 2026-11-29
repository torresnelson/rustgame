//! The Pinball art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one table pixel each, lit from the top left.
//! Round pieces (bumpers, the shuttle, the ball) are lit spheres from
//! `sandbox_ui::pixel::sphere` at their hit radius; the walls are chrome
//! rails along `pinball_core::WALLS`. Kept one row per line (no rustfmt)
//! so they read as pictures.

/// A rollover lamp under each top lane (its hit band is the lane).
#[rustfmt::skip]
pub const LAMP: [&str; 9] = [
    "..aaaaa..",
    ".abccbba.",
    "abccbbbba",
    "abcbbbbba",
    "abbbbbbba",
    "abbbbbbaa",
    "abbbbbaaa",
    ".aabbaaa.",
    "..aaaaa..",
];

/// A drop target standing in the left wall, its face to the right
/// (5 x 20, one stretch of `pinball_core::TARGETS`).
#[rustfmt::skip]
pub const TARGET: [&str; 20] = [
    "ccccc",
    "cbbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "aaaac",
    "cccbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "abbbc",
    "aaaaa",
];

/// A printed insert under the glass, lit from below: the multiplier
/// lamps and the ball save.
#[rustfmt::skip]
pub const INSERT: [&str; 10] = [
    "..cccccccccccc..",
    ".cbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    ".abbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
];

/// An arrow insert pointing up the table (under each lane) or, turned,
/// at a drop target.
#[rustfmt::skip]
pub const ARROW: [&str; 10] = [
    "....c....",
    "...cbb...",
    "..cbbba..",
    ".cbbbbba.",
    "cbbbbbbba",
    "aaabbbaaa",
    "..cbbba..",
    "..cbbba..",
    "..cbbba..",
    "..aaaaa..",
];
#[rustfmt::skip]
pub const ARROW_LEFT: [&str; 9] = [
    "....ca....",
    "...cba....",
    "..cbbacccc",
    ".cbbbbbbba",
    "cbbbbbbbba",
    ".abbbbbbba",
    "..abbaaaaa",
    "...aba....",
    "....aa....",
];

/// The chevrons up the plunger lane, lit in a chase while a ball waits.
#[rustfmt::skip]
pub const CHEVRON: [&str; 5] = [
    "....cb....",
    "...cbba...",
    "..cba.ba..",
    ".cba...ba.",
    "cba.....ba",
];

/// The star on a bumper's cap.
#[rustfmt::skip]
pub const STAR: [&str; 7] = [
    "...c...",
    "...c...",
    "ccbbbcc",
    ".cbbbc.",
    "..bab..",
    ".ba.ab.",
    "a.....a",
];

/// The shuttle's arrows, showing which way it slides.
#[rustfmt::skip]
pub const SLIDE: [&str; 5] = [
    "..c..c",
    ".cb.cb",
    "cba.ba",
    ".ab.ab",
    "..a..a",
];

/// Small stars printed on the playfield.
#[rustfmt::skip]
pub const PRINT_STAR: [&str; 5] = [
    "..c..",
    "..b..",
    "cbabc",
    "..b..",
    "..c..",
];

/// A ball left, in the BALL box.
#[rustfmt::skip]
pub const BALL_ICON: [&str; 7] = [
    "..bbb..",
    ".bccbba",
    "bccbbba",
    "bcbbbba",
    "bbbbbaa",
    ".bbbaa.",
    "..aaa..",
];
