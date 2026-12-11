//! The retro 8-bit look (`plans/claude/skyfire-retro8.md`): the
//! switch, and the dispatch from the shared drawing code to the seven
//! family modules (phase 0).
//!
//! [`Look`] is draw-only: the core never learns of it. `Game::draw`
//! sets the canvas's render scale from it ([`Look::render_scale`]:
//! `RENDER_SCALE` for the hi-bit look, 1 for the retro one), and every
//! hook below the top reads the look back from the canvas ([`on`]), so
//! no helper needs a new argument. Each hook sits at the top of the
//! hi-bit function it replaces, with the same inputs, and calls one
//! function in one family module:
//! - [`field`] (F1): the ship, its flame, shield and guard, shots,
//!   bullets and mines, the shield's shatter, the hangar's fighter;
//! - [`cast`] (F2): enemies with their marks, pods, the exit beacon,
//!   the waller's gap marks;
//! - [`boss`] (F3): the boss and its wreck;
//! - [`fx`] (F4): explosions, plated sparks;
//! - [`backdrop`] and [`deck`] (F5): the sky, stars, planet and nebula,
//!   the station's tiles;
//! - [`screens`] (F7): the logo, 1.5x text, panels and banner plates,
//!   sign plates, the boss plate's marks, sigils, tags, the surge band.
//!
//! Every other piece of hi-bit ramp art drawn through the shared
//! helpers (icons, nodes, medals, pips, the actives' decoy and drones)
//! finds its retro8 twin by its rows ([`twin_at`],
//! `sprites::retro8::twin`): a family takes it over by registering an
//! entry, without touching a shared file. A hi-bit sprite with no twin
//! draws nothing and is noted for the tests (`log::Log::untwinned`).

use super::*;

pub(crate) mod backdrop;
pub(crate) mod boss;
pub(crate) mod cast;
pub(crate) mod deck;
pub(crate) mod field;
pub(crate) mod fx;
pub(crate) mod screens;

/// Which look Skyfire draws in. Draw-only: rules, hit boxes, layouts and
/// touch targets are the same in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// The hi-bit look (render scale 2, ramps, blends): kept, behind
    /// `SKYFIRE_LOOK=hibit`, until the user signs the retro look off
    /// (the plan's phase 3 removes it).
    HiBit,
    /// The retro 8-bit look (render scale 1, master colours, layered
    /// `.abc` sprites, no blends): the default since phase 2.
    #[default]
    Retro8,
}

impl Look {
    /// Fine pixels per logical pixel in this look.
    pub const fn render_scale(self) -> i32 {
        match self {
            Look::HiBit => RENDER_SCALE,
            Look::Retro8 => 1,
        }
    }

    /// The look `SKYFIRE_LOOK` asks for (`hibit`), else the default
    /// retro one: the hi-bit look stays a desktop preview until it is
    /// removed (the browser has no environment, so it draws the
    /// default).
    pub fn from_env() -> Look {
        match std::env::var("SKYFIRE_LOOK").as_deref() {
            Ok("hibit") => Look::HiBit,
            _ => Look::default(),
        }
    }
}

/// Whether `canvas` is drawn in the retro 8-bit look (Skyfire draws
/// Retro8, and only Retro8, at render scale 1).
pub fn on(canvas: &Canvas) -> bool {
    canvas.scale() == 1
}

#[cfg(test)]
thread_local! {
    /// A look the tests force on every `Game::draw` in this thread (the
    /// screenshot sets, the sheets).
    static FORCED: std::cell::Cell<Option<Look>> = const { std::cell::Cell::new(None) };
}

/// Draw every `Game` in `look` on this thread while `run` runs (tests).
#[cfg(test)]
pub fn forced<T>(look: Look, run: impl FnOnce() -> T) -> T {
    let _forced = Forced::new(look);
    run()
}

/// Draws every `Game` on this thread in a look until it drops (tests):
/// the hi-bit look's own tests hold one while that look exists.
#[cfg(test)]
pub struct Forced(Option<Look>);

#[cfg(test)]
impl Forced {
    pub fn new(look: Look) -> Forced {
        Forced(FORCED.with(|f| f.replace(Some(look))))
    }
}

#[cfg(test)]
impl Drop for Forced {
    fn drop(&mut self) {
        FORCED.with(|f| f.set(self.0));
    }
}

impl Game {
    /// The look this draw uses: the game's, or one a test forces.
    pub(crate) fn look_now(&self) -> Look {
        #[cfg(test)]
        if let Some(look) = FORCED.with(|f| f.get()) {
            return look;
        }
        self.look
    }
}

/// How a twin is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// Its own colours.
    Plain,
    /// Its own colours, keyed in black.
    Keyed,
    /// Black, with a rim of this colour (a stop not open, a medal not
    /// earned, a family not open).
    Silhouette(Rgb),
}

/// Draw the retro8 twin of the hi-bit art `rows` with its top-left at
/// `at` (px: fine and logical are the same at render scale 1), each art
/// px `scale` px, clipped to `area`. False (and noted for the tests) if
/// no family registered a twin for `rows`.
pub fn twin_at(
    canvas: &mut Canvas,
    rows: &[&str],
    at: (i32, i32),
    (scale, paint): (i32, Paint),
    area: Rect,
) -> bool {
    let Some((entry, frame)) = crate::sprites::retro8::twin(rows) else {
        #[cfg(test)]
        log::with(|log| {
            log.untwinned
                .push(rows.first().copied().unwrap_or("").to_owned())
        });
        return false;
    };
    let actor = entry.layers(frame);
    let look = Look8::scaled(scale);
    match paint {
        Paint::Plain => actor.draw(canvas, at, look, area),
        Paint::Keyed => actor.draw_keyed(canvas, at, look, master::BLACK, area),
        Paint::Silhouette(rim) => {
            let black = |_, _| [master::BLACK; 3];
            actor.draw_swapped(canvas, at, look, Some(rim), black, area);
        }
    }
    true
}

/// [`twin_at`] centred on `centre`.
pub fn twin_centred(
    canvas: &mut Canvas,
    rows: &[&str],
    centre: (i32, i32),
    (scale, paint): (i32, Paint),
    area: Rect,
) -> bool {
    let (w, h) = crate::sprites::retro8::twin(rows)
        .map_or((0, 0), |(entry, frame)| entry.layers(frame).size());
    let s = scale.max(1);
    let at = (centre.0 - w * s / 2, centre.1 - h * s / 2);
    twin_at(canvas, rows, at, (scale, paint), area)
}

/// The toolkit's sprite look (flips and scale), named apart from
/// [`Look`].
pub type Look8 = sandbox_ui::pixel::Look;
