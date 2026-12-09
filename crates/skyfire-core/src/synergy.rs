//! Named synergies (round sixteen, `plans/claude/skyfire-round16.md`, 2.7):
//! pairs of a gun or item and an item that change a rule together.
//!
//! A synergy holds while both halves are held (it is derived from the
//! gun and the items, never saved); when one forms the field sounds
//! [`crate::Sound::Synergy`] and queues it for the game's banner
//! ([`Field::take_synergies`]).
//!
//! **Changed** from the plan's FORK STORM rule, "shards arc too": shards
//! already carry their shot's behaviours, the arc included, so it would
//! change nothing. FORK STORM's arc forks instead: a hit jumps to the two
//! nearest other enemies.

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
    /// SHATTER SHELLS + ARC EMITTER: an arc forks to two enemies.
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
            Synergy::ForkStorm => "ARCS FORK IN TWO",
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

/// RAY bolts pierce this many more enemies with SKEWER.
pub const SKEWER_PIERCE: u32 = 2;
/// Wing shots fan out this far either side (radians) with HALO.
pub const HALO_ANGLE: f32 = 0.2;
/// A plating pulse reaches this many times as far with BACKLASH.
pub const BACKLASH_REACH: f32 = 2.0;

impl Half {
    /// Whether a ship with gun `gun` holding `held` has this half.
    pub fn held(self, gun: Family, held: &[Item]) -> bool {
        match self {
            Half::Gun(family) => family == gun,
            Half::Item(item) => held.contains(&item),
        }
    }
}

impl Synergy {
    /// Whether a ship with gun `gun` holding `held` has both halves.
    pub fn formed(self, gun: Family, held: &[Item]) -> bool {
        let (a, b) = self.pair();
        a.held(gun, held) && b.held(gun, held)
    }
}

/// The synergies a ship with gun `gun` holding `held` has, in
/// [`Synergy::ALL`]'s order.
pub fn held(gun: Family, held: &[Item]) -> Vec<Synergy> {
    Synergy::ALL
        .into_iter()
        .filter(|s| s.formed(gun, held))
        .collect()
}

/// The synergy taking `offered` would form for a ship with gun `gun`
/// holding `held`, if any (the first in [`Synergy::ALL`]'s order when it
/// would form two), for the pod cards: `SYNERGY: SKEWER`. One already
/// formed forms nothing new.
pub fn forms(gun: Family, held: &[Item], offered: Item) -> Option<Synergy> {
    let mut with: Vec<Item> = held.to_vec();
    with.push(offered);
    Synergy::ALL
        .into_iter()
        .find(|s| !s.formed(gun, held) && s.formed(gun, &with))
}

impl Field {
    /// The synergies the ship holds now, oldest first: each formed when
    /// its later half came (an item by its place in the items, the gun
    /// when it was last swapped in, after the items held then). They
    /// come from the gun and the items, so a save keeps only
    /// `RunSave::gun_at` for the order.
    pub fn synergies(&self) -> Vec<Synergy> {
        let came = |half: Half| match half {
            Half::Gun(_) => 2 * self.gun_at + 1,
            Half::Item(item) => 2 * (self.items.iter().position(|&i| i == item).unwrap_or(0) + 1),
        };
        let mut held = held(self.ship.family, &self.items);
        held.sort_by_key(|s| {
            let (a, b) = s.pair();
            came(a).max(came(b))
        });
        held
    }

    /// Whether the ship holds `synergy` now.
    pub fn has(&self, synergy: Synergy) -> bool {
        synergy.formed(self.ship.family, &self.items)
    }
}
