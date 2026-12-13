//! Runner screens with no engine code: ready (with an attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes the keys
//! held as [`Controls`]; presses, moves and releases act through
//! [`Game::handle`]; frames come out on a [`Canvas`].

use pixelfont::Rect;
use runner_core::{
    Cause, Controls, Event as RunEvent, GROUND_Y, Gem, HEIGHT as FIELD_H, Kind, MAX_SPEED,
    PX_PER_METRE, RUNNER_W, Run, STAND_H, START_SPEED, Sound, State, WIDTH as FIELD_W, autopilot,
    full_apex_steps,
};
use sandbox_ui::attract::{Attract, Event as Demo};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, POP_STEPS, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{
    DIM, GOLD, SOUND, WHITE, centered, draw_box, draw_button, draw_sound_button, sound_button,
};
use sandbox_ui::{BLACK, Canvas, InputKind, PointerId};
use touch::{Button, SWIPE_DISTANCE, TapGuard, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "runner.best";
/// Banners ("NEW BEST", "500 M") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// A distance banner every this many metres.
pub const BANNER_METRES: u32 = 500;
/// A crash into a stone or a flyer: the field freezes this many steps,
/// then shakes this far for this long (reduced motion keeps the freeze,
/// drops the shake).
pub const CRASH_STOP: u32 = 6;
pub const CRASH_SHAKE: (i32, u32) = (2, 12);
/// A fall into a gap: a small jolt as the robot drops out of sight.
pub const FALL_SHAKE: (i32, u32) = (1, 8);
/// The landing pose holds this many steps after the feet touch down.
pub const LAND_HOLD: u64 = 5;
/// A puff of dust lasts this many steps (three held frames).
pub const DUST_STEPS: u64 = 12;
/// The sparks of a gem picked up last this many steps.
pub const GEM_SPARK_STEPS: u64 = 9;
/// The music hurries once the run is this far up its speed ramp.
pub const HURRY_SHARE: f32 = 0.75;
/// A 1/60 s step in ms, for the tap guard's clock.
const STEP_MS: u64 = 1_000 / 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Jump (also starts a game).
    Jump,
    Duck,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    /// R: reduced motion on or off (shown in the pause box).
    Motion,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the run.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Jump => "jump",
        Sound::Land => "land",
        Sound::Duck => "duck",
        Sound::Gem => "gem",
        Sound::Tick => "tick",
        Sound::Hit => "hit",
        Sound::Fall => "fall",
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
    /// The reduced-motion setting changed: save `Game::motion`.
    Motion,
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
    Jump,
    Duck,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// DIST, GEMS and SPEED.
    pub readouts: Vec<(&'static str, Rect)>,
    /// Jump and duck (both held) and pause.
    pub buttons: Vec<Button>,
    /// Where the help lines go, under each of these points (one block of
    /// lines a point), if the layout has room.
    pub help_pos: Vec<(i32, i32)>,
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

    /// The pause box, and the reduced-motion button inside it.
    pub fn pause_box(&self) -> (Rect, Rect) {
        let area = self.field_rect();
        let rect = Rect::new(area.x + 40, area.y + 34, area.w - 80, 132);
        let motion = Rect::new(rect.x + 24, rect.y + 84, rect.w - 48, 36);
        (rect, motion)
    }
}

/// Wide: the field fills the middle with SCORE, BEST and DIST under
/// it; down the left the sound button, GEMS and DUCK, down the right
/// pause, SPEED and JUMP, a thumb each. The canvas is cut close round
/// the field so a phone on its side shows the run large.
pub fn landscape() -> Layout {
    Layout {
        size: (512, 288),
        field: (76, 8),
        stat_boxes: vec![
            ("SCORE", Rect::new(72, 220, 120, 44)),
            ("BEST", Rect::new(196, 220, 120, 44)),
        ],
        readouts: vec![
            ("DIST", Rect::new(320, 220, 120, 44)),
            ("GEMS", Rect::new(4, 56, 64, 44)),
            ("SPEED", Rect::new(444, 56, 64, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(4, 4, 64, 44)),
            Button::new("pause", "II", Rect::new(444, 4, 64, 44)),
            Button::new("duck", "DUCK", Rect::new(4, 152, 64, 132)),
            Button::new("jump", "JUMP", Rect::new(444, 152, 64, 132)),
        ],
        help_pos: vec![(36, 112), (476, 112)],
    }
}

/// Upright: scores on top, the field and readouts, then JUMP over DUCK,
/// the width of the screen.
pub fn portrait() -> Layout {
    let readout = |i: i32, name| (name, Rect::new(8 + i * 122, 284, 116, 40));
    Layout {
        size: (376, 620),
        field: (8, 68),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 116, 44)),
            ("BEST", Rect::new(124, 8, 116, 44)),
        ],
        readouts: vec![readout(0, "DIST"), readout(1, "GEMS"), readout(2, "SPEED")],
        buttons: vec![
            sound_button(Rect::new(244, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(292, 8, 80, 44)),
            Button::new("jump", "JUMP", Rect::new(4, 336, 368, 136)),
            Button::new("duck", "DUCK", Rect::new(4, 480, 368, 136)),
        ],
        help_pos: Vec::new(),
    }
}

/// A finger or mouse button held down, and where a swipe is measured
/// from.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
    anchor: (i32, i32),
}

/// A puff of dust in the world: where (world x of its centre) and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub x: f32,
    pub step: u64,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out (animations freeze in
    /// a pause).
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// The input in use, for the prompts' words (`main` sets it).
    pub input: InputKind,
    /// The reduced-motion setting (`main` loads and saves it).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Juice: a crash's freeze, shake and flash, the gems' pop-ups.
    pub stop: HitStop,
    pub shake: Shake,
    pub flash: FlashGate,
    pub popups: Popups<6>,
    /// Gems picked up: where (field px) and when, for their sparks.
    pub sparkles: Vec<((i32, i32), u64)>,
    /// Gems picked up in a row (each within a pop-up's life of the
    /// last), and the step of the last: one pop-up counts them up.
    pub chain: (u32, u64),
    /// Dust kicked up by take-offs and landings.
    pub dust: Vec<Puff>,
    /// The step the feet last touched down.
    pub landed: Option<u64>,
    /// Where (field px) and when the robot crashed, for the knock.
    pub crash: Option<((i32, i32), u64)>,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Music jingles due, oldest first ([`Game::take_jingles`]).
    jingles: Vec<Jingle>,
    over_step: u64,
    presses: Vec<Press>,
    /// The best has been passed this run (its sting played).
    passed_best: bool,
    /// Every step, paused ones too: the tap guard's clock.
    clock: u64,
    guard: TapGuard,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            run: Run::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::default(),
            sparkles: Vec::new(),
            chain: (0, 0),
            dust: Vec::new(),
            landed: None,
            crash: None,
            rng,
            sounds: Vec::new(),
            jingles: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            passed_best: false,
            clock: 0,
            guard: TapGuard::default(),
        }
    }

    /// The tracks Runner's cues play: the kit's names, with a best
    /// jingle and a clear every [`BANNER_METRES`].
    pub fn cue_names() -> CueNames {
        CueNames {
            best: Some("best"),
            ..CueNames::default()
        }
    }

    /// The music the screen wants: the title loop on the ready screen
    /// and in the demo, the stage while running (hurrying near top
    /// speed), silence once the robot is down (the over jingle plays).
    pub fn cue(&self) -> Cue {
        let ramp = (self.run.speed() - START_SPEED) / (MAX_SPEED - START_SPEED);
        match self.phase {
            _ if self.attract.playing() => Cue::Title,
            Phase::Ready => Cue::Title,
            Phase::Playing | Phase::Paused if self.run.state == State::Running => {
                if ramp >= HURRY_SHARE {
                    Cue::Hurry
                } else {
                    Cue::Stage(1)
                }
            }
            Phase::Playing | Phase::Paused | Phase::Over => Cue::Silent,
        }
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    fn now_ms(&self) -> u64 {
        self.clock * STEP_MS
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn controls(&self, keys: Controls) -> Controls {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Controls {
            jump: keys.jump || holds(Role::Jump),
            duck: keys.duck || holds(Role::Duck),
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, keys: Controls) -> Outcome {
        self.clock += 1;
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        self.shake.tick();
        match self.phase {
            Phase::Ready => {
                if let Demo::Start(seed) = self.attract.step(false) {
                    self.fresh_run(seed);
                    self.phase = Phase::Playing;
                }
                Outcome::Continue
            }
            Phase::Playing => self.play(keys),
            Phase::Paused | Phase::Over => Outcome::Continue,
        }
    }

    /// A step of the run, by the player's controls or the demo's pilot.
    fn play(&mut self, keys: Controls) -> Outcome {
        if self.attract.playing() && self.attract.step(false) == Demo::End {
            self.back_to_ready();
            return Outcome::Continue;
        }
        if self.stop.tick() {
            return Outcome::Continue;
        }
        let controls = if self.attract.playing() {
            let pilot = autopilot(&self.run, full_apex_steps() as f32);
            if pilot.press {
                self.run.press_jump();
            }
            pilot.controls
        } else {
            self.controls(keys)
        };
        let metres = self.run.metres();
        let gems = self.run.course.gems.clone();
        let event = self.run.step(controls);
        self.picked_up(&gems);
        let sounds = self.run.take_sounds();
        for &sound in &sounds {
            self.kick_dust(sound);
        }
        if !self.attract.playing() {
            self.sounds.extend(sounds.into_iter().map(sound_name));
            self.milestones(metres);
        }
        match event {
            RunEvent::Nothing => {}
            RunEvent::Crashed(cause) => self.crashed(cause),
            RunEvent::Over => return self.finish(),
        }
        Outcome::Continue
    }

    /// A banner and a cheer every [`BANNER_METRES`], the best's sting
    /// once it is passed.
    fn milestones(&mut self, metres: u32) {
        if self.run.metres() / BANNER_METRES > metres / BANNER_METRES {
            let reached = self.run.metres() / BANNER_METRES * BANNER_METRES;
            self.show(format!("{reached} M"));
            self.jingles.push(Jingle::Clear);
        }
        if !self.passed_best && self.best > 0 && self.run.score() > self.best {
            self.passed_best = true;
            self.sounds.push("best");
            self.jingles.push(Jingle::Best);
            self.show("NEW BEST".to_string());
        }
    }

    /// Where a world point is on the field, in field px.
    pub fn to_field(&self, (x, y): (f32, f32)) -> (i32, i32) {
        ((x - self.run.view_left()).round() as i32, y.round() as i32)
    }

    /// Gems that were in `before` and are gone, but not behind the
    /// field (dropped as the course moves on): picked up. Each throws
    /// sparks and its points rise where it was.
    fn picked_up(&mut self, before: &[Gem]) {
        let left = self.run.view_left();
        let now = &self.run.course.gems;
        let taken: Vec<Gem> = before
            .iter()
            .filter(|g| g.x >= left && !now.contains(g))
            .copied()
            .collect();
        for gem in taken {
            let at = self.to_field((gem.x, gem.y));
            self.sparkles.push((at, self.steps));
            let (count, last) = self.chain;
            let count = if last + POP_STEPS > self.steps && count > 0 {
                count + 1
            } else {
                1
            };
            self.chain = (count, self.steps);
            // One pop-up for a row of gems, counting their points up.
            self.popups.clear();
            let text = format!("+{}", count * runner_core::GEM_POINTS);
            // Over the robot's head, never on it.
            let head = self.run.runner.y - STAND_H - 12.0;
            let lift = at.1.min(head.round() as i32);
            let pop = Popup::new(&text, (at.0, lift), GOLD, self.steps);
            self.popups.push(pop);
        }
        let steps = self.steps;
        self.sparkles
            .retain(|&(_, at)| steps < at + GEM_SPARK_STEPS);
    }

    /// Dust off the feet as they leave and meet the ground; the landing
    /// pose.
    fn kick_dust(&mut self, sound: Sound) {
        let feet = self.run.runner.x + RUNNER_W / 2.0;
        match sound {
            Sound::Land => {
                self.landed = Some(self.steps);
                self.dust.push(Puff {
                    x: feet,
                    step: self.steps,
                });
            }
            Sound::Jump => self.dust.push(Puff {
                x: feet - RUNNER_W / 2.0,
                step: self.steps,
            }),
            _ => {}
        }
        let steps = self.steps;
        self.dust.retain(|p| steps < p.step + DUST_STEPS);
    }

    /// The robot went down: into a stone or a flyer, a freeze, a knock,
    /// a shake and a flash (gated, so never more than three a second);
    /// into a gap, a small jolt.
    fn crashed(&mut self, cause: Cause) {
        self.banner = None;
        self.presses.clear();
        match cause {
            Cause::Hit => {
                let runner = self.run.runner;
                let centre = (runner.x + RUNNER_W, runner.y - STAND_H / 2.0);
                self.crash = Some((self.to_field(centre), self.steps));
                self.stop.hit(CRASH_STOP);
                self.shake.kick(CRASH_SHAKE);
                self.flash.try_flash(self.steps);
            }
            Cause::Fell => self.shake.kick(FALL_SHAKE),
        }
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let input = !matches!(event, Event::Move { .. } | Event::Release { .. });
        // Any input ends a demo, and is swallowed.
        if input && self.attract.input() == Demo::Swallow {
            self.back_to_ready();
            return Outcome::Continue;
        }
        if let Event::Press { .. } = event
            && !self.guard.allows(self.now_ms())
        {
            return Outcome::Continue;
        }
        match event {
            Event::Key(Key::Motion) => return self.toggle_motion(),
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start | Key::Jump) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Jump) => self.run.press_jump(),
            Event::Key(_) => {}
            Event::Press { id, pos } => return self.press(id, pos, layout),
            Event::Move { id, pos } => self.swipe(id, pos),
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// A finger or mouse button went down: a button, the pause box's
    /// switch, a start, or a jump (or duck) held while it stays down.
    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        self.presses.retain(|p| p.id != id);
        let button = button_at(&layout.buttons, pos);
        if button == Some("pause") {
            self.toggle_pause();
            return Outcome::Continue;
        }
        if button == Some(SOUND) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        if self.phase == Phase::Paused
            && Button::new("motion", "", layout.pause_box().1).contains(pos)
        {
            return self.toggle_motion();
        }
        if self.phase != Phase::Playing {
            self.go();
            return Outcome::Continue;
        }
        let role = if button == Some("duck") {
            Role::Duck
        } else {
            self.run.press_jump();
            Role::Jump
        };
        self.presses.push(Press {
            id,
            role,
            anchor: pos,
        });
        Outcome::Continue
    }

    /// R or the pause box's switch: reduced motion on or off.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::Motion
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("gem");
        }
    }

    /// A held press that moved [`SWIPE_DISTANCE`] down turns into a duck;
    /// one that moved as far up turns into a jump.
    fn swipe(&mut self, id: PointerId, pos: (i32, i32)) {
        let Some(press) = self.presses.iter_mut().find(|p| p.id == id) else {
            return;
        };
        let down = pos.1 - press.anchor.1;
        let role = match press.role {
            Role::Jump if down >= SWIPE_DISTANCE => Role::Duck,
            Role::Duck if down <= -SWIPE_DISTANCE => Role::Jump,
            _ => return,
        };
        press.role = role;
        press.anchor = pos;
        if role == Role::Jump {
            self.run.press_jump();
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                let seed = self.rng.u64(..);
                self.fresh_run(seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    /// A new run from `seed`, with the last one's effects cleared.
    fn fresh_run(&mut self, seed: u64) {
        self.run = Run::new(seed);
        self.passed_best = false;
        self.popups.clear();
        self.sparkles.clear();
        self.chain = (0, 0);
        self.dust.clear();
        self.landed = None;
        self.crash = None;
        self.banner = None;
        self.stop = HitStop::default();
        self.shake = Shake::default();
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.presses.clear();
        self.sounds.push("start");
        self.jingles.push(Jingle::Start);
    }

    /// Back to the ready screen with a new run, after a demo. A tap in
    /// the next moment is dropped, so the tap that ended the demo does
    /// not start a game.
    fn back_to_ready(&mut self) {
        self.attract.over();
        let seed = self.rng.u64(..);
        self.fresh_run(seed);
        self.phase = Phase::Ready;
        self.presses.clear();
        self.guard.changed(self.now_ms());
    }

    /// P or the pause button: pause, go on, or start from the ready
    /// screen.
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
        if !self.attract.playing() && self.run.score() > self.best {
            self.best = self.run.score();
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        if self.attract.playing() {
            self.back_to_ready();
            return Outcome::Continue;
        }
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.presses.clear();
        self.guard.changed(self.now_ms());
        self.sounds.push("over");
        self.jingles.push(Jingle::Over);
        if self.run.score() > self.best {
            self.best = self.run.score();
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

/// The robot's speed in metres a second, as the SPEED readout shows it.
pub fn metres_a_second(run: &Run) -> u32 {
    (run.speed() * 60.0 / PX_PER_METRE).round() as u32
}

mod draw;

#[cfg(test)]
mod tests;
