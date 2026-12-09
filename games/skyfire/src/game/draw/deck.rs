//! The station decks at the hi-bit density (`sprites::hibit_scene`):
//! 16 x 16 fine tiles in the theme's deck ramp, a soft shadow cast down
//! and right onto the space round the hull (it floats above), and under
//! each grate a lower deck that scrolls slower than the floor over it
//! (calm parallax). Lights are square, steady and at most 2 x 2 field px
//! (rule B7); every deck step sits under the backdrop's ceiling.

use super::*;
use crate::sprites::hibit_scene::{self as scene, Tile as TileArt};
use sandbox_ui::pixel::{fine, mix};

/// The hull's shadow falls this far right and down (field px).
pub const SHADOW: (i32, i32) = (3, 5);
/// How dark the shadow lays over space.
pub const SHADOW_LEVEL: Level = Level::Half;
/// The lower deck under a grate scrolls at this share of the floor's
/// speed: it is farther away.
pub const UNDER_SPEED: f32 = 0.6;
/// The lower deck's girders repeat this often (fine px).
pub const UNDER_EVERY: i32 = 8;

/// A station tile's art and whether it shows the theme's lights
/// (windows and beacons: square, at most 2 x 2 field px, rule B7).
pub fn tile_art(tile: Tile, theme: Theme) -> Option<(&'static TileArt, bool)> {
    let art = match tile {
        Tile::Space => return None,
        Tile::Top => &scene::TILE_TOP,
        Tile::Bottom => &scene::TILE_BOTTOM,
        Tile::Left => &scene::TILE_LEFT,
        Tile::Right => &scene::TILE_RIGHT,
        Tile::TopLeft => &scene::TILE_TOP_LEFT,
        Tile::TopRight => &scene::TILE_TOP_RIGHT,
        Tile::BottomLeft => &scene::TILE_BOTTOM_LEFT,
        Tile::BottomRight => &scene::TILE_BOTTOM_RIGHT,
        Tile::PanelTopLeft => &scene::TILE_PANEL_TL,
        Tile::PanelTopRight => &scene::TILE_PANEL_TR,
        Tile::PanelBottomLeft => &scene::TILE_PANEL_BL,
        Tile::PanelBottomRight => &scene::TILE_PANEL_BR,
        Tile::Window => return Some((&scene::TILE_WINDOW, true)),
        Tile::Vent => &scene::TILE_VENT,
        Tile::Hatch => &scene::TILE_HATCH,
        Tile::Grate => &scene::TILE_GRATE,
        Tile::Special => match theme {
            Theme::Outpost => &scene::TILE_DISH,
            Theme::Refinery => &scene::TILE_TANK,
            Theme::Fortress => &scene::TILE_CORE,
        },
        Tile::Girder => &scene::TILE_GIRDER,
        Tile::Dock => &scene::TILE_DOCK,
        Tile::Pipe => &scene::TILE_PIPE,
        Tile::Mast => &scene::TILE_MAST,
        Tile::Beacon => return Some((&scene::TILE_BEACON, true)),
    };
    Some((art, false))
}

/// Draw a tile at `at` (fine) in `inks`: a solid tile (hull, no clear
/// symbol) as one plate fill, then its other runs; one with holes run
/// by run.
pub fn draw_tile(canvas: &mut Canvas, art: &TileArt, at: (i32, i32), inks: &Inks, area: Rect) {
    let solid = art.iter().all(|row| !row.contains('.'));
    let size = art.len() as i32;
    if solid {
        let plate = Rect::new(at.0, at.1, size, size);
        fine::fill(canvas, plate, area, inks[0][(scene::PLATE - b'0') as usize]);
    }
    for (r, row) in art.iter().enumerate() {
        let bytes = row.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            let symbol = bytes[x];
            let start = x;
            while x < bytes.len() && bytes[x] == symbol {
                x += 1;
            }
            if symbol == b'.' || (solid && symbol == scene::PLATE) {
                continue;
            }
            let Some(color) = fine::ink(symbol, inks) else {
                continue;
            };
            let run = Rect::new(at.0 + start as i32, at.1 + r as i32, (x - start) as i32, 1);
            fine::fill(canvas, run, area, color);
        }
    }
}

impl Game {
    /// The station scrolling down, tile by tile, over its shadow; the
    /// one left behind drops away fast during a jump.
    pub(super) fn draw_station(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let field = &self.field;
        if let Leg::Gate = field.leg {
            // At the gate: nothing below but space.
            return;
        }
        let theme = field.theme();
        let deck = palette::tiles(theme);
        let tile = TILE as i64;
        let size = TILE as i32;
        let k = canvas.scale();
        let (drop, horizon) = backdrop::station_drop(field).unwrap_or((0.0, f32::MAX));
        let scroll = (field.scroll + drop).floor() as i64;
        let first = (scroll - FIELD_H as i64).div_euclid(tile) - 1;
        let last = scroll.div_euclid(tile).min((horizon / TILE) as i64);
        let columns = (FIELD_W / TILE) as i32;
        let at = |column: i32, row: i64| {
            (
                area.x + column * size,
                area.y + (scroll - (row + 1) * tile) as i32,
            )
        };
        let hull = |column: i32, row: i64| {
            row <= last && (0..columns).contains(&column) && field.tile_at(column, row).is_hull()
        };
        // The shadow first, only where it falls on space (so it never
        // darkens twice): the strip right of a hull tile, the strip
        // under it and the corner between.
        let (dx, dy) = SHADOW;
        for row in first..=last {
            for column in 0..columns {
                if !hull(column, row) {
                    continue;
                }
                let (x, y) = at(column, row);
                let strips = [
                    (!hull(column + 1, row)).then(|| Rect::new(x + size, y + dy, dx, size - dy)),
                    (!hull(column, row - 1)).then(|| Rect::new(x + dx, y + size, size - dx, dy)),
                    (!hull(column + 1, row - 1)).then(|| Rect::new(x + size, y + size, dx, dy)),
                ];
                for strip in strips.into_iter().flatten() {
                    let fine_strip = Rect::new(strip.x * k, strip.y * k, strip.w * k, strip.h * k);
                    mix(canvas, fine_strip, SHADOW_LEVEL, master::BLACK, area);
                }
            }
        }
        // The lower deck's girders under the grates, slower than the floor.
        let under = ((field.scroll + drop) * UNDER_SPEED * k as f32).floor() as i32;
        for row in first..=last {
            for column in 0..columns {
                let kind = field.tile_at(column, row);
                let Some((art, _)) = tile_art(kind, theme) else {
                    continue;
                };
                let (x, y) = at(column, row);
                let fine_at = (x * k, y * k);
                if kind == Tile::Grate {
                    self.draw_under_deck(canvas, fine_at, &deck, under, area);
                }
                draw_tile(canvas, art, fine_at, &deck.inks, area);
            }
        }
    }

    /// The deck below a grate at `at` (fine): its seam colour with lit
    /// girders crossing every `UNDER_EVERY` fine px, scrolled by
    /// `under` (fine px, slower than the floor).
    fn draw_under_deck(
        &self,
        canvas: &mut Canvas,
        (x, y): (i32, i32),
        deck: &palette::Tiles,
        under: i32,
        area: Rect,
    ) {
        let size = 2 * TILE as i32;
        fine::fill(canvas, Rect::new(x, y, size, size), area, deck.hull[0]);
        let offset = under.rem_euclid(UNDER_EVERY);
        let mut row = offset - UNDER_EVERY;
        while row < size {
            if row >= 0 {
                let girder = Rect::new(x, y + row, size, 1);
                fine::fill(canvas, girder, area, deck.hull[1]);
            }
            row += UNDER_EVERY;
        }
        for column in [3, 3 + UNDER_EVERY] {
            let post = Rect::new(x + column, y, 1, size);
            fine::fill(canvas, post, area, deck.hull[1]);
        }
    }
}
