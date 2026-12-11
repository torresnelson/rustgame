//! Juice the game crate owns and steps once a fixed step: hit-stop,
//! screen shake, a gate that keeps screen flashes under three a second,
//! rising pop-up text and sparks (`plans/claude/collection-kit.md`,
//! section 2.3). Bevy-free and drawing-side only: the core never learns
//! of it. Every effect that moves or flashes the screen reads the
//! player's [`Motion`] setting, so a game gets reduced motion for free.
//!
//! The arithmetic is Skyfire's (`games/skyfire/src/game.rs` and
//! `game/draw.rs`), so Skyfire can swap its own copies for these with no
//! pixel changed.
//!
//! A game holds a [`HitStop`], a [`Shake`], a [`FlashGate`] and some
//! [`Popups`] beside its core state:
//!
//! ```
//! use sandbox_ui::juice::{FlashGate, HitStop, Motion, Shake};
//! let (mut stop, mut shake, mut gate) = (HitStop::default(), Shake::default(), FlashGate::default());
//! let motion = Motion::default();
//! // The player's ship is lost at step 100: freeze, shake and flash.
//! stop.hit(6);
//! shake.kick((2, 12));
//! assert!(gate.try_flash(100));
//! // A second flash 10 steps later is refused.
//! assert!(!gate.try_flash(110));
//! // Each step: skip the core step while frozen, decay the shake.
//! let frozen = stop.tick();
//! shake.tick();
//! assert!(frozen);
//! let (dx, dy) = shake.offset(101, motion);
//! assert!(dx.abs() <= 2 && dy.abs() <= 2);
//! ```

use std::f32::consts::TAU;

use pixelfont::Rect;

use crate::canvas::{Canvas, Rgb};
use crate::pixel::blast::spark;
use crate::pixel::paint::{Dither, dither, fill, hash};
use crate::pixel::palette::{AZURE, BLACK, GREY, Palette, SILVER, SKY, WHITE};
use crate::pixel::text::{drawable, outlined};

pub mod motion;

pub use motion::Motion;

/// The longest hit-stop in steps; two at once take the larger, never the
/// sum (Skyfire's `HITSTOP_MAX`).
pub const HITSTOP_MAX: u32 = 8;

/// The strongest shake: its reach in px. Field only, never the HUD.
pub const SHAKE_MAX_PX: i32 = 3;

/// The longest shake in steps.
pub const SHAKE_MAX_STEPS: u32 = 16;

/// Steps a screen flash must wait after the last one: never more than
/// three a second whatever the player does (Skyfire's `BOMB_FLASH_GAP`).
pub const FLASH_GAP: u64 = 20;

/// How far a pop-up rises in px over its life.
pub const POP_RISE: i32 = 10;

/// A pop-up's life in steps (Skyfire's `CALLOUT_STEPS`).
pub const POP_STEPS: u64 = 40;

/// A screen flash's life in steps: white for 2, a half dither for 2, a
/// quarter dither for 2 (Skyfire's bomb flash).
pub const FLASH_STEPS: u64 = 6;
// A flash ends before the gate lets the next one begin.
const _: () = assert!(FLASH_STEPS < FLASH_GAP);

/// A screen flash's colours: the whole area, then the half dither, then
/// the quarter dither (Skyfire's `BOMB_FLASH`).
pub const FLASH_COLORS: [Rgb; 3] = [WHITE, SKY, AZURE];

/// The border a screen flash draws instead under reduced motion, px
/// (K7's `motion::BORDER_PX`).
pub const FLASH_BORDER: i32 = 2;

/// Bytes a pop-up's text holds; longer text is cut.
pub const LABEL_LEN: usize = 16;

/// The field freezes for a few steps on a big event (a hit taken, a
/// boss down): the game skips its core step while [`HitStop::tick`] says
/// so, keeping the input for after.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitStop {
    /// Steps still frozen.
    pub left: u32,
}

impl HitStop {
    /// Freeze for `steps`: two hits at once take the larger, never the
    /// sum, and never longer than [`HITSTOP_MAX`].
    pub fn hit(&mut self, steps: u32) {
        self.left = self.left.max(steps).min(HITSTOP_MAX);
    }

    /// One step: true (and one step fewer to go) while frozen.
    pub fn tick(&mut self) -> bool {
        let frozen = self.left > 0;
        self.left = self.left.saturating_sub(1);
        frozen
    }
}

/// A screen shake: `px` at its start, decaying over `steps`, with
/// `left` to go. Apply [`Shake::offset`] to the field's origin, never to
/// the HUD.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shake {
    /// The reach at its start, px (at most [`SHAKE_MAX_PX`]).
    pub px: i32,
    /// Its length in steps (at most [`SHAKE_MAX_STEPS`]).
    pub steps: u32,
    /// Steps still to go.
    pub left: u32,
}

impl Shake {
    /// Start a shake of `(px, steps)`, unless a stronger one is still
    /// going (one reaching further now than `px`). Clamped to
    /// [`SHAKE_MAX_PX`] and [`SHAKE_MAX_STEPS`]; asked for more, debug
    /// builds stop.
    pub fn kick(&mut self, (px, steps): (i32, u32)) {
        debug_assert!(
            (0..=SHAKE_MAX_PX).contains(&px) && steps <= SHAKE_MAX_STEPS,
            "a shake of {px} px over {steps} steps is over the limit"
        );
        let px = px.clamp(0, SHAKE_MAX_PX);
        let steps = steps.min(SHAKE_MAX_STEPS);
        if px >= self.reach() {
            *self = Shake {
                px,
                steps,
                left: steps,
            };
        }
    }

    /// One step: a step less to go.
    pub fn tick(&mut self) {
        self.left = self.left.saturating_sub(1);
    }

    /// How far the field is jolted now, px: `px` decaying with the steps
    /// left, rounded up (0 once over).
    pub fn reach(&self) -> i32 {
        (self.px.max(0) as u32 * self.left).div_ceil(self.steps.max(1)) as i32
    }

    /// Where the shake puts the field at `step`: a steady jolt for each
    /// step (the same step gives the same offset), within the reach.
    /// `(0, 0)` under reduced motion.
    pub fn offset(&self, step: u64, motion: Motion) -> (i32, i32) {
        let reach = self.reach();
        if reach == 0 {
            return (0, 0);
        }
        let jolt = |salt| (hash(step as i64, 0, salt) * (2 * reach + 1) as f32) as i32 - reach;
        offset(motion, (jolt(11), jolt(12)))
    }
}

/// Keeps screen flashes apart: a flash asked for within `gap` steps of
/// the last one that went off is refused, so flashes never come more
/// than three a second whatever the player mashes (WCAG 2.3.1). The
/// event still happens; only its flash is skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashGate {
    /// The step the last flash began, if any.
    pub at: Option<u64>,
    /// Steps between flashes. A game may make it longer; it never counts
    /// as less than [`FLASH_GAP`].
    pub gap: u64,
}

impl Default for FlashGate {
    fn default() -> Self {
        Self {
            at: None,
            gap: FLASH_GAP,
        }
    }
}

impl FlashGate {
    /// A flash is asked for at `step`: true (and the flash begins) unless
    /// the last one began under the gap ago.
    pub fn try_flash(&mut self, step: u64) -> bool {
        let gap = self.gap.max(FLASH_GAP);
        let lit = self.at.is_none_or(|at| step.saturating_sub(at) >= gap);
        if lit {
            self.at = Some(step);
        }
        lit
    }

    /// Steps since the last flash began, while it shows
    /// ([`FLASH_STEPS`]): the `age` to pass to [`screen_flash`].
    pub fn age(&self, step: u64) -> Option<u64> {
        let age = step.checked_sub(self.at?)?;
        (age < FLASH_STEPS).then_some(age)
    }

    /// Draw the flash showing at `step`, if any, over `area`.
    pub fn draw(&self, canvas: &mut Canvas, area: Rect, step: u64, motion: Motion) {
        if let Some(age) = self.age(step) {
            screen_flash(canvas, area, age, motion);
        }
    }
}

/// A screen flash over `area`, `age` steps after it began, in
/// [`FLASH_COLORS`]: see [`screen_flash_in`]. Only for flashes a
/// [`FlashGate`] let through.
pub fn screen_flash(canvas: &mut Canvas, area: Rect, age: u64, motion: Motion) {
    screen_flash_in(canvas, area, age, FLASH_COLORS, motion);
}

/// A screen flash over `area` in `colors`, `age` steps after it began:
/// the first colour over the whole area for 2 steps, then the second
/// dithered a half for 2, then the third a quarter for 2 (Skyfire's
/// bomb flash), the dither anchored to the area. Under reduced motion
/// the same colours draw only a [`FLASH_BORDER`] px border inside the
/// area, which is too small to count as a general flash. Nothing after
/// [`FLASH_STEPS`].
pub fn screen_flash_in(
    canvas: &mut Canvas,
    area: Rect,
    age: u64,
    colors: [Rgb; 3],
    motion: Motion,
) {
    let [white, half, quarter] = colors;
    let (level, color) = match age {
        0..=1 => (None, white),
        2..=3 => (Some(Dither::Half), half),
        4..=5 => (Some(Dither::Quarter), quarter),
        _ => return,
    };
    for rect in flash_rects(motion, area) {
        match level {
            None => fill(canvas, rect, area, color),
            Some(level) => dither(canvas, rect, level, color, area),
        }
    }
}

// Stand-ins for K7's `Motion::offset`, `Motion::rise` and
// `Motion::flash_rects` (branch `collection-kit-k7`), with exactly their
// semantics: once both parts merge, each call below becomes
// `motion.offset(raw)`, `motion.rise(px)` or `motion.flash_rects(area)`
// and these three go, so reduced motion lives in one place.

/// A shake's offset as drawn: (0, 0) under reduced motion.
fn offset(motion: Motion, raw: (i32, i32)) -> (i32, i32) {
    if motion.reduced { (0, 0) } else { raw }
}

/// How far a pop-up has risen, px, as drawn: 0 under reduced motion.
fn rise(motion: Motion, px: i32) -> i32 {
    if motion.reduced { 0 } else { px }
}

/// The rects a screen flash over `area` lights: the whole area, or under
/// reduced motion its four [`FLASH_BORDER`] px edges.
fn flash_rects(motion: Motion, area: Rect) -> Vec<Rect> {
    if !motion.reduced {
        return vec![area];
    }
    let b = FLASH_BORDER.min(area.w / 2).min(area.h / 2);
    let inner_h = area.h - 2 * b;
    vec![
        Rect::new(area.x, area.y, area.w, b),
        Rect::new(area.x, area.y + area.h - b, area.w, b),
        Rect::new(area.x, area.y + b, b, inner_h),
        Rect::new(area.x + area.w - b, area.y + b, b, inner_h),
    ]
}

/// A pop-up's text: up to [`LABEL_LEN`] bytes held inline, so pushing
/// one allocates nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Label {
    bytes: [u8; LABEL_LEN],
    len: u8,
}

impl Label {
    /// `text`, cut to [`LABEL_LEN`] bytes at a character boundary.
    pub fn new(text: &str) -> Self {
        let mut len = text.len().min(LABEL_LEN);
        while !text.is_char_boundary(len) {
            len -= 1;
        }
        let mut bytes = [0; LABEL_LEN];
        bytes[..len].copy_from_slice(&text.as_bytes()[..len]);
        Self {
            bytes,
            len: len as u8,
        }
    }

    /// The text.
    pub fn as_str(&self) -> &str {
        // Cut at a character boundary of a `str`, so always valid.
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

/// One pop-up: text rising (or sinking) from where something happened,
/// outlined in black, for [`POP_STEPS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Popup {
    /// Its text.
    pub text: Label,
    /// Its centre when born, canvas px.
    pub at: (i32, i32),
    /// The step it was born.
    pub born: u64,
    /// Its colour (the outline is black).
    pub color: Rgb,
    /// How far it rises over its life, px (negative sinks).
    pub rise: i32,
    /// Text scale: 1 or 2.
    pub scale: i32,
}

impl Popup {
    /// `text` at `at` in `color`, born at `step`: rising [`POP_RISE`] px,
    /// at scale 2.
    pub fn new(text: &str, at: (i32, i32), color: Rgb, step: u64) -> Self {
        Self {
            text: Label::new(text),
            at,
            born: step,
            color,
            rise: POP_RISE,
            scale: 2,
        }
    }

    /// The same, rising `px` (negative sinks).
    pub fn rising(self, px: i32) -> Self {
        Self { rise: px, ..self }
    }

    /// The same at text `scale`.
    pub fn scaled(self, scale: i32) -> Self {
        Self { scale, ..self }
    }

    /// Steps since it was born, while it shows.
    pub fn age(&self, step: u64) -> Option<u64> {
        let age = step.checked_sub(self.born)?;
        (age < POP_STEPS).then_some(age)
    }

    /// Its centre at `step` (born there, `rise` px higher at the end of
    /// its life; where it was born under reduced motion), if it shows.
    pub fn centre(&self, step: u64, motion: Motion) -> Option<(i32, i32)> {
        let age = self.age(step)?;
        let (x, y) = self.at;
        Some((
            x,
            y - rise(motion, self.rise * age as i32 / POP_STEPS as i32),
        ))
    }
}

/// Up to `N` pop-ups at once in a fixed array (nothing allocated per
/// frame): the oldest is replaced when a new one finds no room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Popups<const N: usize> {
    slots: [Option<Popup>; N],
}

impl<const N: usize> Default for Popups<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Popups<N> {
    /// None showing.
    pub const fn new() -> Self {
        Self { slots: [None; N] }
    }

    /// Show `popup`: in a free slot or one whose pop-up is over (at its
    /// birth step), else in place of the oldest.
    pub fn push(&mut self, popup: Popup) {
        debug_assert!(
            drawable(popup.text.as_str()),
            "{:?} has a character the font lacks",
            popup.text.as_str()
        );
        let free = self
            .slots
            .iter()
            .position(|s| s.is_none_or(|p| p.age(popup.born).is_none()));
        let oldest = || (0..N).min_by_key(|&i| self.slots[i].map_or(0, |p| p.born));
        if let Some(i) = free.or_else(oldest) {
            self.slots[i] = Some(popup);
        }
    }

    /// The pop-ups showing at `step`.
    pub fn live(&self, step: u64) -> impl Iterator<Item = &Popup> {
        self.slots
            .iter()
            .flatten()
            .filter(move |p| p.age(step).is_some())
    }

    /// Forget them all (a new game).
    pub fn clear(&mut self) {
        self.slots = [None; N];
    }

    /// Draw the pop-ups showing at `step`, outlined in black and clipped
    /// to `area`, oldest first.
    pub fn draw(&self, canvas: &mut Canvas, area: Rect, step: u64, motion: Motion) {
        let mut live: [Option<&Popup>; N] = [None; N];
        for (slot, p) in live.iter_mut().zip(self.live(step)) {
            *slot = Some(p);
        }
        live.sort_by_key(|p| p.map(|p| p.born));
        for p in live.into_iter().flatten() {
            if let Some(at) = p.centre(step, motion) {
                outlined(canvas, p.text.as_str(), at, p.color, BLACK, p.scale, area);
            }
        }
    }
}

/// Sparks thrown from a hit: `count` [`SPARK`](crate::pixel::blast::SPARK)s
/// flying out in a palette over `steps`, a cross as they are struck,
/// streaks as they fly, then points. Stateless: where they are follows
/// from the hit's position (or a seed) and its age, so the same age
/// always draws the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sparks {
    /// Sparks a hit throws.
    pub count: usize,
    /// Their life in steps.
    pub steps: u64,
    /// Their colours: dark point, mid streak, light cross.
    pub palette: Palette,
}

impl Sparks {
    /// Skyfire's sparks off plated armour: 3 steel sparks over 6 steps.
    pub const PLATED: Sparks = Sparks {
        count: 3,
        steps: 6,
        palette: [GREY, SILVER, WHITE],
    };

    /// A seed for sparks at `at`, so each place throws its own pattern.
    pub fn seed_of((x, y): (i32, i32)) -> i64 {
        i64::from(x) * 7 + i64::from(y) * 13
    }

    /// Draw the sparks of a hit at `at`, `age` steps old, seeded from
    /// the position ([`Sparks::seed_of`]).
    pub fn draw(&self, canvas: &mut Canvas, at: (i32, i32), age: u64, area: Rect, motion: Motion) {
        self.draw_seeded(canvas, at, age, Self::seed_of(at), area, motion);
    }

    /// Draw the sparks of a hit at `(x, y)`, `age` steps old, their
    /// headings from `seed`, clipped to `area` (Skyfire's
    /// `plated_sparks`): nothing once `age` reaches `steps`. Under
    /// reduced motion they burn out where they were struck instead of
    /// flying.
    pub fn draw_seeded(
        &self,
        canvas: &mut Canvas,
        (x, y): (i32, i32),
        age: u64,
        seed: i64,
        area: Rect,
        motion: Motion,
    ) {
        if age >= self.steps {
            return;
        }
        let phase = (age * 3 / self.steps.max(1)) as usize;
        let reach = if motion.reduced {
            2.0
        } else {
            2.0 + 1.5 * age as f32
        };
        for k in 0..self.count {
            let angle = TAU * (k as f32 + hash(seed, k as i64, 31)) / self.count as f32;
            let (dx, dy) = (angle.cos(), angle.sin());
            let at = (
                x + (dx * reach).round() as i32,
                y + (dy * reach).round() as i32,
            );
            spark(canvas, phase, at, (dx, dy), self.palette, area);
        }
    }
}

#[cfg(test)]
mod tests;
