//! Garden screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; key presses, the
//! mouse and fingers act through [`Game::handle`]; frames come out on a
//! [`Canvas`](sandbox_ui::Canvas).

use garden_core::{
    Event as FieldEvent, Field, HEIGHT as FIELD_H, Held, SHOOTER_H, SHOOTER_W, Sound,
    WIDTH as FIELD_W, clamp_to_zone, drag_rebase, drag_target,
};
use pixelfont::Rect;
use sandbox_ui::PointerId;
use sandbox_ui::widgets::{SOUND, sound_button};
use touch::{Button, button_at};

mod draw;

#[cfg(test)]
use draw::all_sprites;

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "garden.best";
/// Banners ("WAVE 2", "EXTRA LIFE") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Fire (also starts a game).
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
        Sound::MushroomHit => "mushroom",
        Sound::MushroomCleared => "cleared",
        Sound::SegmentHit => "segment",
        Sound::Split => "split",
        Sound::Jumper => "jumper",
        Sound::Dropper => "dropper",
        Sound::Crosser => "crosser",
        Sound::Poison => "poison",
        Sound::CreatureHit => "bonus",
        Sound::PlayerHit => "hit",
        Sound::Restore => "restore",
        Sound::WaveClear => "wave",
        Sound::ExtraLife => "life",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// The mouse cursor moved here (pressed or not).
    Hover((i32, i32)),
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), WAVE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE only: the field is steered by dragging anywhere.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    /// A canvas point in field pixels.
    pub fn to_field(&self, (x, y): (i32, i32)) -> (f32, f32) {
        ((x - self.field.0) as f32, (y - self.field.1) as f32)
    }
}

/// Sideways: scores and help left of the field, the logo and PAUSE right
/// of it.
pub fn landscape() -> Layout {
    Layout {
        size: (600, 376),
        field: (160, 8),
        title_pos: Some((528, 18)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 12, 144, 44)),
            ("BEST", Rect::new(4, 64, 144, 44)),
            ("WAVE", Rect::new(4, 116, 64, 44)),
            ("LIVES", Rect::new(72, 116, 76, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(460, 64, 88, 44)),
            sound_button(Rect::new(552, 64, 44, 44)),
        ],
        help: &[
            "ARROWS, WASD: MOVE",
            "SPACE: FIRE (HOLD)",
            "MOUSE: MOVE, CLICK FIRE",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "ENTER: START",
            "",
            "TOUCH: DRAG ANYWHERE",
            "TO MOVE, FIRES WHILE",
            "A FINGER IS DOWN",
        ],
        help_pos: (8, 176),
    }
}

/// Upright: scores and a pause button on top, the field, one help line.
pub fn portrait() -> Layout {
    Layout {
        size: (304, 444),
        field: (8, 60),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 94, 44)),
            ("WAVE", Rect::new(102, 6, 48, 44)),
            ("LIVES", Rect::new(154, 6, 50, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(208, 6, 44, 44)),
            Button::new("pause", "II", Rect::new(256, 6, 44, 44)),
        ],
        help: &["DRAG TO MOVE, HOLD TO FIRE"],
        help_pos: (152, 433),
    }
}

/// A finger dragging the shooter: it moves by the finger's motion from
/// where both were when the finger went down (or took over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub id: PointerId,
    /// Where the finger was then (canvas pixels).
    pub start: (i32, i32),
    pub pos: (i32, i32),
    /// Where the shooter was then (moved along at the patch's edges).
    pub anchor: (f32, f32),
}

impl Drag {
    pub fn new(id: PointerId, pos: (i32, i32), shooter: (f32, f32)) -> Self {
        Self {
            id,
            start: pos,
            pos,
            anchor: shooter,
        }
    }

    /// Where it wants the shooter.
    pub fn target(&self) -> (f32, f32) {
        drag_target(self.anchor, self.start, self.pos)
    }

    /// The finger moved to `pos`.
    pub fn follow(&mut self, pos: (i32, i32)) {
        self.pos = pos;
        self.anchor = drag_rebase(self.anchor, self.start, self.pos);
    }

    /// Steer from here: the finger where it is, the shooter where it is.
    fn rebase(&mut self, shooter: (f32, f32)) {
        self.start = self.pos;
        self.anchor = shooter;
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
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
    /// Fingers down, oldest first; only the first steers.
    pub drags: Vec<Drag>,
    /// The left mouse button is held (it fires).
    mouse_fire: bool,
    /// Where the mouse wants the shooter, until a move key is pressed.
    pub mouse_target: Option<(f32, f32)>,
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
            drags: Vec::new(),
            mouse_fire: false,
            mouse_target: None,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus the first finger steering (fingers
    /// and the mouse button also fire), or else the mouse.
    pub fn held(&self, keys: Held) -> Held {
        Held {
            fire: keys.fire || self.fire_queued || self.mouse_fire || !self.drags.is_empty(),
            target: self.drags.first().map(Drag::target).or(self.mouse_target),
            ..keys
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        if keys.left || keys.right || keys.up || keys.down {
            self.mouse_target = None;
        }
        let held = self.held(keys);
        self.fire_queued = false;
        let away = self.field.respawn > 0;
        let event = self.field.step(held);
        if away && self.field.respawn == 0 {
            // The new bot comes in at the start: fingers steer it from there.
            let shooter = self.field.shooter;
            for drag in &mut self.drags {
                drag.rebase(shooter);
            }
        }
        let over = event == FieldEvent::GameOver;
        let sounds = self.field.take_sounds();
        // The game over tune stands in for the last bot's crash.
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::PlayerHit));
        self.sounds.extend(sounds.map(sound_name));
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::LifeLost => self.show("BOT DOWN".to_string()),
            FieldEvent::WaveCleared => self.show(format!("WAVE {}", self.field.wave + 1)),
            FieldEvent::ExtraLife => self.show("EXTRA LIFE".to_string()),
            FieldEvent::GameOver => return self.finish(),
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
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Fire) => self.fire_queued = true,
            Event::Key(Key::Start) => {}
            Event::Hover(pos) => {
                if self.phase == Phase::Playing {
                    let (x, y) = layout.to_field(pos);
                    let corner = (x - SHOOTER_W / 2.0, y - SHOOTER_H / 2.0);
                    self.mouse_target = Some(clamp_to_zone(corner));
                }
            }
            Event::Press { id, pos } => self.press(id, pos, layout),
            Event::Move { id, pos } => {
                if let Some(drag) = self.drags.iter_mut().find(|d| d.id == id) {
                    drag.follow(pos);
                }
            }
            Event::Release { id } => self.release(id),
        }
        Outcome::Continue
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) {
        if id == PointerId::MouseRight {
            return;
        }
        self.release(id);
        match button_at(&layout.buttons, pos) {
            Some("pause") => return self.toggle_pause(),
            Some(SOUND) => return self.toggle_sound(),
            _ => {}
        }
        if self.phase != Phase::Playing {
            self.go();
            return;
        }
        if id == PointerId::MouseLeft {
            // The mouse steers by hovering; its button fires.
            self.mouse_fire = true;
            self.fire_queued = true;
        } else {
            self.drags.push(Drag::new(id, pos, self.field.shooter));
            self.fire_queued = true;
        }
    }

    /// A finger or button came up; if the steering finger lifted, the
    /// next one takes over from where it and the shooter are.
    fn release(&mut self, id: PointerId) {
        if id == PointerId::MouseLeft {
            self.mouse_fire = false;
        }
        let Some(index) = self.drags.iter().position(|d| d.id == id) else {
            return;
        };
        self.drags.remove(index);
        if index == 0 {
            let shooter = self.field.shooter;
            if let Some(next) = self.drags.first_mut() {
                next.rebase(shooter);
            }
        }
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("chime");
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
        self.show("WAVE 1".to_string());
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
            self.drags.clear();
            self.mouse_fire = false;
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
        self.drags.clear();
        self.mouse_fire = false;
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
