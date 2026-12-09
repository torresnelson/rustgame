//! The hi-bit scene's inks (`plans/claude/ui/skyfire-hibit-look.md`,
//! sections 3 and 6): the sky's line colours by mood, the panels' and
//! plates' fills, each named for its role.
//!
//! The sky and the fills are the era's line colours: a few 15-bit stops,
//! one colour a fine row between them (`backdrop::smooth_rows`), never
//! brighter than SKY step 3 (the backdrop's ceiling for the sky).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::SKY;

/// The calm sky, top to bottom: SKY step 3 down to step 0 (the old
/// four bands, now one colour a fine row).
pub const SKY_CALM: [Rgb; 5] = [SKY[3], (16, 16, 49), SKY[2], SKY[1], SKY[0]];
/// Tense (danger 3 to 5): the top turns violet.
pub const SKY_TENSE: [Rgb; 5] = [(33, 8, 57), (24, 8, 49), (16, 8, 41), SKY[1], (8, 0, 8)];
/// Hot (6 to 8): wine through the middle.
pub const SKY_HOT: [Rgb; 5] = [
    (41, 8, 33),
    (33, 8, 33),
    (24, 0, 24),
    (16, 0, 16),
    (8, 0, 8),
];
/// Fury (9 and 10): an ember top over a wine field.
pub const SKY_FURY: [Rgb; 5] = [(49, 8, 0), (41, 8, 16), (33, 0, 16), (16, 0, 8), (8, 0, 0)];

/// A panel's fill, top to bottom: SKY step 1 to step 0, smooth (DIM
/// text keeps 4.5:1 on every row: SKY step 2 would not).
pub const PANEL: [Rgb; 2] = [SKY[1], SKY[0]];
