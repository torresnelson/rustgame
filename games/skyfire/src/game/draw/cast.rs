//! The cast on the field: which hi-bit art and inks each kind of enemy
//! wears ([`enemy_cast`]) and how an enemy is drawn over the field (its
//! beat, a STACKER's glowing lead, hit flash, carrier mark, elite rim,
//! plate rim, hot core, pip, ward and turret barrel); a WALLER's gap
//! marks.

use super::*;
use crate::sprites::hibit_late;

/// An enemy's hi-bit frames and inks (before a hit flash or a mark).
pub fn enemy_cast(kind: Kind) -> (Frames, Inks) {
    match kind {
        Kind::Dart => (frames(&hibit_cast::DART), cast_ramps::DART),
        Kind::Sweeper => (frames(&hibit_cast::SWEEPER), cast_ramps::SWEEPER),
        Kind::Hunter => (frames(&hibit_cast::HUNTER), cast_ramps::HUNTER),
        Kind::Gunship => (frames(&hibit_cast::GUNSHIP), cast_ramps::GUNSHIP),
        Kind::Turret => (frames(&hibit_cast::TURRET), cast_ramps::TURRET),
        Kind::Freighter => (frames(&hibit_cast::FREIGHTER), cast_ramps::FREIGHTER),
        Kind::Layer => (frames(&hibit_cast::LAYER), cast_ramps::LAYER),
        Kind::Stacker => (frames(&hibit_late::STACKER), cast_ramps::STACKER),
        Kind::Waller => (frames(&hibit_late::WALLER), cast_ramps::WALLER),
    }
}

/// A stacker's frames while it leads a stack of shots (its nose glows
/// for `STACK_LEAD` steps, round sixteen 2.7): drawn in its idle frames'
/// place, in the same inks, while `Enemy::stack_lead`.
pub fn stacker_lead() -> Frames {
    frames(&hibit_late::STACKER_LEAD)
}

/// A WALLER's gap marks (`Field::wall_marks`): a bracket each side of
/// the coming gap, `[` and `]`, their bars just outside its clear
/// `WALL_GAP`, so the space between them is the way through. Each is
/// `WALL_MARK_H` logical px tall, its top `WALL_MARK_TOP` field px down
/// (under the waller's row at `WALL_Y`), its bar `WALL_MARK_BAR` wide
/// and its feet `WALL_MARK_FOOT` long, keyed in black.
pub const WALL_MARK_TOP: f32 = 44.0;
pub const WALL_MARK_H: i32 = 10;
pub const WALL_MARK_BAR: i32 = 2;
pub const WALL_MARK_FOOT: i32 = 3;

/// The marks' ink with `left` steps before the wall drops: the waller's
/// own MOSS from its mid step, a step lighter at 30 and at 10 steps
/// left; steady, never a blink.
pub fn wall_mark_ink(left: u32) -> Rgb {
    let step = match left {
        31.. => 5,
        11..=30 => 6,
        _ => 7,
    };
    cast_ramps::MOSS[step]
}

/// The two brackets round the gap centred on `gap` (field x), with
/// field `(0, 0)` at `origin` (canvas px): left then right, each its
/// bar, top foot and bottom foot.
pub fn wall_mark_rects(gap: f32, origin: (i32, i32)) -> [[Rect; 3]; 2] {
    let half = skyfire_core::WALL_GAP / 2.0;
    let x = |fx: f32| origin.0 + fx.round() as i32;
    let top = origin.1 + WALL_MARK_TOP.round() as i32;
    let (bar, foot, h) = (WALL_MARK_BAR, WALL_MARK_FOOT, WALL_MARK_H);
    let bracket = |bar_x: i32, foot_x: i32| {
        [
            Rect::new(bar_x, top, bar, h),
            Rect::new(foot_x, top, foot, bar),
            Rect::new(foot_x, top + h - bar, foot, bar),
        ]
    };
    let (left, right) = (x(gap - half), x(gap + half));
    [bracket(left - bar, left), bracket(right, right - foot)]
}

impl Game {
    /// Mark each WALLER's coming gap (`Field::wall_marks`) with its two
    /// brackets near the field's top, brightening as the wall nears.
    pub(super) fn draw_wall_marks(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let origin = layout.to_canvas((0.0, 0.0));
        for (gap, left) in self.field.wall_marks() {
            let ink = wall_mark_ink(left);
            let brackets = wall_mark_rects(gap, origin);
            for (key, color) in [(1, palette::KEYLINE), (0, ink)] {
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

    /// Draw `enemy`: its frame on its own beat, flashed, marked or
    /// plated, an elite's rim, then its marks.
    pub(super) fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let plated = self.field.is_plated(enemy);
        // A plated hit throws sparks instead of the flash.
        let sparked = plated && self.sparks.iter().any(|s| near(rect, (s.x, s.y)));
        // Each enemy keeps its own beat.
        let frame = ((self.steps + enemy.x as u64) / 8 % 2) as usize;
        let (frames, inks) = enemy_cast(enemy.kind);
        let frames = if enemy.stack_lead() {
            stacker_lead()
        } else {
            frames
        };
        let inks = match enemy.carries {
            _ if enemy.flash > 0 && !sparked => cast_ramps::FLASHED,
            Some(_) => cast_ramps::marked(inks),
            None => inks,
        };
        // Placed on whole field pixels, like its hit box.
        let k = canvas.scale();
        let fine = (at.0 * k, at.1 * k);
        let art = frames[frame];
        if enemy.elite.is_some() {
            // An elite stands out with a light rim outside its keyline.
            grown(canvas, &art, fine, cast_ramps::ELITE_RIM, 2 * k, area);
        }
        art.draw_keyed(canvas, fine, &inks, Look::PLAIN, palette::KEYLINE, area);
        if plated {
            plate_rim(canvas, &art, fine, area);
        }
        // The barrel's ramp steps: dark root, lit middle, light tip.
        let ramp = inks[0];
        let barrel = [ramp[2], ramp[4], ramp[5], ramp[7]];
        self.draw_enemy_marks(canvas, layout, enemy, frame, barrel);
    }

    /// What goes over an enemy's body: its hot core if a kill fires back,
    /// an elite's pip and ward, a turret's barrel (in `barrel`'s colours,
    /// root to tip).
    fn draw_enemy_marks(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        enemy: &Enemy,
        frame: usize,
        barrel: [Rgb; 4],
    ) {
        let area = layout.field_rect();
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        if fires_back(self.field.zone(), enemy) {
            // The hot core means "a kill from here fires back": it pulses
            // gold and scarlet on its beat, and goes a steady silver
            // inside the point-blank zone. Keyed in BLACK, inside its
            // sprite (silhouette and hit box unchanged).
            let (x, y) = layout.to_canvas((enemy.x, enemy.y));
            let half = SPITE_CORE / 2;
            let key = Rect::new(x - half - 1, y - half - 1, SPITE_CORE + 2, SPITE_CORE + 2);
            fill(canvas, key, area, master::BLACK);
            let core = Rect::new(x - half, y - half, SPITE_CORE, SPITE_CORE);
            let color = if core_hot(&self.field, enemy) {
                [master::GOLD, master::SCARLET][frame]
            } else {
                master::SILVER
            };
            fill(canvas, core, area, color);
        }
        if let Some(elite) = enemy.elite {
            // Its pip at the top right, and a ring while its ward holds.
            let pip = (at.0 + rect.w as i32 - 3, at.1 - 2);
            let (rows, inks) = palette::elite(elite);
            scene::art_at(canvas, rows, pip, (&inks, 1, true), area);
            if enemy.ward > 0 && (self.steps / 6) % 4 != 3 {
                let radius = (rect.w.max(rect.h) / 2.0) as i32 + 3;
                let centre = layout.to_canvas((enemy.x, enemy.y));
                ring(canvas, centre, radius, 1, palette::SHIELD[1], area);
            }
        }
        if enemy.kind == Kind::Turret {
            // The barrel points where the guns aim (the ship or a decoy).
            let ship = self.field.aim_point();
            let (dx, dy) = (ship.0 - enemy.x, ship.1 - enemy.y);
            let length = dx.hypot(dy).max(1.0);
            // Rasterised at its angle on the fine grid: a keyed run of
            // fine dots every half pixel, dark root to lit tip.
            let k = canvas.scale();
            let (ox, oy) = layout.to_canvas((0.0, 0.0));
            let dots: Vec<((i32, i32), Rgb)> = (8..=20)
                .map(|half| {
                    let reach = half as f32 / 2.0;
                    let point = (enemy.x + dx / length * reach, enemy.y + dy / length * reach);
                    let fine = canvas.to_fine((ox as f32 + point.0, oy as f32 + point.1));
                    (fine, barrel[((half - 8) / 4).min(3) as usize])
                })
                .collect();
            for (size, keyed) in [(k + 2, true), (k, false)] {
                for &((x, y), color) in &dots {
                    let dot = Rect::new(x - size / 2, y - size / 2, size, size);
                    let color = if keyed { palette::KEYLINE } else { color };
                    sandbox_ui::pixel::fine::fill(canvas, dot, area, color);
                }
            }
        }
    }
}
