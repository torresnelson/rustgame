//! Drawing Runner: the morning sky with clouds, mountains and hills in
//! parallax, the grass-edged ground cut by gaps, stone blocks, flyers,
//! gems, the robot, the HUD, banners and the screens. Sprites come from
//! `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    CLOUD, DUCK, EYE, EYE_AT, FLYER, GEM, GRASS, JUMP, RUN, SOIL, SPARKLE, STONE,
};
use runner_core::{DOWN_STEPS, Obstacle, RUNNER_W};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Sprite, banner, dither, fill, frame, gradient, hash, logo, outlined,
};

/// How fast each backdrop layer scrolls, as a share of the ground's
/// speed: far ones slower.
const CLOUD_SPEED: f32 = 0.15;
const MOUNTAIN_SPEED: f32 = 0.25;
const HILL_SPEED: f32 = 0.5;
/// Clouds repeat over this many pixels of their layer.
const CLOUD_SPAN: f32 = 480.0;
const CLOUDS: i64 = 4;
/// Mountains: one peak per this many pixels of their layer.
const PEAK_EVERY: f32 = 90.0;
/// Where the mountains and hills stand, above the ground line.
const MOUNTAIN_BASE: i32 = 22;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The sparks of a hit last this many steps.
const HIT_BLAST: u32 = 24;
/// A gem sparkles for 12 of every this many steps.
const SPARKLE_CYCLE: u64 = 48;

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "RUNNER", (x, y - 11), 3, &palette::LOGO, whole);
        }
        let speed = (self.run.speed() * 60.0 / PX_PER_METRE).round() as u32;
        for &(name, rect) in layout.stat_boxes.iter().chain(&layout.readouts) {
            let value = match name {
                "SCORE" => self.run.score().to_string(),
                "BEST" => self.best.max(self.run.score()).to_string(),
                "DIST" => format!("{}M", self.run.metres()),
                "GEMS" => self.run.gems.to_string(),
                _ => format!("{speed}M/S"),
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            if name == "GEMS" {
                // A gem beside the count.
                let (w, _) = pixelfont::text_size(&value, 2);
                let gem = Sprite::new(&GEM);
                gem.draw(canvas, (x - w / 2 - 7, y - 2), &palette::GEM, rect);
                centered(canvas, &value, (x + 6, y + 2), WHITE, 2);
                continue;
            }
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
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
                "jump" => held.jump,
                "duck" => held.duck,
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

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        let run = &self.run;
        let left = run.view_left();
        let ground = area.y + GROUND_Y as i32;
        let sky = Rect::new(area.x, area.y, area.w, ground - area.y);
        gradient(canvas, sky, &palette::SKY_BANDS, area);
        draw_clouds(canvas, area, left);
        draw_mountains(canvas, area, left);
        draw_hills(canvas, area, left);
        draw_ground(canvas, area, left);
        let to_x = |x: f32| area.x + (x - left).round() as i32;
        for o in &run.course.obstacles {
            let x = to_x(o.x);
            match o.kind {
                Kind::Gap => draw_gap(canvas, area, x, o),
                Kind::Block => draw_block(canvas, area, x, o),
                Kind::Flyer => {}
            }
        }
        for gem in &run.course.gems {
            let (x, y) = (to_x(gem.x), area.y + gem.y.round() as i32);
            self.draw_gem(canvas, area, (x, y), gem.x as u64);
        }
        for o in run
            .course
            .obstacles
            .iter()
            .filter(|o| o.kind == Kind::Flyer)
        {
            let top = ground - (o.h + FLYER_BOTTOM) as i32;
            let beat = frame(self.steps + o.x as u64, 6, 2);
            let flyer = Sprite::new(&FLYER[beat]);
            flyer.draw(canvas, (to_x(o.x), top), &palette::FLYER, area);
        }
        let feet = (to_x(run.runner.x), area.y + run.runner.y.round() as i32);
        self.draw_runner(canvas, area, feet);
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + 8),
                DIM,
                BLACK,
                1,
                area,
            );
        }
    }

    /// A gem bobbing at its centre `(x, y)`, now and then sparkling.
    fn draw_gem(&self, canvas: &mut Canvas, area: Rect, (x, y): (i32, i32), seed: u64) {
        let bob = frame(self.steps + seed, 12, 2) as i32;
        Sprite::new(&GEM).draw(canvas, (x - 4, y - 4 - bob), &palette::GEM, area);
        let beat = (self.steps + seed * 7) % SPARKLE_CYCLE;
        if beat < 12 {
            let size = [0, 1, 2, 1][(beat / 3) as usize];
            let sparkle = Sprite::new(&SPARKLE[size]);
            sparkle.draw(canvas, (x + 1, y - 8 - bob), &palette::SPARKLE, area);
        }
    }

    /// The robot, its left foot at `(x, feet)`: running, in the air,
    /// ducking, or blinking after a hit with sparks flying.
    fn draw_runner(&self, canvas: &mut Canvas, area: Rect, (x, feet): (i32, i32)) {
        let run = &self.run;
        let runner = run.runner;
        if let State::Down(left, Cause::Hit) = run.state {
            let age = DOWN_STEPS.saturating_sub(left);
            let burst = Burst {
                center: (x + RUNNER_W as i32, feet - STAND_H as i32 / 2),
                age,
                steps: HIT_BLAST,
                scale: 1,
                speed: 1.2,
                seed: x as i64,
            };
            FIRE.draw(canvas, burst, area);
            if left % 8 < 4 {
                return;
            }
        }
        // A shadow on the ground while in the air.
        let ground = area.y + GROUND_Y as i32;
        if !runner.on_ground
            && feet < ground
            && run.course.ground_under(runner.x, runner.x + RUNNER_W)
        {
            let width = (12 - (ground - feet) / 8).max(4);
            let shadow = Rect::new(x + 6 - width / 2, ground, width, 2);
            fill(canvas, shadow, area, palette::GRASS[0]);
        }
        let stride = (runner.x / 7.0) as usize % 4;
        let (rows, eye_y): (&[&str], i32) = if runner.ducking {
            (&DUCK[stride / 2][..], 2)
        } else if !runner.on_ground {
            let falling = (runner.vy > 0.0) as usize;
            (&JUMP[falling][..], EYE_AT.1 + falling as i32)
        } else if self.phase == Phase::Ready {
            (&RUN[1][..], EYE_AT.1 + 1)
        } else {
            (&RUN[stride][..], EYE_AT.1 + (stride % 2) as i32)
        };
        let robot = Sprite::new(rows);
        let top = feet - robot.size().1;
        robot.draw(canvas, (x, top), &palette::ROBOT, area);
        let blink = (self.steps % 150 < 6) as usize;
        let eye = Sprite::new(&EYE[blink]);
        eye.draw(canvas, (x + EYE_AT.0, top + eye_y), &palette::EYE, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let best = format!("BEST {}", self.best);
        let distance = format!("DIST {} M", self.run.metres());
        let score = format!("SCORE {}", self.run.score());
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![
                    ("GAME OVER", GOLD),
                    (distance.as_str(), WHITE),
                    (score.as_str(), WHITE),
                ];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                } else {
                    lines.push((best.as_str(), DIM));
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
                    let (band, open) = banner::opening(area, area.y + 28, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), GOLD, 2);
                    }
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

    /// The ready screen: the logo, how to start, the best score and a
    /// legend, over the morning with the robot waiting.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2 + 16;
        logo(
            canvas,
            "RUNNER",
            (middle, area.y + 14),
            4,
            &palette::LOGO,
            area,
        );
        outlined(
            canvas,
            "RUN, JUMP, DUCK, GRAB GEMS",
            (middle, area.y + 54),
            WHITE,
            master::NAVY,
            1,
            area,
        );
        if (self.steps / 30) % 3 != 2 {
            outlined(
                canvas,
                "TAP OR PRESS SPACE",
                (middle, area.y + 70),
                GOLD,
                BLACK,
                1,
                area,
            );
        }
        let panel = Rect::new(middle - 100, area.y + 82, 200, 72);
        draw_box(canvas, panel, None);
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 10), DIM, 1);
        let x = panel.x + 14;
        let mut y = panel.y + 22;
        Sprite::new(&STONE).draw(canvas, (x + 4, y - 1), &palette::STONE, panel);
        label(canvas, "JUMP BLOCKS AND GAPS", (x + 24, y), WHITE, 1);
        y += 16;
        let wings = frame(self.steps, 6, 2);
        Sprite::new(&FLYER[wings]).draw(canvas, (x, y - 2), &palette::FLYER, panel);
        label(canvas, "DUCK UNDER FLYERS", (x + 24, y), WHITE, 1);
        y += 16;
        Sprite::new(&GEM).draw(canvas, (x + 4, y - 1), &palette::GEM, panel);
        label(canvas, "GEMS: 10 POINTS", (x + 24, y), WHITE, 1);
    }
}

/// Clouds drifting slowly across the sky.
fn draw_clouds(canvas: &mut Canvas, area: Rect, left: f32) {
    let cloud = Sprite::new(&CLOUD);
    for k in 0..CLOUDS {
        let place = k as f32 * CLOUD_SPAN / CLOUDS as f32 + hash(k, 1, 31) * 60.0;
        let x = (place - left * CLOUD_SPEED).rem_euclid(CLOUD_SPAN) - 40.0;
        let y = 10 + (hash(k, 2, 31) * 46.0) as i32;
        let at = (area.x + x as i32, area.y + y);
        cloud.draw(canvas, at, &palette::CLOUD, area);
    }
}

/// Blue mountains, lit on the faces towards the top left, snow on the
/// high peaks: two overlapping ranges of peaks, each of its own height
/// and lean, so the skyline does not repeat.
fn draw_mountains(canvas: &mut Canvas, area: Rect, left: f32) {
    let ground = area.y + GROUND_Y as i32;
    let base = ground - MOUNTAIN_BASE;
    let [shade, lit, snow] = palette::MOUNTAIN;
    let scroll = left * MOUNTAIN_SPEED;
    for column in 0..area.w {
        let u = column as f32 + scroll;
        // The taller of the two ranges here: (height, lit face, peak).
        let (height, sunny, tall) = [(PEAK_EVERY, 0.0, 41), (PEAK_EVERY * 0.7, 37.0, 43)]
            .into_iter()
            .map(|(every, offset, salt)| {
                let at = (u + offset) / every;
                let peak = at.floor();
                let along = at - peak;
                let apex = 0.35 + hash(peak as i64, 5, salt) * 0.3;
                let tall = 22.0 + hash(peak as i64, 3, salt) * 38.0;
                let rise = if along < apex {
                    along / apex
                } else {
                    (1.0 - along) / (1.0 - apex)
                };
                (tall * rise, along < apex, tall)
            })
            .fold(
                (0.0, true, 0.0),
                |best, next| if next.0 > best.0 { next } else { best },
            );
        let top = base - height as i32;
        let x = area.x + column;
        let color = if sunny { lit } else { shade };
        fill(canvas, Rect::new(x, top, 1, ground - top), area, color);
        if tall > 46.0 {
            // Snow down to a ragged line under the peak.
            let line = (tall - 42.0) as i32 + (hash(u as i64, 4, 41) * 3.0) as i32;
            let cap = (height as i32 - (tall as i32 - line)).clamp(0, line);
            fill(canvas, Rect::new(x, top, 1, cap), area, snow);
        }
    }
}

/// Rolling green hills in front of the mountains, a lit rim on top and
/// bushes dithered darker towards the ground.
fn draw_hills(canvas: &mut Canvas, area: Rect, left: f32) {
    let ground = area.y + GROUND_Y as i32;
    let [dark, grass, rim] = palette::HILL;
    let scroll = left * HILL_SPEED;
    for column in 0..area.w {
        let u = (column as f32 + scroll) / 40.0;
        let height = 18.0 + 8.0 * u.sin() + 5.0 * (u * 2.3 + 1.0).sin();
        let top = ground - height as i32;
        let x = area.x + column;
        fill(canvas, Rect::new(x, top, 1, ground - top), area, grass);
        fill(canvas, Rect::new(x, top, 1, 1), area, rim);
        dither(canvas, Rect::new(x, top + 1, 1, 2), Dither::Half, rim, area);
        dither(
            canvas,
            Rect::new(x, ground - 8, 1, 4),
            Dither::Half,
            dark,
            area,
        );
        fill(canvas, Rect::new(x, ground - 4, 1, 4), area, dark);
    }
}

/// The ground: a grass edge over soil, in 16 px tiles that scroll with
/// the run.
fn draw_ground(canvas: &mut Canvas, area: Rect, left: f32) {
    let ground = area.y + GROUND_Y as i32;
    let bottom = area.y + area.h;
    let offset = (left.round() as i32).rem_euclid(16);
    let grass = Sprite::new(&GRASS);
    let soil = Sprite::new(&SOIL);
    let mut x = area.x - offset;
    while x < area.x + area.w {
        let mut y = ground + 5;
        let mut row = 0;
        while y < bottom {
            let shift = if row % 2 == 1 { 8 } else { 0 };
            soil.draw(canvas, (x - shift, y), &palette::SOIL, area);
            soil.draw(canvas, (x - shift + 16, y), &palette::SOIL, area);
            y += 8;
            row += 1;
        }
        grass.draw(canvas, (x, ground), &palette::GRASS, area);
        x += 16;
    }
}

/// A gap: a dark pit, its far wall lit, its near wall in shade.
fn draw_gap(canvas: &mut Canvas, area: Rect, x: i32, o: &Obstacle) {
    let ground = area.y + GROUND_Y as i32;
    let depth = area.y + area.h - ground;
    let w = o.w.round() as i32;
    let [earth, clod, _] = palette::SOIL;
    fill(canvas, Rect::new(x, ground, w, depth), area, master::BLACK);
    dither(
        canvas,
        Rect::new(x, ground, w, 6),
        Dither::Half,
        earth,
        area,
    );
    fill(canvas, Rect::new(x, ground, 2, depth), area, earth);
    fill(canvas, Rect::new(x + w - 3, ground, 3, depth), area, clod);
    fill(canvas, Rect::new(x + w - 3, ground, 1, depth), area, earth);
    // Grass hanging over both lips.
    let [moss, blade, _] = palette::GRASS;
    fill(canvas, Rect::new(x, ground, 3, 3), area, blade);
    fill(canvas, Rect::new(x + 1, ground + 3, 1, 2), area, moss);
    fill(canvas, Rect::new(x + w - 3, ground, 3, 3), area, blade);
    fill(canvas, Rect::new(x + w - 2, ground + 3, 1, 2), area, moss);
}

/// A block of stone bricks, lit on top and left, its joints staggered.
fn draw_block(canvas: &mut Canvas, area: Rect, x: i32, o: &Obstacle) {
    let ground = area.y + GROUND_Y as i32;
    let (w, h) = (o.w.round() as i32, o.h as i32);
    let rect = Rect::new(x, ground - h, w, h);
    let [mortar, stone, lit] = palette::STONE;
    // A drop shadow on the grass to the right.
    fill(
        canvas,
        Rect::new(x + w, ground - h + 3, 2, h - 3),
        area,
        palette::HILL[0],
    );
    fill(canvas, rect, area, stone);
    let mut row = 0;
    let mut y = rect.y + 7;
    while y < rect.y + rect.h {
        fill(canvas, Rect::new(x, y, w, 1), area, mortar);
        y += 7;
        row += 1;
    }
    for r in 0..=row {
        let top = rect.y + r * 7;
        let shift = if r % 2 == 0 { 7 } else { 3 };
        let mut jx = x + shift;
        while jx < x + w - 2 {
            let height = (rect.y + rect.h - top).min(7);
            fill(canvas, Rect::new(jx, top, 1, height), area, mortar);
            fill(canvas, Rect::new(jx + 1, top + 1, 1, 1), area, lit);
            jx += 8;
        }
    }
    fill(canvas, Rect::new(x, rect.y, w, 1), area, lit);
    fill(canvas, Rect::new(x, rect.y, 1, h), area, lit);
    fill(
        canvas,
        Rect::new(x + w - 1, rect.y + 1, 1, h - 1),
        area,
        mortar,
    );
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("RUN", RUN.iter().map(|f| &f[..]).collect()),
        ("JUMP", JUMP.iter().map(|f| &f[..]).collect()),
        ("DUCK", DUCK.iter().map(|f| &f[..]).collect()),
        ("EYE", EYE.iter().map(|f| &f[..]).collect()),
        ("FLYER", FLYER.iter().map(|f| &f[..]).collect()),
        ("GEM", vec![&GEM[..]]),
        ("SPARKLE", SPARKLE.iter().map(|f| &f[..]).collect()),
        ("CLOUD", vec![&CLOUD[..]]),
        ("GRASS", vec![&GRASS[..]]),
        ("SOIL", vec![&SOIL[..]]),
        ("STONE", vec![&STONE[..]]),
    ]
}
