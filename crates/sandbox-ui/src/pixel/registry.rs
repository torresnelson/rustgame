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

use super::palette::{BLACK, MASTER, Palette};
use super::sprite::{Layers, Look, SpriteLayer};
use crate::canvas::{Canvas, Rgb};
use pixelfont::Rect;

/// How many px art may reach past its hit box on each side, centred on
/// it (decision 11 (a): a 10 px player may draw 18 px wide without a
/// rules change). Skyfire's own art keeps 0 (art equal to the box).
pub const ART_MARGIN: i32 = 4;

/// The most layers and distinct colours (BLACK not counted) an actor may
/// have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// The most layers a frame may stack.
    pub layers: usize,
    /// The most distinct colours a frame may show, BLACK not counted.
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
    /// The layers and colours each frame may use.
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

/// Every layer of every frame is well formed ([`Layers::check`]: only
/// `.abc`, even rows, some colour, a non-negative offset) with at most
/// three letters, every entry has a frame, and no two entries share a
/// name.
pub fn check_layers(art: &[Art]) -> Vec<String> {
    let mut misses = Vec::new();
    for (i, a) in art.iter().enumerate() {
        if art[..i].iter().any(|b| b.name == a.name) {
            misses.push(format!("{}: two entries share the name", a.name));
        }
        if a.frames.is_empty() {
            misses.push(format!("{}: no frames", a.name));
        }
        for (f, frame) in a.frames.iter().enumerate() {
            if let Err(e) = Layers::new(frame).check() {
                misses.push(format!("{} frame {f}: {e}", a.name));
            }
            for (l, layer) in frame.iter().enumerate() {
                let letters = layer.sprite.letters().len();
                if letters > 3 {
                    misses.push(format!("{} frame {f} layer {l}: {letters} letters", a.name));
                }
            }
        }
    }
    misses
}

/// Every frame keeps its entry's [`Budget`]: at most `layers` layers and
/// `colors` distinct colours shown, BLACK (the keyline's) not counted
/// (Skyfire's `every_actor_keeps_its_layer_budget`).
pub fn check_budgets(art: &[Art]) -> Vec<String> {
    let mut misses = Vec::new();
    for a in art {
        let budget = a.budget;
        for (f, frame) in a.frames.iter().enumerate() {
            if frame.len() > budget.layers {
                misses.push(format!(
                    "{} frame {f}: {} layers, budget {}",
                    a.name,
                    frame.len(),
                    budget.layers
                ));
            }
            let colors = Layers::new(frame)
                .colors()
                .into_iter()
                .filter(|&c| c != BLACK)
                .count();
            if colors > budget.colors {
                misses.push(format!(
                    "{} frame {f}: {colors} colours, budget {}",
                    a.name, budget.colors
                ));
            }
        }
    }
    misses
}

/// Every frame of an entry is the size of its first.
pub fn check_frames(art: &[Art]) -> Vec<String> {
    let mut misses = Vec::new();
    for a in art {
        let size = a.size();
        for f in 1..a.frames.len() {
            let other = a.layers(f).size();
            if other != size {
                misses.push(format!(
                    "{} frame {f}: {other:?}, frame 0 is {size:?}",
                    a.name
                ));
            }
        }
    }
    misses
}

/// Every colour of every layer's palette (all three, used or not) is one
/// of the [`MASTER`] colours: strictly, not
/// [`is_master`](super::palette::is_master), which also takes the hi-bit
/// ramp steps.
pub fn check_master(art: &[Art]) -> Vec<String> {
    let named: Vec<(&str, Rgb)> = art
        .iter()
        .flat_map(|a| {
            a.frames
                .iter()
                .flatten()
                .flat_map(move |layer| layer.palette.map(|c| (a.name, c)))
        })
        .collect();
    check_colors(&named)
}

/// Every named colour is one of the [`MASTER`] colours (strictly): for
/// the sub-palettes a game draws with outside its registered art. A
/// colour repeated under one name is reported once.
pub fn check_colors(colors: &[(&str, Rgb)]) -> Vec<String> {
    let mut misses: Vec<String> = Vec::new();
    for (name, c) in colors.iter().filter(|(_, c)| !MASTER.contains(c)) {
        let miss = format!("{name}: {c:?} is not master");
        if !misses.contains(&miss) {
            misses.push(miss);
        }
    }
    misses
}

/// Every entry with a hit box (`hit_box(name)`, in art px, rounded the
/// way the game rounds it) covers it, centred on it, reaching at most
/// `margin` px past it on each side: the art's size minus the box's is
/// even (so it can sit centred) and from 0 to `2 * margin`, each way.
/// A margin of 0 is Skyfire's rule (art equal to the box); a game passes
/// [`ART_MARGIN`] (decision 11 (a)). Entries without a hit box are
/// skipped.
pub fn check_sizes(
    art: &[Art],
    hit_box: impl Fn(&str) -> Option<(i32, i32)>,
    margin: i32,
) -> Vec<String> {
    let fits = |art: i32, hit: i32| {
        let over = art - hit;
        (0..=2 * margin).contains(&over) && over % 2 == 0
    };
    let mut misses = Vec::new();
    for a in art {
        let Some((w, h)) = hit_box(a.name) else {
            continue;
        };
        let (aw, ah) = a.size();
        if !fits(aw, w) || !fits(ah, h) {
            misses.push(format!(
                "{}: art {aw} x {ah} on a {w} x {h} hit box (up to {margin} px a side, centred)",
                a.name
            ));
        }
    }
    misses
}

/// Every frame draws inside its own box (Skyfire's `family_draws`): each
/// frame drawn at (2, 2) on a black canvas 4 px larger than the entry
/// each way lights nothing outside the entry's box.
pub fn check_draws_inside(art: &[Art]) -> Vec<String> {
    let mut misses = Vec::new();
    for a in art {
        let (w, h) = a.size();
        for f in 0..a.frames.len() {
            let mut canvas = Canvas::new(w + 4, h + 4);
            let area = Rect::new(0, 0, w + 4, h + 4);
            a.layers(f).draw(&mut canvas, (2, 2), Look::PLAIN, area);
            let inside = |x: i32, y: i32| (2..w + 2).contains(&x) && (2..h + 2).contains(&y);
            let outside = (0..h + 4)
                .flat_map(|y| (0..w + 4).map(move |x| (x, y)))
                .find(|&(x, y)| canvas.get(x, y) != Some(BLACK) && !inside(x, y));
            if let Some((x, y)) = outside {
                misses.push(format!(
                    "{} frame {f}: draws outside its box at ({}, {})",
                    a.name,
                    x - 2,
                    y - 2
                ));
            }
        }
    }
    misses
}

/// Only the entries `may` allows show any of the reserved `hues` (a
/// game's own danger colours, decision 2 (a); Skyfire's rule B4 in
/// `bullet_hues_are_reserved`), in any frame. The colours a frame shows
/// count, not the unused ones of its palettes.
pub fn check_reserved(art: &[Art], hues: &[Rgb], may: impl Fn(&Art) -> bool) -> Vec<String> {
    let mut misses = Vec::new();
    for a in art.iter().filter(|a| !may(a)) {
        for f in 0..a.frames.len() {
            let worn: Vec<Rgb> = a
                .layers(f)
                .colors()
                .into_iter()
                .filter(|c| hues.contains(c))
                .collect();
            if !worn.is_empty() {
                misses.push(format!("{} frame {f}: wears reserved {worn:?}", a.name));
            }
        }
    }
    misses
}

#[cfg(test)]
mod tests;
