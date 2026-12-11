//! Retro8 deck drawing: the station's tiles in its tile palettes, the
//! hull's shadow on space as a fixed 2 x 2 black dither (no blends),
//! the lower deck under each grate scrolling slower than the floor (the
//! era's pre-shifted tile trick), and the lights' palette cycling.
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1. Art in `sprites::retro8::scene`, palettes in
//! `palette::retro8::scene`. Hook (called from the shared code, phase
//! 0): [`draw_station`] (`Game::draw_station`).
//!
//! Under a boss (a full [`Gloom`]) the decks
//! take their station's darker palettes; the lights keep theirs.

use super::backdrop::{Gloom, gloom};
use super::*;
use crate::palette::retro8::scene::{LIGHT_HOLD, tiles_lit};
use crate::sprites::retro8::scene::{tile_art, tile_palette};
use sandbox_ui::pixel::{Dither, Palette, Sprite, dither};

/// The hull's shadow falls this far right and down (px).
pub const SHADOW: (i32, i32) = (3, 5);
/// The lower deck under a grate scrolls at this share of the floor's
/// speed: it is farther away.
pub const UNDER_SPEED: f32 = 0.6;
/// The lower deck's girders repeat this often (px).
pub const UNDER_EVERY: i32 = 4;

/// The step of its light's cycle a tile at `column`, `row` shows after
/// `steps`: each holds `LIGHT_HOLD` steps, and neighbours start a step
/// apart, so a station's lights never pulse in lock step.
pub fn light_step(steps: u64, column: i32, row: i64) -> usize {
    let beat = steps / LIGHT_HOLD;
    (beat as i64 + column as i64 + row).rem_euclid(3) as usize
}

/// The station under the field (`Game::draw_station`).
pub fn draw_station(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let field = &game.field;
    if let Leg::Gate = field.leg {
        return;
    }
    let theme = field.theme();
    let dim = gloom(game) == Gloom::Full;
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
    // The shadow first, only where it falls on space: the strip right
    // of a hull tile, the strip under it and the corner between.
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
    let under = ((field.scroll + drop) * UNDER_SPEED).floor() as i32;
    for row in first..=last {
        for column in 0..columns {
            let cell = field.tile_at(column, row);
            let Some((art, ink)) = tile_art(cell, theme) else {
                continue;
            };
            let (x, y) = at(column, row);
            if cell == Tile::Grate {
                under_deck(canvas, (x, y), tiles_lit(theme, dim).hull, under, area);
            }
            let step = light_step(game.steps, column, row);
            let colors = tile_palette(theme, ink, dim, step);
            Sprite::new(art).draw(canvas, (x, y), &colors, area);
        }
    }
}

/// The deck below a grate at `at`: a black pit crossed by girders in
/// the hull's seam colour every `UNDER_EVERY` px, scrolled by `under`
/// (slower than the floor, so it slides behind the holes, under the
/// grate's lit posts).
fn under_deck(canvas: &mut Canvas, (x, y): (i32, i32), hull: Palette, under: i32, area: Rect) {
    let size = TILE as i32;
    fill(canvas, Rect::new(x, y, size, size), area, master::BLACK);
    for dy in 0..size {
        let screen = y + dy - area.y;
        if (screen - under).rem_euclid(UNDER_EVERY) == 0 {
            fill(canvas, Rect::new(x, y + dy, size, 1), area, hull[0]);
        }
    }
}
