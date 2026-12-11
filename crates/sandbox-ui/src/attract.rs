//! The attract demo (decision 12 (a)): after [`ATTRACT_IDLE`] steps on
//! the title screen with no input, the game plays itself from a fixed
//! seed with its core's autopilot; any key, tap or click ends the demo
//! and is swallowed, and a demo also ends after [`DEMO_STEPS`] or at its
//! game over. No best is saved during a demo and effects are muted
//! (`plans/claude/collection-kit.md`, section 2.6). Bevy-free.
//!
//! Phase 0 lands the timings; phase 1 (agent K7) adds `Attract` and the
//! overlay.

/// Steps of no input on the title screen before a demo starts (10 s).
pub const ATTRACT_IDLE: u32 = 600;

/// The longest demo in steps (30 s).
pub const DEMO_STEPS: u32 = 1_800;

#[cfg(test)]
mod tests;
