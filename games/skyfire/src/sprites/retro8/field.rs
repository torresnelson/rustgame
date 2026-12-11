//! Retro8 field art: the fighter (5 bank poses, two layers), its
//! engine plumes, the shield ring, the enemy pellets and mines, the
//! HOUND darts, the shield's shards.
//!
//! Owner: F1 (field), `plans/claude/skyfire-retro8.md` phase 1. Palettes
//! in `palette::retro8::field`; drawn by `game::draw::retro8::field`.
//! The FAN and RAY bolts are drawn as bars there (their size is the
//! shot's, which items change), not sprites.
//!
//! Every pixel is placed by hand, lit from the top left; the black
//! keyline is the blitter's, never in the art. The fighter is two
//! layers: a steel hull (grey, silver, white) and a trim (navy, blue,
//! sky) for the canopy, the wing plates, the cast shadow and the
//! nozzles, so it shows six colours while each layer keeps three.

use super::{Class, Entry};
use crate::palette::retro8::field as pal;
use crate::sprites::{hibit_field, hibit_scene};
use sandbox_ui::pixel::SpriteLayer;

/// The fighter's hull layer in its five poses, hard left to hard right
/// (`lean + 2`): `a` grey, `b` silver, `c` white ([`pal::HULL`]).
///
/// Level, the fuselage is lit down its left (a white spine), the wing
/// pods and fins catch the light on the left and fall to grey on the
/// right. Banking, the top of the fuselage (canopy and spine) slides
/// toward the bank and its far flank shows; the dipping wing narrows
/// and darkens, the rising one widens and lights; hard over, the dipping
/// wing is edge-on and only its pod shows. Never rotated (no mixels).
#[rustfmt::skip]
pub const SHIP_HULL: [[&str; 16]; 5] = [
    // Hard left (lean -2).
    [
        ".....cb.........",
        ".....cb.........",
        "....cbba........",
        "....c..a........",
        "....cc.a........",
        "....b..a......b.",
        "....b..a......a.",
        "....bcba......a.",
        "...abcba.....ba.",
        "...abcba.....ba.",
        "...abcba.....baa",
        "....bcba.....ba.",
        "...ba..ba....a..",
        "...ba..ba.......",
        "...a...ba.......",
        "................",
    ],
    // Banking left (lean -1).
    [
        "......cb........",
        "......cb........",
        ".....cbba.......",
        ".....c..a.......",
        ".....cc.a.......",
        "..c..b..a.....b.",
        "..b..b..a.....a.",
        "..b..bcba.....a.",
        "..cb.bcba....ba.",
        "..cb.bcba....ba.",
        ".ccb.bcba....baa",
        ".bcb.bcba....ba.",
        "...cba..ba...a..",
        "...bba..ba......",
        "...ba...ba......",
        "................",
    ],
    // Level (lean 0).
    [
        ".......cb.......",
        ".......cb.......",
        "......cbba......",
        "......c..a......",
        "......cc.a......",
        ".c....b..a....b.",
        ".b....b..a....a.",
        ".b....bcba....a.",
        ".cb...bcba...ba.",
        ".cb...bcba...ba.",
        "ccb...bcba...baa",
        "bcb...bcba...ba.",
        ".ba.cba..ba..a..",
        "....bba..ba.....",
        "....ba...ba.....",
        "................",
    ],
    // Banking right (lean 1).
    [
        "........cb......",
        "........cb......",
        ".......cbba.....",
        "......bc..a.....",
        "......bcc.a.....",
        ".c....bb..a..a..",
        ".b....bb..a..a..",
        ".b....bbcba..a..",
        ".cb...bbcba.ba..",
        ".cb...bbcba.ba..",
        "ccb...bbcba.ba..",
        "bcb...bbcba.ba..",
        ".ba..cba..ba....",
        ".....bba..ba....",
        ".....ba...ba....",
        "................",
    ],
    // Hard right (lean 2).
    [
        ".........cb.....",
        ".........cb.....",
        "........cbba....",
        ".......bc..a....",
        ".......bcc.a....",
        ".c.....bb..a....",
        ".b.....bb..a....",
        ".b.....bbcba....",
        ".cb....bbcbaa...",
        ".cb....bbcbaa...",
        "ccb....bbcbaa...",
        "bcb....bbcba....",
        ".ba...cba..a....",
        "......bba..a....",
        "......ba...a....",
        "................",
    ],
];

/// The fighter's trim layer, pose for pose: `a` navy, `b` blue, `c` sky
/// ([`pal::TRIM`]). The canopy (sky glass, a navy rear frame), the
/// blue wing plates with sky leading edges, the fuselage's navy shadow
/// on the right wing, the navy nozzles with a blue heart.
#[rustfmt::skip]
pub const SHIP_TRIM: [[&str; 16]; 5] = [
    // Hard left (lean -2).
    [
        "................",
        "................",
        "................",
        ".....cb.a.......",
        "......c.a.......",
        ".....cb.a.......",
        ".....aa.a.......",
        "........ac......",
        "........abc.....",
        "........abbc....",
        "..a.....abbbc...",
        "..aa....abbbb..a",
        ".....aa..a....a.",
        ".....aa..a......",
        "....a....a......",
        "...aa..aba......",
    ],
    // Banking left (lean -1).
    [
        "................",
        "................",
        "................",
        "......cb.a......",
        ".......c.a......",
        "......cb.a......",
        "......aa.a......",
        "....c....ac.....",
        "....b....abc....",
        "....b....abbc...",
        "....b....abbb...",
        "....a....abbb..a",
        "......aa..a...a.",
        "......aa..a.....",
        ".....a....a.....",
        "...aba..aba.....",
    ],
    // Level (lean 0).
    [
        "................",
        "................",
        "................",
        ".......cb.......",
        "........c.......",
        ".......cb.......",
        ".......aa.......",
        ".....c....b.....",
        "....cb....ab....",
        "...cbb....abb...",
        "...bbb....abb...",
        "...bbb....abb..a",
        ".......aa..a..a.",
        ".......aa..a....",
        "......a....a....",
        "....aba..aba....",
    ],
    // Banking right (lean 1).
    [
        "................",
        "................",
        "................",
        "........cb......",
        ".........c......",
        "........cb......",
        "........aa......",
        ".....c.....b....",
        "....cb.....a....",
        "...cbb.....a....",
        "...bbb.....a..a.",
        "...bbb.....a..a.",
        "........aa..a...",
        "........aa..a...",
        ".......a....a...",
        ".....aba..aba...",
    ],
    // Hard right (lean 2).
    [
        "................",
        "................",
        "................",
        ".........cb.....",
        "..........c.....",
        ".........cb.....",
        ".........aa.....",
        "......c.........",
        ".....cb.........",
        "....cbb.........",
        "...cbbb......a..",
        "...bbbb.....aa..",
        ".........aa.a...",
        ".........aa.a...",
        "........a...a...",
        "......aba..aa...",
    ],
];

/// The fighter's five poses as two-layer actors, hard left to hard
/// right (`lean + 2`).
pub const SHIP: [[SpriteLayer<'static>; 2]; 5] = [ship(0), ship(1), ship(2), ship(3), ship(4)];

/// Pose `i`: the hull, the trim over it.
const fn ship(i: usize) -> [SpriteLayer<'static>; 2] {
    [
        SpriteLayer::new(&SHIP_HULL[i], pal::HULL, (0, 0)),
        SpriteLayer::new(&SHIP_TRIM[i], pal::TRIM, (0, 0)),
    ]
}

/// Where each pose's two plumes go: the left column of each 3 px plume
/// in the ship's art px, under its two nozzles (pose `lean + 2`).
pub const NOZZLES: [[i32; 2]; 5] = [[2, 7], [3, 8], [4, 9], [5, 10], [6, 11]];

/// One engine plume, under a nozzle (four frames of flicker, the two
/// engines two frames apart): `a` tail, `b` body, `c` heart
/// ([`pal::FLAME`], or [`pal::FLAME_QUICK`] over the QUICK line).
#[rustfmt::skip]
pub const PLUME: [[&str; 6]; 4] = [
    [
        "bcb",
        "bcb",
        "aba",
        ".a.",
        "...",
        "...",
    ],
    [
        "bcb",
        "bcb",
        "bcb",
        "aba",
        ".a.",
        "...",
    ],
    [
        "bcb",
        "bcb",
        "aba",
        "aba",
        ".a.",
        ".a.",
    ],
    [
        "bcb",
        "aba",
        ".a.",
        "...",
        "...",
        "...",
    ],
];

/// An enemy pellet (6 px, hit circle 4): a magenta rim, an orchid body,
/// a white core that swells on the second frame (the blink).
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
        ".abbb.",
        "abccba",
        "bccccb",
        "bccccb",
        "abccba",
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

/// A mine (6 px): a copper ball with eight spikes, lit from the top
/// left, its white core blinking out to rust (spiked, so never a
/// pellet).
#[rustfmt::skip]
pub const MINE: [[&str; 6]; 2] = [
    [
        "a.bb.a",
        ".bbba.",
        "bbccba",
        "bbccaa",
        ".baaa.",
        "a.aa.a",
    ],
    [
        "a.bb.a",
        ".bbba.",
        "bbaaba",
        "bbaaaa",
        ".baaa.",
        "a.aa.a",
    ],
];

/// The shield's ring (28 px across, round the fighter's 16): a
/// pixel-perfect circle (runs 6, 3, 2, 1, 1, 1, 2, 3, 6), ice on the arc
/// toward the light, blue on the far one. Its two frames turn the lit
/// arc a step clockwise and back, a slow shimmer.
#[rustfmt::skip]
pub const SHIELD_RIM: [[&str; 28]; 2] = [
    [
        "...........cccbbb...........",
        "........ccc......bbb........",
        "......cc............bb......",
        ".....c................b.....",
        "....c..................b....",
        "...c....................b...",
        "..c......................b..",
        "..c......................b..",
        ".c........................b.",
        ".c........................b.",
        ".c........................b.",
        "c..........................b",
        "c..........................b",
        "c..........................b",
        "b..........................a",
        "b..........................a",
        "b..........................a",
        ".b........................a.",
        ".b........................a.",
        ".b........................a.",
        "..b......................a..",
        "..b......................a..",
        "...b....................a...",
        "....b..................a....",
        ".....b................a.....",
        "......bb............aa......",
        "........bbb......aaa........",
        "...........bbbaaa...........",
    ],
    [
        "...........cccccc...........",
        "........ccc......ccc........",
        "......cc............bb......",
        ".....c................b.....",
        "....c..................b....",
        "...c....................b...",
        "..c......................b..",
        "..c......................b..",
        ".b........................b.",
        ".b........................b.",
        ".b........................b.",
        "b..........................b",
        "b..........................b",
        "b..........................b",
        "b..........................b",
        "b..........................b",
        "b..........................b",
        ".b........................b.",
        ".b........................b.",
        ".b........................b.",
        "..b......................a..",
        "..b......................a..",
        "...b....................a...",
        "....b..................a....",
        ".....b................a.....",
        "......bb............aa......",
        "........aaa......aaa........",
        "...........aaaaaa...........",
    ],
];

/// The shield's white glint inside the lit arc, a short stroke along
/// it; it slides with the shimmer. Drawn over the ring, unkeyed.
#[rustfmt::skip]
pub const SHIELD_GLINT: ([&str; 3], [&str; 2]) = (
    [
        "..c",
        ".c.",
        "c..",
    ],
    [
        ".cc",
        "c..",
    ],
);

/// The shield's two frames: the ring, its glint on top.
pub const SHIELD: [[SpriteLayer<'static>; 2]; 2] = [
    [
        SpriteLayer::new(&SHIELD_RIM[0], pal::SHIELD, (0, 0)),
        SpriteLayer::new(&SHIELD_GLINT.0, pal::GLINT, (5, 5)),
    ],
    [
        SpriteLayer::new(&SHIELD_RIM[1], pal::SHIELD, (0, 0)),
        SpriteLayer::new(&SHIELD_GLINT.1, pal::GLINT, (7, 4)),
    ],
];

/// A shard of a broken shield, tumbling through four turns: a sliver of
/// glass, its ice glint turning with it.
#[rustfmt::skip]
pub const SHIELD_SHARD: [[&str; 3]; 4] = [
    [
        "cbb",
        "ba.",
        "a..",
    ],
    [
        ".cb",
        "bba",
        ".a.",
    ],
    [
        "..b",
        ".bc",
        "abb",
    ],
    [
        ".b.",
        "abc",
        ".ab",
    ],
];

/// The field family's registry.
pub const ALL: &[Entry] = &[
    Entry {
        name: "SHIP",
        class: Class::Ship,
        frames: &[&SHIP[0], &SHIP[1], &SHIP[2], &SHIP[3], &SHIP[4]],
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
        frames: sandbox_ui::layers!(pal::FLAME; PLUME[0], PLUME[1], PLUME[2], PLUME[3]),
        twin: &[&hibit_field::FLAME[0], &hibit_field::FLAME[1]],
    },
    Entry {
        name: "PELLET",
        class: Class::Bullet,
        frames: sandbox_ui::layers!(pal::PELLET; PELLET[0], PELLET[1]),
        twin: &[&hibit_field::PELLET[0], &hibit_field::PELLET[1]],
    },
    Entry {
        name: "MINE",
        class: Class::Bullet,
        frames: sandbox_ui::layers!(pal::MINE; MINE[0], MINE[1]),
        twin: &[&hibit_field::MINE[0], &hibit_field::MINE[1]],
    },
    Entry {
        name: "HOUND_UP",
        class: Class::Shot,
        frames: sandbox_ui::layers!(pal::HOUND; HOUND_UP),
        twin: &[&hibit_field::HOUND_UP],
    },
    Entry {
        name: "HOUND_SLANT",
        class: Class::Shot,
        frames: sandbox_ui::layers!(pal::HOUND; HOUND_SLANT),
        twin: &[&hibit_field::HOUND_SLANT],
    },
    Entry {
        name: "HOUND_SIDE",
        class: Class::Shot,
        frames: sandbox_ui::layers!(pal::HOUND; HOUND_SIDE),
        twin: &[&hibit_field::HOUND_SIDE],
    },
    Entry {
        name: "SHIELD",
        class: Class::Effect,
        frames: &[&SHIELD[0], &SHIELD[1]],
        twin: &[],
    },
    Entry {
        name: "SHIELD_SHARD",
        class: Class::Effect,
        frames: sandbox_ui::layers!(pal::SHIELD; SHIELD_SHARD[0], SHIELD_SHARD[1], SHIELD_SHARD[2], SHIELD_SHARD[3]),
        twin: &[
            &hibit_scene::SHARD[0],
            &hibit_scene::SHARD[1],
            &hibit_scene::SHARD[2],
            &hibit_scene::SHARD[3],
        ],
    },
];

/// Entries still holding a phase 0 script draft: none (F1 redrew the
/// fighter and the shards by hand).
pub const DRAFTS: &[&str] = &[];
