//! Chunky explosions: five frames of art drawn in two-pixel blocks
//! (flash, fireball, burst, break-up, smoke), hot colours for the first
//! three and cooler ones after, plus a few debris sparks flying out at
//! angles fixed by a seed, so a blast looks the same every time it is
//! drawn at the same age.
//!
//! Sized blasts (the collection kit's, from Skyfire's retro look):
//! [`draw_sized`] draws hand-drawn frames of [`BlastSize::Small`] (16 px),
//! [`BlastSize::Medium`] (24) or [`BlastSize::Large`] (32) in a game's
//! [`BlastTones`], with tumbling [`DEBRIS`] and [`SPARK`]s; [`PUFF`] is
//! the smoke puff's rows. [`BLAST`] and [`FIRE`] draw as they always did.

use std::f32::consts::TAU;

use pixelfont::Rect;

use super::paint::{fill, hash};
use super::palette::{GOLD, Palette, RUST, SCARLET, WHITE};
use super::sprite::{Look, Sprite};
use crate::canvas::{Canvas, Rgb};

mod sized;

pub use sized::*;

/// Frames in [`BLAST`].
pub const FRAMES: u32 = 5;
/// Frames drawn in the hot palette; the rest are cooling.
pub const HOT_FRAMES: usize = 3;

/// An explosion 16 x 16 in five frames, drawn in two-pixel blocks: flash,
/// fireball, burst, break-up, smoke.
#[rustfmt::skip]
pub const BLAST: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        "................",
        "................",
        "....bbccccbb....",
        "....bbccccbb....",
        "....cccccccc....",
        "....cccccccc....",
        "....cccccccc....",
        "....cccccccc....",
        "....bbccccbb....",
        "....bbccccbb....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "......aa........",
        "......aa........",
        "..aabbbbbbbb....",
        "..aabbbbbbbb....",
        "..bbbbccccbbbbaa",
        "..bbbbccccbbbbaa",
        "..bbccccccccbbaa",
        "..bbccccccccbbaa",
        "aabbccccccccbbaa",
        "aabbccccccccbbaa",
        "aabbbbccccbbbbaa",
        "aabbbbccccbbbbaa",
        "..aabbbbbbbb....",
        "..aabbbbbbbb....",
        "......aaaaaa....",
        "......aaaaaa....",
    ],
    [
        "......aa..aa....",
        "......aa..aa....",
        "..aabbbbbbbbaa..",
        "..aabbbbbbbbaa..",
        "..bbbbbbbbbbbbaa",
        "..bbbbbbbbbbbbaa",
        "..bbbbccccbbbb..",
        "..bbbbccccbbbb..",
        "aabbbbccccbbbbaa",
        "aabbbbccccbbbbaa",
        "..bbbbbbbbbbbbaa",
        "..bbbbbbbbbbbbaa",
        "....bbbbbbbbaa..",
        "....bbbbbbbbaa..",
        "....aa..aa......",
        "....aa..aa......",
    ],
    [
        "....aa..aaaa....",
        "....aa..aaaa....",
        "......bbbb..aa..",
        "......bbbb..aa..",
        "....bbbbbbbb..aa",
        "....bbbbbbbb..aa",
        "aabbbb......bb..",
        "aabbbb......bb..",
        "..bbbb......bbaa",
        "..bbbb......bbaa",
        "....bb..bbbbaaaa",
        "....bb..bbbbaaaa",
        "....aabbbb..aa..",
        "....aabbbb..aa..",
        "....aa..........",
        "....aa..........",
    ],
    [
        "....aa..........",
        "....aa..........",
        "aaaa........aa..",
        "aaaa........aa..",
        "aa..............",
        "aa..............",
        "..............aa",
        "..............aa",
        "..............aa",
        "..............aa",
        "................",
        "................",
        "aaaa........aa..",
        "aaaa........aa..",
        "..aaaa......aa..",
        "..aaaa......aa..",
    ],
];

/// An explosion's colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blast {
    /// The first [`HOT_FRAMES`] frames.
    pub hot: Palette,
    /// The frames after.
    pub cool: Palette,
    /// Debris colours: for the first half of the blast, then the second.
    pub sparks: [Rgb; 2],
    /// How many debris sparks fly out.
    pub pieces: i64,
}

/// A fire explosion: white heart, gold and scarlet flames, rust smoke.
pub const FIRE: Blast = Blast {
    hot: [SCARLET, GOLD, WHITE],
    cool: [RUST, SCARLET, GOLD],
    sparks: [GOLD, SCARLET],
    pieces: 6,
};

/// One explosion on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub center: (i32, i32),
    /// Steps since it began.
    pub age: u32,
    /// Steps it lasts.
    pub steps: u32,
    /// Pixels per art pixel: 1 for 16 x 16, 2 for a big 32 x 32 one.
    pub scale: i32,
    /// How fast the debris flies, px per step.
    pub speed: f32,
    /// Fixes the debris angles (for example from where it happened).
    pub seed: i64,
}

impl Blast {
    /// Which frame shows `age` steps into a blast lasting `steps`, or
    /// `None` once it is over.
    pub fn frame(age: u32, steps: u32) -> Option<usize> {
        (age < steps).then(|| (age * FRAMES / steps).min(FRAMES - 1) as usize)
    }

    /// The colours of `frame`.
    pub fn palette(&self, frame: usize) -> Palette {
        if frame < HOT_FRAMES {
            self.hot
        } else {
            self.cool
        }
    }

    /// Where the debris sparks are (their top-lefts; each 2 x 2 px).
    pub fn debris(&self, burst: Burst) -> impl Iterator<Item = (i32, i32)> {
        let (cx, cy) = burst.center;
        let reach = 4.0 + burst.age as f32 * burst.speed;
        (0..self.pieces).map(move |k| {
            let angle = hash(burst.seed, k, 11) * TAU;
            (
                cx + (angle.cos() * reach) as i32,
                cy + (angle.sin() * reach) as i32,
            )
        })
    }

    /// Draw the blast clipped to `area` (nothing once it is over).
    pub fn draw(&self, canvas: &mut Canvas, burst: Burst, area: Rect) {
        let Some(frame) = Blast::frame(burst.age, burst.steps) else {
            return;
        };
        let half = 8 * burst.scale;
        let (cx, cy) = burst.center;
        Sprite::new(&BLAST[frame]).draw_as(
            canvas,
            (cx - half, cy - half),
            &self.palette(frame),
            Look::scaled(burst.scale),
            area,
        );
        let color = if burst.age < burst.steps / 2 {
            self.sparks[0]
        } else {
            self.sparks[1]
        };
        for (x, y) in self.debris(burst) {
            fill(canvas, Rect::new(x, y, 2, 2), area, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burst(age: u32) -> Burst {
        Burst {
            center: (40, 40),
            age,
            steps: 20,
            scale: 1,
            speed: 1.3,
            seed: 7,
        }
    }

    #[test]
    fn the_frames_are_well_formed_and_run_hot_then_cool() {
        for frame in &BLAST {
            let sprite = Sprite::new(frame);
            assert_eq!(sprite.check(), Ok(()));
            assert_eq!(sprite.size(), (16, 16));
        }
        let frames: Vec<Option<usize>> = (0..21).map(|age| Blast::frame(age, 20)).collect();
        assert_eq!(frames[0], Some(0));
        assert_eq!(frames[19], Some(4));
        assert_eq!(frames[20], None);
        assert!(frames.windows(2).all(|w| w[1].is_none() || w[0] <= w[1]));
        assert_eq!(FIRE.palette(0), FIRE.hot);
        assert_eq!(FIRE.palette(4), FIRE.cool);
        // The last frame is only smoke.
        assert!(BLAST[4].iter().all(|r| !r.contains(['b', 'c'])));
    }

    #[test]
    fn debris_flies_out_the_same_way_every_time() {
        let near: Vec<_> = FIRE.debris(burst(2)).collect();
        let far: Vec<_> = FIRE.debris(burst(12)).collect();
        assert_eq!(near.len(), 6);
        assert_eq!(near, FIRE.debris(burst(2)).collect::<Vec<_>>());
        let distance = |(x, y): (i32, i32)| ((x - 40) as f32).hypot((y - 40) as f32);
        for (a, b) in near.iter().zip(&far) {
            assert!(distance(*b) > distance(*a) + 8.0, "{a:?} {b:?}");
        }
    }

    #[test]
    fn a_blast_draws_inside_its_area_and_ends() {
        let area = Rect::new(30, 30, 20, 20);
        let mut canvas = Canvas::new(80, 80);
        FIRE.draw(&mut canvas, burst(1), area);
        let lit: Vec<(i32, i32)> = (0..80)
            .flat_map(|y| (0..80).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) != Some((0, 0, 0)))
            .collect();
        assert!(!lit.is_empty());
        assert!(
            lit.iter()
                .all(|&(x, y)| (30..50).contains(&x) && (30..50).contains(&y))
        );
        assert!(lit.iter().any(|&(x, y)| canvas.get(x, y) == Some(WHITE)));
        let mut canvas = Canvas::new(80, 80);
        FIRE.draw(&mut canvas, burst(20), area);
        assert_eq!(canvas, Canvas::new(80, 80));
    }
}
