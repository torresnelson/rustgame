//! A parallax starfield: layers of stars drifting at their own speeds
//! (far ones slower and dimmer), a few twinkling slowly, all streaking in
//! a jump to light speed. Every star's place comes from a hash of its
//! index and the distance travelled, never from a random number per
//! frame, so the same `travel` always draws the same sky: no flicker.
//!
//! `travel` is a distance in steps of normal flight (add one per step, or
//! more while speeding up), so a layer with `speed` 0.1 moves a pixel
//! every ten steps.

use pixelfont::Rect;

use super::paint::{fill, hash};
use crate::canvas::{Canvas, Rgb};

/// One layer of stars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub count: u32,
    /// Pixels per step of travel.
    pub speed: f32,
    pub color: Rgb,
}

/// Which way the stars drift: down the screen (flying up), or to the
/// left (flying right).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drift {
    Down,
    Left,
}

/// A star to draw: its top-left and a streak `length` long along the
/// drift (1 when not jumping).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub x: i32,
    pub y: i32,
    pub length: i32,
    pub color: Rgb,
}

/// A starfield `width` x `height` pixels, far layers first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Starfield<'a> {
    pub width: i32,
    pub height: i32,
    pub layers: &'a [Layer],
    pub drift: Drift,
}

/// One star in this many twinkles (never on the farthest layer).
pub const TWINKLE_EVERY: u32 = 5;
/// A twinkling star dims to the farther layer's colour for
/// `TWINKLE_DIM` steps of every `TWINKLE_CYCLE`.
pub const TWINKLE_CYCLE: u64 = 64;
pub const TWINKLE_DIM: u64 = 16;
/// A streak grows by this many pixels per unit of `warp` times speed.
pub const STREAK: f32 = 5.0;

impl Starfield<'_> {
    /// The stars of `layer` after `travel`; `warp` (0 for normal flight)
    /// streaks them; `steps` times the twinkling.
    pub fn stars(
        &self,
        layer: usize,
        travel: f32,
        warp: f32,
        steps: u64,
    ) -> impl Iterator<Item = Star> + '_ {
        let Layer {
            count,
            speed,
            color,
        } = self.layers[layer];
        let (along, across) = match self.drift {
            Drift::Down => (self.height as f32, self.width as f32),
            Drift::Left => (self.width as f32, self.height as f32),
        };
        (0..count).map(move |i| {
            let salt = layer as u64 + 1;
            let side = (hash(i as i64, 1, salt) * across) as i32;
            let base = hash(i as i64, 2, salt) * along;
            let length = 1 + (warp * speed * STREAK) as i32;
            let phase = (hash(i as i64, 3, salt) * TWINKLE_CYCLE as f32) as u64;
            let twinkles = layer > 0 && i % TWINKLE_EVERY == 0;
            let color = if twinkles && (steps + phase) % TWINKLE_CYCLE < TWINKLE_DIM {
                self.layers[layer - 1].color
            } else {
                color
            };
            match self.drift {
                Drift::Down => {
                    let y = (base + travel * speed).rem_euclid(along) as i32;
                    Star {
                        x: side,
                        y: y - length + 1,
                        length,
                        color,
                    }
                }
                Drift::Left => {
                    let x = (base - travel * speed).rem_euclid(along) as i32;
                    Star {
                        x,
                        y: side,
                        length,
                        color,
                    }
                }
            }
        })
    }

    /// Draw one layer on `area` (the field, whose top-left is the
    /// starfield's origin).
    pub fn draw_layer(
        &self,
        canvas: &mut Canvas,
        area: Rect,
        layer: usize,
        travel: f32,
        warp: f32,
        steps: u64,
    ) {
        for star in self.stars(layer, travel, warp, steps) {
            let (x, y) = (area.x + star.x, area.y + star.y);
            match self.drift {
                Drift::Down => {
                    fill(canvas, Rect::new(x, y, 1, star.length), area, star.color);
                    let over = star.y + star.length - self.height;
                    if over > 0 {
                        // A streak runs off the bottom and in again at the top.
                        fill(canvas, Rect::new(x, area.y, 1, over), area, star.color);
                    }
                }
                Drift::Left => {
                    fill(canvas, Rect::new(x, y, star.length, 1), area, star.color);
                    let over = star.x + star.length - self.width;
                    if over > 0 {
                        fill(canvas, Rect::new(area.x, y, over, 1), area, star.color);
                    }
                }
            }
        }
    }

    /// Draw every layer, far to near.
    pub fn draw(&self, canvas: &mut Canvas, area: Rect, travel: f32, warp: f32, steps: u64) {
        for layer in 0..self.layers.len() {
            self.draw_layer(canvas, area, layer, travel, warp, steps);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::{GREY, STAR_FAR, WHITE};

    const LAYERS: [Layer; 3] = [
        Layer {
            count: 40,
            speed: 0.1,
            color: STAR_FAR,
        },
        Layer {
            count: 20,
            speed: 0.2,
            color: GREY,
        },
        Layer {
            count: 10,
            speed: 0.4,
            color: WHITE,
        },
    ];

    fn field(drift: Drift) -> Starfield<'static> {
        Starfield {
            width: 120,
            height: 200,
            layers: &LAYERS,
            drift,
        }
    }

    #[test]
    fn the_same_travel_draws_the_same_sky() {
        for drift in [Drift::Down, Drift::Left] {
            let stars = field(drift);
            let area = Rect::new(4, 4, 120, 200);
            let mut a = Canvas::new(130, 210);
            let mut b = Canvas::new(130, 210);
            stars.draw(&mut a, area, 321.5, 0.0, 77);
            stars.draw(&mut b, area, 321.5, 0.0, 77);
            assert_eq!(a, b);
            let lit = (0..210)
                .flat_map(|y| (0..130).map(move |x| (x, y)))
                .filter(|&(x, y)| a.get(x, y) != Some((0, 0, 0)))
                .count();
            assert!(lit > 50, "{lit}");
        }
    }

    #[test]
    fn each_layer_drifts_at_its_own_speed() {
        for drift in [Drift::Down, Drift::Left] {
            let stars = field(drift);
            for (layer, l) in LAYERS.iter().enumerate() {
                let before: Vec<Star> = stars.stars(layer, 0.0, 0.0, 0).collect();
                let after: Vec<Star> = stars.stars(layer, 100.0, 0.0, 0).collect();
                assert_eq!(before.len(), l.count as usize);
                let step = (100.0 * l.speed).round() as i32;
                let moved = before
                    .iter()
                    .zip(&after)
                    .filter(|(a, b)| match drift {
                        Drift::Down => {
                            ((b.y - a.y).rem_euclid(200) - step).abs() <= 1 && a.x == b.x
                        }
                        Drift::Left => {
                            ((a.x - b.x).rem_euclid(120) - step).abs() <= 1 && a.y == b.y
                        }
                    })
                    .count();
                assert!(moved * 10 >= before.len() * 8, "layer {layer}: {moved}");
            }
        }
    }

    #[test]
    fn stars_stay_on_the_field_and_streak_in_a_jump() {
        let stars = field(Drift::Down);
        for layer in 0..LAYERS.len() {
            for star in stars.stars(layer, 1234.0, 0.0, 5) {
                assert!((0..120).contains(&star.x) && (0..200).contains(&star.y));
                assert_eq!(star.length, 1);
            }
        }
        let streak = stars.stars(2, 0.0, 24.0, 0).next().unwrap();
        assert!(streak.length > 10, "{streak:?}");
        // A streak is clipped to the field and wraps round.
        let mut canvas = Canvas::new(120, 200);
        let area = Rect::new(0, 0, 120, 200);
        stars.draw(&mut canvas, area, 50.0, 24.0, 0);
    }

    #[test]
    fn some_near_stars_twinkle_but_the_far_ones_never() {
        let stars = field(Drift::Down);
        let colors = |layer| -> Vec<Rgb> {
            (0..TWINKLE_CYCLE)
                .flat_map(|s| stars.stars(layer, 0.0, 0.0, s).map(|star| star.color))
                .collect()
        };
        assert!(colors(0).iter().all(|&c| c == STAR_FAR));
        let near = colors(2);
        assert!(near.contains(&WHITE) && near.contains(&GREY));
    }
}
