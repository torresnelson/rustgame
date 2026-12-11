//! Preview sheets of a game's [`Art`](super::registry::Art): each entry's
//! frames at 1x, at 4x and keyed on every ground tone the game names, and
//! frame strips of one area over several steps
//! (`plans/claude/collection-kit.md`, section 2.1). A sheet is a
//! [`Canvas`](crate::Canvas), saved with its colour-blind copies through
//! [`Shots::save_sheet`](super::shots::Shots::save_sheet).
//!
//! The layout is Skyfire's retro8 sheet, pixel for pixel, so its
//! migration writes identical files.

use pixelfont::Rect;

use super::palette::{BLACK, DIM};
use super::registry::Art;
use super::sprite::Look;
use crate::canvas::{Canvas, Rgb};

/// The sheet's backing: a mid grey that is no sprite's colour.
pub const BACKING: Rgb = DIM;

/// The scale of a sheet's large copies.
pub const ZOOM: i32 = 4;

/// The height of `art`'s row on a sheet: its 4x copy and a gap.
fn row_height(art: &Art) -> i32 {
    art.size().1 * ZOOM + 6
}

/// The width `art`'s row needs on a sheet with `grounds` tones.
fn row_width(art: &Art, grounds: usize) -> i32 {
    let (w, _) = art.size();
    let n = art.frames.len() as i32;
    n * (w + 2) + n * (ZOOM * w + 4) + grounds as i32 * (w + 4) + 8
}

/// A preview sheet of `art`, one entry a row on a [`BACKING`] canvas:
/// every frame at 1x, then every frame at 4x, then the first frame keyed
/// in BLACK on a swatch of each of `grounds` (the tones the art stands
/// on: sky bands, deck tones, floors). The sheet is at least 16 x 20 px.
pub fn sheet(art: &[Art], grounds: &[Rgb]) -> Canvas {
    let width = art
        .iter()
        .map(|a| row_width(a, grounds.len()))
        .max()
        .unwrap_or(16)
        .max(16);
    let height = art.iter().map(row_height).sum::<i32>().max(16) + 4;
    let mut canvas = Canvas::new(width, height);
    canvas.fill(BACKING);
    let area = Rect::new(0, 0, width, height);
    let mut y = 2;
    for a in art {
        let (w, h) = a.size();
        let mut x = 2;
        for f in 0..a.frames.len() {
            a.layers(f).draw(&mut canvas, (x, y), Look::PLAIN, area);
            x += w + 2;
        }
        for f in 0..a.frames.len() {
            a.layers(f)
                .draw(&mut canvas, (x, y), Look::scaled(ZOOM), area);
            x += ZOOM * w + 4;
        }
        for &ground in grounds {
            canvas.fill_rect(Rect::new(x - 1, y - 1, w + 2, h + 2), ground);
            a.layers(0)
                .draw_keyed(&mut canvas, (x, y), Look::PLAIN, BLACK, area);
            x += w + 4;
        }
        y += row_height(a);
    }
    canvas
}

/// A frame strip: the `rect` part (logical px) of each of `frames`, in
/// cells of `rect`'s size, `cols` to a row (at least 1), left to right
/// then top to bottom, on a BLACK canvas `cols` cells wide. Pixels of
/// `rect` off a frame stay BLACK. Skyfire's boss strip, generalised.
///
/// The height is Skyfire's arithmetic, `rect.h * (n + cols - 1) / cols`
/// rounded down: it always holds every row, and with many frames to a
/// row it leaves a BLACK band under the last one (kept so Skyfire's
/// strip moves here without a changed pixel).
pub fn strip(frames: &[Canvas], rect: Rect, cols: usize) -> Canvas {
    let cols = cols.max(1) as i32;
    let n = frames.len() as i32;
    let (cw, ch) = (rect.w.max(0), rect.h.max(0));
    let mut out = Canvas::new(cw * cols, ch * (n + cols - 1) / cols);
    for (i, canvas) in (0..).zip(frames) {
        let (ox, oy) = ((i % cols) * cw, (i / cols) * ch);
        for y in 0..ch {
            for x in 0..cw {
                if let Some(c) = canvas.get(rect.x + x, rect.y + y) {
                    out.set(ox + x, oy + y, c);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
