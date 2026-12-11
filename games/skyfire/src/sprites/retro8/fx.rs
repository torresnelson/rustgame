//! Retro8 effect art: explosion frames (S, M and L to come), debris,
//! sparks, smoke puffs. No blends (decision 3): every effect is a
//! hand-drawn frame, a dither or a palette cycle.
//!
//! The phase 0 base is the toolkit's 8-bit blast (`pixel::blast::BLAST`,
//! five frames, 16 x 16; 15d6c57 drew it at scale 1 and 2), copied here
//! so the effects family owns and grows it (6 to 8 frames, decision 7).
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1.
//! Palettes in `palette::retro8::fx`; drawn by `game::draw::retro8::fx`.

use super::{Class, Entry};
use crate::palette::retro8::fx as pal;

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

/// An explosion 16 x 16 in five frames, drawn in two-pixel blocks: flash,
/// fireball, burst, break-up, smoke.
#[rustfmt::skip]
pub const BLAST: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        "................",
        "................",
        "....bbccccbb....",
        "....bbccccbb....",
        "....cccccccc....",
        "....cccccccc....",
        "....cccccccc....",
        "....cccccccc....",
        "....bbccccbb....",
        "....bbccccbb....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "......aa........",
        "......aa........",
        "..aabbbbbbbb....",
        "..aabbbbbbbb....",
        "..bbbbccccbbbbaa",
        "..bbbbccccbbbbaa",
        "..bbccccccccbbaa",
        "..bbccccccccbbaa",
        "aabbccccccccbbaa",
        "aabbccccccccbbaa",
        "aabbbbccccbbbbaa",
        "aabbbbccccbbbbaa",
        "..aabbbbbbbb....",
        "..aabbbbbbbb....",
        "......aaaaaa....",
        "......aaaaaa....",
    ],
    [
        "......aa..aa....",
        "......aa..aa....",
        "..aabbbbbbbbaa..",
        "..aabbbbbbbbaa..",
        "..bbbbbbbbbbbbaa",
        "..bbbbbbbbbbbbaa",
        "..bbbbccccbbbb..",
        "..bbbbccccbbbb..",
        "aabbbbccccbbbbaa",
        "aabbbbccccbbbbaa",
        "..bbbbbbbbbbbbaa",
        "..bbbbbbbbbbbbaa",
        "....bbbbbbbbaa..",
        "....bbbbbbbbaa..",
        "....aa..aa......",
        "....aa..aa......",
    ],
    [
        "....aa..aaaa....",
        "....aa..aaaa....",
        "......bbbb..aa..",
        "......bbbb..aa..",
        "....bbbbbbbb..aa",
        "....bbbbbbbb..aa",
        "aabbbb......bb..",
        "aabbbb......bb..",
        "..bbbb......bbaa",
        "..bbbb......bbaa",
        "....bb..bbbbaaaa",
        "....bb..bbbbaaaa",
        "....aabbbb..aa..",
        "....aabbbb..aa..",
        "....aa..........",
        "....aa..........",
    ],
    [
        "....aa..........",
        "....aa..........",
        "aaaa........aa..",
        "aaaa........aa..",
        "aa..............",
        "aa..............",
        "..............aa",
        "..............aa",
        "..............aa",
        "..............aa",
        "................",
        "................",
        "aaaa........aa..",
        "aaaa........aa..",
        "..aaaa......aa..",
        "..aaaa......aa..",
    ],
];

/// The frames of [`BLAST`] drawn in the hot palette; the rest cool.
pub const HOT_FRAMES: usize = 3;

/// The effects family's registry.
pub const ALL: &[Entry] = &[Entry {
    name: "BLAST",
    class: Class::Effect,
    frames: &[
        &[sandbox_ui::pixel::SpriteLayer::new(
            &BLAST[0],
            pal::BLAST_HOT,
            (0, 0),
        )],
        &[sandbox_ui::pixel::SpriteLayer::new(
            &BLAST[1],
            pal::BLAST_HOT,
            (0, 0),
        )],
        &[sandbox_ui::pixel::SpriteLayer::new(
            &BLAST[2],
            pal::BLAST_HOT,
            (0, 0),
        )],
        &[sandbox_ui::pixel::SpriteLayer::new(
            &BLAST[3],
            pal::BLAST_COOL,
            (0, 0),
        )],
        &[sandbox_ui::pixel::SpriteLayer::new(
            &BLAST[4],
            pal::BLAST_COOL,
            (0, 0),
        )],
    ],
    twin: &[],
}];

/// Entries still holding a phase 0 script draft (none: the blast is the
/// toolkit's 8-bit art).
pub const DRAFTS: &[&str] = &[];
