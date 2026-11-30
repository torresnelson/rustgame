//! Shield screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys held ([`Steer`]); presses,
//! taps and mouse moves act through [`Game::handle`]; frames come out on
//! a [`Canvas`].

mod draw;

use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_button, label,
};
use sandbox_ui::{Canvas, Rgb};
use shield_core::{Event as FieldEvent, Field, Sound, Stage, Vec2, WIDTH};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "shield.best";
/// Banners ("WAVE 2", "BONUS CITY") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The crosshair moves this many px per step while a key is held.
pub const CROSSHAIR_SPEED: f32 = 3.0;
#[cfg(test)]
pub use draw::all_sprites;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Start,
    /// Space: fire from the nearest battery with bolts.
    Fire,
    /// Z, X, C or 1, 2, 3: fire from the left, centre or right battery.
    FireFrom(usize),
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The aiming keys held (arrows or WASD), which move the crosshair.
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
        Sound::CityLost => "city_lost",
        Sound::BatteryLost => "battery_lost",
        Sound::Wave => "wave",
        Sound::Count => "count",
        Sound::BonusCity => "bonus_city",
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
    /// The field's width (the core's `WIDTH`) and its sky's height.
    pub field_size: (i32, i32),
    /// SCORE, WAVE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(
            self.field.0,
            self.field.1,
            self.field_size.0,
            self.field_size.1,
        )
    }

    /// The box drawn around the field.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8)
    }

    /// The sky height a new game in this layout gets.
    pub fn sky(&self) -> f32 {
        self.field_size.1 as f32
    }

    /// How far down a field with a `sky` px sky is drawn: fields sit on
    /// the ground, so a taller one loses its top and a shorter one gets
    /// more sky over it.
    pub fn drop(&self, sky: f32) -> i32 {
        self.field_size.1 - sky.round() as i32
    }

    /// A point of a field with a `sky` px sky, in whole canvas pixels.
    pub fn to_canvas(&self, point: Vec2, sky: f32) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + self.drop(sky) + point.y.floor() as i32,
        )
    }

    /// The point of a field with a `sky` px sky under a canvas pixel, if
    /// the pixel is on the frame or inside it.
    pub fn to_field(&self, (x, y): (i32, i32), sky: f32) -> Option<Vec2> {
        let frame = self.frame();
        let inside = x >= frame.x && y >= frame.y && x < frame.x + frame.w && y < frame.y + frame.h;
        inside.then(|| {
            Vec2::new(
                (x - self.field.0) as f32 + 0.5,
                (y - self.field.1 - self.drop(sky)) as f32 + 0.5,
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
        field_size: (WIDTH as i32, 240),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 128, 44)),
            ("WAVE", Rect::new(4, 60, 128, 44)),
            ("BEST", Rect::new(468, 8, 128, 44)),
        ],
        buttons: vec![Button::new("pause", "PAUSE", Rect::new(468, 60, 128, 44))],
        help: &[
            "TAP OR CLICK: FIRE",
            "ARROWS, WASD: AIM",
            "Z X C OR 1 2 3:",
            "  FIRE LEFT MID RIGHT",
            "SPACE: NEAREST",
            "P: PAUSE",
            "M: SOUND",
        ],
        help_pos: (8, 116),
    }
}

/// Upright phones: the scores over a taller sky, a hint under it.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 424),
        field: (8, 64),
        field_size: (WIDTH as i32, 336),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 112, 44)),
            ("WAVE", Rect::new(120, 8, 64, 44)),
            ("BEST", Rect::new(188, 8, 88, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(280, 8, 52, 44))],
        help: &["TAP WHERE A SHIELD SHOULD OPEN"],
        help_pos: (8, 410),
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Where the keys (and the mouse) aim, in field px.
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
        let field = Field::new(seed, landscape().sky());
        Self {
            web,
            phase: Phase::Ready,
            crosshair: middle(&field),
            field,
            best,
            new_best: false,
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
        self.crosshair = self
            .field
            .clamp_aim(self.crosshair + moved * CROSSHAIR_SPEED);
        let until = self.steps + BANNER_STEPS;
        let event = self.field.step();
        self.collect_sounds();
        match event {
            FieldEvent::Nothing | FieldEvent::Cleared => {}
            FieldEvent::BonusCity => self.banner = Some(("BONUS CITY".to_string(), until)),
            FieldEvent::Wave => {
                let text = format!("WAVE {}", self.field.wave);
                self.banner = Some((text, until));
            }
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(layout),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("resume"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start) => self.go(layout),
            Event::Key(Key::Fire) => self.fire(None, layout),
            Event::Key(Key::FireFrom(battery)) => self.fire(Some(battery), layout),
            Event::Press { pos } => {
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.toggle_pause(layout);
                } else if self.phase != Phase::Playing {
                    self.go(layout);
                } else if let Some(point) = layout.to_field(pos, self.field.height) {
                    self.crosshair = self.field.clamp_aim(point);
                    self.fire(None, layout);
                }
            }
            Event::Hover { pos } => {
                if let Some(point) = layout.to_field(pos, self.field.height) {
                    self.crosshair = self.field.clamp_aim(point);
                }
            }
        }
        Outcome::Continue
    }

    /// The field's sounds, by name.
    fn collect_sounds(&mut self) {
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
    }

    /// Fire at the crosshair while playing; otherwise start or go on.
    fn fire(&mut self, battery: Option<usize>, layout: &Layout) {
        if self.phase == Phase::Playing {
            self.field.fire(self.crosshair, battery);
            self.collect_sounds();
        } else {
            self.go(layout);
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self, layout: &Layout) {
        match self.phase {
            Phase::Ready => self.begin(layout),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.new_best = false;
                self.begin(layout);
            }
            Phase::Over => {}
        }
    }

    /// A new game with the layout's sky.
    fn begin(&mut self, layout: &Layout) {
        self.field = Field::new(self.seed, layout.sky());
        self.crosshair = middle(&self.field);
        self.phase = Phase::Playing;
        self.banner = Some(("WAVE 1".to_string(), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self, layout: &Layout) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(layout),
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

/// The middle of a field's sky, where the crosshair starts.
fn middle(field: &Field) -> Vec2 {
    Vec2::new(WIDTH / 2.0, field.max_aim_y() / 2.0)
}

#[cfg(test)]
mod tests;
