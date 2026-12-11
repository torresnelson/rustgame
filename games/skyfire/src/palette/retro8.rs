//! The retro 8-bit look's sub-palettes (`plans/claude/skyfire-retro8.md`):
//! one module per art family, so each phase 1 family agent owns its own
//! file. Every sub-palette is `[dark, mid, light]` of the 43 master
//! colours (`sandbox_ui::pixel::palette::MASTER`, decision 6: no new
//! colours, no hi-bit ramp steps); `game::tests::retro8` checks it.
//!
//! The phase 0 base is the 15d6c57 set (the last 8-bit palettes),
//! regrouped by family; the families tune them in phase 1.

// Some sub-palettes wait for the phase 1 family that draws with them
// (the tests read all of them).
#![cfg_attr(not(test), allow(dead_code))]

pub mod bosses;
pub mod cast;
pub mod field;
pub mod fx;
pub mod marks;
pub mod scene;
pub mod screens;
