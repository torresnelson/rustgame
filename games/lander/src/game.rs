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
    DIM, GOLD, GREEN, RED, SOUND, WHITE, center, centered, draw_box, draw_button,
    draw_sound_button, label, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "lander.best";
/// Banners ("LEVEL 2", "LANDED +250") show this many steps.
pub const BANNER_STEPS: u64 = 100;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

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
    /// Turn left, turn right, thrust (all held), pause and sound.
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
            Button::new("pause", "PAUSE", Rect::new(508, 8, 80, 40)),
            sound_button(Rect::new(592, 8, 44, 40)),
            Button::new("thrust", "THRUST", Rect::new(508, 220, 128, 132)),
        ],
        help: &[
            "LEFT, RIGHT, A, D:",
            "TURN",
            "UP, W, SPACE:",
            "THRUST",
            "P: PAUSE",
            "M, S: SOUND ON/OFF",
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
            ("SCORE", Rect::new(4, 8, 124, 44)),
            ("LEVEL", Rect::new(132, 8, 68, 44)),
            ("CRAFT", Rect::new(204, 8, 72, 44)),
        ],
        readouts: readouts(8, 354),
        buttons: vec![
            sound_button(Rect::new(280, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(328, 8, 44, 44)),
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
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Thrust) if self.phase != Phase::Playing => self.go(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.pause();
                    return Outcome::Continue;
                }
                if button == Some(SOUND) {
                    self.toggle_sound();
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

    /// M, S or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("level");
        }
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
}

mod draw;

#[cfg(test)]
mod tests;
