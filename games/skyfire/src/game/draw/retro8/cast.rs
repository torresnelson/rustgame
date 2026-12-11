//! Retro8 cast drawing: each enemy on its four-beat idle with its marks
//! (hit flash, carried pod, elite rim and pip, ward, plate rim, hot
//! core, turret barrel, a stacker's lead), the pods and their letters,
//! the item cradle, the dock's exit beacon, a waller's gap marks.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1. Art in
//! `sprites::retro8::cast`, palettes in `palette::retro8::cast`. Hooks
//! (called from the shared code, phase 0): [`draw_enemy`]
//! (`Game::draw_enemy`), [`draw_pod`] (`draw_pod_at`),
//! [`draw_exit_beacon`] (`Game::draw_exit`), [`draw_wall_marks`]
//! (`Game::draw_wall_marks`). The decoy, drones and elite pips also
//! draw as twins of their hi-bit rows (`retro8::twin_at`), from this
//! family's registry. [`draw_cradle`] (`Game::draw_pedestal`) and
//! [`draw_marked_dart`] (the title legend) are phase 2's hooks.
//!
//! Every mark is opaque (decision 3): a carrier's body swaps to gold,
//! a hit flashes every layer a step lighter, an elite wears a silver
//! rim outside its keyline, a plated heavy a white line along its
//! underside.

use super::*;
use crate::palette::retro8::cast as pal;
use crate::sprites::retro8::cast as art;
use sandbox_ui::pixel::{Layers, Palette, Sprite, frame};
use skyfire_core::Pickup;

/// An enemy's idle beat (0 to 3): each enemy keeps its own beat, offset
/// by its x so a wave never moves in lock step.
pub fn idle(steps: u64, x: f32) -> usize {
    frame(steps + x.max(0.0) as u64, art::IDLE_HOLD, art::IDLE_BEATS)
}

/// Draw `enemy` (`Game::draw_enemy`).
pub fn draw_enemy(game: &Game, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
    let area = layout.field_rect();
    let rect = enemy.rect();
    let at = layout.to_canvas((rect.x, rect.y));
    let plated = game.field.is_plated(enemy);
    // A plated hit throws sparks instead of the flash.
    let sparked = plated && game.sparks.iter().any(|s| near(rect, (s.x, s.y)));
    let beat = idle(game.steps, enemy.x);
    // A leading stacker shows its stage (the tell only ever grows).
    let (entry, frame) = match enemy.stack_left() {
        Some(left) => (
            art::entry("STACKER_LEAD"),
            super::super::cast::lead_stage(left),
        ),
        None => (art::enemy(enemy.kind), beat),
    };
    let actor = entry.layers(frame);
    let flashed = enemy.flash > 0 && !sparked;
    let marked = enemy.carries.is_some();
    if enemy.elite.is_some() {
        // An elite stands out with a silver rim outside its keyline.
        for layer in actor.layers {
            let p = (at.0 + layer.at.0, at.1 + layer.at.1);
            layer
                .sprite
                .outline(canvas, p, pal::ELITE_RIM, Look8::PLAIN, 2, area);
        }
    }
    let swap = marks(flashed, marked);
    actor.draw_swapped(canvas, at, Look8::PLAIN, Some(master::BLACK), &swap, area);
    if plated {
        plate_rim(canvas, actor, at, area);
    }
    if fires_back(game.field.zone(), enemy) {
        // The hot core: a kill here fires back. It pulses gold and
        // scarlet on its beat, steady silver inside point-blank range.
        let (x, y) = layout.to_canvas((enemy.x, enemy.y));
        let half = SPITE_CORE / 2;
        let key = Rect::new(x - half - 1, y - half - 1, SPITE_CORE + 2, SPITE_CORE + 2);
        fill(canvas, key, area, master::BLACK);
        let core = Rect::new(x - half, y - half, SPITE_CORE, SPITE_CORE);
        let color = if core_hot(&game.field, enemy) {
            [master::GOLD, master::SCARLET][beat % 2]
        } else {
            master::SILVER
        };
        fill(canvas, core, area, color);
    }
    if let Some(elite) = enemy.elite {
        // Its pip at the top right (its shape says which), and a ring
        // while its ward holds.
        let pip = (at.0 + rect.w as i32 - 3, at.1 - 2);
        art::pip(elite)
            .layers(0)
            .draw(canvas, pip, Look8::PLAIN, area);
        if enemy.ward > 0 && (game.steps / 6) % 4 != 3 {
            let radius = (rect.w.max(rect.h) / 2.0) as i32 + 3;
            let centre = layout.to_canvas((enemy.x, enemy.y));
            ring(canvas, centre, radius + 1, 1, master::BLACK, area);
            ring(canvas, centre, radius, 1, pal::POD_SHIELD[1], area);
        }
    }
    if enemy.kind == Kind::Turret {
        // The barrel points where the guns aim (the ship or a decoy):
        // one of sixteen drawn headings, keyed over the dome.
        let aim = game.field.aim_point();
        let (heading, flip_x, flip_y) = art::barrel(aim.0 - enemy.x, aim.1 - enemy.y);
        let half = art::BARREL_BOX / 2;
        let centre = (at.0 + rect.w as i32 / 2, at.1 + rect.h as i32 / 2);
        let look = Look8 {
            flip_x,
            flip_y,
            ..Look8::PLAIN
        };
        let barrel = art::entry("TURRET_BARREL").layers(heading);
        let corner = (centre.0 - half, centre.1 - half);
        barrel.draw_swapped(canvas, corner, look, Some(master::BLACK), &swap, area);
    }
}

/// How an enemy's layers are painted: every layer a step lighter in a
/// hit flash, else the body (first layer) gold on a carrier.
fn marks(flashed: bool, marked: bool) -> impl Fn(usize, Palette) -> Palette {
    move |layer, palette| match () {
        _ if flashed => master::flash(palette),
        _ if marked && layer == 0 => pal::MARKED,
        _ => palette,
    }
}

/// A plated heavy's rim: the lowest inked pixel of each column of the
/// whole actor (all its layers), drawn at `at`.
fn plate_rim(canvas: &mut Canvas, actor: Layers<'_>, (x, y): (i32, i32), area: Rect) {
    let (w, h) = actor.size();
    for column in 0..w {
        let inked =
            |row: i32| {
                actor.layers.iter().any(|layer| {
                    let (lx, ly) = (column - layer.at.0, row - layer.at.1);
                    lx >= 0
                        && ly >= 0
                        && layer.sprite.rows.get(ly as usize).is_some_and(|r| {
                            r.as_bytes().get(lx as usize).is_some_and(|&c| c != b'.')
                        })
                })
            };
        if let Some(row) = (0..h).rev().find(|&row| inked(row)) {
            let pixel = Rect::new(x + column, y + row, 1, 1);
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

/// An item cradle centred on `centre`, its lights in the colour of its
/// item's `quality` (`Game::draw_pedestal`).
pub fn draw_cradle(canvas: &mut Canvas, quality: u8, (x, y): (i32, i32), area: Rect) {
    let cradle = Sprite::new(&art::CRADLE);
    cradle.draw(canvas, (x - 8, y - 8), &pal::cradle(quality), area);
}

/// The title legend's marked dart (a carrier: its body gold) on its
/// idle beat at `steps`, its top-left at `at` (`draw_drops_legend`).
pub fn draw_marked_dart(canvas: &mut Canvas, at: (i32, i32), steps: u64, area: Rect) {
    let actor = art::enemy(skyfire_core::Kind::Dart).layers(idle(steps, 0.0));
    actor.draw_swapped(canvas, at, Look8::PLAIN, None, marks(false, true), area);
}

/// The dock's exit beacon on `frame`, its top-left at `at`.
pub fn draw_exit_beacon(canvas: &mut Canvas, at: (i32, i32), frame: usize, area: Rect) {
    let beacon = Sprite::new(&art::EXIT_BEACON[frame % 2]);
    beacon.draw_keyed(canvas, at, &pal::BEACON, master::BLACK, area);
}

/// Each WALLER's coming gap marked by its two brackets, keyed in black,
/// in the waller's green, lime as the wall nears
/// (`Game::draw_wall_marks`).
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
