//! Retro8 backdrop drawing: the sky in flat bands with dithered seams
//! (decision 4: the raster-band trick), the nebula, the haze on the
//! field's sides, three layers of stars and the planet.
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1. Palettes in `palette::retro8::scene`, the planets in
//! `sprites::retro8::scene`. Hooks (called from `Game::draw_field`,
//! phase 0): [`draw_sky`] (the sky under everything), [`draw()`]
//! (nebula, haze, stars, planet). The star and planet motion
//! (`backdrop::STARS`, `backdrop::planet_at`, the warp) is shared with
//! the hi-bit look.
//!
//! Nothing is blended (decision 3): every soft edge is a 2 x 2 ordered
//! dither anchored to the field, of two colours at most. Under a boss
//! the field darkens ([`gloom`]): the sky takes its mood's darker
//! bands, the nebula clears and the far stars thin.

use super::*;
use crate::backdrop::{HAZE_W, LAYERS, NEBULA_EVERY, NEBULA_SPEED, PLANET_R, SKY_FADE, STARS};
use crate::palette::retro8::scene::{BAND_TOPS, SKIES, Sky, planet};
use crate::sprites::retro8::scene::planet_art;
use sandbox_ui::pixel::{Dither, Layer, Sprite, Starfield, dither};
use skyfire_core::{BOSS_Y, HEIGHT as FIELD_H, WIDTH as FIELD_W};

/// Rows of a seam between two bands: two of a quarter, two of a half,
/// two of three quarters of the band below over the band above.
pub const SEAM_ROWS: i32 = 6;

/// The nebula's half height (rows from its middle).
pub const NEBULA_HALF: i32 = 26;
/// Its longest row's half length (px).
pub const NEBULA_REACH: f32 = 150.0;

/// How dark the field is under a boss: not at all, half way (a half
/// dither of the dark sky over the sky: the boss coming down or
/// climbing away), or fully.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gloom {
    Clear,
    Half,
    Full,
}

/// The gloom now: half while the boss is in the upper part of its way
/// down (or its way out), full once it is past half way to its height.
pub fn gloom(game: &Game) -> Gloom {
    let Some(boss) = game.field.boss.as_ref() else {
        return Gloom::Clear;
    };
    if game.phase == Phase::Ready {
        return Gloom::Clear;
    }
    let top = -boss.kind.size().1;
    let way = (boss.y - top) / (BOSS_Y - top);
    match way {
        w if w < 0.25 => Gloom::Clear,
        w if w < 0.75 => Gloom::Half,
        _ => Gloom::Full,
    }
}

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

/// A mood's bands, darkened under a full gloom.
fn bands_of(sky: Sky, gloom: Gloom) -> [Rgb; 4] {
    if gloom == Gloom::Full {
        sky.boss
    } else {
        sky.bands
    }
}

/// The sky under everything on the field `area`: its mood's bands, top
/// to bottom, each seam dithered over `SEAM_ROWS`; a changing sky, or
/// one darkening under a boss, half-dithers the next bands over it.
pub fn draw_sky(game: &Game, canvas: &mut Canvas, area: Rect) {
    let (now, next) = skies(game);
    let gloom = gloom(game);
    bands(canvas, area, &bands_of(now, gloom));
    let mut over = Vec::with_capacity(2);
    if let Some(next) = next {
        over.push(bands_of(next, gloom));
    }
    if gloom == Gloom::Half {
        over.push(next.unwrap_or(now).boss);
    }
    for colors in over {
        for (i, &color) in colors.iter().enumerate() {
            dither(canvas, band_rect(area, i), Dither::Half, color, area);
        }
    }
}

/// Band `i` of four over `area` (`BAND_TOPS`).
pub fn band_rect(area: Rect, i: usize) -> Rect {
    let top = |i: usize| match BAND_TOPS.get(i) {
        Some(&t) => area.y + area.h * t / 20,
        None => area.y + area.h,
    };
    Rect::new(area.x, top(i), area.w, top(i + 1) - top(i))
}

/// Four flat bands, each seam softened by the band below dithered up
/// over the rows above it, densest nearest the seam.
fn bands(canvas: &mut Canvas, area: Rect, colors: &[Rgb; 4]) {
    for (i, &color) in colors.iter().enumerate() {
        fill(canvas, band_rect(area, i), area, color);
    }
    for i in 1..colors.len() {
        if colors[i] == colors[i - 1] {
            continue;
        }
        let seam = band_rect(area, i).y;
        let levels = [Dither::Quarter, Dither::Half, Dither::ThreeQuarters];
        for (k, level) in levels.into_iter().enumerate() {
            let rows = SEAM_ROWS / 3;
            let y = seam - SEAM_ROWS + rows * k as i32;
            dither(
                canvas,
                Rect::new(area.x, y, area.w, rows),
                level,
                colors[i],
                area,
            );
        }
    }
}

/// The backdrop over the sky (`backdrop::draw`): the nebula band and
/// the haze in the mood's colours, the far stars, the planet, the near
/// stars. Under a full gloom the nebula clears and the far and mid
/// stars thin to half.
pub fn draw(game: &Game, canvas: &mut Canvas, area: Rect) {
    let warp = crate::backdrop::warp(&game.field);
    let travel = game.travel;
    let (now, next) = skies(game);
    let gloom = gloom(game);
    for (sky, blend) in [(Some(now), false), (next, true)] {
        let Some(sky) = sky else { continue };
        if warp < 1.0 && gloom != Gloom::Full {
            nebula(canvas, area, travel, sky, blend || gloom == Gloom::Half);
        }
        haze(canvas, area, sky, blend);
    }
    let thin = |layer: Layer| Layer {
        count: if gloom == Gloom::Full {
            layer.count / 2
        } else {
            layer.count
        },
        ..layer
    };
    let far = next.unwrap_or(now).far;
    let layers = [
        thin(Layer {
            color: far,
            ..LAYERS[0]
        }),
        thin(LAYERS[1]),
        LAYERS[2],
    ];
    let stars = Starfield {
        layers: &layers,
        ..STARS
    };
    stars.draw_layer(canvas, area, 0, travel, warp, game.steps);
    let title = game.phase == Phase::Ready;
    if warp < 1.0
        && let Some(((cx, cy), _)) = crate::backdrop::planet_at(travel, title)
    {
        let theme = game.field.theme();
        let at = (area.x + cx - PLANET_R, area.y + cy - PLANET_R);
        Sprite::new(planet_art(theme)).draw(canvas, at, &planet(theme), area);
    }
    for layer in 1..layers.len() {
        stars.draw_layer(canvas, area, layer, travel, warp, game.steps);
    }
}

/// The sky's haze on the field's left and right `HAZE_W` px: its level
/// on the outer third, a quarter on the middle third, none inside (a
/// blending sky lays the quarter only).
fn haze(canvas: &mut Canvas, area: Rect, sky: Sky, blend: bool) {
    let Some((color, level)) = sky.haze else {
        return;
    };
    let third = HAZE_W / 3;
    let outer = if blend { Dither::Quarter } else { level };
    for (from_edge, level) in [(0, outer), (third, Dither::Quarter)] {
        for x in [area.x + from_edge, area.x + area.w - from_edge - third] {
            let strip = Rect::new(x, area.y, third, area.h);
            dither(canvas, strip, level, color, area);
        }
    }
}

/// A faint nebula: a leaning lens of the sky's edge colour, its middle
/// rows in the core colour, both thinning outward through the dither
/// levels, and tapering at each end of each row.
fn nebula(canvas: &mut Canvas, area: Rect, travel: f32, sky: Sky, blend: bool) {
    let along = travel * NEBULA_SPEED + 400.0;
    let centre = along.rem_euclid(NEBULA_EVERY) as i32 - 40;
    for dy in -NEBULA_HALF..=NEBULA_HALF {
        let y = centre + dy;
        if !(0..FIELD_H as i32).contains(&y) {
            continue;
        }
        // The lens leans along a slow wave, at most a pixel a row.
        let lean = ((y as f32 * 0.04).sin() * 24.0) as i32;
        let mid = FIELD_W as i32 / 2 - 10 + lean;
        let t = dy as f32 / (NEBULA_HALF + 1) as f32;
        let reach = (NEBULA_REACH * (1.0 - t * t).sqrt()) as i32;
        let row = |from: i32, to: i32| Rect::new(area.x + from, area.y + y, to - from, 1);
        let lay = |canvas: &mut Canvas, rect: Rect, level: Option<Dither>, color: Rgb| {
            let level = if blend { Some(Dither::Quarter) } else { level };
            match level {
                None => fill(canvas, rect, area, color),
                Some(level) => dither(canvas, rect, level, color, area),
            }
        };
        let (edge, core) = rows_at(dy);
        if let Some(level) = edge {
            // The ends taper a level, over their last 16 px.
            let taper = 16;
            let (a, b) = (mid - reach, mid + reach);
            lay(canvas, row(a + taper, b - taper), level, sky.edge);
            if let Some(end) = level.map_or(Some(Dither::ThreeQuarters), thinner) {
                lay(canvas, row(a, a + taper), Some(end), sky.edge);
                lay(canvas, row(b - taper, b), Some(end), sky.edge);
            }
        }
        if let Some(level) = core {
            let reach = reach - 40;
            if reach > 0 {
                lay(canvas, row(mid - reach, mid + reach), level, sky.core);
            }
        }
    }
}

/// The level a step thinner, if any.
fn thinner(level: Dither) -> Option<Dither> {
    match level {
        Dither::ThreeQuarters => Some(Dither::Half),
        Dither::Half => Some(Dither::Quarter),
        Dither::Quarter => None,
    }
}

/// The nebula's edge and core at `dy` rows from its middle: absent
/// (`None`), solid (`Some(None)`) or dithered at a level.
pub fn rows_at(dy: i32) -> (Option<Option<Dither>>, Option<Option<Dither>>) {
    let edge = match dy.abs() {
        0..=13 => Some(None),
        14..=18 => Some(Some(Dither::ThreeQuarters)),
        19..=22 => Some(Some(Dither::Half)),
        23..=26 => Some(Some(Dither::Quarter)),
        _ => None,
    };
    let core = match dy.abs() {
        0..=3 => Some(None),
        4..=7 => Some(Some(Dither::Half)),
        8..=10 => Some(Some(Dither::Quarter)),
        _ => None,
    };
    (edge, core)
}
