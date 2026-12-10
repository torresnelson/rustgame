//! The SURGE (round seventeen, `plans/claude/skyfire-round17.md`, 2.4):
//! from zone [`SURGE_ZONE`], a fight leg brings a window of
//! [`SURGE_STEPS`] in which every wave flies [`SURGE_EXTRA`] more
//! fliers, every elite shot down sheds a ring of [`SURGE_RING`]
//! bullets, and each kill adds [`SURGE_POINTS`] to a pot paid when the
//! window closes, lost with a ship. It starts [`SURGE_START`] into the
//! leg's combat, after a warning of [`SURGE_WARN`] steps; which legs of
//! a zone have one is [`surge_legs`] (teach, test, twist).
//!
//! Phase 0: the names only. No surge comes yet ([`Field::surge`] is
//! always `None`), so play is round sixteen's.

use crate::Field;

/// The first zone with surges: the calm starts here.
pub const SURGE_ZONE: u32 = 4;
/// Steps of the leg's combat before a surge starts (10 s) ...
pub const SURGE_START: u32 = 600;
/// ... the warning before it (the hazard band, the banner, the siren) ...
pub const SURGE_WARN: u32 = 45;
/// ... and how long it lasts (15 s). Not re-exported: the crate
/// root's [`crate::SURGE_STEPS`] is the in-sector danger ramp's.
pub const SURGE_STEPS: u32 = 900;
/// Fliers added to every wave in a surge.
pub const SURGE_EXTRA: u32 = 3;
/// Bullets in the ring an elite shot down in a surge sheds.
pub const SURGE_RING: u32 = 8;
/// What each kill in a surge adds to its pot, before the depth
/// multiplier.
pub const SURGE_POINTS: u64 = 50;

/// A surge under way, for the game to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Surge {
    /// Steps of its warning left (0 once it runs).
    pub warn: u32,
    /// Steps of the window left.
    pub left: u32,
    /// Its pot so far, and the kills that filled it.
    pub pot: u64,
    pub kills: u32,
}

/// A surge that ended, drained by [`Field::take_surge_ends`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurgeEnd {
    /// What its pot paid (0 when lost).
    pub pot: u64,
    /// A ship was lost inside the window: the pot is gone.
    pub lost: bool,
}

/// Which of zone `zone`'s fight legs (A, B, C) bring a surge: none
/// before [`SURGE_ZONE`]; there leg B alone (teach), the next zone legs
/// A and C (test), every fight leg from the one after (twist).
pub fn surge_legs(zone: u32) -> [bool; 3] {
    match zone {
        z if z < SURGE_ZONE => [false; 3],
        z if z == SURGE_ZONE => [false, true, false],
        z if z == SURGE_ZONE + 1 => [true, false, true],
        _ => [true; 3],
    }
}

impl Field {
    /// The surge under way (its warning included), if any. Phase 0:
    /// always `None`.
    pub fn surge(&self) -> Option<Surge> {
        None
    }

    /// The surges ended since the last call, for the game's pot pop.
    /// Phase 0: always empty.
    pub fn take_surge_ends(&mut self) -> Vec<SurgeEnd> {
        Vec::new()
    }
}
