//! Pinball screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses and
//! releases act through [`Game::handle`]; frames come out on a [`Canvas`].

use pinball_core::{
    BALL_RADIUS, BUMPER_RADIUS, BUMPERS, Event as FieldEvent, FLIPPER_RADIUS, Field, GATE,
    HEIGHT as TABLE_H, Held, LANES, Line, PLUNGER_Y, SHUTTLE_RADIUS, SHUTTLE_RANGE, SHUTTLE_Y,
    SLINGS, START_BALLS, Sound, TARGETS, Vec2, WALLS, WIDTH as TABLE_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    fill_capsule, fill_disc, label, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "pinball.best";
/// Banners ("BALL 2", "BONUS X3") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Pull the plunger (also starts a game).
    Plunger,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the table.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Flipper => "flipper",
        Sound::Launch => "launch",
        Sound::Bumper => "bumper",
        Sound::Sling => "sling",
        Sound::Lane => "lane",
        Sound::Bonus => "bonus",
        Sound::Shuttle => "shuttle",
        Sound::Target => "target",
        Sound::Targets => "targets",
        Sound::Knock => "knock",
        Sound::Drain => "drain",
        Sound::Saved => "saved",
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

/// What a finger or mouse button held down works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Left,
    Right,
    Plunger,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the table.
    pub table: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), BALL and BONUS.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// LAUNCH (hold), PAUSE and the sound button.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn table_rect(&self) -> Rect {
        Rect::new(self.table.0, self.table.1, TABLE_W as i32, TABLE_H as i32)
    }

    /// A table point in canvas pixels (fractional).
    pub fn to_canvas(&self, point: Vec2) -> (f32, f32) {
        (self.table.0 as f32 + point.x, self.table.1 as f32 + point.y)
    }

    fn line(&self, (a, b): Line) -> ((f32, f32), (f32, f32)) {
        (self.to_canvas(a.into()), self.to_canvas(b.into()))
    }
}

pub fn landscape() -> Layout {
    Layout {
        size: (640, 500),
        table: (24, 10),
        title_pos: Some((488, 40)),
        stat_boxes: vec![
            ("SCORE", Rect::new(348, 80, 280, 44)),
            ("BEST", Rect::new(348, 136, 280, 44)),
            ("BALL", Rect::new(348, 192, 136, 44)),
            ("BONUS", Rect::new(492, 192, 136, 44)),
        ],
        buttons: vec![
            Button::new("launch", "LAUNCH", Rect::new(348, 440, 136, 44)),
            Button::new("pause", "PAUSE", Rect::new(492, 440, 88, 44)),
            sound_button(Rect::new(584, 440, 44, 44)),
        ],
        help: &[
            "LEFT, RIGHT: FLIPPERS",
            "OR THE MOUSE BUTTONS",
            "SPACE OR DOWN: HOLD TO PULL,",
            "LET GO TO LAUNCH",
            "P: PAUSE, S: SOUND ON/OFF",
            "",
            "TOUCH: HOLD EITHER SIDE",
            "OF THE SCREEN TO FLIP",
        ],
        help_pos: (352, 262),
    }
}

pub fn portrait() -> Layout {
    Layout {
        size: (316, 620),
        table: (8, 64),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 100, 44)),
            ("BALL", Rect::new(108, 8, 52, 44)),
            ("BONUS", Rect::new(164, 8, 52, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(220, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(268, 8, 44, 44)),
            Button::new("launch", "HOLD TO LAUNCH", Rect::new(8, 556, 300, 56)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button held down.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out, for banners.
    pub steps: u64,
    /// A message over the table until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
}

impl Game {
    pub fn new(web: bool, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn held(&self, keys: Held) -> Held {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Held {
            left: keys.left || holds(Role::Left),
            right: keys.right || holds(Role::Right),
            plunger: keys.plunger || holds(Role::Plunger),
        }
    }

    /// One 1/60 s step. Paused time does not count, so a banner keeps
    /// what it has left.
    pub fn step(&mut self, keys: Held) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let until = self.steps + BANNER_STEPS;
        let event = self.field.step(self.held(keys));
        let sounds = self.field.take_sounds();
        // The game over tune stands in for the last drain.
        let over = event == FieldEvent::GameOver;
        let sounds = sounds.into_iter().filter(|&s| !(over && s == Sound::Drain));
        self.sounds.extend(sounds.map(sound_name));
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::Bonus => {
                let text = format!("BONUS X{}", self.field.multiplier);
                self.banner = Some((text, until));
            }
            FieldEvent::Targets => self.banner = Some(("TARGETS!".to_string(), until)),
            FieldEvent::Saved => self.banner = Some(("BALL SAVED".to_string(), until)),
            FieldEvent::Drained => {
                let ball = START_BALLS - self.field.balls + 1;
                self.banner = Some((format!("BALL {ball}"), until));
            }
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Plunger) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Left) => self.flip(Role::Left),
            Event::Key(Key::Right) => self.flip(Role::Right),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = if id == PointerId::MouseRight {
                    None
                } else {
                    button_at(&layout.buttons, pos)
                };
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
                let role = match (button, id) {
                    (Some("launch"), _) => Role::Plunger,
                    (_, PointerId::MouseLeft) => Role::Left,
                    (_, PointerId::MouseRight) => Role::Right,
                    _ if pos.0 < layout.size.0 / 2 => Role::Left,
                    _ => Role::Right,
                };
                self.flip(role);
                self.presses.push(Press { id, role });
            }
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// S or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("lane");
        }
    }

    /// A flipper button went down: it shifts the lit lanes.
    fn flip(&mut self, role: Role) {
        if self.phase != Phase::Playing {
            return;
        }
        match role {
            Role::Left => self.field.rotate_lanes(-1),
            Role::Right => self.field.rotate_lanes(1),
            Role::Plunger => {}
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Playing;
                self.sounds.push("start");
            }
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.field = Field::new();
                self.phase = Phase::Playing;
                self.new_best = false;
                self.banner = None;
                self.sounds.push("start");
            }
            Phase::Over => {}
        }
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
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
        self.presses.clear();
        self.sounds.push("over");
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// The ball number shown (1 to 3).
    pub fn ball_number(&self) -> u32 {
        (START_BALLS + 1 - self.field.balls.max(1)).min(START_BALLS)
    }
}

mod draw;

#[cfg(test)]
mod tests;
