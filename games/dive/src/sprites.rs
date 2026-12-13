//! The Dive art, drawn for this game: a swarm of space insects (glowing
//! moths, wasps, beetle commanders) and the ship that meets their dives.
//! Sprites are rows of palette letters: `.` clear, `a` `b` `c` a layer's
//! three colours (dark, mid, light; see `palette`), one field pixel
//! each, lit from the top left. The insects and the ship are two-layer
//! actors (the collection kit's budgets) with every pose drawn (`cast`):
//! a moth's and a wasp's wings beat through four held poses, a beetle
//! walks with its cases shut in the formation and flies with them open,
//! cracked once hit; the ship banks left and right. Nothing is rotated
//! or scaled at run time. The black keyline comes from the blitter. Kept
//! one row per line (no rustfmt) so they read as pictures.

mod cast;

pub use cast::*;

use crate::palette;
use dive_core::Kind;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// One layer at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: palette::Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// An actor's frames: each a stack of layers.
pub type Frames<const N: usize> = [&'static [SpriteLayer<'static>]; N];

/// The moth's wingbeat: open, half, shut, half.
pub const MOTH: Frames<4> = [
    &[
        layer(&MOTH_WINGS_OPEN, palette::MOTH_WINGS),
        layer(&MOTH_BODY, palette::MOTH),
    ],
    &[
        layer(&MOTH_WINGS_HALF, palette::MOTH_WINGS),
        layer(&MOTH_BODY, palette::MOTH),
    ],
    &[
        layer(&MOTH_WINGS_SHUT, palette::MOTH_WINGS),
        layer(&MOTH_BODY, palette::MOTH),
    ],
    &[
        layer(&MOTH_WINGS_HALF, palette::MOTH_WINGS),
        layer(&MOTH_BODY, palette::MOTH),
    ],
];

/// The wasp's buzz: wings out, up, back, up, its legs stepping.
pub const WASP: Frames<4> = [
    &[
        layer(&WASP_WINGS_OUT, palette::WASP_WINGS),
        layer(&WASP_BODY_A, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_UP, palette::WASP_WINGS),
        layer(&WASP_BODY_B, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_BACK, palette::WASP_WINGS),
        layer(&WASP_BODY_A, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_UP, palette::WASP_WINGS),
        layer(&WASP_BODY_B, palette::WASP),
    ],
];

/// The beetle commander: walking with its cases shut (legs in step A,
/// then B), then flying with them open.
pub const BEETLE: Frames<4> = [
    &[
        layer(&BEETLE_SHELL_SHUT, palette::BEETLE),
        layer(&BEETLE_JAWS_A, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_SHUT, palette::BEETLE),
        layer(&BEETLE_JAWS_B, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_OPEN, palette::BEETLE),
        layer(&BEETLE_JAWS_A, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_OPEN, palette::BEETLE),
        layer(&BEETLE_JAWS_B, palette::BEETLE_DETAIL),
    ],
];

/// A beetle hit once: its cases cracked, shut, then open in flight.
pub const BEETLE_CRACKED: Frames<2> = [
    &[
        layer(&BEETLE_SHELL_SHUT, palette::BEETLE),
        layer(&BEETLE_CRACKS, palette::CRACKS),
    ],
    &[
        layer(&BEETLE_SHELL_OPEN, palette::BEETLE),
        layer(&BEETLE_CRACKS, palette::CRACKS),
    ],
];

/// The ship banking left, level, banking right.
pub const SHIP: Frames<3> = [
    &[
        layer(&SHIP_BANK_LEFT, palette::SHIP),
        layer(&SHIP_TRIM_LEFT, palette::SHIP_TRIM),
    ],
    &[
        layer(&SHIP_LEVEL, palette::SHIP),
        layer(&SHIP_TRIM_LEVEL, palette::SHIP_TRIM),
    ],
    &[
        layer(&SHIP_BANK_RIGHT, palette::SHIP),
        layer(&SHIP_TRIM_RIGHT, palette::SHIP_TRIM),
    ],
];

/// The engine's flame under the ship (three flickers).
#[rustfmt::skip]
pub const FLAME: [[&str; 4]; 3] = [
    [
        "cbbc",
        ".bb.",
        ".ab.",
        "..a.",
    ],
    [
        "cccc",
        "bccb",
        ".ba.",
        "....",
    ],
    [
        "cbbc",
        ".cb.",
        ".ba.",
        ".a..",
    ],
];

/// The ship's shot: a white tip on a sky needle breaking up behind it
/// (two frames). Long and thin, never round.
#[rustfmt::skip]
pub const SHOT: [[&str; 12]; 2] = [
    [
        ".cc.",
        "cccc",
        ".cb.",
        ".bb.",
        ".bb.",
        ".bb.",
        ".ab.",
        ".bb.",
        ".ab.",
        "..a.",
        ".a..",
        "..a.",
    ],
    [
        ".cc.",
        ".ccc",
        ".cb.",
        ".bb.",
        ".bb.",
        ".ba.",
        ".bb.",
        ".ba.",
        "..b.",
        ".a..",
        "..a.",
        "....",
    ],
];

/// An enemy bullet: a round white-hot core in a magenta glow, pulsing
/// (two frames).
#[rustfmt::skip]
pub const BULLET: [[&str; 8]; 2] = [
    [
        "..ab..",
        ".abba.",
        "abccba",
        "bccccb",
        "bccccb",
        "abccba",
        ".abba.",
        "..aa..",
    ],
    [
        "..aa..",
        ".abba.",
        "abbbba",
        "bbccbb",
        "bbccbb",
        "abbbba",
        ".abba.",
        "..aa..",
    ],
];

/// A ship left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 8] = [
    "....c....",
    "...cba...",
    "...cba...",
    ".c.cba.a.",
    "cbcbbbaba",
    "cbbbbbbba",
    "ab.aba.ba",
    "a...a...a",
];

/// A kind of enemy's frames: its wingbeat or walk.
pub fn enemy(kind: Kind) -> &'static Frames<4> {
    match kind {
        Kind::Moth => &MOTH,
        Kind::Wasp => &WASP,
        Kind::Beetle => &BEETLE,
    }
}

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("ship", Budget::LARGE, &SHIP),
        Art::new("moth", Budget::SMALL, &MOTH),
        Art::new("wasp", Budget::SMALL, &WASP),
        Art::new("beetle", Budget::LARGE, &BEETLE),
        Art::new("beetle_cracked", Budget::LARGE, &BEETLE_CRACKED),
        Art::plain("flame", &[&FLAME[0], &FLAME[1], &FLAME[2]], palette::FLAME),
        Art::plain("shot", &[&SHOT[0], &SHOT[1]], palette::SHOT),
        Art::plain("bullet", &[&BULLET[0], &BULLET[1]], palette::BULLET),
        Art::plain("life", &[&LIFE_ICON], palette::SHIP),
    ]
}

/// The hit box (px) a piece of art stands for, if it has one.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    use dive_core::{BULLET_H, BULLET_W, SHIP_HIT, SHOT_H, SHOT_W, SIZE};
    let size = |w: f32, h: f32| Some((w as i32, h as i32));
    match name {
        "ship" => size(SHIP_HIT, SHIP_HIT),
        "moth" | "wasp" | "beetle" | "beetle_cracked" => size(SIZE, SIZE),
        "shot" => size(SHOT_W, SHOT_H),
        "bullet" => size(BULLET_W, BULLET_H),
        _ => None,
    }
}
