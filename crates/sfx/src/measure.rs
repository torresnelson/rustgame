//! Measurements and checks on rendered effects
//! (`plans/claude/collection-kit.md`, section 2.4): the share of energy a
//! phone speaker plays and the share below it, the largest step between
//! samples, silent ends, and `check_effects` over a game's whole
//! `sounds()` list, which returns its misses as a `Vec<String>`.
//!
//! Phase 0 lands the limits; phase 1 (agent K5) adds the measurements
//! and the check.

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

#[cfg(test)]
mod tests;
