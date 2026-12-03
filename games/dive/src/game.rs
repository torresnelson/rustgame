//! Dive screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses, drags and
//! releases act through [`Game::handle`]; frames come out on a [`Canvas`].

mod draw;

use dive_core::{
    Event as FieldEvent, FRect, Field, HALF, HEIGHT as FIELD_H, Held, Kind, SHIP_Y, Sound, State,
    WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, contains, draw_box, draw_button,
    draw_sound_button, label, sound_button,
};
use sandbox_ui::{Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "dive.best";
/// Banners ("STAGE 2", "SHIP HIT") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
#[cfg(test)]
pub use draw::{all_sprites, enemy_art};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Fire (also starts a game and goes on from a pause).
    Fire,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Shot => "shot",
        Sound::EnemyHit => "hit",
        Sound::CommanderHit => "armor",
        Sound::ShipHit => "boom",
        Sound::Dive => "dive",
        Sound::Stage => "stage",
        Sound::Bonus => "bonus",
        Sound::ExtraLife => "life",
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
    /// Where a pointer still held down is now.
    Drag {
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
    /// A press here steers the ship to the finger's column and fires.
    pub steer: Rect,
    /// The pad drawn under the field (portrait), part of `steer`.
    pub pad: Option<Rect>,
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), STAGE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Just PAUSE: everything else is steering.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The field with its frame.
    pub fn frame(&self) -> Rect {
        let area = self.field_rect();
        Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8)
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    /// The field column under a canvas x.
    pub fn column(&self, x: i32) -> f32 {
        (x - self.field.0) as f32
    }

    fn rect(&self, r: FRect) -> Rect {
        let (x, y) = self.to_canvas((r.x, r.y));
        Rect::new(x, y, r.w.round() as i32, r.h.round() as i32)
    }
}

/// Sideways: scores left of the field, title, help and PAUSE right of it;
/// the lower half of the field steers.
pub fn landscape() -> Layout {
    Layout {
        size: (720, 430),
        field: (200, 15),
        steer: Rect::new(200, 205, 320, 225),
        pad: None,
        title_pos: Some((622, 40)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 15, 180, 44)),
            ("BEST", Rect::new(8, 67, 180, 44)),
            ("STAGE", Rect::new(8, 119, 86, 44)),
            ("LIVES", Rect::new(102, 119, 86, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(532, 371, 132, 44)),
            sound_button(Rect::new(668, 371, 44, 44)),
        ],
        help: &[
            "LEFT, RIGHT OR A, D:",
            "  MOVE",
            "SPACE OR UP: FIRE",
            "P: PAUSE",
            "M OR S: SOUND ON/OFF",
            "ENTER: START",
            "",
            "TOUCH: DRAG LOW ON",
            "THE FIELD TO STEER,",
            "THE SHIP FIRES WHILE",
            "YOU TOUCH",
        ],
        help_pos: (536, 80),
    }
}

/// Upright, the natural fit: scores on top, the field, and a steering pad
/// under it so the finger does not hide the ship.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 600),
        field: (8, 62),
        steer: Rect::new(0, 252, 336, 348),
        pad: Some(Rect::new(8, 474, 320, 118)),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 110, 44)),
            ("STAGE", Rect::new(118, 6, 60, 44)),
            ("LIVES", Rect::new(182, 6, 54, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(240, 6, 44, 44)),
            Button::new("pause", "II", Rect::new(288, 6, 44, 44)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button steering, and the field column it points at.
#[derive(Clone, Copy, Debug)]
struct Steer {
    id: PointerId,
    column: f32,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// A fire press waiting for the next step, so a quick tap between two
    /// steps still shoots.
    fire_queued: bool,
    over_step: u64,
    /// Steering pointers, oldest first; the newest one steers.
    steering: Vec<Steer>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            seed,
            sounds: Vec::new(),
            fire_queued: false,
            over_step: 0,
            steering: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, or a steering finger (which also fires).
    pub fn held(&self, keys: Held) -> Held {
        match self.steering.last() {
            Some(steer) => Held {
                target: Some(steer.column),
                fire: true,
                ..keys
            },
            None => Held {
                fire: keys.fire || self.fire_queued,
                ..keys
            },
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, keys: Held) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let held = self.held(keys);
        self.fire_queued = false;
        let event = self.field.step(held);
        let over = event == FieldEvent::GameOver;
        // The game over tune stands in for the last ship's blast.
        let sounds = self.field.take_sounds();
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::ShipHit));
        self.sounds.extend(sounds.map(sound_name));
        let text = match event {
            FieldEvent::Nothing => None,
            FieldEvent::ShipHit => Some("SHIP HIT".to_string()),
            FieldEvent::StageCleared => Some("STAGE CLEAR".to_string()),
            FieldEvent::BonusDone { perfect: true, .. } => Some("PERFECT! +5000".to_string()),
            FieldEvent::BonusDone { hits, .. } => Some(format!("HITS {hits}")),
            FieldEvent::StageStart => Some(self.stage_name()),
            FieldEvent::ExtraLife => Some("EXTRA SHIP".to_string()),
            FieldEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
        Outcome::Continue
    }

    fn stage_name(&self) -> String {
        if self.field.bonus() {
            "BONUS STAGE".to_string()
        } else {
            format!("STAGE {}", self.field.stage + 1)
        }
    }

    /// M, S or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("chime");
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Fire) => self.fire_queued = true,
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.steering.retain(|s| s.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase != Phase::Playing {
                    self.go();
                } else if contains(layout.steer, pos) {
                    self.steering.push(Steer {
                        id,
                        column: layout.column(pos.0),
                    });
                    self.fire_queued = true;
                }
            }
            Event::Drag { id, pos } => {
                if let Some(steer) = self.steering.iter_mut().find(|s| s.id == id) {
                    steer.column = layout.column(pos.0);
                }
            }
            Event::Release { id } => self.steering.retain(|s| s.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(1);
                self.field = Field::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some((self.stage_name(), self.steps + BANNER_STEPS));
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

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.steering.clear();
            self.fire_queued = false;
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
        self.steering.clear();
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
