//! Text at 1.5x on the fine grid, 3 fine pixels a font pixel, for the
//! in-play words a choice rests on (round seventeen, 2.6,
//! `plans/claude/skyfire-round17.md`): the champion tag over the map's
//! boss, the map's stop names, the beacon's two pay lines and the boss
//! plate's armour time.
//!
//! Scale-1 capitals are 7 logical px tall: 10.7 CSS px on a 390 x 844
//! phone held upright, 8.1 held sideways. These are 10.5 logical px
//! (21 fine px at the render scale 2): 16.0 CSS px upright, 12.2
//! sideways. The glyphs are `pixelfont`'s, each font pixel a 3 x 3 fine
//! block, so no font is added and the letters stay the same shapes, a
//! step between scale 1 and scale 2 that the old one-size-a-logical-px
//! grid could not draw.
//!
//! Placement is in logical px like every other text, from the top
//! left; callers centre with [`size`]. The rect noted for the tests is
//! the logical box that holds every fine pixel of the letters.

use super::*;

/// Fine px a font pixel, at the render scale 2.
pub const DOT: i32 = 3;

/// The font's advance, in font pixels: a glyph and its gap.
const ADVANCE: i32 = pixelfont::GLYPH_WIDTH + pixelfont::SPACING;

/// Fine px a font pixel on `canvas`: [`DOT`] at the render scale, and
/// half again a logical px at any other (1 at scale 1, which only a
/// hand-made test canvas has).
fn dot(canvas: &Canvas) -> i32 {
    (DOT * canvas.scale() / RENDER_SCALE).max(1)
}

/// The size of `text` in fine px, at `dot` fine px a font pixel.
fn fine_size(text: &str, dot: i32) -> (i32, i32) {
    let count = pixelfont::normalise(text).chars().count() as i32;
    let w = if count == 0 {
        0
    } else {
        (count * ADVANCE - pixelfont::SPACING) * dot
    };
    (w, pixelfont::GLYPH_HEIGHT * dot)
}

/// The size of `text` in logical px at the render scale, rounded up:
/// 9 px a character less 1.5, and 11 tall (10.5 of letters).
pub fn size(text: &str) -> (i32, i32) {
    let (w, h) = fine_size(text, DOT);
    let k = RENDER_SCALE;
    ((w + k - 1) / k, (h + k - 1) / k)
}

/// The size of `text` as [`draw()`] draws it on `canvas`: [`size`] in
/// the hi-bit look, its retro8 stand-in's at render scale 1 (scale 2
/// where it fits, else scale 1: `retro8::screens::mid_scale`).
pub fn size_on(canvas: &Canvas, text: &str) -> (i32, i32) {
    if retro8::on(canvas) {
        retro8::screens::mid_size(text)
    } else {
        size(text)
    }
}

/// Draw `text` with its top left at fine `(x, y)`, each font pixel a
/// `dot` block grown by `grow` fine px, clipped to `area`.
fn blocks(
    canvas: &mut Canvas,
    text: &str,
    (x, y): (i32, i32),
    (dot, grow): (i32, i32),
    color: Rgb,
    area: Rect,
) {
    for r in pixelfont::pixel_rects(text, 1) {
        let block = Rect::new(
            x + r.x * dot - grow,
            y + r.y * dot - grow,
            dot + 2 * grow,
            dot + 2 * grow,
        );
        sandbox_ui::pixel::fine::fill(canvas, block, area, color);
    }
}

/// Draw `text` at 1.5x with its top left at logical `at` in `color`,
/// outlined 1 logical px in `outline` if given, clipped to `area`;
/// noted for the tests as [`Size::Mid`]. The logical box it covers.
pub fn draw(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    (color, outline): (Rgb, Option<Rgb>),
    area: Rect,
) -> Rect {
    debug_assert!(
        sandbox_ui::pixel::text::drawable(text),
        "{text:?} has a character the font lacks"
    );
    if retro8::on(canvas) {
        return retro8::screens::text_mid(canvas, text, at, (color, outline), area);
    }
    let k = canvas.scale();
    let dot = dot(canvas);
    let (w, h) = fine_size(text, dot);
    let origin = (at.0 * k, at.1 * k);
    if let Some(outline) = outline {
        blocks(canvas, text, origin, (dot, k), outline, area);
    }
    blocks(canvas, text, origin, (dot, 0), color, area);
    // The logical box round every fine pixel of the letters.
    let rect = Rect::new(at.0, at.1, (w + k - 1) / k, (h + k - 1) / k);
    said(text, Size::Mid, color, outline.is_some(), rect);
    rect
}

/// [`draw()`] plain, from the top left.
pub fn label(canvas: &mut Canvas, text: &str, at: (i32, i32), color: Rgb, area: Rect) -> Rect {
    draw(canvas, text, at, (color, None), area)
}

/// [`draw()`] from the top left, outlined in black (it sits on the
/// starfield).
pub fn outlined_left(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    area: Rect,
) -> Rect {
    draw(canvas, text, at, (color, Some(master::BLACK)), area)
}
