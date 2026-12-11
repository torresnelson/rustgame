//! Retro8 effect art: explosions in three sizes, debris, sparks, smoke
//! puffs and a wreck's burning tongues. No blends (decision 3): every
//! effect is a hand-drawn frame, an ordered dither or a palette cycle.
//!
//! The blasts share one story, frame for frame, so a small one and a
//! large one read as the same fire: a white star (one frame), a
//! fireball swelling with its white heart high on the left (light from
//! the top left), the widest billows cooling to gold, a ring of fire
//! round the first smoke, the ring thinning and darkening, the smoke
//! with its last embers, and the smoke dithered away. Large (32 x 32)
//! has all eight; medium (24 x 24) skips the thinning ring, small
//! (16 x 16) the first swell too.
//!
//! Each frame is one or two `.abc` layers ([`SpriteLayer`]): the body,
//! and a heart, a ring or embers on top, at most five colours (the
//! `Effect` budget). Reserved bullet hues never appear.
//!
//! The blast, debris, spark and puff rows live in the collection kit
//! (`sandbox_ui::pixel::blast`, moved there bit for bit); this module
//! registers them in Skyfire's palettes and keeps the burn.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1.
//! Palettes in `palette::retro8::fx`; drawn by `game::draw::retro8::fx`.

use super::{Class, Entry};
use crate::palette::retro8::fx as pal;
use sandbox_ui::pixel::SpriteLayer;

/// A blast's sizes: the kit's (`pixel::blast`), whose rows the three
/// blast entries draw.
pub use sandbox_ui::pixel::blast::BlastSize as Size;
use sandbox_ui::pixel::blast::{
    BLAST_L0, BLAST_L1, BLAST_L1_TOP, BLAST_L2, BLAST_L2_TOP, BLAST_L3, BLAST_L3_TOP, BLAST_L4,
    BLAST_L4_TOP, BLAST_L5, BLAST_L5_TOP, BLAST_L6, BLAST_L6_TOP, BLAST_L7, BLAST_M0, BLAST_M1,
    BLAST_M1_TOP, BLAST_M2, BLAST_M2_TOP, BLAST_M3, BLAST_M3_TOP, BLAST_M4, BLAST_M4_TOP, BLAST_M5,
    BLAST_M5_TOP, BLAST_M6, BLAST_S0, BLAST_S1, BLAST_S1_TOP, BLAST_S2, BLAST_S2_TOP, BLAST_S3,
    BLAST_S3_TOP, BLAST_S4, BLAST_S4_TOP, BLAST_S5,
};
pub use sandbox_ui::pixel::blast::{DEBRIS, PUFF, SPARK};

/// The entry of a blast of `size` (the first three of [`ALL`]).
pub const fn entry(size: Size) -> &'static Entry {
    match size {
        Size::Small => &ALL[0],
        Size::Medium => &ALL[1],
        Size::Large => &ALL[2],
    }
}

/// A tongue of fire licking up from a wreck, in four frames: tall,
/// leaning right, split, leaning left. Its light cycles
/// (`palette::retro8::fx::burn`).
#[rustfmt::skip]
pub const BURN: [[&str; 12]; 4] = [
    [
        "....a...",
        "...ab...",
        "...ab...",
        "..abba..",
        "..abca..",
        ".abcca..",
        ".abccba.",
        "abcccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        ".....a..",
        "....ab..",
        "...abb..",
        "...abca.",
        "..abcca.",
        "..abcca.",
        ".abccba.",
        ".abccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        "........",
        "..a..a..",
        "..ba.ab.",
        "..bbabb.",
        ".abccba.",
        ".abccba.",
        "abcccbba",
        "abccccba",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        "..a.....",
        "..ba....",
        "..bba...",
        ".acba...",
        ".accba..",
        ".accba..",
        ".abccba.",
        ".abccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
];

/// The effects family's registry: the three blasts first (in
/// [`Size`] order), then debris, sparks, smoke and the burn.
pub const ALL: &[Entry] = &[
    Entry {
        name: "BLAST_S",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_S0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_S1, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_S1_TOP, pal::FLASH, (4, 4)),
            ],
            &[
                SpriteLayer::new(&BLAST_S2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_S2_TOP, pal::FLASH, (3, 2)),
            ],
            &[
                SpriteLayer::new(&BLAST_S3, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_S3_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_S4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_S4_TOP, pal::BLAST_COOL, (3, 8)),
            ],
            &[SpriteLayer::new(&BLAST_S5, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "BLAST_M",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_M0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_M1, pal::BLAST_HOT, (0, 0)),
                SpriteLayer::new(&BLAST_M1_TOP, pal::FLASH, (8, 8)),
            ],
            &[
                SpriteLayer::new(&BLAST_M2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_M2_TOP, pal::FLASH, (6, 6)),
            ],
            &[
                SpriteLayer::new(&BLAST_M3, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_M3_TOP, pal::FLASH, (6, 5)),
            ],
            &[
                SpriteLayer::new(&BLAST_M4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_M4_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_M5, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_M5_TOP, pal::BLAST_COOL, (5, 12)),
            ],
            &[SpriteLayer::new(&BLAST_M6, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "BLAST_L",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_L0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_L1, pal::BLAST_HOT, (0, 0)),
                SpriteLayer::new(&BLAST_L1_TOP, pal::FLASH, (10, 10)),
            ],
            &[
                SpriteLayer::new(&BLAST_L2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_L2_TOP, pal::FLASH, (8, 8)),
            ],
            &[
                SpriteLayer::new(&BLAST_L3, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_L3_TOP, pal::FLASH, (8, 7)),
            ],
            &[
                SpriteLayer::new(&BLAST_L4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L4_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_L5, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L5_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_L6, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L6_TOP, pal::BLAST_COOL, (6, 10)),
            ],
            &[SpriteLayer::new(&BLAST_L7, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "DEBRIS",
        class: Class::Effect,
        frames: sandbox_ui::layers![pal::DEBRIS; DEBRIS[0], DEBRIS[1], DEBRIS[2], DEBRIS[3]],
        twin: &[],
    },
    Entry {
        name: "SPARK",
        class: Class::Effect,
        frames: sandbox_ui::layers![pal::SPARK; SPARK[0], SPARK[1], SPARK[2]],
        twin: &[],
    },
    Entry {
        name: "PUFF",
        class: Class::Effect,
        frames: sandbox_ui::layers![pal::SMOKE; PUFF[0], PUFF[1], PUFF[2], PUFF[3]],
        twin: &[],
    },
    Entry {
        name: "BURN",
        class: Class::Effect,
        frames: sandbox_ui::layers![pal::BURN; BURN[0], BURN[1], BURN[2], BURN[3]],
        twin: &[],
    },
];

/// Entries still holding a phase 0 script draft: none.
pub const DRAFTS: &[&str] = &[];
