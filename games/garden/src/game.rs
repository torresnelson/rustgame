//! Garden screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes the keys
//! [`Held`]; key presses, the mouse and fingers act through
//! [`Game::handle`]; frames come out on a [`Canvas`](sandbox_ui::Canvas).
//! The juice (hit-stop, shake, the gated flash, bursts, pop-ups) is
//! stepped here and drawn in `draw`; the rules never see it.

use garden_core::{
    CELL, COLUMNS, Cell, Event as FieldEvent, Field, HEIGHT as FIELD_H, Held, POP_STEPS, PopKind,
    ROWS, SHOOTER_H, SHOOTER_W, Sound, WIDTH as FIELD_W, autopilot, clamp_to_zone, drag_rebase,
    drag_target,
};
use pixelfont::Rect;
use sandbox_ui::attract::{self, Attract};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Follow, Jingle};
use sandbox_ui::widgets::{SOUND, contains, sound_button};
use sandbox_ui::{InputKind, PointerId};
use sfx::music::compose::CueSongs;
use touch::{Button, TapGuard, button_at};

mod draw;

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "garden.best";
/// Banners ("WAVE 2", "EXTRA LIFE") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The field freezes this many steps when the bot goes down ...
pub const BOT_STOP: u32 = 6;
/// ... and shakes this far (px) over this many steps (never for a link
/// or a pot: those are routine).
pub const BOT_SHAKE: (i32, u32) = (3, 14);
/// The field freezes this many steps when a pest (springer, sower,
/// smogcrab) is shot: its points are worth a beat.
pub const PEST_STOP: u32 = 3;
/// The music hurries while this few links are left in a wave ...
pub const HURRY_LINKS: usize = 3;
/// ... and, once hurried, stays so this many steps after more are
/// wanted, so it never flaps (a new wave resets it at once).
pub const HURRY_HOLD: u64 = 120;
/// Pop-ups showing at once.
pub const POPUPS: usize = 4;
/// A shot link shows white this many steps before it bursts.
pub const LINK_FLASH: u64 = 3;
/// Bursts still on screen at once, oldest dropped first.
pub const BOOMS_MAX: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Fire (also starts a game).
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
    /// A cogchain link (or its head) shot.
    Link,
    /// A springer, sower or smogcrab shot.
    Pest,
    /// A pot broken up (shot to pieces or eaten).
    Pot,
    Bot,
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
        Sound::PotHit => "pot",
        Sound::PotCleared => "cleared",
        Sound::SegmentHit => "segment",
        Sound::Split => "split",
        Sound::Jumper => "jumper",
        Sound::Dropper => "dropper",
        Sound::Crosser => "crosser",
        Sound::Blight => "blight",
        Sound::CreatureHit => "bonus",
        Sound::PlayerHit => "hit",
        Sound::Restore => "restore",
        Sound::ExtraLife => "life",
        // The clear jingle says it.
        Sound::WaveClear => return None,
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
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), WAVE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Sound and PAUSE: the field is steered by dragging anywhere.
    pub buttons: Vec<Button>,
    /// The keys, shown to keyboard players, and the touch hint.
    pub keys_help: &'static [&'static str],
    pub touch_help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// The help's text scale.
    pub help_scale: i32,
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

    /// A field point in canvas pixels (the tests aim with it).
    #[cfg(test)]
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

/// Sideways: scores and help left of the field, the logo, sound and
/// PAUSE right of it.
pub fn landscape() -> Layout {
    Layout {
        size: (600, 376),
        field: (160, 8),
        title_pos: Some((524, 18)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 12, 144, 44)),
            ("BEST", Rect::new(4, 64, 144, 44)),
            ("WAVE", Rect::new(4, 116, 64, 44)),
            ("LIVES", Rect::new(72, 116, 76, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(456, 64, 92, 44)),
            sound_button(Rect::new(552, 64, 44, 44)),
        ],
        keys_help: &["ARROWS", " MOVE", "SPACE", " FIRE", "P PAUSE", "M SOUND"],
        touch_help: &["DRAG", "ANYWHERE", "TO MOVE", "AND FIRE"],
        help_pos: (10, 176),
        help_scale: 2,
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
        keys_help: &["ARROWS MOVE, SPACE FIRES"],
        touch_help: &["DRAG TO MOVE, HOLD TO FIRE"],
        help_pos: (152, 433),
        help_scale: 1,
    }
}

/// A finger dragging the bot: it moves by the finger's motion from
/// where both were when the finger went down (or took over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub id: PointerId,
    /// Where the finger was then (canvas pixels).
    pub start: (i32, i32),
    pub pos: (i32, i32),
    /// Where the bot was then (moved along at the patch's edges).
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

    /// Where it wants the bot.
    pub fn target(&self) -> (f32, f32) {
        drag_target(self.anchor, self.start, self.pos)
    }

    /// The finger moved to `pos`.
    pub fn follow(&mut self, pos: (i32, i32)) {
        self.pos = pos;
        self.anchor = drag_rebase(self.anchor, self.start, self.pos);
    }

    /// Steer from here: the finger where it is, the bot where it is.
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
    /// Bursts still showing, oldest first.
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
    /// Fingers down, oldest first; only the first steers.
    pub drags: Vec<Drag>,
    /// The left mouse button is held (it fires).
    mouse_fire: bool,
    /// Where the mouse wants the bot, until a move key is pressed.
    pub mouse_target: Option<(f32, f32)>,
    /// Drops the tap that changed the screen from acting on the next.
    guard: TapGuard,
    stop: HitStop,
    shake: Shake,
    flash: FlashGate,
    /// Pests' points, in field px.
    popups: Popups<POPUPS>,
    /// The hurry heard: 1 while the last links of a wave are left.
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
            drags: Vec::new(),
            mouse_fire: false,
            mouse_target: None,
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
    /// stage rising a layer every two waves, the hurry while the last few
    /// links of a wave are left, nothing once the game is over.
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

    /// 1 when the last few links of a wave are left (the hurry), else 0.
    fn hurry_wanted(&self) -> u8 {
        u8::from((1..=HURRY_LINKS).contains(&self.field.segments()))
    }

    /// Whether the attract demo is playing on the ready screen.
    pub fn demo(&self) -> bool {
        self.phase == Phase::Ready && self.attract.playing()
    }

    /// Game time in ms, for the tap guard.
    fn now_ms(&self) -> u64 {
        self.steps * 1000 / 60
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
        self.shake.tick();
        if self.phase == Phase::Ready {
            self.step_attract();
            return Outcome::Continue;
        }
        if self.phase != Phase::Playing || self.stop.tick() {
            return Outcome::Continue;
        }
        if keys.left || keys.right || keys.up || keys.down {
            self.mouse_target = None;
        }
        let held = self.held(keys);
        self.fire_queued = false;
        let away = self.field.respawn > 0;
        let event = self.advance(held);
        if away && self.field.respawn == 0 {
            // The new bot comes in at the start: fingers steer it from there.
            let shooter = self.field.shooter;
            for drag in &mut self.drags {
                drag.rebase(shooter);
            }
        }
        match event {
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
        let pots: Vec<Cell> = self.field.pots.iter().map(|(cell, _)| cell).collect();
        let event = self.field.step(held);
        self.note_booms(&pots);
        if event == FieldEvent::WaveCleared {
            self.hurry.reset(0);
        }
        self.hurry.follow(self.hurry_wanted());
        let over = event == FieldEvent::GameOver;
        for sound in self.field.take_sounds() {
            // The game over jingle stands in for the last bot's crash.
            if over && sound == Sound::PlayerHit {
                continue;
            }
            self.sounds.extend(sound_name(sound));
        }
        let until = self.steps + BANNER_STEPS;
        match event {
            FieldEvent::Nothing | FieldEvent::GameOver => {}
            FieldEvent::LifeLost => self.banner = Some(("BOT DOWN".to_string(), until)),
            FieldEvent::WaveCleared => {
                self.banner = Some((format!("WAVE {}", self.field.wave + 1), until));
                self.jingles.push(Jingle::Clear);
            }
            FieldEvent::ExtraLife => self.banner = Some(("EXTRA LIFE".to_string(), until)),
        }
        event
    }

    /// An effect for each burst the rules started this step and each pot
    /// gone since `pots` (the cells that held one before it): a pest's
    /// points popped and the field stopped a beat, the bot's loss
    /// stopped, shaken and flashed.
    fn note_booms(&mut self, pots: &[Cell]) {
        let step = self.steps;
        self.booms
            .retain(|b| step < b.step + u64::from(draw::BOOM_STEPS) * 2);
        let fresh: Vec<garden_core::Pop> = self
            .field
            .pops
            .iter()
            .filter(|p| p.steps == POP_STEPS)
            .copied()
            .collect();
        for pop in fresh {
            let what = match pop.kind {
                PopKind::Segment => What::Link,
                PopKind::Creature(points) => {
                    let at = (pop.x as i32, pop.y as i32);
                    let popup = Popup::new(&points.to_string(), at, crate::palette::POINTS, step);
                    self.popups.push(popup.scaled(2));
                    self.stop.hit(PEST_STOP);
                    What::Pest
                }
                PopKind::Shooter => {
                    self.stop.hit(BOT_STOP);
                    self.shake.kick(BOT_SHAKE);
                    self.flash.try_flash(step);
                    What::Bot
                }
            };
            self.push_boom(what, (pop.x, pop.y));
        }
        let gone: Vec<Cell> = pots
            .iter()
            .copied()
            .filter(|&cell| self.field.pots.get(cell).is_none())
            .filter(|cell| (0..COLUMNS).contains(&cell.0) && (0..ROWS).contains(&cell.1))
            .collect();
        for (x, y) in gone {
            let middle = ((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
            self.push_boom(What::Pot, middle);
        }
    }

    fn push_boom(&mut self, what: What, at: (f32, f32)) {
        if self.booms.len() >= BOOMS_MAX {
            self.booms.remove(0);
        }
        self.booms.push(Boom {
            what,
            at,
            step: self.steps,
        });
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
            Event::Key(Key::Motion) => {}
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
            Event::Press { id, pos } => return self.press(id, pos, layout),
            Event::Move { id, pos } => {
                if let Some(drag) = self.drags.iter_mut().find(|d| d.id == id) {
                    drag.follow(pos);
                }
            }
            Event::Release { id } => self.release(id),
        }
        Outcome::Continue
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if id == PointerId::MouseRight {
            return Outcome::Continue;
        }
        self.release(id);
        match button_at(&layout.buttons, pos) {
            Some("pause") => {
                self.toggle_pause();
                return Outcome::Continue;
            }
            Some(SOUND) => {
                self.toggle_sound();
                return Outcome::Continue;
            }
            _ => {}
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
        if id == PointerId::MouseLeft {
            // The mouse steers by hovering; its button fires.
            self.mouse_fire = true;
        } else {
            self.drags.push(Drag::new(id, pos, self.field.shooter));
        }
        self.fire_queued = true;
        Outcome::Continue
    }

    /// A finger or button came up; if the steering finger lifted, the
    /// next one takes over from where it and the bot are.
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

    /// The reduced-motion switch in the pause box.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// The pause box's reduced-motion button, on the canvas.
    pub fn motion_button(&self, layout: &Layout) -> Rect {
        let area = layout.field_rect();
        Rect::new(area.x + area.w / 2 - 88, area.y + 176, 176, 30)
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
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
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
            self.guard.changed(self.now_ms());
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
            self.guard.changed(self.now_ms());
        }
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.phase != Phase::Ready && self.field.score > self.best {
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
