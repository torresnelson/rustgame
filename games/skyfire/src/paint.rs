//! Drawing on the field, always clipped to it: rectangles, sprites and
//! tiles of palette letters (drawn as horizontal runs, so a tile row of
//! one colour is one fill), rings and dots.

use crate::palette::Palette;
use pixelfont::Rect;
use sandbox_ui::{Canvas, Rgb};

/// Fill the part of `rect` inside `area`.
pub fn fill(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb) {
    let x0 = rect.x.max(area.x);
    let y0 = rect.y.max(area.y);
    let x1 = (rect.x + rect.w).min(area.x + area.w);
    let y1 = (rect.y + rect.h).min(area.y + area.h);
    if x0 < x1 && y0 < y1 {
        canvas.fill_rect(Rect::new(x0, y0, x1 - x0, y1 - y0), color);
    }
}

/// The colour of a palette letter, `None` for clear.
pub fn color_of(letter: u8, palette: &Palette) -> Option<Rgb> {
    match letter {
        b'a' => Some(palette[0]),
        b'b' => Some(palette[1]),
        b'c' => Some(palette[2]),
        _ => None,
    }
}

/// Draw `rows` of palette letters with the top-left at `(x, y)`, one
/// pixel each, clipped to `area`.
pub fn sprite(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    palette: &Palette,
    area: Rect,
) {
    let width = rows.first().map_or(0, |r| r.len() as i32);
    let bounds = Rect::new(x, y, width, rows.len() as i32);
    if !overlaps(bounds, area) {
        return;
    }
    for (r, line) in rows.iter().enumerate() {
        let py = y + r as i32;
        if py < area.y || py >= area.y + area.h {
            continue;
        }
        let bytes = line.as_bytes();
        let mut c = 0;
        while c < bytes.len() {
            let letter = bytes[c];
            let start = c;
            while c < bytes.len() && bytes[c] == letter {
                c += 1;
            }
            if let Some(color) = color_of(letter, palette) {
                let run = Rect::new(x + start as i32, py, (c - start) as i32, 1);
                fill(canvas, run, area, color);
            }
        }
    }
}

/// A ring `thickness` pixels wide just inside `radius`, round `(cx, cy)`,
/// as runs on each row.
pub fn ring(
    canvas: &mut Canvas,
    (cx, cy): (i32, i32),
    radius: i32,
    thickness: i32,
    color: Rgb,
    area: Rect,
) {
    let outer = radius as f32;
    let inner = (radius - thickness) as f32;
    for dy in -radius..radius {
        let y = dy as f32 + 0.5;
        let reach = |r: f32| (r * r - y * y).max(0.0).sqrt().round() as i32;
        if y.abs() > outer {
            continue;
        }
        let o = reach(outer);
        if y.abs() >= inner {
            fill(canvas, Rect::new(cx - o, cy + dy, 2 * o, 1), area, color);
        } else {
            let i = reach(inner);
            fill(canvas, Rect::new(cx - o, cy + dy, o - i, 1), area, color);
            fill(canvas, Rect::new(cx + i, cy + dy, o - i, 1), area, color);
        }
    }
}

pub fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// A number in 0..1 from three numbers, the same every time (for star
/// places, debris angles and the like).
pub fn hash(a: i64, b: i64, salt: u64) -> f32 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}
