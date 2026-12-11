//! The Swarm art, drawn for this game: a swarm of garden bugs, a queen
//! moth, the sprayer that defends the garden and the hedges it hides
//! behind. Sprites are rows of palette letters: `.` clear, `a` `b` `c` a
//! layer's three colours (dark, mid, light; see `palette`), one field
//! pixel each, lit from the top left. Bugs, the queen and the sprayer are
//! two-layer actors (the collection kit's budgets) with every pose drawn
//! (`cast`): a bug has four frames, its legs in two steps of the march
//! times two of its idle (a wasp's wingbeat, a beetle's jaws, a mite's
//! glance). The black keyline comes from the blitter. Kept one row per
//! line (no rustfmt) so they read as pictures.

mod cast;

pub use cast::*;

use crate::palette;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};
use swarm_core::Kind;

/// One layer at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: palette::Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// A bug's frames: legs in step A then B, each with its idle's two
/// poses (`frame = step * 2 + idle`).
pub type Frames = [&'static [SpriteLayer<'static>]; 4];

/// The wasp: wings under a striped body.
pub const WASP: Frames = [
    &[
        layer(&WASP_WINGS_SPREAD, palette::WASP_WINGS),
        layer(&WASP_BODY_A, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_RAISED, palette::WASP_WINGS),
        layer(&WASP_BODY_A, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_SPREAD, palette::WASP_WINGS),
        layer(&WASP_BODY_B, palette::WASP),
    ],
    &[
        layer(&WASP_WINGS_RAISED, palette::WASP_WINGS),
        layer(&WASP_BODY_B, palette::WASP),
    ],
];

/// The beetle: a copper shell, its seam, collar and glints over it.
pub const BEETLE: Frames = [
    &[
        layer(&BEETLE_SHELL_A_SHUT, palette::BEETLE),
        layer(&BEETLE_DETAIL, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_A_OPEN, palette::BEETLE),
        layer(&BEETLE_DETAIL, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_B_SHUT, palette::BEETLE),
        layer(&BEETLE_DETAIL, palette::BEETLE_DETAIL),
    ],
    &[
        layer(&BEETLE_SHELL_B_OPEN, palette::BEETLE),
        layer(&BEETLE_DETAIL, palette::BEETLE_DETAIL),
    ],
];

/// The mite: a round red body on eight legs, two big eyes.
pub const MITE: Frames = [
    &[
        layer(&MITE_BODY_A, palette::MITE),
        layer(&MITE_EYES_RIGHT, palette::MITE_EYES),
    ],
    &[
        layer(&MITE_BODY_A, palette::MITE),
        layer(&MITE_EYES_LEFT, palette::MITE_EYES),
    ],
    &[
        layer(&MITE_BODY_B, palette::MITE),
        layer(&MITE_EYES_RIGHT, palette::MITE_EYES),
    ],
    &[
        layer(&MITE_BODY_B, palette::MITE),
        layer(&MITE_EYES_LEFT, palette::MITE_EYES),
    ],
];

/// The queen moth beating her wings: spread, then swept.
pub const QUEEN: [&[SpriteLayer<'static>]; 2] = [
    &[
        layer(&QUEEN_WINGS_SPREAD, palette::QUEEN_WINGS),
        layer(&QUEEN_BODY_SPREAD, palette::QUEEN),
    ],
    &[
        layer(&QUEEN_WINGS_SWEPT, palette::QUEEN_WINGS),
        layer(&QUEEN_BODY_SWEPT, palette::QUEEN),
    ],
];

/// The sprayer, its wheels in two turns (they roll as it moves).
pub const SPRAYER: [&[SpriteLayer<'static>]; 2] = [
    &[
        layer(&SPRAYER_TANK, palette::SPRAYER),
        layer(&SPRAYER_TRIM_A, palette::SPRAYER_TRIM),
    ],
    &[
        layer(&SPRAYER_TANK, palette::SPRAYER),
        layer(&SPRAYER_TRIM_B, palette::SPRAYER_TRIM),
    ],
];

/// The sprayer's jet: a white head and a sky stream breaking into
/// droplets behind it (two frames). Long and thin, never round.
#[rustfmt::skip]
pub const SHOT: [[&str; 12]; 2] = [
    [
        ".cc.",
        "cccb",
        ".cb.",
        ".bb.",
        ".bb.",
        ".ba.",
        ".ab.",
        ".ba.",
        "..a.",
        ".a..",
        "..a.",
        "....",
    ],
    [
        ".cc.",
        ".ccb",
        "cbb.",
        ".bb.",
        ".ab.",
        ".ba.",
        ".bb.",
        ".a..",
        ".ba.",
        "..a.",
        "....",
        ".a..",
    ],
];

/// A falling acid drop: a white-hot round core under a pointed top,
/// pulsing (two frames).
#[rustfmt::skip]
pub const DROP: [[&str; 10]; 2] = [
    [
        "..ab..",
        "..bb..",
        ".abba.",
        ".bccb.",
        "abccba",
        "bccccb",
        "bccccb",
        "abccba",
        ".abba.",
        "......",
    ],
    [
        "......",
        "..ab..",
        "..bb..",
        ".abba.",
        "abbbba",
        "bbccbb",
        "bbccbb",
        "abbbba",
        ".abba.",
        "..aa..",
    ],
];

/// A sprayer left, for the LIVES box and the title.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "....cb.....",
    "....ab.....",
    ".ccbbbbbba.",
    "cbbbbbbbbba",
    "abbbbbbbbaa",
    ".aaaaaaaaa.",
    ".aa.....aa.",
];

/// The hedges' leaves: an 8 x 8 tile of leaf clusters, each lit on its
/// top left, laid over every cell still standing.
#[rustfmt::skip]
pub const LEAVES: [&str; 8] = [
    "cbbaacba",
    "bbaaabba",
    "aaacbaaa",
    "acbbbaac",
    "abbaaacb",
    "aaaacbba",
    "cbaabbaa",
    "baaaaaac",
];

/// Where a hedge was chewed: bare twig ends, 4 x 4, laid on a chewed
/// edge (`a` bark, `b` twig, `c` a cut end).
#[rustfmt::skip]
pub const TWIGS: [&str; 4] = [
    "abaa",
    "aaab",
    "baca",
    "aaba",
];

/// A bug's frames.
pub fn bug(kind: Kind) -> &'static Frames {
    match kind {
        Kind::Wasp => &WASP,
        Kind::Beetle => &BEETLE,
        Kind::Mite => &MITE,
    }
}

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("sprayer", Budget::LARGE, &SPRAYER),
        Art::new("wasp", Budget::SMALL, &WASP),
        Art::new("beetle", Budget::SMALL, &BEETLE),
        Art::new("mite", Budget::SMALL, &MITE),
        Art::new("queen", Budget::LARGE, &QUEEN),
        Art::plain("shot", &[&SHOT[0], &SHOT[1]], palette::SHOT),
        Art::plain("bullet_drop", &[&DROP[0], &DROP[1]], palette::DROP),
        Art::plain("life", &[&LIFE_ICON], palette::SPRAYER),
        Art::plain("leaves", &[&LEAVES], palette::LEAVES),
        Art::plain("twigs", &[&TWIGS], palette::TWIGS),
    ]
}

/// The hit box (px) a piece of art stands for, if it has one.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    use swarm_core::{
        BOMB_H, BOMB_W, CREATURE_H, CREATURE_W, QUEEN_H, QUEEN_W, SHOT_H, SHOT_W, SPRAYER_H,
        SPRAYER_W,
    };
    let size = |w: f32, h: f32| Some((w as i32, h as i32));
    match name {
        "sprayer" => size(SPRAYER_W, SPRAYER_H),
        "wasp" | "beetle" | "mite" => size(CREATURE_W, CREATURE_H),
        "queen" => size(QUEEN_W, QUEEN_H),
        "shot" => size(SHOT_W, SHOT_H),
        "bullet_drop" => size(BOMB_W, BOMB_H),
        _ => None,
    }
}
