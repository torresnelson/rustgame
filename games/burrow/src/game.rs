//! Burrow screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the [`Keys`] held; presses, slides and
//! releases of fingers and the mouse act through [`Game::handle`]; frames
//! come out on a `Canvas` (in `draw`).

use burrow_core::thumbs::Thumbs;
use burrow_core::{CELL, COLS, Dir, Event as WorldEvent, Input, ROWS, Sound, World};
use pixelfont::Rect;
use sandbox_ui::PointerId;
use sandbox_ui::widgets::{SOUND, sound_button};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "burrow.best";
/// Banners ("LEVEL 2", "EXTRA LIFE") show this many steps.
pub const BANNER_STEPS: u64 = 100;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The strip of night sky and grass over the field.
pub const SURFACE: i32 = 14;
/// The bedrock frame's thickness round the field.
pub const FRAME: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Enter or space: start, go on, play again.
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// Keys held during a step: arrows or WASD move, space or Z fires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub fire: bool,
}

impl Keys {
    /// The directions held, in a fixed order.
    fn held(self) -> impl Iterator<Item = Dir> {
        [
            (self.up, Dir::Up),
            (self.down, Dir::Down),
            (self.left, Dir::Left),
            (self.right, Dir::Right),
        ]
        .into_iter()
        .filter(|&(down, _)| down)
        .map(|(_, dir)| dir)
    }

    fn holds(self, dir: Dir) -> bool {
        self.held().any(|held| held == dir)
    }
}

/// The sound (in `sounds::sounds`) for something in the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Dig => "dig",
        Sound::Crystal => "crystal",
        Sound::Streak => "streak",
        Sound::Wobble => "wobble",
        Sound::Fall => "fall",
        Sound::Land => "land",
        Sound::Gold => "gold",
        Sound::Push => "push",
        Sound::Shot => "shot",
        Sound::EnemyDown => "enemy_down",
        Sound::Digger => "digger",
        Sound::PlayerDown => "player_down",
        Sound::Clear => "clear",
        Sound::ExtraLife => "life",
        Sound::GameOver => "over",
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
    /// A finger or mouse button still down, where it is now.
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// Centre top of the small logo over the field.
    pub logo_pos: (i32, i32),
    /// SCORE, BEST, LIVES, LEVEL, CRYSTALS and CHARGE.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// Free space for the thumbs, with a hint: MOVE on the left, FIRE on
    /// the right (a thumb may land anywhere in its half).
    pub pads: [(&'static str, Rect); 2],
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, COLS * CELL, ROWS * CELL)
    }

    /// The frame round the field, with the surface strip on top.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(
            field.x - FRAME,
            field.y - SURFACE,
            field.w + 2 * FRAME,
            field.h + SURFACE + FRAME,
        )
    }

    /// Fingers landing left of this steer, right of it fire.
    pub fn split_x(&self) -> i32 {
        self.size.0 / 2
    }
}

/// Wide screens: the field in the middle, stats and the stick's room on
/// the left, the rest and the fire area on the right.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 288),
        field: (128, 44),
        logo_pos: (320, 6),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 116, 40)),
            ("LIVES", Rect::new(4, 52, 116, 40)),
            ("CRYSTALS", Rect::new(4, 96, 116, 40)),
            ("BEST", Rect::new(520, 8, 116, 40)),
            ("LEVEL", Rect::new(520, 52, 64, 40)),
            ("CHARGE", Rect::new(520, 100, 64, 40)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(588, 52, 48, 44)),
            sound_button(Rect::new(588, 100, 48, 44)),
        ],
        help: &["ARROWS: DIG", "SPACE: FIRE", "P: PAUSE", "M: SOUND"],
        help_pos: (8, 144),
        pads: [
            ("MOVE", Rect::new(4, 196, 116, 88)),
            ("FIRE", Rect::new(520, 148, 116, 136)),
        ],
    }
}

/// Upright phones: the stats on top, the field, more stats, and the
/// lower part free for the two thumbs.
pub fn portrait() -> Layout {
    Layout {
        size: (400, 700),
        field: (8, 88),
        logo_pos: (200, 52),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 4, 108, 40)),
            ("BEST", Rect::new(116, 4, 108, 40)),
            ("LEVEL", Rect::new(228, 4, 64, 40)),
            ("LIVES", Rect::new(4, 324, 124, 40)),
            ("CRYSTALS", Rect::new(132, 324, 124, 40)),
            ("CHARGE", Rect::new(260, 324, 136, 40)),
        ],
        buttons: vec![
            sound_button(Rect::new(296, 4, 48, 44)),
            Button::new("pause", "II", Rect::new(348, 4, 48, 44)),
        ],
        help: &[],
        help_pos: (0, 0),
        pads: [
            ("MOVE", Rect::new(4, 372, 192, 324)),
            ("FIRE", Rect::new(204, 372, 192, 324)),
        ],
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub world: World,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers (and the mouse) down, each on its control.
    pub thumbs: Thumbs<PointerId>,
    /// The keys held last step, to see which direction is new.
    last_keys: Keys,
    /// The direction key pressed most recently and still held.
    key_dir: Option<Dir>,
    /// Seeds each new game, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            world: World::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            thumbs: Thumbs::default(),
            last_keys: Keys::default(),
            key_dir: None,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What the player asks for: the newest direction key held (else any
    /// held), else the thumbstick; fire from the key or a fire finger.
    pub fn input(&mut self, keys: Keys) -> Input {
        for dir in keys.held() {
            if !self.last_keys.holds(dir) {
                self.key_dir = Some(dir);
            }
        }
        if !self.key_dir.is_some_and(|dir| keys.holds(dir)) {
            self.key_dir = keys.held().next();
        }
        self.last_keys = keys;
        Input {
            dir: self.key_dir.or(self.thumbs.dir()),
            fire: keys.fire || self.thumbs.fire(),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys) -> Outcome {
        self.steps += 1;
        let input = self.input(keys);
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let event = self.world.step(input);
        for sound in self.world.take_sounds() {
            self.sounds.push(sound_name(sound));
        }
        let text = match event {
            WorldEvent::Nothing | WorldEvent::Died => None,
            WorldEvent::ExtraLife => Some("EXTRA LIFE".to_string()),
            WorldEvent::Level => Some(format!("LEVEL {}", self.world.level)),
            WorldEvent::Clear => Some("LEVEL CLEAR".to_string()),
            WorldEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
        Outcome::Continue
    }

    /// M or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("crystal");
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start) => self.go(),
            Event::Press { id, pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase != Phase::Playing {
                    // The tap that starts holds nothing.
                    self.go();
                } else if id != PointerId::MouseRight {
                    self.thumbs.press(id, pos, layout.split_x());
                }
            }
            Event::Move { id, pos } => self.thumbs.slide(id, pos),
            Event::Release { id } => self.thumbs.release(id),
        }
        Outcome::Continue
    }

    /// Enter, space or a tap: start, go on from a pause, or play again.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.world = World::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some(("LEVEL 1".to_string(), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.thumbs.clear();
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
        if self.world.score > self.best {
            self.best = self.world.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.thumbs.clear();
        if self.world.score > self.best {
            self.best = self.world.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
