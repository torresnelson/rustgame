//! The space behind the stations: three layers of stars drifting down at
//! their own speeds (parallax), a few of them twinkling slowly, now and
//! then a distant planet or a nebula band, and the hyperspace streaks of
//! the jump between sectors. Everything comes from the distance travelled
//! (`travel`, in steps of normal flight), so a frame never flickers. The
//! sky's mood ([`Sky`]) warms with the danger: the nebula, the far stars
//! and a haze on the field's sides. The stars, planet and dithering come
//! from the shared `sandbox_ui::pixel`.

use crate::palette::{Palette, Sky};
use pixelfont::Rect;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{Dither, Drift, Layer, Starfield, dither, fill, fine, hash, paint, sphere};
use sandbox_ui::{Canvas, Rgb};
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

/// The sky's line colours now: the mood's, or while it changes the
/// halfway colours of both (each 15-bit channel the mean of the two).
pub fn sky_rows(skies: Skies) -> [Rgb; 5] {
    let Some(next) = skies.blend else {
        return skies.now.rows;
    };
    let mean = |a: u8, b: u8| widen((i32::from(a >> 3) + i32::from(b >> 3)) / 2);
    std::array::from_fn(|i| {
        let (a, b) = (skies.now.rows[i], next.rows[i]);
        (mean(a.0, b.0), mean(a.1, b.1), mean(a.2, b.2))
    })
}

/// The sky under everything on the field `area`: a smooth gradient
/// down the mood's line colours, warmer with the danger over the whole
/// field (`scene_ramps`; never brighter than SKY step 3, the
/// backdrop's ceiling for the sky).
pub fn draw_sky(canvas: &mut Canvas, area: Rect, skies: Skies) {
    smooth_rows(canvas, area, &sky_rows(skies), area);
}

/// Fine rows the ordered dither between two neighbouring line colours
/// spans (a quarter, a half and three quarters, three rows each), so a
/// one-step change of a 15-bit channel never shows as an edge.
pub const SEAM_ROWS: i32 = 9;

/// A 5-bit channel back to 8 bits, its low 3 bits copied from the high
/// (`ramp::q5`).
fn widen(v: i32) -> u8 {
    let v = v.clamp(0, 31) as u8;
    (v << 3) | (v >> 2)
}

/// The `j`th of the one-step colours from `a` toward `b` (both 15-bit):
/// every 5-bit step of every channel in turn, each channel's steps
/// spread evenly along the way (the green first on a tie, then red,
/// then blue), so neighbours differ by one step of one channel.
fn line_colour(a: Rgb, b: Rgb, j: i32) -> Rgb {
    let five = |c: Rgb| {
        [
            i32::from(c.1 >> 3),
            i32::from(c.0 >> 3),
            i32::from(c.2 >> 3),
        ]
    };
    let (mut at, to) = (five(a), five(b));
    let d = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
    let mut taken = [0; 3];
    for _ in 0..j {
        // The channel whose next step is due soonest: step k of a
        // channel of |d| steps is due at (2k + 1) / (2 |d|).
        let due = |c: usize| (2 * taken[c] + 1, 2 * d[c].abs());
        let Some(c) = (0..3).filter(|&c| taken[c] < d[c].abs()).min_by(|&x, &y| {
            let ((nx, dx), (ny, dy)) = (due(x), due(y));
            (nx * dy).cmp(&(ny * dx)).then(x.cmp(&y))
        }) else {
            break;
        };
        taken[c] += 1;
        at[c] += d[c].signum();
    }
    (widen(at[1]), widen(at[0]), widen(at[2]))
}

/// 5-bit steps between two 15-bit colours, all channels together.
fn units(a: Rgb, b: Rgb) -> i32 {
    let d = |x: u8, y: u8| (i32::from(x >> 3) - i32::from(y >> 3)).abs();
    d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)
}

/// The line colours of fine row `row` of `rows` through `stops`: the
/// colour, and the next one with the share of an ordered dither it lays
/// over it at a seam. The stops are spaced by their colour distance (in
/// 5-bit steps), so every line colour holds about as many rows as the
/// next: the bands are as even as 15 bits allow.
pub fn line(stops: &[Rgb], row: i32, rows: i32) -> (Rgb, Option<(Rgb, Dither)>) {
    let Some(&first) = stops.first() else {
        return ((0, 0, 0), None);
    };
    let total: i32 = stops.windows(2).map(|p| units(p[0], p[1])).sum();
    if total == 0 || rows < 2 {
        return (first, None);
    }
    // Where the row falls along the whole path, in 1/1024 of a step.
    let mut along = row.clamp(0, rows - 1) * total * 1024 / (rows - 1);
    let unit_rows = ((rows - 1) / total).max(1);
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let n = units(a, b);
        if n == 0 {
            continue;
        }
        if along > n * 1024 {
            along -= n * 1024;
            continue;
        }
        let j = (along / 1024).min(n - 1);
        let frac = along - j * 1024; // 0..=1024 within step j
        let here = line_colour(a, b, j);
        let next = line_colour(a, b, j + 1);
        // The seam's half width, in 1/1024 of a step, at most half one.
        let half = (SEAM_ROWS * 1024 / 2 / unit_rows).min(512);
        let from = 512 - half;
        return if frac < from {
            (here, None)
        } else if frac >= 512 + half {
            (next, None)
        } else {
            let level = match (frac - from) * 3 / (2 * half).max(1) {
                0 => Dither::Quarter,
                1 => Dither::Half,
                _ => Dither::ThreeQuarters,
            };
            (here, Some((next, level)))
        };
    }
    (stops[stops.len() - 1], None)
}

/// A smooth top-to-bottom gradient over `rect` (logical) through the
/// 15-bit `stops`, clipped to `area`: one line colour a fine row, each
/// a single 5-bit step from the last, the steps joined by a few rows
/// of ordered dither (anchored to `area`). The era's line-colour sky
/// and panel fills, with no band to see.
pub fn smooth_rows(canvas: &mut Canvas, rect: Rect, stops: &[Rgb], area: Rect) {
    let fine_rect = fine::fine_area(canvas, rect);
    let Some(clipped) = paint::clip(fine_rect, fine::fine_area(canvas, area)) else {
        return;
    };
    let origin = fine::fine_area(canvas, area);
    let rows = fine_rect.h;
    for y in clipped.y..clipped.y + clipped.h {
        let (color, seam) = line(stops, y - fine_rect.y, rows);
        canvas.fill_fine(Rect::new(clipped.x, y, clipped.w, 1), color);
        let Some((next, level)) = seam else { continue };
        let mut x = clipped.x;
        while x < clipped.x + clipped.w {
            if level.covers(x - origin.x, y - origin.y) {
                let start = x;
                while x < clipped.x + clipped.w && level.covers(x - origin.x, y - origin.y) {
                    x += 1;
                }
                canvas.fill_fine(Rect::new(start, y, x - start, 1), next);
            } else {
                x += 1;
            }
        }
    }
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

/// A 4 x 4 ordered (Bayer) pattern: a fine pixel is lit at a cover of
/// `n` sixteenths when its rank is under `n`. The levels nest, so a
/// band's dots are a subset of the denser band's beside it.
const BAYER4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The haze's cover (sixteenths) in each of its three bands, from the
/// field's edge in, by its sky's level: it thins out toward the middle
/// in halves, so the edge fades instead of stopping at a line.
pub fn haze_cover(level: Dither) -> [u8; 3] {
    match level {
        Dither::Quarter => [4, 2, 1],
        Dither::Half => [8, 4, 2],
        Dither::ThreeQuarters => [12, 6, 3],
    }
}

/// The sky's haze on the field's left and right `HAZE_W` px (none when
/// calm): an ordered dither on the fine grid (hi-bit dots, half a field
/// px), anchored to the field, densest at the edge and thinning in three
/// bands (`haze_cover`); `blend` lays the quarter level only.
fn haze(canvas: &mut Canvas, area: Rect, sky: Sky, blend: bool) {
    let Some((color, mut level)) = sky.haze else {
        return;
    };
    if blend {
        level = Dither::Quarter;
    }
    let cover = haze_cover(level);
    let k = canvas.scale();
    let field = fine::fine_area(canvas, area);
    let width = HAZE_W * k;
    let band = width / cover.len() as i32;
    for y in 0..field.h {
        let rank = BAYER4[(y % 4) as usize];
        for from_edge in 0..width {
            let n = cover[(from_edge / band).min(2) as usize];
            // Each side's pattern mirrors the other's, edge to middle.
            if rank[(from_edge % 4) as usize] >= n {
                continue;
            }
            for x in [from_edge, field.w - 1 - from_edge] {
                let dot = Rect::new(field.x + x, field.y + y, 1, 1);
                fine::fill(canvas, dot, area, color);
            }
        }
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
