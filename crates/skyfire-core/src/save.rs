//! The gate save (round sixteen, `plans/claude/skyfire-round16.md`, 2.5 and
//! section 3): a run written at each gate and on DIVE, as one line
//! of text, so a closed tab can resume it.
//!
//! Phase 0 stubs: the names and types are fixed; nothing is saved yet
//! and no text parses, so no run is offered for resuming.

use crate::fracture::Fractures;
use crate::help::Assist;
use crate::{Family, Field, Item, Pace};

/// The save format's version: a save of another one is dropped.
pub const RUN_SAVE_VERSION: u32 = 1;

/// A run at a gate (or just past it, in flight to the next zone), as
/// the game keeps it: `key=value;` pairs, the version first
/// ([`RunSave::to_text`], [`RunSave::parse`]). The zone is rebuilt from
/// the seed; the game adds the splits.
#[derive(Clone, Debug, PartialEq)]
pub struct RunSave {
    pub seed: u64,
    /// `Full` (NORMAL) or `Cadet`.
    pub pace: Pace,
    pub heat: u32,
    /// A DAILY run, a SEEDED run.
    pub daily: bool,
    pub seeded: bool,
    /// The gate reached, and whether the ship has dived on from it (the
    /// boon and any fracture taken).
    pub gate: u32,
    pub flight: bool,
    pub score: u32,
    pub lives: u32,
    pub bombs: u32,
    pub shield: bool,
    /// Ships the score has given, and the score of the next.
    pub earned: u32,
    pub next: u32,
    /// The gun and its level, the active and its charge, the items
    /// held (oldest first) and the scrap.
    pub gun: Family,
    pub level: u32,
    pub active: Option<Item>,
    pub charge: u32,
    pub items: Vec<Item>,
    pub scrap: u32,
    /// The fractures held, and the fractured dives that raised the
    /// depth.
    pub fractures: Fractures,
    pub dives: u32,
    /// The pilot's help level as the run launched, and its assist.
    pub help: u32,
    pub assist: Assist,
}

impl RunSave {
    /// The save as one line of `key=value;` pairs, the version first.
    /// Phase 0: the version alone.
    pub fn to_text(&self) -> String {
        format!("v={RUN_SAVE_VERSION};")
    }

    /// A save read back, or `None` for a bad line or another version
    /// (unknown keys are ignored). Phase 0: always `None`.
    pub fn parse(text: &str) -> Option<RunSave> {
        let _ = text;
        None
    }
}

impl Field {
    /// The run as it waits at a gate (not banked), to save. Phase 0:
    /// `None`.
    pub fn gate_save(&self) -> Option<RunSave> {
        None
    }

    /// The run just after DIVE, in flight to the next zone, to save.
    /// Phase 0: `None`.
    pub fn flight_save(&self) -> Option<RunSave> {
        None
    }

    /// The run `save` holds, ready to fly, with the cost of an
    /// in-flight resume applied. Phase 0: a fresh run from its seed.
    pub fn resume(save: &RunSave) -> Field {
        Field::new(save.seed)
    }
}
