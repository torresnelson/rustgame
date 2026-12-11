//! Preview sheets of a game's [`Art`](super::registry::Art): each entry's
//! frames at 1x, at 4x and keyed on every ground tone the game names, and
//! frame strips of one area over several steps
//! (`plans/claude/collection-kit.md`, section 2.1). A sheet is a
//! [`Canvas`](crate::Canvas), saved with its colour-blind copies through
//! [`shots`](super::shots).
//!
//! Empty until phase 1 (agent K2) fills it in.

#[cfg(test)]
mod tests;
