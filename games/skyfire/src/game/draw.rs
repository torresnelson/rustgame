//! Drawing Skyfire: the space backdrop, the station floor, everything
//! that flies, the effects (the actives' pulse, beam, decoy and slowed
//! sky among them), the HUD and the screens. Sprites and tiles
//! come from `sprites`, their colours from `palette`, the shared pieces
//! (sprite drawing, explosions, banners, the logo) from `sandbox_ui::pixel`;
//! everything on the field is clipped to it.

use super::*;
use crate::palette::cast_ramps;
use crate::palette::{self, Palette};
use crate::sprites::hibit_cast;
use crate::sprites::{
    BEACON, BOSS, CARRIER, CARRIER_BARRELS, CARRIER_BARRELS_AT, CARRIER_HOLES, CARRIER_PORTS,
    CORE_COLLAR, CORE_COLLAR_AT, CORE_EMITTER, CORE_EMITTER_AT, ELITE_PIP, FLAME, HOLE, HOLES,
    HOUND_SIDE, HOUND_SLANT, HOUND_UP, LANCER, LANCER_CROWN, LANCER_CROWN_AT, LANCER_HOLES,
    LANCER_PORTS, NODE_DERELICT, NODE_FINAL, NODE_HARD, NODE_NEST, NODE_PATROL, NODE_REPAIR,
    NODE_SHOP, NODE_TREASURE, PELLET, POD, PORT, PORTS, SHIP, SHIP_BANK, TILE_BEACON, TILE_BOTTOM,
    TILE_BOTTOM_LEFT, TILE_BOTTOM_RIGHT, TILE_CORE, TILE_DISH, TILE_DOCK, TILE_GIRDER, TILE_GRATE,
    TILE_HATCH, TILE_LEFT, TILE_MAST, TILE_PANEL_BL, TILE_PANEL_BR, TILE_PANEL_TL, TILE_PANEL_TR,
    TILE_PIPE, TILE_RIGHT, TILE_TANK, TILE_TOP, TILE_TOP_LEFT, TILE_TOP_RIGHT, TILE_VENT,
    TILE_WINDOW, Tile as Art,
};
use sandbox_ui::Canvas;
use sandbox_ui::canvas::Level;
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::fine::{Art as RampArt, RampSprite};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::ramp::Inks;
use sandbox_ui::pixel::{Burst, Dither, Look, Sprite, banner, dither, fill, hash, logo, ring};
use sandbox_ui::widgets::{self, BOX_BLUE, DIM, GOLD, GREEN, WHITE, center, draw_sound_button};
use skyfire_core::items::PEDESTAL_Y;
use skyfire_core::{
    BOMB_STEPS, Boss, BossKind, CHAIN_MAX_MUL, CHAIN_STEPS, DANGER_MAX, DOCK_STEPS, EXIT, Enemy,
    FULL_STOCK_POINTS, Family, ITEM_POINTS, ITEM_SIZE, Item, Kind, Leg, MAX_LEVEL, Node, POP_STEPS,
    PULSE_RADIUS, PULSE_STEPS, Pedestal, Pickup, QUICK_LINE, QUICK_MUL, ROUTE_WAIT, RUN_STAGES,
    Shot, TILE, Tile, ZONE_LEGS,
};
use std::f32::consts::TAU;

/// Fine pixels per logical pixel, each way: Skyfire draws its hi-bit art
/// at twice the density of its 240 x 320 field (layouts, hit boxes,
/// touch targets and text sizes stay in logical pixels).
pub const RENDER_SCALE: i32 = 2;

pub(crate) mod map;
pub(crate) mod wall;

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
}

/// How big a line of text is drawn: a scale, or scale 1 for a [`Small`]
/// reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Scale(i32),
    Small(Small),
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
            Size::Small(_) => 1,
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

/// A hi-bit panel (the shape of `widgets::draw_box`): a two-step sky
/// fill, [`panel_frame`], the title cut into the top edge; noted.
pub(crate) fn draw_box(canvas: &mut Canvas, rect: Rect, name: Option<&str>) {
    sandbox_ui::pixel::paint::row_gradient(canvas, rect, &cast_ramps::PANEL, rect);
    panel_frame(canvas, rect);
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
                canvas.fill_fine(Rect::new(start, y, x - start, 1), cast_ramps::VALUE_FOOT);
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
    let rect = widgets::title(canvas, text, at, color, size.scale());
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
/// The fighter's shadow falls this far right and down.
const SHADOW: (i32, i32) = (6, 9);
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
/// and white MEDAL also part by colour: CLEAN SECTOR fits just so).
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
    sandbox_ui::pixel::paint::row_gradient(canvas, band, &plate.body, area);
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
/// A medal won at a clear is a row of the tally (decision 2 A): its
/// name in gold, this in white; at most `TALLY_MEDALS` rows (the box
/// then ends at field y 298, above the upright field's item row).
pub(crate) const TALLY_MEDAL: &str = "MEDAL";
pub(crate) const TALLY_MEDALS: usize = 4;
/// The DANGER meter's cells towards the next level.
const DANGER_CELLS: i32 = 5;

/// The colour of danger level `d` (as shown, late levels included):
/// green, gold from 4, scarlet from 7, magenta past the table's 10.
fn danger_color(d: u32) -> Rgb {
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
#[cfg(test)]
pub const SUMMARY_LINES: usize = 7;
/// The longest line on a page: 18 characters at scale 2 fill the box.
#[cfg(test)]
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
const POINTS_SHOWN: u32 = 200;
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
pub fn node_icon(node: Node) -> &'static [&'static str; 16] {
    match node {
        Node::Normal => &NODE_PATROL,
        Node::Hard => &NODE_HARD,
        Node::Nest => &NODE_NEST,
        Node::Treasure => &NODE_TREASURE,
        Node::Shop => &NODE_SHOP,
        Node::Derelict => &NODE_DERELICT,
        Node::Repair => &NODE_REPAIR,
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
        Node::Boss => "THE BOSS",
    }
}

/// Draw a HUD icon (hi-bit, 14 x 14 fine) with its top-left at `at`
/// (logical pixels).
fn draw_hud_icon(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), inks: &Inks, area: Rect) {
    let k = canvas.scale();
    RampSprite::new(rows).draw(canvas, (x * k, y * k), inks, Look::PLAIN, area);
}

/// Draw an item's icon with its top-left at `at` (field pixels).
fn draw_icon(canvas: &mut Canvas, item: Item, (x, y): (i32, i32), area: Rect) {
    let (rows, inks) = item_icon(item);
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
    let art = RampSprite::new(rows);
    let k = canvas.scale();
    let at = art.centred_at((x * k, y * k), Look::PLAIN);
    art.draw_keyed(canvas, at, inks, Look::PLAIN, palette::KEYLINE, area);
}

/// A station tile's art and whether it takes the glow sub-palette.
pub fn tile_art(tile: Tile, theme: Theme) -> Option<(&'static Art, bool)> {
    let art = match tile {
        Tile::Space => return None,
        Tile::Top => &TILE_TOP,
        Tile::Bottom => &TILE_BOTTOM,
        Tile::Left => &TILE_LEFT,
        Tile::Right => &TILE_RIGHT,
        Tile::TopLeft => &TILE_TOP_LEFT,
        Tile::TopRight => &TILE_TOP_RIGHT,
        Tile::BottomLeft => &TILE_BOTTOM_LEFT,
        Tile::BottomRight => &TILE_BOTTOM_RIGHT,
        Tile::PanelTopLeft => &TILE_PANEL_TL,
        Tile::PanelTopRight => &TILE_PANEL_TR,
        Tile::PanelBottomLeft => &TILE_PANEL_BL,
        Tile::PanelBottomRight => &TILE_PANEL_BR,
        Tile::Window => return Some((&TILE_WINDOW, true)),
        Tile::Vent => &TILE_VENT,
        Tile::Hatch => &TILE_HATCH,
        Tile::Grate => &TILE_GRATE,
        Tile::Special => match theme {
            Theme::Outpost => &TILE_DISH,
            Theme::Refinery => return Some((&TILE_TANK, true)),
            Theme::Fortress => return Some((&TILE_CORE, true)),
        },
        Tile::Girder => &TILE_GIRDER,
        Tile::Dock => &TILE_DOCK,
        Tile::Pipe => &TILE_PIPE,
        Tile::Mast => &TILE_MAST,
        Tile::Beacon => return Some((&TILE_BEACON, true)),
    };
    Some((art, false))
}

/// A hi-bit sprite's two frames.
type Frames = [RampSprite<'static>; 2];

/// Two `const` frames of ramp art as sprites.
fn frames<const H: usize>(art: &'static [[&'static str; H]; 2]) -> Frames {
    [RampSprite::new(&art[0]), RampSprite::new(&art[1])]
}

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
    }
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

/// A mine centred on `(x, y)` (field pixels), keyed, its core blinking
/// every 12 steps: a spiked square, never round (round and small is a
/// bullet, rule B3).
fn draw_mine(canvas: &mut Canvas, (x, y): (i32, i32), steps: u64, area: Rect) {
    let blink = ((steps / 12) % 2) as usize;
    let mine = RampSprite::new(&hibit_cast::MINE[blink]);
    let k = canvas.scale();
    let at = mine.centred_at((x * k, y * k), Look::PLAIN);
    mine.draw_keyed(
        canvas,
        at,
        &cast_ramps::MINE,
        Look::PLAIN,
        palette::KEYLINE,
        area,
    );
}

/// A gun port or burning hole, from a boss's top-left.
type Spots = &'static [(i32, i32)];

/// A boss's art, gun ports and burning holes (the first three below two
/// thirds of its health, the rest below one third), by kind.
/// A second-form part's closed and open frames.
pub type Mk2Frames = [&'static [&'static str]; 2];

/// A boss's second-form part on lap `lap`: its closed and open frames
/// and where it goes from the boss's top-left (`None` on lap 1).
pub fn mk2_part(kind: BossKind, lap: u32) -> Option<(Mk2Frames, (i32, i32))> {
    if lap < skyfire_core::SECOND_FORM_ZONE {
        return None;
    }
    Some(match kind {
        BossKind::Core => ([&CORE_COLLAR[0], &CORE_COLLAR[1]], CORE_COLLAR_AT),
        BossKind::Carrier => (
            [&CARRIER_BARRELS[0], &CARRIER_BARRELS[1]],
            CARRIER_BARRELS_AT,
        ),
        BossKind::Lancer => ([&LANCER_CROWN[0], &LANCER_CROWN[1]], LANCER_CROWN_AT),
    })
}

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

pub fn boss_art(kind: BossKind) -> (&'static [&'static str], Spots, Spots) {
    match kind {
        BossKind::Core => (&BOSS, &PORTS, &HOLES),
        BossKind::Carrier => (&CARRIER, &CARRIER_PORTS, &CARRIER_HOLES),
        BossKind::Lancer => (&LANCER, &LANCER_PORTS, &LANCER_HOLES),
    }
}

/// How long a blast lasts: big ones (gunships, bosses, the ship) twice
/// as long, as in the rules.
fn blast_steps(big: bool) -> u32 {
    if big { 2 * POP_STEPS } else { POP_STEPS }
}

/// A player shot centred on `(x, y)`, in its gun's look: the FAN (and
/// any shot no gun fired) twin gold bolts, or one bolt as wide as a wider
/// shot; the RAY one long blue bolt with a black keyline down both
/// sides; the HOUND a silver chevron pointing where it flies, keyed. The
/// keylines keep the RAY and the HOUND 3:1 off every station deck. None
/// in a pellet's hues (`palette::PELLET_HUES`).
pub(crate) fn draw_shot(canvas: &mut Canvas, shot: &Shot, (x, y): (i32, i32), area: Rect) {
    let family = shot.family();
    let colors = palette::shot(family);
    if family == Some(Family::Hound) {
        let (rows, look) = hound_look(shot.vx, shot.vy);
        let sprite = Sprite::new(rows);
        let (w, h) = sprite.size();
        let at = (x - w / 2, y - h / 2);
        sprite.draw_keyed_as(canvas, at, &colors, look, palette::KEYLINE, area);
        return;
    }
    let (w, h) = (shot.w.round() as i32, shot.h.round() as i32);
    // Light tips, mid bodies, dark tails.
    let bolts = if w == 2 && family != Some(Family::Ray) {
        [(x - 1, 1), (x + 1, 1)]
    } else {
        [(x - w / 2, w), (x, 0)]
    };
    let (top, end) = (y - h / 2, h / 4);
    let body = h - 2 * end;
    if family == Some(Family::Ray) {
        // The keyline beside the body and round the tail (the white tip
        // reads on its own).
        let (left, width) = bolts[0];
        let keyed = Rect::new(left - 1, top + end, width + 2, h - end + 1);
        fill(canvas, keyed, area, palette::KEYLINE);
    }
    for (left, width) in bolts.into_iter().filter(|b| b.1 > 0) {
        fill(canvas, Rect::new(left, top, width, end), area, colors[2]);
        let middle = Rect::new(left, top + end, width, body);
        fill(canvas, middle, area, colors[1]);
        let tail = Rect::new(left, top + end + body, width, end);
        fill(canvas, tail, area, colors[0]);
    }
}

/// Whether field point `(x, y)` is on `rect` or within 4 px of it: a
/// plated hit's spark lands on the enemy's edge.
fn near(rect: skyfire_core::FRect, (x, y): (f32, f32)) -> bool {
    let m = 4.0;
    x >= rect.x - m && x <= rect.x + rect.w + m && y >= rect.y - m && y <= rect.y + rect.h + m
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

/// An explosion `age` steps old centred on `at`: big ones twice the
/// size, `seed` setting the debris angles.
fn blast(canvas: &mut Canvas, at: (i32, i32), age: u32, big: bool, seed: i64, area: Rect) {
    let burst = Burst {
        center: at,
        age,
        steps: blast_steps(big),
        scale: if big { 2 } else { 1 },
        speed: if big { 1.2 } else { 1.3 },
        seed,
    };
    FIRE.draw(canvas, burst, area);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.set_scale(RENDER_SCALE);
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
            let seeded = self.seeded_run();
            // A seeded run keeps no best: its BEST box shows the code,
            // and upright (no BEST box) the SCORE box says SEEDED.
            let title = match name {
                "BEST" | "SCORE" if seeded && Self::seeded_box(layout) == name => SEEDED_LINE,
                _ => name,
            };
            draw_box(canvas, rect, Some(title));
            if name == "SCORE" {
                self.draw_depth(canvas, rect, title);
            }
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score.to_string(),
                "BEST" if seeded => self.run_code().spaced(),
                "BEST" => self.best.to_string(),
                "ZONE" => {
                    self.draw_legs(canvas, rect);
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
        self.draw_field(canvas, layout);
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

    /// The CARGO box: every item held, in the order taken.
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

    /// The depth multiplier beside the SCORE box's title, green, from
    /// zone 2 (`SCORE X1.25`): every point is worth that much more.
    fn draw_depth(&self, canvas: &mut Canvas, rect: Rect, title: &str) {
        let zone = self.field.zone();
        if zone < 2 {
            return;
        }
        let mul = skyfire_core::zone::depth_label(zone);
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
    /// none.
    fn draw_points(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        if let Some((x, y, step)) = self.bonus
            && self.steps.saturating_sub(step) < BONUS_STEPS
        {
            // A pod that paid points instead: `+500` rising off the ship.
            let age = (self.steps - step) as u32;
            let (x, y) = layout.to_canvas((x, y));
            let rise = (POINTS_RISE * age / BONUS_STEPS as u32) as i32;
            let text = format!("+{ITEM_POINTS}");
            let at = (x, y - 12 - rise);
            outlined(canvas, &text, at, GOLD, master::BLACK, Small::Points, area);
        }
        for pop in &self.field.pops {
            if pop.full {
                // A ship earned with the stock full pays points instead.
                let (x, y) = layout.to_canvas((pop.x, pop.y));
                let age = (2 * POP_STEPS).saturating_sub(pop.steps);
                let y = y - 16 - (POINTS_RISE * age / POP_STEPS) as i32;
                outlined(
                    canvas,
                    "FULL",
                    (x, y - 9),
                    master::SKY,
                    master::BLACK,
                    Small::Points,
                    area,
                );
                let text = format!("+{FULL_STOCK_POINTS}");
                outlined(
                    canvas,
                    &text,
                    (x, y),
                    GOLD,
                    master::BLACK,
                    Small::Points,
                    area,
                );
                continue;
            }
            let shown = pop.points >= POINTS_SHOWN || pop.mul >= 2 || pop.quick;
            if pop.points == 0 || !shown {
                continue;
            }
            let (x, y) = layout.to_canvas((pop.x, pop.y));
            let age = POP_STEPS - pop.steps.min(POP_STEPS);
            let y = y - 12 - (POINTS_RISE * age / POP_STEPS) as i32;
            let color = if pop.mul >= 2 { GOLD } else { WHITE };
            let text = pop.points.to_string();
            outlined(
                canvas,
                &text,
                (x, y),
                color,
                master::BLACK,
                Small::Points,
                area,
            );
            if pop.quick {
                outlined(
                    canvas,
                    "QUICK",
                    inside_walls("QUICK", Small::Points, (x, y - 9), area),
                    master::LIME,
                    master::BLACK,
                    Small::Points,
                    area,
                );
            }
        }
        // A wipe: WIPE rises off the formation's last kill.
        if let (Some(wipe), Some(age)) = (self.wipe, self.wipe_age(WIPE_POP_STEPS)) {
            let (x, y) = layout.to_canvas((wipe.x, wipe.y));
            let rise = (POINTS_RISE as u64 * age / WIPE_POP_STEPS) as i32;
            let at = inside_walls(WIPE_WORD, Small::Points, (x, y - 20 - rise), area);
            outlined(
                canvas,
                WIPE_WORD,
                at,
                master::SKY,
                master::BLACK,
                Small::Points,
                area,
            );
        }
        // QUICK held where its points rose to, after they go.
        for &(x, y, _) in &self.quick_echoes {
            let (x, y) = layout.to_canvas((x, y));
            let rise = (POINTS_RISE * (POP_STEPS - 1) / POP_STEPS) as i32;
            let at = inside_walls("QUICK", Small::Points, (x, y - 12 - rise - 9), area);
            outlined(
                canvas,
                "QUICK",
                at,
                master::LIME,
                master::BLACK,
                Small::Points,
                area,
            );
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

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let frame = Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8);
        draw_box(canvas, frame, None);
        let field = &self.field;
        // A bomb flashes the whole sky, then fades through blue; time
        // slowed by the dilator tints it.
        let flash = BOMB_STEPS - field.bomb_steps;
        let calm = if field.dilate > 0 {
            master::MIDNIGHT
        } else {
            master::SPACE
        };
        let sky = match flash {
            _ if field.bomb_steps == 0 => calm,
            0..=1 => master::WHITE,
            2..=3 => master::SKY,
            4..=5 => master::AZURE,
            _ => calm,
        };
        fill(canvas, area, area, sky);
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
        backdrop::draw(canvas, area, flight, planet, self.skies(), title);
        self.draw_station(canvas, layout);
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
        for pod in &field.pedestals {
            self.draw_pedestal(canvas, layout, pod);
        }
        self.draw_exit(canvas, layout);
        for enemy in field.enemies.iter().filter(|e| !e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        self.draw_boss(canvas, layout);
        // Every player shot before the enemy bullets, so a pellet always
        // reads on top.
        for shot in &field.shots {
            draw_shot(canvas, shot, layout.to_canvas((shot.x, shot.y)), area);
        }
        self.draw_ship(canvas, layout);
        self.draw_shatter(canvas, layout);
        self.draw_actives(canvas, layout);
        // Sparks, points and callouts under the bullets, so a bullet
        // always reads.
        self.draw_sparks(canvas, layout);
        self.draw_points(canvas, layout);
        self.draw_callout(canvas, layout);
        let pulse = ((self.steps / 5) % 2) as usize;
        for bullet in &field.bullets {
            let (x, y) = layout.to_canvas((bullet.x, bullet.y));
            if bullet.ttl.is_some() {
                draw_mine(canvas, (x, y), self.steps, area);
            } else {
                let pellet = Sprite::new(&PELLET[pulse]);
                pellet.draw_keyed(
                    canvas,
                    (x - 3, y - 3),
                    &palette::PELLET,
                    palette::KEYLINE,
                    area,
                );
            }
        }
        for pop in field.pops.iter().filter(|p| !p.full) {
            let at = layout.to_canvas((pop.x, pop.y));
            let seed = (pop.x * 7.0 + pop.y * 13.0) as i64;
            let age = blast_steps(pop.big).saturating_sub(pop.steps);
            blast(canvas, at, age, pop.big, seed, area);
        }
        self.draw_wreck(canvas, layout);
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
        self.draw_status(canvas, still);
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

    /// The station scrolling down, tile by tile; the one left behind drops
    /// away fast during a jump.
    fn draw_station(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let field = &self.field;
        if let Leg::Gate = field.leg {
            // At the gate: nothing below but space.
            return;
        }
        let theme = field.theme();
        let colors = palette::tiles(theme);
        let tile = TILE as i64;
        let (drop, horizon) = backdrop::station_drop(field).unwrap_or((0.0, f32::MAX));
        let scroll = (field.scroll + drop).floor() as i64;
        let first = (scroll - FIELD_H as i64).div_euclid(tile);
        let last = scroll.div_euclid(tile).min((horizon / TILE) as i64);
        let beacon_on = (self.steps / 20).is_multiple_of(2);
        for row in first..=last {
            let y = area.y + (scroll - (row + 1) * tile) as i32;
            for column in 0..(FIELD_W / TILE) as i32 {
                let kind = field.tile_at(column, row);
                let Some((art, glow)) = tile_art(kind, theme) else {
                    continue;
                };
                let palette = match (glow, kind) {
                    (true, Tile::Beacon) if !beacon_on => colors.hull,
                    (true, _) => colors.glow,
                    (false, _) => colors.hull,
                };
                let at = (area.x + column * tile as i32, y);
                Sprite::new(art).draw(canvas, at, &palette, area);
            }
        }
    }

    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let plated = self.field.is_plated(enemy);
        // A plated hit throws sparks instead of the flash.
        let sparked = plated && self.sparks.iter().any(|s| near(rect, (s.x, s.y)));
        // Each enemy keeps its own beat.
        let frame = ((self.steps + enemy.x as u64) / 8 % 2) as usize;
        let (frames, inks) = enemy_cast(enemy.kind);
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
            Sprite::new(&ELITE_PIP).draw(canvas, pip, &palette::elite(elite), area);
            if enemy.ward > 0 && (self.steps / 6) % 4 != 3 {
                let radius = (rect.w.max(rect.h) / 2.0) as i32 + 3;
                let centre = layout.to_canvas((enemy.x, enemy.y));
                ring(canvas, centre, radius, 1, palette::SHIELD[1], area);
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

    /// Each plated hit's sparks: `SPARK_COUNT` 2 x 2 sparks flying out
    /// from the hit over `SPARK_STEPS`, white, then grey.
    fn draw_sparks(&self, canvas: &mut Canvas, layout: &Layout) {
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

    /// The boss: its kind's art in its kind's and sector's colours,
    /// glowing gun ports, and burning holes as it weakens.
    fn draw_boss(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(boss) = &self.field.boss else {
            return;
        };
        let area = layout.field_rect();
        let rect = boss.rect();
        let (x, y) = layout.to_canvas((rect.x, rect.y));
        let colors = palette::boss_armour(boss.kind, self.field.theme(), boss.zone);
        let colors = if boss.flash > 0 {
            palette::flash(colors)
        } else {
            colors
        };
        let (art, ports, holes) = boss_art(boss.kind);
        Sprite::new(art).draw(canvas, (x, y), &colors, area);
        self.draw_mk2_part(canvas, boss, (x, y), colors, area);
        let glow = ((self.steps / 6) % 2) as usize;
        for (px, py) in ports {
            Sprite::new(&PORT[glow]).draw(canvas, (x + px, y + py), &palette::PORT, area);
        }
        let health = boss.hp as f32 / boss.max_hp.max(1) as f32;
        let burning = match health {
            h if h < 1.0 / 3.0 => holes.len(),
            h if h < 2.0 / 3.0 => 3,
            _ => 0,
        };
        let flicker = ((self.steps / 4) % 2) as usize;
        for (i, (hx, hy)) in holes.iter().take(burning).enumerate() {
            let frame = (flicker + i) % 2;
            Sprite::new(&HOLE[frame]).draw(canvas, (x + hx, y + hy), &palette::FIRE, area);
        }
    }

    /// A second-form boss's new hardware ([`mk2_part`]), in its armour,
    /// open (with its fire showing) from `MK2_POSE_STEPS` before its
    /// third attack's first volley until that attack ends.
    fn draw_mk2_part(
        &self,
        canvas: &mut Canvas,
        boss: &Boss,
        at: (i32, i32),
        colors: Palette,
        area: Rect,
    ) {
        let Some((frames, (px, py))) = mk2_part(boss.kind, boss.zone) else {
            return;
        };
        let open = mk2_open(boss);
        let (x, y) = (at.0 + px, at.1 + py);
        if open && boss.kind == BossKind::Core {
            let (ex, ey) = CORE_EMITTER_AT;
            Sprite::new(&CORE_EMITTER).draw(canvas, (at.0 + ex, at.1 + ey), &palette::FIRE, area);
        }
        Sprite::new(frames[usize::from(open)]).draw(canvas, (x, y), &colors, area);
        if !open {
            return;
        }
        // Muzzles, nozzle mouths and the emitter's gap flicker hot.
        let glows: &[(i32, i32, i32, i32)] = match boss.kind {
            BossKind::Core => &[(10, 1, 4, 2)],
            BossKind::Carrier => &[(1, 5, 4, 1), (27, 5, 4, 1)],
            BossKind::Lancer => &[(1, 0, 4, 2), (22, 0, 4, 2), (43, 0, 4, 2)],
        };
        let hot = if (self.steps / 4).is_multiple_of(2) {
            master::GOLD
        } else {
            master::WHITE
        };
        for &(gx, gy, w, h) in glows {
            fill(canvas, Rect::new(x + gx, y + gy, w, h), area, hot);
        }
    }

    /// A fallen boss going up: a chain of blasts, then two big ones.
    fn draw_wreck(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(wreck) = self.wreck else {
            return;
        };
        let age = self.steps.saturating_sub(wreck.step);
        if age >= WRECK_STEPS {
            return;
        }
        let area = layout.field_rect();
        let (cx, cy) = layout.to_canvas((wreck.x, wreck.y));
        for (i, &(dx, dy, start, big)) in WRECK_BLASTS.iter().enumerate() {
            if age >= start {
                let at = (cx + dx, cy + dy);
                blast(canvas, at, (age - start) as u32, big, i as i64, area);
            }
        }
        // Armour plates flung out, in the boss's colours.
        let colors = palette::boss_armour(wreck.kind, wreck.theme, wreck.lap);
        for k in 0..10 {
            let angle = hash(k, 5, 21) * TAU;
            let reach = 6.0 + age as f32 * (0.8 + hash(k, 6, 21));
            let (x, y) = (
                cx + (angle.cos() * reach) as i32,
                cy + (angle.sin() * reach) as i32,
            );
            fill(canvas, Rect::new(x, y, 3, 2), area, colors[1]);
            fill(canvas, Rect::new(x, y, 3, 1), area, colors[2]);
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
            let radius = (PULSE_RADIUS * grown).round() as i32;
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
    /// icon bobbing in it, and a hint once the pods have come to rest;
    /// in the last seconds of a salvage or dock the pods blink.
    fn draw_pedestal(&self, canvas: &mut Canvas, layout: &Layout, pod: &Pedestal) {
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas((pod.x, pod.y));
        let field = &self.field;
        let ending = self.countdown().is_some_and(|left| left <= COUNTDOWN_STEPS);
        if !ending || (self.steps / 6).is_multiple_of(2) {
            let colors = palette::pod(pod.item.info().quality);
            Sprite::new(&POD).draw(canvas, (x - 8, y - 8), &colors, area);
            let bob = ((self.steps / 16) % 2) as i32;
            draw_icon(canvas, pod.item, (x - 6, y - 10 - bob), area);
        }
        if pod.price > 0 {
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
        if let Some(text) = self.pod_hint()
            && (ending || (self.steps / 20) % 3 != 2)
        {
            let middle = area.x + area.w / 2;
            let below = area.y + PEDESTAL_Y as i32 + 20;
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
        if self.phase != Phase::Playing && self.phase != Phase::Paused {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(self.field.ship.pos());
        let y = y - CALLOUT_ABOVE;
        if let Some((family, step)) = self.swap
            && self.steps.saturating_sub(step) < SWAP_STEPS
        {
            let age = self.steps - step;
            let y = y - CALLOUT_RISE * age as i32 / SWAP_STEPS as i32;
            let color = palette::gun_text(family);
            outlined(canvas, family.name(), (x, y), color, master::BLACK, 2, area);
            return;
        }
        let Some(callout) = self.callout else {
            return;
        };
        let age = self.steps.saturating_sub(callout.step);
        if age >= CALLOUT_STEPS {
            return;
        }
        let (color, y) = if callout.up {
            (GOLD, y - CALLOUT_RISE * age as i32 / CALLOUT_STEPS as i32)
        } else {
            (
                master::SCARLET,
                y + CALLOUT_SINK * age as i32 / CALLOUT_STEPS as i32,
            )
        };
        let text = format!("X{}", callout.mul);
        outlined(canvas, &text, (x, y), color, master::BLACK, 3, area);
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
        let blinking = ship.invulnerable > 0 && (self.steps / 4).is_multiple_of(2);
        if !ship.in_play() || blinking || self.phase == Phase::Over {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(ship.pos());
        let rows: &[&str] = match self.bank {
            b if b < 0 => &SHIP_BANK[0],
            b if b > 0 => &SHIP_BANK[1],
            _ => &SHIP,
        };
        // A shadow on whatever is below, down and right (light from the
        // top left).
        let shadow = [master::BLACK; 3];
        Sprite::new(rows).draw(canvas, (x - 8 + SHADOW.0, y - 8 + SHADOW.1), &shadow, area);
        let at = (x - 8, y - 8);
        Sprite::new(rows).draw_keyed(canvas, at, &palette::SHIP, palette::KEYLINE, area);
        // The flame burns gold while the ship is high enough for QUICK.
        let flame = ((self.steps / 3) % 2) as usize;
        let colors = if ship.y <= QUICK_LINE {
            &palette::FLAME_QUICK
        } else {
            &palette::FLAME
        };
        Sprite::new(&FLAME[flame]).draw(canvas, (x - 8 + self.bank, y + 8), colors, area);
        if ship.shield && (self.steps / 6) % 4 != 3 {
            let color = if (self.steps / 6).is_multiple_of(2) {
                palette::SHIELD[1]
            } else {
                palette::SHIELD[2]
            };
            ring(canvas, (x, y), 13, 1, color, area);
            ring(canvas, (x, y), 12, 1, palette::SHIELD[0], area);
        }
    }

    /// A broken shield's ring flying apart: `SHATTER_SHARDS` shards
    /// leaving the ring's radius, `SHATTER_REACH` px out over
    /// `SHATTER_STEPS`, white, then sky, then blue as they fade.
    fn draw_shatter(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(shatter) = self.shatter else {
            return;
        };
        let age = self.steps.saturating_sub(shatter.step);
        let shown = matches!(self.phase, Phase::Playing | Phase::Paused);
        if age >= SHATTER_STEPS || !shown {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas((shatter.x, shatter.y));
        let reach = SHATTER_REACH as f32 * age as f32 / SHATTER_STEPS as f32;
        let radius = SHATTER_RING as f32 + reach;
        let color = palette::SHIELD[2 - (age * 3 / SHATTER_STEPS) as usize];
        for i in 0..SHATTER_SHARDS {
            let angle = TAU * (i as f32 + 0.5) / SHATTER_SHARDS as f32;
            let dx = (angle.cos() * radius).round() as i32;
            let dy = (angle.sin() * radius).round() as i32;
            fill(canvas, Rect::new(x + dx - 1, y + dy - 1, 2, 2), area, color);
        }
    }

    /// A bar along the top of the field: `name`, then `part` of `whole`
    /// in lit cells of `colors` (main, top edge).
    fn draw_bar(
        canvas: &mut Canvas,
        area: Rect,
        name: &str,
        (part, whole): (u32, u32),
        colors: (Rgb, Rgb),
    ) {
        label(canvas, name, (area.x + 6, area.y + 4), WHITE, Small::Label);
        // The bar starts at x 56, or after a longer name (CARRIER II).
        let (name_w, _) = pixelfont::text_size(name, 1);
        let left = (6 + name_w + 3).max(56);
        let bar = Rect::new(area.x + left, area.y + 3, area.w - 8 - left, 9);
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
    fn draw_status(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        // Paused, the pause box (and the code on its top edge) has the
        // field's top: no boss or dock bar behind it.
        let bars = self.phase != Phase::Paused;
        if let Some(boss) = self.field.boss.as_ref().filter(|_| bars) {
            let name = if self.field.is_final() {
                "ZONE BOSS"
            } else {
                boss.label()
            };
            let health = (boss.hp, boss.max_hp);
            Self::draw_bar(canvas, area, name, health, (master::RED, master::SALMON));
        }
        if let Leg::Dock(left) = self.field.leg
            && bars
        {
            let time = (left, DOCK_STEPS);
            let name = self.field.node.name();
            Self::draw_bar(canvas, area, name, time, (master::GREEN, master::LIME));
        }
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
            scrap.draw(
                canvas,
                (at.0 * k, at.1 * k),
                &cast_ramps::SCRAP,
                Look::PLAIN,
                area,
            );
            let scrap = self.field.scrap.to_string();
            label(
                canvas,
                &scrap,
                (area.x + 70 + shift, bottom),
                WHITE,
                Small::Status,
            );
            let items = &self.field.items;
            let latest = &items[items.len().saturating_sub(STRIP_ITEMS)..];
            for (i, &item) in latest.iter().enumerate() {
                let at = (
                    area.x + 92 + shift + i as i32 * (ICON_PITCH - 3),
                    item_strip_y(area),
                );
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
        for i in 0..supply {
            let lit = (i < left).then_some((palette::SHIELD[1], palette::SHIELD[2]));
            let pip = Rect::new(area.x + RATION_X + i as i32 * RATION_PITCH, bottom, 3, 7);
            draw_cell(canvas, pip, lit);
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

    /// While the ship blinks after its shield broke (and no new one has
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
        let paused = if self.cadet_run() {
            "CADET PAUSED"
        } else {
            "PAUSED"
        };
        centered(canvas, paused, (middle, rect.y + 18), GOLD, 2);
        // The zone, the leg and the multiplier: off the upright HUD, so
        // said here.
        let depth = skyfire_core::zone::depth_label(self.field.zone());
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
        let part = |value: u32| (value as u64 * age.min(TALLY_STEPS) / TALLY_STEPS) as u32;
        let mut lines: Vec<(String, String, Rgb)> = Vec::new();
        for (name, value) in [
            ("BOSS TIME", tally.boss_time),
            ("NO MISS", tally.no_miss),
            ("NO BOMB", tally.no_bomb),
        ] {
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
    pub(crate) fn tally_rect(area: Rect, rows: usize) -> Rect {
        let height = 10 + rows as i32 * TALLY_PITCH;
        Rect::new(area.x + 8, area.y + TALLY_Y, area.w - 16, height)
    }

    /// The sector tally under the SECTOR CLEAR banner ([`Game::tally_rows`]).
    fn draw_tally(&self, canvas: &mut Canvas, area: Rect) {
        let lines = self.tally_rows();
        if lines.is_empty() {
            return;
        }
        let rect = Self::tally_rect(area, lines.len());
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
        let page = self.summary_page_shown();
        let mut y = rect.y + 20;
        if page == 0 {
            for (text, color) in &self.summary_big() {
                centered(canvas, text, (middle, y), *color, 3);
                y += 28;
            }
        }
        for (text, color) in &self.summary_page(page) {
            centered(canvas, text, (middle, y), *color, 2);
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
            lines.push((self.summary_tip(), master::SKY));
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
                let mode = if game.cadet_run() { "CADET " } else { "" };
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

    /// The pause screen's list of the items held, newest first, icon and
    /// name.
    fn draw_build(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let items = &self.field.items;
        if items.is_empty() {
            return;
        }
        let rows = build_rows(layout);
        let rect = Self::build_rect(area, items.len().min(rows));
        draw_box(canvas, rect, Some(&self.cargo_title(rows)));
        for (i, &item) in items.iter().rev().take(rows).enumerate() {
            let y = rect.y + 10 + i as i32 * BUILD_PITCH;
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
        let item = banner_item(text);
        let second = self.second_line(text, more);
        let height = if second.is_some() { 44 } else { 26 };
        let (band, open) = banner::opening(area, y, height, age, banners::GROW);
        band_said(band);
        let middle = area.x + area.w / 2;
        let plate = if warning {
            &cast_ramps::PLATE_WARNING
        } else if item.is_some() {
            &cast_ramps::PLATE_ITEM
        } else {
            &cast_ramps::PLATE_PLAIN
        };
        framed_plate(canvas, band, plate, self.steps as i32 / 2, area);
        if !open {
            return;
        }
        // WARNING blinks; a twist under it stays steady to be read.
        if !(warning && (self.steps / 10) % 2 == 1) {
            let color = if warning { master::WHITE } else { master::GOLD };
            title(canvas, text, (middle, band.y + TITLE_LINE), color, 2);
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
            return self.warning_twist;
        }
        if text == self.sector_name() {
            // A lap's first title tells the twist that meets its waves.
            if self.field.zone_leg() == 1
                && let Some(twist) = lap_twist(self.field.zone(), &WAVE_TWISTS)
            {
                return Some(twist);
            }
            return Some(match self.field.node {
                Node::Normal => self.field.theme().name(),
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
            line(text, TITLE_LINE),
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
        Sprite::new(&BEACON[frame]).draw(canvas, (x - 8, y - 8), &palette::BEACON, area);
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
        dart.draw(canvas, ((x - 1) * k, y * k), &marked, Look::PLAIN, area);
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
fn by(words: &str, points: u32) -> String {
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

/// Every kind of enemy, for tests.
#[cfg(test)]
pub const KINDS: [Kind; 7] = [
    Kind::Dart,
    Kind::Sweeper,
    Kind::Gunship,
    Kind::Turret,
    Kind::Freighter,
    Kind::Layer,
    Kind::Hunter,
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
    let mut all: Vec<(&'static str, Vec<&'static [&'static str]>)> = vec![
        ("SHIP", vec![&SHIP[..]]),
        ("SHIP_BANK", SHIP_BANK.iter().map(|f| &f[..]).collect()),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("PELLET", PELLET.iter().map(|f| &f[..]).collect()),
        ("HOUND_UP", vec![&HOUND_UP[..]]),
        ("HOUND_SLANT", vec![&HOUND_SLANT[..]]),
        ("HOUND_SIDE", vec![&HOUND_SIDE[..]]),
        (
            "BLAST",
            sandbox_ui::pixel::blast::BLAST
                .iter()
                .map(|f| &f[..])
                .collect(),
        ),
        ("BOSS", vec![&BOSS[..]]),
        ("CARRIER", vec![&CARRIER[..]]),
        ("LANCER", vec![&LANCER[..]]),
        ("ELITE_PIP", vec![&ELITE_PIP[..]]),
        ("PORT", PORT.iter().map(|f| &f[..]).collect()),
        ("HOLE", HOLE.iter().map(|f| &f[..]).collect()),
        ("POD", vec![&POD[..]]),
        ("CORE_COLLAR", CORE_COLLAR.iter().map(|f| &f[..]).collect()),
        ("CORE_EMITTER", vec![&CORE_EMITTER[..]]),
        (
            "CARRIER_BARRELS",
            CARRIER_BARRELS.iter().map(|f| &f[..]).collect(),
        ),
        (
            "LANCER_CROWN",
            LANCER_CROWN.iter().map(|f| &f[..]).collect(),
        ),
    ];
    for node in NODES {
        all.push(("node", vec![&node_icon(node)[..]]));
    }
    all.push(("BEACON", BEACON.iter().map(|f| &f[..]).collect()));
    for (name, rows) in wall::ART {
        all.push((name, vec![rows]));
    }
    all
}

/// What a draw said, for the tests: every line of text and the boxes
/// it was said on ([`log::record`]).
#[cfg(test)]
pub mod log {
    use super::{Rect, Rgb, Size};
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
