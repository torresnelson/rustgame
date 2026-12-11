//! The reduced-motion switch (decision 12 (a)): a setting the player
//! turns on in each game's pause box, saved with `storage`. When on,
//! shake gives no offset, the screen flash goes to a 2 px border instead
//! of the whole field, and pop-ups do not rise. Every effect in
//! [`juice`](super) reads it.
//!
//! Phase 0 lands the type; phase 1 (agent K7) adds its saving and the
//! tests that every effect honours it.

/// Whether the player asked for reduced motion. Off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Motion {
    pub reduced: bool,
}

#[cfg(test)]
mod tests;
