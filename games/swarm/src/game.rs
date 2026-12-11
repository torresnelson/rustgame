//! Swarm screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes the keys
//! [`Held`]; presses, slides and releases act through [`Game::handle`];
//! frames come out on a [`Canvas`]. The juice (hit-stop, shake, the gated
//! flash, squashes, pop-ups) is stepped here and drawn in `draw`; the
//! rules never see it.

mod draw;

use pixelfont::Rect;
use sandbox_ui::attract::{self, Attract};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Follow, Jingle};
use sandbox_ui::widgets::{SOUND, center, contains, sound_button};
use sandbox_ui::{Canvas, InputKind, PointerId};
use sfx::music::compose::CueSongs;
use swarm_core::{
    Event as FieldEvent, FRect, Field, HEIGHT as FIELD_H, Held, Kind, POP_STEPS, SPRAYER_Y, Sound,
    WIDTH as FIELD_W, autopilot,
};
use touch::{Button, TapGuard, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "swarm.best";
/// Banners ("WAVE 2", "EXTRA LIFE") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The field freezes this many steps when the sprayer is stung ...
pub const STING_STOP: u32 = 6;
/// ... and shakes this far (px) over this many steps (never for a bug:
/// squashing bugs is routine).
pub const STING_SHAKE: (i32, u32) = (3, 14);
/// The field freezes this many steps when the queen moth goes down.
pub const QUEEN_STOP: u32 = 3;
/// The music hurries while this few bugs are left in a wave ...
pub const HURRY_BUGS: usize = 6;
/// ... and, once hurried, stays so this many steps after more are
/// wanted, so it never flaps (a new wave resets it at once).
pub const HURRY_HOLD: u64 = 120;
/// Pop-ups showing at once.
pub const POPUPS: usize = 4;
/// A squashed bug shows white this many steps before it bursts.
pub const SQUASH_FLASH: u64 = 3;

/// What went off on the field, only for show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Bug(Kind),
    Queen,
    Sprayer,
    /// A drop shot down, or a jet and a drop meeting.
    Drop,
}

/// An effect on the field: what, where (its middle, field px) and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boom {
    pub what: What,
    pub at: (f32, f32),
    pub step: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Spray (also starts a game).
    Fire,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    /// Reduced motion on or off (in the pause box).
    Motion,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field; `None`
/// for what a jingle says instead.
pub fn sound_name(sound: Sound) -> Option<&'static str> {
    Some(match sound {
        Sound::Shot => "shot",
        Sound::Hit => "hit",
        Sound::SprayerHit => "boom",
        Sound::Queen => "queen",
        Sound::QueenHit => "bonus",
        Sound::ExtraLife => "life",
        // The stage music carries the march; the clear jingle the wave.
        Sound::March(_) | Sound::Wave => return None,
    })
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
    Fire,
}

impl Role {
    /// The control button for an action, if it is one.
    fn of(action: &str) -> Option<Role> {
        match action {
            "left" => Some(Role::Left),
            "right" => Some(Role::Right),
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
    /// Where the logo's middle top goes beside the field, if it does.
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), WAVE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// LEFT, RIGHT and FIRE (held), sound and PAUSE.
    pub buttons: Vec<Button>,
    /// The keys, shown to keyboard players only.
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

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    #[cfg(test)]
    fn rect(&self, r: FRect) -> Rect {
        let (x, y) = self.to_canvas((r.x, r.y));
        Rect::new(x, y, r.w.round() as i32, r.h.round() as i32)
    }
}

/// Sideways: move buttons left of the field, SPRAY on the right, for two
/// thumbs.
pub fn landscape() -> Layout {
    Layout {
        size: (720, 430),
        field: (160, 15),
        title_pos: Some((604, 22)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 15, 140, 44)),
            ("BEST", Rect::new(8, 67, 140, 44)),
            ("WAVE", Rect::new(8, 119, 66, 44)),
            ("LIVES", Rect::new(82, 119, 66, 44)),
        ],
        buttons: vec![
            Button::new("left", "<", Rect::new(8, 250, 66, 166)),
            Button::new("right", ">", Rect::new(82, 250, 66, 166)),
            sound_button(Rect::new(496, 190, 44, 44)),
            Button::new("pause", "PAUSE", Rect::new(544, 190, 168, 44)),
            Button::new("fire", "SPRAY", Rect::new(496, 250, 216, 166)),
        ],
        help: &["A D   MOVE", "SPACE SPRAY", "P     PAUSE", "M     SOUND"],
        help_pos: (510, 90),
    }
}

/// Upright: the field on top, thumb buttons under it.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 600),
        field: (8, 62),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 106, 44)),
            ("WAVE", Rect::new(114, 8, 56, 44)),
            ("LIVES", Rect::new(174, 8, 60, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(238, 6, 44, 46)),
            Button::new("pause", "II", Rect::new(286, 6, 46, 46)),
            Button::new("left", "<", Rect::new(8, 476, 96, 116)),
            Button::new("right", ">", Rect::new(112, 476, 96, 116)),
            Button::new("fire", "SPRAY", Rect::new(216, 476, 112, 116)),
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
    /// Squashes and bursts still showing, oldest first.
    pub booms: Vec<Boom>,
    pub sound_on: bool,
    /// The input last used, for the words of prompts (set by `main`).
    pub input: InputKind,
    /// The reduced-motion switch (set by `main` from storage).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Jingles to play, oldest first ([`Game::take_jingles`]).
    jingles: Vec<Jingle>,
    /// A fire press waiting for the next step, so a quick tap between two
    /// steps still sprays.
    fire_queued: bool,
    over_step: u64,
    presses: Vec<Press>,
    /// Drops the tap that changed the screen from acting on the next.
    guard: TapGuard,
    stop: HitStop,
    shake: Shake,
    flash: FlashGate,
    /// The queen's points, in field px.
    popups: Popups<POPUPS>,
    /// The hurry heard: 1 while the last bugs of a wave are left.
    hurry: Follow,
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
            seed,
            sounds: Vec::new(),
            jingles: Vec::new(),
            fire_queued: false,
            over_step: 0,
            presses: Vec::new(),
            guard: TapGuard::default(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            hurry: Follow::new(0, HURRY_HOLD),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    /// The music this screen wants: the title (also under the demo), the
    /// stage rising a layer every two waves, the hurry while the last
    /// few bugs of a wave are left, nothing once the game is over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused => {
                if self.hurry.heard(self.hurry_wanted()) > 0 {
                    Cue::Hurry
                } else {
                    Cue::Stage(1 + (self.field.wave / 2).min(3) as u8)
                }
            }
        }
    }

    /// 1 when the last few bugs of a wave are left (the hurry), else 0.
    fn hurry_wanted(&self) -> u8 {
        u8::from((1..=HURRY_BUGS).contains(&self.field.alive()))
    }

    /// Whether the attract demo is playing on the ready screen.
    pub fn demo(&self) -> bool {
        self.phase == Phase::Ready && self.attract.playing()
    }

    /// Game time in ms, for the tap guard.
    fn now_ms(&self) -> u64 {
        self.steps * 1000 / 60
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn held(&self, keys: Held) -> Held {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Held {
            left: keys.left || holds(Role::Left),
            right: keys.right || holds(Role::Right),
            fire: keys.fire || holds(Role::Fire) || self.fire_queued,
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
        let held = self.held(keys);
        self.fire_queued = false;
        match self.advance(held) {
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
        self.hurry.reset(0);
    }

    /// One step of the field under `held`, with what it shows and plays.
    fn advance(&mut self, held: Held) -> FieldEvent {
        let alive: Vec<bool> = self.field.creatures.iter().map(|c| c.alive).collect();
        let event = self.field.step(held);
        self.note_booms(&alive);
        if event == FieldEvent::WaveCleared {
            self.hurry.reset(0);
        }
        self.hurry.follow(self.hurry_wanted());
        let over = event == FieldEvent::GameOver;
        for sound in self.field.take_sounds() {
            // The game over jingle stands in for the last sprayer's burst.
            if over && sound == Sound::SprayerHit {
                continue;
            }
            self.sounds.extend(sound_name(sound));
        }
        let until = self.steps + BANNER_STEPS;
        match event {
            FieldEvent::Nothing | FieldEvent::GameOver => {}
            FieldEvent::SprayerHit => self.banner = Some(("STUNG!".to_string(), until)),
            FieldEvent::WaveCleared => {
                self.banner = Some((format!("WAVE {}", self.field.wave + 1), until));
                self.jingles.push(Jingle::Clear);
            }
            FieldEvent::ExtraLife => self.banner = Some(("EXTRA LIFE".to_string(), until)),
        }
        event
    }

    /// An effect for each burst the rules started this step (`alive`:
    /// which bugs lived before it), the queen's points popped, the sting
    /// stopped, shaken and flashed; old effects cleared away.
    fn note_booms(&mut self, alive: &[bool]) {
        let step = self.steps;
        self.booms
            .retain(|b| step < b.step + u64::from(draw::BOOM_STEPS) * 2);
        let squashed: Vec<(Kind, FRect)> = self
            .field
            .creatures
            .iter()
            .zip(alive)
            .filter(|(c, was)| **was && !c.alive)
            .map(|(c, _)| (c.kind, self.field.creature_rect(c)))
            .collect();
        let fresh: Vec<swarm_core::Pop> = self
            .field
            .pops
            .iter()
            .filter(|p| p.steps == POP_STEPS)
            .copied()
            .collect();
        for pop in fresh {
            let what = if let Some(points) = pop.points {
                let at = (pop.x as i32, pop.y as i32 + 8);
                let popup = Popup::new(&points.to_string(), at, crate::palette::QUEEN_POINTS, step);
                self.popups.push(popup.scaled(2));
                self.stop.hit(QUEEN_STOP);
                What::Queen
            } else if pop.y >= SPRAYER_Y {
                self.stop.hit(STING_STOP);
                self.shake.kick(STING_SHAKE);
                self.flash.try_flash(step);
                What::Sprayer
            } else if let Some((kind, _)) = squashed
                .iter()
                .find(|(_, r)| r.middle() == pop.x && r.y + r.h / 2.0 == pop.y)
            {
                What::Bug(*kind)
            } else {
                What::Drop
            };
            self.booms.push(Boom {
                what,
                at: (pop.x, pop.y),
                step,
            });
        }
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
            Event::Key(Key::Fire) => self.fire_queued = true,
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
                let role = match (button.and_then(Role::of), id) {
                    (Some(role), _) => role,
                    // A click on the field sprays too; a stray finger does
                    // nothing.
                    (None, PointerId::MouseLeft) => Role::Fire,
                    _ => return Outcome::Continue,
                };
                if role == Role::Fire {
                    self.fire_queued = true;
                }
                self.presses.push(Press { id, role });
            }
            Event::Move { id, pos } => {
                // A thumb sliding from < to > works the new one; sliding
                // off the controls keeps the last.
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
            self.sounds.push("chime");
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
        Rect::new(area.x + area.w / 2 - 88, area.y + 166, 176, 30)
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
                self.seed = self.seed.wrapping_add(1);
                self.fresh_field(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    /// A game begins: the first wave's banner, the start jingle, the tap
    /// guarded.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some(("WAVE 1".to_string(), self.steps + BANNER_STEPS));
        self.jingles.push(Jingle::Start);
        self.guard.changed(self.now_ms());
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
        self.fire_queued = false;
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

    /// Whether a finger or mouse button holds this button (to light it).
    fn lit(&self, action: &str) -> bool {
        Role::of(action).is_some_and(|role| self.presses.iter().any(|p| p.role == role))
    }
}

#[cfg(test)]
mod tests;
