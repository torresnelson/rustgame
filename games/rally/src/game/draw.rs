//! Drawing Rally: the road row by row (asphalt, lane dashes, rumble
//! strips, striped verges, guard rails, water under bridges, island
//! hedges, chequered checkpoints), the scenery beside it, pickups,
//! traffic, the car, the night's headlight cone, the HUD, banners and
//! the screens. Sprites come from `sprites`, colours from `palette`, the
//! shared pieces from `sandbox_ui::pixel`; everything on the field is
//! clipped to it.

use super::*;
use crate::palette::{self, Palette, Scenery};
use crate::sprites::{
    ARROW, BUSH, CACTUS, CAN, CAR, CAR_SIDE, GLASS, GLASS_SIDE, LIFE, OIL, RACER, RACER_GLASS,
    ROCK, TREE, TRUCK, TRUCK_GLASS,
};
use rally_core::{
    AHEAD, BEHIND, CAR_H, CAR_Y, CRASH_STEPS, FUEL_MAX, ItemKind, Kind, LOW_FUEL, MAX_SPEED,
    STAGE_LENGTH, Segment, Traffic, stage_at,
};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Burst, Look, Sprite, banner, fill, frame, hash, logo, outlined};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_sound_button, label, title,
};
use sandbox_ui::{Canvas, Rgb};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The headlight cone: from just ahead of the car this far up the
/// screen, its half width growing from `CONE_START` by `CONE_SPREAD`
/// a pixel.
const CONE_LENGTH: i32 = 150;
const CONE_START: f32 = 7.0;
const CONE_SPREAD: f32 = 0.42;
/// Scenery stands one per this many px of road on each side.
const SCENERY_EVERY: f32 = 22.0;
/// A crash's fire lasts this many steps.
const CRASH_BLAST: u32 = 40;
/// Lane dashes: this long, repeating every `DASH_EVERY` px of road.
const DASH: f32 = 8.0;
const DASH_EVERY: f32 = 20.0;

/// A traffic car's body, glass and colours (before night).
fn traffic_art(kind: Kind) -> (&'static [&'static str], &'static [&'static str], Palette) {
    match kind {
        Kind::Car => (&CAR, &GLASS, palette::SEDAN),
        Kind::Truck => (&TRUCK, &TRUCK_GLASS, palette::TRUCK),
        Kind::Changer => (&CAR, &GLASS, palette::CHANGER),
        Kind::Racer => (&RACER, &RACER_GLASS, palette::RACER),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "RALLY", (x, y - 11), 3, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.race.score(),
                "BEST" => self.best.max(self.race.score()),
                "STAGE" => self.race.stage,
                _ => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for &(name, rect) in &layout.gauges {
            self.draw_gauge(canvas, name, rect);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let rect = button.rect;
            let braking = button.action == "brake" && self.held.brake;
            draw_box(canvas, rect, None);
            if braking {
                let inner = Rect::new(rect.x + 4, rect.y + 4, rect.w - 8, rect.h - 8);
                fill(canvas, inner, rect, master::MAROON);
            }
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            let color = if braking { GOLD } else { WHITE };
            centered(canvas, text, center(rect), color, 2);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Cars left as tiny cars (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.race.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        let icon = Sprite::new(&LIFE);
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                icon.draw(canvas, (x - width / 2 + i * 9, y - 3), &palette::LIFE, rect);
            }
        } else {
            icon.draw(canvas, (x - 14, y - 3), &palette::LIFE, rect);
            label(canvas, &format!("X{lives}"), (x - 4, y - 1), WHITE, 1);
        }
    }

    /// SPEED or FUEL: a bar of segments and the value under it.
    fn draw_gauge(&self, canvas: &mut Canvas, name: &str, rect: Rect) {
        draw_box(canvas, rect, Some(name));
        let race = &self.race;
        let (share, text) = if name == "SPEED" {
            let kmh = (race.car.speed * KMH_PER_SPEED).round() as u32;
            (race.car.speed / MAX_SPEED, format!("{kmh} KM/H"))
        } else {
            let litres = race.fuel.ceil() as u32;
            (race.fuel / FUEL_MAX, format!("{litres} L"))
        };
        let segments = 10;
        let width = (rect.w - 16) / segments;
        let x0 = rect.x + (rect.w - width * segments) / 2;
        let lit = (share * segments as f32).ceil() as i32;
        let low = name == "FUEL" && race.fuel < LOW_FUEL;
        let blink = low && (self.steps / 15).is_multiple_of(2);
        for i in 0..segments {
            let color = if i >= lit {
                master::DUSK
            } else if name == "FUEL" {
                if low { master::RED } else { master::GOLD }
            } else if i < 5 {
                master::GREEN
            } else if i < 8 {
                master::GOLD
            } else {
                master::RED
            };
            let seg = Rect::new(x0 + i * width, rect.y + 10, width - 1, 8);
            fill(canvas, seg, rect, color);
            if i < lit {
                fill(
                    canvas,
                    Rect::new(seg.x, seg.y, seg.w, 1),
                    rect,
                    master::WHITE,
                );
            }
        }
        let color = if blink { master::RED } else { WHITE };
        centered(canvas, &text, (rect.x + rect.w / 2, rect.y + 28), color, 1);
    }

    /// The screen row of road distance `s`.
    fn row_of(&self, area: Rect, s: f32) -> i32 {
        area.y + (CAR_Y - (s - self.race.distance)).round() as i32
    }

    /// The headlight cone's span on screen row `y`, at night with the
    /// car on the road.
    fn cone(&self, layout: &Layout, y: i32) -> Option<(i32, i32)> {
        let car = self.car_on_screen(layout)?;
        let ahead = car.1 - CAR_H as i32 / 2 - y;
        if !(0..CONE_LENGTH).contains(&ahead) {
            return None;
        }
        let half = (CONE_START + ahead as f32 * CONE_SPREAD) as i32;
        Some((car.0 - half, car.0 + half))
    }

    /// The car's centre on screen, unless it is crashed.
    fn car_on_screen(&self, layout: &Layout) -> Option<(i32, i32)> {
        if matches!(self.race.state, State::Down(_, Cause::Crash)) {
            return None;
        }
        let area = layout.field_rect();
        Some((
            layout.origin_x() + self.race.car.x.round() as i32,
            area.y + CAR_Y as i32,
        ))
    }

    /// Whether field point `(x, y)` (screen) is lit: always by day, in
    /// the cone by night.
    fn lit(&self, layout: &Layout, s: f32, (x, y): (i32, i32)) -> bool {
        if Theme::of_stage(stage_at(s)) != Theme::Night {
            return true;
        }
        self.cone(layout, y)
            .is_some_and(|(x0, x1)| (x0..=x1).contains(&x))
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        let ox = layout.origin_x();
        let distance = self.race.distance;
        for y in area.y..area.y + area.h {
            let s = distance + CAR_Y - (y - area.y) as f32;
            let seg = self.race.road.at(s);
            let theme = Theme::of_stage(stage_at(s));
            let row = Rect::new(area.x, y, area.w, 1);
            draw_row(canvas, row, ox, s, &seg, &palette::scenery(theme, false));
            if theme == Theme::Night
                && let Some((x0, x1)) = self.cone(layout, y)
            {
                let lit = Rect::new(x0.max(area.x), y, x1 - x0 + 1, 1);
                if let Some(clip) = sandbox_ui::pixel::paint::clip(lit, row) {
                    draw_row(canvas, clip, ox, s, &seg, &palette::scenery(theme, true));
                }
            }
        }
        self.draw_scenery(canvas, layout);
        let race = &self.race;
        for item in &race.items {
            let x = ox + item.x(&race.road).round() as i32;
            let y = self.row_of(area, item.s);
            let at = (x, y);
            match item.kind {
                ItemKind::Fuel => {
                    let bob = frame(self.steps + item.s as u64, 10, 2) as i32;
                    let can = Sprite::new(&CAN);
                    can.draw_centered(
                        canvas,
                        (x + 2, y + 2),
                        &solid(master::BLACK),
                        Look::PLAIN,
                        area,
                    );
                    can.draw_centered(canvas, (x, y - bob), &palette::CAN, Look::PLAIN, area);
                }
                ItemKind::Oil if self.lit(layout, item.s, at) => {
                    Sprite::new(&OIL).draw_centered(canvas, at, &palette::OIL, Look::PLAIN, area);
                }
                ItemKind::Oil => {}
            }
        }
        for car in &race.traffic {
            self.draw_traffic(canvas, layout, car);
        }
        self.draw_car(canvas, layout);
        for racer in race.warnings() {
            let x = ox + racer.x(&race.road).round() as i32;
            if frame(self.steps, 6, 2) == 0 {
                let at = (x, area.y + area.h - 6);
                Sprite::new(&ARROW).draw_centered(canvas, at, &palette::WARNING, Look::PLAIN, area);
            }
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + area.w - 32, area.y + 8),
                DIM,
                master::BLACK,
                1,
                area,
            );
        }
    }

    /// Trees, bushes, cacti and rocks beyond the barriers, and hedges on
    /// islands: placed by a hash of their place on the road, so they
    /// scroll with it.
    fn draw_scenery(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let ox = layout.origin_x();
        let road = &self.race.road;
        let bottom = self.race.distance - BEHIND - 24.0;
        let top = self.race.distance + AHEAD + 24.0;
        let first = (bottom / SCENERY_EVERY).floor() as i64;
        let last = (top / SCENERY_EVERY).ceil() as i64;
        for n in first..=last {
            let s = n as f32 * SCENERY_EVERY;
            let seg = road.at(s);
            let theme = Theme::of_stage(stage_at(s));
            let y = self.row_of(area, s);
            if seg.core() > 3.0 {
                let at = (ox + seg.centre.round() as i32, y);
                let colors = palette::scenery(theme, self.lit(layout, s, at));
                let (art, look): (&[&str], Palette) = if theme == Theme::Desert {
                    (&ROCK, colors.rock)
                } else {
                    (&BUSH, colors.plant)
                };
                Sprite::new(art).draw_centered(canvas, at, &look, Look::PLAIN, area);
            }
            if seg.bridge || road.at(s + 12.0).bridge || road.at(s - 12.0).bridge {
                continue;
            }
            let (left, right) = seg.barriers();
            for (side, edge) in [(-1.0, left), (1.0, right)] {
                for k in 0..2 {
                    let roll = hash(n, k + side as i64 * 7, 61);
                    if roll < 0.35 {
                        continue;
                    }
                    let out = 10.0 + k as f32 * 34.0 + hash(n, k, 67) * 22.0;
                    let x = ox + (edge + side * out).round() as i32;
                    let at = (x, y);
                    let colors = palette::scenery(theme, self.lit(layout, s, at));
                    let (art, palette): (&[&str], Palette) = match theme {
                        Theme::Desert if roll < 0.7 => (&CACTUS, colors.plant),
                        Theme::Desert => (&ROCK, colors.rock),
                        _ if roll < 0.55 => (&BUSH, colors.plant),
                        _ => (&TREE, colors.plant),
                    };
                    let sprite = Sprite::new(art);
                    let shadow = solid(colors.wild[1]);
                    sprite.draw_centered(canvas, (x + 3, y + 3), &shadow, Look::PLAIN, area);
                    sprite.draw_centered(canvas, at, &palette, Look::PLAIN, area);
                }
            }
        }
    }

    fn draw_traffic(&self, canvas: &mut Canvas, layout: &Layout, car: &Traffic) {
        let area = layout.field_rect();
        let road = &self.race.road;
        let x = layout.origin_x() + car.x(road).round() as i32;
        let y = self.row_of(area, car.s);
        let (body, glass, colors) = traffic_art(car.kind);
        let lit = self.lit(layout, car.s, (x, y));
        let colors = if lit { colors } else { palette::SHADOW_CAR };
        let body = Sprite::new(body);
        let (w, h) = body.size();
        body.draw_centered(
            canvas,
            (x + 2, y + 2),
            &solid(master::BLACK),
            Look::PLAIN,
            area,
        );
        body.draw_centered(canvas, (x, y), &colors, Look::PLAIN, area);
        Sprite::new(glass).draw_centered(canvas, (x, y), &palette::GLASS, Look::PLAIN, area);
        let (left, top) = (x - w / 2, y - h / 2);
        if !lit {
            // Tail lights show in the dark.
            for dx in [2, w - 4] {
                fill(
                    canvas,
                    Rect::new(left + dx, top + h - 2, 2, 1),
                    area,
                    palette::TAIL,
                );
            }
        }
        let changing = car.blinking() || matches!(car.change, rally_core::Change::Move(_));
        if changing && frame(self.steps, 8, 2) == 0 {
            let dx = if car.to > car.lane { w - 2 } else { 0 };
            let [_, gold, cream] = palette::BLINKER;
            for (dy, color) in [(2, cream), (h - 4, gold)] {
                fill(canvas, Rect::new(left + dx, top + dy, 2, 2), area, color);
            }
        }
    }

    /// The rally car: spinning and burning after a crash, spinning on
    /// oil, blinking while invulnerable, shaking off the road.
    fn draw_car(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let race = &self.race;
        let x = layout.origin_x() + race.car.x.round() as i32;
        let y = area.y + CAR_Y as i32;
        let mut turn = 0;
        if let State::Down(left, Cause::Crash) = race.state {
            let age = CRASH_STEPS.saturating_sub(left);
            turn = ((age / 3).min(15) % 4) as usize;
            let burst = Burst {
                center: (x, y),
                age,
                steps: CRASH_BLAST,
                scale: 1,
                speed: 1.2,
                seed: x as i64,
            };
            if age > 30 && left % 8 < 4 {
                return;
            }
            self.draw_car_turned(canvas, area, (x, y), turn);
            FIRE.draw(canvas, burst, area);
            return;
        }
        if race.state == State::Over && !self.ran_dry() {
            return;
        }
        if race.car.skid > 0 {
            turn = ((race.car.skid / 4) % 4) as usize;
        }
        if race.car.invulnerable > 0 && (self.steps / 4) % 2 == 1 {
            return;
        }
        let shake = if race.car.offroad && race.car.speed > 0.5 {
            frame(self.steps, 2, 2) as i32 * 2 - 1
        } else {
            0
        };
        if race.car.offroad && race.car.speed > 0.5 {
            // Dust behind the wheels.
            let [_, sand, cream] = palette::DUST;
            for (i, dx) in [-5, 4].into_iter().enumerate() {
                let puff = frame(self.steps + i as u64, 3, 3) as i32;
                let at = Rect::new(x + dx - puff / 2, y + 9 + puff * 2, 2 + puff, 2);
                fill(canvas, at, area, if puff == 2 { cream } else { sand });
            }
        }
        self.draw_car_turned(canvas, area, (x + shake, y), turn);
        if turn == 0 && self.held.brake && race.car.speed > 0.0 {
            for dx in [-4, 2] {
                fill(
                    canvas,
                    Rect::new(x + shake + dx, y + 6, 2, 1),
                    area,
                    palette::TAIL,
                );
            }
        }
    }

    /// The car a quarter turn `turn` times round, centred on `at`.
    fn draw_car_turned(&self, canvas: &mut Canvas, area: Rect, (x, y): (i32, i32), turn: usize) {
        let flip = Look {
            flip_x: turn >= 2,
            flip_y: turn >= 2,
            scale: 1,
        };
        let (body, glass) = if turn.is_multiple_of(2) {
            (Sprite::new(&CAR), Sprite::new(&GLASS))
        } else {
            (Sprite::new(&CAR_SIDE), Sprite::new(&GLASS_SIDE))
        };
        body.draw_centered(canvas, (x + 2, y + 2), &solid(master::BLACK), flip, area);
        body.draw_centered(canvas, (x, y), &palette::CAR, flip, area);
        glass.draw_centered(canvas, (x, y), &palette::GLASS, flip, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.race.score());
        let stage = format!("STAGE {}", self.race.stage);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let heading = if self.ran_dry() {
                    "OUT OF FUEL"
                } else {
                    "GAME OVER"
                };
                let mut lines = vec![
                    (heading, GOLD),
                    (stage.as_str(), WHITE),
                    (score.as_str(), WHITE),
                ];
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
                    .filter(|(_, _, until)| self.steps < *until);
                if let Some((text, line, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, area, text, line, age);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(area.x + 16, area.y + 120 - height / 2, area.w - 32, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner across the upper field in the stage's colours (hazard
    /// stripes for a crash or an empty tank), a line under the text.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, line: &str, age: u64) {
        let height = if line.is_empty() { 26 } else { 38 };
        let (band, open) = banner::opening(area, area.y + 70, height, age, BANNER_GROW);
        let warning = text == "CRASH" || text == "OUT OF FUEL";
        if warning {
            let stripes = Some((master::BLACK, self.steps as i32 / 2));
            banner::plate(canvas, band, palette::HAZARD, stripes, area);
        } else {
            let plate = palette::scenery(self.race.theme(), false).plate;
            banner::plate(canvas, band, plate, None, area);
        }
        if !open {
            return;
        }
        let middle = area.x + area.w / 2;
        let color = if warning { master::WHITE } else { master::GOLD };
        title(canvas, text, (middle, band.y + 13), color, 2);
        if !line.is_empty() {
            outlined(
                canvas,
                line,
                (middle, band.y + 29),
                WHITE,
                master::BLACK,
                1,
                area,
            );
        }
    }

    /// The ready screen: the logo, how to start, the best score and a
    /// legend, over the start line with the car waiting.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "RALLY",
            (middle, area.y + 22),
            5,
            &palette::LOGO,
            area,
        );
        outlined(
            canvas,
            "COUNTRY ROAD RACER",
            (middle, area.y + 70),
            WHITE,
            master::RUST,
            1,
            area,
        );
        if (self.steps / 30) % 3 != 2 {
            outlined(
                canvas,
                "TAP OR PRESS SPACE",
                (middle, area.y + 88),
                GOLD,
                master::BLACK,
                1,
                area,
            );
        }
        let panel = Rect::new(middle - 104, area.y + 100, 208, 108);
        draw_box(canvas, panel, None);
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (panel.x + panel.w / 2, panel.y + 11), DIM, 1);
        let x = panel.x + 18;
        let mut y = panel.y + 30;
        let can = Sprite::new(&CAN);
        can.draw_centered(canvas, (x, y), &palette::CAN, Look::PLAIN, panel);
        label(canvas, "FUEL: FILLS THE TANK", (x + 16, y - 3), WHITE, 1);
        y += 20;
        Sprite::new(&OIL).draw_centered(canvas, (x, y), &palette::OIL, Look::PLAIN, panel);
        label(canvas, "OIL: MAKES YOU SKID", (x + 16, y - 3), WHITE, 1);
        y += 22;
        let car = Sprite::new(&CAR);
        car.draw_centered(canvas, (x, y), &palette::CHANGER, Look::PLAIN, panel);
        if frame(self.steps, 8, 2) == 0 {
            fill(canvas, Rect::new(x + 4, y - 6, 2, 2), panel, master::CREAM);
            fill(canvas, Rect::new(x + 4, y + 4, 2, 2), panel, master::GOLD);
        }
        label(canvas, "BLINKING: CHANGES LANE", (x + 16, y - 3), WHITE, 1);
        y += 22;
        Sprite::new(&RACER).draw_centered(canvas, (x, y), &palette::RACER, Look::PLAIN, panel);
        label(canvas, "RACERS COME FROM BEHIND", (x + 16, y - 3), WHITE, 1);
    }
}

/// One screen row of road, `row` clipped to where it is drawn: field
/// column 0 at screen `ox`, the road at `s` is `seg`.
fn draw_row(canvas: &mut Canvas, row: Rect, ox: i32, s: f32, seg: &Segment, colors: &Scenery) {
    let y = row.y;
    let at = |x: f32| ox + x.round() as i32;
    let span = |canvas: &mut Canvas, x0: i32, x1: i32, color: Rgb| {
        if x1 > x0 {
            fill(canvas, Rect::new(x0, y, x1 - x0, 1), row, color);
        }
    };
    let band = |every: f32| (s / every).floor() as i64 & 1;
    let (left, right) = seg.barriers();
    let (lx, rx) = (at(left), at(right));
    let (al, ar) = (at(seg.centre - seg.half), at(seg.centre + seg.half));
    // Beyond the barriers: wild ground, or water under a bridge.
    if seg.bridge {
        let [deep, water, foam] = colors.water;
        span(canvas, row.x, row.x + row.w, deep);
        let ripple = (s as i64).rem_euclid(12) < 2;
        for k in 0..12 {
            let x = row.x + ((hash(k, (s / 12.0) as i64, 71) * row.w as f32) as i32);
            span(canvas, x, x + 6, if ripple { foam } else { water });
        }
    } else {
        span(canvas, row.x, row.x + row.w, colors.wild[0]);
        if (s as i64).rem_euclid(3) == 0 {
            for k in 0..4 {
                let x = row.x + ((hash(k, s as i64, 73) * row.w as f32) as i32);
                if x < lx - 2 || x > rx + 1 {
                    span(canvas, x, x + 2, colors.wild[1]);
                }
            }
        }
    }
    // The verges, striped across, then the asphalt.
    let verge = colors.verge[band(16.0) as usize];
    span(canvas, lx, al, verge);
    span(canvas, ar, rx, verge);
    span(canvas, al, ar + 1, colors.asphalt);
    // The island: grass, its barrier core a dark hedge.
    if seg.island > 0.0 {
        let (il, ir) = (at(seg.centre - seg.island), at(seg.centre + seg.island));
        span(canvas, il, ir + 1, verge);
        if seg.core() > 0.0 {
            let (cl, cr) = (at(seg.centre - seg.core()), at(seg.centre + seg.core()));
            span(canvas, cl, cr + 1, colors.hedge);
        }
        for (x0, x1) in [(il - 2, il), (ir + 1, ir + 3)] {
            span(canvas, x0, x1, colors.rumble[band(8.0) as usize]);
        }
    }
    // Rumble strips, or a bridge's railings.
    if seg.bridge {
        let [post, rail, shine] = colors.rail;
        for x in [al - 3, ar + 1] {
            span(canvas, x, x + 3, rail);
            span(canvas, x, x + 1, shine);
            if (s as i64).rem_euclid(10) < 2 {
                span(canvas, x, x + 3, post);
            }
        }
    } else {
        let rumble = colors.rumble[band(8.0) as usize];
        span(canvas, al, al + 3, rumble);
        span(canvas, ar - 2, ar + 1, rumble);
        // The guard rail on the barrier line: posts every 12 px.
        let [post, rail, shine] = colors.rail;
        for x in [lx - 2, rx] {
            span(canvas, x, x + 2, rail);
            if (s as i64).rem_euclid(12) < 2 {
                span(canvas, x - 1, x + 3, post);
                span(canvas, x, x + 1, shine);
            }
        }
    }
    // Lane dashes, and the middle line where there is no island.
    if (s + 1000.0).rem_euclid(DASH_EVERY) < DASH {
        let mut lines = vec![seg.lane_x(-0.5), seg.lane_x(0.5)];
        if seg.island == 0.0 {
            lines.push(seg.centre);
        }
        for x in lines {
            let x = at(x);
            span(canvas, x - 1, x + 1, colors.line);
        }
    }
    // Chequers at the start line and every checkpoint.
    let gate = s.rem_euclid(STAGE_LENGTH);
    if (0.0..8.0).contains(&gate) {
        let row_check = (gate / 4.0) as i32;
        let mut x = al;
        while x <= ar {
            let check = ((x - al) / 4 + row_check) & 1;
            span(
                canvas,
                x,
                (x + 4).min(ar + 1),
                palette::CHEQUER[check as usize],
            );
            x += 4;
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("CAR", vec![&CAR[..]]),
        ("GLASS", vec![&GLASS[..]]),
        ("CAR_SIDE", vec![&CAR_SIDE[..], &GLASS_SIDE[..]]),
        ("RACER", vec![&RACER[..], &RACER_GLASS[..]]),
        ("TRUCK", vec![&TRUCK[..], &TRUCK_GLASS[..]]),
        ("CAN", vec![&CAN[..]]),
        ("OIL", vec![&OIL[..]]),
        ("TREE", vec![&TREE[..]]),
        ("BUSH", vec![&BUSH[..]]),
        ("CACTUS", vec![&CACTUS[..]]),
        ("ROCK", vec![&ROCK[..]]),
        ("ARROW", vec![&ARROW[..]]),
        ("LIFE", vec![&LIFE[..]]),
    ]
}
