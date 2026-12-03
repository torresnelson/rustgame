//! Hoops screens with no engine code: ready, playing, paused, won (on to
//! the next level) and over. Each 1/60 s [`Game::step`] takes the
//! [`Keys`] held; key presses and presses, slides and releases of
//! fingers and the mouse act through [`Game::handle`]; frames come out on
//! a [`Canvas`] (see `draw`).
//!
//! A run is a string of games against ever better computer teams: each
//! win banks its winning margin and raises the level, the first loss
//! ends the run. The best run's total margin is saved.
//!
//! On a touch screen the left half is a virtual stick that appears where
//! the thumb lands, and the right half has the PASS, SHOOT and TURBO
//! pads (a finger landing elsewhere on that half works the nearest one).
//! Each finger keeps the job it landed on.

use hoops_core::{
    BallState, Event as CourtEvent, HOOP_Z, Input, Match, Phase as CourtPhase, Sound, Vec3, team_of,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{center, contains, sound_button};
use sandbox_ui::{Canvas, PointerId};
use touch::Button;

/// Where the best run is saved.
pub const STORAGE_KEY: &str = "hoops.best";
/// Banners ("SLAM DUNK!", "END OF Q1") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The won and over screens ignore taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The court view on screen, in canvas pixels.
pub const VIEW_W: i32 = 360;
pub const VIEW_H: i32 = 280;
/// Court to screen: the far sideline's row in the view, rows per court
/// px across the court, and the lean of the depth (columns per court px
/// across), which gives the floor and the boards their slant.
pub const FLOOR_TOP: f32 = 168.0;
pub const DEPTH: f32 = 0.3;
pub const SHEAR: f32 = 0.15;
/// How quickly the view catches up with the ball, per step.
pub const CAMERA_EASE: f32 = 0.12;
/// How far (canvas px) a thumb moves from where it landed to push the
/// stick all the way.
pub const STICK_RADIUS: f32 = 32.0;

/// A key press, as the game sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space: shoots in play; starts and goes on elsewhere.
    Space,
    /// Enter: starts and goes on.
    Enter,
    /// X or K: shoot, jump or block.
    Shoot,
    /// Z or J: pass, or steal on defence.
    Pass,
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
    pub shoot: bool,
    pub turbo: bool,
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
    /// A new best run: save `Game::best`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    /// A game won: on to the next level.
    Won,
    /// A game lost: the run is over.
    Over,
}

/// The three action pads on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pad {
    Pass,
    Shoot,
    Turbo,
}

impl Pad {
    pub const ALL: [Pad; 3] = [Pad::Pass, Pad::Shoot, Pad::Turbo];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// What a finger works, decided where it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stick,
    Pad(Pad),
}

/// A finger on the screen, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub id: PointerId,
    pub zone: Zone,
    pub start: (i32, i32),
    pub at: (i32, i32),
}

/// The sound (in `sounds::sounds`) for something on the court.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Dribble => "dribble",
        Sound::Jump => "jump",
        Sound::Shoot => "shoot",
        Sound::Pass => "pass",
        Sound::Swish => "swish",
        Sound::Rim => "rim",
        Sound::Board => "board",
        Sound::Dunk => "dunk",
        Sound::Steal => "steal",
        Sound::Block => "block",
        Sound::Bounce => "bounce",
        Sound::Buzzer => "buzzer",
        Sound::Whistle => "whistle",
        Sound::Hot => "hot",
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the court view.
    pub field: (i32, i32),
    pub portrait: bool,
    /// The score boxes: the person's team, the computer's.
    pub boxes: [Rect; 2],
    /// The game clock and the shot clock.
    pub clock: Rect,
    pub shot: Rect,
    /// The run so far: the margins banked.
    pub run: Rect,
    pub pause: Button,
    /// The speaker button: sound off and on.
    pub sound: Button,
    /// Where the stick hint is drawn (a thumb may land anywhere on the
    /// left half).
    pub stick: Rect,
    /// The PASS, SHOOT and TURBO pads, in [`Pad`] order.
    pub pads: [Rect; 3],
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, VIEW_W, VIEW_H)
    }

    /// The START button on the ready screen.
    pub fn start_button(&self) -> Button {
        let f = self.field_rect();
        Button::new(
            "start",
            "START",
            Rect::new(f.x + f.w / 2 - 60, f.y + 150, 120, 30),
        )
    }

    /// The MENU button on the pause screen.
    pub fn menu_button(&self) -> Button {
        let f = self.field_rect();
        Button::new(
            "menu",
            "MENU",
            Rect::new(f.x + f.w / 2 - 50, f.y + f.h / 2 + 30, 100, 28),
        )
    }
}

/// Wide screens: the court in the middle, the stick hint on the left,
/// the pads on the right, the boxes and clocks along the top.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 336),
        field: (140, 52),
        portrait: false,
        boxes: [Rect::new(4, 6, 132, 42), Rect::new(504, 6, 132, 42)],
        clock: Rect::new(146, 6, 100, 40),
        shot: Rect::new(394, 6, 100, 40),
        run: Rect::new(4, 60, 132, 40),
        pause: Button::new("pause", "II", Rect::new(298, 4, 44, 44)),
        sound: sound_button(Rect::new(346, 4, 44, 44)),
        stick: Rect::new(4, 108, 132, 224),
        pads: [
            Rect::new(504, 132, 132, 96),
            Rect::new(504, 234, 132, 98),
            Rect::new(504, 56, 132, 70),
        ],
    }
}

/// Upright phones: the boxes over the court, the shot clock and pause
/// (and the speaker) under it, and the stick and pads at the bottom for the thumbs.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (8, 64),
        portrait: true,
        boxes: [Rect::new(8, 10, 112, 46), Rect::new(256, 10, 112, 46)],
        clock: Rect::new(128, 10, 120, 46),
        shot: Rect::new(8, 352, 112, 44),
        run: Rect::new(256, 352, 112, 44),
        pause: Button::new("pause", "II", Rect::new(192, 352, 44, 44)),
        sound: sound_button(Rect::new(144, 352, 44, 44)),
        stick: Rect::new(8, 404, 180, 232),
        pads: [
            Rect::new(196, 472, 82, 164),
            Rect::new(286, 472, 82, 164),
            Rect::new(196, 404, 172, 60),
        ],
    }
}

/// What a finger landing at `pos` works: the left half is the stick, the
/// right half the pad it is on, or the nearest one.
pub fn zone_at(layout: &Layout, pos: (i32, i32)) -> Zone {
    if pos.0 < layout.size.0 / 2 {
        return Zone::Stick;
    }
    let gap = |pad: &Pad| {
        let rect = layout.pads[pad.index()];
        if contains(rect, pos) {
            return 0;
        }
        let (x, y) = center(rect);
        (x - pos.0).pow(2) + (y - pos.1).pow(2)
    };
    Zone::Pad(Pad::ALL.into_iter().min_by_key(gap).unwrap_or(Pad::Shoot))
}

/// The stick from the fingers down, oldest first: where the newest stick
/// finger landed and how far it is pushed (each axis -1 to 1).
pub fn stick(touches: &[Touch]) -> Option<((i32, i32), (f32, f32))> {
    let touch = touches.iter().rev().find(|t| t.zone == Zone::Stick)?;
    let dx = (touch.at.0 - touch.start.0) as f32 / STICK_RADIUS;
    let dy = (touch.at.1 - touch.start.1) as f32 / STICK_RADIUS;
    let length = dx.hypot(dy);
    let tilt = if length > 1.0 {
        (dx / length, dy / length)
    } else {
        (dx, dy)
    };
    Some((touch.start, tilt))
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub court: Match,
    /// The computer team's level: 1 for the first game of a run.
    pub level: u32,
    /// The winning margins banked this run.
    pub run: u32,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the court until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// The left edge of the view on the court (court px).
    pub camera: f32,
    /// Fingers down, oldest first.
    pub touches: Vec<Touch>,
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Presses waiting for the next step.
    pass: bool,
    shoot: bool,
    /// Seeds each new game, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let court = Match::new(seed, 1);
        let camera = Self::camera_for(&court);
        Self {
            web,
            phase: Phase::Ready,
            court,
            level: 1,
            run: 0,
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            camera,
            touches: Vec::new(),
            sounds: Vec::new(),
            over_step: 0,
            pass: false,
            shoot: false,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// Where the view wants to be: the ball in the middle, the court's
    /// ends at the view's edges.
    fn camera_for(court: &Match) -> f32 {
        let most = hoops_core::COURT_W - VIEW_W as f32;
        (court.ball.pos.x - VIEW_W as f32 / 2.0).clamp(0.0, most)
    }

    /// The person's controls this step: the keys where held, else the
    /// stick and pads.
    pub fn input(&self, keys: Keys) -> Input {
        let axis = |minus: bool, plus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let by_keys = (axis(keys.left, keys.right), axis(keys.up, keys.down));
        let stick = if by_keys != (0.0, 0.0) {
            by_keys
        } else {
            stick(&self.touches).map_or((0.0, 0.0), |(_, tilt)| tilt)
        };
        let on = |pad: Pad| self.touches.iter().any(|t| t.zone == Zone::Pad(pad));
        Input {
            stick,
            turbo: keys.turbo || on(Pad::Turbo),
            pass: self.pass,
            shoot: keys.shoot || on(Pad::Shoot) || self.shoot,
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let input = self.input(keys);
        self.pass = false;
        self.shoot = false;
        self.court.step(Some(input));
        self.camera += (Self::camera_for(&self.court) - self.camera) * CAMERA_EASE;
        for sound in self.court.take_sounds() {
            self.sounds.push(sound_name(sound));
        }
        let mut outcome = Outcome::Continue;
        for event in self.court.take_events() {
            if let Some(text) = self.banner_for(event) {
                self.banner = Some((text, self.steps + BANNER_STEPS));
            }
            if event == CourtEvent::Final {
                outcome = self.finish();
            }
        }
        outcome
    }

    /// The banner an event earns, if any.
    fn banner_for(&self, event: CourtEvent) -> Option<String> {
        let ours = |p: usize| team_of(p) == 0;
        let text = match event {
            CourtEvent::Basket { dunk: true, .. } => "SLAM DUNK!".to_string(),
            CourtEvent::Basket { points: 3, .. } => "THREE!".to_string(),
            CourtEvent::Basket { .. } => return None,
            CourtEvent::Hot(p) if ours(p) => "ON FIRE!".to_string(),
            CourtEvent::Hot(_) => "CPU ON FIRE!".to_string(),
            CourtEvent::Steal(p) if ours(p) => "STEAL!".to_string(),
            CourtEvent::Steal(_) => "STOLEN!".to_string(),
            CourtEvent::Block(p) if ours(p) => "BLOCKED!".to_string(),
            CourtEvent::Block(_) => "REJECTED!".to_string(),
            CourtEvent::ShotClock(_) => "SHOT CLOCK".to_string(),
            CourtEvent::PeriodOver(q) if q < hoops_core::QUARTERS => format!("END OF Q{q}"),
            CourtEvent::PeriodOver(_) => return None,
            CourtEvent::Overtime => "OVERTIME".to_string(),
            CourtEvent::Final => return None,
        };
        Some(text)
    }

    /// The person's team's points minus the computer's.
    pub fn margin(&self) -> i64 {
        i64::from(self.court.score[0]) - i64::from(self.court.score[1])
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(key) => return self.key(key),
            Event::Press { id, pos } => return self.press(id, pos, layout),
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
            (Phase::Playing, Key::Space | Key::Shoot) => self.shoot = true,
            (Phase::Playing, Key::Pass) => self.pass = true,
            (Phase::Paused, Key::Menu) => return self.back_to_menu(),
            (_, Key::Space | Key::Enter) => return self.go(),
            _ => {}
        }
        Outcome::Continue
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if layout.pause.contains(pos) {
            self.toggle_pause();
            return Outcome::Continue;
        }
        if layout.sound.contains(pos) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        match self.phase {
            Phase::Ready if layout.start_button().contains(pos) => return self.go(),
            Phase::Ready => {}
            Phase::Paused if layout.menu_button().contains(pos) => return self.back_to_menu(),
            Phase::Paused | Phase::Won | Phase::Over => return self.go(),
            Phase::Playing => {
                let zone = zone_at(layout, pos);
                match zone {
                    Zone::Pad(Pad::Pass) => self.pass = true,
                    Zone::Pad(Pad::Shoot) => self.shoot = true,
                    _ => {}
                }
                self.touches.retain(|t| t.id != id);
                self.touches.push(Touch {
                    id,
                    zone,
                    start: pos,
                    at: pos,
                });
            }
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

    /// Enter, space or a tap: start, go on from a pause, the next game
    /// after a win, or back to the ready screen after a loss.
    fn go(&mut self) -> Outcome {
        let ready = self.steps >= self.over_step + RESTART_STEPS;
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Won if ready => self.begin(),
            Phase::Over if ready => {
                self.phase = Phase::Ready;
                self.banner = None;
                self.level = 1;
                self.run = 0;
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// A new game at the current level.
    fn begin(&mut self) {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.court = Match::new(self.seed, self.level);
        self.camera = Self::camera_for(&self.court);
        self.phase = Phase::Playing;
        self.new_best = false;
        self.pass = false;
        self.shoot = false;
        self.touches.clear();
        self.banner = Some((format!("LEVEL {}", self.level), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready
    /// screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => {
                self.go();
            }
            Phase::Won | Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.touches.clear();
        self.pass = false;
        self.shoot = false;
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// From a pause back to the ready screen: the run ends.
    fn back_to_menu(&mut self) -> Outcome {
        self.phase = Phase::Ready;
        self.banner = None;
        self.touches.clear();
        self.level = 1;
        self.run = 0;
        if std::mem::take(&mut self.new_best) {
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// The final buzzer: a win banks the margin and raises the level, a
    /// loss ends the run.
    fn finish(&mut self) -> Outcome {
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        let margin = self.margin();
        if margin > 0 {
            self.phase = Phase::Won;
            self.run += margin as u32;
            self.level += 1;
            self.sounds.push("win");
            if self.run > self.best {
                self.best = self.run;
                self.new_best = true;
                return Outcome::Save;
            }
        } else {
            self.phase = Phase::Over;
            self.sounds.push("lose");
        }
        Outcome::Continue
    }

    /// Where a court point shows on the canvas, in whole pixels.
    pub fn project(&self, layout: &Layout, p: Vec3) -> (i32, i32) {
        let x = p.x - self.camera + (p.z - HOOP_Z) * SHEAR;
        let y = FLOOR_TOP + p.z * DEPTH - p.h;
        (
            layout.field.0 + x.round() as i32,
            layout.field.1 + y.round() as i32,
        )
    }

    /// The person's team has the ball (the PASS pad reads PASS, else
    /// STEAL).
    pub fn on_offense(&self) -> bool {
        match self.court.ball.state {
            BallState::Held(p) => team_of(p) == 0,
            _ => self.court.offense == 0,
        }
    }

    /// The court is showing a break or a dead ball (for the banner
    /// timing in tests and the clock's colour).
    pub fn live(&self) -> bool {
        self.court.phase == CourtPhase::Live
    }
}

mod draw;

#[cfg(test)]
mod tests;
