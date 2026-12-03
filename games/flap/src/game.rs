//! Flap screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the run on; key presses and taps act
//! through [`Game::handle`]; frames come out on a [`Canvas`].

use flap_core::{
    CEILING, COLUMN_WIDTH, Column, Event as RunEvent, FLYER_X, GROUND, HEIGHT as FIELD_H, Run,
    Sound, State, WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    label, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "flap.best";
/// Banners ("NEW BEST") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps, so a frantic flap
/// does not skip it.
pub const RESTART_STEPS: u64 = 45;
/// Steps the wings stay up after a flap.
const WINGS_UP_STEPS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space, up or W: one flap (and starts a game).
    Flap,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the run.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Flap => "flap",
        Sound::Point => "point",
        Sound::Hit => "hit",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// A finger or mouse button went down.
    Press { pos: (i32, i32) },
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Only PAUSE: a tap anywhere else flaps.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The box drawn around the field.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8)
    }

    /// A field point in whole canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.floor() as i32,
            self.field.1 + y.floor() as i32,
        )
    }
}

/// Wide screens: title and scores left of the field, pause and help on the
/// right; a tap anywhere else flaps.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (200, 20),
        title_pos: Some((96, 36)),
        stat_boxes: vec![
            ("SCORE", Rect::new(16, 80, 164, 44)),
            ("BEST", Rect::new(16, 140, 164, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(460, 20, 116, 44)),
            sound_button(Rect::new(580, 20, 44, 44)),
        ],
        help: &[
            "SPACE, UP, W,",
            "CLICK OR TAP:",
            "FLAP",
            "",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "",
            "FLY BETWEEN THE",
            "COLUMNS. DO NOT",
            "TOUCH THE STONE,",
            "THE ROOF OR THE",
            "GROUND.",
        ],
        help_pos: (464, 84),
    }
}

/// Upright phones: scores and pause on top, the field under them; the
/// whole screen is the flap button.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 400),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 84, 44)),
            ("BEST", Rect::new(92, 8, 64, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(160, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(208, 8, 44, 44)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    /// The saved best; it changes only when a run ends (or on Esc).
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Whether this run has already played the new best sting.
    cheered: bool,
    /// The step the bat hit something, for the puff it makes.
    pub hit_step: Option<u64>,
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
            cheered: false,
            hit_step: None,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        match self.phase {
            // The bat bobs on the ready screen.
            Phase::Ready => {
                self.run.step();
            }
            Phase::Playing => {
                let event = self.run.step();
                if event == RunEvent::Hit {
                    self.hit_step = Some(self.steps);
                }
                self.collect_sounds(event);
                if event == RunEvent::Over {
                    return self.finish();
                }
            }
            Phase::Paused | Phase::Over => {}
        }
        Outcome::Continue
    }

    /// The run's sounds by name; the first point over a saved best plays
    /// the best sting instead, under a banner.
    fn collect_sounds(&mut self, event: RunEvent) {
        let beat_best = event == RunEvent::Point
            && !self.cheered
            && self.best > 0
            && self.run.score > self.best;
        for sound in self.run.take_sounds() {
            if beat_best && sound == Sound::Point {
                self.sounds.push("best");
            } else {
                self.sounds.push(sound_name(sound));
            }
        }
        if beat_best {
            self.cheered = true;
            self.banner = Some(("NEW BEST".to_string(), self.steps + BANNER_STEPS));
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Flap) => self.flap(),
            Event::Press { pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else {
                    self.flap();
                }
            }
        }
        Outcome::Continue
    }

    /// M, S or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("point");
        }
    }

    /// Space, a click or a tap: flap, starting from the ready screen; go
    /// on from a pause; leave the game over screen.
    fn flap(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.begin();
                self.run.flap();
            }
            Phase::Playing => self.run.flap(),
            Phase::Paused | Phase::Over => self.go(),
        }
        self.collect_sounds(RunEvent::Nothing);
    }

    /// Enter: start without a flap (the bat bobs until the first one), go
    /// on from a pause, or leave the game over screen for the ready one.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.run = Run::new(self.rng.u64(..));
                self.phase = Phase::Ready;
                self.new_best = false;
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.cheered = false;
        self.sounds.push("start");
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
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
        if self.run.score > self.best {
            self.best = self.run.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.sounds.push("over");
        if self.run.score > self.best {
            self.best = self.run.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
