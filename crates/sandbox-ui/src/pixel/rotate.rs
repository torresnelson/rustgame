//! Pre-rotated ramp art, made once at start-up: turrets, boss parts,
//! homing shots and debris turn through a cache of frames instead of
//! being resampled every frame (never the ship or enemy bodies: the
//! hi-bit rules keep those upright).
//!
//! The method is the RotSprite idea (Xenowhirl's): enlarge the art 8
//! times with Scale2x (EPX) three times, which rounds diagonal edges
//! without inventing colours, rotate that with nearest-neighbour
//! sampling, and sample it back down at the art's own size. Edges stay
//! clean pixel art (no mixels, no blended colours), and every pixel of
//! a frame is a symbol of the source. It is about 100 lines here rather
//! than a dependency (the `rotsprite` crate brings its own image types
//! and float rotation).
//!
//! All maths is integer (a 64-step sine table in 16.16 fixed point), so
//! native and wasm builds make the same frames bit for bit.

use super::fine::{Art, Frame};

/// Angles in a whole turn, the finest a cache can step.
pub const TURN: i32 = 64;

/// `sin(i / 64 of a turn)` for `i` in 0..=16 (a quarter turn), in 16.16
/// fixed point: `round(65536 * sin(i * pi / 32))`.
const SIN_Q16: [i64; 17] = [
    0, 6424, 12785, 19024, 25080, 30893, 36410, 41576, 46341, 50660, 54491, 57798, 60547, 62714,
    64277, 65220, 65536,
];

/// The sine of `angle` 64ths of a turn, 16.16 fixed point.
pub fn sin_q16(angle: i32) -> i64 {
    let a = angle.rem_euclid(TURN);
    match a / 16 {
        0 => SIN_Q16[a as usize],
        1 => SIN_Q16[(32 - a) as usize],
        2 => -SIN_Q16[(a - 32) as usize],
        _ => -SIN_Q16[(64 - a) as usize],
    }
}

/// The cosine of `angle` 64ths of a turn, 16.16 fixed point.
pub fn cos_q16(angle: i32) -> i64 {
    sin_q16(angle + TURN / 4)
}

/// The art twice as large by Scale2x (EPX): each symbol becomes four,
/// and a corner takes a neighbour's symbol where two neighbours agree,
/// so stairs become smooth diagonals. Off the edge counts as clear.
pub fn scale2x(art: &impl Art) -> Frame {
    let (w, h) = art.size();
    let src = Frame::of(art);
    let mut out = Frame::clear(w * 2, h * 2);
    for y in 0..h {
        for x in 0..w {
            let e = src.get(x, y);
            let (b, d, f, hh) = (
                src.get(x, y - 1),
                src.get(x - 1, y),
                src.get(x + 1, y),
                src.get(x, y + 1),
            );
            let (mut e0, mut e1, mut e2, mut e3) = (e, e, e, e);
            if b != hh && d != f {
                if d == b {
                    e0 = d;
                }
                if b == f {
                    e1 = f;
                }
                if d == hh {
                    e2 = d;
                }
                if hh == f {
                    e3 = f;
                }
            }
            out.set(2 * x, 2 * y, e0);
            out.set(2 * x + 1, 2 * y, e1);
            out.set(2 * x, 2 * y + 1, e2);
            out.set(2 * x + 1, 2 * y + 1, e3);
        }
    }
    out
}

/// The size every rotation of a `w` x `h` art fits in, centred like the
/// art: its diagonal, rounded up, padded evenly on each side.
pub fn rotated_size(w: i32, h: i32) -> (i32, i32) {
    let diagonal = ((w * w + h * h) as u32).isqrt() as i32;
    let diagonal = if diagonal * diagonal < w * w + h * h {
        diagonal + 1
    } else {
        diagonal
    };
    let pad = |side: i32| ((diagonal - side).max(0) + 1) / 2;
    (w + 2 * pad(w), h + 2 * pad(h))
}

/// The art (`src`, and `big`, it enlarged 8 times) turned clockwise by
/// `angle` 64ths of a turn round its centre and sampled back at the
/// art's own scale into a frame of `size`, sharing the art's centre.
/// Quarter turns sample the art itself, so they are exact.
fn turn(src: &Frame, big: &Frame, angle: i32, size: (i32, i32)) -> Frame {
    let (w, h) = src.size();
    let exact = angle.rem_euclid(TURN / 4) == 0;
    let (sin, cos) = (sin_q16(angle), cos_q16(angle));
    let (out_w, out_h) = size;
    let mut frame = Frame::clear(out_w, out_h);
    for oy in 0..out_h {
        for ox in 0..out_w {
            // The pixel's centre from the frame's centre, in half pixels.
            let dx = (2 * ox + 1 - out_w) as i64;
            let dy = (2 * oy + 1 - out_h) as i64;
            // Turned back (counter-clockwise) into the art.
            let sx = dx * cos + dy * sin;
            let sy = dy * cos - dx * sin;
            // Half pixels in 16.16 to the 8x art's pixels: * 4, plus
            // the art's half size (4 w) to move the origin to its corner.
            let u = ((sx * 4) >> 16) + 4 * w as i64;
            let v = ((sy * 4) >> 16) + 4 * h as i64;
            let symbol = if exact {
                src.get(u.div_euclid(8) as i32, v.div_euclid(8) as i32)
            } else {
                big.get(u as i32, v as i32)
            };
            frame.set(ox, oy, symbol);
        }
    }
    frame
}

/// The art turned clockwise by `angle` 64ths of a turn, in a frame of
/// [`rotated_size`] centred on the art's centre.
pub fn rotate(art: &impl Art, angle: i32) -> Frame {
    let src = Frame::of(art);
    let big = scale2x(&scale2x(&scale2x(art)));
    let (w, h) = art.size();
    turn(&src, &big, angle, rotated_size(w, h))
}

/// A cache of one art turned through a whole circle in even steps,
/// made once (at start-up) and drawn like any art, centred with
/// [`Art::centred_at`]. Frame 0 is the art as drawn; frame `i` is it
/// turned clockwise by `i` steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotations {
    frames: Vec<Frame>,
}

impl Rotations {
    /// `count` frames round the circle: a divisor of [`TURN`] (4, 8, 16,
    /// 32 or 64); other counts take the next smaller one that is.
    pub fn new(art: &impl Art, count: usize) -> Self {
        let count = (count.clamp(1, TURN as usize) as u32).ilog2();
        let count = 1_i32 << count;
        let step = TURN / count;
        let src = Frame::of(art);
        let big = scale2x(&scale2x(&scale2x(art)));
        let (w, h) = art.size();
        let size = rotated_size(w, h);
        let frames = (0..count)
            .map(|i| turn(&src, &big, i * step, size))
            .collect();
        Self { frames }
    }

    /// How many frames the circle has.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Whether there are no frames (never, from [`Rotations::new`]).
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Frame `i`, counted round the circle (any `i`).
    pub fn frame(&self, i: usize) -> &Frame {
        &self.frames[i % self.frames.len()]
    }

    /// The frame whose turn points art drawn facing up (toward -y) most
    /// nearly along `(dx, dy)` (screen pixels, y down): a turret's aim.
    /// Plain float multiplies and adds, which native and wasm round the
    /// same way.
    pub fn toward(&self, (dx, dy): (f32, f32)) -> usize {
        let step = TURN / self.frames.len() as i32;
        (0..self.frames.len())
            .map(|i| {
                let angle = i as i32 * step;
                // "Up" turned clockwise by the angle: (sin, -cos).
                let (sin, cos) = (sin_q16(angle) as f32, cos_q16(angle) as f32);
                (i, dx * sin - dy * cos)
            })
            .fold(
                (0, f32::MIN),
                |best, (i, dot)| {
                    if dot > best.1 { (i, dot) } else { best }
                },
            )
            .0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::fine::RampSprite;

    #[rustfmt::skip]
    const NEEDLE: [&str; 6] = [
        "..W..",
        "..7..",
        ".a6a.",
        ".a5a.",
        "..4..",
        "..3..",
    ];

    fn symbols(frame: &Frame) -> Vec<u8> {
        frame.symbols()
    }

    #[test]
    fn the_sine_table_is_a_whole_circle() {
        assert_eq!(sin_q16(0), 0);
        assert_eq!(sin_q16(16), 65536);
        assert_eq!(sin_q16(32), 0);
        assert_eq!(sin_q16(48), -65536);
        assert_eq!(cos_q16(0), 65536);
        assert_eq!(cos_q16(32), -65536);
        for a in 0..TURN {
            let (s, c) = (sin_q16(a) as f64, cos_q16(a) as f64);
            let one = (s * s + c * c).sqrt() / 65536.0;
            assert!((one - 1.0).abs() < 1e-4, "{a}: {one}");
            assert_eq!(sin_q16(a), sin_q16(a + TURN));
            assert_eq!(sin_q16(-a), -sin_q16(a));
        }
    }

    #[test]
    fn scale2x_doubles_and_rounds_stairs() {
        let stair = RampSprite::new(&["7.", "77"]);
        let big = scale2x(&stair);
        assert_eq!(big.size(), (4, 4));
        let rows: Vec<String> = (0..4)
            .map(|r| String::from_utf8(big.row(r).to_vec()).unwrap())
            .collect();
        // The corners round off: a diagonal edge, not a stair.
        assert_eq!(rows, ["77..", "777.", "7777", ".777"]);
        // A lone pixel stays a block.
        let dot = scale2x(&RampSprite::new(&["W"]));
        assert_eq!(dot, Frame::of(&RampSprite::new(&["WW", "WW"])));
    }

    #[test]
    fn rotation_keeps_the_art_and_its_symbols() {
        let needle = RampSprite::new(&NEEDLE);
        let size = rotated_size(5, 6);
        assert_eq!(size, (9, 8));
        let turns = Rotations::new(&needle, 16);
        assert_eq!(turns.len(), 16);
        for i in 0..16 {
            let frame = turns.frame(i);
            assert_eq!(frame.size(), size);
            // No new colours: every symbol is one of the art's.
            let used = symbols(frame);
            assert!(used.iter().all(|s| needle.symbols().contains(s)), "{i}");
            assert_eq!(frame.check(), Ok(()));
        }
        // Frame 0 is the art itself, padded.
        let zero = turns.frame(0);
        for y in 0..6 {
            for x in 0..5 {
                assert_eq!(
                    zero.get(x + 2, y + 1),
                    NEEDLE[y as usize].as_bytes()[x as usize]
                );
            }
        }
    }

    #[test]
    fn quarter_turns_are_exact() {
        let needle = RampSprite::new(&NEEDLE);
        let turns = Rotations::new(&needle, 4);
        let (w, h) = turns.frame(0).size();
        // A half turn is the art upside down and mirrored, pixel for
        // pixel (the frame is centred on the art).
        let (zero, half) = (turns.frame(0), turns.frame(2));
        for y in 0..h {
            for x in 0..w {
                assert_eq!(zero.get(x, y), half.get(w - 1 - x, h - 1 - y), "({x}, {y})");
            }
        }
        // A quarter turn clockwise sends the tip (up) to the right.
        let quarter = turns.frame(1);
        let tip = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .find(|&(x, y)| quarter.get(x, y) == b'W')
            .unwrap();
        assert!(tip.0 > w / 2 + 1, "{tip:?}");
    }

    #[test]
    fn toward_picks_the_frame_that_points_that_way() {
        let turns = Rotations::new(&RampSprite::new(&NEEDLE), 16);
        assert_eq!(turns.toward((0.0, -1.0)), 0, "up");
        assert_eq!(turns.toward((1.0, 0.0)), 4, "right");
        assert_eq!(turns.toward((0.0, 1.0)), 8, "down");
        assert_eq!(turns.toward((-1.0, 0.0)), 12, "left");
        assert_eq!(turns.toward((1.0, -1.0)), 2, "up and right");
        assert_eq!(turns.frame(17), turns.frame(1));
        // Counts that do not divide the turn round down.
        assert_eq!(Rotations::new(&RampSprite::new(&NEEDLE), 12).len(), 8);
    }

    #[test]
    fn rotation_is_the_same_every_time() {
        // Integer maths only: the same frames on every platform. A
        // checksum pins them, so a change in the method is noticed.
        let turns = Rotations::new(&RampSprite::new(&NEEDLE), 16);
        let sum = (0..16).fold(0u64, |acc, i| {
            let f = turns.frame(i);
            let (w, h) = f.size();
            (0..h as usize).fold(acc, |acc, r| {
                f.row(r)
                    .iter()
                    .fold(acc, |a, &b| a.wrapping_mul(31).wrapping_add(b as u64))
            }) ^ (w as u64)
        });
        assert_eq!(turns, Rotations::new(&RampSprite::new(&NEEDLE), 16));
        assert_eq!(sum, 2_898_157_559_024_700_736);
    }
}
