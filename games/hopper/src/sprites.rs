//! The Hopper art, drawn for this game: a clockwork frog crossing a
//! steam railway yard and a canal to the nests on the cargo lifts.
//! Sprites are rows of palette letters: `.` clear, `a` `b` `c` a layer's
//! three colours (dark, mid, light; see `palette`), one field pixel
//! each, lit from the top left. Every actor is a stack of up to two
//! layers (the collection kit's budgets) with its poses drawn (`cast`);
//! the black keyline comes from the blitter. Kept one row per line (no
//! rustfmt) so they read as pictures. A field cell is 20 px.

mod cast;

pub use cast::*;

use crate::palette::{self, Palette};
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// One layer at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// A pose of the frog: facing up, down or left (right flips left), sat
/// or mid-hop.
pub fn frog(pose: usize, shell: Palette, trim: Palette) -> [SpriteLayer<'static>; 2] {
    [
        layer(&FROG_SHELL[pose], shell),
        layer(&FROG_TRIM[pose], trim),
    ]
}

/// The frog's six poses in its own colours: up, up hopping, down, down
/// hopping, left, left hopping.
pub const FROG: [&[SpriteLayer<'static>]; 6] = [
    &[
        layer(&FROG_SHELL[0], palette::SHELL),
        layer(&FROG_TRIM[0], palette::TRIM),
    ],
    &[
        layer(&FROG_SHELL[1], palette::SHELL),
        layer(&FROG_TRIM[1], palette::TRIM),
    ],
    &[
        layer(&FROG_SHELL[2], palette::SHELL),
        layer(&FROG_TRIM[2], palette::TRIM),
    ],
    &[
        layer(&FROG_SHELL[3], palette::SHELL),
        layer(&FROG_TRIM[3], palette::TRIM),
    ],
    &[
        layer(&FROG_SHELL[4], palette::SHELL),
        layer(&FROG_TRIM[4], palette::TRIM),
    ],
    &[
        layer(&FROG_SHELL[5], palette::SHELL),
        layer(&FROG_TRIM[5], palette::TRIM),
    ],
];

/// A frog knocked flat by a cart, its spring sprung.
pub const WRECK: [SpriteLayer<'static>; 2] = [
    layer(&WRECK_SHELL, palette::SHELL),
    layer(&WRECK_TRIM, palette::TRIM),
];

/// A small frog, for the LIVES box.
pub const LIFE: [SpriteLayer<'static>; 2] = [
    layer(&LIFE_SHELL, palette::SHELL),
    layer(&LIFE_TRIM, palette::TRIM),
];

/// A frog sat in a filled nest.
pub const NESTLED: [SpriteLayer<'static>; 2] = [
    layer(&NESTLED_SHELL, palette::SHELL),
    layer(&NESTLED_TRIM, palette::TRIM),
];

/// A rail cart, its wheels in two turns.
pub const CART: [&[SpriteLayer<'static>]; 2] = [
    &[
        layer(&CART_TUB[0], palette::CART),
        layer(&CART_IRON[0], palette::IRON),
    ],
    &[
        layer(&CART_TUB[1], palette::CART),
        layer(&CART_IRON[1], palette::IRON),
    ],
];

/// A little engine facing right, its rods and wheels in two turns.
pub const ENGINE: [&[SpriteLayer<'static>]; 2] = [
    &[
        layer(&ENGINE_BODY[0], palette::ENGINE),
        layer(&ENGINE_IRON[0], palette::IRON),
    ],
    &[
        layer(&ENGINE_BODY[1], palette::ENGINE),
        layer(&ENGINE_IRON[1], palette::IRON),
    ],
];

/// A barge's three pieces: stern, a middle length, bow (to the right).
pub const BARGE: [&[SpriteLayer<'static>]; 3] = [
    &[
        layer(&BARGE_HULL[0], palette::HULL),
        layer(&BARGE_IRON[0], palette::IRON),
    ],
    &[
        layer(&BARGE_HULL[1], palette::HULL),
        layer(&BARGE_IRON[1], palette::IRON),
    ],
    &[
        layer(&BARGE_HULL[2], palette::HULL),
        layer(&BARGE_IRON[2], palette::IRON),
    ],
];

/// A floating crate, bobbing up and down.
pub const CRATE: [&[SpriteLayer<'static>]; 2] = [
    &[
        layer(&CRATE_BOARDS[0], palette::CRATE),
        layer(&CRATE_IRON[0], palette::IRON),
    ],
    &[
        layer(&CRATE_BOARDS[1], palette::CRATE),
        layer(&CRATE_IRON[1], palette::IRON),
    ],
];

/// A cargo lift with its nest.
pub const LIFT: [SpriteLayer<'static>; 2] = [
    layer(&LIFT_IRON, palette::IRON),
    layer(&LIFT_NEST, palette::NEST),
];

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("frog", Budget::LARGE, &FROG),
        Art::new("wreck", Budget::LARGE, &[&WRECK[..]]),
        Art::new("life", Budget::LARGE, &[&LIFE[..]]),
        Art::new("nestled", Budget::LARGE, &[&NESTLED[..]]),
        Art::new("cart", Budget::SMALL, &CART),
        Art::new("engine", Budget::LARGE, &ENGINE),
        Art::new("barge", Budget::SMALL, &BARGE),
        Art::new("crate", Budget::SMALL, &CRATE),
        Art::new("lift", Budget::SMALL, &[&LIFT[..]]),
        Art::plain("lamp", &[&LAMP], palette::LAMP_ON),
        Art::plain(
            "splash",
            &[&SPLASH[0], &SPLASH[1], &SPLASH[2], &SPLASH[3]],
            palette::SPLASH,
        ),
        Art::plain("puff", &[&PUFF[0], &PUFF[1], &PUFF[2]], palette::STEAM),
        Art::plain("arrow_up", &[&ARROW_UP], palette::ARROW),
        Art::plain("arrow_left", &[&ARROW_LEFT], palette::ARROW),
    ]
}

/// The hit box (px) a piece of art stands for, if it has one: the
/// frog's 12 px box, and a cart's or engine's length by the row it
/// fills (the rules knock over a frog anywhere in the row it overlaps).
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    use hopper_core::{CELL, HIT_HALF, Kind, LANES};
    let length = |kind: Kind| {
        let lane = LANES.iter().find(|lane| lane.kind == kind)?;
        Some((lane.len as i32, CELL as i32))
    };
    match name {
        "frog" | "wreck" => Some(((HIT_HALF * 2.0) as i32, (HIT_HALF * 2.0) as i32)),
        "cart" => length(Kind::Cart),
        "engine" => length(Kind::Train),
        _ => None,
    }
}
