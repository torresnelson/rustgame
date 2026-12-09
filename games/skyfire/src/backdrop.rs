//! The space behind the stations: three layers of stars drifting down at
//! their own speeds (parallax), a few of them twinkling slowly, now and
//! then a distant planet or a nebula band, and the hyperspace streaks of
//! the jump between sectors. Everything comes from the distance travelled
//! (`travel`, in steps of normal flight), so a frame never flickers. The
//! sky's mood ([`Sky`]) warms with the danger: the nebula, the far stars
//! and a haze on the field's sides. The stars, planet and dithering come
//! from the shared `sandbox_ui::pixel`.

use crate::palette::{Palette, Sky, field_ramps};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Starfield, dither, fill, hash, row_gradient, sphere,
};
use skyfire_core::{DOCK_STEPS, Field, HEIGHT as FIELD_H, Leg, SCROLL_SPEED, WIDTH as FIELD_W};

/// Far, mid and near stars: dimmer and slower the farther, and all slower
/// than the stations, which scroll at `SCROLL_SPEED` (they are nearer).
pub const LAYERS: [Layer; 3] = [
    Layer {
        count: 46,
        speed: 0.08,
        color: master::STAR_FAR,
    },
    Layer {
        count: 26,
        speed: 0.18,
        color: master::GREY,
    },
    Layer {
        count: 12,
        speed: 0.32,
        color: master::WHITE,
    },
];

/// The starfield over the whole field.
pub const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: FIELD_H as i32,
    layers: &LAYERS,
    drift: Drift::Down,
};

/// Planets drift this fast and come round every `PLANET_EVERY` px.
pub const PLANET_SPEED: f32 = 0.04;
pub const PLANET_EVERY: f32 = 900.0;
pub const PLANET_R: i32 = 20;
/// How far along its round the planet starts in play (`along` at travel
/// 0): the first one passes the field's middle in the first sector.
pub const PLANET_START: f32 = 140.0;
/// The same on the title screen: the second planet (pass 1, centred at
/// x 154) under the legend, its top at y 252, right of the waiting
/// fighter and left of the FULL button, drifting off the foot between
/// the scrap count and the music note, so it clears every line of the
/// title for its first 20 s and more.
pub const TITLE_PLANET_START: f32 = PLANET_EVERY + 292.0;
/// Nebula bands drift this fast and come round every `NEBULA_EVERY` px.
pub const NEBULA_SPEED: f32 = 0.06;
pub const NEBULA_EVERY: f32 = 700.0;
/// The jump: the last `WARP_IN` steps of a cleared sector speed up to
/// `WARP_MAX` times normal flight, the first `WARP_OUT` of the next slow
/// down again.
pub const WARP_IN: u32 = 90;
pub const WARP_OUT: u32 = 50;
pub const WARP_MAX: f32 = 24.0;

/// How much faster than normal the fighter flies now (0 when not
/// jumping).
pub fn warp(field: &Field) -> f32 {
    match field.leg {
        Leg::Clear(left) if left <= WARP_IN => {
            let p = 1.0 - left as f32 / WARP_IN as f32;
            WARP_MAX * p * p
        }
        _ => match arrived(field) {
            Some(since) if since < WARP_OUT => {
                let p = 1.0 - since as f32 / WARP_OUT as f32;
                WARP_MAX * p * p
            }
            _ => 0.0,
        },
    }
}

/// Steps since the fighter came out of a jump (into a sector, a dock or
/// home after the final), if it did.
fn arrived(field: &Field) -> Option<u32> {
    match field.leg {
        Leg::Waves if field.stage > 1 => Some(field.clock),
        Leg::Dock(left) => Some(DOCK_STEPS.saturating_sub(left)),
        _ => None,
    }
}

/// During the jump: how far the station left behind has dropped away
/// (px; off the bottom of the field two thirds of the way in), and the
/// world `y` that was the top of the screen when the jump began (nothing
/// beyond it shows: the fighter is leaving, not flying on).
pub fn station_drop(field: &Field) -> Option<(f32, f32)> {
    match field.leg {
        Leg::Clear(left) if left <= WARP_IN => {
            let p = 1.0 - left as f32 / WARP_IN as f32;
            let horizon = field.scroll - SCROLL_SPEED * (WARP_IN - left) as f32;
            Some((DROP_MAX * p * p, horizon))
        }
        _ => None,
    }
}

/// How far a station drops by the end of the jump.
pub const DROP_MAX: f32 = 2.4 * FIELD_H;

/// The haze on each side of the field is this many px wide.
pub const HAZE_W: i32 = 12;
/// A change of the sky's mood blends over this many steps: the old sky,
/// then a half dither of both for a third of it, then the new.
pub const SKY_FADE: u64 = 30;

/// The sky to draw: its mood, and while it changes the next one, half
/// dithered over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skies {
    pub now: Sky,
    pub blend: Option<Sky>,
}

/// The calm sky under everything on the field `area`: a row gradient
/// down SKY steps 3 to 0, one colour a fine row band (the era's line
/// colours; the backdrop's ceiling is SKY step 3).
pub fn draw_sky(canvas: &mut Canvas, area: Rect) {
    row_gradient(canvas, area, &field_ramps::SKY_ROWS, area);
}

/// Draw the whole backdrop on the field `area`, under `skies`; `title`
/// behind the title screen.
pub fn draw(
    canvas: &mut Canvas,
    area: Rect,
    (travel, warp, steps): (f32, f32, u64),
    planet: Palette,
    skies: Skies,
    title: bool,
) {
    for (sky, blend) in [(Some(skies.now), false), (skies.blend, true)] {
        let Some(sky) = sky else { continue };
        if warp < 1.0 {
            nebula(canvas, area, travel, sky, blend);
        }
        haze(canvas, area, sky, blend);
    }
    let far = skies.blend.unwrap_or(skies.now).far;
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
    stars.draw_layer(canvas, area, 0, travel, warp, steps);
    if warp < 1.0 {
        draw_planet(canvas, area, (travel, title), planet);
    }
    for layer in 1..LAYERS.len() {
        STARS.draw_layer(canvas, area, layer, travel, warp, steps);
    }
}

/// Where the planet is now (its centre in field px) and which one it is,
/// if one is passing; on the title screen (`title`) it keeps clear of
/// the words.
pub fn planet_at(travel: f32, title: bool) -> Option<((i32, i32), i64)> {
    let start = if title {
        TITLE_PLANET_START
    } else {
        PLANET_START
    };
    let along = travel * PLANET_SPEED + start;
    let pass = (along / PLANET_EVERY).floor() as i64;
    let y = along.rem_euclid(PLANET_EVERY) as i32 - PLANET_R;
    let x = 30 + (hash(pass, 4, 9) * (FIELD_W - 60.0)) as i32;
    (y - PLANET_R < FIELD_H as i32).then_some(((x, y), pass))
}

/// A planet lit from the top left, with bands on every other pass.
fn draw_planet(canvas: &mut Canvas, area: Rect, (travel, title): (f32, bool), palette: Palette) {
    if let Some(((cx, cy), pass)) = planet_at(travel, title) {
        let at = (area.x + cx, area.y + cy);
        sphere(canvas, at, PLANET_R, palette, pass % 2 == 1, area);
    }
}

/// The sky's haze on the field's left and right `HAZE_W` px (none when
/// calm); `blend` lays it on half the pixels only.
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
/// dithered at the edges; `blend` lays it on half the pixels only.
fn nebula(canvas: &mut Canvas, area: Rect, travel: f32, sky: Sky, blend: bool) {
    let along = travel * NEBULA_SPEED + 400.0;
    let centre = along.rem_euclid(NEBULA_EVERY) as i32 - 40;
    for dy in -22..22 {
        let y = centre + dy;
        if !(0..FIELD_H as i32).contains(&y) {
            continue;
        }
        // The band leans: each row shifted along a slow wave.
        let lean = ((y as f32 * 0.07).sin() * 30.0) as i32;
        let (from, to) = (lean - 40, FIELD_W as i32 + lean - 60);
        let color = if dy.abs() < 6 { sky.core } else { sky.edge };
        if dy.abs() < 16 && !blend {
            fill(
                canvas,
                Rect::new(area.x + from, area.y + y, to - from, 1),
                area,
                color,
            );
        } else {
            let row = Rect::new(area.x + from, area.y + y, to - from, 1);
            dither(canvas, row, Dither::Half, color, area);
        }
    }
}
