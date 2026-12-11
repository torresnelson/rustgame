//! Rocks screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes the keys
//! [`Held`]; presses, slides and releases of fingers act through
//! [`Game::handle`]; frames come out on a [`Canvas`]. The juice (hit-stop,
//! shake, the gated flash, pop-ups) is stepped here and drawn in `draw`;
//! the rules never see it.

mod draw;

use pixelfont::Rect;
use rocks_core::{
    Event as FieldEvent, Field, HEIGHT as FIELD_H, Held, Ship, Size, Sound, Vec2, WIDTH as FIELD_W,
    autopilot,
};
use sandbox_ui::attract::{self, Attract};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{SOUND, center, contains, sound_button};
use sandbox_ui::{Canvas, InputKind, PointerId};
use sfx::music::compose::CueSongs;
use touch::{Button, TapGuard, button_at};

#[cfg(test)]
pub use draw::{BOOM_STEPS, copies};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "rocks.best";
/// Banners ("WAVE 2", "EXTRA SHIP") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The field freezes this many steps when the ship is lost.
pub const LOSS_STOP: u32 = 6;
/// The field shakes this far (px) over this many steps when the ship is
/// lost (never for a rock: breaks are routine).
pub const LOSS_SHAKE: (i32, u32) = (3, 14);
/// The music hurries while this few rocks are left in a wave.
pub const HURRY_ROCKS: usize = 2;
/// Pop-ups showing at once.
pub const POPUPS: usize = 8;
/// How far apart (px, centre to centre) two pop-ups keep: a scale 2
/// "100" and a line of it.
pub const POP_APART: (i32, i32) = (40, 16);

/// An explosion on the field, only for show: where and when something
/// broke up, and what (a rock of a size, or the ship for `None`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boom {
    pub pos: Vec2,
    pub step: u64,
    pub kind: Option<Size>,
    /// Fixes its debris angles.
    pub seed: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Start,
    /// Space: fires while held, and starts a game.
    Fire,
    Pause,
    /// Sound on or off.
    Sound,
    /// Reduced motion on or off (in the pause box).
    Motion,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Fire => "fire",
        Sound::Break(Size::Large) => "break_large",
        Sound::Break(Size::Medium) => "break_medium",
        Sound::Break(Size::Small) => "break_small",
        Sound::Thrust => "thrust",
        Sound::Explode => "explode",
        Sound::ExtraLife => "life",
        Sound::Wave => "wave",
    }
}

/// The cue names of a cue sheet: the kit's, with the new best's jingle
/// when the sheet has one.
pub fn cue_names(songs: &CueSongs) -> CueNames {
    let best = songs.jingles.iter().any(|(name, _)| *name == "best");
    CueNames {
        best: best.then_some("best"),
        ..CueNames::default()
    }
}

/// The jingles to play of those a frame asked for: a new best's jingle
/// stands in for the game over one when the cue sheet has it (`has_best`),
/// and is dropped when it has not.
pub fn jingles_to_play(jingles: &[Jingle], has_best: bool) -> Vec<Jingle> {
    let best = has_best && jingles.contains(&Jingle::Best);
    jingles
        .iter()
        .copied()
        .filter(|&j| match j {
            Jingle::Best => best,
            Jingle::Over => !best,
            _ => true,
        })
        .collect()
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
    /// The reduced-motion switch changed: save `Game::motion`.
    SaveMotion,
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
    Thrust,
    Fire,
}

impl Role {
    /// The control button for an action, if it is one.
    fn of(action: &str) -> Option<Role> {
        match action {
            "left" => Some(Role::Left),
            "right" => Some(Role::Right),
            "thrust" => Some(Role::Thrust),
            "fire" => Some(Role::Fire),
            _ => None,
        }
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// SCORE, BEST (if shown), LIVES and WAVE.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// The four controls (held) and PAUSE.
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

    /// A field point in whole canvas pixels (the tests' probe).
    #[cfg(test)]
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }
}

/// Wide screens: turn on the left of the field, thrust and fire on the
/// right, one thumb each.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 320),
        field: (140, 16),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 16, 128, 44)),
            ("LIVES", Rect::new(4, 72, 128, 44)),
            ("BEST", Rect::new(508, 16, 76, 44)),
            ("WAVE", Rect::new(508, 72, 76, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(588, 16, 48, 44)),
            Button::new("pause", "II", Rect::new(588, 72, 48, 44)),
            Button::new("left", "<", Rect::new(4, 200, 62, 112)),
            Button::new("right", ">", Rect::new(70, 200, 62, 112)),
            Button::new("thrust", "THRUST", Rect::new(508, 128, 128, 80)),
            Button::new("fire", "FIRE", Rect::new(508, 216, 128, 96)),
        ],
        help: &["< > TURN", "UP THRUST", "SPACE FIRE", "P PAUSE"],
        help_pos: (8, 126),
    }
}

/// Upright phones: the field on top and big thumb buttons under it, turn
/// on the left, thrust and fire on the right.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (8, 64),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 12, 108, 42)),
            ("WAVE", Rect::new(116, 12, 64, 42)),
            ("LIVES", Rect::new(184, 12, 76, 42)),
        ],
        buttons: vec![
            sound_button(Rect::new(264, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(312, 8, 60, 44)),
            Button::new("left", "<", Rect::new(4, 364, 88, 272)),
            Button::new("right", ">", Rect::new(96, 364, 88, 272)),
            Button::new("thrust", "THRUST", Rect::new(192, 364, 180, 132)),
            Button::new("fire", "FIRE", Rect::new(192, 504, 180, 132)),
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
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    /// Blasts still showing, oldest first.
    pub booms: Vec<Boom>,
    pub sound_on: bool,
    /// The input last used, for the words of prompts (set by `main`).
    pub input: InputKind,
    /// The reduced-motion switch (set by `main` from storage).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Jingles to play, oldest first ([`Game::take_jingles`]).
    jingles: Vec<Jingle>,
    over_step: u64,
    presses: Vec<Press>,
    /// Drops the tap that changed the screen from acting on the next.
    guard: TapGuard,
    stop: HitStop,
    shake: Shake,
    flash: FlashGate,
    /// Points where rocks broke, in field px.
    popups: Popups<POPUPS>,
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
            steps: 0,
            banner: None,
            booms: Vec::new(),
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            sounds: Vec::new(),
            jingles: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            guard: TapGuard::default(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            seed,
        }
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    /// The music this screen wants: the title (also under the demo), the
    /// stage rising a layer every two waves, the hurry while the last
    /// few rocks of a wave are left, nothing once the game is over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused => {
                let left = self.field.rocks.len();
                if (1..=HURRY_ROCKS).contains(&left) {
                    Cue::Hurry
                } else {
                    Cue::Stage(1 + (self.field.wave.saturating_sub(1) / 2).min(3) as u8)
                }
            }
        }
    }

    /// Game time in ms, for the tap guard.
    fn now_ms(&self) -> u64 {
        self.steps * 1000 / 60
    }

    /// Whether the attract demo is playing on the ready screen.
    pub fn demo(&self) -> bool {
        self.phase == Phase::Ready && self.attract.playing()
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
            thrust: keys.thrust || holds(Role::Thrust),
            fire: keys.fire || holds(Role::Fire),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        self.shake.tick();
        if self.phase == Phase::Ready {
            self.step_attract();
            return Outcome::Continue;
        }
        if self.phase != Phase::Playing || self.stop.tick() {
            return Outcome::Continue;
        }
        match self.advance(self.held(keys)) {
            FieldEvent::GameOver => self.finish(),
            _ => Outcome::Continue,
        }
    }

    /// The ready screen's step: count to a demo, play it with the
    /// autopilot (silently, never touching the best), end it.
    fn step_attract(&mut self) {
        match self.attract.step(false) {
            attract::Event::Start(seed) => self.fresh_field(seed),
            attract::Event::End | attract::Event::Swallow => self.fresh_field(self.seed),
            attract::Event::None if self.attract.playing() => {
                if self.stop.tick() {
                    return;
                }
                let held = autopilot(&self.field, self.steps);
                let event = self.advance(held);
                self.sounds.clear();
                self.jingles.clear();
                if event == FieldEvent::GameOver {
                    self.attract.over();
                    self.fresh_field(self.seed);
                }
            }
            attract::Event::None => {}
        }
    }

    /// A new field from `seed`, the screen's leftovers cleared.
    fn fresh_field(&mut self, seed: u64) {
        self.field = Field::new(seed);
        self.banner = None;
        self.booms.clear();
        self.popups.clear();
        self.stop = HitStop::default();
        self.shake = Shake::default();
    }

    /// One step of the field under `held`, with what it shows and plays.
    fn advance(&mut self, held: Held) -> FieldEvent {
        let until = self.steps + BANNER_STEPS;
        let rocks: Vec<(u32, Vec2, Size)> = self
            .field
            .rocks
            .iter()
            .map(|r| (r.seed, r.pos, r.size))
            .collect();
        let ship = self.field.ship.map(|s| s.pos);
        let had_rocks = !rocks.is_empty();
        let event = self.field.step(held);
        self.note_booms(&rocks, ship);
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        if had_rocks && self.field.rocks.is_empty() {
            self.jingles.push(Jingle::Clear);
        }
        match event {
            FieldEvent::Nothing | FieldEvent::GameOver => {}
            FieldEvent::ExtraLife => self.banner = Some(("EXTRA SHIP".to_string(), until)),
            FieldEvent::Wave => {
                let text = format!("WAVE {}", self.field.wave);
                self.banner = Some((text, until));
            }
        }
        event
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let input = matches!(event, Event::Key(_) | Event::Press { .. });
        // A key or tap during the demo ends it and is swallowed.
        if input && self.phase == Phase::Ready && self.attract.input() == attract::Event::Swallow {
            self.fresh_field(self.seed);
            self.guard.changed(self.now_ms());
            return Outcome::Continue;
        }
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => {
                if self.phase == Phase::Playing {
                    self.pause();
                }
            }
            Event::Key(Key::Pause) => self.pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Motion) if self.phase == Phase::Paused => return self.toggle_motion(),
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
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
                if self.phase == Phase::Paused && contains(self.motion_button(layout), pos) {
                    return self.toggle_motion();
                }
                if self.phase != Phase::Playing {
                    if self.guard.allows(self.now_ms()) {
                        self.go();
                    }
                    return Outcome::Continue;
                }
                // A press on a control holds it; anywhere else it fires.
                let role = button.and_then(Role::of).unwrap_or(Role::Fire);
                self.presses.push(Press { id, role });
            }
            Event::Move { id, pos } => {
                // A thumb sliding from one control to the next works the
                // new one; sliding off the controls keeps the last.
                let over = button_at(&layout.buttons, pos).and_then(Role::of);
                let press = self.presses.iter_mut().find(|p| p.id == id);
                if let (Some(press), Some(role)) = (press, over) {
                    press.role = role;
                }
            }
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// M, S or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("start");
        }
    }

    /// The reduced-motion switch in the pause box.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// The pause box's reduced-motion button, on the canvas.
    pub fn motion_button(&self, layout: &Layout) -> Rect {
        let area = layout.field_rect();
        Rect::new(area.x + area.w / 2 - 88, area.y + area.h / 2 + 16, 176, 30)
    }

    /// A game begins: the start jingle and chime, the tap guarded.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.jingles.push(Jingle::Start);
        self.guard.changed(self.now_ms());
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.fresh_field(self.seed);
                self.begin();
            }
            Phase::Paused => {
                self.phase = Phase::Playing;
                self.guard.changed(self.now_ms());
            }
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.fresh_field(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => self.phase = Phase::Paused,
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Ready => {
                self.fresh_field(self.seed);
                self.begin();
            }
            Phase::Over => {}
        }
        self.guard.changed(self.now_ms());
        self.presses.clear();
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
        self.guard.changed(self.now_ms());
        self.jingles.push(Jingle::Over);
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            self.jingles.push(Jingle::Best);
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// A blast where each rock broke and where the ship was lost this
    /// step (`rocks` and `ship` as they were before it), and the old ones
    /// cleared away.
    fn note_booms(&mut self, rocks: &[(u32, Vec2, Size)], ship: Option<Vec2>) {
        let step = self.steps;
        self.booms
            .retain(|b| step < b.step + 2 * u64::from(draw::BOOM_STEPS));
        let broken = rocks
            .iter()
            .filter(|(seed, _, _)| !self.field.rocks.iter().any(|r| r.seed == *seed));
        let mut booms: Vec<Boom> = broken
            .map(|&(seed, pos, size)| Boom {
                pos,
                step,
                kind: Some(size),
                seed: i64::from(seed),
            })
            .collect();
        for boom in &booms {
            if let Some(size) = boom.kind {
                let mut at = (boom.pos.x as i32, boom.pos.y as i32);
                // Stacked above any points still close by, never on them.
                while self.popups.live(step).any(|p| {
                    (p.at.0 - at.0).abs() < POP_APART.0 && (p.at.1 - at.1).abs() < POP_APART.1
                }) {
                    at.1 -= POP_APART.1;
                }
                let text = size.points().to_string();
                let color = crate::palette::pop(size);
                self.popups.push(Popup::new(&text, at, color, step));
            }
        }
        if let (Some(pos), None) = (ship, self.field.ship) {
            let seed = step as i64;
            booms.push(Boom {
                pos,
                step,
                kind: None,
                seed,
            });
            self.stop.hit(LOSS_STOP);
            self.shake.kick(LOSS_SHAKE);
            self.flash.try_flash(step);
        }
        self.booms.extend(booms);
    }

    /// Whether a finger or mouse button holds this button.
    fn pressed(&self, action: &str) -> bool {
        Role::of(action).is_some_and(|role| self.presses.iter().any(|p| p.role == role))
    }
}

#[cfg(test)]
mod tests;
