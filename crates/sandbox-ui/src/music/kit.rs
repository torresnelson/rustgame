//! Checks over a game's cue sheet of [`Track`](super::Track)s: every cue
//! exists, loops loop and jingles end in silence, seams are continuous,
//! the music sits under the effects, and the samples held at once fit
//! the budget (`plans/claude/collection-kit.md`, section 2.5). Each check
//! returns its misses as a `Vec<String>`, empty when all is well.
//!
//! Phase 0 lands the limits; phase 1 (agent K6) adds the checks and the
//! WAV and mix-table probes.

/// The loudest sample a loop or jingle may reach, leaving the effects
/// headroom over it (Skyfire's `PEAK`).
pub const MUSIC_PEAK: f32 = 0.35;

/// The music's memory budget per action game (decision 3 (a)): 8 MiB of
/// samples held at once, start-up plus the largest render in flight.
/// Skyfire keeps its own 25 MiB.
pub const MUSIC_BUDGET_BYTES: usize = 8 * 1024 * 1024;

/// [`MUSIC_BUDGET_BYTES`] in `f32` samples (2 Mi), the unit of
/// [`Music::held`](super::Music::held).
pub const MUSIC_BUDGET: usize = MUSIC_BUDGET_BYTES / size_of::<f32>();

/// A jingle ends in silence: its last this many seconds stay under
/// [`SILENCE`].
pub const JINGLE_TAIL_SECONDS: f32 = 0.05;

/// The level under which a jingle's tail counts as silent.
pub const SILENCE: f32 = 1e-3;

#[cfg(test)]
mod tests;
