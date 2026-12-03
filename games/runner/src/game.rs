//! Runner screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys held as [`Controls`];
//! presses, moves and releases act through [`Game::handle`]; frames come
//! out on a [`Canvas`].

use pixelfont::Rect;
use runner_core::{
    Cause, Controls, Event as RunEvent, FLYER_BOTTOM, GROUND_Y, HEIGHT as FIELD_H, Kind,
    PX_PER_METRE, Run, STAND_H, Sound, State, WIDTH as FIELD_W,
};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    label, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, SWIPE_DISTANCE, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "runner.best";
/// Banners ("NEW BEST", "500 M") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// A distance banner every this many metres.
pub const BANNER_METRES: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Jump (also starts a game).
    Jump,
    Duck,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the run.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Jump => "jump",
        Sound::Land => "land",
        Sound::Duck => "duck",
        Sound::Gem => "gem",
        Sound::Tick => "tick",
        Sound::Hit => "hit",
        Sound::Fall => "fall",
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
    /// Where a finger or mouse button held down is now.
    Move {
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

/// What a finger or mouse button held down works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Jump,
    Duck,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// DIST, GEMS and SPEED.
    pub readouts: Vec<(&'static str, Rect)>,
    /// Jump and duck (both held) and pause.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }
}

/// The three readouts in a row starting at `(x, y)`, `step` apart.
fn readouts(x: i32, y: i32, width: i32, step: i32) -> Vec<(&'static str, Rect)> {
    ["DIST", "GEMS", "SPEED"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, Rect::new(x + i as i32 * step, y, width, 40)))
        .collect()
}

/// Wide: scores and DUCK on the left, the field in the middle with the
/// readouts under it, pause, help and JUMP on the right, a thumb each.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (140, 12),
        title_pos: Some((68, 24)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 48, 128, 40)),
            ("BEST", Rect::new(4, 100, 128, 40)),
        ],
        readouts: readouts(140, 228, 112, 124),
        buttons: vec![
            Button::new("duck", "DUCK", Rect::new(4, 220, 128, 132)),
            sound_button(Rect::new(508, 8, 44, 40)),
            Button::new("pause", "PAUSE", Rect::new(556, 8, 80, 40)),
            Button::new("jump", "JUMP", Rect::new(508, 220, 128, 132)),
        ],
        help: &[
            "SPACE, UP, W:",
            "JUMP, HOLD FOR",
            "HIGHER",
            "DOWN, S: DUCK",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "",
            "JUMP BLOCKS AND",
            "GAPS, DUCK UNDER",
            "FLYERS.",
        ],
        help_pos: (512, 62),
    }
}

/// Upright: scores on top, the field and readouts, then JUMP over DUCK,
/// the width of the screen.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 620),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 116, 44)),
            ("BEST", Rect::new(124, 8, 116, 44)),
        ],
        readouts: readouts(8, 284, 116, 122),
        buttons: vec![
            sound_button(Rect::new(244, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(292, 8, 80, 44)),
            Button::new("jump", "JUMP", Rect::new(4, 336, 368, 136)),
            Button::new("duck", "DUCK", Rect::new(4, 480, 368, 136)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button held down, and where a swipe is measured
/// from.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
    anchor: (i32, i32),
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
    /// The best has been passed this run (its sting played).
    passed_best: bool,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            run: Run::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            rng,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            passed_best: false,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn controls(&self, keys: Controls) -> Controls {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Controls {
            jump: keys.jump || holds(Role::Jump),
            duck: keys.duck || holds(Role::Duck),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Controls) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let metres = self.run.metres();
        let event = self.run.step(self.controls(keys));
        let sounds = self.run.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        if self.run.metres() / BANNER_METRES > metres / BANNER_METRES {
            let reached = self.run.metres() / BANNER_METRES * BANNER_METRES;
            self.show(format!("{reached} M"));
        }
        if !self.passed_best && self.best > 0 && self.run.score() > self.best {
            self.passed_best = true;
            self.sounds.push("best");
            self.show("NEW BEST".to_string());
        }
        match event {
            RunEvent::Nothing => {}
            RunEvent::Crashed(_) => {
                self.banner = None;
                self.presses.clear();
            }
            RunEvent::Over => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Jump) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Jump) => self.run.press_jump(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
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
                let role = if button == Some("duck") {
                    Role::Duck
                } else {
                    self.run.press_jump();
                    Role::Jump
                };
                self.presses.push(Press {
                    id,
                    role,
                    anchor: pos,
                });
            }
            Event::Move { id, pos } => self.swipe(id, pos),
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("gem");
        }
    }

    /// A held press that moved [`SWIPE_DISTANCE`] down turns into a duck;
    /// one that moved as far up turns into a jump.
    fn swipe(&mut self, id: PointerId, pos: (i32, i32)) {
        let Some(press) = self.presses.iter_mut().find(|p| p.id == id) else {
            return;
        };
        let down = pos.1 - press.anchor.1;
        let role = match press.role {
            Role::Jump if down >= SWIPE_DISTANCE => Role::Duck,
            Role::Duck if down <= -SWIPE_DISTANCE => Role::Jump,
            _ => return,
        };
        press.role = role;
        press.anchor = pos;
        if role == Role::Jump {
            self.run.press_jump();
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.run = Run::new(self.rng.u64(..));
                self.new_best = false;
                self.passed_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.presses.clear();
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready
    /// screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
        self.presses.clear();
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.presses.clear();
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.run.score() > self.best {
            self.best = self.run.score();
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
        if self.run.score() > self.best {
            self.best = self.run.score();
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
