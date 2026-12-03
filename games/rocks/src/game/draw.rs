//! Drawing Rocks: deep space with a nebula, a dim planet and drifting
//! stars, rocks shaded from their outline with craters that tumble as
//! they turn, the ship turned to its heading with a thrust flame, dust
//! and fire blasts, the HUD and the screens. Sprites come from `sprites`,
//! colours from `palette`, the shared pieces (sprites, explosions,
//! banners, the logo) from `sandbox_ui::pixel`; everything on the field is
//! clipped to it.

use std::f32::consts::{SQRT_2, TAU};

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{FLAME, FLAME_ROW, LIFE_ICON, SHIP};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, hash, logo, outlined,
    ring, sphere,
};

/// Rocks are shaded in square cells this many pixels wide, for a chunky
/// 8-bit look.
pub const CELL: i32 = 2;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The ship's middle on its sprite (between the two middle columns and
/// rows), so it turns about its place in the rules.
const SHIP_MIDDLE: (f32, f32) = (8.0, 10.0);
/// How far the ship's art (with its flame) reaches from its middle.
const SHIP_REACH: f32 = 16.0;

/// Far, mid and near stars drifting slowly left, dimmer the farther.
const LAYERS: [Layer; 3] = [
    Layer {
        count: 56,
        speed: 0.02,
        color: master::STAR_FAR,
    },
    Layer {
        count: 26,
        speed: 0.05,
        color: master::GREY,
    },
    Layer {
        count: 10,
        speed: 0.1,
        color: master::WHITE,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: FIELD_H as i32,
    layers: &LAYERS,
    drift: Drift::Left,
};

/// The nebula: puffs of gas (centre and radii in field px), drawn as
/// dithered haze round a denser violet heart.
const NEBULA: [(f32, f32, f32, f32); 6] = [
    (250.0, 78.0, 58.0, 24.0),
    (292.0, 104.0, 46.0, 28.0),
    (214.0, 108.0, 38.0, 18.0),
    (318.0, 66.0, 30.0, 16.0),
    (84.0, 226.0, 52.0, 18.0),
    (120.0, 244.0, 34.0, 14.0),
];
/// The far planet's middle (field px) and radius.
const PLANET_AT: (i32, i32) = (56, 46);
const PLANET_R: i32 = 12;

/// Steps a blast lasts: a rock's dust cloud, and twice that for the ship.
pub const BOOM_STEPS: u32 = 20;

/// The colours, size and length of a blast.
fn boom_look(kind: Option<Size>) -> (sandbox_ui::pixel::Blast, i32, u32) {
    match kind {
        Some(Size::Large) => (palette::DUST, 2, BOOM_STEPS),
        Some(_) => (palette::DUST, 1, BOOM_STEPS),
        None => (FIRE, 2, 2 * BOOM_STEPS),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave,
                _ => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.pressed(button.action);
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Ships left as small ships (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        let icon = Sprite::new(&LIFE_ICON);
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                icon.draw(canvas, (x - width / 2 + i * 9, y - 2), &palette::SHIP, rect);
            }
        } else {
            icon.draw(canvas, (x - 14, y - 2), &palette::SHIP, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y - 1), WHITE, 1);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        fill(canvas, area, area, master::SPACE);
        draw_backdrop(canvas, area, self.steps);
        if self.phase == Phase::Ready {
            return;
        }
        let field = &self.field;
        for rock in &field.rocks {
            draw_rock(canvas, area, rock);
        }
        for boom in &self.booms {
            let (blast, scale, steps) = boom_look(boom.kind);
            let burst = Burst {
                center: layout.to_canvas(boom.pos),
                age: self.steps.saturating_sub(boom.step) as u32,
                steps,
                scale,
                speed: 1.1,
                seed: boom.seed,
            };
            blast.draw(canvas, burst, area);
        }
        for spark in &field.sparks {
            let (x, y) = layout.to_canvas(spark.pos);
            let (color, size) = match spark.life {
                20.. => (master::WHITE, 2),
                12.. => (master::GOLD, 2),
                6.. => (master::SCARLET, 1),
                _ => (master::RUST, 1),
            };
            fill(canvas, Rect::new(x, y, size, size), area, color);
        }
        for shot in &field.shots {
            // A little star: a white core with sky arms.
            let (x, y) = layout.to_canvas(shot.pos);
            fill(canvas, Rect::new(x - 1, y, 3, 1), area, palette::SHOT[1]);
            fill(canvas, Rect::new(x, y - 1, 1, 3), area, palette::SHOT[1]);
            fill(canvas, Rect::new(x, y, 1, 1), area, palette::SHOT[2]);
        }
        if let Some(ship) = &field.ship {
            // A shielded ship blinks.
            let hidden = ship.shield > 0 && (ship.shield / 6).is_multiple_of(2);
            if !hidden {
                self.draw_ship(canvas, area, ship);
            }
        }
        if !self.sound_on {
            let at = (area.x + 32, area.y + area.h - 8);
            outlined(canvas, "SOUND OFF", at, DIM, master::BLACK, 1, area);
        }
    }

    /// The ship turned to its heading, its flame flickering under it while
    /// it thrusts, a ring round it while shielded.
    fn draw_ship(&self, canvas: &mut Canvas, area: Rect, ship: &Ship) {
        let flame = &FLAME[((self.steps / 3) % 2) as usize];
        let (mx, my) = SHIP_MIDDLE;
        for at in copies(ship.pos, SHIP_REACH) {
            let centre = (area.x as f32 + at.x, area.y as f32 + at.y);
            if ship.thrusting {
                let top_left = (-mx, FLAME_ROW as f32 - my);
                let art = Turned::new(flame, top_left, centre, ship.angle);
                art.draw(canvas, &palette::FLAME, area);
            }
            let art = Turned::new(&SHIP, (-mx, -my), centre, ship.angle);
            art.draw(canvas, &palette::SHIP, area);
            if ship.shield > 0 {
                let middle = (centre.0 as i32, centre.1 as i32);
                ring(canvas, middle, 14, 1, palette::SHIELD[1], area);
                ring(canvas, middle, 13, 1, palette::SHIELD[0], area);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                if self.steps >= self.over_step + RESTART_STEPS {
                    lines.push(("TAP TO PLAY", DIM));
                }
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, area, text, age);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            area.x + 40,
            area.y + area.h / 2 - height / 2,
            area.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner on a band opening across the upper field: deep blue for a
    /// wave, green for an extra ship.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 40, 26, age, BANNER_GROW);
        let colors = if text == "EXTRA SHIP" {
            palette::PLATE_LIFE
        } else {
            palette::PLATE_WAVE
        };
        banner::plate(canvas, band, colors, None, area);
        if open {
            let middle = area.x + area.w / 2;
            outlined(
                canvas,
                text,
                (middle, band.y + 12),
                GOLD,
                master::BLACK,
                2,
                area,
            );
        }
    }

    /// The ready screen: the logo, a tagline, how to start, the best score
    /// and what each size of rock is worth, the rocks tumbling.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "ROCKS",
            (middle, area.y + 28),
            5,
            &palette::LOGO,
            area,
        );
        let tagline = "BREAK UP THE BELT";
        centered(canvas, tagline, (middle, area.y + 80), master::SAND, 1);
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, area.y + 104), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 122), DIM, 1);
        let turn = self.steps as f32 * 0.02;
        for (i, size) in Size::ALL.into_iter().enumerate() {
            let x = FIELD_W / 2.0 + (i as f32 - 1.0) * 84.0;
            let rock = Rock {
                pos: Vec2::new(x, 182.0),
                vel: Vec2::default(),
                size,
                angle: turn * (1.0 + i as f32 * 0.5),
                spin: 0.0,
                seed: 40 + i as u32,
            };
            draw_rock(canvas, area, &rock);
            let points = size.points().to_string();
            let at = (area.x + x as i32, area.y + 216);
            centered(canvas, &points, at, WHITE, 1);
        }
        let extra = "EXTRA SHIP EVERY 10000";
        let (w, _) = pixelfont::text_size(extra, 1);
        let x = middle - (w + 10) / 2;
        let icon = Sprite::new(&LIFE_ICON);
        icon.draw(canvas, (x, area.y + 244), &palette::SHIP, area);
        label(canvas, extra, (x + 10, area.y + 244), DIM, 1);
    }
}

/// Deep space: a dithered nebula, the far stars, a dim planet, then the
/// nearer stars, all drifting so slowly that the belt stays in front.
fn draw_backdrop(canvas: &mut Canvas, area: Rect, steps: u64) {
    let travel = steps as f32;
    nebula(canvas, area);
    STARS.draw_layer(canvas, area, 0, travel, 0.0, steps);
    let planet = (area.x + PLANET_AT.0, area.y + PLANET_AT.1);
    sphere(canvas, planet, PLANET_R, palette::PLANET, true, area);
    for layer in 1..LAYERS.len() {
        STARS.draw_layer(canvas, area, layer, travel, 0.0, steps);
    }
}

/// The nebula: each puff a dusk haze dithered at its edge round a violet
/// heart, also dithered where it fades.
fn nebula(canvas: &mut Canvas, area: Rect) {
    let levels: [(f32, Rgb, Option<Dither>); 4] = [
        (1.3, master::DUSK, Some(Dither::Half)),
        (1.0, master::DUSK, None),
        (0.65, master::DEEP_VIOLET, Some(Dither::Half)),
        (0.4, master::DEEP_VIOLET, None),
    ];
    for (scale, color, level) in levels {
        for &(cx, cy, rx, ry) in &NEBULA {
            let (rx, ry) = (rx * scale, ry * scale);
            for y in (cy - ry).ceil() as i32..(cy + ry) as i32 {
                let dy = (y as f32 + 0.5 - cy) / ry;
                let half = rx * (1.0 - dy * dy).max(0.0).sqrt();
                let x0 = (cx - half).round() as i32;
                let row = Rect::new(area.x + x0, area.y + y, (2.0 * half).round() as i32, 1);
                match level {
                    Some(level) => dither(canvas, row, level, color, area),
                    None => fill(canvas, row, area, color),
                }
            }
        }
    }
}

/// Where a rock's craters are, from its middle (turning with it), and how
/// big they are: three on a big rock, two on a medium, one on a small.
fn craters(rock: &Rock) -> ([(Vec2, f32); 3], usize) {
    let (count, size) = match rock.size {
        Size::Large => (3, 3.5),
        Size::Medium => (2, 2.5),
        Size::Small => (1, 1.5),
    };
    let seed = i64::from(rock.seed);
    let radius = rock.radius();
    let craters = std::array::from_fn(|k| {
        let k = k as i64;
        let angle = hash(seed, k, 7) * TAU + rock.angle;
        let reach = (0.2 + 0.35 * hash(seed, k, 8)) * radius;
        (Vec2::from_angle(angle) * reach, size)
    });
    (craters, count)
}

/// A rock in [`CELL`]-pixel squares filling its outline from the rules (so
/// what you see is what you hit): a dark rim, lit on its upper left and
/// shadowed on its lower right (dithered into the shadow), and craters
/// with a shadowed upper wall and a lit lower lip. Drawn again across each
/// edge it overlaps.
fn draw_rock(canvas: &mut Canvas, area: Rect, rock: &Rock) {
    let colors = palette::rock(rock.size);
    let radius = rock.radius();
    let cell = CELL as f32;
    let (craters, count) = craters(rock);
    let craters = &craters[..count];
    for at in copies(rock.pos, radius) {
        let cells =
            |c: f32| ((c - radius) / cell).floor() as i32..=((c + radius) / cell).ceil() as i32;
        for j in cells(at.y) {
            for i in cells(at.x) {
                let middle = Vec2::new((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell);
                let from = middle - at;
                if !rock.covers(from) {
                    continue;
                }
                let even = (i + j).rem_euclid(2) == 0;
                let color = rock_shade(rock, from, craters, even, colors);
                let rect = Rect::new(area.x + i * CELL, area.y + j * CELL, CELL, CELL);
                fill(canvas, rect, area, color);
            }
        }
    }
}

/// The colour of the rock's cell `from` its middle.
fn rock_shade(
    rock: &Rock,
    from: Vec2,
    craters: &[(Vec2, f32)],
    even: bool,
    colors: Palette,
) -> Rgb {
    let [dark, mid, light] = colors;
    let length = from.length().max(0.01);
    let outward = from * (1.0 + CELL as f32 / length);
    if !rock.covers(outward) {
        return dark;
    }
    for &(centre, size) in craters {
        let d = from - centre;
        let distance = d.length();
        if distance < size {
            return if d.x + d.y < 0.0 { dark } else { mid };
        }
        // The lower right lip catches the light.
        if distance < size + CELL as f32 && d.x + d.y > size {
            return light;
        }
    }
    // Light from the top left: how far towards it this cell is.
    let lit = -(from.x + from.y) / (rock.radius() * SQRT_2);
    match lit {
        l if l > 0.35 => light,
        l if l > -0.4 => mid,
        l if l > -0.5 && even => mid,
        _ => dark,
    }
}

/// Where to draw something at `pos` reaching `reach` px around it: once,
/// plus again across each edge it overlaps, so it wraps smoothly.
pub fn copies(pos: Vec2, reach: f32) -> Vec<Vec2> {
    let shifts = |at: f32, size: f32| {
        let mut shifts = vec![0.0];
        if at - reach < 0.0 {
            shifts.push(size);
        }
        if at + reach > size {
            shifts.push(-size);
        }
        shifts
    };
    let (xs, ys) = (shifts(pos.x, FIELD_W), shifts(pos.y, FIELD_H));
    xs.iter()
        .flat_map(|&dx| ys.iter().map(move |&dy| pos + Vec2::new(dx, dy)))
        .collect()
}

/// A sprite turned by `angle` (radians clockwise) about `centre` (canvas
/// px), its top-left `top_left` px from the centre before turning: each
/// pixel round it takes the letter it falls on when turned back, so the
/// art keeps its hard pixels at any heading.
struct Turned<'a> {
    rows: &'a [&'a str],
    top_left: (f32, f32),
    centre: (f32, f32),
    angle: f32,
}

impl<'a> Turned<'a> {
    fn new(rows: &'a [&'a str], top_left: (f32, f32), centre: (f32, f32), angle: f32) -> Self {
        Self {
            rows,
            top_left,
            centre,
            angle,
        }
    }

    /// The letter under canvas pixel `(x, y)`, if any.
    fn letter(&self, x: i32, y: i32) -> Option<u8> {
        let d = Vec2::new(
            x as f32 + 0.5 - self.centre.0,
            y as f32 + 0.5 - self.centre.1,
        );
        let local = d.rotated(-self.angle);
        let column = (local.x - self.top_left.0).floor();
        let row = (local.y - self.top_left.1).floor();
        if column < 0.0 || row < 0.0 {
            return None;
        }
        let line = self.rows.get(row as usize)?;
        line.as_bytes().get(column as usize).copied()
    }

    /// Draw in runs of one colour, clipped to `area`.
    fn draw(&self, canvas: &mut Canvas, palette: &Palette, area: Rect) {
        let (cx, cy) = (self.centre.0.floor() as i32, self.centre.1.floor() as i32);
        let reach = SHIP_REACH as i32;
        for y in cy - reach..=cy + reach {
            let mut run: Option<(i32, Rgb)> = None;
            for x in cx - reach..=cx + reach + 1 {
                let color = (x <= cx + reach)
                    .then(|| self.letter(x, y))
                    .flatten()
                    .and_then(|l| sandbox_ui::pixel::sprite::color_of(l, palette));
                match (run, color) {
                    (Some((_, c)), Some(color)) if c == color => {}
                    _ => {
                        if let Some((start, c)) = run {
                            fill(canvas, Rect::new(start, y, x - start, 1), area, c);
                        }
                        run = color.map(|c| (x, c));
                    }
                }
            }
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("SHIP", vec![&SHIP[..]]),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("LIFE_ICON", vec![&LIFE_ICON[..]]),
    ]
}
