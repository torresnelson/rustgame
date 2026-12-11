//! Retro8 screen drawing: the logo, the 1.5x text's stand-in, panels
//! and their frames, banner plates, the hangar's sign plates, the boss
//! plate's marks, the fracture and synergy sigils, the assist tag, the
//! surge band, the champion's mark.
//!
//! Owner: F7 (screens, with `ui-expert`; the marks' art is F6's),
//! `plans/claude/skyfire-retro8.md` phase 1. Palettes in
//! `palette::retro8::screens`. Hooks (called from the shared code,
//! phase 0): [`draw_logo`] (`draw::draw_logo`), [`text_mid`]
//! (`text15::draw`), [`panel`] (`draw::draw_box`'s fill and frame),
//! [`frame`] (`draw::panel_frame`), [`framed_plate`]
//! (`draw::framed_plate`), [`sign_plate`] (`scene::sign_plate`),
//! [`plated`] (`plate::plated`: the lamp and armour pip),
//! [`champion_mark`] (`plate::draw_champion_mark`), [`sigil`]
//! (`draw::draw_fracture_sigil`, `synergy::draw_sigil`),
//! [`assist_tag`] (`assist::draw_assist_tag_scaled`), [`surge_band`]
//! (`surge::draw_band`).
//!
//! The hangar wall (`draw::wall`), the map (`draw::map`) and the boss
//! plate (`draw::plate`) still draw their own fills: at render scale 1
//! they come out plain, in their hi-bit colours; F7 asks the
//! integration owner for a hook where one is needed.
//!
//! Phase 0: the 15d6c57 logo and `widgets::draw_box` panels; the other
//! plates in the master colours nearest the hi-bit ones ([`to_master`]).

use super::*;
use crate::palette::cast_ramps::Plate;
use crate::palette::retro8::screens as pal;
use crate::palette::scene_ramps::Sign;
use crate::sprites::hibit_marks::Sigil;
use sandbox_ui::pixel::palette::MASTER;

/// The master colour nearest `color` (squared distance): a stand-in
/// for a hi-bit ramp step until a family names its own.
pub fn to_master(color: Rgb) -> Rgb {
    let d = |c: Rgb| {
        let (dr, dg, db) = (
            i32::from(c.0) - i32::from(color.0),
            i32::from(c.1) - i32::from(color.1),
            i32::from(c.2) - i32::from(color.2),
        );
        dr * dr + dg * dg + db * db
    };
    MASTER
        .into_iter()
        .min_by_key(|&c| d(c))
        .unwrap_or(master::BLACK)
}

/// The SKYFIRE logo at `(cx, top)` and `scale`, graded cream to copper.
pub fn draw_logo(
    canvas: &mut Canvas,
    (cx, top): (i32, i32),
    scale: i32,
    _steps: u64,
    _calm: bool,
    area: Rect,
) -> Rect {
    logo(canvas, "SKYFIRE", (cx, top), scale, &pal::LOGO, area)
}

/// The 1.5x text's stand-in at render scale 1: scale 1 text in the
/// 1.5x layout's box (decision 2: 1.5x cannot exist at scale 1; F7
/// picks scale 1 or 2 per use), outlined 1 px in `outline` if given;
/// noted as `Size::Mid` like the text it stands for.
pub fn text_mid(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    (color, outline): (Rgb, Option<Rgb>),
    area: Rect,
) -> Rect {
    let rects = pixelfont::pixel_rects(text, 1);
    if let Some(outline) = outline {
        for r in &rects {
            let grown = Rect::new(at.0 + r.x - 1, at.1 + r.y - 1, r.w + 2, r.h + 2);
            fill(canvas, grown, area, outline);
        }
    }
    for r in &rects {
        fill(
            canvas,
            Rect::new(at.0 + r.x, at.1 + r.y, r.w, r.h),
            area,
            color,
        );
    }
    let (w, h) = super::super::text15::size(text);
    let rect = Rect::new(at.0, at.1, w, h);
    said(text, Size::Mid, color, outline.is_some(), rect);
    rect
}

/// A panel's fill and frame: black, a white outer line and a blue inner
/// one (`widgets::draw_box`).
pub fn panel(canvas: &mut Canvas, rect: Rect) {
    canvas.fill_rect(rect, master::BLACK);
    frame(canvas, rect);
}

/// A panel's frame: white outside, blue two px in.
pub fn frame(canvas: &mut Canvas, rect: Rect) {
    canvas.outline(rect, WHITE, 1);
    let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
    canvas.outline(inner, BOX_BLUE, 1);
}

/// A banner's plate on `band`: a black keyline above, a lit rim, a mid
/// line, a flat body (hazard stripes crawling `offset` px for a
/// warning), a rim line over a black foot.
pub fn framed_plate(canvas: &mut Canvas, band: Rect, plate: &Plate, offset: i32, area: Rect) {
    let (body, rim, mid) = (
        to_master(plate.body[0]),
        to_master(plate.rim),
        to_master(plate.mid),
    );
    fill(canvas, band, area, body);
    if let Some(color) = plate.stripes {
        banner::hazard(canvas, band, to_master(color), offset, area);
    }
    let row = |y: i32| Rect::new(band.x, y, band.w, 1);
    fill(canvas, row(band.y - 1), area, master::BLACK);
    fill(canvas, row(band.y), area, rim);
    fill(canvas, row(band.y + 1), area, rim);
    fill(canvas, row(band.y + 2), area, mid);
    fill(
        canvas,
        Rect::new(band.x, band.y + band.h - 4, band.w, 2),
        area,
        rim,
    );
    fill(
        canvas,
        Rect::new(band.x, band.y + band.h - 2, band.w, 2),
        area,
        master::BLACK,
    );
}

/// A bay's sign plate on `rect`: a flat body, a lit rim along the top,
/// the mid line under it, a black foot.
pub fn sign_plate(canvas: &mut Canvas, rect: Rect, sign: &Sign, area: Rect) {
    fill(canvas, rect, area, to_master(sign.body[0]));
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w, 1),
        area,
        to_master(sign.rim),
    );
    fill(
        canvas,
        Rect::new(rect.x, rect.y + 1, rect.w, 1),
        area,
        to_master(sign.mid),
    );
    let foot = Rect::new(rect.x, rect.y + rect.h - 2, rect.w, 2);
    fill(canvas, foot, area, master::BLACK);
}

/// A boss plate's mark (the NO-HIT lamp, the armour pip): the twin of
/// `rows` keyed on a black plate 1 px round, its top-left at field px
/// `rect`'s; the rect it covers.
pub fn plated(canvas: &mut Canvas, area: Rect, rows: &[&str], rect: Rect) -> Rect {
    let at = Rect::new(area.x + rect.x, area.y + rect.y, rect.w, rect.h);
    let back = Rect::new(at.x - 1, at.y - 1, at.w + 2, at.h + 2);
    fill(canvas, back, area, master::BLACK);
    twin_at(canvas, rows, (at.x, at.y), (1, Paint::Keyed), area);
    at
}

/// A champion's crown on its black plate `rect` at `scale`: keyed, or
/// a slate-rimmed silhouette when `dim` (one that may come).
pub fn champion_mark(canvas: &mut Canvas, rect: Rect, scale: i32, dim: bool, area: Rect) {
    fill(canvas, rect, area, master::BLACK);
    let rows = &crate::sprites::hibit_r17::CROWN;
    let paint = if dim {
        Paint::Silhouette(master::SLATE)
    } else {
        Paint::Keyed
    };
    twin_at(canvas, rows, (rect.x + 1, rect.y + 1), (scale, paint), area);
}

/// A fracture's or synergy's sigil, its top-left at `at`, at `scale`:
/// its plate's twin, then its rank pips (the hi-bit slots halved).
pub fn sigil(canvas: &mut Canvas, sigil: &Sigil, at: (i32, i32), scale: i32, area: Rect) {
    let s = scale.max(1);
    twin_at(canvas, sigil.plate.rows, at, (scale, Paint::Plain), area);
    let pip = &crate::sprites::hibit_marks::PIP;
    for (px, py) in sigil.pips() {
        let p = (at.0 + px / 2 * s, at.1 + py / 2 * s);
        twin_at(canvas, pip, p, (scale, Paint::Plain), area);
    }
}

/// The ASSIST tag at `scale`, its top-left at `at`.
pub fn assist_tag(canvas: &mut Canvas, at: (i32, i32), scale: i32, area: Rect) {
    let rows = &crate::sprites::hibit_marks::ASSIST_TAG;
    twin_at(canvas, rows, at, (scale, Paint::Plain), area);
}

/// The SURGE warning's band along the field's top edge from `top`, its
/// tiles side by side, marching with `step`.
pub fn surge_band(canvas: &mut Canvas, area: Rect, top: i32, step: u64) {
    let rows = crate::sprites::hibit_r17::surge_band_at(step).rows;
    let w = crate::sprites::retro8::twin(rows).map_or(10, |(e, f)| e.layers(f).size().0);
    let mut x = area.x;
    while x < area.x + area.w {
        twin_at(canvas, rows, (x, area.y + top), (1, Paint::Plain), area);
        x += w.max(1);
    }
}
