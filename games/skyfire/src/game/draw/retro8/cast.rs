//! Retro8 cast drawing: each enemy on its beat with its marks (hit
//! flash, carried pod, elite rim and pip, ward, plate rim, hot core,
//! turret barrel, a stacker's lead), the pods and their letters, the
//! dock's exit beacon, a waller's gap marks.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::cast`, palettes in `palette::retro8::cast`. Hooks
//! (called from the shared code, phase 0): [`draw_enemy`]
//! (`Game::draw_enemy`), [`draw_pod`] (`draw_pod_at`),
//! [`draw_exit_beacon`] (`Game::draw_exit`), [`draw_wall_marks`]
//! (`Game::draw_wall_marks`). The decoy, drones and elite pips draw as
//! twins of their hi-bit rows (`retro8::twin_at`), from this family's
//! registry.
//!
//! Phase 0: the 15d6c57 drawing, plain.

use super::*;
use crate::palette::retro8::cast as pal;
use crate::sprites::retro8::cast as art;
use sandbox_ui::pixel::Sprite;
use skyfire_core::Pickup;

/// Draw `enemy` (`Game::draw_enemy`).
pub fn draw_enemy(game: &Game, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
    let area = layout.field_rect();
    let rect = enemy.rect();
    let at = layout.to_canvas((rect.x, rect.y));
    let plated = game.field.is_plated(enemy);
    let sparked = plated && game.sparks.iter().any(|s| near(rect, (s.x, s.y)));
    let entry = match enemy.stack_left() {
        Some(_) => art::entry("STACKER_LEAD"),
        None => art::enemy(enemy.kind),
    };
    let frame = ((game.steps + enemy.x as u64) / 8 % 2) as usize;
    let actor = entry.layers(frame);
    let flashed = enemy.flash > 0 && !sparked;
    let marked = enemy.carries.is_some();
    if enemy.elite.is_some() {
        // An elite stands out with a light rim outside its keyline.
        for layer in actor.layers {
            let p = (at.0 + layer.at.0, at.1 + layer.at.1);
            layer
                .sprite
                .outline(canvas, p, pal::ELITE_RIM, Look8::PLAIN, 2, area);
        }
    }
    let swap = |_, p| match () {
        _ if flashed => master_flash(p),
        _ if marked => pal::MARKED,
        _ => p,
    };
    actor.draw_swapped(canvas, at, Look8::PLAIN, Some(master::BLACK), swap, area);
    if plated {
        for layer in actor.layers {
            plate_rim(
                canvas,
                layer.sprite.rows,
                (at.0 + layer.at.0, at.1 + layer.at.1),
                area,
            );
        }
    }
    if fires_back(game.field.zone(), enemy) {
        let (x, y) = layout.to_canvas((enemy.x, enemy.y));
        let half = SPITE_CORE / 2;
        let key = Rect::new(x - half - 1, y - half - 1, SPITE_CORE + 2, SPITE_CORE + 2);
        fill(canvas, key, area, master::BLACK);
        let core = Rect::new(x - half, y - half, SPITE_CORE, SPITE_CORE);
        let color = if core_hot(&game.field, enemy) {
            [master::GOLD, master::SCARLET][frame]
        } else {
            master::SILVER
        };
        fill(canvas, core, area, color);
    }
    if let Some(elite) = enemy.elite {
        let pip = (at.0 + rect.w as i32 - 3, at.1 - 2);
        Sprite::new(&art::ELITE_PIP).draw(canvas, pip, &pal::elite(elite), area);
        if enemy.ward > 0 && (game.steps / 6) % 4 != 3 {
            let radius = (rect.w.max(rect.h) / 2.0) as i32 + 3;
            let centre = layout.to_canvas((enemy.x, enemy.y));
            ring(canvas, centre, radius, 1, pal::POD_SHIELD[1], area);
        }
    }
    if enemy.kind == Kind::Turret {
        let aim = game.field.aim_point();
        let (dx, dy) = (aim.0 - enemy.x, aim.1 - enemy.y);
        let length = dx.hypot(dy).max(1.0);
        let colors = pal::TURRET;
        for (reach, color) in [
            (4.0, colors[0]),
            (6.0, colors[2]),
            (8.0, colors[2]),
            (10.0, colors[1]),
        ] {
            let point = (enemy.x + dx / length * reach, enemy.y + dy / length * reach);
            let (x, y) = layout.to_canvas(point);
            fill(canvas, Rect::new(x - 1, y - 1, 2, 2), area, color);
        }
    }
}

/// A hit flash on `palette` (the toolkit's).
fn master_flash(palette: sandbox_ui::pixel::Palette) -> sandbox_ui::pixel::Palette {
    master::flash(palette)
}

/// A plated heavy's rim: the lowest pixel of each column of `rows`
/// drawn at `at`.
fn plate_rim(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), area: Rect) {
    let width = rows.first().map_or(0, |r| r.len());
    for column in 0..width {
        let lowest = rows
            .iter()
            .rposition(|row| row.as_bytes().get(column).is_some_and(|&c| c != b'.'));
        if let Some(row) = lowest {
            let pixel = Rect::new(x + column as i32, y + row as i32, 1, 1);
            fill(canvas, pixel, area, pal::PLATE_RIM);
        }
    }
}

/// An item centred on `centre` on its `pulse` frame at `scale`, keyed:
/// a pod with its letter, or scrap (`draw_pod_at`).
pub fn draw_pod(
    canvas: &mut Canvas,
    item: Pickup,
    pulse: usize,
    (cx, cy): (i32, i32),
    scale: i32,
    area: Rect,
) {
    let rows: &[&str] = match item {
        Pickup::Gun(_) => &art::GUN_POD[pulse % 2],
        Pickup::Shield | Pickup::Bomb => &art::ITEM_POD[pulse % 2],
        Pickup::Scrap => &art::SCRAP[pulse % 2],
    };
    let pod = Sprite::new(rows);
    let (w, h) = pod.size();
    let look = Look8::scaled(scale);
    let at = (cx - w * scale / 2, cy - h * scale / 2);
    pod.draw_keyed_as(canvas, at, &pal::pod(item), look, master::BLACK, area);
    let Some(index) = pod_letter8(item) else {
        return;
    };
    let (lx, ly) = art::LETTER_AT;
    let letter = Sprite::new(&art::POD_LETTERS[index]);
    let at = (at.0 + lx * scale, at.1 + ly * scale);
    letter.draw_as(canvas, at, &pal::LETTER, look, area);
}

/// A pod's letter in `art::POD_LETTERS` (scrap has none).
fn pod_letter8(item: Pickup) -> Option<usize> {
    match item {
        Pickup::Gun(family) => Some(family_index(family)),
        Pickup::Shield => Some(art::LETTER_S),
        Pickup::Bomb => Some(art::LETTER_B),
        Pickup::Scrap => None,
    }
}

/// The dock's exit beacon on `frame`, its top-left at `at`.
pub fn draw_exit_beacon(canvas: &mut Canvas, at: (i32, i32), frame: usize, area: Rect) {
    let beacon = Sprite::new(&art::BEACON[frame % 2]);
    beacon.draw_keyed(canvas, at, &pal::BEACON, master::BLACK, area);
}

/// Each WALLER's coming gap marked by its two brackets, keyed in black,
/// in the waller's light green (`Game::draw_wall_marks`).
pub fn draw_wall_marks(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let origin = layout.to_canvas((0.0, 0.0));
    for (gap, left) in game.field.wall_marks() {
        let ink = if left > 10 {
            pal::WALLER[1]
        } else {
            pal::WALLER[2]
        };
        let brackets = super::super::cast::wall_mark_rects(gap, origin);
        for (key, color) in [(1, master::BLACK), (0, ink)] {
            for part in brackets.iter().flatten() {
                let grown = Rect::new(
                    part.x - key,
                    part.y - key,
                    part.w + 2 * key,
                    part.h + 2 * key,
                );
                fill(canvas, grown, area, color);
            }
        }
        #[cfg(test)]
        log::with(|log| {
            for bracket in &brackets {
                log.wall_marks.push((bracket[0], ink));
            }
        });
    }
}
