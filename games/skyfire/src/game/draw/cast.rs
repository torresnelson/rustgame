//! The cast on the field: which hi-bit art and inks each kind of enemy
//! wears ([`enemy_cast`]) and how an enemy is drawn over the field (its
//! beat, hit flash, carrier mark, elite rim, plate rim, hot core, pip,
//! ward and turret barrel).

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
/// place, in the same inks.
// The core does not yet say when a stacker leads (a request to the
// rules track: an `Enemy` accessor for its lead); the tests and the
// preview sheet draw it until then.
#[cfg_attr(not(test), allow(dead_code))]
pub fn stacker_lead() -> Frames {
    frames(&hibit_late::STACKER_LEAD)
}

impl Game {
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
