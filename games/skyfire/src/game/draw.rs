//! Drawing Skyfire: the space backdrop, the station floor, everything
//! that flies, the effects (the actives' pulse, beam, decoy and slowed
//! sky among them), the HUD and the screens. Sprites and tiles
//! come from `sprites`, their colours from `palette`, the shared pieces
//! (sprite drawing, explosions, banners, the logo) from `sandbox_ui::pixel`;
//! everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::palette::{boss_ramps, cast_ramps, scene_ramps};
use crate::sprites::POD;
use crate::sprites::hibit_cast;
use crate::sprites::hibit_scene::{
    NODE_DERELICT, NODE_FINAL, NODE_HARD, NODE_NEST, NODE_PATROL, NODE_REPAIR, NODE_SHOP,
    NODE_TREASURE, SHARD,
};
use sandbox_ui::Canvas;
use sandbox_ui::canvas::Level;
use sandbox_ui::pixel::fine::{Art as RampArt, RampSprite};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::ramp::Inks;
use sandbox_ui::pixel::{Dither, Look, Sprite, banner, dither, fill, hash, logo, ring};
use sandbox_ui::widgets::{self, BOX_BLUE, DIM, GOLD, GREEN, WHITE, center, draw_sound_button};
use skyfire_core::items::PEDESTAL_Y;
use skyfire_core::{
    BOMB_STEPS, Boss, CHAIN_MAX_MUL, CHAIN_STEPS, DANGER_MAX, DOCK_STEPS, EXIT, Enemy,
    FULL_STOCK_POINTS, Family, Fracture, ITEM_POINTS, ITEM_SIZE, Item, Kind, Leg, MAX_LEVEL, Node,
    POP_STEPS, PULSE_STEPS, Pedestal, Pickup, QUICK_LINE, QUICK_MUL, ROUTE_WAIT, RUN_STAGES, TILE,
    Tile, ZONE_LEGS,
};
use std::f32::consts::TAU;

/// Fine pixels per logical pixel, each way: Skyfire draws its hi-bit art
/// at twice the density of its 240 x 320 field (layouts, hit boxes,
/// touch targets and text sizes stay in logical pixels).
pub const RENDER_SCALE: i32 = 2;

pub(crate) mod assist;
pub(crate) mod boss;
pub(crate) mod cast;
pub(crate) mod deck;
pub(crate) mod fx;
pub(crate) mod map;
pub(crate) mod plate;
pub(crate) mod retro8;
pub(crate) mod scene;
pub(crate) mod surge;
pub(crate) mod synergy;
pub(crate) mod text15;
pub(crate) mod wall;

#[cfg(test)]
pub use cast::enemy_cast;
#[cfg(test)]
pub use deck::tile_art;
pub(crate) use fx::draw_shot;
#[cfg(test)]
pub(crate) use fx::hound_look;

#[cfg(test)]
pub(crate) use wall::board_origin;

/// Text the player reads to decide or to learn a result is drawn at
/// scale 2 or more. Scale 1 is allowed only for these reasons (frame
/// titles cut into box edges are `draw_box`'s own and never come here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Small {
    /// A name beside its value (a bar's name, the DANGER strip's name):
    /// labels small, values big.
    Label,
    /// The keyboard help: the sideways column, and the desktop's Q
    /// under END RUN.
    KeyHelp,
    /// Kill points rising over a blast: juice, not information.
    Points,
    /// The CARGO box beside the field (the pause box lists items big).
    Cargo,
    /// The NEW tag by a heat chip.
    New,
    /// The foot status line and button states: scrap, `SOUND OFF`,
    /// `MUSIC 2`, an empty ACTIVE, a count of ships.
    Status,
    /// A value too long for its box at scale 2 (a seven-digit score in
    /// the upright SCORE box, a four-digit chain in the CHAIN box).
    Overflow,
    /// What an item does, under its name in the pause list: read while
    /// paused.
    ItemLine,
    /// A stop's name and danger on its map plate, and the next rung under
    /// the gate's stakes: read before a pick, with no time limit; the
    /// cursor's stop is big at the map's foot.
    MapNode,
    /// The ASSIST tag's word and speed: a record mark at a box's edge,
    /// the lowest rank of the HUD (round sixteen, 2.8).
    Assist,
}

/// How big a line of text is drawn: a scale, or scale 1 for a [`Small`]
/// reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Scale(i32),
    Small(Small),
    /// 1.5x on the fine grid (`text15`, round seventeen 2.6): the
    /// in-play words a choice rests on where scale 2 cannot fit.
    Mid,
}

impl From<i32> for Size {
    fn from(scale: i32) -> Self {
        Size::Scale(scale)
    }
}

impl From<Small> for Size {
    fn from(why: Small) -> Self {
        Size::Small(why)
    }
}

impl Size {
    pub fn scale(self) -> i32 {
        match self {
            Size::Scale(scale) => scale,
            // 1.5x rounds down: lay it out with `text15::size`.
            Size::Small(_) | Size::Mid => 1,
        }
    }
}

/// Scale 2 if `text` is at most `width` px wide there, else small for
/// `why`.
fn fit(text: &str, width: i32, why: Small) -> Size {
    if pixelfont::text_size(text, 2).0 <= width {
        Size::Scale(2)
    } else {
        Size::Small(why)
    }
}

/// Notes a line of text for the tests.
fn said(text: &str, size: Size, color: Rgb, outlined: bool, rect: Rect) {
    #[cfg(test)]
    log::with(|log| {
        log.said.push(log::Said {
            text: text.to_string(),
            size,
            color,
            outlined,
            rect,
        })
    });
    #[cfg(not(test))]
    let _ = (text, size, color, outlined, rect);
}

/// Notes a banner band for the tests.
fn band_said(band: Rect) {
    #[cfg(test)]
    log::with(|log| log.bands.push(band));
    #[cfg(not(test))]
    let _ = band;
}

/// A meter's cell or pip at `cell`: lit, its `fill` with an `edge`
/// along its top; empty, hollow (a `DIM` rim, 4.9:1 on black, round
/// `DUSK`), so a meter shows its size as well as its fill.
fn draw_cell(canvas: &mut Canvas, cell: Rect, lit: Option<(Rgb, Rgb)>) {
    #[cfg(test)]
    log::with(|log| log.cells.push((cell, lit.is_some())));
    match lit {
        Some((fill, edge)) => {
            canvas.fill_rect(cell, fill);
            canvas.fill_rect(Rect::new(cell.x, cell.y, cell.w, 1), edge);
        }
        None => {
            canvas.fill_rect(cell, DIM);
            let inside = Rect::new(cell.x + 1, cell.y + 1, cell.w - 2, cell.h - 2);
            if inside.w > 0 && inside.h > 0 {
                canvas.fill_rect(inside, master::DUSK);
            }
        }
    }
}

/// A hi-bit panel's frame on `rect` (spec section 7): the outer line
/// lit steel on top and left, shaded on bottom and right, a glass line
/// two pixels in. The shape of `widgets::draw_box`'s frame.
pub(crate) fn panel_frame(canvas: &mut Canvas, rect: Rect) {
    if retro8::on(canvas) {
        return retro8::screens::frame(canvas, rect);
    }
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    canvas.fill_rect(Rect::new(x, y, w, 1), cast_ramps::FRAME_LIT);
    canvas.fill_rect(Rect::new(x, y, 1, h), cast_ramps::FRAME_LIT);
    canvas.fill_rect(
        Rect::new(x + 1, y + h - 1, w - 1, 1),
        cast_ramps::FRAME_SHADE,
    );
    canvas.fill_rect(
        Rect::new(x + w - 1, y + 1, 1, h - 1),
        cast_ramps::FRAME_SHADE,
    );
    let inner = Rect::new(x + 2, y + 2, w - 4, h - 4);
    canvas.outline(inner, cast_ramps::FRAME_INNER, 1);
}

/// A hi-bit panel (the shape of `widgets::draw_box`): a smooth sky
/// fill (`scene_ramps::PANEL`, one line colour a fine row), the
/// [`panel_frame`], the title cut into the top edge; noted.
pub(crate) fn draw_box(canvas: &mut Canvas, rect: Rect, name: Option<&str>) {
    if retro8::on(canvas) {
        retro8::screens::panel(canvas, rect);
    } else {
        backdrop::smooth_rows(canvas, rect, &scene_ramps::PANEL, rect);
        panel_frame(canvas, rect);
    }
    if let Some(title) = name {
        let (width, height) = pixelfont::text_size(title, 1);
        let plate = Rect::new(rect.x + 5, rect.y - 3, width + 4, height);
        canvas.fill_rect(plate, master::BLACK);
        widgets::label(canvas, title, (rect.x + 7, rect.y - 3), WHITE, 1);
    }
    #[cfg(test)]
    log::with(|log| {
        log.boxes.push(rect);
        log.frames.push((rect, 1));
        let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
        log.frames.push((inner, 1));
    });
}

/// `text` at scale 2 cut into the top edge of the box at `rect` (on a
/// black plate over the frame), centred: the run's code on the pause
/// and game over boxes (round fourteen). The plate keeps clear of the
/// box's corners.
fn lintel(canvas: &mut Canvas, rect: Rect, text: &str, color: Rgb) {
    let plate = lintel_plate(rect, text);
    canvas.fill_rect(plate, master::BLACK);
    #[cfg(test)]
    log::with(|log| {
        log.boxes.push(plate);
        log.cuts.push(plate);
    });
    label(canvas, text, (plate.x + 3, plate.y), color, 2);
}

/// Where `lintel` puts `text`'s plate on the box at `rect`.
pub(crate) fn lintel_plate(rect: Rect, text: &str) -> Rect {
    let (w, h) = pixelfont::text_size(text, 2);
    // Mostly above the edge (its foot covers the frame's three rows),
    // so the box's first line keeps its room.
    Rect::new(rect.x + (rect.w - w - 6) / 2, rect.y - h + 3, w + 6, h)
}

/// The glyph rows (of 7) a graded value keeps white, from the top.
pub const VALUE_WHITE_ROWS: i32 = 4;

/// Grade white text at `scale` 2 or more drawn on `rect`: its lower
/// glyph rows turn `cast_ramps::VALUE_FOOT`, a metal value as the era's
/// HUDs drew them. Only white pixels change, so nothing under the text
/// does.
fn graded(canvas: &mut Canvas, rect: Rect, color: Rgb, scale: i32) {
    if color != WHITE || scale < 2 {
        return;
    }
    let k = canvas.scale();
    let foot = if retro8::on(canvas) {
        crate::palette::retro8::screens::VALUE_FOOT
    } else {
        cast_ramps::VALUE_FOOT
    };
    let top = (rect.y + VALUE_WHITE_ROWS * scale) * k;
    let bottom = (rect.y + rect.h) * k;
    for y in top..bottom {
        let mut x = rect.x * k;
        while x < (rect.x + rect.w) * k {
            // Runs of white, one fill each.
            let start = x;
            while x < (rect.x + rect.w) * k && canvas.get_fine(x, y) == Some(WHITE) {
                x += 1;
            }
            if x > start {
                canvas.fill_fine(Rect::new(start, y, x - start, 1), foot);
            } else {
                x += 1;
            }
        }
    }
}

/// Text from its top left (`widgets::label`), noted.
fn label(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    size: impl Into<Size>,
) -> Rect {
    let size = size.into();
    let rect = widgets::label(canvas, text, at, color, size.scale());
    graded(canvas, rect, color, size.scale());
    said(text, size, color, false, rect);
    rect
}

/// Text from its top right (`widgets::label_right`), noted.
fn label_right(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    size: impl Into<Size>,
) -> Rect {
    let size = size.into();
    let rect = widgets::label_right(canvas, text, at, color, size.scale());
    graded(canvas, rect, color, size.scale());
    said(text, size, color, false, rect);
    rect
}

/// Text centred on `at` (`widgets::centered`), noted.
fn centered(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    size: impl Into<Size>,
) -> Rect {
    let size = size.into();
    let rect = widgets::centered(canvas, text, at, color, size.scale());
    graded(canvas, rect, color, size.scale());
    said(text, size, color, false, rect);
    rect
}

/// Text with a shadow centred on `at` (`widgets::title`), noted.
fn title(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    size: impl Into<Size>,
) -> Rect {
    let size = size.into();
    let rect = if retro8::on(canvas) {
        retro8::screens::title(canvas, text, at, color, size.scale())
    } else {
        // The hi-bit look keeps its unquantised 70 % shade (ramp colours,
        // not master ones), as `widgets::title` drew it before the kit.
        let shadow = widgets::shade(color, -0.7);
        canvas.text(text, at, color, size.scale(), Some(shadow), true)
    };
    said(text, size, color, false, rect);
    rect
}

/// Text outlined in `outline` centred on `at`, clipped to `area`
/// (`pixel::outlined`), noted.
fn outlined(
    canvas: &mut Canvas,
    text: &str,
    at: (i32, i32),
    color: Rgb,
    outline: Rgb,
    size: impl Into<Size>,
    area: Rect,
) -> Rect {
    let size = size.into();
    let rect = sandbox_ui::pixel::outlined(canvas, text, at, color, outline, size.scale(), area);
    said(text, size, color, true, rect);
    rect
}

/// A pop-up word's centre `(x, y)` moved in from the field's side walls
/// so the whole word and its 1 px outline stay on `area`: a wipe or a
/// QUICK kill by the wall reads whole instead of as `WI` (round fourteen
/// critique, item 3).
pub(crate) fn inside_walls(
    text: &str,
    size: impl Into<Size>,
    (x, y): (i32, i32),
    area: Rect,
) -> (i32, i32) {
    let (w, _) = pixelfont::text_size(text, size.into().scale());
    let left = area.x + 1 + w / 2;
    let right = area.x + area.w - 1 - (w - w / 2);
    (x.clamp(left, right.max(left)), y)
}

/// The rect `text` covers at `size` centred on `at`, as `outlined`
/// draws it (its 1 px outline is outside the rect).
pub(crate) fn word_rect(text: &str, size: impl Into<Size>, at: (i32, i32)) -> Rect {
    let (w, h) = pixelfont::text_size(text, size.into().scale());
    Rect::new(at.0 - w / 2, at.1 - h / 2, w, h)
}

/// The smallest rect holding `a` and `b`.
fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let right = (a.x + a.w).max(b.x + b.w);
    let bottom = (a.y + a.h).max(b.y + b.h);
    Rect::new(x, y, right - x, bottom - y)
}

/// Outlined words stand at least this far apart (their 1 px outlines
/// never touch).
pub const POP_GAP: i32 = 2;

/// How far to move the pop-up `rect` up or down (canvas px) so it is
/// [`POP_GAP`] clear of every rect `taken`, staying on `area`: up past
/// what it meets (away from the ship), else down; where neither fits,
/// it stays.
pub(crate) fn clear_of(rect: Rect, taken: &[Rect], area: Rect) -> i32 {
    let meets = |dy: i32| {
        let r = Rect::new(rect.x, rect.y + dy, rect.w, rect.h);
        taken.iter().copied().find(|t| {
            r.x < t.x + t.w + POP_GAP
                && t.x < r.x + r.w + POP_GAP
                && r.y < t.y + t.h + POP_GAP
                && t.y < r.y + r.h + POP_GAP
        })
    };
    let fits = |dy: i32| rect.y + dy >= area.y && rect.y + rect.h + dy <= area.y + area.h;
    for up in [true, false] {
        let mut dy = 0;
        for _ in 0..=taken.len() {
            let Some(t) = meets(dy) else {
                if fits(dy) {
                    return dy;
                }
                break;
            };
            dy = if up {
                t.y - POP_GAP - rect.h - rect.y
            } else {
                t.y + t.h + POP_GAP - rect.y
            };
        }
    }
    0
}

/// The logo's sheen sweeps across it once every this many steps (4 s)...
pub const SHEEN_EVERY: u64 = 240;
/// ...taking this many (two thirds of a second), this wide in fine
/// pixels, leaning a fine pixel right for every two down.
pub const SHEEN_STEPS: u64 = 40;
const SHEEN_WIDE: i32 = 6;

/// The SKYFIRE logo at `(cx, top)` and `scale` (`pixel::logo` in its
/// gold grade), with an additive sheen sweeping across its letters once
/// every `SHEEN_EVERY` steps, unless `calm`.
pub(crate) fn draw_logo(
    canvas: &mut Canvas,
    (cx, top): (i32, i32),
    scale: i32,
    steps: u64,
    calm: bool,
    area: Rect,
) -> Rect {
    if retro8::on(canvas) {
        return retro8::screens::draw_logo(canvas, (cx, top), scale, steps, calm, area);
    }
    let text = "SKYFIRE";
    let rect = logo(canvas, text, (cx, top), scale, &palette::LOGO, area);
    let age = steps % SHEEN_EVERY;
    if calm || age >= SHEEN_STEPS {
        return rect;
    }
    let k = canvas.scale();
    let (x0, y0) = (rect.x * k, rect.y * k);
    let span = rect.w * k + rect.h * k / 2 + 2 * SHEEN_WIDE;
    let lead = x0 - SHEEN_WIDE + span * age as i32 / SHEEN_STEPS as i32;
    for glyph in pixelfont::pixel_rects(text, scale) {
        let fine = Rect::new(x0 + glyph.x * k, y0 + glyph.y * k, glyph.w * k, glyph.h * k);
        for y in fine.y..fine.y + fine.h {
            let left = lead - (y - y0) / 2;
            let from = left.max(fine.x);
            let to = (left + SHEEN_WIDE).min(fine.x + fine.w);
            if to > from {
                let row = Rect::new(from, y, to - from, 1);
                sandbox_ui::pixel::paint::add(
                    canvas,
                    row,
                    Level::Half,
                    palette::LOGO.rows[0],
                    area,
                );
            }
        }
    }
    rect
}

/// The explosions of a falling boss: offset from its centre, start step,
/// and whether it is a big one.
const WRECK_BLASTS: [(i32, i32, u64, bool); 9] = [
    (-20, -6, 0, false),
    (14, 4, 8, false),
    (-6, 8, 16, false),
    (24, -8, 24, false),
    (-26, 6, 32, false),
    (4, -10, 40, false),
    (18, 10, 50, false),
    (-12, 0, 60, true),
    (0, 0, 72, true),
];
/// Item icons are laid out this far apart in the CARGO box, the build
/// list and the row at the foot of an upright field.
pub(super) const ICON_PITCH: i32 = 16;
/// The upright field's foot shows this many of the latest items.
pub(super) const STRIP_ITEMS: usize = 6;
/// A late lap's free shield pips start here on the field's foot, this
/// far apart (`SHIELD_SUPPLY` of them end before the upright field's
/// SOUND OFF label, the item strip shifted after them).
pub(super) const RATION_X: i32 = 59;
/// The gun held shows at the field's foot from here: its pod's icon,
/// then a level pip each from `GUN_PIP_X`, 7 px apart (before the
/// shield icon at 50).
pub(super) const GUN_ICON_X: i32 = 4;
pub(super) const GUN_PIP_X: i32 = 20;
pub(super) const RATION_PITCH: i32 = 4;
/// The pause box's PAUSED, NEXT SHIP and GUN lines take this much of
/// its top, above the MUSIC chip; TAP TO GO ON stands in this gap
/// between the chips, which keeps END RUN below the field's middle (a
/// tap there to go on never arms it).
pub(crate) const PAUSE_LINES: i32 = 88;
pub(crate) const PAUSE_GAP: i32 = 24;
/// The pause screen lists at most this many items, newest first, this
/// far apart: as many as fit on the field under the pause box, sideways
/// (the CARGO box beside the field shows the rest), and upright, where
/// they end 12 px above the item row at the field's foot (which shows
/// the latest six).
const BUILD_ROWS: usize = 3;
const BUILD_ROWS_UPRIGHT: usize = 2;
/// A row: the name at scale 2, what it does at scale 1 under it.
const BUILD_PITCH: i32 = 26;
const BUILD_LINE: i32 = 16;

/// The pause list's shared synergy row holds this many cells (two lines
/// of two): every synergy a ship can hold at once (one gun's and the
/// three item pairs).
pub(crate) const SYNERGY_CELLS: usize = 4;
/// A cell's line in that row is this tall: a 12 px sigil and a gap.
pub(crate) const SYNERGY_LINE: i32 = 13;

/// The `i`th cell of the pause list's shared synergy row in the list
/// box `rect`: its sigil's rect and where its scale 1 name starts (the
/// newest top left, then across, then down).
pub(crate) fn synergy_cell(rect: Rect, i: usize) -> (Rect, (i32, i32)) {
    let column = (rect.w - 20) / 2;
    let x = rect.x + 10 + (i % 2) as i32 * column;
    let y = rect.y + 10 + (i / 2) as i32 * SYNERGY_LINE;
    let mark = synergy::SYNERGY_MARK;
    (Rect::new(x, y, mark, mark), (x + mark + 3, y + 3))
}

/// How many items the pause screen lists on `layout`.
pub(crate) fn build_rows(layout: &Layout) -> usize {
    if layout.cargo.is_some() {
        BUILD_ROWS
    } else {
        BUILD_ROWS_UPRIGHT
    }
}

/// The top of the item row at an upright field's foot.
pub(crate) fn item_strip_y(area: Rect) -> i32 {
    area.y + area.h - 14
}
/// Banners show this far down the field, or higher while the route cards
/// are up.
const BANNER_Y: i32 = 96;
const ROUTE_BANNER_Y: i32 = 26;
/// A banner's title line is centred this far down its band, its second
/// line this far.
const TITLE_LINE: i32 = 13;
const SECOND_LINE: i32 = 32;

/// A tally row's size inside `width`: big when its name and value fit
/// with a space between them, or 8 px for a medal row (its gold name
/// and white MEDAL also part by colour).
pub(crate) fn tally_row_size(name: &str, value: &str, width: i32) -> Size {
    let gap = if value == TALLY_MEDAL { 8 } else { 12 };
    let wide = |text: &str| pixelfont::text_size(text, 2).0;
    if wide(name) + gap + wide(value) <= width {
        Size::Scale(2)
    } else {
        Size::Small(Small::Overflow)
    }
}

/// A banner's hi-bit plate on `band`, framed to stand off any deck
/// (round ten, section 5.2, in the spec's section 7 look): a 1 px black
/// keyline above it with a one-fine-pixel additive glow of its rim over
/// that, its light rim 2 px, a mid line, a two-step body (hazard stripes
/// crawling `offset` px for a warning), and a 2 px rim line above its
/// 2 px black foot.
pub(crate) fn framed_plate(
    canvas: &mut Canvas,
    band: Rect,
    plate: &cast_ramps::Plate,
    offset: i32,
    area: Rect,
) {
    if retro8::on(canvas) {
        return retro8::screens::framed_plate(canvas, band, plate, offset, area);
    }
    backdrop::smooth_rows(canvas, band, &plate.body, area);
    if let Some(color) = plate.stripes {
        banner::hazard(canvas, band, color, offset, area);
    }
    let row = |y: i32| Rect::new(band.x, y, band.w, 1);
    fill(canvas, row(band.y), area, plate.rim);
    fill(canvas, row(band.y + 1), area, plate.rim);
    fill(canvas, row(band.y + 2), area, plate.mid);
    fill(canvas, row(band.y - 1), area, master::BLACK);
    let k = canvas.scale();
    let glow = Rect::new(band.x * k, (band.y - 1) * k - 1, band.w * k, 1);
    sandbox_ui::pixel::paint::add(canvas, glow, Level::Quarter, plate.rim, area);
    let foot = Rect::new(band.x, band.y + band.h - 4, band.w, 2);
    fill(canvas, foot, area, plate.rim);
    let black = Rect::new(band.x, band.y + band.h - 2, band.w, 2);
    fill(canvas, black, area, master::BLACK);
}

/// The item (or service) a banner names, if any.
fn banner_item(text: &str) -> Option<Item> {
    Item::ALL
        .into_iter()
        .chain(Item::SERVICES)
        .find(|i| i.info().name == text)
}
/// `SHIELD GONE` is centred this far down the field: just above its
/// foot's icon row, out of the band the ship flies in (bar its lowest
/// 24 px) and away from the gold pods and enemies there.
const SHIELD_GONE_Y: i32 = 296;
/// A burning gauge turns scarlet for this many steps, then its tier's
/// colour for as many.
pub const GAUGE_BURN_STEPS: u64 = 4;
/// A chain gauge held in a CADET lull (`Field::gauge_holding`) is drawn
/// in this calm, pale colour, steady, on the field's foot and in the
/// CHAIN box: waiting up high keeps the chain.
pub const GAUGE_HOLD: Rgb = master::MINT;
/// As a run starts, the launch rail (its deck and hazard edge, as on
/// the hangar) falls away under the ship's start for this many steps
/// (0.3 s), falling faster as it goes (age squared over `RAIL_FALL` px,
/// 24 px by its last step, to the field's foot): the fighter leaves the
/// rail because the rail leaves. Control is the pilot's from the first
/// step.
pub const RAIL_STEPS: u64 = 18;
pub const RAIL_FALL: u64 = 12;
/// The rail's deck under the ship's start (field px from its centre:
/// width, height, top below the ship's centre); its hazard edge under
/// that, wider.
pub const RAIL_DECK: (i32, i32, i32) = (48, 4, 12);
pub const RAIL_EDGE: (i32, i32) = (64, 4);

/// Whether `enemy` shows the hot core on lap `lap`: it fires revenge as
/// it dies. Lap 1's spite fliers, then from `REVENGE_ZONE` every flier
/// that `avenges` (round twelve, D3 B); the core rule is
/// `Field::revenge`'s gate, whose other limits (the cap, the distance)
/// are of the moment, not of the enemy.
pub(crate) fn fires_back(lap: u32, enemy: &Enemy) -> bool {
    enemy.spite || (lap >= skyfire_core::REVENGE_ZONE && enemy.avenges())
}

/// Whether the core is hot: a kill of `enemy` from here would draw
/// revenge, as the core rules it (`Field::fires_back_now`: outside the
/// revenge distance less `DEFUSE_MARGIN`, from `SHIP_START` while the
/// ship is away). Silver otherwise (round thirteen, D3 C).
pub(crate) fn core_hot(field: &skyfire_core::Field, enemy: &Enemy) -> bool {
    field.fires_back_now(enemy)
}

/// The hot core is this many px square, inside a 1 px BLACK keyline so
/// it reads on both beats on any flier's body (round thirteen, F2).
pub const SPITE_CORE: i32 = 4;
/// The tally box's top on the field, and its line pitch.
const TALLY_Y: i32 = 126;
const TALLY_PITCH: i32 = 18;
/// The tally box stands this far under a banner's plate.
pub const TALLY_UNDER: i32 = 4;

/// Whether `a` and `b` share a pixel.
fn overlaps_rect(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// The parts of the field `area` above and below `board` (all of it
/// with no board): pods drawn in each pass behind the board.
fn clear_of_board(area: Rect, board: Option<Rect>) -> Vec<Rect> {
    let Some(b) = board else {
        return vec![area];
    };
    let bottom = area.y + area.h;
    [
        Rect::new(area.x, area.y, area.w, b.y - area.y),
        Rect::new(area.x, b.y + b.h, area.w, bottom - (b.y + b.h)),
    ]
    .into_iter()
    .filter(|r| r.h > 0)
    .collect()
}
/// A medal won at a clear is a row of the tally (decision 2 A): its
/// name in gold, this in white; at most `TALLY_MEDALS` rows (the box
/// then ends at field y 298, above the upright field's item row).
pub(crate) const TALLY_MEDAL: &str = "MEDAL";
pub(crate) const TALLY_MEDALS: usize = 4;
/// The DANGER meter's cells towards the next level.
const DANGER_CELLS: i32 = 5;

/// The colour of danger level `d` (as shown, late levels included):
/// green, gold from 4, scarlet from 7, magenta past the table's 10.
pub(crate) fn danger_color(d: u32) -> Rgb {
    match d {
        0..=3 => master::GREEN,
        4..=6 => master::GOLD,
        7..=DANGER_MAX => master::SCARLET,
        _ => master::MAGENTA,
    }
}

/// The field's chain gauge is this many px tall (the field's bottom
/// rows, under the ship's lowest reach).
const FIELD_GAUGE_H: i32 = 2;
/// The shield's ring (drawn at radii 12 and 13) shatters from here.
const SHATTER_RING: i32 = 12;
/// A callout starts this far above the ship's centre.
const CALLOUT_ABOVE: i32 = 20;
/// LEAVE stands this far beside the exit beacon's middle when the ship
/// is above it: past the beacon's 8 px, a 4 px gap and half the word.
const LEAVE_BESIDE: i32 = 41;
/// The drag hint's first line this far above the ship's middle.
const DRAG_HINT_ABOVE: i32 = 44;

/// The game over screen lists this many medals, then how many more.
const SUMMARY_MEDALS: usize = 1;
/// The game over box's height (the same on both pages, so the chip and
/// the call to fly again stay put), and its lines' pitch at scale 2.
const SUMMARY_H: i32 = 250;
const SUMMARY_PITCH: i32 = 20;
/// The mode chip on the game over screen (width, height): as tall as
/// the title's, so with its slop it is 48 px, 48.6 CSS px sideways even
/// with the browser's bars showing (844 x 340).
const SUMMARY_CHIP: (i32, i32) = (132, 32);
/// From the game over box's top: the mode chip's top (its moat ends at
/// 220), the centre of `TAP TO FLY AGAIN` (rows 225 to 238, wholly
/// below the moat, so a tap on the words flies) and the page pips.
const SUMMARY_CHIP_Y: i32 = 168;
const SUMMARY_CALL_Y: i32 = 232;
const SUMMARY_PIPS_Y: i32 = 243;
/// The game over screen turns its page every this many steps (4 s): the
/// run, then the medals and the next ship.
pub const SUMMARY_PAGE_STEPS: u64 = 240;
/// A game over page holds at most this many lines (the big ones count).
pub const SUMMARY_LINES: usize = 7;
/// The longest line on a page: 18 characters at scale 2 fill the box.
pub const SUMMARY_CHARS: usize = 18;
/// The game over's head after a BANK: the run ended as a clear.
pub const BANKED_HEAD: &str = "BANKED";
/// The game over's line after a loss past gate 1: the bank bonus it
/// could have had is gone (the score stays).
pub const DIVE_LOST: &str = "NO BANK BONUS";
/// A run whose best chain stayed under this gets the chain tip.
pub const CHAIN_TIP: u32 = 8;

/// The chain's multiplier in its tier's colour: dim at x1, green x2,
/// gold x3, and the top tier (x5) flashing white and red.
pub fn tier_color(mul: u32, steps: u64) -> Rgb {
    match mul {
        0 | 1 => DIM,
        2 => master::GREEN,
        3 => GOLD,
        _ if (steps / TOP_TIER_FLASH).is_multiple_of(2) => WHITE,
        _ => master::SCARLET,
    }
}

/// A kill's points pop up when worth at least this (or when chained or
/// quick), rising this many px.
const POINTS_SHOWN: u64 = 200;
const POINTS_RISE: u32 = 8;

/// An item's letter and its colour.
#[cfg(test)]
pub fn item_look(item: Pickup) -> (&'static str, Rgb) {
    let letter = match item {
        Pickup::Gun(Family::Fan) => "F",
        Pickup::Gun(Family::Ray) => "R",
        Pickup::Gun(Family::Hound) => "H",
        Pickup::Shield => "S",
        Pickup::Bomb => "B",
        Pickup::Scrap => "",
    };
    (letter, cast_ramps::pod_body(item))
}

/// An item's two frames (the rim glints, scrap's glint moves) and inks:
/// a pod without its letter ([`draw_pod`]).
pub fn item_art(item: Pickup) -> (Frames, Inks) {
    let art = match item {
        Pickup::Gun(_) => frames(&hibit_cast::GUN_POD),
        Pickup::Shield | Pickup::Bomb => frames(&hibit_cast::ITEM_POD),
        Pickup::Scrap => frames(&hibit_cast::SCRAP),
    };
    (art, cast_ramps::pod(item))
}

/// A pod's letter in `POD_LETTERS` (scrap has none).
pub(crate) fn pod_letter(item: Pickup) -> Option<usize> {
    match item {
        Pickup::Gun(family) => Some(family_index(family)),
        Pickup::Shield => Some(hibit_cast::LETTER_S),
        Pickup::Bomb => Some(hibit_cast::LETTER_B),
        Pickup::Scrap => None,
    }
}

/// An item centred on `(cx, cy)` (field pixels), on its `pulse` frame,
/// keyed: a pod (a gun's diamond, the S and B capsules) with its 5 x 7
/// letter dark on its light face, or scrap. `scale` draws it bigger
/// (the hangar's wall).
pub(crate) fn draw_pod_at(
    canvas: &mut Canvas,
    item: Pickup,
    pulse: usize,
    (cx, cy): (i32, i32),
    scale: i32,
    area: Rect,
) {
    if retro8::on(canvas) {
        return retro8::cast::draw_pod(canvas, item, pulse, (cx, cy), scale, area);
    }
    let (frames, inks) = item_art(item);
    let look = Look::scaled(scale);
    let k = canvas.scale();
    let pod = frames[pulse];
    let at = pod.centred_at((cx * k, cy * k), look);
    pod.draw_keyed(canvas, at, &inks, look, palette::KEYLINE, area);
    let Some(index) = pod_letter(item) else {
        return;
    };
    let letter = RampSprite::new(&hibit_cast::POD_LETTERS[index]);
    let (lx, ly) = hibit_cast::LETTER_AT;
    let at = (at.0 + lx * scale, at.1 + ly * scale);
    letter.draw(canvas, at, &inks, look, area);
}

/// An item centred on `(cx, cy)`, on its `pulse` frame ([`draw_pod_at`]).
pub(crate) fn draw_pod(
    canvas: &mut Canvas,
    item: Pickup,
    pulse: usize,
    at: (i32, i32),
    area: Rect,
) {
    draw_pod_at(canvas, item, pulse, at, 1, area);
}

/// A gun pod of `family` centred on `(cx, cy)`, on its `pulse` frame.
pub(crate) fn draw_gun_pod(
    canvas: &mut Canvas,
    family: Family,
    pulse: usize,
    at: (i32, i32),
    area: Rect,
) {
    draw_pod(canvas, Pickup::Gun(family), pulse, at, area);
}

/// A family's place in `Family::ALL` (its letter's in `GUN_LETTERS`).
pub(crate) fn family_index(family: Family) -> usize {
    Family::ALL.iter().position(|&f| f == family).unwrap_or(0)
}

/// An item's icon (hi-bit, 24 x 24 fine) and its inks.
pub fn item_icon(item: Item) -> (&'static [&'static str; 24], Inks) {
    let art = match item {
        Item::FusionCell => &hibit_cast::ICON_FUSION,
        Item::CoolantLoop => &hibit_cast::ICON_COOLANT,
        Item::HeavySlugs => &hibit_cast::ICON_HEAVY,
        Item::NeedleRounds => &hibit_cast::ICON_NEEDLE,
        Item::ShatterShells => &hibit_cast::ICON_SHATTER,
        Item::SeekerChip => &hibit_cast::ICON_SEEKER,
        Item::PulseWave => &hibit_cast::ICON_PULSE,
        Item::Dilator => &hibit_cast::ICON_DILATOR,
        Item::Lance => &hibit_cast::ICON_LANCE,
        Item::Decoy => &hibit_cast::ICON_DECOY,
        Item::MissileRack => &hibit_cast::ICON_MISSILE,
        Item::RailCoil => &hibit_cast::ICON_RAIL,
        Item::DeflectorRim => &hibit_cast::ICON_DEFLECTOR,
        Item::WingPods => &hibit_cast::ICON_WING,
        Item::EscortDrone => &hibit_cast::ICON_DRONE,
        Item::Afterburner => &hibit_cast::ICON_AFTERBURNER,
        Item::MicroHull => &hibit_cast::ICON_MICRO,
        Item::ArcEmitter => &hibit_cast::ICON_ARC,
        Item::ThermiteTips => &hibit_cast::ICON_THERMITE,
        Item::ReactivePlating => &hibit_cast::ICON_PLATING,
        Item::Overclock => &hibit_cast::ICON_OVERCLOCK,
        Item::PhaseShunt => &hibit_cast::ICON_PHASE,
        Item::SalvageRig => &hibit_cast::ICON_SALVAGE,
        Item::WreckScanner => &hibit_cast::ICON_SCANNER,
        Item::SpareParts => &hibit_cast::ICON_SPARE,
        Item::ScrapMagnet => &hibit_cast::ICON_MAGNET,
        Item::GlassReactor => &hibit_cast::ICON_GLASS,
        Item::HotCore => &hibit_cast::ICON_HOT_CORE,
        Item::BlackMarket => &hibit_cast::ICON_MARKET,
        Item::ShieldRefit => &hibit_cast::ICON_REFIT,
        Item::BombRefill => &hibit_cast::ICON_REFILL,
    };
    (art, cast_ramps::icon(item))
}

/// A route node's icon.
pub fn node_icon(node: Node) -> &'static [&'static str] {
    match node {
        Node::Normal => &NODE_PATROL,
        Node::Hard => &NODE_HARD,
        Node::Nest => &NODE_NEST,
        Node::Treasure => &NODE_TREASURE,
        Node::Shop => &NODE_SHOP,
        Node::Derelict => &NODE_DERELICT,
        Node::Repair => &NODE_REPAIR,
        Node::Beacon => crate::sprites::hibit_marks::beacon_rows(),
        Node::Boss => &NODE_FINAL,
    }
}

/// The line under a route card's name: what the sector holds.
pub fn node_hint(node: Node) -> &'static str {
    match node {
        Node::Normal => "A FIGHT",
        Node::Hard => "HARDER",
        Node::Nest => "RARE POD",
        Node::Treasure => "FREE POD",
        Node::Shop => "BUY",
        Node::Derelict => "CURSED",
        Node::Repair => "FIX UP",
        Node::Beacon => map::BEACON_HINT,
        Node::Boss => "THE BOSS",
    }
}

/// Draw a HUD icon (hi-bit, 14 x 14 fine) with its top-left at `at`
/// (logical pixels).
fn draw_hud_icon(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), inks: &Inks, area: Rect) {
    if retro8::on(canvas) {
        retro8::twin_at(canvas, rows, (x, y), (1, retro8::Paint::Plain), area);
        return;
    }
    let k = canvas.scale();
    RampSprite::new(rows).draw(canvas, (x * k, y * k), inks, Look::PLAIN, area);
}

/// Draw an item's icon with its top-left at `at` (field pixels).
fn draw_icon(canvas: &mut Canvas, item: Item, (x, y): (i32, i32), area: Rect) {
    let (rows, inks) = item_icon(item);
    if retro8::on(canvas) {
        retro8::twin_at(canvas, rows, (x, y), (1, retro8::Paint::Plain), area);
        return;
    }
    let k = canvas.scale();
    RampSprite::new(rows).draw(canvas, (x * k, y * k), &inks, Look::PLAIN, area);
}

/// A 1 px gold rim round the 12 x 12 item icon at `at`: a pickup's
/// pulse.
fn pulse_rim(canvas: &mut Canvas, (x, y): (i32, i32), area: Rect) {
    for side in [
        Rect::new(x - 1, y - 1, 14, 1),
        Rect::new(x - 1, y + 12, 14, 1),
        Rect::new(x - 1, y, 1, 12),
        Rect::new(x + 12, y, 1, 12),
    ] {
        fill(canvas, side, area, master::GOLD);
    }
}

/// Draw hi-bit art centred on `at` (field pixels), keyed.
fn centred_cast(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), inks: &Inks, area: Rect) {
    if retro8::on(canvas) {
        retro8::twin_centred(canvas, rows, (x, y), (1, retro8::Paint::Keyed), area);
        return;
    }
    let art = RampSprite::new(rows);
    let k = canvas.scale();
    let at = art.centred_at((x * k, y * k), Look::PLAIN);
    art.draw_keyed(canvas, at, inks, Look::PLAIN, palette::KEYLINE, area);
}

/// A hi-bit sprite's two frames.
type Frames = [RampSprite<'static>; 2];

/// Two `const` frames of ramp art as sprites.
fn frames<const H: usize>(art: &'static [[&'static str; H]; 2]) -> Frames {
    [RampSprite::new(&art[0]), RampSprite::new(&art[1])]
}

/// The silhouette of `art` (drawn at `at`, fine) in `color`, grown by
/// `reach` fine pixels each way (a diamond): an elite's rim, drawn
/// before its keyline.
fn grown(
    canvas: &mut Canvas,
    art: &impl RampArt,
    (x, y): (i32, i32),
    color: Rgb,
    reach: i32,
    area: Rect,
) {
    // `keyline` reaches one pixel; shifting it reaches the rest.
    for dy in -(reach - 1)..=(reach - 1) {
        let left = reach - 1 - dy.abs();
        for dx in -left..=left {
            art.keyline(canvas, (x + dx, y + dy), color, Look::PLAIN, area);
        }
    }
}

/// A plated heavy's rim: the lowest two fine pixels of each column of
/// `art` drawn at `at` (the side the shots hit), in
/// `cast_ramps::PLATE_RIM`, inside its keyline.
fn plate_rim(canvas: &mut Canvas, art: &impl RampArt, (x, y): (i32, i32), area: Rect) {
    for (column, row) in underside(art) {
        let rect = Rect::new(x + column, y + row - 1, 1, 2);
        sandbox_ui::pixel::fine::fill(canvas, rect, area, cast_ramps::PLATE_RIM);
    }
}

/// The lowest opaque symbol of each column of `art`: (column, row).
pub(crate) fn underside(art: &impl RampArt) -> Vec<(i32, i32)> {
    let (width, height) = art.size();
    (0..width)
        .filter_map(|column| {
            let row = (0..height)
                .rev()
                .find(|&r| art.row(r as usize)[column as usize] != b'.')?;
            Some((column, row))
        })
        .collect()
}

#[cfg(test)]
pub use boss::mk2_part;

/// A second-form part opens this many steps before the boss's third
/// attack's first volley, and stays open while it runs: a telegraph.
pub const MK2_POSE_STEPS: u32 = 30;

/// Whether `boss`'s second-form part is open now.
pub fn mk2_open(boss: &Boss) -> bool {
    let attacks = boss.kind.attacks(boss.zone);
    attacks.len() > 2
        && boss
            .steps_to(attacks[2])
            .is_some_and(|s| s <= MK2_POSE_STEPS)
}

/// A boss's hull by kind: its art, its parts' sockets and where its
/// plates crack (`boss::hull`).
#[cfg(test)]
pub fn boss_art(kind: skyfire_core::BossKind) -> boss::Hull {
    boss::hull(kind)
}

/// How long a blast lasts: big ones (gunships, bosses, the ship) twice
/// as long, as in the rules.
fn blast_steps(big: bool) -> u32 {
    if big { 2 * POP_STEPS } else { POP_STEPS }
}

/// Whether field point `(x, y)` is on `rect` or within 4 px of it: a
/// plated hit's spark lands on the enemy's edge.
fn near(rect: skyfire_core::FRect, (x, y): (f32, f32)) -> bool {
    let m = 4.0;
    x >= rect.x - m && x <= rect.x + rect.w + m && y >= rect.y - m && y <= rect.y + rect.h + m
}

/// An explosion `age` steps old centred on `at` (fine px): big ones
/// twice the size, `seed` setting its sparks and smoke (`fx::explode`).
fn blast(canvas: &mut Canvas, at: (i32, i32), age: u32, big: bool, seed: i64, area: Rect) {
    let blast = fx::Explosion {
        centre: at,
        age,
        steps: blast_steps(big),
        size: if big { 2 } else { 1 },
        seed,
    };
    fx::explode(canvas, blast, area);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        self.draw_staged(canvas, layout, self.field.surge());
    }

    /// [`Game::draw`] with `surge` as the surge now: the field's own in
    /// play, one set by hand for a staged screenshot (the field keeps
    /// its surge private), so each layer draws once.
    pub(crate) fn draw_staged(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        surge: Option<skyfire_core::Surge>,
    ) {
        canvas.set_scale(self.look_now().render_scale());
        canvas.fill(master::BLACK);
        if self.phase == Phase::Ready {
            // The hangar owns the whole canvas.
            return self.draw_hangar(canvas, layout);
        }
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        // The corner logo in play: the title has the field's big one.
        if let Some((x, y)) = layout.title_pos
            && self.phase != Phase::Ready
        {
            draw_logo(
                canvas,
                (x, y - 11),
                3,
                self.steps,
                self.reduced_motion,
                whole,
            );
        }
        for &(name, rect) in &layout.stat_boxes {
            if name == "CHAIN" {
                self.draw_chain(canvas, rect);
                continue;
            }
            if name == "DANGER" {
                self.draw_danger(canvas, rect);
                continue;
            }
            if name == DEPTH_BOX {
                self.draw_depth_box(canvas, rect);
                continue;
            }
            let seeded = self.seeded_run();
            // A seeded run keeps no best: its BEST box shows the code,
            // and upright (no BEST box) the SCORE box says SEEDED.
            let title = match name {
                "BEST" | "SCORE" if seeded && Self::seeded_box(layout) == name => SEEDED_LINE,
                _ => name,
            };
            draw_box(canvas, rect, Some(title));
            let depth_box = layout.stat_boxes.iter().any(|&(n, _)| n == DEPTH_BOX);
            if name == "SCORE" && !depth_box {
                self.draw_depth(canvas, rect, title);
            }
            if name == "SCORE" {
                self.draw_assist_mark(canvas, rect, true, whole);
            }
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score.to_string(),
                "BEST" if seeded => self.run_code().spaced(),
                "BEST" => self.best.to_string(),
                "ZONE" => {
                    self.draw_legs(canvas, rect);
                    self.draw_zone_champion(canvas, rect, title, whole);
                    let value = self.sector_label();
                    let scale = fit(&value, rect.w - 8, Small::Overflow);
                    centered(canvas, &value, (x, y - 1), WHITE, scale);
                    continue;
                }
                "SCRAP" => self.field.scrap.to_string(),
                _ => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            // A score too wide for a narrow box drops to the small font;
            // past the best it turns gold.
            let scale = fit(&value, rect.w - 8, Small::Overflow);
            let passed = self.new_best && self.old_best > 0;
            let color = if passed && matches!(name, "SCORE" | "BEST") {
                GOLD
            } else {
                WHITE
            };
            centered(canvas, &value, (x, y + 2), color, scale);
            if name == "SCRAP" {
                self.draw_salvage(canvas, rect);
            }
        }
        match layout.cargo {
            Some(rect) if self.phase != Phase::Ready => self.draw_cargo(canvas, rect),
            _ => {
                let (x, y) = layout.help_pos;
                for (i, line) in layout.help.iter().enumerate() {
                    label(canvas, line, (x, y + i as i32 * 14), DIM, Small::KeyHelp);
                }
                if self.fullscreen && !layout.help.is_empty() {
                    let y = y + layout.help.len() as i32 * 14;
                    label(canvas, FULL_KEY_LINE, (x, y), DIM, Small::KeyHelp);
                }
            }
        }
        let plates = self.over_plates(layout).is_some();
        for button in &layout.buttons {
            if plates && matches!(button.action, "active" | "bomb") {
                continue;
            }
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                panel_frame(canvas, button.rect);
            } else {
                self.draw_button(canvas, button);
            }
        }
        self.draw_field(canvas, layout, surge);
        self.draw_over_plates(canvas, layout);
        self.draw_message(canvas, layout);
        if self.full_shown() {
            let rect = layout.full;
            draw_box(canvas, rect, None);
            centered(canvas, "FULL", center(rect), WHITE, 2);
        }
    }

    /// SALVAGE (round fourteen) in the SCRAP box, once an item gives
    /// any: a pip a point of `SALVAGE_MAX` under the number, lit gold.
    fn draw_salvage(&self, canvas: &mut Canvas, rect: Rect) {
        let salvage = self.field.stats.salvage;
        if salvage == 0 {
            return;
        }
        let max = skyfire_core::items::SALVAGE_MAX as i32;
        let width = max * 7 - 2;
        let (x, _) = center(rect);
        for i in 0..max {
            let pip = Rect::new(x - width / 2 + i * 7, rect.y + rect.h - 10, 5, 5);
            let lit = (i as u32) < salvage;
            draw_cell(canvas, pip, lit.then_some((master::GOLD, master::CREAM)));
        }
    }

    /// The CARGO box: every item held, in the order taken, then the
    /// synergies they make, a sigil each, on the row after.
    fn draw_cargo(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("CARGO"));
        if self.field.items.is_empty() {
            let (x, y) = center(rect);
            centered(canvas, "EMPTY", (x, y), DIM, Small::Cargo);
            return;
        }
        let columns = ((rect.w - 12) / ICON_PITCH) as usize;
        for (i, &item) in self.field.items.iter().enumerate() {
            let (column, row) = ((i % columns) as i32, (i / columns) as i32);
            let at = (
                rect.x + 8 + column * ICON_PITCH,
                rect.y + 12 + row * ICON_PITCH,
            );
            draw_icon(canvas, item, at, rect);
            if self.item_pulse(item) {
                pulse_rim(canvas, at, rect);
            }
        }
        let rows = self.field.items.len().div_ceil(columns) as i32;
        for (i, &formed) in self.held_synergies().iter().enumerate() {
            let (column, row) = ((i % columns) as i32, rows + (i / columns) as i32);
            let at = (
                rect.x + 8 + column * ICON_PITCH,
                rect.y + 12 + row * ICON_PITCH,
            );
            synergy::draw_sigil(canvas, formed, at, 1, rect);
        }
    }

    /// The CHAIN box: the multiplier in its tier's colour, the links and
    /// the gauge draining under them (gold at the top tier, mint while a
    /// CADET lull holds it); a strip when
    /// short, the multiplier big at its left.
    fn draw_chain(&self, canvas: &mut Canvas, rect: Rect) {
        let chain = self.field.chain;
        let mul = chain.mul();
        let top = mul == CHAIN_MAX_MUL;
        let color = match chain.links {
            0 => DIM,
            _ => tier_color(mul, self.steps),
        };
        let (gauge_color, edge) = if self.field.gauge_holding() {
            (GAUGE_HOLD, master::WHITE)
        } else if top {
            (master::GOLD, master::CREAM)
        } else {
            (master::SKY, master::WHITE)
        };
        let mul_text = format!("X{mul}");
        let links = chain.links.to_string();
        let (_, y) = center(rect);
        let bar = if rect.h < 30 {
            draw_box(canvas, rect, None);
            // The multiplier and the links at scale 2, inside the frame.
            let top = rect.y + (rect.h - 14) / 2;
            let at = (rect.x + 4, top);
            let (w, _) = pixelfont::text_size(&mul_text, 2);
            label(canvas, &mul_text, at, color, 2);
            let links_x = at.0 + w + 6;
            label(canvas, &links, (links_x, top), DIM, 2);
            // A four-digit chain pushes the gauge right, never over it.
            let left = links_x - rect.x + pixelfont::text_size(&links, 2).0 + 4;
            Rect::new(rect.x + left, rect.y + rect.h / 2 - 1, rect.w - left - 6, 3)
        } else {
            draw_box(canvas, rect, Some("CHAIN"));
            let at = (rect.x + 5, y - 8);
            let (w, _) = pixelfont::text_size(&mul_text, 2);
            label(canvas, &mul_text, at, color, 2);
            // The links right of it: small only when four digits would
            // run into the frame.
            let right = rect.x + rect.w - 5;
            let scale = fit(&links, right - (at.0 + w + 4), Small::Overflow);
            let top = if scale.scale() == 2 { y - 8 } else { y - 4 };
            label_right(canvas, &links, (right, top), DIM, scale);
            Rect::new(rect.x + 6, rect.y + rect.h - 10, rect.w - 12, 3)
        };
        canvas.fill_rect(bar, master::DUSK);
        let full = (bar.w as u32 * chain.gauge).div_ceil(CHAIN_STEPS) as i32;
        if chain.links > 0 && full > 0 {
            canvas.fill_rect(Rect::new(bar.x, bar.y, full, bar.h), gauge_color);
            canvas.fill_rect(Rect::new(bar.x, bar.y, full, 1), edge);
        }
    }

    /// The multiplier beside the SCORE box's title, green, once it is
    /// above x1 (`SCORE X1.25`): every point is worth that much more.
    /// Only a layout with no DEPTH box shows it.
    fn draw_depth(&self, canvas: &mut Canvas, rect: Rect, title: &str) {
        if self.field.multiplier_milli() <= 1000 {
            return;
        }
        let mul = self.field.multiplier_label();
        let x = rect.x + 7 + pixelfont::text_size(title, 1).0 + 6;
        let (w, h) = pixelfont::text_size(&mul, 1);
        let plate = Rect::new(x - 2, rect.y - 3, w + 4, h);
        canvas.fill_rect(plate, master::BLACK);
        #[cfg(test)]
        log::with(|log| {
            log.boxes.push(plate);
            log.cuts.push(plate);
        });
        label(canvas, &mul, (x, rect.y - 3), GREEN, Small::Label);
    }

    /// The DEPTH box (round sixteen): the multiplier every point is
    /// worth at scale 2, and the fractures held. Short (the upright
    /// strip), it also leads with the zone and leg (`5-C`), which the
    /// upright HUD has nowhere else; tall (sideways, beside the ZONE
    /// box), the multiplier over the fractures.
    fn draw_depth_box(&self, canvas: &mut Canvas, rect: Rect) {
        let mul = self.field.multiplier_label();
        let held = self.fractures_held();
        if rect.h < 30 {
            draw_box(canvas, rect, None);
            let top = rect.y + (rect.h - 14) / 2;
            let zone = self.sector_label();
            let mut left = label(canvas, &zone, (rect.x + 5, top), GOLD, 2);
            if let Some(tint) = self.champion_tint() {
                // The zone's boss comes as a champion: its mark by the
                // zone, as on the map.
                let (_, mh) = plate::MARK_SIZE;
                let at = (left.x + left.w + 4, rect.y + (rect.h - mh) / 2);
                let mark = plate::draw_champion_mark(canvas, at, (Some(tint), 1, false), rect);
                left.w = mark.x + mark.w - left.x;
            }
            let right = label_right(canvas, &mul, (rect.x + rect.w - 5, top), GREEN, 2);
            // The fractures between, centred in the room left.
            let room = Rect::new(
                left.x + left.w + 4,
                rect.y,
                right.x - left.x - left.w - 8,
                rect.h,
            );
            let width = held.len() as i32 * FRACTURE_MARK_PITCH - 4;
            let x = room.x + (room.w - width).max(0) / 2;
            let y = rect.y + (rect.h - FRACTURE_MARK) / 2;
            for (i, &(fracture, rank)) in held.iter().enumerate() {
                let at = (x + i as i32 * FRACTURE_MARK_PITCH, y);
                draw_fracture_mark(canvas, fracture, rank, at, rect);
            }
            return;
        }
        draw_box(canvas, rect, Some(DEPTH_BOX));
        let (x, _) = center(rect);
        let scale = fit(&mul, rect.w - 8, Small::Overflow);
        let (_, mul_h) = pixelfont::text_size(&mul, scale.scale());
        // The room between the title's foot and the inner frame, the
        // gaps spread evenly round the multiplier and the sigils (round
        // sixteen phase 2: they were stacked 1 px apart, 2 px off the
        // frame).
        let (top, foot) = depth_room(rect);
        let marks = if held.is_empty() { 0 } else { FRACTURE_MARK };
        let parts = mul_h + marks;
        let gaps = if held.is_empty() { 2 } else { 3 };
        let gap = (foot - top - parts) / gaps;
        let spare = (foot - top - parts) - gap * gaps;
        let mul_top = top + gap + spare / 2;
        centered(canvas, &mul, (x, mul_top + mul_h / 2), GREEN, scale);
        let pitch = FRACTURE_MARK + 2;
        let width = held.len() as i32 * pitch - 2;
        let left = x - width / 2;
        let marks_top = mul_top + mul_h + gap;
        for (i, &(fracture, rank)) in held.iter().enumerate() {
            let at = (left + i as i32 * pitch, marks_top);
            draw_fracture_mark(canvas, fracture, rank, at, rect);
        }
    }

    /// The ZONE box's leg pips under its value: one a leg, A to D, the
    /// legs flown filled gold, the one in play white, the rest hollow.
    fn draw_legs(&self, canvas: &mut Canvas, rect: Rect) {
        let legs = ZONE_LEGS as i32;
        let (pip, gap) = (6, 2);
        let left = rect.x + (rect.w - (legs * pip + (legs - 1) * gap)) / 2;
        let at = self.field.zone_leg() as i32;
        for i in 0..legs {
            let cell = Rect::new(left + i * (pip + gap), rect.y + rect.h - 11, pip, 4);
            let lit = match i + 1 {
                l if l < at => Some((master::GOLD, master::CREAM)),
                l if l == at => Some((WHITE, WHITE)),
                _ => None,
            };
            draw_cell(canvas, cell, lit);
        }
    }

    /// The ZONE box's champion mark while the beacon is lit: cut into
    /// its top edge after the title, as a record mark sits on SCORE's
    /// (the box is too narrow for it beside the pips).
    fn draw_zone_champion(&self, canvas: &mut Canvas, rect: Rect, title: &str, area: Rect) {
        let Some(tint) = self.champion_tint() else {
            return;
        };
        let (mw, mh) = plate::MARK_SIZE;
        let x = rect.x + 7 + pixelfont::text_size(title, 1).0 + 3;
        let x = x.min(rect.x + rect.w - 3 - mw);
        let at = (x, rect.y - mh / 2);
        let _mark = plate::draw_champion_mark(canvas, at, (Some(tint), 1, false), area);
        #[cfg(test)]
        log::with(|log| log.cuts.push(_mark));
    }

    /// The DANGER box: the level shown, flashing white then scarlet as it
    /// rises, and five cells filling towards the next (green to 3, gold
    /// to 6, scarlet to 10, magenta past it; full at the table's cap); a
    /// one-line strip when short.
    fn draw_danger(&self, canvas: &mut Canvas, rect: Rect) {
        // The table's danger plus a level for each late lap: past 10 on
        // laps 2 to 7, where the late rules keep rising.
        let d = self.field.shown_danger();
        let flash = self.danger_flash;
        let color = match flash {
            f if f > DANGER_FLASH - DANGER_WHITE => WHITE,
            f if f > 0 => master::SCARLET,
            _ => danger_color(d),
        };
        let level = d.to_string();
        let (x, y) = center(rect);
        let cells = if rect.h < 30 {
            draw_box(canvas, rect, None);
            let middle = rect.y + rect.h / 2;
            label(
                canvas,
                "DANGER",
                (rect.x + 5, middle - 3),
                WHITE,
                Small::Label,
            );
            label(canvas, &level, (rect.x + 44, middle - 7), color, 2);
            (rect.x + 72, middle - 2, 5)
        } else {
            draw_box(canvas, rect, Some("DANGER"));
            centered(canvas, &level, (x, y - 4), color, 2);
            (x - 22, rect.y + rect.h - 11, 5)
        };
        let lit = (self.field.danger_fraction() * DANGER_CELLS as f32).floor() as i32;
        let (left, top, h) = cells;
        for i in 0..DANGER_CELLS {
            let cell = Rect::new(left + i * 9, top, 8, h);
            let on = (i < lit).then_some((danger_color(d), master::WHITE));
            draw_cell(canvas, cell, on);
        }
    }

    /// The points a kill scored, rising over the blast: white, gold at x2
    /// or more, with QUICK over a quick kill. Small ordinary kills show
    /// none. No two pop-ups, and no pop-up and the callout over the
    /// ship, ever overlap: each is moved clear of those placed before it
    /// ([`clear_of`]), the callout first, where it stands.
    fn draw_points(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let mut taken: Vec<Rect> = self.callout_rect(layout).into_iter().collect();
        let mut pop = |canvas: &mut Canvas, lines: &[(&str, (i32, i32), Rgb)]| {
            let rects = lines
                .iter()
                .map(|&(text, at, _)| word_rect(text, Small::Points, at));
            let Some(block) = rects.reduce(union) else {
                return;
            };
            let dy = clear_of(block, &taken, area);
            for &(text, (x, y), color) in lines {
                let at = (x, y + dy);
                outlined(canvas, text, at, color, master::BLACK, Small::Points, area);
            }
            taken.push(Rect::new(block.x, block.y + dy, block.w, block.h));
        };
        if let Some((x, y, step)) = self.bonus
            && self.steps.saturating_sub(step) < BONUS_STEPS
        {
            // A pod that paid points instead: `+500` rising off the ship.
            let age = (self.steps - step) as u32;
            let (x, y) = layout.to_canvas((x, y));
            let rise = (POINTS_RISE * age / BONUS_STEPS as u32) as i32;
            let text = format!("+{ITEM_POINTS}");
            pop(canvas, &[(&text, (x, y - 12 - rise), GOLD)]);
        }
        for p in &self.field.pops {
            if p.full {
                // A ship earned with the stock full pays points instead.
                let (x, y) = layout.to_canvas((p.x, p.y));
                let age = (2 * POP_STEPS).saturating_sub(p.steps);
                let y = y - 16 - (POINTS_RISE * age / POP_STEPS) as i32;
                let text = format!("+{FULL_STOCK_POINTS}");
                pop(
                    canvas,
                    &[("FULL", (x, y - 9), master::SKY), (&text, (x, y), GOLD)],
                );
                continue;
            }
            let shown = p.points >= POINTS_SHOWN || p.mul >= 2 || p.quick;
            if p.points == 0 || !shown {
                continue;
            }
            let (x, y) = layout.to_canvas((p.x, p.y));
            let age = POP_STEPS - p.steps.min(POP_STEPS);
            let y = y - 12 - (POINTS_RISE * age / POP_STEPS) as i32;
            let color = if p.mul >= 2 { GOLD } else { WHITE };
            let text = p.points.to_string();
            if p.quick {
                let quick = inside_walls("QUICK", Small::Points, (x, y - 9), area);
                pop(
                    canvas,
                    &[("QUICK", quick, master::LIME), (&text, (x, y), color)],
                );
            } else {
                pop(canvas, &[(&text, (x, y), color)]);
            }
        }
        // A wipe: WIPE rises off the formation's last kill.
        if let (Some(wipe), Some(age)) = (self.wipe, self.wipe_age(WIPE_POP_STEPS)) {
            let (x, y) = layout.to_canvas((wipe.x, wipe.y));
            let rise = (POINTS_RISE as u64 * age / WIPE_POP_STEPS) as i32;
            let at = inside_walls(WIPE_WORD, Small::Points, (x, y - 20 - rise), area);
            pop(canvas, &[(WIPE_WORD, at, master::SKY)]);
        }
        // QUICK held where its points rose to, after they go.
        for &(x, y, _) in &self.quick_echoes {
            let (x, y) = layout.to_canvas((x, y));
            let rise = (POINTS_RISE * (POP_STEPS - 1) / POP_STEPS) as i32;
            let at = inside_walls("QUICK", Small::Points, (x, y - 12 - rise - 9), area);
            pop(canvas, &[("QUICK", at, master::LIME)]);
        }
    }

    /// Ships left as small fighters (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                let at = (x - width / 2 + i * 9, y - 2);
                draw_hud_icon(canvas, &hibit_cast::LIFE_ICON, at, &cast_ramps::LIFE, rect);
            }
        } else {
            let at = (x - 14, y - 2);
            draw_hud_icon(canvas, &hibit_cast::LIFE_ICON, at, &cast_ramps::LIFE, rect);
            label(
                canvas,
                &format!("X{lives}"),
                (x - 4, y - 1),
                WHITE,
                Small::Status,
            );
        }
    }

    /// PAUSE, BOMB with the bombs left under its name, or ACTIVE with the
    /// active held and its charge.
    fn draw_button(&self, canvas: &mut Canvas, button: &Button) {
        let rect = button.rect;
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        if button.action == "active" {
            return self.draw_active(canvas, button);
        }
        if button.action != "bomb" {
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            centered(canvas, text, (x, y), WHITE, 2);
            return;
        }
        let bombs = self.field.bombs as i32;
        let color = if bombs > 0 { WHITE } else { DIM };
        centered(canvas, button.label, (x, y - 9), color, 2);
        let width = bombs * 11 - 4;
        for i in 0..bombs {
            let at = (x - width / 2 + i * 11, y + 4);
            draw_hud_icon(
                canvas,
                &hibit_cast::BOMB_ICON,
                at,
                &cast_ramps::POD_BOMB,
                rect,
            );
        }
    }

    /// The ACTIVE button: its name (dim until charged), then the active's
    /// icon and a pip for each kill of charge, blinking once full.
    fn draw_active(&self, canvas: &mut Canvas, button: &Button) {
        let rect = button.rect;
        if self.wipe_pulse() {
            // A wipe's charge: the plate's rim pulses gold.
            canvas.outline(rect, GOLD, 1);
        }
        let (x, y) = center(rect);
        let field = &self.field;
        let (Some(item), Some(full)) = (field.active, field.full_charge()) else {
            centered(canvas, button.label, (x, y - 9), DIM, 2);
            centered(canvas, "EMPTY", (x, y + 8), DIM, Small::Status);
            return;
        };
        let ready = field.charge >= full;
        let color = if ready { WHITE } else { DIM };
        centered(canvas, button.label, (x, y - 9), color, 2);
        if ready && (self.steps / 10) % 3 == 2 {
            return;
        }
        let pips = full as i32;
        let width = 12 + 4 + pips * 7 - 2;
        let left = x - width / 2;
        draw_icon(canvas, item, (left, y + 1), rect);
        if self.item_pulse(item) {
            pulse_rim(canvas, (left, y + 1), rect);
        }
        for i in 0..pips {
            let lit = (i as u32) < field.charge;
            let pip = Rect::new(left + 16 + i * 7, y + 4, 5, 7);
            draw_cell(canvas, pip, lit.then_some((master::GOLD, master::CREAM)));
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout, surge: Option<skyfire_core::Surge>) {
        let area = layout.field_rect();
        let frame = Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8);
        draw_box(canvas, frame, None);
        let field = &self.field;
        // A bomb flashes the whole sky, then fades through blue (not a
        // bomb dropped too soon after the last flash: `BombFlash`); time
        // slowed by the dilator tints it.
        let flash = BOMB_STEPS - field.bomb_steps;
        let calm = if field.dilate > 0 {
            master::MIDNIGHT
        } else {
            master::SPACE
        };
        let sky = match flash {
            _ if field.bomb_steps == 0 || !self.bomb_flash.lit => calm,
            0..=1 => master::WHITE,
            2..=3 => master::SKY,
            4..=5 => master::AZURE,
            _ => calm,
        };
        let flashing = sky != calm;
        if retro8::on(canvas) && (sky == master::SPACE || flashing) {
            // The retro flash: white, then dithered over the bands.
            retro8::backdrop::draw_sky(self, canvas, area);
            if flashing {
                retro8::fx::bomb_flash(canvas, area, flash);
            }
        } else if sky == master::SPACE {
            // Flight: the era's line-colour sky, warmed by the danger.
            backdrop::draw_sky(canvas, area, self.skies());
        } else {
            fill(canvas, area, area, sky);
        }
        // A shake draws the field (not its status lines) a little off,
        // past its edge by at most the shake; the frame is drawn again.
        let (dx, dy) = self.shake_offset();
        let still = layout;
        let shaken;
        let layout = if (dx, dy) == (0, 0) {
            layout
        } else {
            shaken = layout.shifted(dx, dy);
            &shaken
        };
        let area = layout.field_rect();
        let warp = backdrop::warp(field);
        let planet = palette::planet(field.theme());
        let flight = (self.travel, warp, self.steps);
        let title = self.phase == Phase::Ready;
        if retro8::on(canvas) {
            retro8::backdrop::draw(self, canvas, area);
            retro8::deck::draw_station(self, canvas, layout);
        } else {
            backdrop::draw(canvas, area, flight, planet, self.skies(), title);
            self.draw_station(canvas, layout);
        }
        self.draw_launch_rail(canvas, layout);
        self.draw_quick_line(canvas, layout);
        self.draw_field_gauge(canvas, layout);
        // Under everything that flies, so it never hides the ship or a
        // bullet: SHIELD GONE and the banner's plate and words.
        self.draw_shield_gone(canvas, area);
        self.draw_live_banner(canvas, still.field_rect());
        self.draw_drag_hint(canvas, layout);
        for enemy in field.enemies.iter().filter(|e| e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        for drop in &field.drops {
            let at = layout.to_canvas((drop.x, drop.y));
            self.draw_item(canvas, area, drop.item, at);
        }
        // Pods pass behind the banner's plate and the tally box (round
        // seventeen, 2.7): they come out from under them.
        let board = self.board(still.field_rect());
        for pod in &field.pedestals {
            self.draw_pedestal(canvas, layout, pod, board);
        }
        self.draw_exit(canvas, layout);
        self.draw_wall_marks(canvas, layout);
        self.draw_surge_band(canvas, layout, surge);
        for enemy in field.enemies.iter().filter(|e| !e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        self.draw_boss(canvas, layout);
        // Explosions under the shots, the ship and every bullet (rule
        // B1): a pellet always reads on top.
        for pop in field.pops.iter().filter(|p| !p.full) {
            let at = fx::fine_at(canvas, layout, (pop.x, pop.y));
            let seed = (pop.x * 7.0 + pop.y * 13.0) as i64;
            let age = blast_steps(pop.big).saturating_sub(pop.steps);
            blast(canvas, at, age, pop.big, seed, area);
        }
        self.draw_wreck(canvas, layout);
        // Every player shot before the enemy bullets, so a pellet always
        // reads on top.
        for shot in &field.shots {
            draw_shot(
                canvas,
                shot,
                fx::fine_at(canvas, layout, (shot.x, shot.y)),
                area,
            );
        }
        self.draw_ship(canvas, layout);
        self.draw_shatter(canvas, layout);
        self.draw_actives(canvas, layout);
        // Sparks, points and callouts under the bullets, so a bullet
        // always reads.
        self.draw_sparks(canvas, layout);
        self.draw_points(canvas, layout);
        let band = self.live_banner_band(area);
        plate::draw_pops(canvas, layout, &self.banners.phase_pops, self.steps, band);
        self.draw_callout(canvas, layout);
        // Enemy bullets last of all (rule B1).
        for bullet in &field.bullets {
            let at = fx::fine_at(canvas, layout, (bullet.x, bullet.y));
            fx::draw_bullet(canvas, bullet, at, self.steps, area);
        }
        self.draw_map(canvas, layout);
        self.draw_gate(canvas, layout);
        if field.bomb_steps > 0 {
            // A ring of fire spreading out from the ship.
            let radius = (flash * 8 + 6) as i32;
            let at = layout.to_canvas(field.ship.pos());
            ring(canvas, at, radius, 3, master::GOLD, area);
            ring(canvas, at, radius - 3, 1, master::WHITE, area);
        }
        if (dx, dy) != (0, 0) {
            let inner = Rect::new(frame.x + 1, frame.y + 1, frame.w - 2, frame.h - 2);
            for band in 0..3 {
                let edge = Rect::new(
                    inner.x + band,
                    inner.y + band,
                    inner.w - 2 * band,
                    inner.h - 2 * band,
                );
                let color = if band == 1 { BOX_BLUE } else { master::BLACK };
                canvas.outline(edge, color, 1);
            }
        }
        self.draw_status(canvas, still, surge);
    }

    /// Where the shake puts the field now: a steady jolt for each step,
    /// within the shake's reach.
    fn shake_offset(&self) -> (i32, i32) {
        let reach = self.shake.reach() as i32;
        if reach == 0 {
            return (0, 0);
        }
        let jolt =
            |salt| (hash(self.steps as i64, 0, salt) * (2 * reach + 1) as f32) as i32 - reach;
        (jolt(11), jolt(12))
    }

    /// The launch rail falling away under the ship's start, for
    /// `RAIL_STEPS` after a run launches.
    fn draw_launch_rail(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(at) = self.launched else { return };
        let age = self.steps.saturating_sub(at);
        if self.phase != Phase::Playing || age >= RAIL_STEPS {
            return;
        }
        let area = layout.field_rect();
        let (cx, cy) = layout.to_canvas(skyfire_core::SHIP_START);
        let (w, h, below) = RAIL_DECK;
        let top = cy + below + (age * age / RAIL_FALL) as i32;
        let deck = Rect::new(cx - w / 2, top, w, h);
        let (ew, eh) = RAIL_EDGE;
        let edge = Rect::new(cx - ew / 2, top + h + 1, ew, eh);
        let keyline = Rect::new(edge.x - 1, deck.y - 1, ew + 2, h + eh + 3);
        fill(canvas, keyline, area, master::BLACK);
        fill(canvas, deck, area, master::GUNMETAL);
        fill(
            canvas,
            Rect::new(deck.x, deck.y, w, 1),
            area,
            master::SILVER,
        );
        banner::hazard(canvas, edge, master::BROWN, 0, area);
    }

    /// Each plated hit's sparks: `SPARK_COUNT` 2 x 2 sparks flying out
    /// from the hit over `SPARK_STEPS`, white, then grey.
    fn draw_sparks(&self, canvas: &mut Canvas, layout: &Layout) {
        if retro8::on(canvas) {
            return retro8::fx::draw_sparks(self, canvas, layout);
        }
        let area = layout.field_rect();
        for spark in &self.sparks {
            let age = self.steps.saturating_sub(spark.step);
            if age >= SPARK_STEPS {
                continue;
            }
            let (x, y) = layout.to_canvas((spark.x, spark.y));
            let seed = (spark.x * 7.0 + spark.y * 13.0) as i64;
            let reach = 2.0 + 1.5 * age as f32;
            for k in 0..SPARK_COUNT {
                // Fanned round the hit, mostly back down the shot's way.
                let angle = TAU * (k as f32 + hash(seed, k as i64, 31)) / SPARK_COUNT as f32;
                let dx = (angle.cos() * reach).round() as i32;
                let dy = (angle.sin() * reach).round() as i32;
                let color = match (age < SPARK_STEPS / 2, k % 2) {
                    (true, 0) => palette::SPARK[2],
                    (true, _) => palette::SPARK[1],
                    (false, _) => palette::SPARK[0],
                };
                fill(canvas, Rect::new(x + dx - 1, y + dy - 1, 2, 2), area, color);
            }
        }
    }

    /// The boss (`boss::draw`): its hull and parts in its form's inks
    /// over the station's, its core open while it fights, its guns hot
    /// on their beat, its bays open before darts drop, its second-form
    /// part open before its third attack; cracked plates, black sockets
    /// and smoke as it weakens.
    fn draw_boss(&self, canvas: &mut Canvas, layout: &Layout) {
        if retro8::on(canvas) {
            return retro8::boss::draw_boss(self, canvas, layout);
        }
        let Some(boss) = &self.field.boss else {
            return;
        };
        let area = layout.field_rect();
        let rect = boss.rect();
        // Placed on whole field pixels, like its hit box.
        let (x, y) = layout.to_canvas((rect.x, rect.y));
        let k = canvas.scale();
        let inks = boss_ramps::inks(self.field.theme(), boss.zone);
        let look = boss::BossLook::of(boss, inks, mk2_open(boss), self.steps);
        boss::draw(canvas, (x * k, y * k), &look, area);
    }

    /// A fallen boss going up: its burnt hull sinking under a chain of
    /// blasts, then two big ones, its plates flung out
    /// (`boss::draw_fallen`): a warden in its own hull, a champion in
    /// its tint.
    fn draw_wreck(&self, canvas: &mut Canvas, layout: &Layout) {
        if retro8::on(canvas) {
            return retro8::boss::draw_wreck(self, canvas, layout);
        }
        let Some(wreck) = self.wreck else {
            return;
        };
        let age = self.steps.saturating_sub(wreck.step);
        if age >= WRECK_STEPS {
            return;
        }
        let area = layout.field_rect();
        let inks = boss_ramps::inks(wreck.theme, wreck.lap);
        let look = boss::BossLook::fallen(&wreck, inks);
        let centre = fx::fine_at(canvas, layout, (wreck.x, wreck.y));
        boss::draw_fallen(canvas, &look, centre, age, area);
        let (cx, cy) = layout.to_canvas((wreck.x, wreck.y));
        for (i, &(dx, dy, start, big)) in WRECK_BLASTS.iter().enumerate() {
            if age >= start {
                let k = canvas.scale();
                let at = ((cx + dx) * k, (cy + dy) * k);
                blast(canvas, at, (age - start) as u32, big, i as i64, area);
            }
        }
    }

    fn draw_item(&self, canvas: &mut Canvas, area: Rect, item: Pickup, (cx, cy): (i32, i32)) {
        let pulse = ((self.steps / 8) % 2) as usize;
        draw_pod(canvas, item, pulse, (cx, cy), area);
    }

    /// What the actives and the escort make: the lance's beam, the pulse's
    /// ring, the decoy and the drones.
    fn draw_actives(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let field = &self.field;
        if field.lance > 0 && field.ship.in_play() {
            // A beam that throbs every 8 steps: a wide glow, a body, a
            // white core.
            let beam = field.lance_beam();
            let (x, top) = layout.to_canvas((beam.x, beam.y));
            let height = beam.h.round() as i32;
            let wide = (self.steps / 4).is_multiple_of(2);
            let glow = if wide { 0 } else { 2 };
            let w = beam.w as i32;
            let parts = [
                (glow, w - 2 * glow, palette::LANCE[0]),
                (3, w - 6, palette::LANCE[1]),
                (w / 2 - 1, 2, palette::LANCE[2]),
            ];
            for (dx, width, color) in parts {
                fill(canvas, Rect::new(x + dx, top, width, height), area, color);
            }
        }
        if let Some((x, y, steps)) = field.pulse {
            let grown = (PULSE_STEPS + 1 - steps) as f32 / PULSE_STEPS as f32;
            let radius = (field.pulse_radius() * grown).round() as i32;
            let at = layout.to_canvas((x, y));
            ring(canvas, at, radius, 2, palette::PULSE[1], area);
            ring(canvas, at, radius - 2, 1, palette::PULSE[2], area);
        }
        if let Some((x, y, _)) = field.decoy
            && (self.steps / 6) % 3 != 2
        {
            let at = layout.to_canvas((x, y));
            centred_cast(canvas, &hibit_cast::DECOY, at, &cast_ramps::DECOY, area);
        }
        for &drone in &field.drones {
            let at = layout.to_canvas(drone);
            centred_cast(canvas, &hibit_cast::DRONE, at, &cast_ramps::DRONE, area);
        }
    }

    /// An item pod: the cradle lit in its quality's colour, the item's
    /// icon bobbing in it (with a synergy's sigil over it when taking it
    /// would form one), and a hint once the pods have come to rest,
    /// with the synergy card under it; in the last seconds of a salvage
    /// or dock the pods blink.
    fn draw_pedestal(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        pod: &Pedestal,
        board: Option<Rect>,
    ) {
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas((pod.x, pod.y));
        let field = &self.field;
        let ending = self.countdown().is_some_and(|left| left <= COUNTDOWN_STEPS);
        if !ending || (self.steps / 6).is_multiple_of(2) {
            let colors = palette::pod(pod.item.info().quality);
            let bob = ((self.steps / 16) % 2) as i32;
            let quality = pod.item.info().quality;
            for part in clear_of_board(area, board) {
                if retro8::on(canvas) {
                    retro8::cast::draw_cradle(canvas, quality, (x, y), part);
                } else {
                    Sprite::new(&POD).draw(canvas, (x - 8, y - 8), &colors, part);
                }
                draw_icon(canvas, pod.item, (x - 6, y - 10 - bob), part);
                // Taking it would form a synergy: it wears the sigil.
                self.draw_pod_sigil(canvas, pod, (x, y), part);
            }
        }
        // Words under a board wait for it to go.
        let hidden = |text: &str, at: (i32, i32)| {
            board.is_some_and(|b| overlaps_rect(word_rect(text, 2, at), b))
        };
        if pod.price > 0 && !hidden(&pod.price.to_string(), (x, y + 16)) {
            let color = if field.scrap >= pod.price {
                GOLD
            } else {
                master::SCARLET
            };
            let price = pod.price.to_string();
            outlined(canvas, &price, (x, y + 16), color, master::BLACK, 2, area);
        }
        if pod != &field.pedestals[0] {
            return;
        }
        self.draw_synergy_card(canvas, area);
        let middle = area.x + area.w / 2;
        let below = area.y + PEDESTAL_Y as i32 + 20;
        if let Some(text) = self.pod_hint()
            && (ending || (self.steps / 20) % 3 != 2)
            && !hidden(&text, (middle, below))
        {
            outlined(canvas, &text, (middle, below), GOLD, master::BLACK, 2, area);
        }
    }

    /// The hint under resting pods that are free to take: `TAKE ONE`
    /// (`TAKE IT` for one pod), with the seconds left in the last three.
    pub fn pod_hint(&self) -> Option<String> {
        let field = &self.field;
        let resting = field.pedestals.iter().all(Pedestal::stopped);
        let choose = match field.leg {
            Leg::Salvage => true,
            Leg::Dock(_) => field.node != Node::Shop,
            _ => false,
        };
        if !choose || !resting || field.pedestals.is_empty() {
            return None;
        }
        let text = if field.pedestals.len() == 1 {
            "TAKE IT"
        } else {
            "TAKE ONE"
        };
        Some(match self.countdown() {
            Some(left) if left <= COUNTDOWN_STEPS => {
                format!("{text} {}", left.div_ceil(60))
            }
            _ => text.to_string(),
        })
    }

    /// The chain's gauge as a thin bar along the field's bottom rows,
    /// in the tier's colour, while a chain is on: seen without looking
    /// away from the ship.
    fn draw_field_gauge(&self, canvas: &mut Canvas, layout: &Layout) {
        let chain = self.field.chain;
        if chain.links == 0 || self.phase == Phase::Ready {
            return;
        }
        let area = layout.field_rect();
        let width = (area.w as u32 * chain.gauge.min(CHAIN_STEPS)).div_ceil(CHAIN_STEPS) as i32;
        let bar = Rect::new(
            area.x,
            area.y + area.h - FIELD_GAUGE_H,
            width,
            FIELD_GAUGE_H,
        );
        // Below the QUICK line it drains twice as fast: it burns,
        // scarlet and its tier's colour in turn.
        let burning =
            self.field.gauge_burning() && (self.steps / GAUGE_BURN_STEPS).is_multiple_of(2);
        // In a CADET lull up high it holds: calm and steady.
        let color = if burning {
            master::SCARLET
        } else if self.field.gauge_holding() {
            GAUGE_HOLD
        } else {
            tier_color(chain.mul(), self.steps)
        };
        fill(canvas, bar, area, color);
    }

    /// A change of tier over the ship: a gold `X3` rising, or a red `X2`
    /// sinking, for `CALLOUT_STEPS`; a gun swap's family name, in its
    /// colour, rising for `SWAP_STEPS` (over a tier's).
    fn draw_callout(&self, canvas: &mut Canvas, layout: &Layout) {
        if let Some((text, at, color, scale)) = self.callout_words(layout) {
            let area = layout.field_rect();
            outlined(canvas, &text, at, color, master::BLACK, scale, area);
        }
    }

    /// The callout over the ship now, if any: its words, centre, colour
    /// and scale.
    fn callout_words(&self, layout: &Layout) -> Option<(String, (i32, i32), Rgb, i32)> {
        if self.phase != Phase::Playing && self.phase != Phase::Paused {
            return None;
        }
        let (x, y) = layout.to_canvas(self.field.ship.pos());
        let y = y - CALLOUT_ABOVE;
        if let Some((family, step)) = self.swap
            && self.steps.saturating_sub(step) < SWAP_STEPS
        {
            let age = self.steps - step;
            let y = y - CALLOUT_RISE * age as i32 / SWAP_STEPS as i32;
            let color = palette::gun_text(family);
            return Some((family.name().to_string(), (x, y), color, 2));
        }
        let callout = self.callout?;
        let age = self.steps.saturating_sub(callout.step);
        if age >= CALLOUT_STEPS {
            return None;
        }
        let (color, y) = if callout.up {
            (GOLD, y - CALLOUT_RISE * age as i32 / CALLOUT_STEPS as i32)
        } else {
            (
                master::SCARLET,
                y + CALLOUT_SINK * age as i32 / CALLOUT_STEPS as i32,
            )
        };
        Some((format!("X{}", callout.mul), (x, y), color, 3))
    }

    /// Where the callout over the ship stands now (canvas px), if one
    /// shows: the pop-ups keep clear of it.
    pub(crate) fn callout_rect(&self, layout: &Layout) -> Option<Rect> {
        let (text, at, _, scale) = self.callout_words(layout)?;
        Some(word_rect(&text, Size::Scale(scale), at))
    }

    /// The QUICK line: dashed across the field in a fight (dim below it,
    /// warm above it, where kills can be QUICK and the gauge drains at
    /// the plain rate), and small gold ticks on both edges.
    fn draw_quick_line(&self, canvas: &mut Canvas, layout: &Layout) {
        if self.phase == Phase::Ready {
            return;
        }
        let area = layout.field_rect();
        let (_, y) = layout.to_canvas((0.0, QUICK_LINE));
        // Dashed across the field while the chain can run (waves, the
        // warning, the boss): faint below, warm while the ship is above.
        if matches!(self.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss) {
            let color = if self.field.ship.y > QUICK_LINE {
                master::NIGHT
            } else {
                master::BROWN
            };
            for x in (area.x..area.x + area.w).step_by((QUICK_DASH + QUICK_GAP) as usize) {
                fill(canvas, Rect::new(x, y, QUICK_DASH, 1), area, color);
            }
        }
        for x in [area.x, area.x + area.w - QUICK_TICK.0] {
            let tick = Rect::new(x, y, QUICK_TICK.0, QUICK_TICK.1);
            fill(canvas, tick, area, master::GOLD);
        }
    }

    fn draw_ship(&self, canvas: &mut Canvas, layout: &Layout) {
        let ship = &self.field.ship;
        if !ship.in_play() || self.phase == Phase::Over {
            return;
        }
        let area = layout.field_rect();
        let at = fx::fine_at(canvas, layout, ship.pos());
        let look = fx::ShipLook {
            lean: self.lean,
            flame: ((self.steps / 3) % 2) as usize,
            // The flame burns gold while the ship is high enough for
            // QUICK.
            quick: ship.y <= QUICK_LINE,
            shield: ship.shield,
            // After a respawn the guard rim pulses (1.5 a second); the
            // ship never blinks out.
            guarded: ship.invulnerable > 0,
            steps: self.steps,
        };
        fx::draw_ship(canvas, at, look, area);
    }

    /// A broken shield's ring flying apart: `SHATTER_SHARDS` shards
    /// leaving the ring's radius, `SHATTER_REACH` px out over
    /// `SHATTER_STEPS`, white, then sky, then blue as they fade.
    fn draw_shatter(&self, canvas: &mut Canvas, layout: &Layout) {
        if retro8::on(canvas) {
            return retro8::field::draw_shatter(self, canvas, layout);
        }
        let Some(shatter) = self.shatter else {
            return;
        };
        let age = self.steps.saturating_sub(shatter.step);
        let shown = matches!(self.phase, Phase::Playing | Phase::Paused);
        if age >= SHATTER_STEPS || !shown {
            return;
        }
        let area = layout.field_rect();
        let k = canvas.scale();
        let (x, y) = layout.to_canvas((shatter.x, shatter.y));
        let reach = SHATTER_REACH as f32 * age as f32 / SHATTER_STEPS as f32;
        let radius = (SHATTER_RING as f32 + reach) * k as f32;
        // Hi-bit glass shards tumbling a turn every 4 steps, a GLASS
        // step darker each third of their flight.
        let dim = (age * 3 / SHATTER_STEPS) as i32;
        let glass = cast_ramps::shifted(scene_ramps::SHARD[0], -dim);
        let inks = [glass; 3];
        for i in 0..SHATTER_SHARDS {
            let angle = TAU * (i as f32 + 0.5) / SHATTER_SHARDS as f32;
            let dx = (angle.cos() * radius).round() as i32;
            let dy = (angle.sin() * radius).round() as i32;
            let turn = (i as u64 + age / 4) % SHARD.len() as u64;
            let art = RampSprite::new(&SHARD[turn as usize]);
            let at = art.centred_at((x * k + dx, y * k + dy), Look::PLAIN);
            art.draw(canvas, at, &inks, Look::PLAIN, area);
        }
    }

    /// A bar along the top of the field: `name`, then `part` of `whole`
    /// in lit cells of `colors` (main, top edge).
    fn draw_bar(canvas: &mut Canvas, area: Rect, name: &str, part: (u32, u32), colors: (Rgb, Rgb)) {
        // The bar starts at x 56, or after a longer name (CARRIER II).
        let (name_w, _) = pixelfont::text_size(name, 1);
        let left = (6 + name_w + 3).max(56);
        Self::draw_bar_span(canvas, area, name, part, colors, (left, area.w - 8));
    }

    /// [`Game::draw_bar`] with the bar from field x `left` to `right`.
    pub(crate) fn draw_bar_span(
        canvas: &mut Canvas,
        area: Rect,
        name: &str,
        (part, whole): (u32, u32),
        colors: (Rgb, Rgb),
        (left, right): (i32, i32),
    ) {
        // (An empty name: the caller draws its own words there.)
        if !name.is_empty() {
            label(canvas, name, (area.x + 6, area.y + 4), WHITE, Small::Label);
        }
        let bar = Rect::new(area.x + left, area.y + 3, right - left, 9);
        canvas.fill_rect(bar, master::BLACK);
        canvas.outline(bar, master::SILVER, 1);
        let cells = (bar.w - 3) / 4;
        // (Never past the bar, whatever `part` says.)
        let lit = (cells as u64 * part.min(whole) as u64).div_ceil(whole.max(1) as u64) as i32;
        for i in 0..lit {
            let cell = Rect::new(bar.x + 2 + i * 4, bar.y + 2, 3, 5);
            canvas.fill_rect(cell, colors.0);
            canvas.fill_rect(Rect::new(cell.x, cell.y, 3, 1), colors.1);
        }
    }

    /// The boss's health bar (or a dock's time left) on top; the gun held
    /// and its level, the shield and the rest at the bottom.
    fn draw_status(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        surge: Option<skyfire_core::Surge>,
    ) {
        let area = layout.field_rect();
        // Paused, the pause box (and the code on its top edge) has the
        // field's top: no boss or dock bar behind it.
        let bars = self.phase != Phase::Paused;
        if let Some(plate) = self.boss_plate().filter(|_| bars) {
            plate::draw_plate(canvas, area, &plate, self.steps);
        }
        if let Leg::Dock(left) = self.field.leg
            && bars
        {
            let time = (left, DOCK_STEPS);
            let name = self.field.node.name();
            Self::draw_bar(canvas, area, name, time, (master::GREEN, master::LIME));
        }
        self.draw_surge(canvas, layout, surge);
        let bottom = area.y + area.h - 10;
        // The gun held: its pod (steady), and a pip a level, lit once up.
        let half = ITEM_SIZE as i32 / 2;
        let icon = (area.x + GUN_ICON_X + half, item_strip_y(area) + half);
        draw_gun_pod(canvas, self.field.ship.family, 0, icon, area);
        for level in 0..MAX_LEVEL {
            let lit = level < self.field.ship.level;
            let x = area.x + GUN_PIP_X + level as i32 * 7;
            let pip = Rect::new(x, bottom, 5, 7);
            draw_cell(canvas, pip, lit.then_some((master::GOLD, master::CREAM)));
        }
        let rationed = skyfire_core::shield_supply(self.field.zone());
        if self.field.ship.shield || rationed.is_some() {
            // On a late lap the empty slot shows too, dark.
            let (frame, inks) = if self.field.ship.shield {
                (0, cast_ramps::POD_SHIELD)
            } else {
                (1, cast_ramps::SHIELD_EMPTY)
            };
            let at = (area.x + 50, bottom);
            draw_hud_icon(canvas, &hibit_cast::SHIELD_ICON[frame], at, &inks, area);
        }
        let shift = rationed.map_or(0, |supply| self.draw_ration(canvas, area, supply));
        if layout.cargo.is_none() {
            // No room beside the field: scrap and the latest items at its
            // foot (after the ration's pips on a late lap).
            let at = (area.x + 62 + shift, bottom);
            let k = canvas.scale();
            let scrap = RampSprite::new(&hibit_cast::SCRAP[0]);
            if retro8::on(canvas) {
                retro8::twin_at(canvas, scrap.rows, at, (1, retro8::Paint::Plain), area);
            } else {
                scrap.draw(
                    canvas,
                    (at.0 * k, at.1 * k),
                    &cast_ramps::SCRAP,
                    Look::PLAIN,
                    area,
                );
            }
            let scrap = self.field.scrap.to_string();
            label(
                canvas,
                &scrap,
                (area.x + 70 + shift, bottom),
                WHITE,
                Small::Status,
            );
            // The synergies held lead the row (a few at most), the
            // latest items fill the rest of its slots.
            let formed = self.held_synergies();
            let formed = &formed[..formed.len().min(synergy::STRIP_SYNERGIES)];
            let slot = |i: usize| {
                (
                    area.x + 92 + shift + i as i32 * (ICON_PITCH - 3),
                    item_strip_y(area),
                )
            };
            for (i, &s) in formed.iter().enumerate() {
                synergy::draw_sigil(canvas, s, slot(i), 1, area);
            }
            let items = &self.field.items;
            let latest = &items[items.len().saturating_sub(STRIP_ITEMS - formed.len())..];
            for (i, &item) in latest.iter().enumerate() {
                let at = slot(formed.len() + i);
                draw_icon(canvas, item, at, area);
                if self.item_pulse(item) {
                    pulse_rim(canvas, at, area);
                }
            }
        }
        let note = if self.sound_on {
            self.music_note()
        } else {
            Some("SOUND OFF".to_string())
        };
        if let Some(note) = note {
            label(
                canvas,
                &note,
                (area.x + area.w - 58, bottom),
                DIM,
                Small::Status,
            );
        }
    }

    /// A late lap's free shields after the shield icon: one pip each
    /// of the lap's `supply`, lit while left. The width it took.
    fn draw_ration(&self, canvas: &mut Canvas, area: Rect, supply: u32) -> i32 {
        let left = self.field.free_shields_left().unwrap_or(0);
        let bottom = area.y + area.h - 10;
        let k = canvas.scale();
        for i in 0..supply {
            // Hi-bit: the shield icon's green bar, or its empty socket.
            let lit = i < left;
            let (frame, inks) = if lit {
                (0, cast_ramps::POD_SHIELD)
            } else {
                (1, cast_ramps::SHIELD_EMPTY)
            };
            let pip = Rect::new(area.x + RATION_X + i as i32 * RATION_PITCH, bottom, 3, 7);
            let art = RampSprite::new(&hibit_cast::SHIELD_PIP[frame]);
            if retro8::on(canvas) {
                let how = (1, retro8::Paint::Plain);
                retro8::twin_at(canvas, art.rows, (pip.x, pip.y), how, area);
            } else {
                art.draw(canvas, (pip.x * k, pip.y * k), &inks, Look::PLAIN, area);
            }
            #[cfg(test)]
            log::with(|log| log.cells.push((pip, lit)));
        }
        supply as i32 * RATION_PITCH
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        match self.phase {
            Phase::Ready => {}
            Phase::Paused => self.draw_paused(canvas, layout),
            Phase::Over => self.draw_summary(canvas, area),
            Phase::Playing => self.draw_tally(canvas, area),
        }
    }

    /// The banner up now, in play: drawn on the field under everything
    /// that flies (enemies, bullets, the ship and its callouts cross
    /// it), so it never hides a threat. It holds still through a shake.
    fn draw_live_banner(&self, canvas: &mut Canvas, area: Rect) {
        // The map and the gate cover the field: a banner waits under
        // them, never over their words.
        let pick = matches!(self.field.leg, Leg::Route(_) | Leg::Gate);
        if self.phase != Phase::Playing || pick {
            return;
        }
        if let Some(live) = self.banners.shown(self.steps) {
            let y = match self.field.leg {
                Leg::Route(_) => ROUTE_BANNER_Y,
                _ => BANNER_Y,
            };
            let text = (live.message.text.as_str(), area.y + y);
            let more = live.more.as_deref();
            self.draw_banner(canvas, area, text, more, live.age(self.steps));
        }
    }

    /// The band of the banner up now in play (canvas px), if one is
    /// drawn: as [`Game::draw_live_banner`] places it, at full height.
    fn live_banner_band(&self, area: Rect) -> Option<Rect> {
        let pick = matches!(self.field.leg, Leg::Route(_) | Leg::Gate);
        if self.phase != Phase::Playing || pick {
            return None;
        }
        let live = self.banners.shown(self.steps)?;
        let second = self.second_line(&live.message.text, live.more.as_deref());
        let height = if second.is_some() { 44 } else { 26 };
        Some(Rect::new(area.x, area.y + BANNER_Y, area.w, height))
    }

    /// A newcomer's still ship: `TOUCH AND DRAG` / `TO FLY` above it,
    /// outlined white with no plate, under the play.
    fn draw_drag_hint(&self, canvas: &mut Canvas, layout: &Layout) {
        if !self.drag_hint_shown() {
            return;
        }
        let area = layout.field_rect();
        let (_, y) = layout.to_canvas(self.field.ship.pos());
        let middle = area.x + area.w / 2;
        for (i, line) in DRAG_HINT.iter().enumerate() {
            let at = (middle, y - DRAG_HINT_ABOVE + i as i32 * 18);
            outlined(canvas, line, at, WHITE, master::BLACK, 2, area);
        }
    }

    /// While the ship is guarded after its shield broke (and no new one has
    /// come), in every mode: `SHIELD GONE`, outlined gold letters with
    /// no plate, drawn under the play.
    fn draw_shield_gone(&self, canvas: &mut Canvas, area: Rect) {
        let ship = &self.field.ship;
        let blinking = ship.in_play() && ship.invulnerable > 0 && !ship.shield;
        if self.shatter.is_none() || !blinking || self.phase != Phase::Playing {
            return;
        }
        let at = (area.x + area.w / 2, area.y + SHIELD_GONE_Y);
        outlined(canvas, "SHIELD GONE", at, GOLD, master::BLACK, 2, area);
    }

    /// The pause box: PAUSED, how to go on, when the next ship comes, the
    /// gun held, the MUSIC chip and the END RUN chip (SURE? in red once armed); the
    /// items held under it.
    fn draw_paused(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let rect = Self::pause_rect(area);
        draw_box(canvas, rect, None);
        lintel(canvas, rect, &self.code_lintel(), self.code_color());
        self.draw_assist_mark(canvas, rect, false, area);
        let paused = if self.cadet_run() {
            "CADET PAUSED"
        } else {
            "PAUSED"
        };
        centered(canvas, paused, (middle, rect.y + 18), GOLD, 2);
        // The zone, the leg and the multiplier: off the upright HUD, so
        // said here.
        let depth = self.field.multiplier_label();
        let zone = format!("ZONE {} {depth}", self.sector_label());
        centered(canvas, &zone, (middle, rect.y + 38), WHITE, 2);
        let next = self.next_ship_line();
        let size = fit(&next, rect.w - 8, Small::Overflow);
        centered(canvas, &next, (middle, rect.y + 56), master::SKY, size);
        let gun = self.gun_line();
        let color = palette::gun_text(self.field.ship.family);
        centered(canvas, &gun, (middle, rect.y + 74), color, 2);
        let music = Self::music_chip(area);
        draw_box(canvas, music, None);
        let (text, color) = match self.music_level {
            0 => ("MUSIC OFF".to_string(), DIM),
            level => (format!("MUSIC {level}"), WHITE),
        };
        centered(canvas, &text, center(music), color, 2);
        // How to go on, between the chips: on the field's middle, where
        // a tap to go on most likely lands.
        let chip = Self::end_chip(area);
        let y = (music.y + music.h + chip.y) / 2;
        centered(canvas, "TAP TO GO ON", (middle, y), WHITE, 2);
        draw_box(canvas, chip, None);
        let (text, color) = if self.end_armed() {
            ("SURE?", master::RED)
        } else {
            ("END RUN", WHITE)
        };
        let (x, y) = center(chip);
        if self.web {
            centered(canvas, text, (x, y), color, 2);
        } else {
            // The desktop's key for it, small under its name.
            centered(canvas, text, (x, y - 4), color, 2);
            centered(canvas, END_KEY_LINE, (x, y + 11), DIM, Small::KeyHelp);
        }
        self.draw_build(canvas, layout);
    }

    /// The pause box on the field `area`: its lines, the MUSIC chip, TAP
    /// TO GO ON and the END RUN chip, above the CARGO list.
    pub(crate) fn pause_rect(area: Rect) -> Rect {
        let height = PAUSE_LINES + MUSIC_CHIP.1 + PAUSE_GAP + END_CHIP.1 + 8;
        Rect::new(area.x + 16, area.y + 12, area.w - 32, height)
    }

    /// The pause screen's CARGO list of `rows` items, under the pause
    /// box on the field `area`.
    pub(crate) fn build_rect(area: Rect, rows: usize) -> Rect {
        let pause = Self::pause_rect(area);
        let height = 18 + rows as i32 * BUILD_PITCH;
        Rect::new(pause.x, pause.y + pause.h + 10, pause.w, height)
    }

    /// The gun held and its level: `GUN RAY 1`.
    pub(crate) fn gun_line(&self) -> String {
        let ship = &self.field.ship;
        format!("GUN {} {}", ship.family.name(), ship.level)
    }

    /// When the next ship comes: `NEXT SHIP 560000`.
    pub(crate) fn next_ship_line(&self) -> String {
        format!("NEXT SHIP {}", self.field.next_ship_at())
    }

    /// The sector tally's rows while it shows: each bonus earned,
    /// counting up, the chain held (links and multiplier, and what they
    /// paid) and the pace.
    pub(crate) fn tally_rows(&self) -> Vec<(String, String, Rgb)> {
        let (Some((tally, _, pace)), Some(age)) = (self.tally, self.tally_age()) else {
            return Vec::new();
        };
        // A zone boss's escape goes straight to the gate, whose panel
        // says it (`Game::gate_escape`): no box over its cards (round
        // seventeen phase 2).
        if self.field.leg == Leg::Gate {
            return Vec::new();
        }
        let part = |value: u64| value.saturating_mul(age.min(TALLY_STEPS)) / TALLY_STEPS;
        let mut lines: Vec<(String, String, Rgb)> = Vec::new();
        // Round seventeen (2.1, 2.2): an escape's share first, as it is
        // what the leg paid; then the time under par (and how long the
        // fight took) and the whole fight's NO-HIT.
        if let Some(share) = tally.escaped {
            let name = format!("ESCAPED {}", plate::share_text(share));
            lines.push((name, part(tally.boss).to_string(), GOLD));
        }
        if tally.time_bonus > 0 {
            let name = format!("TIME {}S", tally.steps.div_ceil(60));
            lines.push((name, part(tally.time_bonus).to_string(), GOLD));
        }
        if tally.no_hit > 0 {
            let name = plate::NO_HIT_WORD.to_string();
            lines.push((name, part(tally.no_hit).to_string(), GOLD));
        }
        for (name, value) in [("NO MISS", tally.no_miss), ("NO BOMB", tally.no_bomb)] {
            if value > 0 {
                lines.push((name.to_string(), part(value).to_string(), GOLD));
            }
        }
        if tally.chain > 0 {
            let name = format!("CHAIN {} X{}", tally.chain, tally.chain_mul);
            lines.push((name, part(tally.chain_bonus).to_string(), GOLD));
        }
        // How this run stands against the best run at this sector.
        if let Some(pace) = pace {
            let (text, color) = if pace >= 0 {
                (format!("+{pace}"), GREEN)
            } else {
                (pace.to_string(), master::SCARLET)
            };
            lines.push(("PACE".to_string(), text, color));
        }
        // The medals the clear won.
        for name in &self.tally_medals {
            lines.push((name.to_string(), TALLY_MEDAL.to_string(), WHITE));
        }
        lines
    }

    /// The tally box for `rows` rows on the field `area`.
    #[cfg(test)]
    pub(crate) fn tally_rect(area: Rect, rows: usize) -> Rect {
        Self::tally_rect_under(area, rows, None)
    }

    /// The tally box for `rows` rows on the field `area`, under the
    /// banner's `band` if one is up (round seventeen, 2.7: a plate of
    /// two lines reaches below `TALLY_Y`, and the box would cut its
    /// second line).
    pub(crate) fn tally_rect_under(area: Rect, rows: usize, band: Option<Rect>) -> Rect {
        let height = 10 + rows as i32 * TALLY_PITCH;
        let top = band.map_or(area.y + TALLY_Y, |b| {
            (area.y + TALLY_Y).max(b.y + b.h + TALLY_UNDER)
        });
        Rect::new(area.x + 8, top, area.w - 16, height)
    }

    /// The tally box as drawn now on the field `area`, if one is up.
    pub(crate) fn tally_box(&self, area: Rect) -> Option<Rect> {
        let rows = self.tally_rows().len();
        let up = rows > 0 && self.phase == Phase::Playing;
        up.then(|| Self::tally_rect_under(area, rows, self.live_banner_band(area)))
    }

    /// What covers the field's middle after a leg (canvas px): the
    /// banner's plate and the tally box under it, as one rect across the
    /// field. Pods pass behind it.
    pub(crate) fn board(&self, area: Rect) -> Option<Rect> {
        let band = self.live_banner_band(area);
        match (band, self.tally_box(area)) {
            (Some(a), Some(b)) => Some(union(a, b)),
            (a, b) => a.or(b),
        }
    }

    /// The leg tally under the LEG CLEAR banner ([`Game::tally_rows`]).
    fn draw_tally(&self, canvas: &mut Canvas, area: Rect) {
        let lines = self.tally_rows();
        if lines.is_empty() {
            return;
        }
        let rect = Self::tally_rect_under(area, lines.len(), self.live_banner_band(area));
        draw_box(canvas, rect, None);
        for (i, (name, value, color)) in lines.iter().enumerate() {
            let y = rect.y + 7 + i as i32 * TALLY_PITCH;
            // Big, unless a row's name and value cannot both fit.
            let size = tally_row_size(name, value, rect.w - 16);
            let medal = value == TALLY_MEDAL;
            label(
                canvas,
                name,
                (rect.x + 8, y),
                if medal { GOLD } else { WHITE },
                size,
            );
            label_right(canvas, value, (rect.x + rect.w - 8, y), *color, size);
        }
    }

    /// The run's code as the pause and game over boxes carry it on their
    /// top edge: `CODE KX7M 4QPA` or `DAILY ...`.
    pub(crate) fn code_lintel(&self) -> String {
        // A code run's lintel says CODE as any run's does (its colour
        // and the HUD's CODE RUN tell it apart); DAILY names its day.
        let kind = if self.daily_run { "DAILY" } else { "CODE" };
        format!("{kind} {}", self.run_code().spaced())
    }

    /// The lintel's colour: sky blue for a run that keeps nothing (so
    /// CODE RUN differs by more than its word), else white.
    fn code_color(&self) -> Rgb {
        if self.seeded_run() {
            master::SKY
        } else {
            WHITE
        }
    }

    /// The HUD box that says CODE RUN in a seeded run: BEST where the
    /// layout has one (it shows the code), else SCORE.
    pub(crate) fn seeded_box(layout: &Layout) -> &'static str {
        if layout.stat_boxes.iter().any(|&(name, _)| name == "BEST") {
            "BEST"
        } else {
            "SCORE"
        }
    }

    /// The assist the run under way flies with, if any: the field's own
    /// (a resumed run's is its save's, whatever SETUP picks next).
    pub(crate) fn run_assist(&self) -> Option<Assist> {
        self.field.assisted().then(|| self.field.assist())
    }

    /// An assisted run's badge cut into an edge of the box at `rect`,
    /// at its right: the top edge (the HUD's SCORE box) or the foot (the
    /// pause and game over boxes, whose top carries the code).
    fn draw_assist_mark(&self, canvas: &mut Canvas, rect: Rect, top: bool, area: Rect) {
        let Some(assist) = self.run_assist() else {
            return;
        };
        // The HUD's box edge has room for the tag and speed only.
        let word = !top;
        let (w, h) = assist::badge_size(assist, word);
        let y = if top {
            (rect.y - 5).max(0)
        } else {
            rect.y + rect.h - h / 2 - 1
        };
        assist::draw_assist_badge(canvas, assist, word, (rect.x + rect.w - w - 6, y), area);
    }

    /// The game over screen's big lines (scale 3): GAME OVER and the
    /// score, gold once it beat the best.
    pub(crate) fn summary_big(&self) -> [(String, Rgb); 2] {
        let score = if self.new_best { GOLD } else { WHITE };
        let head = if self.field.cadet_clear() {
            ("CADET CLEAR!".to_string(), GREEN)
        } else if self.field.banked.is_some() {
            // Banked: the run ended by choice, a clear.
            (BANKED_HEAD.to_string(), GREEN)
        } else {
            ("GAME OVER".to_string(), GOLD)
        };
        [head, (self.field.score.to_string(), score)]
    }

    /// The game over box on the field `area`, centred on it.
    pub fn summary_rect(&self, area: Rect) -> Rect {
        Rect::new(
            area.x + 8,
            area.y + (area.h - SUMMARY_H) / 2,
            area.w - 16,
            SUMMARY_H,
        )
    }

    /// The HEAT chip in the game over box, above the call to fly again.
    pub fn summary_chip(&self, area: Rect) -> Rect {
        let rect = self.summary_rect(area);
        let (w, h) = SUMMARY_CHIP;
        Rect::new(rect.x + (rect.w - w) / 2, rect.y + SUMMARY_CHIP_Y, w, h)
    }

    /// The game over page showing now: 0 the run, 1 the medals.
    pub fn summary_page_shown(&self) -> usize {
        let age = self.steps.saturating_sub(self.over_step);
        ((age / SUMMARY_PAGE_STEPS) % 2) as usize
    }

    /// The game over screen, a page at a time: the run (GAME OVER, the
    /// score against the best, how far, a tip), then the medals and the
    /// next ship; the HEAT to fly at next, how to fly again and which
    /// page this is.
    fn draw_summary(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let rect = self.summary_rect(area);
        draw_box(canvas, rect, None);
        lintel(canvas, rect, &self.code_lintel(), self.code_color());
        self.draw_assist_mark(canvas, rect, false, area);
        let page = self.summary_page_shown();
        let mut y = rect.y + 20;
        if page == 0 {
            for (text, color) in &self.summary_big() {
                centered(canvas, text, (middle, y), *color, 3);
                y += 28;
            }
        }
        for (text, color) in &self.summary_page(page) {
            // A long line (the goal line to FIRST LIGHT) goes small
            // rather than past the frame.
            let size = fit(text, rect.w - 8, Small::Overflow);
            centered(canvas, text, (middle, y), *color, size);
            y += SUMMARY_PITCH;
        }
        if self.heat_offered() {
            let chip = self.summary_chip(area);
            self.draw_mode_chip(canvas, chip);
            if self.heat_opened() && (self.steps / 15).is_multiple_of(2) {
                let at = (chip.x + chip.w + 4, chip.y + (chip.h - 7) / 2);
                label(canvas, "NEW", at, GREEN, Small::New);
            }
        }
        if let Some(color) = self.call_color() {
            let y = rect.y + SUMMARY_CALL_Y;
            centered(canvas, "TAP TO FLY AGAIN", (middle, y), color, 2);
        }
        // The page pips: the one shown lit.
        for i in 0..2 {
            let pip = Rect::new(middle - 8 + i * 10, rect.y + SUMMARY_PIPS_Y, 6, 3);
            let lit = i as usize == page;
            draw_cell(canvas, pip, lit.then_some((master::WHITE, master::WHITE)));
        }
    }

    /// The colour of the screen's call to start, if it shows now: white
    /// two thirds of the time, or gold and steady after a nudge.
    fn call_color(&self) -> Option<Rgb> {
        if self.nudged() {
            Some(GOLD)
        } else {
            ((self.steps / 30) % 3 != 2).then_some(WHITE)
        }
    }

    /// The mode chip at `chip`: the mode picked, and the half just
    /// tapped lit for `CHIP_FLASH_STEPS`.
    fn draw_mode_chip(&self, canvas: &mut Canvas, chip: Rect) {
        draw_box(canvas, chip, None);
        if let Some((left, at)) = self.chip_tap
            && self.steps < at + CHIP_FLASH_STEPS
        {
            // Inside the frame's two lines.
            let half = chip.w / 2 - 3;
            let x = if left {
                chip.x + 3
            } else {
                chip.x + chip.w / 2
            };
            canvas.fill_rect(Rect::new(x, chip.y + 3, half, chip.h - 6), CHIP_FLASH);
        }
        let text = self.mode_label();
        centered(canvas, &text, center(chip), self.mode_color(), 2);
    }

    /// The scale 2 lines of game over page `page`. Page 0: the best (or
    /// NEW BEST!), the gap to it (or the margin over it), how far the run
    /// got and a tip. Page 1: a medal earned (and how many more), the
    /// medal it came nearest to with the pilot's number for it, the next
    /// ship and the run's best chain.
    pub fn summary_page(&self, page: usize) -> Vec<(String, Rgb)> {
        let field = &self.field;
        let mut lines = Vec::new();
        if page == 0 {
            lines.extend(self.measure_lines());
            lines.extend(self.depth_lines());
            // The tip when the page has room: a run lost past zone 1
            // gives it up for the goal line.
            if lines.len() + self.summary_big().len() < SUMMARY_LINES {
                lines.push((self.summary_tip(), master::SKY));
            }
            return lines;
        }
        if self.seeded_run() {
            // No medals in a seeded run: none earned, none to chase.
            lines.push((SEEDED_NO_MEDALS.to_string(), master::SKY));
            lines.push((self.next_ship_line(), master::SKY));
            lines.push((format!("BEST CHAIN {}", field.chain.best), WHITE));
            return lines;
        }
        let earned: Vec<&Medal> = MEDALS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.run_medals & (1 << i) != 0)
            .map(|(_, medal)| medal)
            .collect();
        for medal in earned.iter().take(SUMMARY_MEDALS) {
            lines.push((format!("MEDAL {}", medal.name), GOLD));
        }
        match earned.len().saturating_sub(SUMMARY_MEDALS) {
            0 => {}
            1 => lines.push(("+1 MORE MEDAL".to_string(), GOLD)),
            more => lines.push((format!("+{more} MORE MEDALS"), GOLD)),
        }
        if let Some((medal, number)) = medals::nearest(&self.facts, self.progress.medals) {
            lines.push(("NEXT MEDAL:".to_string(), master::SKY));
            lines.push((medal.hint.to_string(), master::SKY));
            if let Some((you, of)) = number {
                let unit = if medal.name == "FAST BOSS" { " S" } else { "" };
                lines.push((format!("YOU: {you}{unit} OF {of}{unit}"), master::SKY));
            }
        }
        lines.push((self.next_ship_line(), master::SKY));
        lines.push((format!("BEST CHAIN {}", field.chain.best), WHITE));
        lines
    }

    /// Page 0's lines on how deep the run went: banked, where and for
    /// how much (`FIRST LIGHT` or `AT GATE 3`, `+60000 BONUS`); or lost, the zone
    /// and leg (`LOST IN ZONE 2-C`), and after a DIVE, that a loss pays
    /// no bank bonus (the stakes, learnt where they bit).
    pub fn depth_lines(&self) -> Vec<(String, Rgb)> {
        let field = &self.field;
        if let Some(bonus) = field.banked {
            let gate = field.gate.as_ref().map_or(field.zone(), |g| g.number);
            let place = match skyfire_core::zone::Rung::at(gate) {
                Some(rung) => (rung.label(), master::ORCHID),
                None => (format!("AT GATE {gate}"), GOLD),
            };
            return vec![place, (format!("+{bonus} BONUS"), GREEN)];
        }
        let mut lines = vec![(format!("LOST IN ZONE {}", self.sector_label()), WHITE)];
        if field.zone() > 1 {
            lines.push((DIVE_LOST.to_string(), master::SALMON));
        }
        // How near the next rung was (the goal gradient), short enough
        // for the box at scale 2.
        let (legs, rung) = map::legs_to_rung(field.zone(), field.zone_leg());
        let mut goal = map::legs_line(legs, rung);
        if goal.len() > SUMMARY_CHARS {
            goal = format!("{legs} TO {}", rung.label());
        }
        lines.push((goal, master::ORCHID));
        lines
    }

    /// Page 0's first lines: the run against its yardstick
    /// (`Game::yardstick`), or the wings it earned (round thirteen,
    /// decision 2 C).
    fn measure_lines(&self) -> Vec<(String, Rgb)> {
        let score = self.field.score;
        let best = |game: &Self| {
            if game.new_best {
                ("NEW BEST!".to_string(), GREEN)
            } else {
                // An assisted run's best is the assist best (decision 6).
                let mode = match (game.run_assist().is_some(), game.cadet_run()) {
                    (true, _) => "ASSIST ",
                    (false, true) => "CADET ",
                    (false, false) => "",
                };
                (format!("{mode}BEST {}", game.best), DIM)
            }
        };
        if self.seeded_run() {
            // Nothing kept, said where the best would be.
            return vec![
                (SEEDED_LINE.to_string(), master::SKY),
                (SEEDED_OVER_LINE.to_string(), master::SKY),
            ];
        }
        if self.rookie_days_over() {
            return vec![(WINGS_LINE.to_string(), GREEN), best(self)];
        }
        let yardstick = self.yardstick();
        match yardstick.mark {
            Mark::BareSet => vec![(BARE_SET_LINE.to_string(), GREEN), best(self)],
            Mark::Bare if yardstick.beaten => vec![
                (NEW_BARE_LINE.to_string(), GREEN),
                (by("BEATEN", score - yardstick.value), GREEN),
            ],
            Mark::Bare => vec![
                (format!("BARE BEST {}", yardstick.value), DIM),
                (by("MISSED", yardstick.value - score), GOLD),
            ],
            Mark::Best => {
                let mut lines = vec![best(self)];
                if self.new_best && self.old_best > 0 {
                    lines.push((by("BEATEN", score - self.old_best), GREEN));
                } else if !self.new_best && self.best > 0 {
                    let gap = self.best.saturating_sub(score);
                    lines.push((by("MISSED", gap), GOLD));
                }
                lines
            }
        }
    }

    /// Both game over pages' scale 2 lines, the run's first.
    #[cfg(test)]
    pub fn summary_lines(&self) -> Vec<(String, Rgb)> {
        let mut lines = self.summary_page(0);
        lines.extend(self.summary_page(1));
        lines
    }

    /// The mode chip's colour: CADET sky blue, NORMAL white, a heat
    /// salmon.
    fn mode_color(&self) -> Rgb {
        if self.hub.locked && self.phase == Phase::Ready {
            // A heat not yet open: dim, it never flies.
            return DIM;
        }
        match (self.cadet, self.heat) {
            (true, _) => master::SKY,
            (false, 0) => WHITE,
            _ => master::SALMON,
        }
    }

    /// One thing to try next, the first that applies: the rookie shields
    /// are over (the run that first reached `LAUNCH_SHIELD_SECTOR`);
    /// after a CADET clear NORMAL (at most two ships lost) or a lap losing
    /// one at most; CADET after two short runs at the normal pace, use
    /// the bombs the last ship died holding, keep a chain going, fly high
    /// for QUICK kills, or the nearest medal's hint.
    pub fn summary_tip(&self) -> String {
        let field = &self.field;
        if self.seeded_run() {
            return SEEDED_TIP.to_string();
        }
        if self.rookie_days_over() {
            return ROOKIE_DONE_TIP.to_string();
        }
        if self.cadet_graduated() {
            return "NOW TRY NORMAL".to_string();
        }
        if field.cadet_clear() {
            return CADET_NEXT_TIP.to_string();
        }
        if self.short_runs >= CADET_TIP_RUNS && !self.cadet_run() {
            return "TRY CADET".to_string();
        }
        if field.bombs > 0 {
            return "BOMBS CLEAR SHOTS".to_string();
        }
        if field.chain.best < CHAIN_TIP {
            return "KEEP KILLING: X2".to_string();
        }
        if !self.facts.quick {
            return format!("FLY HIGH: X{QUICK_MUL}");
        }
        medals::nearest(&self.facts, self.progress.medals)
            .map_or("BEAT YOUR BEST", |(medal, _)| medal.hint)
            .to_string()
    }

    /// The pause list's box title when it names `rows` items at most:
    /// `CARGO` when all are named, else how many of how many
    /// (`CARGO 3 OF 7`).
    pub(crate) fn cargo_title(&self, rows: usize) -> String {
        let title = match self.field.items.len() {
            held if held > rows => format!("CARGO {rows} OF {held}"),
            _ => "CARGO".to_string(),
        };
        // The scrap luck the cargo adds up to (round fourteen).
        match self.field.stats.salvage {
            0 => title,
            salvage => format!("{title}  SALVAGE {salvage}"),
        }
    }

    /// The pause screen's list: the synergies held first, newest first,
    /// then the items held, newest first, icon and name. While they fit
    /// in all but one row, each synergy has a row (sigil, gold name and
    /// what it does); more than that (two upright, three sideways) share
    /// one row as a grid of sigils and names ([`synergy_cell`]), so every
    /// synergy held reads and the newest item keeps its row.
    fn draw_build(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let items = &self.field.items;
        if items.is_empty() {
            return;
        }
        let rows = build_rows(layout);
        let formed: Vec<_> = self.held_synergies().into_iter().rev().collect();
        let compact = formed.len() > rows - 1;
        let synergy_rows = if compact { 1 } else { formed.len() };
        let item_rows = rows - synergy_rows;
        let shown = synergy_rows + items.len().min(item_rows);
        let rect = Self::build_rect(area, shown);
        draw_box(canvas, rect, Some(&self.cargo_title(item_rows)));
        let row_y = |i: usize| rect.y + 10 + i as i32 * BUILD_PITCH;
        if compact {
            for (i, &s) in formed.iter().take(SYNERGY_CELLS).enumerate() {
                let (sigil, name) = synergy_cell(rect, i);
                synergy::draw_sigil(canvas, s, (sigil.x, sigil.y), 1, area);
                label(canvas, s.name(), name, GOLD, Small::ItemLine);
            }
        } else {
            for (i, &s) in formed.iter().enumerate() {
                let y = row_y(i);
                synergy::draw_sigil(canvas, s, (rect.x + 10, y + 1), 1, area);
                let size = fit(s.name(), rect.w - 34, Small::Overflow);
                label(canvas, s.name(), (rect.x + 28, y), GOLD, size);
                let line = (rect.x + 28, y + BUILD_LINE);
                label(canvas, s.about(), line, master::SILVER, Small::ItemLine);
            }
        }
        for (i, &item) in items.iter().rev().take(item_rows).enumerate() {
            let y = row_y(synergy_rows + i);
            draw_icon(canvas, item, (rect.x + 10, y + 1), area);
            let info = item.info();
            let size = fit(info.name, rect.w - 34, Small::Overflow);
            label(canvas, info.name, (rect.x + 28, y), WHITE, size);
            let line = (rect.x + 28, y + BUILD_LINE);
            label(canvas, info.flavour, line, master::SILVER, Small::ItemLine);
        }
    }

    /// A banner on a band across the field at `y`: in the sector's hull
    /// colours (with its station's name, or what the sector holds, under
    /// SECTOR n), or hazard stripes for WARNING. The band opens out from
    /// the middle.
    fn draw_banner(
        &self,
        canvas: &mut Canvas,
        area: Rect,
        (text, y): (&str, i32),
        more: Option<&str>,
        age: u64,
    ) {
        let warning = text == "WARNING";
        // The SURGE warning (round seventeen, 2.4) wears WARNING's plate
        // and blink: both are a fight's alerts.
        let alert = warning || text == banners::SURGE_WORD;
        let item = banner_item(text);
        let formed = synergy::from_banner(text);
        let second = self.second_line(text, more);
        let height = if second.is_some() { 44 } else { 26 };
        // A warden's warning: WARDEN on a plate narrower than a boss's.
        let shown = self.banner_text(text);
        let area_band = if warning && shown != text && second.is_none() {
            let w = plate::WARDEN_BAND_W;
            Rect::new(area.x + (area.w - w) / 2, area.y, w, area.h)
        } else {
            area
        };
        let (band, open) = banner::opening(area_band, y, height, age, banners::GROW);
        band_said(band);
        let middle = area.x + area.w / 2;
        let plate = if alert {
            &cast_ramps::PLATE_WARNING
        } else if item.is_some() || formed.is_some() {
            &cast_ramps::PLATE_ITEM
        } else {
            &cast_ramps::PLATE_PLAIN
        };
        framed_plate(canvas, band, plate, self.steps as i32 / 2, area);
        if !open {
            return;
        }
        // WARNING blinks; a twist under it stays steady to be read.
        if let Some(formed) = formed {
            // A synergy: its name between two sigils.
            self.draw_synergy_title(canvas, formed, (middle, band.y + TITLE_LINE), area);
        } else if !(alert && (self.steps / 10) % 2 == 1) {
            let color = if alert { master::WHITE } else { master::GOLD };
            title(canvas, shown, (middle, band.y + TITLE_LINE), color, 2);
        }
        if let Some(second) = second {
            centered(canvas, second, (middle, band.y + SECOND_LINE), WHITE, 2);
        }
    }

    /// A banner's second line: under SECTOR n its station's name (or
    /// what the sector holds), under an item what it does, under merged
    /// records `more`.
    pub(crate) fn second_line<'a>(&self, text: &str, more: Option<&'a str>) -> Option<&'a str> {
        if text == "WARNING" {
            // A champion's warning names it and its tint, known from the
            // lit beacon before it spawns; a lap's twist, rarer, keeps
            // the line.
            if self.warning_twist.is_none()
                && self.field.is_final()
                && !self.warden_coming()
                && let Some(tint) = self.champion_tint()
            {
                return Some(plate::champion_line(tint));
            }
            return self.warning_twist;
        }
        if text == "ESCAPED" {
            // Round seventeen, 2.2: an escape pays the share destroyed.
            let share = self
                .boss_ends
                .iter()
                .rev()
                .find(|(end, _)| end.escaped)
                .map_or(0, |(end, _)| end.share_tenths);
            return Some(plate::escaped_line(share));
        }
        if text == self.sector_name() {
            // A helped launch says how many ships start shielded (round
            // sixteen, 2.3), under the first title of zone 1.
            if self.field.zone() == 1
                && self.field.zone_leg() == 1
                && self.field.helped()
                && let Some(&line) = assist::SHIELDED_LINES.get(self.field.help_ships() as usize)
                && !line.is_empty()
            {
                return Some(line);
            }
            // A lap's first title tells the twist that meets its waves.
            if self.field.zone_leg() == 1
                && let Some(twist) = lap_twist(self.field.zone(), &WAVE_TWISTS)
            {
                return Some(twist);
            }
            return Some(match self.field.node {
                Node::Normal => self.field.theme().name(),
                Node::Beacon => map::BEACON_LIT_LINE,
                node => node.name(),
            });
        }
        // In a fight a kept item's plate names it alone (round
        // thirteen, D2 B).
        let one_line = self
            .banners
            .live
            .as_ref()
            .is_some_and(|live| live.message.text == text && live.message.lines == 1);
        // A synergy says what it does under its name (alone in a fight,
        // as an item).
        if let Some(formed) = synergy::from_banner(text) {
            return (!one_line).then_some(formed.about());
        }
        banner_item(text)
            .filter(|_| !one_line)
            .map(|item| item.info().flavour)
            .or(more)
    }

    /// Where a fight banner's words stand on the field (field px): its
    /// title line, then its second line (empty if none), each as wide
    /// as its text at scale 2.
    pub(crate) fn banner_words(&self, text: &str, more: Option<&str>) -> [Rect; 2] {
        let line = |words: &str, middle: i32| {
            let (w, h) = pixelfont::text_size(words, 2);
            Rect::new((FIELD_W as i32 - w) / 2, BANNER_Y + middle - h / 2, w, h)
        };
        let second = self.second_line(text, more);
        [
            line(self.banner_text(text), TITLE_LINE),
            second.map_or(Rect::new(0, 0, 0, 0), |s| line(s, SECOND_LINE)),
        ]
    }

    /// The exit beacon of a dock or a salvage, blinking, with LEAVE on
    /// its side away from the ship: beside it while the ship is above (as
    /// after a boss), over it otherwise, so the label never hides the
    /// ship and stays off the foot's status line.
    fn draw_exit(&self, canvas: &mut Canvas, layout: &Layout) {
        if !self.field.exit_open() {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(EXIT);
        let frame = ((self.steps / 10) % 2) as usize;
        let k = canvas.scale();
        if retro8::on(canvas) {
            retro8::cast::draw_exit_beacon(canvas, (x - 8, y - 8), frame, area);
        } else {
            let art = RampSprite::new(&crate::sprites::hibit_scene::EXIT_BEACON[frame]);
            let inks = scene_ramps::EXIT_BEACON;
            let at = ((x - 8) * k, (y - 8) * k);
            art.draw_keyed(canvas, at, &inks, Look::PLAIN, palette::KEYLINE, area);
        }
        // Over the beacon while the ship is below it; under it would
        // sit on the foot's status line, so beside it then, on the side
        // away from the ship.
        let at = if self.field.ship.y < EXIT.1 {
            let away = if self.field.ship.x < EXIT.0 { 1 } else { -1 };
            (x + away * LEAVE_BESIDE, y)
        } else {
            (x, y - 17)
        };
        outlined(canvas, "LEAVE", at, master::LIME, master::BLACK, 2, area);
    }

    /// The legend's first page: what marked enemies drop, the three gun
    /// pods on one line.
    fn draw_drops_legend(&self, canvas: &mut Canvas, area: Rect, (x, mut y): (i32, i32)) {
        let frame = ((self.steps / 8) % 2) as usize;
        let marked = cast_ramps::marked(cast_ramps::DART);
        let k = canvas.scale();
        let dart = RampSprite::new(&hibit_cast::DART[frame]);
        if retro8::on(canvas) {
            retro8::cast::draw_marked_dart(canvas, (x - 1, y), self.steps, area);
        } else {
            dart.draw(canvas, ((x - 1) * k, y * k), &marked, Look::PLAIN, area);
        }
        let half = ITEM_SIZE as i32 / 2;
        for (i, text) in drops_legend().iter().enumerate() {
            let mut indent = LEGEND_TEXT;
            match i {
                0 => {}
                1 => {
                    for (k, family) in Family::ALL.into_iter().enumerate() {
                        let at = (x + half + k as i32 * LEGEND_POD_PITCH, y + half);
                        self.draw_item(canvas, area, Pickup::Gun(family), at);
                    }
                    indent += 2 * LEGEND_POD_PITCH;
                }
                _ => {
                    let item = [Pickup::Shield, Pickup::Bomb][i - 2];
                    self.draw_item(canvas, area, item, (x + half, y + half));
                }
            }
            legend_line(canvas, text, (x + indent - LEGEND_TEXT, y), area);
            y += if i == 0 { 22 } else { 18 };
        }
    }
}

/// A legend line after its icon (16 px wide at `at`), big and outlined.
fn legend_line(canvas: &mut Canvas, text: &str, (x, y): (i32, i32), area: Rect) {
    let width = pixelfont::text_size(text, 2).0;
    let at = (x + LEGEND_TEXT + width / 2, y + 6);
    outlined(canvas, text, at, WHITE, master::BLACK, 2, area);
}

/// A game over margin line, `BEATEN BY 12300` or `MISSED BY 86350`; in
/// thousands (`MISSED BY 864197K`) when the points would not fit the box.
fn by(words: &str, points: u64) -> String {
    match points {
        0..100_000_000 => format!("{words} BY {points}"),
        _ => format!("{words} BY {}K", points / 1_000),
    }
}

/// The legend's text (on the hangar's BRIEFING board) starts this far
/// right of its icons.
pub const LEGEND_TEXT: i32 = 22;
/// The drops page's three gun pods sit this far apart on their line,
/// its text after the last.
pub const LEGEND_POD_PITCH: i32 = 14;
/// The legend turns its page every this many steps (4 s): drops and
/// pickups, then the chain.
pub const LEGEND_PAGE_STEPS: u64 = 240;

/// The legend's page at step `steps`: 0 the drops, 1 the chain.
pub fn legend_page(steps: u64) -> usize {
    ((steps / LEGEND_PAGE_STEPS) % 2) as usize
}

/// The drops page's lines, each after its icon: a marked enemy, the
/// three gun pods (F, R and H: a new gun, or the one held a level up),
/// the shield and the bomb.
pub fn drops_legend() -> [&'static str; 4] {
    [
        "GOLD ONES DROP",
        "GUN: NEW OR UP",
        "TAKES A HIT",
        "ONE MORE BOMB",
    ]
}

/// The chain page's lines, each after its icon.
pub fn chain_legend() -> [String; 4] {
    [
        "CHAIN: X2 X3 X5".to_string(),
        format!("HIGH: QUICK X{QUICK_MUL}"),
        "LOW: GAUGE BURNS".to_string(),
        "RED SKY: DANGER".to_string(),
    ]
}

/// The legend's second page: the chain's tiers, the QUICK line, the
/// burning gauge and the fury sky, an icon each (16 px wide).
fn draw_chain_legend(canvas: &mut Canvas, area: Rect, (x, mut y): (i32, i32)) {
    for (i, text) in chain_legend().iter().enumerate() {
        let mid = y + 6;
        match i {
            0 => {
                for (k, color) in [master::GREEN, GOLD, master::SCARLET]
                    .into_iter()
                    .enumerate()
                {
                    fill(
                        canvas,
                        Rect::new(x + 6 * k as i32, mid - 1, 5, 3),
                        area,
                        color,
                    );
                }
            }
            1 => {
                for dx in (0..16).step_by((QUICK_DASH + QUICK_GAP) as usize) {
                    fill(
                        canvas,
                        Rect::new(x + dx, mid, QUICK_DASH, 1),
                        area,
                        master::BROWN,
                    );
                }
                fill(canvas, Rect::new(x - 3, mid, 2, 1), area, GOLD);
            }
            2 => fill(canvas, Rect::new(x, mid - 1, 16, 3), area, master::SCARLET),
            _ => {
                let swatch = Rect::new(x, mid - 5, 16, 10);
                fill(canvas, swatch, area, palette::SKIES[3].core);
                dither(canvas, swatch, Dither::Half, palette::SKIES[3].edge, area);
            }
        }
        legend_line(canvas, text, (x, y), area);
        y += if i == 0 { 22 } else { 18 };
    }
}

/// Every kind of enemy, for tests: the first seven, then round
/// sixteen's late kinds.
#[cfg(test)]
pub const KINDS: [Kind; 9] = [
    Kind::Dart,
    Kind::Sweeper,
    Kind::Gunship,
    Kind::Turret,
    Kind::Freighter,
    Kind::Layer,
    Kind::Hunter,
    Kind::Stacker,
    Kind::Waller,
];

/// Every route node, in the hangar CHART's order.
pub const NODES: [Node; 8] = [
    Node::Normal,
    Node::Hard,
    Node::Nest,
    Node::Treasure,
    Node::Shop,
    Node::Derelict,
    Node::Repair,
    Node::Boss,
];

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        (
            "BLAST",
            sandbox_ui::pixel::blast::BLAST
                .iter()
                .map(|f| &f[..])
                .collect(),
        ),
        ("POD", vec![&POD[..]]),
    ]
}

/// The HUD box that shows the depth multiplier and the fractures held
/// (round sixteen), where a layout has one.
pub const DEPTH_BOX: &str = "DEPTH";
/// A fracture's sigil at scale 1: 12 logical px square (the art
/// track's `SIGIL_FINE`, 24 fine px). The HUD draws it at scale 1, the
/// gate's cards at [`CARD_SIGIL_SCALE`].
pub const FRACTURE_MARK: i32 = crate::sprites::hibit_marks::SIGIL_FINE.0 / RENDER_SCALE;
pub const CARD_SIGIL_SCALE: i32 = 2;
/// A held fracture's place in the upright DEPTH strip: its sigil (rank
/// pips and all), this far from the next.
pub const FRACTURE_MARK_PITCH: i32 = 20;

/// A rank as the cards say it: I, II, III.
pub fn roman(rank: u8) -> &'static str {
    match rank {
        0 | 1 => "I",
        2 => "II",
        _ => "III",
    }
}

/// `fracture`'s sigil at `rank` (0: a bare plate, offered not held),
/// [`FRACTURE_MARK`] x `scale` px square with its rank pips, its logical
/// top left at `at`.
pub(crate) fn draw_fracture_sigil(
    canvas: &mut Canvas,
    fracture: Fracture,
    rank: u8,
    at: (i32, i32),
    scale: i32,
    area: Rect,
) {
    let sigil = crate::sprites::hibit_marks::fracture_sigil(fracture, rank);
    if retro8::on(canvas) {
        return retro8::screens::sigil(canvas, &sigil, at, scale, area);
    }
    sigil.draw(canvas, at, scale, area)
}

/// The rows free inside a titled box `rect`: from under its title (cut
/// into the top edge) to its inner frame line, exclusive.
pub(crate) fn depth_room(rect: Rect) -> (i32, i32) {
    let (_, title_h) = pixelfont::text_size(DEPTH_BOX, 1);
    (rect.y - 3 + title_h, rect.y + rect.h - 3)
}

/// A held fracture on the HUD: its sigil at scale 1, the rank in its
/// pips.
fn draw_fracture_mark(
    canvas: &mut Canvas,
    fracture: Fracture,
    rank: u8,
    at: (i32, i32),
    area: Rect,
) {
    draw_fracture_sigil(canvas, fracture, rank, at, 1, area);
    #[cfg(test)]
    log::with(|log| {
        let rect = Rect::new(at.0, at.1, FRACTURE_MARK, FRACTURE_MARK);
        log.marks.push((fracture, rank, rect));
    });
}

/// What a draw said, for the tests: every line of text and the boxes
/// it was said on ([`log::record`]).
#[cfg(test)]
pub mod log {
    use super::{Rect, Rgb, Size};
    use skyfire_core::{Fracture, Synergy};
    use std::cell::RefCell;

    /// A line of text as drawn.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Said {
        pub text: String,
        pub size: Size,
        pub color: Rgb,
        /// Drawn with a black outline (over the field).
        pub outlined: bool,
        pub rect: Rect,
    }

    /// Everything a draw said, and the boxes (black inside) and banner
    /// bands it said it on.
    #[derive(Clone, Debug, Default)]
    pub struct Log {
        pub said: Vec<Said>,
        pub boxes: Vec<Rect>,
        pub bands: Vec<Rect>,
        /// Meter cells and pips, lit or empty.
        pub cells: Vec<(Rect, bool)>,
        /// Frames and rings: their outer rect and line width.
        pub frames: Vec<(Rect, i32)>,
        /// Black plates cut into a frame (a lintel): the frame's lines
        /// stop under them.
        pub cuts: Vec<Rect>,
        /// Held fractures' sigils on the HUD: which, its rank, where.
        pub marks: Vec<(Fracture, u8, Rect)>,
        /// ASSIST tags drawn.
        pub tags: Vec<Rect>,
        /// Champion marks drawn: where, and whether dim (may come).
        pub champions: Vec<(Rect, bool)>,
        /// NO-HIT lamps drawn on the boss plate: where, and whether lit.
        pub lamps: Vec<(Rect, bool)>,
        /// Armour pips drawn on the boss plate.
        pub pips: Vec<Rect>,
        /// The map's link rows drawn (each clipped to where it shows).
        pub links: Vec<Rect>,
        /// Synergy sigils drawn: which, and where.
        pub synergies: Vec<(Synergy, Rect)>,
        /// WALLER gap marks drawn: each bracket's bar, and its ink.
        pub wall_marks: Vec<(Rect, Rgb)>,
        /// SURGE warning bands drawn (logical px).
        pub surge_bands: Vec<Rect>,
        /// Hi-bit art the retro8 look found no twin for (its first
        /// row): drawn as nothing (`retro8::twin_at`).
        pub untwinned: Vec<String>,
    }

    thread_local! {
        static LOG: RefCell<Option<Log>> = const { RefCell::new(None) };
    }

    /// What `draw` says while it runs.
    pub fn record(draw: impl FnOnce()) -> Log {
        LOG.with(|log| *log.borrow_mut() = Some(Log::default()));
        draw();
        LOG.with(|log| log.borrow_mut().take()).unwrap_or_default()
    }

    pub(super) fn with(add: impl FnOnce(&mut Log)) {
        LOG.with(|log| {
            if let Some(log) = log.borrow_mut().as_mut() {
                add(log);
            }
        });
    }
}
