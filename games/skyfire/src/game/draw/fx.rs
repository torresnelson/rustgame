//! The hi-bit field's drawing (`plans/claude/ui/skyfire-hibit-look.md`,
//! phases 2, 3 and 5): enemy bullets with their halo, the player's
//! shots, the ship with its flame and shield, and the explosions, all
//! placed on the canvas's fine grid (half field pixels at render scale
//! 2). Positions here are fine pixels; every clip `area` is logical (the
//! field). Blends (`Blend::Add`, `Blend::Mix`) only for glows, flames,
//! the shield and smoke; everything else is opaque.

use super::super::Layout;
use crate::palette::field_ramps as inks;
use crate::sprites::hibit_field::{
    FLAME, FLAME_AT, HOUND_SIDE, HOUND_SLANT, HOUND_UP, MINE, PELLET, SHIP,
};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::fine::{self, Art, RampSprite};
use sandbox_ui::pixel::{Blend, Level, Look, add, mix, ramp};
use sandbox_ui::{Rgb, pixel::palette as master};
use skyfire_core::{Bullet, Family, Shot};
use std::f32::consts::TAU;

/// The dark keyline round every bullet, shot and the ship (rule B2).
pub const KEY: Rgb = master::BLACK;

/// Steps each of a pellet's two frames shows: a blink of 3 a second.
pub const PELLET_BLINK: u64 = 10;
/// Steps each of a mine's two frames shows.
pub const MINE_BLINK: u64 = 12;
/// A pellet's halo: added light out to this many fine px from its
/// centre (1.7 x the 6 px sprite's radius at render scale 2, under the
/// 2.4 of rule B6).
pub const HALO_R: i32 = 10;

/// A world point (field px) as a fine pixel on `canvas`: half field
/// pixels at render scale 2.
pub fn fine_at(canvas: &Canvas, layout: &Layout, (x, y): (f32, f32)) -> (i32, i32) {
    let (fx, fy) = layout.field;
    canvas.to_fine((fx as f32 + x, fy as f32 + y))
}

/// Add `color` as light over a disc of radius `r` (fine) round `centre`.
pub fn glow(
    canvas: &mut Canvas,
    (cx, cy): (i32, i32),
    r: i32,
    level: Level,
    color: Rgb,
    area: Rect,
) {
    for dy in -r..=r {
        let half = disc_half(r, dy);
        let row = Rect::new(cx - half, cy + dy, 2 * half, 1);
        add(canvas, row, level, color, area);
    }
}

/// The half width of a disc of radius `r` on row `dy` from its centre.
fn disc_half(r: i32, dy: i32) -> i32 {
    let rr = (r * r - dy * dy).max(0) as f32;
    (rr.sqrt() + 0.5) as i32
}

/// An enemy bullet centred on `at` (fine): a mine (spiked, blinking) or
/// a pellet with its halo of added light, keyed dark.
pub fn draw_bullet(canvas: &mut Canvas, bullet: &Bullet, at: (i32, i32), steps: u64, area: Rect) {
    if bullet.ttl.is_some() {
        let art = RampSprite::new(&MINE[((steps / MINE_BLINK) % 2) as usize]);
        let top_left = art.centred_at(at, Look::PLAIN);
        art.draw_keyed(canvas, top_left, &inks::MINE_INKS, Look::PLAIN, KEY, area);
        return;
    }
    glow(
        canvas,
        at,
        HALO_R,
        Level::Quarter,
        inks::PELLET_INKS[0][3],
        area,
    );
    let art = RampSprite::new(&PELLET[((steps / PELLET_BLINK) % 2) as usize]);
    let top_left = art.centred_at(at, Look::PLAIN);
    art.draw_keyed(canvas, top_left, &inks::PELLET_INKS, Look::PLAIN, KEY, area);
}

/// A player shot centred on `at` (fine), in its gun's look: the FAN
/// (and any shot no gun fired) twin GOLD bolts, or one bolt as wide as a
/// wider shot; the RAY one long GLASS bolt keyed dark down both sides;
/// the HOUND a STEEL chevron pointing where it flies, keyed. Bars and
/// chevrons, never round (rule B3), never in a bullet's hues (B4); a
/// thin glow of added light round each bolt.
pub fn draw_shot(canvas: &mut Canvas, shot: &Shot, (x, y): (i32, i32), area: Rect) {
    let family = shot.family();
    if family == Some(Family::Hound) {
        let (rows, look) = hound_look(shot.vx, shot.vy);
        let art = RampSprite::new(rows);
        let top_left = art.centred_at((x, y), look);
        art.draw_keyed(canvas, top_left, &inks::HOUND_INKS, look, KEY, area);
        return;
    }
    let k = canvas.scale();
    let (w, h) = (
        (shot.w * k as f32).round() as i32,
        (shot.h * k as f32).round() as i32,
    );
    let ray = family == Some(Family::Ray);
    let ramp = if ray { inks::RAY_RAMP } else { inks::BOLT_RAMP };
    // Two bolts a field px wide, a field px apart, or one as wide as the
    // shot.
    let bolts = if w == 2 * k && !ray {
        [(x - k, k), (x + k, k)]
    } else {
        [(x - w / 2, w), (x, 0)]
    };
    let top = y - h / 2;
    if ray {
        let (left, width) = bolts[0];
        let keyed = Rect::new(left - k, top + h / 4, width + 2 * k, h - h / 4 + k);
        fine::fill(canvas, keyed, area, KEY);
    }
    for (left, width) in bolts.into_iter().filter(|b| b.1 > 0) {
        if !ray {
            // The RAY's keyline is its edge; the gold bolts glow.
            let glow_rect = Rect::new(left - 1, top - 1, width + 2, h + 2);
            add(canvas, glow_rect, Level::Quarter, ramp[4], area);
        }
        // A white-hot tip, a light body, a dark tail, a fine row each.
        let bands = [
            (h / 8, ramp[7]),
            (h / 8, ramp[6]),
            (h / 2 - h / 8, ramp[5]),
            (h / 8, ramp[4]),
            (h / 8, ramp[3]),
        ];
        let mut row = top;
        let last = bands.len() - 1;
        for (i, (rows, color)) in bands.into_iter().enumerate() {
            let rows = if i == last { top + h - row } else { rows };
            fine::fill(canvas, Rect::new(left, row, width, rows), area, color);
            row += rows;
        }
        // The core: a light line down the bolt's middle.
        if width >= 4 {
            let core = Rect::new(left + width / 2 - 1, top + h / 8, 2, h / 2);
            fine::fill(canvas, core, area, ramp[7]);
        }
    }
}

/// A HOUND dart's art and flips for its heading `(vx, vy)`: the nearest
/// of eight directions.
pub fn hound_look(vx: f32, vy: f32) -> (&'static [&'static str], Look) {
    // 0 is straight up, then clockwise in eighths of a turn.
    let eighth = ((vx.atan2(-vy) / (TAU / 8.0)).round() as i32).rem_euclid(8);
    let look = |flip_x, flip_y| Look {
        flip_x,
        flip_y,
        scale: 1,
    };
    match eighth {
        0 => (&HOUND_UP[..], look(false, false)),
        1 => (&HOUND_SLANT[..], look(false, false)),
        2 => (&HOUND_SIDE[..], look(false, false)),
        3 => (&HOUND_SLANT[..], look(false, true)),
        4 => (&HOUND_UP[..], look(false, true)),
        5 => (&HOUND_SLANT[..], look(true, true)),
        6 => (&HOUND_SIDE[..], look(true, false)),
        _ => (&HOUND_SLANT[..], look(true, false)),
    }
}

/// The ship's shadow falls this far down and right (fine px; light from
/// the top left), a half mix toward black on whatever is below.
pub const SHIP_SHADOW: (i32, i32) = (12, 18);
/// The shield bubble's radius (fine px): the old ring's 13 field px.
pub const SHIELD_R: i32 = 26;
/// The shield's rim brightens and dims every this many steps: 2.5 a
/// second, under the limit of 3.
pub const SHIELD_BEAT: u64 = 12;

/// How the ship is drawn: its pose, flame and shield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipLook {
    /// -2 (hard left) to 2 (hard right).
    pub lean: i32,
    /// The flame's frame (0 or 1).
    pub flame: usize,
    /// Over the QUICK line: a gold flame.
    pub quick: bool,
    pub shield: bool,
    pub steps: u64,
}

/// The fighter centred on `at` (fine): its shadow mixed onto what is
/// below, the keyed hand-shaded pose for its lean, the engine flames
/// added as light, and a translucent shield bubble with a lit rim.
pub fn draw_ship(canvas: &mut Canvas, (x, y): (i32, i32), look: ShipLook, area: Rect) {
    let art = RampSprite::new(&SHIP[(look.lean.clamp(-2, 2) + 2) as usize]);
    let top_left = art.centred_at((x, y), Look::PLAIN);
    let clip_to = fine::fine_area(canvas, area);
    let shadow = (top_left.0 + SHIP_SHADOW.0, top_left.1 + SHIP_SHADOW.1);
    art.runs(shadow, Look::PLAIN, clip_to, |_, rect| {
        mix(canvas, rect, Level::Half, master::BLACK, area);
    });
    art.draw_keyed(canvas, top_left, &inks::SHIP_INKS, Look::PLAIN, KEY, area);
    let flame = RampSprite::new(&FLAME[look.flame % 2]);
    let colors = if look.quick {
        &inks::FLAME_QUICK_INKS
    } else {
        &inks::FLAME_INKS
    };
    let at = (top_left.0 + look.lean, y + FLAME_AT);
    flame.draw_blend(
        canvas,
        at,
        colors,
        Look::PLAIN,
        Blend::Add(Level::Full),
        area,
    );
    if look.shield {
        // A GLASS tint over the ship, a rim of added light that beats
        // slowly, a white glint at its top left.
        disc(
            canvas,
            (x, y),
            SHIELD_R,
            Blend::Mix(Level::Quarter),
            inks::SHIELD_TINT,
            area,
        );
        let rim = if (look.steps / SHIELD_BEAT).is_multiple_of(2) {
            Level::Half
        } else {
            Level::ThreeQuarters
        };
        ring(
            canvas,
            (x, y),
            SHIELD_R,
            2,
            Blend::Add(rim),
            inks::SHIELD_RIM,
            area,
        );
        let glint = Rect::new(x - SHIELD_R / 2 - 2, y - SHIELD_R / 2 - 4, 4, 2);
        add(canvas, glint, Level::Half, ramp::WHITE, area);
    }
}

/// `color` blended (`how`) over a disc of radius `r` (fine) round
/// `centre`.
pub fn disc(canvas: &mut Canvas, (cx, cy): (i32, i32), r: i32, how: Blend, color: Rgb, area: Rect) {
    for dy in -r..=r {
        let half = disc_half(r, dy);
        fine::blend(
            canvas,
            Rect::new(cx - half, cy + dy, 2 * half, 1),
            area,
            color,
            how,
        );
    }
}

/// `color` blended (`how`) over a ring `thick` fine px wide just inside
/// radius `r` (fine) round `centre`.
pub fn ring(
    canvas: &mut Canvas,
    (cx, cy): (i32, i32),
    r: i32,
    thick: i32,
    how: Blend,
    color: Rgb,
    area: Rect,
) {
    let inner = r - thick;
    for dy in -r..=r {
        let outer = disc_half(r, dy);
        let hole = if dy.abs() < inner {
            disc_half(inner, dy)
        } else {
            0
        };
        for x0 in [cx - outer, cx + hole] {
            let rect = Rect::new(x0, cy + dy, outer - hole, 1);
            fine::blend(canvas, rect, area, color, how);
        }
    }
}
