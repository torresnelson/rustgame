//! Retro8 effects drawing: explosions, debris, sparks, smoke, a
//! wreck's burn and the bomb's screen flash. No blends (decision 3):
//! hand frames, ordered dithers and palette cycles only, all opaque.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::fx`, palettes in `palette::retro8::fx`. Hooks
//! (called from the shared code, phase 0): [`explode`] (`fx::explode`,
//! so every blast: kills, the ship, the boss's chain, the wreck),
//! [`draw_sparks`] (`Game::draw_sparks`). For the boss family (F3) and
//! the integrator: the kit's `pixel::blast::draw_sized` in
//! `RETRO_FIRE` (a blast of a given [`Size`], the wreck's chain at
//! [`Size::Medium`]; the rows, timing, debris and sparks moved there
//! from here bit for bit), [`smoke_plume`] (a broken part),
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
use sandbox_ui::pixel::blast::{RETRO_FIRE, draw_sized, spark};
use sandbox_ui::pixel::{Dither, Sprite};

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
/// blast is drawn only where the caller asks for one (`draw_sized`).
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
    draw_sized(
        canvas,
        size_of(size),
        &RETRO_FIRE,
        centre,
        (age, steps),
        seed,
        area,
    );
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
pub fn bomb_flash(canvas: &mut Canvas, area: Rect, age: u32) {
    let [white, sky, azure] = pal::BOMB_FLASH;
    match age {
        0..=1 => fill(canvas, area, area, white),
        2..=3 => dither(canvas, area, Dither::Half, sky, area),
        4..=5 => dither(canvas, area, Dither::Quarter, azure, area),
        _ => {}
    }
}
