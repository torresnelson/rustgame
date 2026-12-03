//! Kick screens with no engine code: ready, playing, paused, the result
//! between two matches of a run, and over. Each 1/60 s [`Game::step`]
//! takes the [`Keys`] held; key presses and presses, slides and releases
//! of fingers and the mouse act through [`Game::handle`]; frames come out
//! on a [`Canvas`].
//!
//! A run is a string of matches against computer sides one level better
//! each time you win; a draw replays the level and a defeat ends the run.
//! Its score is the goal difference over all its matches (never below
//! zero), and the best is kept.
//!
//! On a touch screen a finger that lands in the left half works a virtual
//! thumbstick that appears where it lands; one in the right half presses
//! the nearer of PASS and SHOOT, and keeps that job wherever it slides.

use kick_core::ai::MAX_LEVEL;
use kick_core::{
    Controls, Event as MatchEvent, LENGTH, Match, Phase as MatchPhase, Sound, Vec2, WIDTH,
    stick_tilt,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{center, sound_button};
use sandbox_ui::{Canvas, PointerId};
use touch::Button;

/// Where the best run is saved.
pub const STORAGE_KEY: &str = "kick.best";
/// Banners ("GOAL!", "HALF TIME") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The screens after a match ignore taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The camera moves this part of the way to where it wants to be each
/// step.
pub const CAMERA_EASE: f32 = 0.12;
/// The camera looks this many steps of the ball's travel ahead of it.
pub const CAMERA_LEAD: f32 = 8.0;
/// How far round the pitch the view may scroll: boards, nets, stands.
pub const MARGIN: f32 = 28.0;

/// A key press, as the game sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space: starts and goes on; shoots in play (held to charge).
    Space,
    /// Enter: starts and goes on; passes in play.
    Enter,
    /// Z or J: pass, or slide tackle without the ball.
    Pass,
    /// X or K: shoot (held to charge).
    Shoot,
    Pause,
    /// Sound on or off.
    Sound,
    /// Back to the ready screen from a pause.
    Menu,
    Escape,
}

/// Keys held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Space, X or K.
    pub shoot: bool,
}

impl Keys {
    /// The arrows or WASD as a stick push, diagonals at full length.
    pub fn stick(self) -> Vec2 {
        let axis = |minus: bool, plus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        Vec2::new(axis(self.left, self.right), axis(self.up, self.down)).normalized()
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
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
    /// A new best run: save [`Game::best`].
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    /// A match won or drawn: the run goes on.
    Result,
    /// A match lost: the run is over.
    Over,
}

/// How the last match went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchResult {
    Win,
    Draw,
    Loss,
}

/// The sound (in `sounds::sounds`) for something on the pitch.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Kick => "kick",
        Sound::Shot => "shot",
        Sound::Tackle => "tackle",
        Sound::Save => "save",
        Sound::Post => "post",
        Sound::Board => "board",
        Sound::Whistle => "whistle",
        Sound::LongWhistle => "long whistle",
        Sound::Goal => "goal",
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// The window on the pitch, which scrolls with the ball.
    pub view: Rect,
    pub portrait: bool,
    /// The score boxes: the human's side, the clock, the computer's.
    pub hud: [Rect; 3],
    pub pause: Button,
    /// The speaker button: sound off and on.
    pub sound: Button,
    /// Where the thumbstick hint is drawn (a thumb may land anywhere in
    /// the left half).
    pub stick: Rect,
    pub pass: Rect,
    pub shoot: Rect,
}

impl Layout {
    /// The START or GO ON button on the screens between matches.
    pub fn go_button(&self) -> Button {
        let v = self.view;
        Button::new(
            "go",
            "START",
            Rect::new(v.x + v.w / 2 - 60, v.y + v.h - 70, 120, 30),
        )
    }

    /// The MENU button on the pause screen.
    pub fn menu_button(&self) -> Button {
        let v = self.view;
        Button::new(
            "menu",
            "MENU",
            Rect::new(v.x + v.w / 2 - 50, v.y + v.h / 2 + 30, 100, 28),
        )
    }

    /// The top-left of the view in pitch pixels for a camera centred on
    /// `camera`, kept within the pitch and its surrounds.
    pub fn origin(&self, camera: Vec2) -> Vec2 {
        let axis = |centre: f32, view: i32, pitch: f32| {
            let half = view as f32 / 2.0;
            let (lo, hi) = (-MARGIN + half, pitch + MARGIN - half);
            let c = if lo > hi {
                pitch / 2.0
            } else {
                centre.clamp(lo, hi)
            };
            (c - half).round()
        };
        Vec2::new(
            axis(camera.x, self.view.w, LENGTH),
            axis(camera.y, self.view.h, WIDTH),
        )
    }
}

/// Wide screens: the view in the middle, the stick to its left, PASS
/// and SHOOT to its right, the score along the top.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        view: Rect::new(140, 50, 360, 306),
        portrait: false,
        hud: [
            Rect::new(4, 8, 132, 38),
            Rect::new(250, 6, 140, 40),
            Rect::new(504, 8, 132, 38),
        ],
        pause: Button::new("pause", "II", Rect::new(452, 2, 44, 44)),
        sound: sound_button(Rect::new(402, 2, 44, 44)),
        stick: Rect::new(4, 52, 132, 304),
        pass: Rect::new(504, 52, 132, 148),
        shoot: Rect::new(504, 208, 132, 148),
    }
}

/// Upright phones: the score along the top, the view under it, the stick
/// bottom left, PASS and SHOOT bottom right.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        view: Rect::new(8, 52, 360, 380),
        portrait: true,
        hud: [
            Rect::new(8, 8, 84, 38),
            Rect::new(96, 8, 92, 38),
            Rect::new(192, 8, 82, 38),
        ],
        pause: Button::new("pause", "II", Rect::new(326, 4, 44, 44)),
        sound: sound_button(Rect::new(278, 4, 44, 44)),
        stick: Rect::new(8, 440, 176, 196),
        pass: Rect::new(192, 440, 176, 94),
        shoot: Rect::new(192, 542, 176, 94),
    }
}

/// What a finger works, decided where it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stick,
    Pass,
    Shoot,
}

/// What a finger landing at `pos` works: the left half is the stick, the
/// right half the nearer of the PASS and SHOOT pads.
pub fn zone_at(layout: &Layout, pos: (i32, i32)) -> Zone {
    if pos.0 < layout.size.0 / 2 {
        return Zone::Stick;
    }
    let gap = |rect: Rect| {
        let (x, y) = center(rect);
        (x - pos.0).pow(2) + (y - pos.1).pow(2)
    };
    if gap(layout.pass) <= gap(layout.shoot) {
        Zone::Pass
    } else {
        Zone::Shoot
    }
}

/// A finger on the screen, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub id: PointerId,
    pub zone: Zone,
    pub start: (i32, i32),
    pub at: (i32, i32),
}

/// The thumbstick from the fingers down, oldest first: where the newest
/// stick finger landed and how far it is pushed.
pub fn stick(touches: &[Touch]) -> Option<(Vec2, Vec2)> {
    let point = |(x, y): (i32, i32)| Vec2::new(x as f32, y as f32);
    touches
        .iter()
        .rev()
        .find(|t| t.zone == Zone::Stick)
        .map(|t| (point(t.start), stick_tilt(point(t.start), point(t.at))))
}

/// A banner over the pitch: a heading, maybe a line under it, and the
/// step it goes at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banner {
    pub text: String,
    pub sub: Option<String>,
    pub until: u64,
    /// A goal's gold plate, else the plain one.
    pub goal: bool,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    /// The match in play (or the last one).
    pub play: Match,
    /// The computer side's level in this run.
    pub level: u32,
    /// Goals for minus goals against over the run's matches.
    pub run_diff: i32,
    /// Matches won in this run.
    pub wins: u32,
    pub best: u32,
    pub new_best: bool,
    pub result: Option<MatchResult>,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    pub banner: Option<Banner>,
    /// The step of the last goal, for the flash.
    pub flash: Option<u64>,
    /// Where the camera looks, in pitch pixels.
    pub camera: Vec2,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers down, oldest first.
    pub touches: Vec<Touch>,
    /// A pass press waiting for the next step.
    pass: bool,
    /// A shoot press waiting for the next step, so a tap between two
    /// steps still shoots.
    shoot_tap: bool,
}

impl Game {
    /// A game on the ready screen; `seed` picks the level the pitch shows
    /// behind it, `best` is the saved best run.
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let play = Match::new(1 + (seed % u64::from(MAX_LEVEL)) as u32);
        let camera = play.ball.pos;
        Self {
            web,
            phase: Phase::Ready,
            play,
            level: 1,
            run_diff: 0,
            wins: 0,
            best,
            new_best: false,
            result: None,
            steps: 0,
            banner: None,
            flash: None,
            camera,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            touches: Vec::new(),
            pass: false,
            shoot_tap: false,
        }
    }

    /// The run's score: its goal difference, never below zero.
    pub fn score(&self) -> u32 {
        self.run_diff.max(0) as u32
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The human's controls this step: the keys where held, else the
    /// thumbstick; pass and shoot from keys, taps and fingers held.
    pub fn controls(&mut self, keys: Keys) -> Controls {
        let by_keys = keys.stick();
        let stick = if by_keys != Vec2::ZERO {
            by_keys
        } else {
            stick(&self.touches).map_or(Vec2::ZERO, |(_, tilt)| tilt)
        };
        let held = self.touches.iter().any(|t| t.zone == Zone::Shoot);
        // Both presses are used up this step, whatever else is held.
        let tapped = std::mem::take(&mut self.shoot_tap);
        Controls {
            stick,
            pass: std::mem::take(&mut self.pass),
            shoot: keys.shoot || held || tapped,
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            if self.phase == Phase::Ready {
                self.follow();
            }
            return Outcome::Continue;
        }
        let controls = self.controls(keys);
        let event = self.play.step(controls);
        for sound in self.play.take_sounds() {
            match (sound, event) {
                // The crowd groans at a goal against.
                (Sound::Goal, MatchEvent::Goal(1)) => self.sounds.push("against"),
                _ => self.sounds.push(sound_name(sound)),
            }
        }
        self.follow();
        let score = format!("YOU {} - {} CPU", self.play.score[0], self.play.score[1]);
        match event {
            MatchEvent::Nothing => {}
            MatchEvent::KickOff => {
                if self.play.half == 2 && self.play.clock == 0 {
                    self.show("2ND HALF", None, false);
                }
            }
            MatchEvent::Goal(team) => {
                self.flash = Some(self.steps);
                let text = if team == 0 { "GOAL!" } else { "CPU SCORES" };
                self.show(text, Some(score), true);
            }
            MatchEvent::HalfTime => self.show("HALF TIME", Some(score), false),
            MatchEvent::FullTime => return self.finish(),
        }
        Outcome::Continue
    }

    /// Move the camera a step towards the ball and where it is going.
    fn follow(&mut self) {
        let ball = self.play.ball;
        let target = ball.pos + ball.vel * CAMERA_LEAD;
        self.camera += (target - self.camera) * CAMERA_EASE;
    }

    fn show(&mut self, text: &str, sub: Option<String>, goal: bool) {
        self.banner = Some(Banner {
            text: text.to_string(),
            sub,
            until: self.steps + BANNER_STEPS,
            goal,
        });
    }

    /// The banner on show now, if any.
    pub fn banner_now(&self) -> Option<&Banner> {
        self.banner.as_ref().filter(|b| self.steps < b.until)
    }

    /// Full time: a win moves the run up a level, a draw replays it, a
    /// loss ends it. A better run is saved at once.
    fn finish(&mut self) -> Outcome {
        let [ours, theirs] = self.play.score;
        let diff = ours as i32 - theirs as i32;
        self.run_diff += diff;
        let result = match diff {
            d if d > 0 => MatchResult::Win,
            0 => MatchResult::Draw,
            _ => MatchResult::Loss,
        };
        self.result = Some(result);
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        match result {
            MatchResult::Win => {
                self.wins += 1;
                self.level = (self.level + 1).min(MAX_LEVEL);
                self.phase = Phase::Result;
                self.sounds.push("win");
            }
            MatchResult::Draw => {
                self.phase = Phase::Result;
                self.sounds.push("draw");
            }
            MatchResult::Loss => {
                self.phase = Phase::Over;
                self.sounds.push("lose");
            }
        }
        if self.score() > self.best {
            self.best = self.score();
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(key) => return self.key(key),
            Event::Press { id, pos } => self.press(id, pos, layout),
            Event::Move { id, pos } => {
                if let Some(touch) = self.touches.iter_mut().find(|t| t.id == id) {
                    touch.at = pos;
                }
            }
            Event::Release { id } => self.touches.retain(|t| t.id != id),
        }
        Outcome::Continue
    }

    fn key(&mut self, key: Key) -> Outcome {
        match (self.phase, key) {
            (_, Key::Pause) => self.toggle_pause(),
            (Phase::Playing, Key::Enter | Key::Pass) => self.pass = true,
            (Phase::Playing, Key::Space | Key::Shoot) => self.shoot_tap = true,
            (Phase::Paused, Key::Menu) => return self.back_to_menu(),
            (_, Key::Space | Key::Enter) => self.go(),
            _ => {}
        }
        Outcome::Continue
    }

    /// M or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("start");
        }
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) {
        if layout.pause.contains(pos) {
            self.toggle_pause();
            return;
        }
        if layout.sound.contains(pos) {
            self.toggle_sound();
            return;
        }
        match self.phase {
            Phase::Paused if layout.menu_button().contains(pos) => {
                self.back_to_menu();
            }
            Phase::Playing if id.is_touch() => {
                let zone = zone_at(layout, pos);
                match zone {
                    Zone::Pass => self.pass = true,
                    Zone::Shoot => self.shoot_tap = true,
                    Zone::Stick => {}
                }
                self.touches.retain(|t| t.id != id);
                self.touches.push(Touch {
                    id,
                    zone,
                    start: pos,
                    at: pos,
                });
            }
            Phase::Playing => {}
            _ => self.go(),
        }
    }

    /// Enter, space or a tap: start a run, go on from a pause, play the
    /// next match, or back to the ready screen after a run.
    fn go(&mut self) {
        let waited = self.steps >= self.over_step + RESTART_STEPS;
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Result if waited => self.kick_off(),
            Phase::Over if waited => {
                self.phase = Phase::Ready;
                self.new_best = false;
            }
            Phase::Result | Phase::Over => {}
        }
    }

    /// A new run from level 1.
    fn begin(&mut self) {
        self.level = 1;
        self.run_diff = 0;
        self.wins = 0;
        self.new_best = false;
        self.result = None;
        self.kick_off();
    }

    /// The next match of the run.
    fn kick_off(&mut self) {
        self.play = Match::new(self.level);
        self.camera = self.play.ball.pos;
        self.phase = Phase::Playing;
        self.flash = None;
        self.pass = false;
        self.shoot_tap = false;
        self.touches.clear();
        let text = format!("LEVEL {}", self.level);
        self.show(&text, Some("KICK OFF".to_string()), false);
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Result | Phase::Over => {}
        }
    }

    /// Pause a match in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.touches.clear();
        self.pass = false;
        self.shoot_tap = false;
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// From a pause back to the ready screen: the run is given up (a best
    /// was already saved at the end of its match).
    fn back_to_menu(&mut self) -> Outcome {
        self.phase = Phase::Ready;
        self.banner = None;
        self.touches.clear();
        self.new_best = false;
        Outcome::Continue
    }

    /// Whether the human's side has the ball (PASS, else TACKLE).
    pub fn attacking(&self) -> bool {
        self.play.possession() == Some(0)
    }

    /// Whether the match is in open play (the clock runs).
    pub fn in_play(&self) -> bool {
        self.play.phase == MatchPhase::Play
    }
}

mod draw;

#[cfg(test)]
mod tests;
