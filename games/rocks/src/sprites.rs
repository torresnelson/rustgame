//! The Rocks art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` a layer's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! The ship and the rocks are two-layer actors (the collection kit's
//! budgets) with every pose drawn: 32 headings of the ship (`ship`) and
//! twelve tumble frames of each size of rock (`rocks`), chosen by the
//! rules' angle, never turned or scaled at run time. The black keyline
//! comes from the blitter. Kept one row per line (no rustfmt) so they
//! read as pictures.

mod rocks;
mod ship;

pub use rocks::{ROCK_LARGE, ROCK_MEDIUM, ROCK_SMALL};
pub use ship::SHIP;

use crate::palette;
use rocks_core::Size;
#[cfg(test)]
use rocks_core::{SHIP_RADIUS, SHOT_RADIUS};
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// The thrust flame behind the ship: a hot white heart in gold and
/// scarlet, flickering between two sizes. Round, so it needs no
/// headings.
#[rustfmt::skip]
pub const FLAME: [[&str; 6]; 2] = [
    [
        "..aa..",
        ".abba.",
        "abccba",
        "abccba",
        ".abba.",
        "..aa..",
    ],
    [
        "......",
        "..aa..",
        ".abca.",
        ".acba.",
        "..aa..",
        "......",
    ],
];

/// The ship's shot: a twinkling spark, a white core with sky arms.
#[rustfmt::skip]
pub const SHOT: [[&str; 4]; 2] = [
    [
        ".bb.",
        "bccb",
        "bccb",
        ".bb.",
    ],
    [
        "b..b",
        ".cc.",
        ".cc.",
        "b..b",
    ],
];

/// A ship left, for the LIVES box and the title's legend.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "...c...",
    "..cba..",
    "..cab..",
    ".cbbba.",
    "cbbbbba",
    "cba.cba",
    "a.....a",
];

/// The life icon as an actor (the title's legend).
pub const LIFE: [SpriteLayer<'static>; 1] = [SpriteLayer::new(&LIFE_ICON, palette::SHIP, (0, 0))];

/// The tumble frames of a size of rock.
pub fn rock(size: Size) -> &'static [&'static [SpriteLayer<'static>]] {
    match size {
        Size::Large => &ROCK_LARGE,
        Size::Medium => &ROCK_MEDIUM,
        Size::Small => &ROCK_SMALL,
    }
}

/// The name of a size of rock's art.
#[cfg(test)]
pub fn rock_name(size: Size) -> &'static str {
    match size {
        Size::Large => "rock_large",
        Size::Medium => "rock_medium",
        Size::Small => "rock_small",
    }
}

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    vec![
        Art::new("ship", Budget::LARGE, &SHIP),
        Art::new(rock_name(Size::Large), Budget::LARGE, &ROCK_LARGE),
        Art::new(rock_name(Size::Medium), Budget::SMALL, &ROCK_MEDIUM),
        Art::new(rock_name(Size::Small), Budget::SMALL, &ROCK_SMALL),
        Art::plain("flame", &[&FLAME[0], &FLAME[1]], palette::FLAME),
        Art::plain("shot", &[&SHOT[0], &SHOT[1]], palette::SHOT),
        Art::plain("life", &[&LIFE_ICON], palette::SHIP),
    ]
}

/// The hit box (px, rounded as drawn) a piece of art stands for, if it
/// has one: the rules' circles, as squares.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    let side = |radius: f32| {
        let d = (2.0 * radius).round() as i32;
        Some((d, d))
    };
    match name {
        "ship" => side(SHIP_RADIUS),
        "shot" => side(SHOT_RADIUS),
        _ => Size::ALL
            .into_iter()
            .find(|&size| rock_name(size) == name)
            .and_then(|size| side(size.radius())),
    }
}
