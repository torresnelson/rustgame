//! Retro8 deck drawing: the station's tiles in its tile palette, the
//! hull's shadow on space as a fixed 2 x 2 black dither (no blends).
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1. Art in `sprites::retro8::scene`, palettes in
//! `palette::retro8::scene`. Hook (called from the shared code, phase
//! 0): [`draw_station`] (`Game::draw_station`).
//!
//! Phase 0: the 15d6c57 tiles and their palettes.

use super::*;
use crate::sprites::retro8::scene::{tile_art, tile_palette};
use sandbox_ui::pixel::{Dither, Sprite, dither};

/// The hull's shadow falls this far right and down (px).
pub const SHADOW: (i32, i32) = (3, 5);

/// The station under the field (`Game::draw_station`).
pub fn draw_station(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let field = &game.field;
    if let Leg::Gate = field.leg {
        return;
    }
    let theme = field.theme();
    let tile = TILE as i64;
    let size = TILE as i32;
    let (drop, horizon) = crate::backdrop::station_drop(field).unwrap_or((0.0, f32::MAX));
    let scroll = (field.scroll + drop).floor() as i64;
    let first = (scroll - skyfire_core::HEIGHT as i64).div_euclid(tile) - 1;
    let last = scroll.div_euclid(tile).min((horizon / TILE) as i64);
    let columns = (skyfire_core::WIDTH / TILE) as i32;
    let at = |column: i32, row: i64| {
        (
            area.x + column * size,
            area.y + (scroll - (row + 1) * tile) as i32,
        )
    };
    let hull = |column: i32, row: i64| {
        row <= last && (0..columns).contains(&column) && field.tile_at(column, row).is_hull()
    };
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
                dither(canvas, strip, Dither::Half, master::BLACK, area);
            }
        }
    }
    for row in first..=last {
        for column in 0..columns {
            let Some((art, lit)) = tile_art(field.tile_at(column, row), theme) else {
                continue;
            };
            let colors = tile_palette(theme, lit);
            Sprite::new(art).draw(canvas, at(column, row), &colors, area);
        }
    }
}
