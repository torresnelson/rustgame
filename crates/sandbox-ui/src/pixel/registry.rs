//! A game's art as one list the checks walk: each entry's name, its
//! layer and colour [`Budget`] and its frames of [`SpriteLayer`]s
//! (`plans/claude/collection-kit.md`, section 2.1).
//!
//! A game lists its sprites once as [`Art`] (`sprites::art()`), plain
//! `.abc` sprites through [`Art::plain`] and layered actors through
//! [`Art::new`] (frames often written with the exported `layers!` macro),
//! and its `game/tests/kit.rs` passes that list to the checks here.
//!
//! The collection's art rules (decision 1 (a), Skyfire's layered
//! budgets): bullets, shots, icons and tiles one layer of three colours
//! ([`Budget::FLAT`]); pickups, small enemies, marks and effects up to two
//! layers and five colours ([`Budget::SMALL`]); the player, big enemies,
//! boss parts and hulls two layers and six colours ([`Budget::LARGE`]).
//! BLACK, the keyline's colour, is never counted. Art may be up to
//! [`ART_MARGIN`] px larger than its hit box on each side, centred on
//! it; hit boxes never change for art (decision 11 (a)). Each game
//! reserves its own danger hues (decision 2 (a)): there is no collection
//! wide set, the game names its own in its `palette.rs` and passes them
//! to the reserved-hue check.

use super::palette::Palette;
use super::sprite::{Layers, SpriteLayer};

/// How many px art may reach past its hit box on each side, centred on
/// it (decision 11 (a): a 10 px player may draw 18 px wide without a
/// rules change). Skyfire's own art keeps 0 (art equal to the box).
pub const ART_MARGIN: i32 = 4;

/// The most layers and distinct colours (BLACK not counted) an actor may
/// have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub layers: usize,
    pub colors: usize,
}

impl Budget {
    /// One layer of three colours: bullets, shots, icons and tiles.
    pub const FLAT: Budget = Budget {
        layers: 1,
        colors: 3,
    };
    /// Two layers, five colours: pickups, small enemies, marks, effects.
    pub const SMALL: Budget = Budget {
        layers: 2,
        colors: 5,
    };
    /// Two layers, six colours: the player, big enemies, boss parts and
    /// hulls.
    pub const LARGE: Budget = Budget {
        layers: 2,
        colors: 6,
    };
}

/// One registered piece of art: what every art check takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Art<'a> {
    /// Unique within the game.
    pub name: &'a str,
    pub budget: Budget,
    /// Its frames (poses, beats, states), each a stack of layers, bottom
    /// first.
    pub frames: Vec<Vec<SpriteLayer<'a>>>,
}

impl<'a> Art<'a> {
    /// Art of layered frames (for example from `layers!`, or a family's
    /// static frame list).
    pub fn new(name: &'a str, budget: Budget, frames: &[&[SpriteLayer<'a>]]) -> Self {
        Self {
            name,
            budget,
            frames: frames.iter().map(|layers| layers.to_vec()).collect(),
        }
    }

    /// Plain `.abc` sprites, one layer each in one palette, at the
    /// [`Budget::FLAT`] budget (change it with [`Art::with_budget`]).
    pub fn plain(name: &'a str, frames: &[&'a [&'a str]], palette: Palette) -> Self {
        Self {
            name,
            budget: Budget::FLAT,
            frames: frames
                .iter()
                .map(|rows| vec![SpriteLayer::new(rows, palette, (0, 0))])
                .collect(),
        }
    }

    /// The same art under another budget.
    pub fn with_budget(self, budget: Budget) -> Self {
        Self { budget, ..self }
    }

    /// Frame `frame` (wrapping) as one actor; no layers when there are no
    /// frames.
    pub fn layers(&self, frame: usize) -> Layers<'_> {
        match self.frames.len() {
            0 => Layers::new(&[]),
            n => Layers::new(&self.frames[frame % n]),
        }
    }

    /// Its size in art px (the first frame's).
    pub fn size(&self) -> (i32, i32) {
        self.layers(0).size()
    }
}

/// Frames of one layer each: `.abc` rows in one palette, at the actor's
/// top-left. Gives a `&[&[SpriteLayer]]`; in a `const` or `static` the
/// layers are promoted to `'static`.
///
/// ```
/// use sandbox_ui::layers;
/// use sandbox_ui::pixel::{SpriteLayer, palette};
/// const UP: [&str; 2] = ["ab", "bc"];
/// const DOWN: [&str; 2] = ["bc", "ab"];
/// const WINGS: &[&[SpriteLayer]] =
///     layers!([palette::NAVY, palette::BLUE, palette::SKY]; UP, DOWN);
/// assert_eq!(WINGS.len(), 2);
/// ```
#[macro_export]
macro_rules! layers {
    ($palette:expr; $($rows:expr),+ $(,)?) => {
        &[$(&[$crate::pixel::SpriteLayer::new(&$rows, $palette, (0, 0))]),+]
    };
}

#[cfg(test)]
mod tests;
