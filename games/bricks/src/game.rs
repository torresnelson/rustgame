//! Bricks screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes what is [`Held`]; presses, drags and
//! the mouse act at once through [`Game::handle`]; frames come out on a
//! [`Canvas`].

use bricks_core::{
    BALL, Brick, Event as FieldEvent, FRect, Field, HEIGHT as FIELD_H, PADDLE_SPEED, PADDLE_Y,
    WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, WHITE, center, centered, draw_box, draw_button, label, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, TAP_DISTANCE, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "bricks.best";
/// Banners ("LEVEL 2", "BALL LOST") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Shards, flashes and sparks last this many steps.
pub const EFFECT_STEPS: u64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Launch,
    Pause,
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
    /// SCORE, BEST (if shown), LEVEL and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// A strip under the field to drag the paddle from (portrait).
    pub drag_strip: Option<Rect>,
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field rectangle in canvas pixels.
    pub fn to_canvas(&self, r: FRect) -> Rect {
        Rect::new(
            self.field.0 + r.x.round() as i32,
            self.field.1 + r.y.round() as i32,
            r.w.round() as i32,
            r.h.round() as i32,
        )
    }
}

pub fn landscape() -> Layout {
    Layout {
        size: (640, 500),
        field: (24, 10),
        title_pos: Some((516, 40)),
        stat_boxes: vec![
            ("SCORE", Rect::new(404, 80, 224, 44)),
            ("BEST", Rect::new(404, 136, 224, 44)),
            ("LEVEL", Rect::new(404, 192, 108, 44)),
            ("LIVES", Rect::new(520, 192, 108, 44)),
        ],
        buttons: vec![Button::new("pause", "PAUSE", Rect::new(404, 440, 224, 44))],
        help: &[
            "ARROWS OR MOUSE: MOVE",
            "SPACE OR CLICK: LAUNCH",
            "P: PAUSE",
            "",
            "TOUCH: DRAG TO MOVE,",
            "TAP TO LAUNCH",
        ],
        help_pos: (408, 264),
        drag_strip: None,
    }
}

pub fn portrait() -> Layout {
    Layout {
        size: (376, 680),
        field: (8, 64),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 10, 120, 44)),
            ("LEVEL", Rect::new(132, 10, 70, 44)),
            ("LIVES", Rect::new(210, 10, 70, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(288, 10, 84, 44))],
        help: &[],
        help_pos: (0, 0),
        drag_strip: Some(Rect::new(8, 560, 360, 112)),
    }
}

/// Something to show for a moment where it happened: a brick hit but
/// still standing (its index), one broken (as it was), or sparks where
/// the ball left the paddle (field pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Hit(usize),
    Break(Brick),
    Spark(i32, i32),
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

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(&'static str, u64)>,
    /// Effects still showing, for drawing only.
    pub effects: Vec<Effect>,
    over_step: u64,
    presses: Vec<Press>,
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
            over_step: 0,
            presses: Vec::new(),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        if held.left != held.right {
            let dx = if held.left {
                -PADDLE_SPEED
            } else {
                PADDLE_SPEED
            };
            self.field.move_paddle(dx);
        }
        let until = self.steps + BANNER_STEPS;
        let before = self.field.clone();
        let event = self.field.step();
        self.note_effects(&before);
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::LifeLost => self.banner = Some(("BALL LOST", until)),
            FieldEvent::Cleared => self.banner = Some(("LEVEL CLEARED", until)),
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Launch) => self.go(),
            Event::Key(Key::Pause) => self.pause(),
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => {
                if self.phase == Phase::Playing {
                    self.phase = Phase::Paused;
                }
            }
            Event::Hover((x, _)) => {
                if self.phase == Phase::Playing {
                    self.field.paddle_to((x - layout.field.0) as f32);
                }
            }
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.pause();
                    return Outcome::Continue;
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
                    self.field.launch();
                }
            }
        }
        Outcome::Continue
    }

    /// Note what changed in a step to show it: bricks hit or broken,
    /// and the ball sent back up off the paddle. Old effects go.
    fn note_effects(&mut self, before: &Field) {
        let step = self.steps;
        self.effects.retain(|fx| step < fx.step + EFFECT_STEPS);
        // A cleared level lays out new bricks: only the last one broke.
        let after: &[Brick] = if self.field.round == before.round {
            &self.field.bricks
        } else {
            &[]
        };
        for (i, old) in before.bricks.iter().enumerate() {
            let hits = after.get(i).map_or(0, |b| b.hits);
            if old.solid || hits == old.hits {
                continue;
            }
            let kind = if hits == 0 {
                Fx::Break(*old)
            } else {
                Fx::Hit(i)
            };
            self.effects.push(Effect { kind, step });
        }
        let ball = self.field.ball;
        let bounced = before.ball.vy > 0.0 && ball.vy < 0.0;
        if bounced && !self.field.stuck && ball.y + BALL >= PADDLE_Y - 12.0 {
            let at = ((ball.x + BALL / 2.0) as i32, (ball.y + BALL) as i32);
            let kind = Fx::Spark(at.0, at.1);
            self.effects.push(Effect { kind, step });
        }
    }

    /// Start, go on, launch or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready | Phase::Paused => self.phase = Phase::Playing,
            Phase::Playing => self.field.launch(),
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.field = Field::new();
                self.phase = Phase::Playing;
                self.new_best = false;
                self.banner = None;
                self.effects.clear();
            }
            Phase::Over => {}
        }
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => self.phase = Phase::Paused,
            Phase::Paused | Phase::Ready => self.phase = Phase::Playing,
            Phase::Over => {}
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
