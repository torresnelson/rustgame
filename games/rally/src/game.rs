//! Rally screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys held as [`Controls`];
//! presses, moves and releases act through [`Game::handle`]; frames come
//! out on a [`Canvas`](sandbox_ui::Canvas).

use pixelfont::Rect;
use rally_core::{
    Cause, Controls, Event as RaceEvent, HEIGHT as FIELD_H, Race, Sound, State, Theme,
    WIDTH as FIELD_W,
};
use sandbox_ui::PointerId;
use sandbox_ui::widgets::{SOUND, sound_button};
use touch::{Button, button_at};

mod draw;

#[cfg(test)]
use draw::all_sprites;

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "rally.best";
/// Banners ("STAGE 2", "CHECKPOINT") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Speed shown on the gauge: km/h per px a step.
pub const KMH_PER_SPEED: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Accelerate (also starts a game).
    Gas,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the race.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Engine(0) => "engine0",
        Sound::Engine(1) => "engine1",
        Sound::Engine(2) => "engine2",
        Sound::Engine(_) => "engine3",
        Sound::Gear => "gear",
        Sound::Skid => "skid",
        Sound::Crash => "crash",
        Sound::Fuel => "fuel",
        Sound::LowFuel => "lowfuel",
        Sound::Overtake => "overtake",
        Sound::Checkpoint => "checkpoint",
        Sound::Stage => "stage",
        Sound::ExtraLife => "life",
        Sound::Dry => "dry",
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

/// What a finger does, by where it landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Accelerates, and steers by where it is.
    Drive,
    Brake,
    Pause,
    /// The sound button: mutes or unmutes, drives nothing.
    Sound,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field on screen.
    pub field: (i32, i32),
    /// The field's width on screen: [`FIELD_W`] plus extra verge each
    /// side when wider.
    pub field_w: i32,
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), STAGE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// SPEED and FUEL.
    pub gauges: Vec<(&'static str, Rect)>,
    /// PAUSE and the BRAKE pads.
    pub buttons: Vec<Button>,
    /// A driving finger left of the first `x` steers left, right of the
    /// second steers right.
    pub steer: (i32, i32),
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, self.field_w, FIELD_H as i32)
    }

    /// Where field column 0 is on screen.
    pub fn origin_x(&self) -> i32 {
        self.field.0 + (self.field_w - FIELD_W as i32) / 2
    }
}

/// Sideways: scores and gauges left, a wider field (more verge), pause,
/// help and BRAKE pads under both thumbs.
pub fn landscape() -> Layout {
    Layout {
        size: (608, 336),
        field: (152, 8),
        field_w: 304,
        title_pos: Some((534, 22)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 140, 40)),
            ("BEST", Rect::new(4, 52, 140, 40)),
            ("STAGE", Rect::new(4, 96, 68, 40)),
            ("LIVES", Rect::new(76, 96, 68, 40)),
        ],
        gauges: vec![
            ("SPEED", Rect::new(4, 140, 140, 40)),
            ("FUEL", Rect::new(4, 184, 140, 40)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(464, 48, 92, 40)),
            sound_button(Rect::new(560, 48, 44, 40)),
            Button::new("brake", "BRAKE", Rect::new(4, 232, 140, 96)),
            Button::new("brake", "BRAKE", Rect::new(464, 232, 140, 96)),
        ],
        steer: (264, 344),
        help: &[
            "LEFT, RIGHT, A, D:",
            " STEER",
            "UP, W, SPACE: GAS",
            "DOWN, S: BRAKE",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "TOUCH: HOLD LEFT",
            "OR RIGHT TO STEER",
        ],
        help_pos: (468, 100),
    }
}

/// Upright: scores on top, the field, the gauges, a wide BRAKE pad at
/// the bottom.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 500),
        field: (8, 60),
        field_w: FIELD_W as i32,
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 100, 44)),
            ("STAGE", Rect::new(108, 6, 48, 44)),
            ("LIVES", Rect::new(160, 6, 40, 44)),
        ],
        gauges: vec![
            ("SPEED", Rect::new(4, 392, 100, 40)),
            ("FUEL", Rect::new(108, 392, 100, 40)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(204, 6, 48, 44)),
            Button::new("brake", "BRAKE", Rect::new(4, 440, 248, 56)),
            sound_button(Rect::new(212, 392, 40, 40)),
        ],
        steer: (104, 152),
        help: &[],
        help_pos: (0, 0),
    }
}

/// What a finger that went down at `pos` does.
pub fn zone_at(layout: &Layout, pos: (i32, i32)) -> Zone {
    match button_at(&layout.buttons, pos) {
        Some("pause") => Zone::Pause,
        Some("brake") => Zone::Brake,
        Some(SOUND) => Zone::Sound,
        _ => Zone::Drive,
    }
}

/// Which way a driving finger at screen column `x` steers: -1 left, 0
/// straight, 1 right.
pub fn steer_at(layout: &Layout, x: i32) -> i32 {
    if x < layout.steer.0 {
        -1
    } else if x > layout.steer.1 {
        1
    } else {
        0
    }
}

/// A finger (or mouse button) down: where it landed and where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finger {
    pub id: PointerId,
    pub start: (i32, i32),
    pub pos: (i32, i32),
}

/// What the fingers hold. Each keeps the zone it landed in: driving
/// fingers accelerate and steer by where they are now (a left and a
/// right one cancel out), brake fingers brake wherever they slide.
pub fn touch_controls(layout: &Layout, fingers: &[Finger]) -> Controls {
    let mut controls = Controls::default();
    let mut steer = 0;
    for finger in fingers {
        match zone_at(layout, finger.start) {
            Zone::Drive => {
                controls.gas = true;
                steer += steer_at(layout, finger.pos.0);
            }
            Zone::Brake => controls.brake = true,
            Zone::Pause | Zone::Sound => {}
        }
    }
    controls.left = steer < 0;
    controls.right = steer > 0;
    controls
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub race: Race,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field (and a line under it) until the given
    /// step.
    pub banner: Option<(String, String, u64)>,
    pub sound_on: bool,
    /// Seeds the next race.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    pub fingers: Vec<Finger>,
    /// The best has been passed this race (its sting played).
    passed_best: bool,
    /// The keys held last step, for the brake lights.
    pub held: Controls,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            race: Race::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            seed,
            sounds: Vec::new(),
            over_step: 0,
            fingers: Vec::new(),
            passed_best: false,
            held: Controls::default(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys plus every finger and mouse button down.
    pub fn controls(&self, keys: Controls, layout: &Layout) -> Controls {
        let touch = touch_controls(layout, &self.fingers);
        let steer = keys.right as i32 - keys.left as i32 + touch.right as i32 - touch.left as i32;
        Controls {
            left: steer < 0,
            right: steer > 0,
            gas: keys.gas || touch.gas,
            brake: keys.brake || touch.brake,
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Controls, layout: &Layout) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        self.held = self.controls(keys, layout);
        let event = self.race.step(self.held);
        let over = event == RaceEvent::Over;
        let sounds = self.race.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        if !self.passed_best && self.best > 0 && self.race.score() > self.best {
            self.passed_best = true;
            self.sounds.push("best");
            self.show("NEW BEST", "");
        }
        match event {
            RaceEvent::Nothing | RaceEvent::Respawned => {}
            RaceEvent::Crashed => {
                if self.race.lives == 0 {
                    self.banner = None;
                } else {
                    self.show("CRASH", "");
                }
            }
            RaceEvent::Checkpoint { bonus, clean } => {
                let line = if clean {
                    format!("+{bonus} CLEAN!")
                } else {
                    format!("+{bonus}")
                };
                self.show("CHECKPOINT", &line);
            }
            RaceEvent::StageStart(stage) => {
                self.show(&format!("STAGE {stage}"), Theme::of_stage(stage).name());
            }
            RaceEvent::ExtraLife => self.show("EXTRA CAR", ""),
            RaceEvent::OutOfFuel => self.show("OUT OF FUEL", "FIND A CAN!"),
            RaceEvent::Over => {}
        }
        if over {
            return self.finish();
        }
        Outcome::Continue
    }

    fn show(&mut self, text: &str, line: &str) {
        let until = self.steps + BANNER_STEPS;
        self.banner = Some((text.to_string(), line.to_string(), until));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Gas) if self.phase != Phase::Playing => self.go(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.fingers.retain(|f| f.id != id);
                match zone_at(layout, pos) {
                    Zone::Pause => self.toggle_pause(),
                    Zone::Sound => self.toggle_sound(),
                    _ if self.phase != Phase::Playing => self.go(),
                    _ => self.fingers.push(Finger {
                        id,
                        start: pos,
                        pos,
                    }),
                }
            }
            Event::Move { id, pos } => {
                if let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) {
                    finger.pos = pos;
                }
            }
            Event::Release { id } => self.fingers.retain(|f| f.id != id),
        }
        Outcome::Continue
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("fuel");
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
                self.race = Race::new(self.seed);
                self.new_best = false;
                self.passed_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.fingers.clear();
        self.show("STAGE 1", Theme::Country.name());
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
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.fingers.clear();
            self.held = Controls::default();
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

    /// Esc on the desktop: keep a new best from the race in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.race.score() > self.best {
            self.best = self.race.score();
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.fingers.clear();
        self.held = Controls::default();
        self.sounds.push("over");
        if self.race.score() > self.best {
            self.best = self.race.score();
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// Whether the race ended with an empty tank.
    pub fn ran_dry(&self) -> bool {
        self.race.fuel == 0.0 && matches!(self.race.state, State::Over | State::Down(_, Cause::Dry))
    }
}

#[cfg(test)]
mod tests;
