//! Retro8 field art: the fighter (5 bank poses), its flame, the enemy
//! pellets and mines, the HOUND darts, the shield's shards.
//!
//! Owner: F1 (field), `plans/claude/skyfire-retro8.md` phase 1. Palettes
//! in `palette::retro8::field`; drawn by `game::draw::retro8::field`.
//! The FAN and RAY bolts are drawn as bars there, not sprites.

use super::{Class, Entry};
use crate::palette::retro8::field as pal;
use crate::sprites::{hibit_field, hibit_scene};

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

/// The fighter, nose up, level.
#[rustfmt::skip]
pub const SHIP: [&str; 16] = [
    ".......cb.......",
    ".......cb.......",
    "......ccbb......",
    "......caab......",
    "......caab......",
    ".c....cbab....b.",
    ".c...ccbbbb...b.",
    ".cb..cbbbbbb..bb",
    ".cb.cbbaabbbb.bb",
    ".cbcbbbaabbbbbbb",
    "cbbbbcbbbbbbbbba",
    "cbaabbbbbbbaabba",
    ".ab.abbbbbba.ba.",
    "....cbbaabba....",
    "....caa..aaa....",
    ".....a....a.....",
];

/// The fighter banking left and right.
#[rustfmt::skip]
pub const SHIP_BANK: [[&str; 16]; 2] = [
    [
        "......cb........",
        "......cb........",
        ".....ccbb.......",
        ".....caab.......",
        ".....caab.......",
        "..c..cbab.....b.",
        "..c.ccbbbb....b.",
        "..cbcbbbbbb...bb",
        "..cbbbaabbbb..bb",
        "..cbbbaabbbbbbbb",
        ".cbbcbbbbbbbbbba",
        ".caabbbbbbbaabba",
        "..a.abbbbbba.ba.",
        "...cbbaabba.....",
        "...caa..aaa.....",
        "....a....a......",
    ],
    [
        "........cb......",
        "........cb......",
        ".......cbbb.....",
        ".......caab.....",
        ".......caab.....",
        ".c.....cabb..c..",
        ".c....cbbbbb.c..",
        "cb...cbbbbbbbb..",
        "cb..cbbbaabbbb..",
        "cbbbbbbbaabbbb..",
        "abbbbbbbbbbbbbb.",
        "abbaabbbbbbbaab.",
        ".ab.abbbbbba.a..",
        ".....abbaabbb...",
        ".....aaa..aab...",
        "......a....a....",
    ],
];

/// The engine flames under the fighter (two frames).
#[rustfmt::skip]
pub const FLAME: [[&str; 4]; 2] = [
    [
        "....bcb..bcb....",
        "....aba..aba....",
        ".....a....a.....",
        "................",
    ],
    [
        "....bcb..bcb....",
        "....bcb..bcb....",
        "....aba..aba....",
        ".....a....a.....",
    ],
];

/// An enemy bullet: a round glowing pellet (two frames).
#[rustfmt::skip]
pub const PELLET: [[&str; 6]; 2] = [
    [
        ".aaaa.",
        "abbbba",
        "abccba",
        "abccba",
        "abbbba",
        ".aaaa.",
    ],
    [
        ".aaaa.",
        "acccca",
        "acccca",
        "acccca",
        "acccca",
        ".aaaa.",
    ],
];

/// A HOUND dart flying up: a chevron head on a 2 px stem, as tall as
/// its hit box and centred on it (the head is drawing only). Flipped top
/// to bottom it flies down.
#[rustfmt::skip]
pub const HOUND_UP: [&str; 8] = [
    ".cc.",
    "cbba",
    "b..a",
    ".ba.",
    ".ba.",
    ".ba.",
    ".ba.",
    ".aa.",
];

/// A HOUND dart flying up and right (flipped for the other diagonals).
#[rustfmt::skip]
pub const HOUND_SLANT: [&str; 6] = [
    "..cccc",
    "...bca",
    "..bb.a",
    ".bba.a",
    "bba...",
    "ba....",
];

/// A HOUND dart flying right (flipped, it flies left).
#[rustfmt::skip]
pub const HOUND_SIDE: [&str; 4] = [
    ".....cc.",
    "bbbbb.bc",
    "aaaaa.ba",
    ".....aa.",
];

/// A mine: a spiked ball, its core blinking (unlike a round pellet).
#[rustfmt::skip]
pub const MINE: [[&str; 6]; 2] = [
    [
        "a.bb.a",
        ".abba.",
        "bbccbb",
        "bbccbb",
        ".abba.",
        "a.bb.a",
    ],
    [
        "a.bb.a",
        ".abba.",
        "bbaabb",
        "bbaabb",
        ".abba.",
        "a.bb.a",
    ],
];

// Script drafts (phase 0): placeholders until the family redraws
// them by hand; each is named in `DRAFTS`.

/// Script draft (phase 0) of the hi-bit `SHIP`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
/// Hard left and hard right (its poses 0 and 4).
#[rustfmt::skip]
pub const SHIP_HARD: [[&str; 16]; 2] = [
    [
        "......cc........",
        "......cc........",
        "......cb........",
        ".....cbbc.......",
        ".....cbab.......",
        "..c.cbcbac...c..",
        "..c.cbbbac...c..",
        "..bbbbbbacc..c..",
        "..bbbcccbccc.c..",
        "..bbbcccbccccc..",
        "..bbbcccbccccc..",
        "..bbbbcbbbbbbc..",
        "..bccbcbbbc..a..",
        "...cbbbbabb.....",
        "...bba..aab.....",
        "....a....a......",
    ],
    [
        "........cc......",
        "........cc......",
        "........cb......",
        ".......cbbc.....",
        ".......cbab.....",
        "..c...cbcbac.c..",
        "..c...cbbbac.c..",
        "..c..ccbbbabbb..",
        "..c.ccccccbbbb..",
        "..ccccccccbbbb..",
        "..ccccccccbbbb..",
        "..cccccbcbbaab..",
        "..b..ccbcbbbca..",
        ".....cbbbbabb...",
        ".....bba..aab...",
        "......a....a....",
    ],
];

/// Script draft (phase 0) of the hi-bit `SHARD`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SHIELD_SHARD: [[&str; 3]; 4] = [
    [
        "cc.",
        "cbb",
        ".ba",
    ],
    [
        "ccb",
        "cba",
        "...",
    ],
    [
        ".cc",
        "bcb",
        "ba.",
    ],
    [
        ".c.",
        "cbb",
        ".ba",
    ],
];

/// The fighter's five poses, hard left to hard right: `lean + 2`.
pub const SHIP_POSES: [&[&str]; 5] = [
    &SHIP_HARD[0],
    &SHIP_BANK[0],
    &SHIP,
    &SHIP_BANK[1],
    &SHIP_HARD[1],
];

/// The field family's registry.
pub const ALL: &[Entry] = &[
    Entry {
        name: "SHIP",
        class: Class::Ship,
        frames: plain!(pal::SHIP; SHIP_HARD[0], SHIP_BANK[0], SHIP, SHIP_BANK[1], SHIP_HARD[1]),
        twin: &[
            &hibit_field::SHIP[0],
            &hibit_field::SHIP[1],
            &hibit_field::SHIP[2],
            &hibit_field::SHIP[3],
            &hibit_field::SHIP[4],
        ],
    },
    Entry {
        name: "FLAME",
        class: Class::Effect,
        frames: plain!(pal::FLAME; FLAME[0], FLAME[1]),
        twin: &[&hibit_field::FLAME[0], &hibit_field::FLAME[1]],
    },
    Entry {
        name: "PELLET",
        class: Class::Bullet,
        frames: plain!(pal::PELLET; PELLET[0], PELLET[1]),
        twin: &[&hibit_field::PELLET[0], &hibit_field::PELLET[1]],
    },
    Entry {
        name: "MINE",
        class: Class::Bullet,
        frames: plain!(pal::MINE; MINE[0], MINE[1]),
        twin: &[&hibit_field::MINE[0], &hibit_field::MINE[1]],
    },
    Entry {
        name: "HOUND_UP",
        class: Class::Shot,
        frames: plain!(pal::HOUND; HOUND_UP),
        twin: &[&hibit_field::HOUND_UP],
    },
    Entry {
        name: "HOUND_SLANT",
        class: Class::Shot,
        frames: plain!(pal::HOUND; HOUND_SLANT),
        twin: &[&hibit_field::HOUND_SLANT],
    },
    Entry {
        name: "HOUND_SIDE",
        class: Class::Shot,
        frames: plain!(pal::HOUND; HOUND_SIDE),
        twin: &[&hibit_field::HOUND_SIDE],
    },
    Entry {
        name: "SHIELD_SHARD",
        class: Class::Effect,
        frames: plain!(pal::SHIELD; SHIELD_SHARD[0], SHIELD_SHARD[1], SHIELD_SHARD[2], SHIELD_SHARD[3]),
        twin: &[
            &hibit_scene::SHARD[0],
            &hibit_scene::SHARD[1],
            &hibit_scene::SHARD[2],
            &hibit_scene::SHARD[3],
        ],
    },
];

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &["SHIP", "SHIELD_SHARD"];
