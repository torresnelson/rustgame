//! The Garden art, drawn for this game: a steam greenhouse where
//! clockwork pests creep down from the vents and a sprinkler bot guards
//! the seedling pots. Sprites are rows of palette letters: `.` clear,
//! `a` `b` `c` a layer's three colours (dark, mid, light; see
//! `palette`), one field pixel each, lit from the top left. Every actor
//! is a stack of up to two layers (the collection kit's budgets) with
//! its poses drawn (`cast`); the black keyline comes from the blitter.
//! Pests face right; flips give left. Kept one row per line (no
//! rustfmt) so they read as pictures.

mod cast;

pub use cast::*;

use crate::palette;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// One layer at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: palette::Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// An actor's poses, each a stack of layers.
pub type Frames = [&'static [SpriteLayer<'static>]; 2];

/// The sprinkler bot, its treads in two steps (they roll as it moves).
pub const BOT: Frames = [
    &[
        layer(&BOT_CHASSIS[0], palette::CHASSIS),
        layer(&BOT_TANK[0], palette::TANK),
    ],
    &[
        layer(&BOT_CHASSIS[1], palette::CHASSIS),
        layer(&BOT_TANK[1], palette::TANK),
    ],
];

/// The cogchain's head, its legs in two steps.
pub const HEAD: Frames = [
    &[
        layer(&HEAD_SHELL[0], palette::HEAD),
        layer(&HEAD_LAMP[0], palette::LAMP),
    ],
    &[
        layer(&HEAD_SHELL[1], palette::HEAD),
        layer(&HEAD_LAMP[1], palette::LAMP),
    ],
];

/// A cogchain link, turning.
pub const LINK: Frames = [
    &[layer(&COG[0], palette::COG)],
    &[layer(&COG[1], palette::COG)],
];

/// The springer: stretched (rising), then squashed (falling).
pub const SPRINGER: Frames = [
    &[
        layer(&SPRINGER_SHELL[0], palette::SPRINGER),
        layer(&SPRINGER_SPRING[0], palette::STEEL),
    ],
    &[
        layer(&SPRINGER_SHELL[1], palette::SPRINGER),
        layer(&SPRINGER_SPRING[1], palette::STEEL),
    ],
];

/// The sower, its rotor spread and then edge on.
pub const SOWER: Frames = [
    &[
        layer(&SOWER_POD[0], palette::SOWER),
        layer(&SOWER_ROTOR[0], palette::STEEL),
    ],
    &[
        layer(&SOWER_POD[1], palette::SOWER),
        layer(&SOWER_ROTOR[1], palette::STEEL),
    ],
];

/// The smogcrab, its legs in two steps.
pub const CRAB: Frames = [
    &[
        layer(&CRAB_SHELL[0], palette::CRAB),
        layer(&CRAB_LIMBS[0], palette::BRASS),
    ],
    &[
        layer(&CRAB_SHELL[1], palette::CRAB),
        layer(&CRAB_LIMBS[1], palette::BRASS),
    ],
];

/// A small bot, for the LIVES box.
pub const LIFE: [SpriteLayer<'static>; 2] = [
    layer(&LIFE_CHASSIS, palette::CHASSIS),
    layer(&LIFE_TANK, palette::TANK),
];

/// A pot at damage `stage` (0 whole to 3 broken): its glaze and
/// seedling, or the blight's violet and wilted leaves.
pub fn pot(stage: usize, glaze: palette::Palette, blighted: bool) -> [SpriteLayer<'static>; 2] {
    if blighted {
        [
            layer(&BLIGHT_POT[stage], palette::BLIGHT),
            layer(&WILT[stage], palette::WILT),
        ]
    } else {
        [
            layer(&POT[stage], glaze),
            layer(&SPROUT[stage], palette::SPROUT),
        ]
    }
}

/// Every pot frame, healthy (first glaze) then blighted, for the sheets.
#[cfg(test)]
const POTS: [&[SpriteLayer<'static>]; 4] = [
    &[
        layer(&POT[0], palette::GLAZES[0]),
        layer(&SPROUT[0], palette::SPROUT),
    ],
    &[
        layer(&POT[1], palette::GLAZES[0]),
        layer(&SPROUT[1], palette::SPROUT),
    ],
    &[
        layer(&POT[2], palette::GLAZES[0]),
        layer(&SPROUT[2], palette::SPROUT),
    ],
    &[
        layer(&POT[3], palette::GLAZES[0]),
        layer(&SPROUT[3], palette::SPROUT),
    ],
];
#[cfg(test)]
const BLIGHTED: [&[SpriteLayer<'static>]; 4] = [
    &[
        layer(&BLIGHT_POT[0], palette::BLIGHT),
        layer(&WILT[0], palette::WILT),
    ],
    &[
        layer(&BLIGHT_POT[1], palette::BLIGHT),
        layer(&WILT[1], palette::WILT),
    ],
    &[
        layer(&BLIGHT_POT[2], palette::BLIGHT),
        layer(&WILT[2], palette::WILT),
    ],
    &[
        layer(&BLIGHT_POT[3], palette::BLIGHT),
        layer(&WILT[3], palette::WILT),
    ],
];

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("bot", Budget::LARGE, &BOT),
        Art::plain("jet", &[&JET[0], &JET[1]], palette::JET),
        Art::new("head", Budget::SMALL, &HEAD),
        Art::new("link", Budget::SMALL, &LINK),
        Art::new("springer", Budget::LARGE, &SPRINGER),
        Art::new("sower", Budget::LARGE, &SOWER),
        Art::new("crab", Budget::LARGE, &CRAB),
        Art::new("pot", Budget::SMALL, &POTS),
        Art::new("pot_blight", Budget::SMALL, &BLIGHTED),
        Art::new("life", Budget::LARGE, &[&LIFE[..]]),
    ]
}

/// The hit box (px) a piece of art stands for, if it has one.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    use garden_core::{
        CELL, CROSSER_H, CROSSER_W, DROPPER_H, DROPPER_W, JUMPER_H, JUMPER_W, SHOOTER_H, SHOOTER_W,
        SHOT_H, SHOT_W,
    };
    let size = |w: f32, h: f32| Some((w as i32, h as i32));
    match name {
        "bot" => size(SHOOTER_W, SHOOTER_H),
        "jet" => size(SHOT_W, SHOT_H),
        "head" | "link" | "pot" | "pot_blight" => size(CELL, CELL),
        "springer" => size(JUMPER_W, JUMPER_H),
        "sower" => size(DROPPER_W, DROPPER_H),
        "crab" => size(CROSSER_W, CROSSER_H),
        _ => None,
    }
}
