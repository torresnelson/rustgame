//! Retro8 field drawing: the ship (pose, shadow, plumes, shield,
//! guard), the player's shots, the enemy bullets and mines, the
//! shield's shatter, the fighter as the hangar and the map show it.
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
//! No blends (decision 3): the shadow is a black checker fixed to the
//! field, the glows are hand-drawn frames, the guard is palette cycling.
//! Every beat is under 3 a second.

use super::super::fx::ShipLook;
use super::*;
use crate::palette::retro8::field as pal;
use crate::sprites::retro8::field as art;
use sandbox_ui::pixel::{Layers, Sprite};
use skyfire_core::{Bullet, Family, Shot};

/// Steps each of a pellet's two frames shows: a blink of 2.5 a second.
pub const PELLET_BLINK: u64 = 12;
/// Steps each of a mine's two frames shows: 2.5 a second, like a
/// pellet's.
pub const MINE_BLINK: u64 = 12;
/// Steps each of a plume's four frames shows (a flicker of the flame's
/// length, not a flash: its heart stays white).
pub const PLUME_HOLD: u64 = 3;
/// Steps each of the shield's two frames shows: its shimmer turns 2.5
/// times a second.
pub const SHIELD_BEAT: u64 = 12;
/// Steps each of the guard rim's four colours shows: one cycle every 24
/// steps, 2.5 a second.
pub const GUARD_HOLD: u64 = 6;
/// The ship's drop shadow falls this far down and right (field px;
/// light from the top left): a black checker on whatever is below.
pub const SHIP_SHADOW: (i32, i32) = (6, 9);

/// The fighter centred on `at`: its shadow, its pose for its lean,
/// keyed, the guard's rim round the keyline after a respawn, a plume
/// under each nozzle, the shield's ring.
pub fn draw_ship(canvas: &mut Canvas, (x, y): (i32, i32), look: ShipLook, area: Rect) {
    let pose = (look.lean.clamp(-2, 2) + 2) as usize;
    let ship = Layers::new(&art::SHIP[pose]);
    let (w, h) = ship.size();
    let at = (x - w / 2, y - h / 2);
    shadow(
        canvas,
        &ship,
        (at.0 + SHIP_SHADOW.0, at.1 + SHIP_SHADOW.1),
        area,
    );
    if look.guarded {
        let color = pal::GUARD[((look.steps / GUARD_HOLD) % pal::GUARD.len() as u64) as usize];
        for layer in ship.layers {
            layer
                .sprite
                .outline(canvas, at, color, Look8::PLAIN, 2, area);
        }
    }
    ship.draw_keyed(canvas, at, Look8::PLAIN, master::BLACK, area);
    let colors = if look.quick {
        pal::FLAME_QUICK
    } else {
        pal::FLAME
    };
    let beat = (look.steps / PLUME_HOLD) as usize;
    plumes(canvas, (at.0, at.1 + h), (pose, beat), &colors, area);
    if look.shield {
        shield(canvas, (x, y), look.steps, area);
    }
}

/// The two plumes of pose `pose` under the ship (`top_left` is the
/// ship's bottom-left corner), on flicker frame `beat`, the second
/// engine two frames on so they never pulse in step.
fn plumes(
    canvas: &mut Canvas,
    (x, y): (i32, i32),
    (pose, beat): (usize, usize),
    colors: &sandbox_ui::pixel::Palette,
    area: Rect,
) {
    for (side, &dx) in art::NOZZLES[pose].iter().enumerate() {
        let frame = (beat + 2 * side) % art::PLUME.len();
        Sprite::new(&art::PLUME[frame]).draw(canvas, (x + dx, y), colors, area);
    }
}

/// `actor`'s silhouette as a black checker at `at`, fixed to the field
/// (the shadow without a blend).
fn shadow(canvas: &mut Canvas, actor: &Layers<'_>, at: (i32, i32), area: Rect) {
    for layer in actor.layers {
        for (row, line) in layer.sprite.rows.iter().enumerate() {
            let y = at.1 + layer.at.1 + row as i32;
            let mut x = 0;
            let bytes = line.as_bytes();
            while x < bytes.len() {
                if bytes[x] == b'.' {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < bytes.len() && bytes[x] != b'.' {
                    x += 1;
                }
                let left = at.0 + layer.at.0 + start as i32;
                let run = Rect::new(left, y, (x - start) as i32, 1);
                dither(canvas, run, Dither::Half, pal::SHADOW, area);
            }
        }
    }
}

/// The shield's ring round the ship centred on `at`, keyed, on its
/// shimmer frame, its glint over it.
fn shield(canvas: &mut Canvas, (x, y): (i32, i32), steps: u64, area: Rect) {
    let frame = &art::SHIELD[((steps / SHIELD_BEAT) % art::SHIELD.len() as u64) as usize];
    let [rim, glint] = frame;
    let (w, h) = rim.sprite.size();
    let at = (x - w / 2, y - h / 2);
    rim.sprite
        .draw_keyed(canvas, at, &rim.palette, master::BLACK, area);
    let spot = (at.0 + glint.at.0, at.1 + glint.at.1);
    glint.sprite.draw(canvas, spot, &glint.palette, area);
}

/// A player shot centred on `at`: twin gold bolts, one blue bolt keyed
/// down its sides, or a silver HOUND chevron.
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
    let (w, h) = (
        (shot.w.round() as i32).max(1),
        (shot.h.round() as i32).max(1),
    );
    let top = y - h / 2;
    let ray = family == Some(Family::Ray);
    // Two bolts a px wide with a px between, or one as wide as the shot.
    let bolts: &[(i32, i32)] = if w == 2 && !ray {
        &[(x - 2, 1), (x + 1, 1)]
    } else {
        &[(x - w / 2, w)]
    };
    if ray {
        // The RAY's keyline: black down its sides below its white head.
        let head = head_rows(h);
        let key = Rect::new(x - w / 2 - 1, top + head, w + 2, h - head + 1);
        fill(canvas, key, area, master::BLACK);
    }
    for &(left, width) in bolts {
        bolt(canvas, Rect::new(left, top, width, h), &colors, area);
    }
}

/// The white rows at the head of a bolt `h` px long.
fn head_rows(h: i32) -> i32 {
    (h / 8).max(1)
}

/// One bolt filling `rect`: a white head, a body, a dark tail a quarter
/// of its length, and a white core down a bolt 3 px wide or more.
fn bolt(canvas: &mut Canvas, rect: Rect, colors: &sandbox_ui::pixel::Palette, area: Rect) {
    let head = head_rows(rect.h);
    let tail = (rect.h / 4).max(1).min(rect.h - head).max(0);
    fill(canvas, rect, area, colors[1]);
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w, head),
        area,
        colors[2],
    );
    let tail_top = rect.y + rect.h - tail;
    fill(
        canvas,
        Rect::new(rect.x, tail_top, rect.w, tail),
        area,
        colors[0],
    );
    if rect.w >= 3 {
        let core = Rect::new(rect.x + rect.w / 2, rect.y + head, 1, rect.h / 2);
        fill(canvas, core, area, colors[2]);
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

/// A broken shield's ring flying apart (`Game::draw_shatter`): glass
/// shards tumbling out from the ring's radius.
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
/// right, keyed, its plumes on frame `flame` while it burns.
pub fn fighter(
    canvas: &mut Canvas,
    (x, y): (i32, i32),
    (scale, shadow, flame): (i32, Option<(i32, i32)>, Option<usize>),
    area: Rect,
) {
    let level = 2;
    let ship = Layers::new(&art::SHIP[level]);
    let look = Look8::scaled(scale);
    if let Some((dx, dy)) = shadow {
        let black = |_, _| [master::BLACK; 3];
        ship.draw_swapped(canvas, (x + dx, y + dy), look, None, black, area);
    }
    ship.draw_keyed(canvas, (x, y), look, master::BLACK, area);
    if let Some(frame) = flame {
        let (_, h) = ship.size();
        for (side, &dx) in art::NOZZLES[level].iter().enumerate() {
            let rows = &art::PLUME[(frame + 2 * side) % art::PLUME.len()];
            let at = (x + dx * scale, y + h * scale);
            Sprite::new(rows).draw_as(canvas, at, &pal::FLAME, look, area);
        }
    }
}
