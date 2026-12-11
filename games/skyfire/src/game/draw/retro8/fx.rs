//! Retro8 effects drawing: explosions, debris, sparks, smoke, a
//! wreck's burn and the bomb's screen flash. No blends (decision 3):
//! hand frames, ordered dithers and palette cycles only, all opaque.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::fx`, palettes in `palette::retro8::fx`. Hooks
//! (called from the shared code, phase 0): [`explode`] (`fx::explode`,
//! so every blast: kills, the ship, the boss's chain, the wreck),
//! [`draw_sparks`] (`Game::draw_sparks`). For the boss family (F3) and
//! the integrator: [`burst`] (a blast of a given [`Size`], the wreck's
//! chain at [`Size::Medium`]), [`smoke_plume`] (a broken part),
//! [`burn`] (a wreck's hull on fire) and [`bomb_flash`] (the bomb's
//! screen flash, once `Game::draw_field` calls it).
//!
//! Draw order is the shared code's: blasts under the shots, the ship
//! and every enemy bullet (rule B1), so a pellet always reads on top of
//! a blast with its black keyline and white core.

use super::super::fx::Explosion;
use super::*;
use crate::palette::retro8::fx as pal;
use crate::sprites::retro8::fx::{self as art, Size};
use sandbox_ui::pixel::{Dither, Sprite};

/// Debris flies out this fast at first, px a step, slowing to a stop
/// at the end of the blast.
pub const DEBRIS_SPEED: f32 = 1.6;
/// A tumbling chunk turns to its next pose every this many steps.
pub const DEBRIS_TUMBLE: u32 = 3;
/// A wreck's tongues of fire change shape every this many steps.
pub const BURN_HOLD: u64 = 4;
/// A smoke puff's life (steps): it rises and swells, dithers away,
/// then starts again.
pub const PUFF_STEPS: u64 = 36;
/// Puffs in the air at once over a broken part: a plume, not a ball.
pub const PUFFS: u64 = 3;
/// Sparks spit from a broken part for 4 steps in every this many.
pub const SPIT_EVERY: u64 = 30;

/// The blast an [`Explosion`] of `size` draws: 1 small, 2 (and up)
/// large. The core tells only small from big (`Pop::big`), so a medium
/// blast is drawn only where the caller asks for one ([`burst`]).
pub fn size_of(size: i32) -> Size {
    if size >= 2 { Size::Large } else { Size::Small }
}

/// The blast `blast` (centre, age of steps, size 1 or 2, seed): its
/// frame at its size, with its debris and sparks.
pub fn explode(canvas: &mut Canvas, blast: Explosion, area: Rect) {
    let Explosion {
        centre,
        age,
        steps,
        size,
        seed,
    } = blast;
    burst(canvas, size_of(size), centre, (age, steps), seed, area);
}

/// A blast of `size` centred on `centre`, `age` steps into a life of
/// `steps`: its hand-drawn frame, the debris it throws and, for medium
/// and large ones, its sparks. `seed` sets the debris's and sparks'
/// headings, so the same arguments always draw the same.
pub fn burst(
    canvas: &mut Canvas,
    size: Size,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    let Some(frame) = size.frame(age, steps) else {
        return;
    };
    let entry = size.entry();
    let (w, h) = entry.size();
    entry
        .layers(frame)
        .draw(canvas, (cx - w / 2, cy - h / 2), Look8::PLAIN, area);
    // Nothing flies out of the first star.
    if frame > 0 {
        debris(canvas, size, (cx, cy), (age, steps), seed, area);
        sparks(canvas, size, (cx, cy), (age, steps), seed, area);
    }
}

/// Chunks thrown by a blast: [`art::DEBRIS`] tumbling out from under
/// the fireball's edge, hot for the first half of the blast and cooled
/// after, slowing to a stop and gone before the smoke.
fn debris(
    canvas: &mut Canvas,
    size: Size,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    if age * 5 >= steps * 4 {
        return;
    }
    let (count, start) = match size {
        Size::Small => (3, 3.0),
        Size::Medium => (5, 5.0),
        Size::Large => (7, 7.0),
    };
    let palette = if age * 2 < steps {
        pal::DEBRIS
    } else {
        pal::DEBRIS_COOL
    };
    let t = age as f32;
    let life = steps.max(1) as f32;
    for k in 0..count {
        let angle = TAU * (k as f32 + hash(seed, k, 11)) / count as f32;
        let speed = DEBRIS_SPEED * (0.7 + 0.6 * hash(seed, k, 13));
        // Slows evenly to a stop at the end of the blast.
        let reach = start + speed * t * (1.0 - t / (2.0 * life));
        let x = cx + (angle.cos() * reach).round() as i32;
        let y = cy + (angle.sin() * reach).round() as i32;
        let pose = ((age / DEBRIS_TUMBLE) as usize + k as usize) % art::DEBRIS.len();
        Sprite::new(&art::DEBRIS[pose]).draw(canvas, (x - 2, y - 2), &palette, area);
    }
}

/// A medium or large blast's sparks: white-hot crosses, then streaks
/// flying out ahead of the debris, then points, all in the first two
/// fifths of the blast.
fn sparks(
    canvas: &mut Canvas,
    size: Size,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    let count = match size {
        Size::Small => return,
        Size::Medium => 4,
        Size::Large => 6,
    };
    if age * 5 >= steps * 2 {
        return;
    }
    let (w, _) = size.entry().size();
    let reach = (w / 3) as f32 + 2.2 * age as f32;
    let phase = if age < 3 {
        0
    } else if age * 10 < steps * 3 {
        1
    } else {
        2
    };
    for k in 0..count {
        let angle = TAU * (k as f32 + 0.5 + hash(seed, k, 17) * 0.6) / count as f32;
        let (dx, dy) = (angle.cos(), angle.sin());
        spark(
            canvas,
            phase,
            (cx + (dx * reach) as i32, cy + (dy * reach) as i32),
            (dx, dy),
            pal::FLASH,
            area,
        );
    }
}

/// One [`art::SPARK`] in `phase` (0 cross, 1 streak, 2 point) centred
/// on `at`, its streak turned to the heading `(dx, dy)` by flips.
fn spark(
    canvas: &mut Canvas,
    phase: usize,
    (x, y): (i32, i32),
    (dx, dy): (f32, f32),
    palette: sandbox_ui::pixel::Palette,
    area: Rect,
) {
    let look = Look8 {
        flip_x: dx < 0.0,
        flip_y: dy < 0.0,
        scale: 1,
    };
    let art = &art::SPARK[phase.min(art::SPARK.len() - 1)];
    Sprite::new(art).draw_as(canvas, (x - 1, y - 1), &palette, look, area);
}

/// Each plated hit's sparks (`Game::draw_sparks`): `SPARK_COUNT` steel
/// sparks flying out from the hit, a white cross as it lands, silver
/// streaks, then grey points.
pub fn draw_sparks(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    for hit in &game.sparks {
        let age = game.steps.saturating_sub(hit.step);
        if age >= SPARK_STEPS {
            continue;
        }
        let (x, y) = layout.to_canvas((hit.x, hit.y));
        let seed = (hit.x * 7.0 + hit.y * 13.0) as i64;
        plated_sparks(canvas, (x, y), age, seed, area);
    }
}

/// The sparks of one plated hit at `at`, `age` steps old (of
/// `SPARK_STEPS`).
pub fn plated_sparks(canvas: &mut Canvas, (x, y): (i32, i32), age: u64, seed: i64, area: Rect) {
    let phase = (age * 3 / SPARK_STEPS.max(1)) as usize;
    let reach = 2.0 + 1.5 * age as f32;
    for k in 0..SPARK_COUNT {
        let angle = TAU * (k as f32 + hash(seed, k as i64, 31)) / SPARK_COUNT as f32;
        let (dx, dy) = (angle.cos(), angle.sin());
        let at = (
            x + (dx * reach).round() as i32,
            y + (dy * reach).round() as i32,
        );
        spark(canvas, phase, at, (dx, dy), pal::SPARK, area);
    }
}

/// Smoke rising from a broken part at `centre`: [`PUFFS`] puffs
/// ([`art::PUFF`]) swelling as they climb and drift right, dithering
/// away at the top; and every [`SPIT_EVERY`] steps a spit of hot
/// sparks. Steady: the same step draws the same. For the boss family
/// (F3), in place of the hi-bit `boss::smoke`.
#[cfg_attr(not(test), allow(dead_code))] // until F3's broken parts call it
pub fn smoke_plume(canvas: &mut Canvas, (cx, cy): (i32, i32), steps: u64, seed: i64, area: Rect) {
    let seed_u = seed.unsigned_abs();
    for i in 0..PUFFS {
        let t = (steps + seed_u * 17 + i * PUFF_STEPS / PUFFS) % PUFF_STEPS;
        let pose = (t * art::PUFF.len() as u64 / PUFF_STEPS) as usize;
        let t = t as i32;
        let sway = (hash(seed, i as i64, 61) * 4.0) as i32;
        let at = (cx + t / 4 + sway - 6, cy - 6 - t * 3 / 5);
        Sprite::new(&art::PUFF[pose]).draw(canvas, at, &pal::SMOKE, area);
    }
    let beat = (steps + seed_u * 11) % SPIT_EVERY;
    if beat < 4 {
        let phase = usize::from(beat >= 2) + usize::from(beat >= 3);
        for j in 0..3 {
            let angle = TAU * hash(seed, j + 10 * (steps / SPIT_EVERY) as i64, 67);
            let (dx, dy) = (angle.cos(), angle.sin());
            let reach = 2.0 + beat as f32 * 1.5;
            let at = (cx + (dx * reach) as i32, cy + (dy * reach) as i32);
            spark(canvas, phase, at, (dx, dy), pal::FLASH, area);
        }
    }
}

/// A wreck's hull `hull` on fire, `steps` into its fall: tongues of
/// [`art::BURN`] standing along it, each a frame apart so they never
/// lick in step, their light cycling (`pal::burn`). For the boss family
/// (F3), drawn over the burnt hull while it sinks.
#[cfg_attr(not(test), allow(dead_code))] // until F3's wreck calls it
pub fn burn(canvas: &mut Canvas, hull: Rect, steps: u64, seed: i64, area: Rect) {
    let (bw, bh) = (art::BURN[0][0].len() as i32, art::BURN[0].len() as i32);
    let tongues = (hull.w / 14).max(2);
    let palette = pal::burn(steps);
    for i in 0..tongues {
        let slot = hull.w / tongues;
        let x = hull.x + i * slot + (slot - bw) / 2 + (hash(seed, i as i64, 71) * 4.0) as i32 - 2;
        // Their feet on the hull's upper half, never above its top.
        let foot = hull.y + hull.h / 3 + (hash(seed, i as i64, 73) * (hull.h / 3) as f32) as i32;
        let pose = ((steps / BURN_HOLD) as usize + i as usize) % art::BURN.len();
        Sprite::new(&art::BURN[pose]).draw(canvas, (x, foot - bh), &palette, area);
    }
}

/// The bomb's screen flash over `area`, `age` steps after the bomb
/// (`BOMB_STEPS - bomb_steps`): the whole field white for 2 steps, then
/// sky dithered a half over the sky for 2, then azure a quarter for 2.
/// One flash a bomb; drawn over the sky, under everything that flies.
/// For the integrator: `Game::draw_field` fills the field with these
/// colours flat today.
#[cfg_attr(not(test), allow(dead_code))] // until `draw_field` calls it
pub fn bomb_flash(canvas: &mut Canvas, area: Rect, age: u32) {
    let [white, sky, azure] = pal::BOMB_FLASH;
    match age {
        0..=1 => fill(canvas, area, area, white),
        2..=3 => dither(canvas, area, Dither::Half, sky, area),
        4..=5 => dither(canvas, area, Dither::Quarter, azure, area),
        _ => {}
    }
}
