//! The cast on the field: which hi-bit art and inks each kind of enemy
//! wears ([`enemy_cast`]) and how an enemy is drawn over the field (its
//! beat, a STACKER's glowing lead and its glare, hit flash, carrier mark, elite rim,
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

/// A glowing stacker's stage with `left` steps of its lead to go: 0 for
/// its first third, 1 its second, 2 its last. Its lead frame and glare
/// follow the stage, never the beat, so the tell only ever grows (three
/// steps up in `STACK_LEAD` steps, no blink).
pub fn lead_stage(left: u32) -> usize {
    match left * 3 {
        l if l > 2 * skyfire_core::STACK_LEAD => 0,
        l if l > skyfire_core::STACK_LEAD => 1,
        _ => 2,
    }
}

/// A stage's lead frame (`STACKER_LEAD`): hot orange, then white hot.
pub fn lead_frame(stage: usize) -> usize {
    usize::from(stage > 0)
}

/// The lead glare's centre in the stacker's art (fine px from its top
/// left): the middle of its nose lens.
pub const GLARE_AT: (i32, i32) = (16, 30);
/// Each arm of the glare's cross reaches this far from its centre (fine
/// px), by stage: it grows as the stack nears.
pub const GLARE_ARM: [i32; 3] = [13, 17, 21];
/// The cross's arms are this thick (fine px: 3 field px, rule 7), its
/// square core this wide.
pub const GLARE_THICK: i32 = 6;
pub const GLARE_CORE: i32 = 10;
/// The core's light by stage: it warms to white.
pub const GLARE_CORE_LEVEL: [Level; 3] = [Level::Half, Level::ThreeQuarters, Level::Full];

/// The glare at a leading stacker's nose, its art's top left at `at`
/// (fine): a square-armed cross of added muzzle fire (never round,
/// rule B3) and a square core that warms to white, by `stage`.
pub fn draw_glare(canvas: &mut Canvas, at: (i32, i32), stage: usize, area: Rect) {
    let (cx, cy) = (at.0 + GLARE_AT.0, at.1 + GLARE_AT.1);
    let (arm, t, c) = (GLARE_ARM[stage], GLARE_THICK, GLARE_CORE);
    let across = Rect::new(cx - arm, cy - t / 2, 2 * arm, t);
    let down = Rect::new(cx - t / 2, cy - arm, t, 2 * arm);
    for bar in [across, down] {
        sandbox_ui::pixel::add(canvas, bar, Level::Full, cast_ramps::LEAD_ARM, area);
    }
    let core = Rect::new(cx - c / 2, cy - c / 2, c, c);
    let level = GLARE_CORE_LEVEL[stage];
    sandbox_ui::pixel::add(canvas, core, level, cast_ramps::LEAD_CORE, area);
}

/// An elite's ward round `centre` (fine), `r` fine px out: a dark ring
/// mixed half over what is under it (its keyline, so it reads on a lit
/// deck), then a bright ring of added light inside it, two fine px
/// each, on the fine grid like the ship's shield.
pub fn draw_ward(canvas: &mut Canvas, centre: (i32, i32), r: i32, area: Rect) {
    use sandbox_ui::pixel::Blend;
    let dark = Blend::Mix(Level::Half);
    fx::ring(canvas, centre, r + 2, 2, dark, palette::KEYLINE, area);
    let light = Blend::Add(Level::ThreeQuarters);
    fx::ring(canvas, centre, r, 2, light, cast_ramps::WARD_RIM, area);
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
        if retro8::on(canvas) {
            return retro8::cast::draw_wall_marks(self, canvas, layout);
        }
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
        if retro8::on(canvas) {
            return retro8::cast::draw_enemy(self, canvas, layout, enemy);
        }
        let area = layout.field_rect();
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let plated = self.field.is_plated(enemy);
        // A plated hit throws sparks instead of the flash.
        let sparked = plated && self.sparks.iter().any(|s| near(rect, (s.x, s.y)));
        // Each enemy keeps its own beat; a leading stacker its stage.
        let lead = enemy.stack_left().map(lead_stage);
        let (frames, inks) = enemy_cast(enemy.kind);
        let (frames, frame) = match lead {
            Some(stage) => (stacker_lead(), lead_frame(stage)),
            None => (frames, ((self.steps + enemy.x as u64) / 8 % 2) as usize),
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
        if let Some(stage) = lead {
            draw_glare(canvas, fine, stage, area);
        }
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
                let centre = fx::fine_at(canvas, layout, (enemy.x, enemy.y));
                draw_ward(canvas, centre, radius * canvas.scale(), area);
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
