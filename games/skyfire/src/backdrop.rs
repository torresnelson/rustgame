//! The space behind the stations: three layers of stars drifting down at
//! their own speeds (parallax), a few of them twinkling slowly, now and
//! then a distant planet or a nebula band, and the hyperspace streaks of
//! the jump between sectors. Everything comes from the distance travelled
//! (`travel`, in steps of normal flight), so a frame never flickers.

use crate::paint::{fill, hash};
use crate::palette::{Palette, master};
use pixelfont::Rect;
use sandbox_ui::{Canvas, Rgb};
use skyfire_core::{Field, HEIGHT as FIELD_H, Leg, SCROLL_SPEED, WIDTH as FIELD_W};

/// One layer of stars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub count: u32,
    /// Pixels per step of normal flight (the stations scroll at
    /// `SCROLL_SPEED`, faster than any layer: they are nearer).
    pub speed: f32,
    pub color: Rgb,
}

/// Far, mid and near stars: dimmer and slower the farther.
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

/// Planets drift this fast and come round every `PLANET_EVERY` px.
pub const PLANET_SPEED: f32 = 0.04;
pub const PLANET_EVERY: f32 = 900.0;
pub const PLANET_R: i32 = 20;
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
        Leg::Waves if field.stage > 1 && field.clock < WARP_OUT => {
            let p = 1.0 - field.clock as f32 / WARP_OUT as f32;
            WARP_MAX * p * p
        }
        _ => 0.0,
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

/// A star to draw: its top, and a streak `length` long in a jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub x: i32,
    pub y: i32,
    pub length: i32,
    pub color: Rgb,
}

/// The stars of `layer` after `travel`, `warp` streaking them; `steps`
/// times the twinkling.
pub fn stars(layer: usize, travel: f32, warp: f32, steps: u64) -> impl Iterator<Item = Star> {
    let Layer {
        count,
        speed,
        color,
    } = LAYERS[layer];
    (0..count).map(move |i| {
        let salt = layer as u64 + 1;
        let x = (hash(i as i64, 1, salt) * FIELD_W) as i32;
        let base = hash(i as i64, 2, salt) * FIELD_H;
        let y = (base + travel * speed).rem_euclid(FIELD_H) as i32;
        let length = 1 + (warp * speed * 5.0) as i32;
        // One star in five twinkles: dim for a quarter of a slow cycle.
        let phase = (hash(i as i64, 3, salt) * 64.0) as u64;
        let twinkles = layer > 0 && i % 5 == 0;
        let color = if twinkles && (steps + phase) % 64 < 16 {
            LAYERS[layer - 1].color
        } else {
            color
        };
        Star {
            x,
            y: y - length + 1,
            length,
            color,
        }
    })
}

/// Draw the whole backdrop on the field `area`.
pub fn draw(canvas: &mut Canvas, area: Rect, travel: f32, warp: f32, steps: u64, planet: Palette) {
    if warp < 1.0 {
        nebula(canvas, area, travel);
    }
    draw_layer(canvas, area, 0, travel, warp, steps);
    if warp < 1.0 {
        draw_planet(canvas, area, travel, planet);
    }
    for layer in 1..LAYERS.len() {
        draw_layer(canvas, area, layer, travel, warp, steps);
    }
}

fn draw_layer(canvas: &mut Canvas, area: Rect, layer: usize, travel: f32, warp: f32, steps: u64) {
    for star in stars(layer, travel, warp, steps) {
        let rect = Rect::new(area.x + star.x, area.y + star.y, 1, star.length);
        fill(canvas, rect, area, star.color);
        if star.y + star.length > FIELD_H as i32 {
            // A streak runs off the bottom and in again at the top.
            let over = star.y + star.length - FIELD_H as i32;
            fill(canvas, Rect::new(rect.x, area.y, 1, over), area, star.color);
        }
    }
}

/// Where the planet is now (its centre in field px) and which one it is,
/// if one is passing.
pub fn planet_at(travel: f32) -> Option<((i32, i32), i64)> {
    // Offset so the first planet is in view on the title screen.
    let along = travel * PLANET_SPEED + 140.0;
    let pass = (along / PLANET_EVERY).floor() as i64;
    let y = along.rem_euclid(PLANET_EVERY) as i32 - PLANET_R;
    let x = 30 + (hash(pass, 4, 9) * (FIELD_W - 60.0)) as i32;
    (y - PLANET_R < FIELD_H as i32).then_some(((x, y), pass))
}

/// A planet lit from the top left: lit cap, body, dark side, with a
/// dithered edge between body and dark side, and bands on every other
/// pass.
fn draw_planet(canvas: &mut Canvas, area: Rect, travel: f32, palette: Palette) {
    let Some(((cx, cy), pass)) = planet_at(travel) else {
        return;
    };
    let banded = pass % 2 == 1;
    let r = PLANET_R as f32;
    for dy in -PLANET_R..PLANET_R {
        let y = dy as f32 + 0.5;
        let half = (r * r - y * y).max(0.0).sqrt();
        let x0 = (-half).round() as i32;
        let x1 = half.round() as i32;
        let mut run: Option<(i32, Rgb)> = None;
        for dx in x0..=x1 {
            let color = (dx < x1).then(|| {
                let x = dx as f32 + 0.5;
                // Light from the top left: how far towards it this point is.
                let lit = -(x + y) / (r * std::f32::consts::SQRT_2);
                let dither = (dx + dy).rem_euclid(2) == 0;
                let band = banded && (dy + PLANET_R).rem_euclid(9) < 2;
                match lit {
                    l if l > 0.45 && !band => palette[2],
                    l if l > 0.5 && dither => palette[2],
                    l if l > -0.35 => palette[1],
                    l if l > -0.5 && dither => palette[1],
                    _ => palette[0],
                }
            });
            match (run, color) {
                (Some((_, c)), Some(color)) if c == color => {}
                _ => {
                    if let Some((start, c)) = run {
                        let rect = Rect::new(area.x + cx + start, area.y + cy + dy, dx - start, 1);
                        fill(canvas, rect, area, c);
                    }
                    run = color.map(|c| (dx, c));
                }
            }
        }
    }
}

/// A faint nebula band: solid in the middle, dithered at the edges.
fn nebula(canvas: &mut Canvas, area: Rect, travel: f32) {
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
        let color = if dy.abs() < 6 {
            master::MIDNIGHT
        } else {
            master::DUSK
        };
        if dy.abs() < 16 {
            fill(
                canvas,
                Rect::new(area.x + from, area.y + y, to - from, 1),
                area,
                color,
            );
        } else {
            for x in (from..to).filter(|x| (x + y).rem_euclid(2) == 0) {
                fill(canvas, Rect::new(area.x + x, area.y + y, 1, 1), area, color);
            }
        }
    }
}
