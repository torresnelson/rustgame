//! Juice the game crate owns and steps once a fixed step: hit-stop,
//! screen shake, a gate that keeps screen flashes under three a second,
//! rising pop-up text and sparks (`plans/claude/collection-kit.md`,
//! section 2.3). Bevy-free and drawing-side only: the core never learns
//! of it. Every effect reads the player's [`Motion`] setting, so a game
//! gets reduced motion for free.
//!
//! Phase 0 lands the limits and [`Motion`]; phase 1 adds `HitStop`,
//! `Shake`, `FlashGate`, `Popups` and `Sparks` (agent K3) and the
//! reduced-motion switch's behaviour (agent K7, in [`motion`]).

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

#[cfg(test)]
mod tests;
