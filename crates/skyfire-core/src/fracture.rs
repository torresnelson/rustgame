//! Fractures (round sixteen, `plans/claude/skyfire-round16.md`, 2.1): run-wide
//! rules the pilot takes at a gate to DIVE, each paying a bigger
//! score multiplier.
//!
//! Phase 0 stubs: the names and types are fixed, no gate offers a
//! card yet, and every DIVE plays as today.

use crate::zone::{depth_label, depth_quarters};
use crate::{Field, Leg};

/// From this gate (OUTER DARK) on, DIVE takes a fracture card.
pub const FRACTURE_GATE: u32 = 4;
/// Salts the run's seed for the gates' fracture cards.
pub const FRACTURE_SALT: u64 = 0xF4AC_7E2E_5EED_0016;
/// Fracture cards a gate offers (one when only one is left).
pub const FRACTURE_CARDS: usize = 2;

/// A run-wide rule taken at a gate, ranked I to its [`Fracture::max_rank`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fracture {
    /// More enemies on every column, sweep and vee arm.
    Crowded,
    /// A slower ship, and a bomb more held.
    HeavySky,
    /// An elite shot down far from the ship fires a ring.
    SecondWind,
    /// No shields at all.
    ThinHull,
}

impl Fracture {
    pub const ALL: [Fracture; 4] = [
        Fracture::Crowded,
        Fracture::HeavySky,
        Fracture::SecondWind,
        Fracture::ThinHull,
    ];

    /// Its name on the card: at most 11 characters.
    pub fn name(self) -> &'static str {
        match self {
            Fracture::Crowded => "CROWDED",
            Fracture::HeavySky => "HEAVY SKY",
            Fracture::SecondWind => "SECOND WIND",
            Fracture::ThinHull => "THIN HULL",
        }
    }

    /// One line on what rank `rank` does: at most 20 characters.
    pub fn about(self, rank: u8) -> &'static str {
        let _ = rank;
        match self {
            Fracture::Crowded => "MORE FOES A WAVE",
            Fracture::HeavySky => "A SLOWER SHIP",
            Fracture::SecondWind => "ELITES BURST",
            Fracture::ThinHull => "NO SHIELDS",
        }
    }

    /// Its top rank: III, or I for THIN HULL.
    pub fn max_rank(self) -> u8 {
        match self {
            Fracture::ThinHull => 1,
            _ => 3,
        }
    }

    /// Its place in [`Fracture::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// The cards gate `gate` offers a run holding `held`, drawn from the
    /// seed and the gate alone. Phase 0: none.
    pub fn offer(seed: u64, gate: u32, held: &Fractures) -> Vec<Fracture> {
        let _ = (seed, gate, held);
        Vec::new()
    }
}

/// The fractures a run holds: each one's rank (0 for none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Fractures {
    ranks: [u8; 4],
}

impl Fractures {
    /// `fracture`'s rank: 0 (not taken) to its top rank.
    pub fn rank(&self, fracture: Fracture) -> u8 {
        self.ranks[fracture.index()]
    }

    /// Ranks taken in all.
    pub fn taken(&self) -> u32 {
        self.ranks.iter().map(|&r| u32::from(r)).sum()
    }
}

impl Field {
    /// The fracture cards the gate the ship waits at offers (empty
    /// before [`FRACTURE_GATE`] and away from a gate). Phase 0: none.
    pub fn fracture_cards(&self) -> Vec<Fracture> {
        match &self.gate {
            Some(gate) if self.leg == Leg::Gate => {
                Fracture::offer(self.seed, gate.number, &self.fractures)
            }
            _ => Vec::new(),
        }
    }

    /// Whether DIVE may be taken with no card (before [`FRACTURE_GATE`],
    /// or with no card on offer).
    pub fn dive_clean_open(&self) -> bool {
        self.fracture_cards().is_empty()
    }

    /// DIVE with fracture card `card` of [`Field::fracture_cards`], or
    /// `None` for a clean dive where [`Field::dive_clean_open`] allows
    /// one. Phase 0: a clean dive is [`Field::dive`]; no card exists.
    pub fn dive_with(&mut self, card: Option<usize>) -> bool {
        match card {
            None => self.dive_clean_open() && self.dive(),
            Some(_) => false,
        }
    }

    /// The score multiplier now, in thousandths: the depth's quarters
    /// (times 1.5 a fracture rank from phase 1).
    pub fn multiplier_milli(&self) -> u32 {
        250 * depth_quarters(self.zone())
    }

    /// The multiplier as shown: `X2.75`.
    pub fn multiplier_label(&self) -> String {
        depth_label(self.zone())
    }

    /// The multiplier the next zone would bring, with a fracture taken
    /// (`fractured`) or not, for the DIVE card.
    pub fn dive_label(&self, fractured: bool) -> String {
        let _ = fractured;
        depth_label(self.zone() + 1)
    }
}
