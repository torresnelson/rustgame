//! Retro8 effects drawing: explosions, plated sparks. No blends
//! (decision 3): hand frames, dithers and palette cycles only.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::fx`, palettes in `palette::retro8::fx`. Hooks
//! (called from the shared code, phase 0): [`explode`] (`fx::explode`,
//! so every blast: kills, the ship, the boss's chain, the wreck),
//! [`draw_sparks`] (`Game::draw_sparks`).
//!
//! Phase 0: the 15d6c57 blast (the toolkit's five frames at scale 1 or
//! 2, with debris), plain.

use super::super::fx::Explosion;
use super::*;
use crate::palette::retro8::fx as pal;
use crate::sprites::retro8::fx as art;
use sandbox_ui::pixel::Sprite;

/// Debris flies this fast, px a step.
pub const DEBRIS_SPEED: f32 = 1.2;
/// Debris pieces a blast throws.
pub const DEBRIS: i64 = 6;

/// The blast `blast` (centre, age of steps, size 1 or 2, seed): its
/// frame of `art::BLAST` at its size, and its debris.
pub fn explode(canvas: &mut Canvas, blast: Explosion, area: Rect) {
    let Explosion {
        centre: (cx, cy),
        age,
        steps,
        size,
        seed,
    } = blast;
    if age >= steps {
        return;
    }
    let frames = art::BLAST.len() as u32;
    let frame = ((age * frames / steps.max(1)).min(frames - 1)) as usize;
    let palette = if frame < art::HOT_FRAMES {
        pal::BLAST_HOT
    } else {
        pal::BLAST_COOL
    };
    let half = 8 * size;
    Sprite::new(&art::BLAST[frame]).draw_as(
        canvas,
        (cx - half, cy - half),
        &palette,
        Look8::scaled(size),
        area,
    );
    let color = pal::DEBRIS[usize::from(age >= steps / 2)];
    let reach = 4.0 + age as f32 * DEBRIS_SPEED;
    for k in 0..DEBRIS {
        let angle = hash(seed, k, 11) * TAU;
        let x = cx + (angle.cos() * reach) as i32;
        let y = cy + (angle.sin() * reach) as i32;
        fill(canvas, Rect::new(x, y, 2, 2), area, color);
    }
}

/// Each plated hit's sparks (`Game::draw_sparks`): 2 x 2 sparks flying
/// out, white, then silver, then grey.
pub fn draw_sparks(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    for spark in &game.sparks {
        let age = game.steps.saturating_sub(spark.step);
        if age >= SPARK_STEPS {
            continue;
        }
        let (x, y) = layout.to_canvas((spark.x, spark.y));
        let seed = (spark.x * 7.0 + spark.y * 13.0) as i64;
        let reach = 2.0 + 1.5 * age as f32;
        for k in 0..SPARK_COUNT {
            let angle = TAU * (k as f32 + hash(seed, k as i64, 31)) / SPARK_COUNT as f32;
            let dx = (angle.cos() * reach).round() as i32;
            let dy = (angle.sin() * reach).round() as i32;
            let color = match (age < SPARK_STEPS / 2, k % 2) {
                (true, 0) => pal::SPARK[2],
                (true, _) => pal::SPARK[1],
                (false, _) => pal::SPARK[0],
            };
            fill(canvas, Rect::new(x + dx - 1, y + dy - 1, 2, 2), area, color);
        }
    }
}
