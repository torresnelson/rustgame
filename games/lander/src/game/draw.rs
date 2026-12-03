//! Drawing Lander: the sky with its planet, the lunar ground and pads,
//! the craft (turned with nearest-neighbour sampling), its flame and the
//! dust it kicks up, wrecks, the HUD, banners and the screens. Sprites
//! come from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    BEACON, CABIN, CRAFT_PIVOT, CRATER, CRATER_SMALL, DUST, FLAME, FLAME_TOP, ICON, LAND, LEGS,
    STAGE, WINDOW,
};
use lander_core::GROUND_TOP;
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Layer, Look, Sprite, Starfield, banner, dither, fill, frame, hash, logo,
    outlined, sphere,
};
use sandbox_ui::widgets::DIM as HELP;

/// The stars: far, mid and a few bright ones, still (the sky does not
/// scroll) but twinkling.
const STARS: [Layer; 3] = [
    Layer {
        count: 70,
        speed: 0.0,
        color: master::STAR_FAR,
    },
    Layer {
        count: 26,
        speed: 0.0,
        color: master::DIM,
    },
    Layer {
        count: 9,
        speed: 0.0,
        color: master::WHITE,
    },
];
/// The planet's radius and how high its centre hangs.
const EARTH_RADIUS: i32 = 12;
const EARTH_Y: i32 = 36;
/// Craters on the ground, at most.
const CRATERS: i64 = 14;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The wreck's fireball lasts this many steps.
const WRECK_BLAST: u32 = 40;
/// Dust flies when the engine fires this close to the ground.
const DUST_HEIGHT: f32 = 36.0;

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "LANDER", (x, y - 11), 3, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.mission.score.to_string(),
                "BEST" => self.best.to_string(),
                "LEVEL" => self.mission.level.to_string(),
                _ => {
                    self.draw_craft_left(canvas, rect);
                    continue;
                }
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        self.draw_readouts(canvas, layout);
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        let held = self.controls(Controls::default());
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let on = match button.action {
                "left" => held.left,
                "right" => held.right,
                "thrust" => held.thrust,
                _ => false,
            };
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            draw_button(
                canvas,
                &Button::new(button.action, text, button.rect),
                if on { GOLD } else { WHITE },
            );
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Craft left as small craft icons (one and a count when they do
    /// not fit).
    fn draw_craft_left(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("CRAFT"));
        let lives = self.mission.lives as i32;
        let (x, y) = center(rect);
        let icon = Sprite::new(&ICON);
        let fit = (rect.w - 8) / 10;
        if lives <= fit {
            let width = lives * 10 - 2;
            for i in 0..lives {
                icon.draw(
                    canvas,
                    (x - width / 2 + i * 10, y - 2),
                    &palette::CABIN,
                    rect,
                );
            }
        } else {
            icon.draw(canvas, (x - 16, y - 2), &palette::CABIN, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y), WHITE, 1);
        }
    }

    fn draw_readouts(&self, canvas: &mut Canvas, layout: &Layout) {
        let mission = &self.mission;
        let safety = mission.safety();
        let craft = mission.craft;
        let per_second = |speed: f32| ((speed * 60.0).round() as i32).to_string();
        let low_fuel = mission.fuel < LOW_FUEL;
        for &(name, rect) in &layout.readouts {
            let (value, safe) = match name {
                "HSPD" => (per_second(craft.vel.x), safety.horizontal),
                "VSPD" => (per_second(craft.vel.y), safety.vertical),
                "TILT" => {
                    let degrees = craft.angle.to_degrees().round() as i32;
                    (degrees.to_string(), safety.tilt)
                }
                "FUEL" => (mission.fuel.to_string(), !low_fuel),
                _ => {
                    let altitude = mission.altitude().round() as i32;
                    (altitude.to_string(), mission.pad_below().is_some())
                }
            };
            draw_box(canvas, rect, Some(name));
            // Low fuel blinks.
            let blink = name == "FUEL" && low_fuel && (self.steps / 15).is_multiple_of(2);
            let color = match (safe, blink) {
                (_, true) => master::MAROON,
                (true, _) => GREEN,
                (false, _) => RED,
            };
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), color, 2);
            if name == "FUEL" {
                // A gauge along the bottom of the box.
                let full = rect.w - 12;
                let left = full * mission.fuel as i32 / lander_core::FUEL as i32;
                let gauge = Rect::new(rect.x + 6, rect.y + rect.h - 7, full, 2);
                canvas.fill_rect(gauge, master::NIGHT);
                canvas.fill_rect(Rect::new(gauge.x, gauge.y, left, 2), color);
            }
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        fill(canvas, area, area, master::SPACE);
        let stars = Starfield {
            width: area.w,
            height: area.h,
            layers: &STARS,
            drift: sandbox_ui::pixel::Drift::Left,
        };
        stars.draw(canvas, area, 0.0, 0.0, self.steps);
        self.draw_earth(canvas, area);
        self.draw_far_range(canvas, area);
        self.draw_ground(canvas, area);
        self.draw_pads(canvas, layout);
        let mission = &self.mission;
        match mission.state {
            State::Crashed(left) => self.draw_wreck(canvas, layout, CRASH_STEPS - left),
            _ if self.phase != Phase::Over => {
                self.draw_dust(canvas, layout);
                self.draw_craft(canvas, layout);
            }
            _ => {}
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + 8),
                HELP,
                BLACK,
                1,
                area,
            );
        }
    }

    /// A blue planet over the horizon, its place set by the level.
    fn draw_earth(&self, canvas: &mut Canvas, area: Rect) {
        let mission = &self.mission;
        let along = hash(mission.seed as i64, i64::from(mission.level), 3);
        let x = area.x + 290 + (along * 40.0) as i32;
        let y = area.y + EARTH_Y;
        sphere(canvas, (x, y), EARTH_RADIUS, palette::EARTH, false, area);
        let land = Sprite::new(&LAND);
        land.draw(
            canvas,
            (x - EARTH_RADIUS, y - EARTH_RADIUS),
            &palette::LAND,
            area,
        );
    }

    /// Far mountains behind the ground, dim, their rim catching light,
    /// fading into the dark below like a far haze.
    fn draw_far_range(&self, canvas: &mut Canvas, area: Rect) {
        let seed = self.mission.seed as i64 + i64::from(self.mission.level);
        let phase = hash(seed, 1, 9) * 6.0;
        let base = area.y + GROUND_TOP as i32 - 10;
        let [body, haze, rim] = palette::FAR;
        for column in 0..area.w {
            let t = column as f32 / 30.0 + phase;
            let rise = 14.0 * t.sin().abs() + 9.0 * (t * 2.3 + 1.0).sin() + 6.0;
            let top = base - rise.max(0.0) as i32;
            let x = area.x + column;
            let solid = base + 6 - top;
            fill(canvas, Rect::new(x, top, 1, solid), area, body);
            dither(
                canvas,
                Rect::new(x, top + 1, 1, 3),
                Dither::Half,
                haze,
                area,
            );
            fill(canvas, Rect::new(x, top, 1, 1), area, rim);
            let fade = top + solid;
            dither(canvas, Rect::new(x, fade, 1, 8), Dither::Half, body, area);
            dither(
                canvas,
                Rect::new(x, fade + 8, 1, 10),
                Dither::Quarter,
                body,
                area,
            );
        }
    }

    /// The lunar ground: each column a lit rim (wider on faces towards
    /// the light), rock, then darker rock dithered in with depth; craters
    /// and pebbles over it.
    fn draw_ground(&self, canvas: &mut Canvas, area: Rect) {
        let terrain = &self.mission.terrain;
        let bottom = area.y + area.h;
        let [dark, rock, lit] = palette::ROCK;
        let ground = |x: i32| terrain.ground_y(x as f32 + 0.5);
        for column in 0..area.w {
            let x = area.x + column;
            let top = area.y + ground(column).round() as i32;
            let slope = ground(column + 2) - ground(column - 2);
            fill(canvas, Rect::new(x, top, 1, bottom - top), area, dark);
            let (rim, body) = match slope {
                // Rising to the right: the face looks up-left, into the
                // light.
                s if s < -1.5 => (3, 12),
                s if s > 1.5 => (0, 5),
                _ => (1, 10),
            };
            fill(canvas, Rect::new(x, top, 1, rim + body), area, rock);
            dither(
                canvas,
                Rect::new(x, top + rim + body, 1, 6),
                Dither::Half,
                rock,
                area,
            );
            dither(
                canvas,
                Rect::new(x, top + rim + body + 6, 1, 8),
                Dither::Quarter,
                rock,
                area,
            );
            if rim > 0 {
                fill(canvas, Rect::new(x, top, 1, rim), area, lit);
            } else {
                dither(canvas, Rect::new(x, top, 1, 2), Dither::Half, lit, area);
            }
        }
        // Craters and pebbles, placed by the seed.
        let seed = self.mission.seed as i64 ^ i64::from(self.mission.level) << 8;
        for k in 0..CRATERS {
            let cx = (hash(seed, k, 1) * area.w as f32) as i32;
            let depth = 6 + (hash(seed, k, 2) * 26.0) as i32;
            let small = hash(seed, k, 4) < 0.5;
            let rows: &[&str] = if small { &CRATER_SMALL } else { &CRATER };
            let (w, h) = Sprite::new(rows).size();
            // Only where the ground above is higher than the crater on
            // both sides, so none pokes into the sky.
            let surface = ground(cx).max(ground(cx + w)) as i32;
            let y = surface + depth;
            if y + h >= area.h - 1 {
                continue;
            }
            let on_pad = terrain
                .pads
                .iter()
                .any(|p| (cx as f32) < p.x1 + 4.0 && (cx + w) as f32 > p.x0 - 4.0);
            if on_pad && depth < 10 {
                continue;
            }
            Sprite::new(rows).draw(canvas, (area.x + cx, area.y + y), &palette::CRATER, area);
        }
        for k in 0..24 {
            let px = (hash(seed, k, 5) * area.w as f32) as i32;
            let depth = 4 + (hash(seed, k, 6) * 40.0) as i32;
            let y = area.y + ground(px).max(ground(px + 2)) as i32 + depth;
            let at = Rect::new(area.x + px, y, 2, 1);
            fill(canvas, at, area, lit);
            fill(canvas, Rect::new(at.x, y + 1, 2, 1), area, dark);
        }
    }

    /// Each pad: a metal plate set in the ground, with a beacon at each
    /// end that blinks red, green over the pad below, and its pay.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let mission = &self.mission;
        let below = mission.pad_below().copied();
        let landed = matches!(mission.state, State::Landed(_));
        let [shade, plate, shine] = palette::PAD;
        for pad in &mission.terrain.pads {
            let x0 = area.x + pad.x0.round() as i32;
            let x1 = area.x + pad.x1.round() as i32;
            let y = area.y + pad.y.round() as i32;
            let w = x1 - x0;
            fill(canvas, Rect::new(x0, y, w, 1), area, shine);
            fill(canvas, Rect::new(x0, y + 1, w, 2), area, plate);
            fill(canvas, Rect::new(x0, y + 3, w, 1), area, shade);
            // Rivets and hazard marks along the front.
            let mut rx = x0 + 2;
            while rx < x1 - 2 {
                fill(canvas, Rect::new(rx, y + 2, 2, 1), area, master::GOLD);
                rx += 6;
            }
            let lit = below == Some(*pad);
            let colors = if lit {
                palette::BEACON_LIT
            } else {
                palette::BEACON
            };
            let speed = if lit && landed { 6 } else { 20 };
            let on = frame(self.steps + pad.x0 as u64, speed, 2) == 0;
            let lamp = Sprite::new(&BEACON[if on { 0 } else { 1 }]);
            for (bx, flip) in [(x0 - 4, false), (x1, true)] {
                let ground = mission.terrain.ground_y((bx - area.x) as f32 + 2.0);
                let by = area.y + ground.round() as i32 - 6;
                let look = if flip { Look::FLIP_X } else { Look::PLAIN };
                lamp.draw_as(canvas, (bx, by), &colors, look, area);
            }
            let color = if lit { master::LEAF } else { master::GOLD };
            let text = format!("X{}", pad.multiplier);
            let text_y = (y + 11).min(area.y + area.h - 6);
            outlined(
                canvas,
                &text,
                ((x0 + x1) / 2, text_y),
                color,
                BLACK,
                1,
                area,
            );
        }
    }

    /// Dust thrown out either side of the craft when it fires low.
    fn draw_dust(&self, canvas: &mut Canvas, layout: &Layout) {
        let mission = &self.mission;
        let height = mission.altitude();
        if !mission.thrusting || height > DUST_HEIGHT {
            return;
        }
        let area = layout.field_rect();
        let x = mission.craft.pos.x;
        let ground = mission.terrain.ground_y(x);
        let spread = ((self.steps % 12) as f32 * 0.8 + 6.0) * (1.0 - height / DUST_HEIGHT * 0.5);
        let puff = Sprite::new(&DUST[frame(self.steps, 4, 2)]);
        for (side, look) in [(-1.0, Look::PLAIN), (1.0, Look::FLIP_X)] {
            let px = x + side * spread;
            let at = layout.to_canvas(Vec2::new(px, ground - 3.0));
            let dx = if side < 0.0 { -8 } else { 0 };
            puff.draw_as(
                canvas,
                (at.0.round() as i32 + dx, at.1.round() as i32),
                &palette::DUST,
                look,
                area,
            );
        }
    }

    /// The craft in its layers, turned to its angle: the flame behind,
    /// legs (green when a touch now would land), the stage, the cabin
    /// and its window.
    fn draw_craft(&self, canvas: &mut Canvas, layout: &Layout) {
        let mission = &self.mission;
        let craft = mission.craft;
        let area = layout.field_rect();
        let at = layout.to_canvas(craft.pos);
        let angle = craft.angle;
        if mission.thrusting {
            let rows = &FLAME[frame(self.steps, 3, 3)];
            let pivot = (3.5, -FLAME_TOP);
            rotated(canvas, rows, &palette::FLAME, at, pivot, angle, area);
        }
        let ready = mission.safety().all() && mission.pad_below().is_some();
        let legs = if ready {
            palette::LEGS_READY
        } else {
            palette::LEGS
        };
        for (rows, colors) in [
            (&LEGS, legs),
            (&STAGE, palette::STAGE),
            (&CABIN, palette::CABIN),
            (&WINDOW, palette::WINDOW),
        ] {
            rotated(canvas, rows, &colors, at, CRAFT_PIVOT, angle, area);
        }
    }

    /// A fireball where the craft hit, and its pieces flying out and
    /// falling, `age` steps after the crash.
    fn draw_wreck(&self, canvas: &mut Canvas, layout: &Layout, age: u32) {
        let area = layout.field_rect();
        let craft = self.mission.craft;
        let (cx, cy) = layout.to_canvas(craft.pos);
        let seed = (craft.pos.x * 7.0 + craft.pos.y * 13.0) as i64;
        let burst = Burst {
            center: (cx.round() as i32, cy.round() as i32),
            age,
            steps: WRECK_BLAST,
            scale: 2,
            speed: 0.8,
            seed,
        };
        FIRE.draw(canvas, burst, area);
        let t = age as f32;
        let mut debris =
            fastrand::Rng::with_seed(self.mission.seed ^ u64::from(self.mission.lives));
        for i in 0..10 {
            let angle = debris.f32() * std::f32::consts::TAU;
            let speed = 0.2 + debris.f32() * 0.5;
            let rise = Vec2::new(angle.sin(), -angle.cos().abs()) * (speed * t.min(40.0));
            let fall = Vec2::new(0.0, 0.004 * t * t);
            let mut point = craft.pos + rise + fall;
            point.y = point.y.min(self.mission.terrain.ground_y(point.x) - 1.0);
            point.x = point.x.clamp(1.0, FIELD_W - 1.0);
            point.y = point.y.max(1.0);
            let (x, y) = layout.to_canvas(point);
            let (x, y) = (x.round() as i32, y.round() as i32);
            let color = palette::PIECES[i % palette::PIECES.len()];
            fill(canvas, Rect::new(x - 1, y - 1, 3, 2), area, color);
            fill(canvas, Rect::new(x - 1, y + 1, 3, 1), area, master::BLACK);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.mission.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO PLAY", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    self.draw_banner(canvas, area, text, age);
                } else if self.mission.fuel == 0 && self.mission.state == State::Flying {
                    let colors = palette::PLATE_CRASH;
                    self.draw_banner_in(canvas, area, "NO FUEL", BANNER_GROW, colors, true);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(area.x + 40, area.y + 100 - height / 2, area.w - 80, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner in its event's colours: teal for a level, green for a
    /// landing, red with hazard stripes for a crash.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (colors, warn) = if text.starts_with("LANDED") {
            (palette::PLATE_LANDED, false)
        } else if text == "CRASHED" {
            (palette::PLATE_CRASH, true)
        } else {
            (palette::PLATE_LEVEL, false)
        };
        self.draw_banner_in(canvas, area, text, age, colors, warn);
    }

    fn draw_banner_in(
        &self,
        canvas: &mut Canvas,
        area: Rect,
        text: &str,
        age: u64,
        colors: Palette,
        warn: bool,
    ) {
        let (band, open) = banner::opening(area, area.y + 64, 26, age, BANNER_GROW);
        let stripes = warn.then_some((master::BLACK, self.steps as i32 / 2));
        banner::plate(canvas, band, colors, stripes, area);
        if open && !(warn && (self.steps / 10) % 3 == 2) {
            let color = if warn { WHITE } else { GOLD };
            title(canvas, text, (area.x + area.w / 2, band.y + 13), color, 2);
        }
    }

    /// The ready screen: the logo, how to start, the best score and a
    /// short legend, over the sky with the craft waiting.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "LANDER",
            (middle, area.y + 22),
            4,
            &palette::LOGO,
            area,
        );
        centered(
            canvas,
            "SET IT DOWN SOFTLY",
            (middle, area.y + 62),
            master::ICE,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            outlined(
                canvas,
                "TAP OR PRESS SPACE",
                (middle, area.y + 82),
                WHITE,
                BLACK,
                1,
                area,
            );
        }
        let best = format!("BEST {}", self.best);
        outlined(canvas, &best, (middle, area.y + 98), DIM, BLACK, 1, area);
        let panel = Rect::new(middle - 104, area.y + area.h - 78, 208, 70);
        draw_box(canvas, panel, None);
        let x = panel.x + 12;
        let mut y = panel.y + 12;
        let at = ((x + 6) as f32, (y + 2) as f32);
        for (rows, colors) in [
            (&LEGS, palette::LEGS_READY),
            (&STAGE, palette::STAGE),
            (&CABIN, palette::CABIN),
            (&WINDOW, palette::WINDOW),
        ] {
            rotated(canvas, rows, &colors, at, CRAFT_PIVOT, 0.0, panel);
        }
        label(canvas, "GREEN LEGS: SAFE TO LAND", (x + 20, y), WHITE, 1);
        y += 18;
        let [_, plate, shine] = palette::PAD;
        fill(canvas, Rect::new(x, y + 3, 13, 1), panel, shine);
        fill(canvas, Rect::new(x, y + 4, 13, 2), panel, plate);
        label(canvas, "NARROW PADS PAY MORE", (x + 20, y), WHITE, 1);
        y += 18;
        Sprite::new(&FLAME[1]).draw(canvas, (x + 3, y - 1), &palette::FLAME, panel);
        label(canvas, "FUEL LEFT IS A BONUS", (x + 20, y), WHITE, 1);
    }
}

/// Draw `rows` turned by `angle` about `pivot` (a point on the sprite,
/// in letters), with the pivot at `center` on the canvas: every pixel
/// samples the letter under it turned back (nearest neighbour), in runs
/// of one colour, clipped to `area`.
pub fn rotated(
    canvas: &mut Canvas,
    rows: &[&str],
    colors: &Palette,
    center: (f32, f32),
    pivot: (f32, f32),
    angle: f32,
    area: Rect,
) {
    let (w, h) = Sprite::new(rows).size();
    let (sin, cos) = angle.sin_cos();
    // Far enough to hold the sprite turned any way.
    let reach = ((w * w + h * h) as f32).sqrt() + pivot.0.abs().max(pivot.1.abs()) + 1.0;
    let reach = reach.ceil() as i32;
    let (cx, cy) = (center.0.floor() as i32, center.1.floor() as i32);
    let letter = |x: i32, y: i32| -> Option<Rgb> {
        let (dx, dy) = (x as f32 + 0.5 - center.0, y as f32 + 0.5 - center.1);
        // Turn back by the angle (the craft turns clockwise for a
        // positive angle on screen).
        let sx = pivot.0 + dx * cos + dy * sin;
        let sy = pivot.1 - dx * sin + dy * cos;
        if sx < 0.0 || sy < 0.0 {
            return None;
        }
        let (col, row) = (sx as usize, sy as usize);
        let byte = *rows.get(row)?.as_bytes().get(col)?;
        sandbox_ui::pixel::sprite::color_of(byte, colors)
    };
    for y in cy - reach..=cy + reach {
        if y < area.y || y >= area.y + area.h {
            continue;
        }
        let mut run: Option<(i32, Rgb)> = None;
        for x in cx - reach..=cx + reach + 1 {
            let color = letter(x, y);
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

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("CABIN", vec![&CABIN[..]]),
        ("WINDOW", vec![&WINDOW[..]]),
        ("STAGE", vec![&STAGE[..]]),
        ("LEGS", vec![&LEGS[..]]),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("LAND", vec![&LAND[..]]),
        ("CRATER", vec![&CRATER[..]]),
        ("CRATER_SMALL", vec![&CRATER_SMALL[..]]),
        ("BEACON", BEACON.iter().map(|f| &f[..]).collect()),
        ("DUST", DUST.iter().map(|f| &f[..]).collect()),
        ("ICON", vec![&ICON[..]]),
    ]
}
