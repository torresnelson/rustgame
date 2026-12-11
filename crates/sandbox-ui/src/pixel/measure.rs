//! Measurements on a drawn [`Canvas`], shared by a
//! game's tests and its evidence report (`plans/claude/collection-kit.md`,
//! section 2.1): colours on screen and off the master palette, the hard
//! retro look (render scale 1, no blends), mean luminance and flash
//! counts, and contrast of threats on the ground they cross.
//!
//! Checks return the misses as a `Vec<String>` (empty when all is well),
//! so a test is one `assert!(misses.is_empty(), "{misses:#?}")`.
//! Colour-blind previews and pairs live next door in
//! [`cvd`](super::cvd).

use super::palette::{BLACK, MASTER, Palette, contrast};
use crate::canvas::{Canvas, Rgb};
use pixelfont::Rect;
use std::collections::BTreeSet;

/// The most general flashes allowed in any one second (WCAG 2.3.1, three
/// flashes or below threshold). A safety rule: no game passes its own.
pub const FLASH_LIMIT: usize = 3;

/// A flash is a pair of opposing changes in mean relative luminance of
/// at least this much (WCAG 2.3.1's general flash threshold, 10 %).
pub const FLASH_DELTA: f32 = 0.1;

/// Steps in one second: a flash window (the games step at 60 Hz).
pub const STEPS_PER_SECOND: usize = 60;

/// Contrast a graphic must keep against what it stands on (WCAG 1.4.11,
/// 3:1): a threat's body or keyline on every ground tone.
pub const GRAPHICS: f32 = 3.0;

/// Contrast text must keep against its background (WCAG 1.4.3, 4.5:1).
pub const TEXT: f32 = 4.5;

/// Distinct colours the field may show on most screens (Skyfire's
/// budget; a game may pass its own number).
pub const FIELD_COLOURS: usize = 32;

/// The share of the screenshot set that must keep within
/// [`FIELD_COLOURS`].
pub const FIELD_SHARE: f32 = 0.9;

/// Distinct colours no screen's field may go over.
pub const FIELD_MAX: usize = 40;

/// A flash's darker state must be under this relative luminance to count
/// (WCAG 2.3.1: "the darker image is below 0.80").
pub const FLASH_DARK: f32 = 0.8;

/// How many off-master colours [`off_master`] reports at most.
pub const OFF_MASTER_SHOWN: usize = 8;

/// The distinct colours of the logical pixels inside `rect` on `canvas`
/// (each pixel's top-left fine pixel; Skyfire's `colours`).
pub fn colours(canvas: &Canvas, rect: Rect) -> BTreeSet<Rgb> {
    let mut set = BTreeSet::new();
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            if let Some(c) = canvas.get(x, y) {
                set.insert(c);
            }
        }
    }
    set
}

/// The colours inside `rect` that are not [`MASTER`] colours (blends,
/// ramp steps, stray `(r, g, b)`s), each once with the logical position
/// of its first fine pixel, in reading order, at most
/// [`OFF_MASTER_SHOWN`] of them. Every fine pixel is read, so a blend at
/// render scale 2 is found too.
pub fn off_master(canvas: &Canvas, rect: Rect) -> Vec<(Rgb, (i32, i32))> {
    let k = canvas.scale();
    let mut out: Vec<(Rgb, (i32, i32))> = Vec::new();
    for fy in rect.y * k..(rect.y + rect.h) * k {
        for fx in rect.x * k..(rect.x + rect.w) * k {
            let Some(c) = canvas.get_fine(fx, fy) else {
                continue;
            };
            if !MASTER.contains(&c) && !out.iter().any(|&(o, _)| o == c) {
                out.push((c, (fx / k, fy / k)));
                if out.len() == OFF_MASTER_SHOWN {
                    return out;
                }
            }
        }
    }
    out
}

/// The field colour budget over a screenshot set (Skyfire's
/// `field_colour_budget`, its numbers as arguments): no screen shows more
/// than `max` colours, and at least `share` (0.0 to 1.0) of the screens
/// show at most `budget`. Each screen is its name and the colours on its
/// field ([`colours`]). A game passes [`FIELD_COLOURS`], [`FIELD_SHARE`]
/// and [`FIELD_MAX`] or its own numbers. An empty set is a miss: it
/// proves nothing.
pub fn check_colour_budget(
    screens: &[(&str, BTreeSet<Rgb>)],
    budget: usize,
    share: f32,
    max: usize,
) -> Vec<String> {
    if screens.is_empty() {
        return vec!["no screens to measure".to_owned()];
    }
    let mut misses = Vec::new();
    for (name, set) in screens.iter().filter(|(_, set)| set.len() > max) {
        misses.push(format!(
            "{name}: {} colours on the field, over {max}",
            set.len()
        ));
    }
    let over: Vec<(&str, usize)> = screens
        .iter()
        .filter(|(_, set)| set.len() > budget)
        .map(|(name, set)| (*name, set.len()))
        .collect();
    // Skyfire's integer arithmetic on a percentage.
    let percent = (share * 100.0).round() as usize;
    if over.len() * 100 > screens.len() * (100 - percent.min(100)) {
        misses.push(format!(
            "{} of {} screens over {budget} colours: {over:?}",
            over.len(),
            screens.len()
        ));
    }
    misses
}

/// The retro look's hard edges: render scale 1 (no fine grid) and no
/// blended pixel ([`Canvas::blended`]) since the canvas was made or its
/// count reset.
pub fn check_hard(canvas: &Canvas) -> Vec<String> {
    let mut misses = Vec::new();
    if canvas.scale() != 1 {
        misses.push(format!("render scale {}, not 1", canvas.scale()));
    }
    if canvas.blended() != 0 {
        misses.push(format!("{} blended pixels", canvas.blended()));
    }
    misses
}

/// The mean WCAG relative luminance (0.0 to 1.0) of the logical pixels
/// in `rect` (Skyfire's, as it is: what [`flashes`] reads a step at a
/// time). Pixels off the canvas count as BLACK; an empty `rect` is 0.0.
pub fn mean_luminance(canvas: &Canvas, rect: Rect) -> f32 {
    if rect.w <= 0 || rect.h <= 0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            let c = canvas.get(x, y).unwrap_or(BLACK);
            // WCAG relative luminance, from the contrast against black.
            sum += 0.05 * contrast(c, BLACK) - 0.05;
        }
    }
    sum / (rect.w * rect.h) as f32
}

/// General flashes in a run of luminances, one a step (Skyfire's): pairs
/// of opposing changes of at least [`FLASH_DELTA`] (WCAG 2.3.1's general
/// flash), the darker side under [`FLASH_DARK`]. Gives the step each
/// flash ends on.
pub fn flashes(lums: &[f32]) -> Vec<usize> {
    let mut out = Vec::new();
    let Some(&first) = lums.first() else {
        return out;
    };
    let (mut low, mut high) = (first, first);
    let mut rising = None;
    for (i, &l) in lums.iter().enumerate() {
        match rising {
            None if l - low >= FLASH_DELTA && low < FLASH_DARK => {
                rising = Some(i);
                high = l;
            }
            None => low = low.min(l),
            Some(_) => {
                high = high.max(l);
                if high - l >= FLASH_DELTA {
                    out.push(i);
                    rising = None;
                    low = l;
                }
            }
        }
    }
    out
}

/// The most flashes in any one second ([`STEPS_PER_SECOND`] steps) of
/// the flash steps `at` (from [`flashes`]); at most [`FLASH_LIMIT`] is
/// safe.
pub fn worst_second(at: &[usize]) -> usize {
    at.iter()
        .map(|&s| {
            at.iter()
                .filter(|&&t| t >= s && t < s + STEPS_PER_SECOND)
                .count()
        })
        .max()
        .unwrap_or(0)
}

/// How well something with a `body` colour and a `keyline` round it
/// stands off `ground`: the larger of the two contrasts (WCAG ratio).
/// [`GRAPHICS`] (3:1) or more reads.
pub fn stands_out(body: Rgb, keyline: Rgb, ground: Rgb) -> f32 {
    contrast(body, ground).max(contrast(keyline, ground))
}

/// Every threat (a name and its `[dark, mid, light]` palette, the mid
/// colour its body) stands out on every ground tone by its body or its
/// `keyline` ([`stands_out`] at least [`GRAPHICS`]), and its body stands
/// off its own keyline: Skyfire's `threats_stand_out_on_every_hull`, the
/// check that keeps terrain out of the dead band.
pub fn check_stand_out(threats: &[(&str, Palette)], grounds: &[Rgb], keyline: Rgb) -> Vec<String> {
    let mut misses = Vec::new();
    for &ground in grounds {
        for (name, colors) in threats {
            let edge = stands_out(colors[1], keyline, ground);
            if edge < GRAPHICS {
                misses.push(format!("{name} on {ground:?}: {edge:.2}"));
            }
        }
    }
    for (name, colors) in threats {
        let inside = contrast(colors[1], keyline);
        if inside < GRAPHICS {
            misses.push(format!("{name} inside its keyline: {inside:.2}"));
        }
    }
    misses
}

#[cfg(test)]
mod tests;
