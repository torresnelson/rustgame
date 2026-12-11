//! Measurements and checks on rendered effects
//! (`plans/claude/collection-kit.md`, section 2.4): the share of energy a
//! phone speaker plays ([`phone_share`]) and the share below it
//! ([`sub_share`]), the largest step between samples, silent ends, and
//! [`check_effects`] over a game's whole `sounds()` list, which returns
//! its misses as a `Vec<String>` (empty when all is well), so a game's
//! test is one assert:
//!
//! ```
//! use sfx::{Note, Wave, render};
//! use sfx::measure::{check_effects, check_played};
//!
//! let sounds = vec![
//!     ("blip", render(&[Note::new(Wave::Square { duty: 0.25 }, (880.0, 880.0), 0.05, (0.3, 0.0))])),
//!     ("fanfare", render(&[Note::new(Wave::Triangle, (440.0, 880.0), 1.5, (0.4, 0.0))])),
//! ];
//! let mut misses = check_effects(&sounds, &["fanfare"]);
//! misses.extend(check_played(&sounds, &["blip", "fanfare"]));
//! assert!(misses.is_empty(), "{misses:#?}");
//! ```
//!
//! [`phone_share`], [`sub_share`] and [`largest_step`] are Skyfire's
//! music-test measurements (`games/skyfire/src/music/tests.rs`), moved
//! with the same arithmetic.

use crate::{SAMPLE_RATE, band_rms, db, peak, rms};

/// An effect is audible when its peak reaches this.
pub const AUDIBLE: f32 = 0.02;

/// The quietest peak an effect may have: it must be heard over the
/// music.
pub const PEAK_MIN: f32 = 0.1;

/// The loudest peak an effect may have: louder ones mask the rest.
pub const PEAK_MAX: f32 = 0.45;

/// Energy below this many Hz is lost on a phone speaker (the "deep"
/// share).
pub const SUB_HZ: f32 = 120.0;

/// The band a phone speaker plays well starts here, in Hz (the band
/// `sound_probe.sh` and Skyfire's music tests measure).
pub const PHONE_HZ: f32 = 300.0;

/// The longest effect in seconds unless the game names it as long.
pub const LONG_SECONDS: f32 = 1.0;

/// An effect's first and last samples lie within this of zero, or it
/// clicks as it starts or stops (`sfx::render` fades every note, so its
/// ends are exactly 0; a buffer built by hand may not be).
pub const EDGE: f32 = 0.01;

/// The energy above [`PHONE_HZ`] against the whole, in dB (0 when all
/// of it is in the band a phone plays; minus infinity for silence).
/// Skyfire's `phone_share`.
pub fn phone_share(samples: &[f32]) -> f32 {
    let all = rms(samples);
    if all == 0.0 {
        return f32::NEG_INFINITY;
    }
    db(band_rms(samples, PHONE_HZ) / all)
}

/// The energy below [`SUB_HZ`] against the whole, in dB (0 when all of
/// it is that deep; -26 dB is 5 % of the energy; minus infinity for
/// silence). Skyfire's `sub_share`.
pub fn sub_share(samples: &[f32]) -> f32 {
    let all = rms(samples);
    if all == 0.0 {
        return f32::NEG_INFINITY;
    }
    let deep = (all * all - band_rms(samples, SUB_HZ).powi(2))
        .max(0.0)
        .sqrt();
    db(deep / all)
}

/// The largest step between neighbouring samples (0 for fewer than
/// two): a click shows as a step larger than the sound's own.
pub fn largest_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

/// Whether the last `seconds` of `samples` (all of them, if shorter)
/// stay under `level`: a jingle that ends in silence passes
/// `ends_silent(x, 0.05, 1e-3)`.
pub fn ends_silent(samples: &[f32], seconds: f32, level: f32) -> bool {
    let tail = ((seconds * SAMPLE_RATE as f32).round() as usize).min(samples.len());
    samples[samples.len() - tail..]
        .iter()
        .all(|s| s.abs() < level)
}

/// Whether `samples` can be heard at all: their peak reaches
/// [`AUDIBLE`].
pub fn audible(samples: &[f32]) -> bool {
    peak(samples) >= AUDIBLE
}

/// The misses in a game's effects (`sounds()`, name and samples), one
/// line each, empty when all is well. Every effect must:
/// - have a name of its own (no two alike) and some samples, all finite;
/// - be [`audible`], and peak between [`PEAK_MIN`] and [`PEAK_MAX`];
/// - start and end within [`EDGE`] of zero (no click);
/// - last under [`LONG_SECONDS`] unless `long` names it (a fanfare, a
///   game over); every name in `long` must be one of the effects.
pub fn check_effects(sounds: &[(&str, Vec<f32>)], long: &[&str]) -> Vec<String> {
    let mut misses = Vec::new();
    for (i, (name, samples)) in sounds.iter().enumerate() {
        if sounds[..i].iter().any(|(other, _)| other == name) {
            misses.push(format!("{name}: named twice"));
        }
        let (Some(&first), Some(&last)) = (samples.first(), samples.last()) else {
            misses.push(format!("{name}: no samples"));
            continue;
        };
        if let Some(at) = samples.iter().position(|s| !s.is_finite()) {
            misses.push(format!("{name}: sample {at} is not a number"));
            continue;
        }
        let top = peak(samples);
        if !audible(samples) {
            misses.push(format!("{name}: silent (peak {top:.4}, under {AUDIBLE})"));
        } else if top < PEAK_MIN {
            misses.push(format!(
                "{name}: too quiet (peak {top:.3}, under {PEAK_MIN})"
            ));
        }
        if top > PEAK_MAX {
            let clips = if top > 1.0 { ", clips" } else { "" };
            misses.push(format!(
                "{name}: too loud (peak {top:.3}, over {PEAK_MAX}{clips})"
            ));
        }
        if first.abs() > EDGE {
            misses.push(format!(
                "{name}: clicks as it starts (first sample {first:.3})"
            ));
        }
        if last.abs() > EDGE {
            misses.push(format!(
                "{name}: clicks as it stops (last sample {last:.3})"
            ));
        }
        let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
        if seconds >= LONG_SECONDS && !long.contains(name) {
            misses.push(format!(
                "{name}: lasts {seconds:.2} s, {LONG_SECONDS} s or more without being named long"
            ));
        }
    }
    for name in long {
        if !sounds.iter().any(|(n, _)| n == name) {
            misses.push(format!("{name}: named long but not an effect"));
        }
    }
    misses
}

/// The names a game plays (its core's events mapped to names, plus its
/// own UI sounds) that are missing from its `sounds()` list, one line
/// each.
pub fn check_played(sounds: &[(&str, Vec<f32>)], played: &[&str]) -> Vec<String> {
    played
        .iter()
        .filter(|name| !sounds.iter().any(|(n, _)| n == *name))
        .map(|name| format!("{name}: played but not in sounds()"))
        .collect()
}

#[cfg(test)]
mod tests;
