//! Flap screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the run on; key presses and taps act
//! through [`Game::handle`]; frames come out on a [`Canvas`].

use flap_core::{
    CEILING, Column, Event as RunEvent, FLYER_X, GROUND, HEIGHT as FIELD_H, Run, Sound, State,
    WIDTH as FIELD_W, autopilot,
};
use pixelfont::Rect;
use sandbox_ui::attract::{Attract, Event as Demo};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{
    DIM, GOLD, SOUND, WHITE, centered, draw_box, draw_button, draw_sound_button, label,
    sound_button,
};
use sandbox_ui::{BLACK, Canvas, InputKind};
use touch::{Button, TapGuard, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "flap.best";
/// Banners ("NEW BEST") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps, so a frantic flap
/// does not skip it.
pub const RESTART_STEPS: u64 = 45;
/// Steps the wings take to beat down after a flap.
const WINGS_UP_STEPS: u32 = 8;
/// The crash: the field freezes this many steps, then shakes this far
/// for this long (reduced motion keeps the freeze, drops the shake).
pub const CRASH_STOP: u32 = 6;
pub const CRASH_SHAKE: (i32, u32) = (2, 10);
/// Every this many points the clear jingle cheers (Flap has no waves).
pub const CLEAR_POINTS: u32 = 10;
/// A 1/60 s step in ms, for the tap guard's clock.
const STEP_MS: u64 = 1_000 / 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space, up or W: one flap (and starts a game).
    Flap,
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
        Sound::Flap => "flap",
        Sound::Point => "point",
        Sound::Hit => "hit",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// A finger or mouse button went down.
    Press { pos: (i32, i32) },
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Only PAUSE and sound: a tap anywhere else flaps.
    pub buttons: Vec<Button>,
    /// Where the scale-2 help lines start, if the layout has room.
    pub help_pos: Option<(i32, i32)>,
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
        let rect = Rect::new(area.x + 12, area.y + 60, area.w - 24, 132);
        let motion = Rect::new(rect.x + 16, rect.y + 84, rect.w - 32, 36);
        (rect, motion)
    }

    /// A field point in whole canvas pixels.
    #[cfg(test)]
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.floor() as i32,
            self.field.1 + y.floor() as i32,
        )
    }
}

/// Wide screens: title and scores left of the field, pause and help on the
/// right; a tap anywhere else flaps.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (200, 20),
        title_pos: Some((96, 36)),
        stat_boxes: vec![
            ("SCORE", Rect::new(16, 80, 164, 44)),
            ("BEST", Rect::new(16, 140, 164, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(460, 20, 116, 44)),
            sound_button(Rect::new(580, 20, 44, 44)),
        ],
        help_pos: Some((460, 96)),
    }
}

/// Upright phones: scores and pause on top, the field under them; the
/// whole screen is the flap button.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 400),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 84, 44)),
            ("BEST", Rect::new(92, 8, 64, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(160, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(208, 8, 44, 44)),
        ],
        help_pos: None,
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    /// The saved best; it changes only when a run ends (or on Esc).
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Whether this run has already played the new best sting.
    cheered: bool,
    /// The step the bat hit something, for the knock and the daze.
    pub hit_step: Option<u64>,
    /// Where it hit, in field px.
    pub hit_at: (f32, f32),
    /// The input in use, for the prompts' words (`main` sets it).
    pub input: InputKind,
    /// The reduced-motion setting (`main` loads and saves it).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Juice: the crash's freeze, shake and flash, and the point pop-ups.
    pub stop: HitStop,
    pub shake: Shake,
    pub flash: FlashGate,
    pub popups: Popups<4>,
    /// Music jingles due, oldest first ([`Game::take_jingles`]).
    jingles: Vec<Jingle>,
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
            rng,
            sounds: Vec::new(),
            over_step: 0,
            cheered: false,
            hit_step: None,
            hit_at: (0.0, 0.0),
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::default(),
            jingles: Vec::new(),
            clock: 0,
            guard: TapGuard::default(),
        }
    }

    /// The tracks Flap's cues play: the kit's names, with a best jingle.
    pub fn cue_names() -> CueNames {
        CueNames {
            best: Some("best"),
            ..CueNames::default()
        }
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    /// The music the screen wants: the title loop on the ready screen
    /// and in the demo, the stage in flight, silence once the bat is hit
    /// (the game over jingle plays over it).
    pub fn cue(&self) -> Cue {
        match self.phase {
            _ if self.attract.playing() => Cue::Title,
            Phase::Ready => Cue::Title,
            Phase::Playing | Phase::Paused if self.run.state == State::Flying => Cue::Stage(1),
            Phase::Playing | Phase::Paused | Phase::Over => Cue::Silent,
        }
    }

    fn now_ms(&self) -> u64 {
        self.clock * STEP_MS
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self) -> Outcome {
        self.clock += 1;
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        self.shake.tick();
        match self.phase {
            // The bat bobs on the ready screen until the demo starts.
            Phase::Ready => {
                self.run.step();
                if let Demo::Start(seed) = self.attract.step(false) {
                    self.run = Run::new(seed);
                    self.phase = Phase::Playing;
                    self.popups.clear();
                }
            }
            Phase::Playing => {
                if self.attract.playing() && self.attract.step(false) == Demo::End {
                    self.back_to_ready();
                    return Outcome::Continue;
                }
                if self.stop.tick() {
                    return Outcome::Continue;
                }
                if self.attract.playing() && autopilot(&self.run) {
                    self.run.flap();
                }
                let event = self.run.step();
                match event {
                    RunEvent::Hit => self.crashed(),
                    RunEvent::Point => self.scored(),
                    _ => {}
                }
                self.collect_sounds(event);
                if event == RunEvent::Over {
                    return self.finish();
                }
            }
            Phase::Paused | Phase::Over => {}
        }
        Outcome::Continue
    }

    /// The bat hit something: the knock where it hit, a freeze, a shake
    /// and a flash (gated, so never more than three a second).
    fn crashed(&mut self) {
        self.hit_step = Some(self.steps);
        self.hit_at = (FLYER_X, self.run.flyer.y);
        self.stop.hit(CRASH_STOP);
        self.shake.kick(CRASH_SHAKE);
        self.flash.try_flash(self.steps);
    }

    /// A column passed: +1 rises over the bat.
    fn scored(&mut self) {
        let at = (FLYER_X as i32, self.run.flyer.y as i32 - 16);
        self.popups
            .push(Popup::new("+1", at, GOLD, self.steps).scaled(2));
    }

    /// Back to the ready screen with a new run: after a game over or a
    /// demo. A tap in the next moment is dropped, so the tap that left
    /// the last screen does not start a game.
    fn back_to_ready(&mut self) {
        self.attract.over();
        self.run = Run::new(self.rng.u64(..));
        self.phase = Phase::Ready;
        self.new_best = false;
        self.hit_step = None;
        self.popups.clear();
        self.guard.changed(self.now_ms());
    }

    /// The run's sounds by name; the first point over a saved best plays
    /// the best sting instead, under a banner.
    fn collect_sounds(&mut self, event: RunEvent) {
        if self.attract.playing() {
            // The demo is silent but for the title music.
            self.run.take_sounds();
            return;
        }
        let beat_best = event == RunEvent::Point
            && !self.cheered
            && self.best > 0
            && self.run.score > self.best;
        for sound in self.run.take_sounds() {
            if beat_best && sound == Sound::Point {
                self.sounds.push("best");
            } else {
                self.sounds.push(sound_name(sound));
            }
        }
        if beat_best {
            self.cheered = true;
            self.jingles.push(Jingle::Best);
        } else if event == RunEvent::Point && self.run.score.is_multiple_of(CLEAR_POINTS) {
            self.jingles.push(Jingle::Clear);
        }
        if beat_best {
            self.banner = Some(("NEW BEST".to_string(), self.steps + BANNER_STEPS));
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        // Any input ends a demo, and is swallowed.
        if self.attract.input() == Demo::Swallow {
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
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Flap) => self.flap(),
            Event::Press { pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase == Phase::Paused
                    && Button::new("motion", "", layout.pause_box().1).contains(pos)
                {
                    return self.toggle_motion();
                } else {
                    self.flap();
                }
            }
        }
        Outcome::Continue
    }

    /// R or the pause box's button: reduced motion on or off.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::Motion
    }

    /// M, S or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("point");
        }
    }

    /// Space, a click or a tap: flap, starting from the ready screen; go
    /// on from a pause; leave the game over screen.
    fn flap(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.begin();
                self.run.flap();
            }
            Phase::Playing => self.run.flap(),
            Phase::Paused | Phase::Over => self.go(),
        }
        self.collect_sounds(RunEvent::Nothing);
    }

    /// Enter: start without a flap (the bat bobs until the first one), go
    /// on from a pause, or leave the game over screen for the ready one.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => self.back_to_ready(),
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.cheered = false;
        self.sounds.push("start");
        self.jingles.push(Jingle::Start);
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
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
        if self.run.score > self.best {
            self.best = self.run.score;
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
        self.guard.changed(self.now_ms());
        self.sounds.push("over");
        self.jingles.push(Jingle::Over);
        if self.run.score > self.best {
            self.best = self.run.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
