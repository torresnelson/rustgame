//! The attract demo (decision 12 (a)): after [`ATTRACT_IDLE`] steps on
//! the title screen with no input, the game plays itself from a fixed
//! seed with its core's autopilot; any key, tap or click ends the demo
//! and is swallowed, and a demo also ends after [`DEMO_STEPS`] or at its
//! game over. No best is saved during a demo and effects are muted
//! (`plans/claude/collection-kit.md`, section 2.6). Bevy-free.
//!
//! How a game wires it:
//! - each frame with any key, tap or click, call [`Attract::input`]
//!   first; on [`Event::Swallow`] go back to the title and drop that
//!   input (it must not also start a game);
//! - each fixed step on the title or in a demo, call
//!   [`Attract::step`]`(false)`: on [`Event::Start`] build a demo game
//!   from the seed, on [`Event::None`] with [`Attract::playing`] step it
//!   with the core's autopilot, on [`Event::End`] go back to the title;
//! - when the demo game is over, call [`Attract::over`];
//! - while [`Attract::playing`], keep the best with [`Attract::best`]
//!   (never saved), mute effects, and draw [`overlay`] over the field.

use pixelfont::Rect;

use crate::canvas::Canvas;
use crate::pixel::banner::plate;
use crate::pixel::palette::{BLACK, BLUE, GOLD, NAVY, SKY, WHITE};
use crate::pixel::text::outlined;

/// Steps of no input on the title screen before a demo starts (10 s).
pub const ATTRACT_IDLE: u32 = 600;

/// The longest demo in steps (30 s).
pub const DEMO_STEPS: u32 = 1_800;

/// The seeds demos play, in turn: a fixed rotation, so the attract loop
/// shows varied runs and the same run every time it comes round.
pub const DEMO_SEEDS: [u64; 4] = [0x5EED_0001, 0x5EED_0002, 0x5EED_0003, 0x5EED_0004];

/// The overlay's prompt blinks with this period in steps (1 s).
pub const BLINK_PERIOD: u64 = 60;

/// Steps of each [`BLINK_PERIOD`] the prompt shows: two thirds.
pub const BLINK_ON: u64 = 40;

/// Height of the overlay's `DEMO` plate in px.
pub const PLATE_H: i32 = 22;

/// What the game does after a step or an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Nothing changes: keep showing the title, or step the demo.
    None,
    /// Start a demo game from this seed.
    Start(u64),
    /// The demo ran its time or reached its game over: back to the title.
    End,
    /// An input ended the demo: back to the title, and drop the input.
    Swallow,
}

/// A demo in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demo {
    /// The seed its game was built from.
    pub seed: u64,
    /// Steps it has run.
    pub steps: u32,
}

/// The idle timer and the demo, stepped by the game on its title screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attract {
    /// Steps since the last input on the title screen.
    pub idle: u32,
    /// The demo playing, if any.
    pub demo: Option<Demo>,
    /// Index in [`DEMO_SEEDS`] of the next demo's seed.
    next: usize,
}

impl Attract {
    /// A fresh timer, no demo, the first seed next.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a demo is playing (mute effects, keep the best, draw the
    /// [`overlay`]).
    pub fn playing(&self) -> bool {
        self.demo.is_some()
    }

    /// A key, tap or click: ends a demo with [`Event::Swallow`] (the game
    /// drops the input), otherwise restarts the idle count and gives
    /// [`Event::None`] (the title handles the input as usual).
    pub fn input(&mut self) -> Event {
        self.idle = 0;
        if self.demo.take().is_some() {
            Event::Swallow
        } else {
            Event::None
        }
    }

    /// One fixed step on the title or in a demo, with `input` true when a
    /// key, tap or click came this step (the same as [`Attract::input`]).
    /// Starts a demo on the [`ATTRACT_IDLE`]th quiet step and ends it on
    /// its [`DEMO_STEPS`]th.
    pub fn step(&mut self, input: bool) -> Event {
        if input {
            return self.input();
        }
        match &mut self.demo {
            Some(demo) => {
                demo.steps += 1;
                if demo.steps >= DEMO_STEPS {
                    self.demo = None;
                    Event::End
                } else {
                    Event::None
                }
            }
            None => {
                self.idle += 1;
                if self.idle < ATTRACT_IDLE {
                    return Event::None;
                }
                self.idle = 0;
                let seed = DEMO_SEEDS[self.next];
                self.next = (self.next + 1) % DEMO_SEEDS.len();
                self.demo = Some(Demo { seed, steps: 0 });
                Event::Start(seed)
            }
        }
    }

    /// The demo game is over: end the demo and restart the idle count.
    pub fn over(&mut self) {
        self.demo = None;
        self.idle = 0;
    }

    /// The best to keep after a run scored `score`: the larger of the two
    /// in a real game, `best` unchanged during a demo (a demo never sets
    /// or saves a best).
    pub fn best(&self, best: u32, score: u32) -> u32 {
        if self.playing() {
            best
        } else {
            best.max(score)
        }
    }
}

/// Whether the overlay's prompt shows at `step` (two thirds of the time,
/// once a second, under three blinks a second).
pub fn prompt_on(step: u64) -> bool {
    step % BLINK_PERIOD < BLINK_ON
}

/// The demo's overlay on the field `area`: a `DEMO` plate across its top
/// and the blinking start `prompt` (the game's `Prompt::start` line) near
/// its bottom, at scale 2 when it fits and scale 1 otherwise. Draws
/// nothing outside `area`; the same `step` draws the same.
pub fn overlay(canvas: &mut Canvas, area: Rect, step: u64, prompt: &str) {
    let plate_rect = Rect::new(area.x, area.y + 8, area.w, PLATE_H);
    plate(canvas, plate_rect, [NAVY, BLUE, SKY], None, area);
    let middle = area.x + area.w / 2;
    outlined(
        canvas,
        "DEMO",
        (middle, plate_rect.y + (PLATE_H - 2) / 2),
        GOLD,
        BLACK,
        2,
        area,
    );
    if prompt.is_empty() || !prompt_on(step) {
        return;
    }
    let scale = if pixelfont::text_size(prompt, 2).0 + 4 <= area.w {
        2
    } else {
        1
    };
    let height = pixelfont::text_size(prompt, scale).1;
    let y = area.y + area.h - 12 - height / 2;
    outlined(canvas, prompt, (middle, y), WHITE, BLACK, scale, area);
}

#[cfg(test)]
mod tests;
