//! Retro8 screen art: the SKYFIRE title logo. The other screen pieces
//! (banners and plates, panel fills and frames, the boss plate, the
//! hangar's wall, door and bays, the map) are flat master fills and
//! lines drawn by `game::draw::retro8::screens` and the retro branches
//! of the screen modules, with no sprites of their own.
//!
//! Owner: F7 (screens, with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1. Palettes in `palette::retro8::screens`; drawn by
//! `game::draw::retro8::screens`.
//!
//! The logo is two words, each a two-layer actor: a body of chunky
//! letters (4 px stems, 3 px bars, the outer corners chamfered, leaning
//! a pixel every four rows) in three raster bands with dithered seams,
//! cut by one speed slit, over a two-pixel extrusion to the lower right.
//! SKY is cool and FIRE hot: the name in two colours, which a reader
//! tells apart in greyscale too (the bands are the same values).

use super::{Class, Entry};
use crate::palette::retro8::screens as pal;
use sandbox_ui::pixel::SpriteLayer;

/// The word SKY's letters: light band (`c`) to dark (`a`), a slit on
/// row 10.
#[rustfmt::skip]
pub const LOGO_SKY: [&str; 17] = [
    ".....ccccccccccc.....cc.....cccc.....cc....cccc..",
    "....cccccccccccc....ccc....cccc.....ccc....cccc..",
    "...ccccccccccccc...cccc...cccc.....cccc....cccc..",
    "..cccc............cccc..cccc.......cccc..cccc....",
    "..cbcb............cbcb.bcbc.........cbcbcbcb.....",
    "..bbbb............bbbbbbbb...........bbbbbb......",
    "..bbbbbbbbbbb.....bbbbbbb.............bbbb.......",
    "..bbbbbbbbbbb....bbbbbbb.............bbbb........",
    "...bbbbbbbbbbb...bbbbbbbb............bbbb........",
    "..........abab...baba.abab...........baba........",
    ".................................................",
    ".........aaaa...aaaa...aaaa.........aaaa.........",
    "aaaaaaaaaaaaa...aaaa....aaaa........aaaa.........",
    "aaaaaaaaaaaa....aaaa.....aaa........aaaa.........",
    "aaaaaaaaaaa.....aaaa.....aa.........aaa..........",
    ".................................................",
    ".................................................",
];

/// SKY's extrusion: two pixels down and right of its letters.
#[rustfmt::skip]
pub const LOGO_SKY_DEPTH: [&str; 17] = [
    ".................................................",
    "................a......a.......aa......a.......a.",
    "................aa.....aa.....aaaa.....aa......aa",
    "......aaaaaaaaaaaa....aa....aaaaa......aa....aaaa",
    "......aaaaaaaaaaaa....a....aaaaa............aaaaa",
    "......aa..................aaaa.............aaaa..",
    ".........................aaaa.............aaaa...",
    ".............a..........aaaa.............aaaa....",
    "..............a..........aa..............aaa.....",
    "....aaaaaa....a......a...................aa......",
    ".....aaaaaaaaaaa..aaaaaaaaa...........aaaaa......",
    ".............aaa....aaa....a............aaa......",
    ".............a......a...................a........",
    "............aaa.....aa......a...........aa.......",
    "...........aaaa.....aa.....aaa.........aaa.......",
    ".aaaaaaaaaaaaa...aaaaa....aaaa.......aaaaa.......",
    "..aaaaaaaaaaa.....aaaa.....aa.........aaa........",
];

/// The word FIRE's letters, banded like SKY's.
#[rustfmt::skip]
pub const LOGO_FIRE: [&str; 17] = [
    ".....cccccccccc.....cccccc.....ccccccccc.......cccccccccc..",
    "....ccccccccccc....ccccccc....ccccccccccc.....ccccccccccc..",
    "...cccccccccccc...cccccccc...ccccccccccccc...cccccccccccc..",
    "..cccc.............cccc.....cccc.....cccc...cccc...........",
    "..cbcb.............bcbc.....cbcb.....bcbc...cbcb...........",
    "..bbbb.............bbbb.....bbbb.....bbbb...bbbb...........",
    "..bbbbbbbbb........bbbb.....bbbbbbbbbbbbb...bbbbbbbbb......",
    ".bbbbbbbbb........bbbb.....bbbbbbbbbbbb....bbbbbbbbb.......",
    ".bbbbbbbbb........bbbb.....bbbbbbbbbbb.....bbbbbbbbb.......",
    ".baba.............abab.....baba...abab.....baba............",
    "...........................................................",
    "aaaa.............aaaa.....aaaa....aaaa....aaaa.............",
    "aaaa...........aaaaaaaa...aaaa.....aaaa...aaaaaaaaaaaa.....",
    "aaaa...........aaaaaaa....aaaa.....aaa....aaaaaaaaaaa......",
    "aaa............aaaaaa.....aaaa.....aa.....aaaaaaaaaa.......",
    "...........................................................",
    "...........................................................",
];

/// FIRE's extrusion.
#[rustfmt::skip]
pub const LOGO_FIRE_DEPTH: [&str; 17] = [
    "...........................................................",
    "...............a..........a..............................a.",
    "...............aa.........aa.............................aa",
    "......aaaaaaaaaaa......aaaaa....aaaaa....aa.....aaaaaaaaaaa",
    "......aaaaaaaaaaa......aaaaa....aaaaa....aaa....aaaaaaaaaaa",
    "......aa...............aa.......aa.......aa.....aa.........",
    ".......................aa................aa................",
    "..........aa..........aaa..............aaaa.........aa.....",
    "..........aaa.........aaa.............aaaaa.........aaa....",
    ".....aaaaaaa..........aa.......aaa....aaa......aaaaaaa.....",
    "..aaaaaaaaaa.......aaaaa....aaaaaaaaaaaa....aaaaaaaaaa.....",
    "....aaa..............aaa......aaa.....aa......aaa..........",
    "....a.........................a............................",
    "....aa................aa......aa......aa.............aa....",
    "...aaa...............aaaa.....aa.....aaaa...........aaaa...",
    ".aaaaa..........aaaaaaaa...aaaaa....aaaa...aaaaaaaaaaaa....",
    "..aaa............aaaaaa.....aaaa.....aa.....aaaaaaaaaa.....",
];

/// FIRE starts this far right of SKY's left edge (SKY's width and a
/// pixel, so the two extrusions never touch).
pub const LOGO_FIRE_X: i32 = 50;
/// The whole logo's size in art px, keyline not counted.
pub const LOGO_SIZE: (i32, i32) = (LOGO_FIRE_X + 59, 17);

/// The screens family's registry.
pub const ALL: &[Entry] = &[
    Entry {
        name: "LOGO_SKY",
        class: Class::Mark,
        frames: &[&[
            SpriteLayer::new(&LOGO_SKY_DEPTH, pal::SKY_DEPTH, (0, 0)),
            SpriteLayer::new(&LOGO_SKY, pal::SKY_WORD, (0, 0)),
        ]],
        twin: &[],
    },
    Entry {
        name: "LOGO_FIRE",
        class: Class::Mark,
        frames: &[&[
            SpriteLayer::new(&LOGO_FIRE_DEPTH, pal::FIRE_DEPTH, (0, 0)),
            SpriteLayer::new(&LOGO_FIRE, pal::FIRE_WORD, (0, 0)),
        ]],
        twin: &[],
    },
];

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &[];
