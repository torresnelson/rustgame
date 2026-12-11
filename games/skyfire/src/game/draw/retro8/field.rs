//! Retro8 field drawing: the ship (pose, flame, shield, guard), the
//! player's shots, the enemy bullets and mines, the shield's shatter,
//! the fighter as the hangar and the map show it.
//!
//! Owner: F1 (field), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::field`, palettes in `palette::retro8::field`.
//! Hooks (called from the shared code, phase 0; their signatures are
//! the hi-bit functions'): [`draw_ship`] (`fx::draw_ship`),
//! [`draw_shot`] (`fx::draw_shot`), [`draw_bullet`] (`fx::draw_bullet`),
//! [`draw_shatter`] (`Game::draw_shatter`), [`fighter`]
//! (`scene::fighter`). Positions are field px on the canvas (fine and
//! logical px are the same at render scale 1).
//!
//! Phase 0: the 15d6c57 drawing, plain.

use super::super::fx::ShipLook;
use super::*;
use crate::palette::retro8::field as pal;
use crate::sprites::retro8::field as art;
use sandbox_ui::pixel::Sprite;
use skyfire_core::{Bullet, Family, Shot};

/// Steps each of a pellet's two frames shows.
pub const PELLET_BLINK: u64 = 10;
/// Steps each of a mine's two frames shows.
pub const MINE_BLINK: u64 = 12;
/// The shield ring's radius (px).
pub const SHIELD_R: i32 = 13;

/// The fighter centred on `at`: its shadow, its pose for its lean,
/// keyed, the flame under it, the shield ring and the guard ring.
pub fn draw_ship(canvas: &mut Canvas, (x, y): (i32, i32), look: ShipLook, area: Rect) {
    let pose = art::SHIP_POSES[(look.lean.clamp(-2, 2) + 2) as usize];
    let ship = Sprite::new(pose);
    let (w, h) = ship.size();
    let at = (x - w / 2, y - h / 2);
    if look.guarded {
        let color = pal::GUARD[((look.steps / 8) % 2) as usize];
        ship.outline(canvas, at, color, Look8::PLAIN, 2, area);
    }
    ship.draw_keyed(canvas, at, &pal::SHIP, master::BLACK, area);
    let colors = if look.quick {
        pal::FLAME_QUICK
    } else {
        pal::FLAME
    };
    let flame = Sprite::new(&art::FLAME[look.flame % 2]);
    flame.draw(canvas, (at.0, at.1 + h), &colors, area);
    if look.shield {
        ring(canvas, (x, y), SHIELD_R, 1, pal::SHIELD[1], area);
        if (look.steps / 12).is_multiple_of(2) {
            ring(canvas, (x, y), SHIELD_R - 1, 1, pal::SHIELD[2], area);
        }
    }
}

/// A player shot centred on `at`: twin gold bolts, one blue bolt keyed
/// down its sides, or a silver HOUND chevron (15d6c57).
pub fn draw_shot(canvas: &mut Canvas, shot: &Shot, (x, y): (i32, i32), area: Rect) {
    let family = shot.family();
    let colors = pal::shot(family);
    if family == Some(Family::Hound) {
        let (rows, look) = super::super::fx::hound_look(shot.vx, shot.vy);
        let rows = match rows.len() {
            16 => &art::HOUND_UP[..],
            12 => &art::HOUND_SLANT[..],
            _ => &art::HOUND_SIDE[..],
        };
        let dart = Sprite::new(rows);
        let (w, h) = dart.size();
        let at = (x - w / 2, y - h / 2);
        dart.outline(canvas, at, master::BLACK, look, 1, area);
        dart.draw_as(canvas, at, &colors, look, area);
        return;
    }
    let (w, h) = (shot.w.round() as i32, shot.h.round() as i32);
    let top = y - h / 2;
    let bolts: &[(i32, i32)] = if w == 2 && family != Some(Family::Ray) {
        &[(x - 2, 1), (x + 1, 1)]
    } else {
        &[(x - w / 2, w)]
    };
    if family == Some(Family::Ray) {
        let key = Rect::new(x - w / 2 - 1, top, w + 2, h);
        fill(canvas, key, area, master::BLACK);
    }
    for &(left, width) in bolts {
        fill(canvas, Rect::new(left, top, width, h), area, colors[1]);
        fill(canvas, Rect::new(left, top, width, 2), area, colors[2]);
        fill(
            canvas,
            Rect::new(left, top + h - 2, width, 2),
            area,
            colors[0],
        );
    }
}

/// An enemy bullet centred on `at`: a blinking mine, or a pellet keyed
/// in black.
pub fn draw_bullet(
    canvas: &mut Canvas,
    bullet: &Bullet,
    (x, y): (i32, i32),
    steps: u64,
    area: Rect,
) {
    let (rows, colors): (&[&str], _) = if bullet.ttl.is_some() {
        (&art::MINE[((steps / MINE_BLINK) % 2) as usize], pal::MINE)
    } else {
        (
            &art::PELLET[((steps / PELLET_BLINK) % 2) as usize],
            pal::PELLET,
        )
    };
    let sprite = Sprite::new(rows);
    let (w, h) = sprite.size();
    sprite.draw_keyed(canvas, (x - w / 2, y - h / 2), &colors, master::BLACK, area);
}

/// A broken shield's ring flying apart (`Game::draw_shatter`).
pub fn draw_shatter(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let Some(shatter) = game.shatter else {
        return;
    };
    let age = game.steps.saturating_sub(shatter.step);
    let shown = matches!(game.phase, Phase::Playing | Phase::Paused);
    if age >= SHATTER_STEPS || !shown {
        return;
    }
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas((shatter.x, shatter.y));
    let reach = SHATTER_REACH as f32 * age as f32 / SHATTER_STEPS as f32;
    let radius = SHATTER_RING as f32 + reach;
    for i in 0..SHATTER_SHARDS {
        let angle = TAU * (i as f32 + 0.5) / SHATTER_SHARDS as f32;
        let dx = (angle.cos() * radius).round() as i32;
        let dy = (angle.sin() * radius).round() as i32;
        let turn = ((i as u64 + age / 4) % 4) as usize;
        let shard = Sprite::new(&art::SHIELD_SHARD[turn]);
        let (w, h) = shard.size();
        shard.draw(canvas, (x + dx - w / 2, y + dy - h / 2), &pal::SHIELD, area);
    }
}

/// The fighter level, nose up, its top-left at `at`, at `scale` (2 in
/// the hangar, 1 on the map): its black shadow `shadow` px down and
/// right, keyed, its flame on frame `flame` while it burns.
pub fn fighter(
    canvas: &mut Canvas,
    (x, y): (i32, i32),
    (scale, shadow, flame): (i32, Option<(i32, i32)>, Option<usize>),
    area: Rect,
) {
    let ship = Sprite::new(&art::SHIP);
    let look = Look8::scaled(scale);
    if let Some((dx, dy)) = shadow {
        let black = [master::BLACK; 3];
        ship.draw_as(canvas, (x + dx, y + dy), &black, look, area);
    }
    ship.draw_keyed_as(canvas, (x, y), &pal::SHIP, look, master::BLACK, area);
    if let Some(frame) = flame {
        let (_, h) = ship.size();
        let flame = Sprite::new(&art::FLAME[frame % 2]);
        flame.draw_as(canvas, (x, y + h * scale), &pal::FLAME, look, area);
    }
}
