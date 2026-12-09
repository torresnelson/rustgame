//! Named synergies (round sixteen, `plans/claude/skyfire-round16.md`, 2.7):
//! pairs of a gun or item and an item that change a rule together.
//!
//! Phase 0 stubs: the names and pairs are fixed; no synergy forms yet.

use crate::{Family, Field, Item};

/// One half of a synergy's pair: the gun family held, or an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Half {
    Gun(Family),
    Item(Item),
}

/// A named pair that changes a rule, not a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Synergy {
    /// RAY + NEEDLE ROUNDS: RAY bolts pierce 2 more.
    Skewer,
    /// HOUND + SEEKER CHIP: darts may home on the boss at any time.
    Pack,
    /// FAN + WING PODS: wing shots fan out.
    Halo,
    /// SHATTER SHELLS + ARC EMITTER: shards arc too.
    ForkStorm,
    /// THERMITE TIPS + ARC EMITTER: arcs set targets burning.
    Wildfire,
    /// REACTIVE PLATING + PHASE SHUNT: the pulse on a hit is twice as
    /// wide.
    Backlash,
}

impl Synergy {
    pub const ALL: [Synergy; 6] = [
        Synergy::Skewer,
        Synergy::Pack,
        Synergy::Halo,
        Synergy::ForkStorm,
        Synergy::Wildfire,
        Synergy::Backlash,
    ];

    /// Its name on the card and banner: at most 10 characters.
    pub fn name(self) -> &'static str {
        match self {
            Synergy::Skewer => "SKEWER",
            Synergy::Pack => "PACK",
            Synergy::Halo => "HALO",
            Synergy::ForkStorm => "FORK STORM",
            Synergy::Wildfire => "WILDFIRE",
            Synergy::Backlash => "BACKLASH",
        }
    }

    /// One line on what it does: at most 20 characters.
    pub fn about(self) -> &'static str {
        match self {
            Synergy::Skewer => "BOLTS PIERCE 2 MORE",
            Synergy::Pack => "DARTS HUNT THE BOSS",
            Synergy::Halo => "WING SHOTS FAN OUT",
            Synergy::ForkStorm => "SHARDS ARC TOO",
            Synergy::Wildfire => "ARCS SET FIRES",
            Synergy::Backlash => "WIDER HIT PULSE",
        }
    }

    /// The two halves that form it.
    pub fn pair(self) -> (Half, Half) {
        use Half::{Gun, Item as It};
        match self {
            Synergy::Skewer => (Gun(Family::Ray), It(Item::NeedleRounds)),
            Synergy::Pack => (Gun(Family::Hound), It(Item::SeekerChip)),
            Synergy::Halo => (Gun(Family::Fan), It(Item::WingPods)),
            Synergy::ForkStorm => (It(Item::ShatterShells), It(Item::ArcEmitter)),
            Synergy::Wildfire => (It(Item::ThermiteTips), It(Item::ArcEmitter)),
            Synergy::Backlash => (It(Item::ReactivePlating), It(Item::PhaseShunt)),
        }
    }
}

/// The synergy taking `offered` would form for a ship with gun `gun`
/// holding `held`, if any, for the pod cards. Phase 0: none.
pub fn forms(gun: Family, held: &[Item], offered: Item) -> Option<Synergy> {
    let _ = (gun, held, offered);
    None
}

impl Field {
    /// The synergies the ship holds now. Phase 0: none.
    pub fn synergies(&self) -> Vec<Synergy> {
        Vec::new()
    }
}
