//! Sizes on a phone: how big a canvas's text and touch targets come out
//! in CSS px on a [`PHONE`] held the layout's way, and the floors the
//! collection holds them to (`plans/claude/collection-kit.md`, section
//! 2.2; decisions 5 (a) and 6 (a)).
//!
//! A canvas is shown letterboxed at the largest size that fits the
//! phone held the layout's way (portrait canvases upright, landscape
//! ones sideways), so one canvas px is [`css_per_px`] CSS px. Checks
//! return the misses as a `Vec<String>`, empty when all is well.

use pixelfont::Rect;

/// The phone the sizes are measured on, in CSS px (width, height): a
/// common 6.1 inch phone held upright.
pub const PHONE: (f32, f32) = (390.0, 844.0);

/// The smallest capital letter any line may show, in CSS px (decision
/// 5 (a)).
pub const CAP_FLOOR_CSS: f32 = 8.0;

/// The capital height text aims for where it fits, in CSS px (what
/// Skyfire's upright layout shows at scale 1).
pub const CAP_TARGET_CSS: f32 = 10.7;

/// The font scale of play-critical values (score, lives, timer) and of
/// decision text (start, restart and choice prompts; score and best on
/// the game over panel), whatever the canvas (decision 5 (a)).
pub const CRITICAL_SCALE: i32 = 2;

/// The smallest secondary button (sound, pause, menu items), in CSS px:
/// WCAG 2.5.8 (decision 6 (a)).
pub const TARGET_FLOOR_CSS: f32 = 24.0;

/// The smallest play control (pads, fire, flap, start), in CSS px:
/// WCAG 2.5.5 and Apple's guideline (decision 6 (a)).
pub const TARGET_CSS: f32 = 44.0;

/// The font's capital height in font px (the 5 x 7 font).
const CAP_ROWS: f32 = pixelfont::GLYPH_HEIGHT as f32;

/// CSS px per canvas px on the [`PHONE`] held the layout's way: the
/// canvas's short side on the phone's short side, its long side on the
/// long one, the smaller fit (Skyfire's `css`). A 256 x 504 canvas
/// gives 390 / 256 = 1.52.
pub fn css_per_px((width, height): (i32, i32)) -> f32 {
    let (short, long) = (width.min(height).max(1), width.max(height).max(1));
    (PHONE.0 / short as f32).min(PHONE.1 / long as f32)
}

/// The height of a capital at font `scale` on the phone, in CSS px.
pub fn cap_css(scale: i32, canvas_size: (i32, i32)) -> f32 {
    CAP_ROWS * scale as f32 * css_per_px(canvas_size)
}

/// The size of a touch target on the phone, in CSS px: its shorter
/// side.
pub fn target_css(rect: Rect, canvas_size: (i32, i32)) -> f32 {
    rect.w.min(rect.h) as f32 * css_per_px(canvas_size)
}

/// The smallest font scale whose capitals reach [`CAP_FLOOR_CSS`] on
/// the phone: 1 on most canvases, 2 on wide portrait ones.
pub fn floor_scale(canvas_size: (i32, i32)) -> i32 {
    (1..8)
        .find(|&scale| cap_css(scale, canvas_size) >= CAP_FLOOR_CSS)
        .unwrap_or(8)
}

/// Touch targets that miss: a shorter side under `floor` CSS px (pass
/// [`TARGET_CSS`] for play controls, [`TARGET_FLOOR_CSS`] for secondary
/// buttons), a target not wholly on the canvas, or two targets that
/// overlap (a stray thumb would hit both).
pub fn check_targets(buttons: &[(&str, Rect)], canvas_size: (i32, i32), floor: f32) -> Vec<String> {
    let mut misses = Vec::new();
    for (i, &(name, rect)) in buttons.iter().enumerate() {
        let size = target_css(rect, canvas_size);
        if size < floor {
            misses.push(format!(
                "{name}: {size:.1} CSS px, under {floor} ({rect:?} on {canvas_size:?})"
            ));
        }
        if !on_canvas(rect, canvas_size) {
            misses.push(format!(
                "{name}: {rect:?} leaves the {canvas_size:?} canvas"
            ));
        }
        for &(other, next) in &buttons[i + 1..] {
            if overlap(rect, next) {
                misses.push(format!("{name} and {other} overlap ({rect:?}, {next:?})"));
            }
        }
    }
    misses
}

/// Whether `rect` lies wholly on a canvas of `canvas_size`.
pub fn on_canvas(rect: Rect, (width, height): (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= width && rect.y + rect.h <= height
}

/// Whether two rects share a pixel (right and bottom edges excluded, so
/// rects that only touch do not overlap).
pub fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[cfg(test)]
mod tests;
