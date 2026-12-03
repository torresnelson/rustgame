//! Defend screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the arrow keys held ([`Steer`]);
//! presses, taps and mouse moves act through [`Game::handle`]; frames come
//! out on a [`Canvas`].

mod draw;

use defend_core::{
    Blast, BlastKind, DOME_X, Event as FieldEvent, Field, GROUND_Y, HEIGHT as FIELD_H, Kind, Sound,
    Stage, TOWER_AMMO, TOWER_X, Threat, Vec2, WIDTH as FIELD_W, clamp_aim, launch_point,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    label, sound_button,
};
use sandbox_ui::{Canvas, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "defend.best";
/// Banners ("WAVE 2", "DOME RESTORED") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The crosshair moves this many px per step while an arrow is held.
pub const CROSSHAIR_SPEED: f32 = 3.0;
#[cfg(test)]
pub use draw::all_sprites;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Start,
    /// Space: fire from the nearest ready tower.
    Fire,
    /// Q, W or S, E: fire from the left, centre or right tower.
    FireFrom(usize),
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The arrow keys held, which move the crosshair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steer {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Launch => "launch",
        Sound::Burst => "burst",
        Sound::Destroyed => "destroyed",
        Sound::Chain => "chain",
        Sound::DomeLost => "dome_lost",
        Sound::TowerLost => "tower_lost",
        Sound::Wave => "wave",
        Sound::Count => "count",
        Sound::Restore => "restore",
        Sound::Empty => "empty",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// A tap or click.
    Press { pos: (i32, i32) },
    /// The mouse moved here.
    Hover { pos: (i32, i32) },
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
    /// SCORE, WAVE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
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
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }

    /// The field point under a canvas pixel, if it is on the frame or
    /// inside it.
    pub fn to_field(&self, (x, y): (i32, i32)) -> Option<Vec2> {
        let frame = self.frame();
        let inside = x >= frame.x && y >= frame.y && x < frame.x + frame.w && y < frame.y + frame.h;
        inside.then(|| {
            Vec2::new(
                (x - self.field.0) as f32 + 0.5,
                (y - self.field.1) as f32 + 0.5,
            )
        })
    }
}

/// Wide screens: the score and help on the left, the best and PAUSE on
/// the right.
pub fn landscape() -> Layout {
    Layout {
        size: (600, 264),
        field: (140, 12),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 128, 44)),
            ("WAVE", Rect::new(4, 60, 128, 44)),
            ("BEST", Rect::new(468, 8, 128, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(468, 60, 80, 44)),
            sound_button(Rect::new(552, 60, 44, 44)),
        ],
        help: &[
            "TAP OR CLICK: FIRE",
            "ARROWS: AIM",
            "Q W E: FIRE FROM",
            "  LEFT MID RIGHT",
            "SPACE: NEAREST",
            "P: PAUSE",
            "M: SOUND",
        ],
        help_pos: (8, 116),
    }
}

/// Upright phones: the scores over the field, a hint under it.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 340),
        field: (8, 64),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 96, 44)),
            ("WAVE", Rect::new(104, 8, 44, 44)),
            ("BEST", Rect::new(152, 8, 84, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(240, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(288, 8, 44, 44)),
        ],
        help: &["TAP WHERE A BLAST SHOULD BURST"],
        help_pos: (8, 318),
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Where the keys (and the mouse) aim.
    pub crosshair: Vec2,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Seeds each new field, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            crosshair: Vec2::new(FIELD_W / 2.0, FIELD_H / 2.0),
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, steer: Steer) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let axis = |minus: bool, plus: bool| f32::from(i8::from(plus) - i8::from(minus));
        let moved = Vec2::new(axis(steer.left, steer.right), axis(steer.up, steer.down));
        self.crosshair = clamp_aim(self.crosshair + moved * CROSSHAIR_SPEED);
        let until = self.steps + BANNER_STEPS;
        let event = self.field.step();
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            FieldEvent::Nothing | FieldEvent::Cleared => {}
            FieldEvent::Restored => self.banner = Some(("DOME RESTORED".to_string(), until)),
            FieldEvent::Wave => {
                let text = format!("WAVE {}", self.field.wave);
                self.banner = Some((text, until));
            }
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    /// M or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("resume");
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Fire) => self.fire(None),
            Event::Key(Key::FireFrom(tower)) => self.fire(Some(tower)),
            Event::Press { pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase != Phase::Playing {
                    self.go();
                } else if let Some(point) = layout.to_field(pos) {
                    self.crosshair = clamp_aim(point);
                    self.fire(None);
                }
            }
            Event::Hover { pos } => {
                if let Some(point) = layout.to_field(pos) {
                    self.crosshair = clamp_aim(point);
                }
            }
        }
        Outcome::Continue
    }

    /// Fire at the crosshair while playing; otherwise start or go on.
    fn fire(&mut self, tower: Option<usize>) {
        if self.phase == Phase::Playing {
            self.field.fire(self.crosshair, tower);
            let sounds = self.field.take_sounds();
            self.sounds.extend(sounds.into_iter().map(sound_name));
        } else {
            self.go();
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.field = Field::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some(("WAVE 1".to_string(), self.steps + BANNER_STEPS));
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
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.sounds.push("over");
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

#[cfg(test)]
mod tests;
