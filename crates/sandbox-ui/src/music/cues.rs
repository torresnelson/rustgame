//! A game's music cues: which loop the game state wants ([`Cue`]: the
//! title, the stage at a danger level, the hurry tempo, or silence),
//! which jingle an event plays ([`Jingle`]), and the calls on
//! [`Music`](super::Music) that make it so, with the music muted by the
//! game's one sound switch and ducked under the effects it names
//! (`plans/claude/collection-kit.md`, section 2.5).
//!
//! Phase 0 lands the cue and jingle names every part refers to; phase 1
//! (agent K6) adds `CueNames`, `Follow`, `apply`, `duck_for` and the
//! `GameMusic` plugin.

/// The loop a game state wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cue {
    /// The title screen's calm loop.
    #[default]
    Title,
    /// The play loop at a danger level (1 is the lowest).
    Stage(u8),
    /// The play loop at its faster tempo: the boss or hurry-up state.
    Hurry,
    /// No loop (paused on a jingle, or the game has none here).
    Silent,
}

/// A one-shot played over (or instead of) the loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jingle {
    /// A game or a life begins (1 to 2 s).
    Start,
    /// A wave, level or stage is cleared (2 to 3 s).
    Clear,
    /// Game over (2 to 3 s, ends in silence before the title returns).
    Over,
    /// A new best score (optional).
    Best,
}

#[cfg(test)]
mod tests;
