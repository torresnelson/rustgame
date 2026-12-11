//! Retro8 backdrop drawing: the sky in flat bands with dithered seams
//! (decision 4), the nebula, the haze on the field's sides, three layers
//! of stars and the planet.
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1. Palettes in `palette::retro8::scene`. Hooks (called from
//! `Game::draw_field`, phase 0): [`draw_sky`] (the sky under
//! everything), [`draw()`] (nebula, haze, stars, planet). The star and
//! planet motion (`backdrop::STARS`, `backdrop::planet_at`, the warp)
//! is shared with the hi-bit look.
//!
//! Phase 0: the 15d6c57 backdrop over four flat bands.

use super::*;
use crate::backdrop::{HAZE_W, LAYERS, NEBULA_EVERY, NEBULA_SPEED, PLANET_R, SKY_FADE, STARS};
use crate::palette::retro8::scene::{SKIES, Sky, planet};
use sandbox_ui::pixel::{Dither, Layer, Starfield, dither, sphere};
use skyfire_core::{HEIGHT as FIELD_H, WIDTH as FIELD_W};

/// Rows of 2 x 2 dither each side of a seam between two bands.
pub const SEAM: i32 = 2;

/// The sky's moods now: the old one for the first third of `SKY_FADE`,
/// both (the next half dithered over) for the next, then the new
/// (`Game::skies`).
pub fn skies(game: &Game) -> (Sky, Option<Sky>) {
    let SkyChange { from, to, at } = game.sky;
    let age = game.steps.saturating_sub(at);
    let third = SKY_FADE / 3;
    match age {
        _ if game.phase == Phase::Ready => (SKIES[0], None),
        a if a < third => (SKIES[from], None),
        a if a < 2 * third => (SKIES[from], Some(SKIES[to])),
        _ => (SKIES[to], None),
    }
}

/// The sky under everything on the field `area`: its mood's bands, top
/// to bottom, each a quarter of the field, with a half dither at each
/// seam; a changing sky dithers the next mood's bands over it.
pub fn draw_sky(game: &Game, canvas: &mut Canvas, area: Rect) {
    let (now, next) = skies(game);
    bands(canvas, area, &now.bands);
    if let Some(next) = next {
        for (i, &color) in next.bands.iter().enumerate() {
            let band = band_rect(area, i);
            dither(canvas, band, Dither::Half, color, area);
        }
    }
}

/// Band `i` of four over `area`.
fn band_rect(area: Rect, i: usize) -> Rect {
    let top = area.y + area.h * i as i32 / 4;
    let bottom = area.y + area.h * (i as i32 + 1) / 4;
    Rect::new(area.x, top, area.w, bottom - top)
}

/// Four flat bands, each seam softened by a half dither of the band
/// below over the rows above it.
fn bands(canvas: &mut Canvas, area: Rect, colors: &[Rgb; 4]) {
    for (i, &color) in colors.iter().enumerate() {
        fill(canvas, band_rect(area, i), area, color);
    }
    for i in 1..colors.len() {
        if colors[i] == colors[i - 1] {
            continue;
        }
        let seam = band_rect(area, i).y;
        let above = Rect::new(area.x, seam - SEAM, area.w, SEAM);
        dither(canvas, above, Dither::Half, colors[i], area);
    }
}

/// The backdrop over the sky (`backdrop::draw`): the nebula band and
/// the haze in the mood's colours, the far stars, the planet, the near
/// stars.
pub fn draw(game: &Game, canvas: &mut Canvas, area: Rect) {
    let warp = crate::backdrop::warp(&game.field);
    let travel = game.travel;
    let (now, next) = skies(game);
    for (sky, blend) in [(Some(now), false), (next, true)] {
        let Some(sky) = sky else { continue };
        if warp < 1.0 {
            nebula(canvas, area, travel, sky, blend);
        }
        haze(canvas, area, sky, blend);
    }
    let far = next.unwrap_or(now).far;
    let layers = [
        Layer {
            color: far,
            ..LAYERS[0]
        },
        LAYERS[1],
        LAYERS[2],
    ];
    let stars = Starfield {
        layers: &layers,
        ..STARS
    };
    stars.draw_layer(canvas, area, 0, travel, warp, game.steps);
    let title = game.phase == Phase::Ready;
    if warp < 1.0
        && let Some(((cx, cy), pass)) = crate::backdrop::planet_at(travel, title)
    {
        let at = (area.x + cx, area.y + cy);
        let colors = planet(game.field.theme());
        sphere(canvas, at, PLANET_R, colors, pass % 2 == 1, area);
    }
    for layer in 1..LAYERS.len() {
        STARS.draw_layer(canvas, area, layer, travel, warp, game.steps);
    }
}

/// The sky's haze on the field's left and right `HAZE_W` px.
fn haze(canvas: &mut Canvas, area: Rect, sky: Sky, blend: bool) {
    let Some((color, mut level)) = sky.haze else {
        return;
    };
    if blend {
        level = Dither::Quarter;
    }
    for x in [area.x, area.x + area.w - HAZE_W] {
        dither(
            canvas,
            Rect::new(x, area.y, HAZE_W, area.h),
            level,
            color,
            area,
        );
    }
}

/// A faint nebula band in the sky's colours: solid in the middle,
/// dithered at the edges.
fn nebula(canvas: &mut Canvas, area: Rect, travel: f32, sky: Sky, blend: bool) {
    let along = travel * NEBULA_SPEED + 400.0;
    let centre = along.rem_euclid(NEBULA_EVERY) as i32 - 40;
    for dy in -22..22 {
        let y = centre + dy;
        if !(0..FIELD_H as i32).contains(&y) {
            continue;
        }
        let lean = ((y as f32 * 0.07).sin() * 30.0) as i32;
        let (from, to) = (lean - 40, FIELD_W as i32 + lean - 60);
        let color = if dy.abs() < 6 { sky.core } else { sky.edge };
        let row = Rect::new(area.x + from, area.y + y, to - from, 1);
        if dy.abs() < 16 && !blend {
            fill(canvas, row, area, color);
        } else {
            dither(canvas, row, Dither::Half, color, area);
        }
    }
}
