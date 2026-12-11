//! The SURGE on screen (round seventeen, 2.4, phase 2): its warning,
//! its live state and its pot.
//!
//! - **Warning** ([`Surge::warn`] above 0): the hazard band
//!   ([`hibit_r17::surge_band_at`]) lies along the field's top edge, under
//!   all that flies, with the `SURGE` banner on WARNING's plate.
//! - **Live**: a strip in the boss plate's row one, read the same way:
//!   `SURGE`, a bar of the window's time draining, and the pot on the
//!   right in gold at scale 2 (`+1500`). Under the boss plate when one
//!   is up (a warden in the window), its words alone, no bar.
//! - **End**: the pot pops under the strip's row, rising, for
//!   [`SURGE_POP_STEPS`]: `SURGE +1500` in gold when paid, `POT LOST`
//!   in scarlet when a ship was lost in the window. Words as well as
//!   colour carry it.

use super::*;
use crate::game::banners::{SURGE_POP_STEPS, SurgePop};
use crate::palette::mark_ramps::SURGE_BAND;
use crate::sprites::hibit_r17;
use skyfire_core::Surge;
use skyfire_core::surge::SURGE_STEPS;

/// The strip's name, as the boss plate's row one names its boss.
pub const SURGE_NAME: &str = "SURGE";
/// The pot paid, and lost.
pub const POT_PAID: &str = "SURGE";
pub const POT_LOST: &str = "POT LOST";
/// A window that closed with nothing in its pot.
pub const POT_EMPTY: &str = "SURGE OVER";
/// The bar's cells: gold, a cream top (the hazard's colours, not the
/// boss's red or the dock's green).
pub const BAR_INKS: (Rgb, Rgb) = (master::GOLD, master::CREAM);
/// The bar's left end (field x), after `SURGE`.
pub const BAR_LEFT: i32 = 44;
/// px between the bar and the pot.
pub const POT_GAP: i32 = 6;
/// The pop's centre under the strip's top (field px), and how far it
/// rises over its life.
pub const POP_BELOW: i32 = 26;
pub const POP_RISE: i32 = 10;

/// The pot as the strip says it: `+1500`.
pub fn pot_text(pot: u64) -> String {
    format!("+{pot}")
}

/// What a pop says, and its colour.
pub fn pop_words(pop: &SurgePop) -> (String, Rgb) {
    if pop.end.lost {
        (POT_LOST.to_string(), master::SCARLET)
    } else if pop.end.pot == 0 {
        (POT_EMPTY.to_string(), WHITE)
    } else {
        (format!("{POT_PAID} {}", pot_text(pop.end.pot)), GOLD)
    }
}

/// The strip's top (field y): the field's top, or under the boss
/// plate's foot while a plate is up.
pub fn strip_top(plated: bool) -> i32 {
    if plated { plate::PLATE_FOOT + 1 } else { 0 }
}

/// The live strip for `surge` with its top at field y `top`. Under a
/// boss plate (`top` above 0) it keeps to its words at the sides, with
/// no bar: a black bar there would hide the boss's hull, which comes
/// that low.
pub fn draw_strip(canvas: &mut Canvas, area: Rect, surge: Surge, top: i32) {
    let row = Rect::new(area.x, area.y + top, area.w, area.h - top);
    let pot = pot_text(surge.pot);
    let (w, _) = pixelfont::text_size(&pot, 2);
    let right = area.w - plate::CLOCK_RIGHT - w - POT_GAP;
    let time = (surge.left.min(SURGE_STEPS), SURGE_STEPS);
    if top == 0 {
        Game::draw_bar_span(canvas, row, SURGE_NAME, time, BAR_INKS, (BAR_LEFT, right));
    } else {
        let at = (row.x + 6, row.y + 4);
        plate::outlined_left(canvas, SURGE_NAME, at, WHITE, Small::Label, area);
    }
    let at = (
        row.x + area.w - plate::CLOCK_RIGHT - w,
        row.y + plate::CLOCK_Y,
    );
    plate::outlined_left(canvas, &pot, at, GOLD, 2, area);
}

/// The warning's hazard band along the field's top edge: its tile side
/// by side from the field's left, opaque, clipped to the field, its
/// chevrons marching down with `step`.
pub fn draw_band(canvas: &mut Canvas, area: Rect, top: i32, step: u64) {
    if retro8::on(canvas) {
        retro8::screens::surge_band(canvas, area, top, step);
        #[cfg(test)]
        log::with(|log| {
            let rows = hibit_r17::surge_band_at(step).rows.len() as i32;
            log.surge_bands
                .push(Rect::new(area.x, area.y + top, area.w, rows / 2));
        });
        return;
    }
    let art = hibit_r17::surge_band_at(step);
    let (tw, _th) = art.size();
    let k = canvas.scale();
    let tw = tw.max(1);
    let (x0, y0) = (area.x * k, (area.y + top) * k);
    let mut x = x0;
    while x < (area.x + area.w) * k {
        art.draw(canvas, (x, y0), &SURGE_BAND, Look::PLAIN, area);
        x += tw;
    }
    #[cfg(test)]
    log::with(|log| {
        let h = (_th.max(1) + k - 1) / k;
        log.surge_bands
            .push(Rect::new(area.x, area.y + top, area.w, h));
    });
}

/// The pot pops still up at `step`, centred under the strip's row.
pub fn draw_pops(canvas: &mut Canvas, area: Rect, pops: &[SurgePop], top: i32, step: u64) {
    for pop in pops {
        let age = step.saturating_sub(pop.step);
        if age >= SURGE_POP_STEPS {
            continue;
        }
        let (words, color) = pop_words(pop);
        let rise = (age as i32 * POP_RISE) / SURGE_POP_STEPS as i32;
        let at = (area.x + area.w / 2, area.y + top + POP_BELOW - rise);
        let at = inside_walls(&words, 2, at, area);
        outlined(canvas, &words, at, color, master::BLACK, 2, area);
    }
}

impl Game {
    /// Where the surge shows, if it does: the strip's top (field y);
    /// nothing while paused, on the map or at the gate.
    fn surge_top(&self) -> Option<i32> {
        let picking = matches!(self.field.leg, Leg::Route(_) | Leg::Gate);
        (self.phase == Phase::Playing && !picking).then(|| strip_top(self.boss_plate().is_some()))
    }

    /// The surge's warning band, given the surge now
    /// ([`skyfire_core::Field::surge`]): on the field after the backdrop
    /// and deck, under everything that flies.
    pub(crate) fn draw_surge_band(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        surge: Option<Surge>,
    ) {
        if let (Some(top), Some(s)) = (self.surge_top(), surge)
            && s.warn > 0
        {
            draw_band(canvas, layout.field_rect(), top, self.steps);
        }
    }

    /// The surge's live strip and its pot pops, with the boss plate.
    pub(crate) fn draw_surge(&self, canvas: &mut Canvas, layout: &Layout, surge: Option<Surge>) {
        let Some(top) = self.surge_top() else {
            return;
        };
        let area = layout.field_rect();
        if let Some(s) = surge
            && s.warn == 0
            && s.left > 0
        {
            draw_strip(canvas, area, s, top);
        }
        draw_pops(canvas, area, &self.banners.surge_pops, top, self.steps);
    }
}
