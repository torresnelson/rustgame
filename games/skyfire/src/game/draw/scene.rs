//! Drawing the hi-bit scene art off the field (`sprites::hibit_scene`):
//! ramp art placed by its logical top-left or centre, keyed or as a dark
//! silhouette with a dim rim (a stop not open, a medal not earned), the
//! hangar's sign plates, and the fighter as the map and the hangar show
//! it.

use super::*;
use crate::palette::scene_ramps::Sign;
use crate::sprites::hibit_field;
use sandbox_ui::pixel::Blend;

/// Ramp art at `at` (logical top-left) at `scale` fine px a symbol,
/// keyed in black (`keyed`) or not.
pub fn art_at(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    (inks, scale, keyed): (&Inks, i32, bool),
    area: Rect,
) {
    if retro8::on(canvas) {
        let paint = if keyed {
            retro8::Paint::Keyed
        } else {
            retro8::Paint::Plain
        };
        retro8::twin_at(canvas, rows, (x, y), (scale, paint), area);
        return;
    }
    let k = canvas.scale();
    let art = RampSprite::new(rows);
    let look = Look::scaled(scale);
    if keyed {
        art.draw_keyed(canvas, (x * k, y * k), inks, look, master::BLACK, area);
    } else {
        art.draw(canvas, (x * k, y * k), inks, look, area);
    }
}

/// Ramp art centred on `at` (logical) at `scale`, keyed in black.
pub fn art_centred(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    inks: &Inks,
    scale: i32,
    area: Rect,
) {
    if retro8::on(canvas) {
        retro8::twin_centred(canvas, rows, (x, y), (scale, retro8::Paint::Keyed), area);
        return;
    }
    let k = canvas.scale();
    let art = RampSprite::new(rows);
    let look = Look::scaled(scale);
    let at = art.centred_at((x * k, y * k), look);
    art.draw_keyed(canvas, at, inks, look, master::BLACK, area);
}

/// Ramp art's silhouette at `at` (logical top-left) at `scale`: black,
/// with a `rim` one fine px wide round it (a stop not open yet, a medal
/// not earned).
pub fn silhouette(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    (rim, scale): (Rgb, i32),
    area: Rect,
) {
    if retro8::on(canvas) {
        let paint = retro8::Paint::Silhouette(rim);
        retro8::twin_at(canvas, rows, (x, y), (scale, paint), area);
        return;
    }
    let k = canvas.scale();
    let art = RampSprite::new(rows);
    let look = Look::scaled(scale);
    let at = (x * k, y * k);
    art.keyline(canvas, at, rim, look, area);
    art.draw(canvas, at, &[[master::BLACK; 8]; 3], look, area);
}

/// A bay's sign plate on `rect`: its smooth body, a lit rim along the
/// top and the mid line under it, a black foot two px tall (the shape
/// of a banner's plate).
pub fn sign_plate(canvas: &mut Canvas, rect: Rect, sign: &Sign, area: Rect) {
    if retro8::on(canvas) {
        return retro8::screens::sign_plate(canvas, rect, sign, area);
    }
    backdrop::smooth_rows(canvas, rect, &sign.body, area);
    let row = |y: i32| Rect::new(rect.x, y, rect.w, 1);
    fill(canvas, row(rect.y), area, sign.rim);
    fill(canvas, row(rect.y + 1), area, sign.mid);
    let foot = Rect::new(rect.x, rect.y + rect.h - 2, rect.w, 2);
    fill(canvas, foot, area, master::BLACK);
}

/// The fighter level, nose up, its top-left at `at` (logical) at
/// `scale` (2 in the hangar, 1 on the map): its shadow down and right
/// (`shadow`, logical px; none on the map), the hand-shaded hull keyed
/// in black, and its flame added as light while it burns.
pub fn fighter(
    canvas: &mut Canvas,
    (x, y): (i32, i32),
    (scale, shadow, flame): (i32, Option<(i32, i32)>, Option<usize>),
    area: Rect,
) {
    if retro8::on(canvas) {
        return retro8::field::fighter(canvas, (x, y), (scale, shadow, flame), area);
    }
    let k = canvas.scale();
    let art = RampSprite::new(&hibit_field::SHIP[2]);
    let look = Look::scaled(scale);
    let at = (x * k, y * k);
    if let Some((dx, dy)) = shadow {
        let black = [[master::BLACK; 8]; 3];
        art.draw(canvas, (at.0 + dx * k, at.1 + dy * k), &black, look, area);
    }
    let inks = crate::palette::field_ramps::SHIP_INKS;
    art.draw_keyed(canvas, at, &inks, look, master::BLACK, area);
    if let Some(frame) = flame {
        let (_, h) = art.size();
        let flame = RampSprite::new(&hibit_field::FLAME[frame % 2]);
        let below = at.1 + (h / 2 + hibit_field::FLAME_AT) * scale;
        flame.draw_blend(
            canvas,
            (at.0, below),
            &crate::palette::field_ramps::FLAME_INKS,
            look,
            Blend::Add(Level::Full),
            area,
        );
    }
}
