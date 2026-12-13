//! Dive screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes the keys
//! [`Held`]; presses, drags and releases act through [`Game::handle`];
//! frames come out on a [`Canvas`]. The juice (hit-stop, shake, the gated
//! flash, white hit flashes, cracks, pop-ups, the ship's bank) is stepped
//! here and drawn in `draw`; the rules never see it.

mod draw;

use dive_core::{
    Event as FieldEvent, Field, HEIGHT as FIELD_H, Held, Kind, POP_STEPS, SHIP_Y, Sound,
    WIDTH as FIELD_W, autopilot,
};
use pixelfont::Rect;
use sandbox_ui::attract::{self, Attract};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Follow, Jingle};
use sandbox_ui::widgets::{SOUND, center, contains, sound_button};
use sandbox_ui::{Canvas, InputKind, PointerId};
use sfx::music::compose::CueSongs;
use touch::{Button, TapGuard, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "dive.best";
/// Banners ("STAGE 2", "SHIP HIT") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The field freezes this many steps when the ship is hit ...
pub const SHIP_STOP: u32 = 6;
/// ... and shakes this far (px) over this many steps (never for an
/// insect: shooting them down is routine).
pub const SHIP_SHAKE: (i32, u32) = (3, 14);
/// The field freezes this many steps when a beetle commander goes down
/// (its second hit): the big kill lands.
pub const BEETLE_STOP: u32 = 3;
/// An insect shot down shows white this many steps before it bursts.
pub const KILL_FLASH: u64 = 3;
/// The ship keeps its bank this many steps after it stops moving, so a
/// finger hovering on a column does not make it flicker.
pub const BANK_HOLD: u64 = 5;
/// The music hurries while this few enemies are left of a stage.
pub const HURRY_LEFT: usize = 4;
/// Once hurried, the music stays so this many steps after more are
/// wanted, so it never flaps (a new stage resets it at once).
pub const HURRY_HOLD: u64 = 120;
/// Pop-ups showing at once.
pub const POPUPS: usize = 4;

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
    /// Reduced motion on or off (in the pause box).
    Motion,
    Escape,
}

/// What went off on the field, only for show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// An insect shot down (or rammed).
    Enemy(Kind),
    /// A beetle's shell cracked by its first hit: sparks.
    Crack,
    Ship,
}

/// An effect on the field: what, where (its middle, field px) and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boom {
    pub what: What,
    pub at: (f32, f32),
    pub step: u64,
}

/// The sound (in `sounds::sounds`) for something on the field; `None`
/// for what a jingle says instead.
pub fn sound_name(sound: Sound) -> Option<&'static str> {
    Some(match sound {
        Sound::Shot => "shot",
        Sound::EnemyHit => "hit",
        Sound::CommanderHit => "armor",
        Sound::ShipHit => "boom",
        Sound::Dive => "dive",
        Sound::Bonus => "bonus",
        Sound::ExtraLife => "life",
        // The clear jingle has said it a moment before.
        Sound::Stage => return None,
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
    /// Where the logo's middle top goes beside the field, if it does.
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), STAGE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Sound and PAUSE: everything else is steering.
    pub buttons: Vec<Button>,
    /// How to play beside the field: for keys, and for a finger.
    pub help: &'static [&'static str],
    pub touch_help: &'static [&'static str],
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
    #[cfg(test)]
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
}

/// Sideways: scores left of the field, title, help and PAUSE right of it;
/// the lower half of the field steers.
pub fn landscape() -> Layout {
    Layout {
        size: (720, 430),
        field: (200, 15),
        steer: Rect::new(200, 205, 320, 225),
        pad: None,
        title_pos: Some((622, 22)),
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
        help: &["A D   MOVE", "SPACE FIRE", "P     PAUSE", "M     SOUND"],
        touch_help: &["DRAG LOW", "ON THE", "FIELD TO", "STEER AND", "FIRE"],
        help_pos: (538, 110),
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
        touch_help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button steering, and the field column it points at.
#[derive(Clone, Copy, Debug)]
struct Steer {
    id: PointerId,
    column: f32,
}

/// Which enemies there are, before a step: kind, slot, position, hits.
type Roll = Vec<(Kind, (usize, usize), (f32, f32), u32)>;

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners, beats and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    /// Flashes, bursts and sparks still showing, oldest first.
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
    /// steps still shoots.
    fire_queued: bool,
    over_step: u64,
    /// Steering pointers, oldest first; the newest one steers.
    steering: Vec<Steer>,
    /// Drops the tap that changed the screen from acting on the next.
    guard: TapGuard,
    stop: HitStop,
    shake: Shake,
    flash: FlashGate,
    /// Big kills' points, in field px.
    popups: Popups<POPUPS>,
    /// The hurry heard: 1 while the last few enemies of a stage are left.
    hurry: Follow,
    /// The ship's bank (-1 left, 0 level, 1 right) and the step it last
    /// moved that way.
    bank: (i8, u64),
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
            steering: Vec::new(),
            guard: TapGuard::default(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            hurry: Follow::new(0, HURRY_HOLD),
            bank: (0, 0),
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
    /// stage rising a layer every two stages, the hurry while the last
    /// few enemies of a stage are left, nothing once the game is over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused => {
                if self.hurry.heard(self.hurry_wanted()) > 0 {
                    Cue::Hurry
                } else {
                    Cue::Stage(1 + (self.field.stage / 2).min(3) as u8)
                }
            }
        }
    }

    /// 1 when the last few enemies of a normal stage are left (all on
    /// the field), else 0.
    fn hurry_wanted(&self) -> u8 {
        let field = &self.field;
        let all_in = field.enemies.iter().all(|e| e.present());
        let left = field.enemies.len();
        u8::from(!field.bonus() && all_in && (1..=HURRY_LEFT).contains(&left))
    }

    /// Whether the attract demo is playing on the ready screen.
    pub fn demo(&self) -> bool {
        self.phase == Phase::Ready && self.attract.playing()
    }

    /// Game time in ms, for the tap guard.
    fn now_ms(&self) -> u64 {
        self.steps * 1000 / 60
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

    /// The ship's bank to draw: -1 left, 0 level, 1 right.
    pub fn bank(&self) -> i8 {
        let (dir, at) = self.bank;
        if self.steps <= at + BANK_HOLD { dir } else { 0 }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, keys: Held) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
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
        self.bank = (0, 0);
    }

    /// One step of the field under `held`, with what it shows and plays.
    fn advance(&mut self, held: Held) -> FieldEvent {
        let roll: Roll = self
            .field
            .enemies
            .iter()
            .map(|e| (e.kind, (e.column, e.row), e.pos, e.hits))
            .collect();
        let ship_x = self.field.ship_x;
        let event = self.field.step(held);
        let moved = self.field.ship_x - ship_x;
        if moved.abs() > 0.1 {
            self.bank = (moved.signum() as i8, self.steps);
        }
        self.note_booms(&roll);
        if matches!(event, FieldEvent::StageStart) {
            self.hurry.reset(0);
        }
        self.hurry.follow(self.hurry_wanted());
        let over = event == FieldEvent::GameOver;
        for sound in self.field.take_sounds() {
            // The game over jingle stands in for the last ship's blast.
            if over && sound == Sound::ShipHit {
                continue;
            }
            self.sounds.extend(sound_name(sound));
        }
        let text = match event {
            FieldEvent::Nothing | FieldEvent::GameOver => None,
            FieldEvent::ShipHit => Some("SHIP HIT".to_string()),
            FieldEvent::StageCleared => {
                self.jingles.push(Jingle::Clear);
                Some("STAGE CLEAR".to_string())
            }
            FieldEvent::BonusDone { perfect: true, .. } => {
                self.jingles.push(Jingle::Clear);
                Some("PERFECT! +5000".to_string())
            }
            FieldEvent::BonusDone { hits, .. } => {
                self.jingles.push(Jingle::Clear);
                Some(format!("HITS {hits}"))
            }
            FieldEvent::StageStart => Some(self.stage_name()),
            FieldEvent::ExtraLife => Some("EXTRA SHIP".to_string()),
        };
        if let Some(text) = text {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
        event
    }

    /// An effect for each burst the rules started this step (`roll`: the
    /// enemies before it): a white flash then a burst for a kill, sparks
    /// for a cracked shell, a big kill's points popped and the field
    /// stopped a moment, the ship's loss stopped, shaken and flashed; old
    /// effects cleared away.
    fn note_booms(&mut self, roll: &Roll) {
        let step = self.steps;
        self.booms
            .retain(|b| step < b.step + u64::from(draw::BOOM_STEPS) * 2);
        let field = &self.field;
        let slot_of = |e: &dive_core::Enemy| (e.column, e.row);
        for enemy in &field.enemies {
            let was = roll.iter().find(|r| r.1 == slot_of(enemy));
            if was.is_some_and(|r| r.3 < enemy.hits) {
                self.booms.push(Boom {
                    what: What::Crack,
                    at: enemy.pos,
                    step,
                });
            }
        }
        let gone: Vec<(Kind, (f32, f32))> = roll
            .iter()
            .filter(|r| !field.enemies.iter().any(|e| slot_of(e) == r.1))
            .map(|r| (r.0, r.2))
            .collect();
        let fresh: Vec<dive_core::Pop> = field
            .pops
            .iter()
            .filter(|p| p.steps == POP_STEPS)
            .copied()
            .collect();
        for pop in fresh {
            let at = (pop.x, pop.y);
            let what = if pop.y == SHIP_Y {
                self.stop.hit(SHIP_STOP);
                self.shake.kick(SHIP_SHAKE);
                self.flash.try_flash(step);
                What::Ship
            } else {
                let near = |p: &(f32, f32)| (p.0 - at.0).powi(2) + (p.1 - at.1).powi(2);
                let kind = gone
                    .iter()
                    .min_by(|a, b| near(&a.1).total_cmp(&near(&b.1)))
                    .map_or(Kind::Moth, |g| g.0);
                if kind == Kind::Beetle {
                    self.stop.hit(BEETLE_STOP);
                }
                What::Enemy(kind)
            };
            if let Some(points) = pop.points {
                let spot = (pop.x as i32, pop.y as i32 - 4);
                let popup = Popup::new(&points.to_string(), spot, crate::palette::POINTS, step);
                self.popups.push(popup.scaled(2));
            }
            self.booms.push(Boom { what, at, step });
        }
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

    /// The reduced-motion switch in the pause box.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// The pause box's reduced-motion button, on the canvas.
    pub fn motion_button(&self, layout: &Layout) -> Rect {
        let area = layout.field_rect();
        Rect::new(area.x + area.w / 2 - 88, area.y + 196, 176, 30)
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
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Motion) if self.phase == Phase::Paused => return self.toggle_motion(),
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
                } else if self.phase == Phase::Paused && contains(self.motion_button(layout), pos) {
                    return self.toggle_motion();
                } else if self.phase != Phase::Playing {
                    if self.guard.allows(self.now_ms()) {
                        self.go();
                    }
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
            Phase::Ready => {
                self.fresh_field(self.seed);
                self.begin();
            }
            Phase::Paused => self.resume(),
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

    /// A game begins: the first stage's banner, the start jingle, the tap
    /// guarded.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some((self.stage_name(), self.steps + BANNER_STEPS));
        self.jingles.push(Jingle::Start);
        self.guard.changed(self.now_ms());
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
            self.guard.changed(self.now_ms());
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.guard.changed(self.now_ms());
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
}

#[cfg(test)]
mod tests;
