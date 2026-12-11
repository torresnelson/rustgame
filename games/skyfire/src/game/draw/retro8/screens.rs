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

/// The SKYFIRE logo centred on `cx` in the box the font logo of `scale`
/// takes from `top` (7 x `scale` px tall): the art logo
/// (`sprites::retro8::screens`), one art px `scale / 3` px, each word
/// keyed in black; a white sheen sweeps its letters once every
/// `SHEEN_EVERY` steps unless `calm`. At a scale that is no multiple of
/// 3, the font logo in FIRE's grade. The rect it covers.
pub fn draw_logo(
    canvas: &mut Canvas,
    (cx, top): (i32, i32),
    scale: i32,
    steps: u64,
    calm: bool,
    area: Rect,
) -> Rect {
    use crate::sprites::retro8::screens::{LOGO_FIRE, LOGO_FIRE_X, LOGO_SIZE, LOGO_SKY};
    if scale < 3 || scale % 3 != 0 {
        return logo(canvas, "SKYFIRE", (cx, top), scale, &pal::LOGO, area);
    }
    let k = scale / 3;
    let (w, h) = LOGO_SIZE;
    let (x, y) = (cx - w * k / 2, top + (7 * scale - h * k) / 2);
    let look = Look8::scaled(k);
    for (name, dx) in [("LOGO_SKY", 0), ("LOGO_FIRE", LOGO_FIRE_X)] {
        if let Some(word) = crate::sprites::retro8::find(name) {
            word.layers(0)
                .draw_keyed(canvas, (x + dx * k, y), look, master::BLACK, area);
        }
    }
    let age = steps % SHEEN_EVERY;
    if !calm && age < SHEEN_STEPS {
        // Stepped every 2 steps, as a hand-timed frame would be.
        let span = w + h / 2 + 4;
        let lead = -2 + span * (age - age % 2) as i32 / SHEEN_STEPS as i32;
        for (rows, dx) in [(&LOGO_SKY, 0), (&LOGO_FIRE, LOGO_FIRE_X)] {
            for (ry, row) in rows.iter().enumerate() {
                for (rx, ch) in row.bytes().enumerate() {
                    let (px, py) = (dx + rx as i32, ry as i32);
                    if ch != b'.' && (0..2).contains(&(px + py / 2 - lead)) {
                        let at = Rect::new(x + px * k, y + py * k, k, k);
                        fill(canvas, at, area, pal::SHEEN);
                    }
                }
            }
        }
    }
    Rect::new(x - k, y - k, (w + 2) * k, (h + 2) * k)
}

/// A title with its drop shadow (`widgets::title`'s shape) centred on
/// `at`: the shadow the master colour nearest the title's 70 % shade
/// (umber under gold, slate grey under white, wine under orchid). The
/// rect of its letters.
pub fn title(canvas: &mut Canvas, text: &str, at: (i32, i32), color: Rgb, scale: i32) -> Rect {
    let shadow = to_master(widgets::shade(color, -0.7));
    canvas.text(text, at, color, scale, Some(shadow), true)
}

/// The widest a 1.5x word may grow at scale 2 (px): wider ones (the
/// beacon's pay line, 274 px at scale 2 on a 240 px field) stay at
/// scale 1.
pub const MID_WIDE: i32 = 200;

/// The scale the 1.5x text `text` takes at render scale 1 (decision 2:
/// 1.5x cannot exist there). Scale 2 where it fits in [`MID_WIDE`]:
/// its capitals 21.3 CSS px on a 390 x 844 phone upright, 16.3
/// sideways, above the 1.5x text's 16.0 and 12.2; else scale 1 (10.7
/// and 8.1). `plans/claude/skyfire-retro8.md`, the F7 note.
pub fn mid_scale(text: &str) -> i32 {
    if pixelfont::text_size(text, 2).0 <= MID_WIDE {
        2
    } else {
        1
    }
}

/// The size of the 1.5x text `text` at render scale 1, at its
/// [`mid_scale`].
pub fn mid_size(text: &str) -> (i32, i32) {
    pixelfont::text_size(text, mid_scale(text))
}

/// The 1.5x text's stand-in at render scale 1: `text` at its
/// [`mid_scale`] from its top-left `at` (callers lay it out with
/// `text15::size_on`), outlined 1 px in `outline` if given; noted as
/// `Size::Mid` like the text it stands for.
pub fn text_mid(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    (color, outline): (Rgb, Option<Rgb>),
    area: Rect,
) -> Rect {
    let rects = pixelfont::pixel_rects(text, mid_scale(text));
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
    let (w, h) = mid_size(text);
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
    let plate = plate8(plate);
    let (rim, mid) = (plate.rim, plate.mid);
    two_bands(canvas, band, (plate.top, plate.bottom), area);
    if let Some(color) = plate.stripes {
        banner::hazard(canvas, band, color, offset, area);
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

/// The retro8 plate standing for the hi-bit banner plate `plate`, by
/// role: a warning's, an item's, else the plain one.
pub fn plate8(plate: &Plate) -> pal::Plate {
    use crate::palette::cast_ramps::{PLATE_ITEM, PLATE_WARNING};
    if plate.stripes.is_some() || *plate == PLATE_WARNING {
        pal::PLATE_WARNING
    } else if *plate == PLATE_ITEM {
        pal::PLATE_ITEM
    } else {
        pal::PLATE_PLAIN
    }
}

/// `rect` in two flat bands, `top` over `bottom`, the row between them
/// a 2 x 2 dither of both anchored to the canvas (decision 4's raster
/// bands).
pub fn two_bands(canvas: &mut Canvas, rect: Rect, (top, bottom): (Rgb, Rgb), area: Rect) {
    let seam = rect.y + rect.h / 2;
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w, seam - rect.y),
        area,
        top,
    );
    fill(
        canvas,
        Rect::new(rect.x, seam, rect.w, rect.y + rect.h - seam),
        area,
        bottom,
    );
    let mut x = rect.x + (rect.x + seam).rem_euclid(2);
    while x < rect.x + rect.w {
        fill(canvas, Rect::new(x, seam, 1, 1), area, top);
        x += 2;
    }
}

/// The retro8 sign colours standing for the hi-bit `sign`, by role:
/// `[body, mid line, rim]`.
pub fn sign8(sign: &Sign) -> sandbox_ui::pixel::Palette {
    use crate::palette::scene_ramps::{SIGN_FOCUS, SIGN_SHUT};
    if *sign == SIGN_FOCUS {
        pal::SIGN_FOCUS
    } else if *sign == SIGN_SHUT {
        pal::SIGN_SHUT
    } else {
        pal::SIGN_LIT
    }
}

/// A bay's sign plate on `rect`: a flat body, a lit rim along the top,
/// the mid line under it, a black foot.
pub fn sign_plate(canvas: &mut Canvas, rect: Rect, sign: &Sign, area: Rect) {
    let [body, mid, rim] = sign8(sign);
    fill(canvas, rect, area, body);
    fill(canvas, Rect::new(rect.x, rect.y, rect.w, 1), area, rim);
    fill(canvas, Rect::new(rect.x, rect.y + 1, rect.w, 1), area, mid);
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

/// A champion's crown on its black plate `rect` at `scale`: keyed, in
/// its `tint`'s colours (a palette swap of one art,
/// `palette::retro8::marks::crown`), or a slate-rimmed silhouette when
/// `dim` (one that may come).
pub fn champion_mark(
    canvas: &mut Canvas,
    rect: Rect,
    (tint, scale, dim): (Option<Tint>, i32, bool),
    area: Rect,
) {
    fill(canvas, rect, area, master::BLACK);
    let rows = &crate::sprites::hibit_r17::CROWN;
    let at = (rect.x + 1, rect.y + 1);
    if dim {
        let paint = Paint::Silhouette(master::SLATE);
        twin_at(canvas, rows, at, (scale, paint), area);
        return;
    }
    let Some((entry, frame)) = crate::sprites::retro8::twin(rows) else {
        // No twin: noted for the tests, as every twin is.
        twin_at(canvas, rows, at, (scale, Paint::Keyed), area);
        return;
    };
    let inks = |_, _| crate::palette::retro8::marks::crown(tint);
    let key = Some(master::BLACK);
    let look = Look8::scaled(scale);
    entry
        .layers(frame)
        .draw_swapped(canvas, at, look, key, inks, area);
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
