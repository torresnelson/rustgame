//! Bricks screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] takes what is
//! [`Held`]; presses, drags and the mouse act at once through
//! [`Game::handle`]; frames come out on a [`Canvas`]; sounds and music
//! cues are taken by `main` ([`Game::take_sounds`], [`Game::cue`]).

use bricks_core::{
    BALL, Brick, Event as FieldEvent, Field, HEIGHT as FIELD_H, PADDLE_SPEED, PADDLE_Y,
    POINTS_PER_HIT, WIDTH as FIELD_W, autopilot,
};
use pixelfont::Rect;
use sandbox_ui::attract::{Attract, Event as Demo};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{SOUND, sound_button};
use sandbox_ui::{BLACK, Canvas, InputKind, PointerId};
use touch::{Button, TAP_DISTANCE, TapGuard, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "bricks.best";
/// Banners ("LEVEL CLEARED", "BALL LOST") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Shards, sparks and fizzles last this many steps.
pub const EFFECT_STEPS: u64 = 30;
/// A lost ball: the field freezes this many steps and shakes this far
/// for this long (reduced motion keeps the freeze, drops the shake).
pub const LOST_STOP: u32 = 8;
pub const LOST_SHAKE: (i32, u32) = (2, 12);
/// A cleared wall freezes this many steps under its flash.
pub const CLEAR_STOP: u32 = 6;
/// The sled's deck stays dented this many steps after a bounce.
pub const DENT_STEPS: u64 = 4;
/// The music hurries once this few tiles are left.
pub const HURRY_LEFT: usize = 4;
/// The demo waits this many steps with the ball on the sled.
pub const DEMO_SERVE: u64 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Launch,
    Pause,
    /// M: sound on or off.
    Sound,
    /// R: reduced motion on or off (also in the pause box).
    Motion,
    Escape,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    /// The mouse moved here.
    Hover((i32, i32)),
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
    Move {
        id: PointerId,
        pos: (i32, i32),
    },
    Release {
        id: PointerId,
        pos: (i32, i32),
    },
}

/// Keys held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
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
    /// SCORE, BEST, LEVEL, LIVES and LEFT, those the layout has room for.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Sound and pause.
    pub buttons: Vec<Button>,
    /// Where the scale-2 help lines start, if the layout has room.
    pub help_pos: Option<(i32, i32)>,
    /// A strip under the field to drag the paddle from (portrait).
    pub drag_strip: Option<Rect>,
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The pause box, its reduced-motion button and its END GAME button.
    pub fn pause_box(&self) -> (Rect, Rect, Rect) {
        let field = self.field_rect();
        let rect = Rect::new(field.x + 24, field.y + 144, field.w - 48, 200);
        let motion = Rect::new(rect.x + 16, rect.y + 76, rect.w - 32, 44);
        let end = Rect::new(rect.x + 16, rect.y + 128, rect.w - 32, 58);
        (rect, motion, end)
    }
}

/// Wide screens: the field on the left; the logo, the stats, the help
/// and the sound and pause buttons beside it.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 500),
        field: (24, 10),
        title_pos: Some((516, 36)),
        stat_boxes: vec![
            ("SCORE", Rect::new(404, 70, 224, 44)),
            ("BEST", Rect::new(404, 122, 224, 44)),
            ("LEVEL", Rect::new(404, 174, 108, 44)),
            ("LIVES", Rect::new(520, 174, 108, 44)),
            ("LEFT", Rect::new(404, 226, 224, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(404, 430, 58, 58)),
            Button::new("pause", "PAUSE", Rect::new(470, 430, 158, 58)),
        ],
        help_pos: Some((410, 290)),
        drag_strip: None,
    }
}

/// Upright phones: the stats, sound and pause on top, the field, and a
/// strip under it to drag the sled from.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 680),
        field: (8, 64),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 108, 44)),
            ("LEVEL", Rect::new(116, 8, 64, 44)),
            ("LIVES", Rect::new(184, 8, 92, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(280, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(328, 8, 44, 44)),
        ],
        help_pos: None,
        drag_strip: Some(Rect::new(8, 560, 360, 112)),
    }
}

/// Something to show for a moment where it happened: a tile hit but
/// still standing (its index), one broken (as it was), sparks where the
/// ball left the sled, or a ball lost at this x (field pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Hit(usize),
    Break(Brick),
    Spark(i32, i32),
    Lost(i32),
}

/// An effect and the step it started.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub kind: Fx,
    pub step: u64,
}

/// A finger or mouse button held down.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    start: (i32, i32),
    last_x: i32,
    moved: bool,
}

/// A 1/60 s step in ms, for the tap guard's clock.
const STEP_MS: u64 = 1_000 / 60;

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(&'static str, u64)>,
    /// Effects still showing, for drawing only.
    pub effects: Vec<Effect>,
    /// Points rising where they were scored (field pixels).
    pub popups: Popups<8>,
    pub sound_on: bool,
    /// The input in use, for the prompts' words (`main` sets it).
    pub input: InputKind,
    /// The reduced-motion setting (`main` loads and saves it).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Juice: a lost ball's freeze and shake, a cleared wall's flash.
    pub stop: HitStop,
    pub shake: Shake,
    pub flash: FlashGate,
    /// The step the ball last bounced off the sled.
    pub dented: Option<u64>,
    over_step: u64,
    presses: Vec<Press>,
    /// Steps the ball has sat on the sled (the demo serves after a few).
    serving: u64,
    /// Whether this game has already cheered a new best.
    cheered: bool,
    sounds: Vec<&'static str>,
    jingles: Vec<Jingle>,
    /// Every step, paused ones too: the tap guard's clock.
    clock: u64,
    guard: TapGuard,
}

impl Game {
    pub fn new(web: bool, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            effects: Vec::new(),
            popups: Popups::new(),
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            dented: None,
            over_step: 0,
            presses: Vec::new(),
            serving: 0,
            cheered: false,
            sounds: Vec::new(),
            jingles: Vec::new(),
            clock: 0,
            guard: TapGuard::default(),
        }
    }

    /// The tracks Bricks' cues play: the kit's names, with a best jingle.
    pub fn cue_names() -> CueNames {
        CueNames {
            best: Some("best"),
            ..CueNames::default()
        }
    }

    /// The music the screen wants: the title loop on the ready screen and
    /// in the demo, the stage while playing (the hurry once only a few
    /// tiles are left), silence on game over (its jingle plays).
    pub fn cue(&self) -> Cue {
        match self.phase {
            _ if self.attract.playing() => Cue::Title,
            Phase::Ready => Cue::Title,
            Phase::Playing | Phase::Paused => {
                if self.field.bricks_left() <= HURRY_LEFT {
                    Cue::Hurry
                } else {
                    Cue::Stage(1)
                }
            }
            Phase::Over => Cue::Silent,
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

    fn now_ms(&self) -> u64 {
        self.clock * STEP_MS
    }

    /// The sound `name`, unless a demo is playing (it is silent but for
    /// the title music).
    fn sound(&mut self, name: &'static str) {
        if !self.attract.playing() {
            self.sounds.push(name);
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, held: Held) -> Outcome {
        self.clock += 1;
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        self.shake.tick();
        match self.phase {
            Phase::Ready => {
                if let Demo::Start(_) = self.attract.step(false) {
                    self.restart();
                }
                Outcome::Continue
            }
            Phase::Playing => self.play(held),
            Phase::Paused | Phase::Over => Outcome::Continue,
        }
    }

    /// A step of play: the sled moves (by the keys, or the demo's
    /// autopilot), the field steps, and what happened shows and sounds.
    fn play(&mut self, held: Held) -> Outcome {
        if self.attract.playing() && self.attract.step(false) == Demo::End {
            self.back_to_ready();
            return Outcome::Continue;
        }
        if self.stop.tick() {
            return Outcome::Continue;
        }
        if self.attract.playing() {
            let dx = autopilot(&self.field) - self.field.paddle_x;
            self.field
                .move_paddle(dx.clamp(-PADDLE_SPEED, PADDLE_SPEED));
            if self.serving >= DEMO_SERVE {
                self.field.launch();
            }
        } else if held.left != held.right {
            let dx = if held.left {
                -PADDLE_SPEED
            } else {
                PADDLE_SPEED
            };
            self.field.move_paddle(dx);
        }
        self.serving = if self.field.stuck {
            self.serving + 1
        } else {
            0
        };
        let before = self.field.clone();
        let event = self.field.step();
        self.note_effects(&before);
        let until = self.steps + BANNER_STEPS;
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::LifeLost => {
                self.lost(&before);
                self.banner = Some(("BALL LOST", until));
            }
            FieldEvent::Cleared => {
                self.stop.hit(CLEAR_STOP);
                self.flash.try_flash(self.steps);
                self.sound("clear");
                if !self.attract.playing() {
                    self.jingles.push(Jingle::Clear);
                }
                self.banner = Some(("LEVEL CLEARED", until));
            }
            FieldEvent::GameOver => {
                self.lost(&before);
                return self.finish();
            }
        }
        let beat = !self.cheered && self.best > 0 && self.field.score > self.best;
        if beat && !self.attract.playing() {
            self.cheered = true;
            self.sounds.push("best");
            self.jingles.push(Jingle::Best);
            self.banner = Some(("NEW BEST", until));
        }
        Outcome::Continue
    }

    /// The ball fell past the sled: a fizzle where it went, a freeze,
    /// a shake and the fall.
    fn lost(&mut self, before: &Field) {
        let x = (before.ball.x + BALL / 2.0) as i32;
        let step = self.steps;
        self.effects.push(Effect {
            kind: Fx::Lost(x),
            step,
        });
        self.stop.hit(LOST_STOP);
        self.shake.kick(LOST_SHAKE);
        self.sound("lose");
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let acts = matches!(event, Event::Key(_) | Event::Press { .. });
        // Any key or tap ends a demo, and is swallowed.
        if acts && self.attract.input() == Demo::Swallow {
            self.back_to_ready();
            return Outcome::Continue;
        }
        match event {
            Event::Key(Key::Launch) => self.go(),
            Event::Key(Key::Pause) => self.pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Motion) => return self.toggle_motion(),
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => {
                if self.phase == Phase::Playing {
                    self.pause();
                }
            }
            Event::Hover((x, _)) => {
                if self.phase == Phase::Playing && !self.attract.playing() {
                    self.field.paddle_to((x - layout.field.0) as f32);
                }
            }
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                if id == PointerId::MouseRight || !self.guard.allows(self.now_ms()) {
                    return Outcome::Continue;
                }
                if self.phase == Phase::Paused {
                    let (_, motion, end) = layout.pause_box();
                    if Button::new("motion", "", motion).contains(pos) {
                        return self.toggle_motion();
                    }
                    if Button::new("end", "", end).contains(pos) {
                        return self.finish();
                    }
                }
                match button_at(&layout.buttons, pos) {
                    Some("pause") => {
                        self.pause();
                        return Outcome::Continue;
                    }
                    Some(SOUND) => {
                        self.toggle_sound();
                        return Outcome::Continue;
                    }
                    _ => {}
                }
                self.presses.push(Press {
                    id,
                    start: pos,
                    last_x: pos.0,
                    moved: false,
                });
                if self.phase != Phase::Playing {
                    self.go();
                }
            }
            Event::Move { id, pos } => {
                let Some(press) = self.presses.iter_mut().find(|p| p.id == id) else {
                    return Outcome::Continue;
                };
                let dx = pos.0 - press.last_x;
                press.last_x = pos.0;
                let (sx, sy) = press.start;
                if (pos.0 - sx).abs() > TAP_DISTANCE || (pos.1 - sy).abs() > TAP_DISTANCE {
                    press.moved = true;
                }
                // The mouse moves the paddle by hovering; fingers drag it.
                if id.is_touch() && self.phase == Phase::Playing {
                    self.field.move_paddle(dx as f32);
                }
            }
            Event::Release { id, .. } => {
                let Some(index) = self.presses.iter().position(|p| p.id == id) else {
                    return Outcome::Continue;
                };
                let press = self.presses.remove(index);
                if !press.moved && self.phase == Phase::Playing {
                    self.serve();
                }
            }
        }
        Outcome::Continue
    }

    /// Note what changed in a step to show and sound it: tiles hit or
    /// broken (with their points), the ball off the sled, a wall or the
    /// iron. Old effects go.
    fn note_effects(&mut self, before: &Field) {
        let step = self.steps;
        self.effects.retain(|fx| step < fx.step + EFFECT_STEPS);
        // A cleared level lays out new bricks: only the last one broke.
        let after: Vec<u8> = if self.field.round == before.round {
            self.field.bricks.iter().map(|b| b.hits).collect()
        } else {
            Vec::new()
        };
        let mut hit = false;
        for (i, old) in before.bricks.iter().enumerate() {
            let hits = after.get(i).copied().unwrap_or(0);
            if old.solid || hits == old.hits {
                continue;
            }
            hit = true;
            let (kind, sound) = if hits == 0 {
                (Fx::Break(*old), "break")
            } else {
                (Fx::Hit(i), "brick")
            };
            self.effects.push(Effect { kind, step });
            self.sound(sound);
            let r = old.rect();
            let at = ((r.x + r.w / 2.0) as i32, r.y as i32 - 4);
            let points = format!("+{POINTS_PER_HIT}");
            self.popups
                .push(Popup::new(&points, at, crate::palette::POINTS, step).rising(14));
        }
        let (old, ball) = (before.ball, self.field.ball);
        if self.field.stuck || before.stuck {
            return;
        }
        let bounced = old.vy > 0.0 && ball.vy < 0.0 && ball.y + BALL >= PADDLE_Y - 12.0;
        let turned_x = old.vx.signum() != ball.vx.signum() && old.vx != 0.0;
        let turned_y = old.vy.signum() != ball.vy.signum();
        let wall = (turned_x && (ball.x < 8.0 || ball.x + BALL > FIELD_W - 8.0))
            || (turned_y && ball.vy > 0.0 && ball.y < 8.0);
        if bounced {
            let at = ((ball.x + BALL / 2.0) as i32, (ball.y + BALL) as i32);
            self.effects.push(Effect {
                kind: Fx::Spark(at.0, at.1),
                step,
            });
            self.dented = Some(step);
            self.sound("paddle");
        } else if wall && !hit {
            self.sound("wall");
        } else if (turned_x || turned_y) && !hit {
            self.sound("iron");
        }
    }

    /// Send the ball off the sled, if it sits there.
    fn serve(&mut self) {
        if self.field.stuck {
            self.field.launch();
            self.sound("launch");
        }
    }

    /// Start, go on, launch or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => {
                self.phase = Phase::Playing;
                self.sound("resume");
            }
            Phase::Playing => self.serve(),
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.restart();
                self.begin();
            }
            Phase::Over => {}
        }
    }

    /// The game starts: from the ready screen or again after a game over.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.sound("start");
        self.jingles.push(Jingle::Start);
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => {
                self.phase = Phase::Paused;
                self.sound("pause");
            }
            Phase::Paused => {
                self.phase = Phase::Playing;
                self.sound("resume");
            }
            Phase::Ready => self.begin(),
            Phase::Over => {}
        }
    }

    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sound("paddle");
        }
    }

    /// R or the pause box's button: reduced motion on or off.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::Motion
    }

    /// A new field, playing (the demo's too).
    fn restart(&mut self) {
        self.field = Field::new();
        self.phase = Phase::Playing;
        self.new_best = false;
        self.cheered = false;
        self.banner = None;
        self.effects.clear();
        self.popups.clear();
        self.stop = HitStop::default();
        self.shake = Shake::default();
        self.dented = None;
        self.serving = 0;
    }

    /// Back to the ready screen with a new field, after a demo. A tap in
    /// the next moment is dropped, so the tap that ended the demo does
    /// not start a game.
    fn back_to_ready(&mut self) {
        self.attract.over();
        self.restart();
        self.phase = Phase::Ready;
        self.guard.changed(self.now_ms());
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.field.score > self.best && !self.attract.playing() {
            self.best = self.field.score;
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
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
