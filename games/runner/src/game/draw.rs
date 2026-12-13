//! Drawing Runner: a morning in the mountains in five layers of
//! parallax (clouds, a hazy far range, a snowy middle range, green
//! hills, the ground), the grass-edged ground cut by gaps, stone blocks,
//! flyers, gems, the robot with its dust, sparks and knocks, the HUD,
//! banners and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`, `widgets`,
//! `juice` and `attract`; everything on the field is clipped to it, and
//! a crash's shake moves the field's contents, never the HUD.
//!
//! Depth: each backdrop layer scrolls by a whole-pixel share of the
//! ground's whole-pixel scroll (1/16, 1/8, 1/4, 1/2), and each skyline is
//! a function of whole layer pixels, so a layer only ever slides by
//! whole pixels as one rigid piece: its outline never re-samples or
//! shimmers. Far layers are paler and lower in contrast; the play layer
//! is keyed in black and holds the darkest darks.

use super::*;
use crate::palette;
use crate::sprites::{
    AIR, BRICK, BUSH, CLOUD, DUCK, DUST, FLYER, GEM, GRASS, LANDED, ROBOT_INSET, RUN, SOIL, STAND,
};
use runner_core::{DOWN_STEPS, FLYER_BOTTOM, GROUND_Y, Kind, Obstacle};
use sandbox_ui::attract;
use sandbox_ui::juice::{Sparks, screen_flash_in};
use sandbox_ui::pixel::blast::{BlastSize, draw_sized};
use sandbox_ui::pixel::{
    Dither, Layers, Look, Sprite, SpriteLayer, banner, beat, dither_at, fill, frame, gradient, hash,
};
use sandbox_ui::widgets::{
    Legend, Over, Prompt, Title, fit_scale, game_over, stat_box, title, title_card,
};

/// Each backdrop layer moves one pixel for this many of the ground's:
/// far ones slower.
const CLOUD_SLOW: i64 = 16;
const FAR_SLOW: i64 = 8;
const MID_SLOW: i64 = 4;
const HILL_SLOW: i64 = 2;
/// Clouds repeat over this many pixels of their layer.
const CLOUD_SPAN: i64 = 400;
const CLOUDS: i64 = 4;
/// A shrub on the hills every this many hill pixels, some left out.
const BUSH_EVERY: i64 = 34;
/// The ranges' feet are this far over the ground (the hills hide them).
const RANGE_FOOT: i32 = 16;
/// A range: one peak every `every` px of its layer, `low` to `high` px
/// tall over its foot, sides sloping `rise` px up for each `run` across
/// (1 in 1 or 1 in 2: clean steps), snow on peaks taller than `snow`.
struct Range {
    every: i64,
    low: i32,
    high: i32,
    slopes: [(i32, i32); 2],
    salt: u64,
}
const FAR: Range = Range {
    every: 70,
    low: 44,
    high: 78,
    slopes: [(1, 2), (1, 1)],
    salt: 51,
};
const MID: Range = Range {
    every: 96,
    low: 26,
    high: 62,
    slopes: [(1, 1), (2, 1)],
    salt: 53,
};
/// The far range's sunlit faces show this far under its peaks.
const FAR_LIT: i32 = 12;
/// The middle range keeps snow on peaks over this height, this deep.
const MID_SNOW: (i32, i32) = (44, 9);
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The knock of a crash lasts this many steps.
const KNOCK_STEPS: u32 = 28;
/// After a crash the robot shows white this many steps, then blinks.
const WHITE_STEPS: u64 = 4;
/// How far past the field the scrolling layers reach, so a shaken field
/// shows no gap at its edges.
const BLEED: i32 = 4;
/// The height of the field's top the title card takes: the robot waits
/// under it.
const TITLE_H: i32 = 142;
/// The sparks of a gem picked up.
const GEM_SPARKS: Sparks = Sparks {
    count: 4,
    steps: GEM_SPARK_STEPS,
    palette: palette::GEM_SPARKS,
};

/// Where the field's contents go: the field (the clip), its shaken
/// origin, and the ground's whole-pixel scroll.
#[derive(Clone, Copy)]
struct View {
    area: Rect,
    x: i32,
    y: i32,
    scroll: i64,
}

impl View {
    /// A world x on screen: whole world pixels less the whole scroll,
    /// so everything on the ground moves together.
    fn sx(&self, x: f32) -> i32 {
        self.x + (x.round() as i64 - self.scroll) as i32
    }

    /// A field y on screen.
    fn sy(&self, y: f32) -> i32 {
        self.y + y.round() as i32
    }

    /// A backdrop layer's offset: the ground's scroll over `slow`.
    fn layer(&self, slow: i64) -> i64 {
        self.scroll.div_euclid(slow)
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let speed = metres_a_second(&self.run).to_string();
        for &(name, rect) in layout.stat_boxes.iter().chain(&layout.readouts) {
            let value = match name {
                "SCORE" => self.run.score().to_string(),
                "BEST" => self.best.max(self.shown_score()).to_string(),
                "DIST" => format!("{}M", self.run.metres()),
                "GEMS" => self.run.gems.to_string(),
                _ => speed.clone(),
            };
            let at = stat_box(canvas, rect, name, &value);
            if name == "GEMS" {
                // A gem left of the count, clear of its text.
                let gem = Layers::new(&GEM[0]);
                let icon = (rect.x + 6, at.y + at.h / 2 - 5);
                gem.draw_keyed(canvas, icon, Look::PLAIN, BLACK, rect);
            }
        }
        self.draw_help(canvas, layout);
        self.draw_buttons(canvas, layout);
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The score the HUD may count towards the best: none in a demo.
    fn shown_score(&self) -> u32 {
        if self.attract.playing() {
            0
        } else {
            self.run.score()
        }
    }

    /// The help beside the field in the landscape layout, in the words
    /// of the input in use: duck on the left, jump on the right.
    fn draw_help(&self, canvas: &mut Canvas, layout: &Layout) {
        let blocks: [&[&str]; 2] = match self.input {
            InputKind::Keys => [&["DOWN", "OR S"], &["SPACE", "OR UP"]],
            InputKind::Mouse => [&["HOLD", "DUCK"], &["CLICK", "JUMP"]],
            InputKind::Touch => [&["HOLD", "DUCK"], &["TAP", "JUMP"]],
        };
        for (&(x, y), lines) in layout.help_pos.iter().zip(blocks) {
            for (i, line) in lines.iter().enumerate() {
                centered(canvas, line, (x, y + i as i32 * 14), DIM, 1);
            }
        }
    }

    /// The buttons, lit while held; pause shows how to go on.
    fn draw_buttons(&self, canvas: &mut Canvas, layout: &Layout) {
        let held = self.controls(Controls::default());
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let on = match button.action {
                "jump" => held.jump,
                "duck" => held.duck,
                _ => self.phase == Phase::Paused,
            };
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) => ">",
                _ => button.label,
            };
            let button = Button::new(button.action, text, button.rect);
            draw_button(canvas, &button, if on { GOLD } else { WHITE });
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            area,
            x: area.x + dx,
            y: area.y + dy,
            scroll: self.run.view_left().round() as i64,
        };
        let sky = Rect::new(area.x, area.y, area.w, GROUND_Y as i32);
        gradient(canvas, sky, &palette::SKY_BANDS, area);
        draw_clouds(canvas, view);
        draw_range(canvas, view, &FAR, FAR_SLOW, palette::FAR_RANGE);
        draw_range(canvas, view, &MID, MID_SLOW, palette::MID_RANGE);
        draw_hills(canvas, view);
        draw_ground(canvas, view);
        let run = &self.run;
        for o in &run.course.obstacles {
            match o.kind {
                Kind::Gap => draw_gap(canvas, view, o),
                Kind::Block => draw_block(canvas, view, o),
                Kind::Flyer => {}
            }
        }
        self.draw_dust(canvas, view);
        for gem in &run.course.gems {
            let at = (view.sx(gem.x), view.sy(gem.y));
            self.draw_gem(canvas, area, at);
        }
        for o in run
            .course
            .obstacles
            .iter()
            .filter(|o| o.kind == Kind::Flyer)
        {
            self.draw_flyer(canvas, view, o);
        }
        self.draw_runner(canvas, view);
        for &(at, step) in &self.sparkles {
            let age = self.steps.saturating_sub(step);
            GEM_SPARKS.draw_offset(canvas, (view.x, view.y), at, age, area, self.motion);
        }
        if let Some((at, step)) = self.crash {
            let age = self.steps.saturating_sub(step) as u32;
            let centre = (view.x + at.0, view.y + at.1);
            let seed = i64::from(at.0) * 7 + i64::from(at.1) * 13;
            let life = (age, KNOCK_STEPS);
            draw_sized(
                canvas,
                BlastSize::Medium,
                &palette::KNOCK,
                centre,
                life,
                seed,
                area,
            );
        }
        let banner = self.banner.as_ref();
        if banner.is_none_or(|(_, until)| self.steps >= *until) {
            let origin = (view.x, view.y);
            self.popups
                .draw_offset(canvas, origin, area, self.steps, self.motion);
        }
        if let Some(age) = self.flash.age(self.steps) {
            screen_flash_in(canvas, area, age, palette::FLASH, self.motion);
        }
        if !self.sound_on {
            // On a still plate: the HUD never shakes.
            let plate = sound_off_plate(area);
            draw_box(canvas, plate, None);
            let at = (plate.x + plate.w / 2, plate.y + plate.h / 2);
            centered(canvas, "SOUND OFF", at, WHITE, 2);
        }
        if self.attract.playing() {
            attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
        }
    }

    /// A gem turning and bobbing at its centre `(x, y)`.
    fn draw_gem(&self, canvas: &mut Canvas, area: Rect, (x, y): (i32, i32)) {
        let turn = beat(self.steps, x + self.run.view_left() as i32, 8, GEM.len());
        let bob = beat(self.steps, x, 16, 2) as i32;
        let at = (x - 5, y - 5 - bob);
        Layers::new(&GEM[turn]).draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
    }

    /// A flyer beating its wings over its box (the art is 2 px wider a
    /// side and 4 px taller, its foot on the box's), out of step with
    /// the others.
    fn draw_flyer(&self, canvas: &mut Canvas, view: View, o: &Obstacle) {
        let x = view.sx(o.x);
        let foot = view.sy(GROUND_Y - FLYER_BOTTOM);
        let wings = beat(self.steps, o.x as i32, 6, FLYER.len());
        let flyer = Layers::new(&FLYER[wings]);
        let (_, h) = flyer.size();
        flyer.draw_keyed(canvas, (x - 2, foot - h), Look::PLAIN, BLACK, view.area);
    }

    /// Dust off the feet: a puff each way on landing, one behind on a
    /// take-off, left where it was kicked up as the world runs on.
    fn draw_dust(&self, canvas: &mut Canvas, view: View) {
        let ground = view.sy(GROUND_Y);
        for puff in &self.dust {
            let age = self.steps.saturating_sub(puff.step);
            let i = (age * DUST.len() as u64 / DUST_STEPS) as usize;
            let Some(rows) = DUST.get(i) else {
                continue;
            };
            let dust = Sprite::new(rows);
            let (w, h) = dust.size();
            let x = view.sx(puff.x);
            let top = ground - h;
            let flip = Look {
                flip_x: true,
                ..Look::PLAIN
            };
            dust.draw_as(canvas, (x - w - 1, top), &palette::DUST, flip, view.area);
            dust.draw(canvas, (x + 1, top), &palette::DUST, view.area);
        }
    }

    /// The robot, its box's left at the runner's `x`, its feet on `y`:
    /// running, waiting, in the air, landing, ducking, or white and then
    /// blinking after a crash. A black checker shadow under it in the
    /// air.
    fn draw_runner(&self, canvas: &mut Canvas, view: View) {
        let run = &self.run;
        let runner = run.runner;
        let area = view.area;
        let x = view.sx(runner.x) - ROBOT_INSET;
        let feet = view.sy(runner.y);
        let ground = view.sy(GROUND_Y);
        if !runner.on_ground && feet < ground && run.supported() {
            let width = (12 - (ground - feet) / 8).max(4) & !1;
            let shadow = Rect::new(x + 8 - width / 2, ground, width, 2);
            dither_at(
                canvas,
                shadow,
                Dither::Half,
                BLACK,
                (shadow.x, ground),
                area,
            );
        }
        let mut white = false;
        let frame: &[SpriteLayer] = match run.state {
            State::Down(left, Cause::Hit) => {
                let age = u64::from(DOWN_STEPS - left);
                white = age < WHITE_STEPS;
                if !white && left % 8 < 4 {
                    return;
                }
                &LANDED
            }
            State::Down(_, Cause::Fell) | State::Over => &AIR[1],
            State::Running if runner.ducking => &DUCK[(runner.x / 8.0) as usize % DUCK.len()],
            State::Running if !runner.on_ground => &AIR[usize::from(runner.vy > 0.0)],
            State::Running if self.phase == Phase::Ready => &STAND[frame(self.steps, 30, 2)],
            State::Running if self.landed.is_some_and(|s| self.steps < s + LAND_HOLD) => &LANDED,
            State::Running => &RUN[(runner.x / 6.0) as usize % RUN.len()],
        };
        let robot = Layers::new(frame);
        let at = (x, feet - robot.size().1);
        if white {
            robot.draw_white(canvas, at, Look::PLAIN, Some(BLACK), area);
        } else {
            robot.draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let over = Over {
                    score: u64::from(self.run.score()),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: Prompt::restart(self.input),
                    step: self.steps,
                };
                let (w, h) = over.size();
                let w = w.min(layout.size.0 - 8);
                let x = (middle - w / 2).max(4);
                let y = area.y + (area.h - h) / 2;
                game_over(canvas, Rect::new(x, y, w, h), &over);
            }
            Phase::Playing if self.attract.playing() => {}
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
            }
        }
    }

    /// The ready screen: the logo, a tagline, what to jump, duck and
    /// grab, how to start and the best, on a card over the morning with
    /// the robot waiting under it.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        const STONE: [SpriteLayer; 1] = [SpriteLayer::new(&BRICK, palette::STONE, (0, 0))];
        let wings = frame(self.steps, 6, FLYER.len());
        let legend = [
            Legend {
                art: Layers::new(&STONE),
                text: "JUMP STONES",
            },
            Legend {
                art: Layers::new(&FLYER[wings]),
                text: "DUCK FLYERS",
            },
            Legend {
                art: Layers::new(&GEM[0]),
                text: "GRAB GEMS",
            },
        ];
        let title = Title {
            logo: "RUNNER",
            look: palette::LOGO,
            tagline: "MIND THE GAPS",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let room = Rect::new(area.x + 4, area.y + 4, area.w - 8, TITLE_H);
        title_card(canvas, room, &title);
    }

    /// The pause box: PAUSED, how to go on, and the reduced-motion
    /// switch.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let (rect, motion) = layout.pause_box();
        draw_box(canvas, rect, None);
        let middle = rect.x + rect.w / 2;
        centered(canvas, "PAUSED", (middle, rect.y + 22), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        let scale = fit_scale(prompt, rect.w - 8);
        centered(canvas, prompt, (middle, rect.y + 52), WHITE, scale);
        let button = Button::new("motion", self.motion.label(), motion);
        draw_button(canvas, &button, WHITE);
    }
}

/// The still plate SOUND OFF sits on, at the foot of the field.
pub fn sound_off_plate(area: Rect) -> Rect {
    Rect::new(area.x + area.w / 2 - 64, area.y + area.h - 26, 128, 22)
}

/// Clouds drifting slowest of all, high in the blue.
fn draw_clouds(canvas: &mut Canvas, view: View) {
    let cloud = Sprite::new(&CLOUD);
    let (w, _) = cloud.size();
    let offset = view.layer(CLOUD_SLOW);
    for k in 0..CLOUDS {
        let place = k * CLOUD_SPAN / CLOUDS + (hash(k, 1, 31) * 60.0) as i64;
        let x = (place - offset).rem_euclid(CLOUD_SPAN) as i32 - w;
        let y = 8 + (hash(k, 2, 31) * 44.0) as i32;
        cloud.draw(canvas, (view.x + x, view.y + y), &palette::CLOUD, view.area);
    }
}

/// The skyline of `range` at whole layer pixel `u`: its height over
/// the foot, whether `u` is on a sunlit face (left of its peak), and
/// that peak's height. The tallest of the nearby peaks wins, each a
/// triangle with clean sides.
fn skyline(range: &Range, u: i64) -> (i32, bool, i32) {
    let k = u.div_euclid(range.every);
    let mut best = (i32::MIN, true, 0);
    for peak in k - 1..=k + 1 {
        let roll = |salt: i64| hash(peak, salt, range.salt);
        let apex = peak * range.every + (roll(1) * range.every as f32 * 0.6) as i64;
        let tall = range.low + (roll(2) * (range.high - range.low) as f32) as i32;
        let (rise, run) = range.slopes[(roll(3) * 2.0) as usize % 2];
        let across = (u - apex).unsigned_abs() as i32;
        let height = tall - across * rise / run;
        if height > best.0 {
            best = (height, u <= apex, tall);
        }
    }
    best
}

/// A mountain range scrolled at `1 / slow` of the ground, in
/// `[shade, lit, snow]`: the far one a hazy silhouette with only its
/// sunlit faces near the peaks showing, the middle one lit and shaded
/// with snow down to a ragged line on its tall peaks.
fn draw_range(canvas: &mut Canvas, view: View, range: &Range, slow: i64, colors: palette::Palette) {
    let area = view.area;
    let foot = view.sy(GROUND_Y) - RANGE_FOOT;
    let offset = view.layer(slow);
    let [shade, lit, snow] = colors;
    let far = slow == FAR_SLOW;
    for column in -BLEED..area.w + BLEED {
        let x = view.x + column;
        let u = i64::from(column) + offset;
        let (height, sunny, peak) = skyline(range, u);
        let top = foot - height;
        let body = Rect::new(x, top, 1, foot + 8 - top);
        if far {
            // Haze: a checker of the sky and the range, moving with it.
            fill(canvas, body, area, shade);
            let anchor = (view.x - offset as i32, foot);
            dither_at(canvas, body, Dither::Half, lit, anchor, area);
        } else {
            fill(canvas, body, area, if sunny { lit } else { shade });
        }
        let ragged = (u.rem_euclid(4) / 2) as i32;
        let cap = match far {
            true if sunny => FAR_LIT - (peak - height) + ragged,
            false if peak > MID_SNOW.0 => MID_SNOW.1 - (peak - height) + ragged,
            _ => 0,
        };
        if cap > 0 {
            fill(canvas, Rect::new(x, top, 1, cap.min(height)), area, snow);
        }
    }
}

/// Rolling green hills at half the ground's speed: a sunlit rim, grass,
/// and a darker checker at their feet that moves with them.
fn draw_hills(canvas: &mut Canvas, view: View) {
    let area = view.area;
    let ground = view.sy(GROUND_Y);
    let [foot, grass, rim] = palette::HILL;
    let offset = view.layer(HILL_SLOW);
    let height = |u: i64| {
        let u = u as f32 / 40.0;
        (16.0 + 7.0 * u.sin() + 5.0 * (u * 2.3 + 1.0).sin()) as i32
    };
    for column in -BLEED..area.w + BLEED {
        let x = view.x + column;
        let top = ground - height(i64::from(column) + offset);
        fill(canvas, Rect::new(x, top, 1, ground - top), area, grass);
        fill(canvas, Rect::new(x, top, 1, 1), area, rim);
    }
    let anchor = (view.x - offset as i32, ground);
    let band = Rect::new(view.x - BLEED, ground - 6, area.w + 2 * BLEED, 6);
    dither_at(canvas, band, Dither::Half, foot, anchor, area);
    // A shrub every so often, sitting in the slope.
    let bush = Sprite::new(&BUSH);
    let (w, h) = bush.size();
    let first = (offset - i64::from(w)).div_euclid(BUSH_EVERY);
    for k in first..=(offset + i64::from(area.w)).div_euclid(BUSH_EVERY) {
        if hash(k, 7, 61) < 0.4 {
            continue;
        }
        let u = k * BUSH_EVERY + (hash(k, 8, 61) * 20.0) as i64;
        let x = view.x + (u - offset) as i32;
        let top = ground - height(u + i64::from(w) / 2) - h + 3;
        bush.draw(canvas, (x, top), &palette::HILL, area);
    }
}

/// The ground: a grass edge over soil, in 16 px tiles that scroll with
/// the run.
fn draw_ground(canvas: &mut Canvas, view: View) {
    let area = view.area;
    let ground = view.sy(GROUND_Y);
    let bottom = area.y + area.h + BLEED;
    let offset = view.scroll.rem_euclid(16) as i32;
    let grass = Sprite::new(&GRASS);
    let soil = Sprite::new(&SOIL);
    let mut x = view.x - offset - 16;
    while x < area.x + area.w + BLEED {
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

/// A gap: a black pit, its far wall lit, its near wall in shade, grass
/// hanging over both lips.
fn draw_gap(canvas: &mut Canvas, view: View, o: &Obstacle) {
    let area = view.area;
    let ground = view.sy(GROUND_Y);
    let depth = area.y + area.h + BLEED - ground;
    let x = view.sx(o.x);
    let w = view.sx(o.end()) - x;
    let [earth, clod, pebble] = palette::SOIL;
    fill(canvas, Rect::new(x, ground, w, depth), area, BLACK);
    let rim = Rect::new(x + 2, ground + 2, w - 5, 4);
    dither_at(canvas, rim, Dither::Quarter, earth, (x, ground), area);
    fill(canvas, Rect::new(x, ground, 2, depth), area, earth);
    fill(canvas, Rect::new(x + w - 3, ground, 3, depth), area, clod);
    fill(canvas, Rect::new(x + w - 3, ground, 1, depth), area, earth);
    fill(canvas, Rect::new(x + w - 2, ground + 9, 1, 2), area, pebble);
    let [moss, blade, tip] = palette::GRASS;
    for (lip, hang) in [(x, x + 1), (x + w - 3, x + w - 2)] {
        fill(canvas, Rect::new(lip, ground, 3, 3), area, blade);
        fill(canvas, Rect::new(lip, ground, 3, 1), area, tip);
        fill(canvas, Rect::new(hang, ground + 3, 1, 2), area, moss);
    }
}

/// A block of stone: courses of [`BRICK`] laid up from its foot (so
/// they move with it), a sunlit top and left edge, a shaded right edge,
/// and a black keyline round its top and sides.
fn draw_block(canvas: &mut Canvas, view: View, o: &Obstacle) {
    let area = view.area;
    let ground = view.sy(GROUND_Y);
    let x = view.sx(o.x);
    let (w, h) = (view.sx(o.end()) - x, o.h as i32);
    let rect = Rect::new(x, ground - h, w, h);
    let Some(clip) = sandbox_ui::pixel::paint::clip(rect, area) else {
        return;
    };
    let brick = Sprite::new(&BRICK);
    let mut y = ground - 8;
    while y > rect.y - 8 {
        let mut bx = x;
        while bx < x + w {
            brick.draw(canvas, (bx, y), &palette::STONE, clip);
            bx += 8;
        }
        y -= 8;
    }
    let [joint, _, lit] = palette::STONE;
    fill(canvas, Rect::new(x, rect.y, w, 1), area, lit);
    fill(canvas, Rect::new(x, rect.y, 1, h), area, lit);
    fill(
        canvas,
        Rect::new(x + w - 1, rect.y + 1, 1, h - 1),
        area,
        joint,
    );
    fill(canvas, Rect::new(x - 1, rect.y - 1, w + 2, 1), area, BLACK);
    fill(canvas, Rect::new(x - 1, rect.y, 1, h), area, BLACK);
    fill(canvas, Rect::new(x + w, rect.y, 1, h), area, BLACK);
}
