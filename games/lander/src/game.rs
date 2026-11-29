//! Lander screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys held as [`Controls`];
//! presses and releases act through [`Game::handle`]; frames come out on a
//! [`Canvas`].

use lander_core::{
    CRASH_STEPS, Controls, Event as MissionEvent, HEIGHT as FIELD_H, LOW_FUEL, Mission, Sound,
    State, Vec2, WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, BOX_BLUE, DIM, GOLD, GREEN, GREY, RED, WHITE, center, centered, draw_box,
    draw_button, fill_capsule, fill_disc, label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "lander.best";
/// Banners ("LEVEL 2", "LANDED +250") show this many steps.
pub const BANNER_STEPS: u64 = 100;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

const ROCK: Rgb = (92, 64, 48);
const RIDGE: Rgb = (188, 140, 100);
const PAD: Rgb = GOLD;
const HULL: Rgb = (200, 200, 216);
const STARS: u64 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Fire the engine (also starts a game).
    Thrust,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the mission.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Thrust => "thrust",
        Sound::Landed => "landed",
        Sound::Crash => "crash",
        Sound::LowFuel => "lowfuel",
        Sound::LevelStart => "level",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
    Release {
        id: PointerId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new best score: save `Game::best`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// What a finger or mouse button held on a button works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Left,
    Right,
    Thrust,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), LEVEL and CRAFT.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// HSPD, VSPD, TILT, FUEL and ALT, green when safe.
    pub readouts: Vec<(&'static str, Rect)>,
    /// Turn left, turn right, thrust (all held) and pause.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field point in canvas pixels (fractional).
    pub fn to_canvas(&self, point: Vec2) -> (f32, f32) {
        (self.field.0 as f32 + point.x, self.field.1 as f32 + point.y)
    }
}

/// The five readouts in a row under the field, starting at `(x, y)`.
fn readouts(x: i32, y: i32) -> Vec<(&'static str, Rect)> {
    ["HSPD", "VSPD", "TILT", "FUEL", "ALT"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, Rect::new(x + i as i32 * 73, y, 68, 40)))
        .collect()
}

/// Wide: scores and the turn buttons on the left, the field in the middle
/// with the readouts under it, pause, help and thrust on the right, so
/// each thumb has its buttons.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (140, 12),
        title_pos: Some((68, 24)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 48, 128, 40)),
            ("BEST", Rect::new(4, 100, 128, 40)),
            ("LEVEL", Rect::new(4, 152, 62, 40)),
            ("CRAFT", Rect::new(70, 152, 62, 40)),
        ],
        readouts: readouts(140, 298),
        buttons: vec![
            Button::new("left", "<", Rect::new(4, 220, 62, 132)),
            Button::new("right", ">", Rect::new(70, 220, 62, 132)),
            Button::new("pause", "PAUSE", Rect::new(508, 8, 128, 40)),
            Button::new("thrust", "THRUST", Rect::new(508, 220, 128, 132)),
        ],
        help: &[
            "LEFT, RIGHT, A, D:",
            "TURN",
            "UP, W, SPACE:",
            "THRUST",
            "P: PAUSE",
            "S: SOUND ON/OFF",
            "",
            "LAND SLOW AND",
            "UPRIGHT ON A PAD.",
            "NARROW PADS PAY",
            "MORE.",
        ],
        help_pos: (512, 62),
    }
}

/// Upright: scores on top, the field, the readouts, then big thumb buttons
/// under it all.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 620),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 132, 44)),
            ("LEVEL", Rect::new(140, 8, 72, 44)),
            ("CRAFT", Rect::new(216, 8, 72, 44)),
        ],
        readouts: readouts(8, 354),
        buttons: vec![
            Button::new("pause", "II", Rect::new(292, 8, 80, 44)),
            Button::new("left", "<", Rect::new(4, 408, 88, 208)),
            Button::new("right", ">", Rect::new(96, 408, 88, 208)),
            Button::new("thrust", "THRUST", Rect::new(188, 408, 184, 208)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button held down on a control.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub mission: Mission,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new games.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            mission: Mission::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            rng,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus every finger and mouse button down on
    /// a control.
    pub fn controls(&self, keys: Controls) -> Controls {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Controls {
            left: keys.left || holds(Role::Left),
            right: keys.right || holds(Role::Right),
            thrust: keys.thrust || holds(Role::Thrust),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Controls) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let event = self.mission.step(self.controls(keys));
        let sounds = self.mission.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            MissionEvent::Nothing => {}
            MissionEvent::Landed {
                pad_points,
                fuel_bonus,
            } => self.show(format!("LANDED +{}", pad_points + fuel_bonus)),
            MissionEvent::Crashed => self.show("CRASHED".to_string()),
            MissionEvent::Level | MissionEvent::Retry => {
                self.show(format!("LEVEL {}", self.mission.level));
            }
            MissionEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => {
                if self.phase == Phase::Playing {
                    self.pause();
                }
            }
            Event::Key(Key::Pause) => self.pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("level"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start | Key::Thrust) if self.phase != Phase::Playing => self.go(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.pause();
                    return Outcome::Continue;
                }
                if self.phase != Phase::Playing {
                    self.go();
                    return Outcome::Continue;
                }
                let role = match button {
                    Some("left") => Role::Left,
                    Some("right") => Role::Right,
                    Some("thrust") => Role::Thrust,
                    _ => return Outcome::Continue,
                };
                self.presses.push(Press { id, role });
            }
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.mission = Mission::new(self.rng.u64(..));
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.sounds.push("level");
        self.show("LEVEL 1".to_string());
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => self.phase = Phase::Paused,
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Ready => self.begin(),
            Phase::Over => {}
        }
        self.presses.clear();
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.mission.score > self.best {
            self.best = self.mission.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.presses.clear();
        self.sounds.push("over");
        if self.mission.score > self.best {
            self.best = self.mission.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        if let Some(pos) = layout.title_pos {
            title(canvas, "LANDER", pos, GOLD, 3);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.mission.score.to_string(),
                "BEST" => self.best.to_string(),
                "LEVEL" => self.mission.level.to_string(),
                _ => self.mission.lives.to_string(),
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
            let on = match button.action {
                "left" => held.left,
                "right" => held.right,
                "thrust" => held.thrust,
                _ => false,
            };
            draw_button(canvas, button, if on { GOLD } else { WHITE });
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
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
                (_, true) => shade(RED, -0.5),
                (true, _) => GREEN,
                (false, _) => RED,
            };
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), color, 2);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8),
            None,
        );
        canvas.fill_rect(field, BACKGROUND);
        let mission = &self.mission;
        let terrain = &mission.terrain;

        // Stars from the seed, the same all game.
        let mut stars = fastrand::Rng::with_seed(mission.seed);
        for i in 0..STARS {
            let x = stars.f32() * FIELD_W;
            let y = stars.f32() * FIELD_H;
            if y < terrain.ground_y(x) - 2.0 {
                let color = if i % 5 == 0 { WHITE } else { DIM };
                canvas.set(field.x + x as i32, field.y + y as i32, color);
            }
        }
        // The ground: a rock column under every pixel, a lit ridge on top.
        for x in 0..field.w {
            let ground = terrain.ground_y(x as f32 + 0.5).round() as i32;
            let top = field.y + ground;
            canvas.fill_rect(
                Rect::new(field.x + x, top, 1, field.y + field.h - top),
                ROCK,
            );
            canvas.fill_rect(Rect::new(field.x + x, top, 1, 2), RIDGE);
        }
        let below = mission.pad_below().copied();
        for pad in &terrain.pads {
            let (x0, y) = layout.to_canvas(Vec2::new(pad.x0, pad.y));
            let width = (pad.x1 - pad.x0).round() as i32;
            let lit = below == Some(*pad);
            let color = if lit { GREEN } else { PAD };
            canvas.fill_rect(
                Rect::new(x0.round() as i32, y.round() as i32, width, 3),
                color,
            );
            let text = format!("X{}", pad.multiplier);
            let text_y = (y.round() as i32 + 6).min(field.y + field.h - 8);
            let middle = x0.round() as i32 + width / 2;
            centered(canvas, &text, (middle, text_y + 3), color, 1);
        }

        match mission.state {
            State::Crashed(left) => self.draw_wreck(canvas, layout, CRASH_STEPS - left),
            _ if self.phase != Phase::Over => self.draw_craft(canvas, layout),
            _ => {}
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", (field.x + 4, field.y + 4), DIM, 1);
        }
    }

    fn draw_craft(&self, canvas: &mut Canvas, layout: &Layout) {
        let mission = &self.mission;
        let craft = mission.craft;
        let at =
            |x: f32, y: f32| layout.to_canvas(craft.pos + Vec2::new(x, y).rotated(craft.angle));
        if mission.thrusting {
            let flicker = (self.steps % 3) as f32;
            fill_capsule(canvas, at(0.0, 5.0), at(0.0, 9.0 + flicker), 1.5, GOLD);
            fill_disc(canvas, at(0.0, 10.0 + flicker), 1.0, RED);
        }
        // Green legs: inside every limit over a pad, so a touch now lands.
        let ready = mission.safety().all() && mission.pad_below().is_some();
        let legs = if ready { GREEN } else { GREY };
        for side in [-1.0, 1.0] {
            fill_capsule(canvas, at(side * 3.0, 2.0), at(side * 6.0, 6.0), 0.8, legs);
            fill_capsule(canvas, at(side * 7.0, 6.0), at(side * 5.0, 6.0), 0.8, legs);
        }
        fill_capsule(canvas, at(-2.0, 4.0), at(2.0, 4.0), 1.2, GREY);
        fill_disc(canvas, at(0.0, -1.0), 4.5, HULL);
        fill_disc(canvas, at(0.0, -2.0), 1.8, BOX_BLUE);
        fill_disc(canvas, at(0.0, -6.0), 0.8, WHITE);
    }

    /// Pieces flying out from the crash, `age` steps after it.
    fn draw_wreck(&self, canvas: &mut Canvas, layout: &Layout, age: u32) {
        let craft = self.mission.craft;
        let age = age as f32;
        let mut debris =
            fastrand::Rng::with_seed(self.mission.seed ^ u64::from(self.mission.lives));
        let flash = (12.0 - age).max(0.0);
        if flash > 0.0 {
            fill_disc(canvas, layout.to_canvas(craft.pos), flash, GOLD);
        }
        for i in 0..10 {
            let angle = debris.f32() * std::f32::consts::TAU;
            let speed = 0.2 + debris.f32() * 0.5;
            let rise = Vec2::new(angle.sin(), -angle.cos().abs()) * (speed * age.min(40.0));
            let fall = Vec2::new(0.0, 0.004 * age * age);
            let mut point = craft.pos + rise + fall;
            point.y = point.y.min(self.mission.terrain.ground_y(point.x) - 1.0);
            point.x = point.x.clamp(1.0, FIELD_W - 1.0);
            point.y = point.y.max(1.0);
            let color = [GOLD, RED, GREY, HULL][i % 4];
            fill_disc(canvas, layout.to_canvas(point), 1.2, color);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.mission.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("LANDER", GOLD),
                ("TAP OR ENTER", WHITE),
                (best.as_str(), DIM),
            ],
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
                if let Some((text, _)) = banner {
                    centered(canvas, text, (middle, field.y + 70), GOLD, 2);
                } else if self.mission.fuel == 0 && self.mission.state == State::Flying {
                    centered(canvas, "NO FUEL", (middle, field.y + 70), RED, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 40,
            field.y + 100 - height / 2,
            field.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }
}

#[cfg(test)]
mod tests;
