//! Fractures (round sixteen, `plans/claude/skyfire-round16.md`, 2.1): run-wide
//! rules the pilot takes at a gate to DIVE, each paying a bigger
//! score multiplier.
//!
//! From gate [`FRACTURE_GATE`] (the one before OUTER DARK since round
//! seventeen) on, DIVE means taking one of the gate's
//! [`FRACTURE_CARDS`] cards (decision 2: no clean dive; BANK is the way
//! out). Each rank taken multiplies every point by
//! [`FRACTURE_MUL`], compounding, on top of the depth's quarter a zone
//! (decision 3). Once every fracture is at its top rank, DIVE needs no
//! card and still raises the depth. Heat `n` starts a run with `n`
//! fractures at rank I ([`heat_fractures`]), never THIN HULL.

use crate::zone::depth_quarters;
use crate::{Field, Leg, MIDDLE, Node, Sound};
use fastrand::Rng;

/// From this gate on, DIVE takes a fracture card. Round seventeen moved
/// it from 4 to 3, so zone 4 is the first fractured zone: the busier
/// middle's lever the bots feel (`plans/claude/skyfire-round17.md`, 2.4).
pub const FRACTURE_GATE: u32 = 3;
/// Salts the run's seed for the gates' fracture cards.
pub const FRACTURE_SALT: u64 = 0xF4AC_7E2E_5EED_0016;
/// Salts the run's seed for the heat's fractures.
pub const HEAT_FRACTURE_SALT: u64 = 0x4EA7_F4AC_5EED_0016;
/// A fracture's [`Fracture::about`] line is at most this long.
pub const ABOUT_MAX: usize = 13;
/// Fracture cards a gate offers (one when only one is left).
pub const FRACTURE_CARDS: usize = 2;
/// Each fracture rank multiplies the score by this (numerator,
/// denominator), compounding: x1.5, x2.25, x3.375, ... (about x58 at all
/// ten ranks). Measured against +0.25 a rank: additive pay let a clean
/// diver outscore the risk 1.5 to 1; this pays the risk 6.4 to 1.
pub const FRACTURE_MUL: (u64, u64) = (3, 2);
/// CROWDED: enemies added to every column, sweep and vee arm a rank, on
/// top of the danger's and `late_extra`'s. (The plan's range, 2 to 4:
/// at 2, with HEAVY SKY 0.9 and a ring of 6, 34 greedy runs of 200 went
/// past zone 10 and one flew the hour, over G1; the top of each range
/// gave 20, 7 past zone 14 and none at the cap.)
pub const CROWDED_EXTRA: u32 = 4;
/// HEAVY SKY: the ship's key and drag speed shrink by this a rank
/// (2.5 -> 2.13 -> 1.81 px a step, then the floor) ...
pub const HEAVY_SPEED_MUL: f32 = 0.85;
/// ... never under this (0.7 of `SHIP_SPEED`), after the items' clamp ...
pub const HEAVY_SPEED_MIN: f32 = 1.75;
/// ... and the ship holds this many bombs more a rank (one given as it
/// is taken).
pub const HEAVY_BOMBS: u32 = 1;
/// SECOND WIND: an elite shot down at least `SAFE_FIRE_DISTANCE` from
/// the ship fires a ring of this many bullets at rank I ...
pub const WIND_RING: u32 = 10;
/// ... and this many more each further rank (12, 14) ...
pub const WIND_RING_STEP: u32 = 2;
/// ... at this share of the leg's bullet speed.
pub const WIND_SPEED: f32 = 0.8;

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

    /// One line on what holding it at rank `rank` does (1 to its top;
    /// others read as the nearest): at most [`ABOUT_MAX`] characters, so
    /// the gate's cards keep scale 2 text.
    pub fn about(self, rank: u8) -> &'static str {
        let i = usize::from(rank.clamp(1, 3) - 1);
        match self {
            Fracture::Crowded => ["+4 PER WAVE", "+8 PER WAVE", "+12 PER WAVE"][i],
            Fracture::HeavySky => ["SPEED X0.85", "SPEED X0.72", "SPEED X0.7"][i],
            Fracture::SecondWind => ["ELITE RING 10", "ELITE RING 12", "ELITE RING 14"][i],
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
    /// seed and the gate alone: none before [`FRACTURE_GATE`], else
    /// [`FRACTURE_CARDS`] of the fractures not at their top rank (fewer
    /// when fewer are left).
    pub fn offer(seed: u64, gate: u32, held: &Fractures) -> Vec<Fracture> {
        if gate < FRACTURE_GATE {
            return Vec::new();
        }
        let mut rng = Rng::with_seed(
            seed ^ FRACTURE_SALT ^ u64::from(gate).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let mut pool: Vec<Fracture> = Fracture::ALL
            .into_iter()
            .filter(|&f| held.rank(f) < f.max_rank())
            .collect();
        rng.shuffle(&mut pool);
        pool.truncate(FRACTURE_CARDS);
        pool
    }
}

/// The fractures heat `heat` starts a run with, drawn from the seed:
/// `heat` of CROWDED, HEAVY SKY and SECOND WIND at rank I (never THIN
/// HULL; heat is fractures now, `HEAT_STEP` is 0).
pub fn heat_fractures(seed: u64, heat: u32) -> Fractures {
    let mut rng = Rng::with_seed(seed ^ HEAT_FRACTURE_SALT);
    let mut pool = [Fracture::Crowded, Fracture::HeavySky, Fracture::SecondWind];
    rng.shuffle(&mut pool);
    let mut held = Fractures::default();
    for &fracture in pool.iter().take(heat as usize) {
        held.take(fracture);
    }
    held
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

    /// These fractures with `fracture` at `rank` (at most its top rank):
    /// for tests and tools; a run deals them through the gates.
    pub fn with(mut self, fracture: Fracture, rank: u8) -> Self {
        self.ranks[fracture.index()] = rank.min(fracture.max_rank());
        self
    }

    /// Raise `fracture` one rank; false at its top rank.
    pub fn take(&mut self, fracture: Fracture) -> bool {
        let rank = &mut self.ranks[fracture.index()];
        if *rank >= fracture.max_rank() {
            return false;
        }
        *rank += 1;
        true
    }

    /// Every fracture is at its top rank: no card is left to offer.
    pub fn maxed(&self) -> bool {
        Fracture::ALL.iter().all(|&f| self.rank(f) >= f.max_rank())
    }
}

/// The score multiplier at depth `quarters` (4 is x1.0) with `taken`
/// fracture ranks, in thousandths: `250 x quarters x 1.5^taken`, rounded
/// down, at most `u32::MAX`.
pub fn multiplier_milli(quarters: u32, taken: u32) -> u32 {
    let (num, den) = FRACTURE_MUL;
    let taken = taken.min(32);
    let milli =
        250 * u128::from(quarters) * u128::from(num).pow(taken) / u128::from(den).pow(taken);
    milli.min(u128::from(u32::MAX)) as u32
}

/// A multiplier in thousandths as shown: `X1`, `X1.25`, `X3.37` (two
/// decimals at most, rounded down), and whole from x10: `X17`. With no
/// fracture it reads as [`crate::zone::depth_label`].
pub fn multiplier_label(milli: u32) -> String {
    if milli >= 10_000 {
        return format!("X{}", milli / 1000);
    }
    let hundredths = milli / 10;
    let (whole, part) = (hundredths / 100, hundredths % 100);
    match part {
        0 => format!("X{whole}"),
        p if p % 10 == 0 => format!("X{whole}.{}", p / 10),
        p => format!("X{whole}.{p:02}"),
    }
}

impl Field {
    /// The fracture cards the gate the ship waits at offers (empty
    /// before [`FRACTURE_GATE`], away from a gate, once banked and at a
    /// gate that banks itself).
    pub fn fracture_cards(&self) -> Vec<Fracture> {
        match &self.gate {
            Some(gate)
                if self.leg == Leg::Gate
                    && self.banked.is_none()
                    && self.bank_at != Some(gate.number) =>
            {
                Fracture::offer(self.seed, gate.number, &self.fractures)
            }
            _ => Vec::new(),
        }
    }

    /// Whether DIVE may be taken with no card: before [`FRACTURE_GATE`],
    /// or with every fracture at its top rank (decision 2: from gate 3 a
    /// dive takes a card).
    pub fn dive_clean_open(&self) -> bool {
        #[cfg(test)]
        if self.clean_dive {
            return true;
        }
        self.fracture_cards().is_empty()
    }

    /// DIVE with fracture card `card` of [`Field::fracture_cards`], or
    /// `None` for a clean dive where [`Field::dive_clean_open`] allows
    /// one. Only at a gate, once its boon is taken. A card takes its
    /// fracture a rank ([`Sound::Fracture`]) and the depth rises a
    /// quarter, as every dive before the gate did.
    pub fn dive_with(&mut self, card: Option<usize>) -> bool {
        let cards = self.fracture_cards();
        match card {
            None if cards.is_empty() => self.dive(),
            None => {
                // Only a probe's counterfactual (`clean_dive`) gets here:
                // a dive past offered cards, with no rise.
                if !self.dive_clean_open() || !self.dive_now() {
                    return false;
                }
                self.flat_dives += 1;
                true
            }
            Some(index) => {
                let Some(&fracture) = cards.get(index) else {
                    return false;
                };
                if !self.dive_now() {
                    return false;
                }
                let from = self.sounds.len();
                self.take_fracture(fracture);
                self.dive_card = Some(fracture);
                self.sound(Sound::Fracture, from);
                true
            }
        }
    }

    /// DIVE with no card: open only where [`Field::dive_clean_open`]
    /// says so (before [`FRACTURE_GATE`], or every fracture maxed).
    pub fn dive(&mut self) -> bool {
        if !self.fracture_cards().is_empty() {
            return false;
        }
        self.dive_now()
    }

    /// Dive now, if the gate's boon is taken: the jump to the next zone.
    fn dive_now(&mut self) -> bool {
        let open = self.gate.as_ref().is_some_and(crate::zone::Gate::open);
        if self.leg != Leg::Gate || !open || self.banked.is_some() {
            return false;
        }
        let from = self.sounds.len();
        self.dive_card = None;
        self.next_node = Some(Node::Normal);
        self.next_lane = Some(MIDDLE);
        self.leg = Leg::Clear(crate::CLEAR_STEPS);
        self.sound(Sound::Dive, from);
        true
    }

    /// Take `fracture` a rank (no card or gate needed: the heat's, and
    /// tests'), with what it does at once: HEAVY SKY's bomb, THIN HULL's
    /// shield gone, the ship's stats again.
    pub fn take_fracture(&mut self, fracture: Fracture) -> bool {
        if !self.fractures.take(fracture) {
            return false;
        }
        self.restat();
        if fracture == Fracture::HeavySky {
            self.bombs = (self.bombs + HEAVY_BOMBS).min(self.stats.bombs_max);
        }
        true
    }

    /// The run holds THIN HULL: no shield of any kind.
    pub fn thin_hull(&self) -> bool {
        self.fractures.rank(Fracture::ThinHull) > 0
    }

    /// Enemies CROWDED adds to every column, sweep and vee arm.
    pub fn crowded_extra(&self) -> u32 {
        CROWDED_EXTRA * u32::from(self.fractures.rank(Fracture::Crowded))
    }

    /// Bullets in SECOND WIND's ring (0 without it).
    pub fn wind_ring(&self) -> u32 {
        match self.fractures.rank(Fracture::SecondWind) {
            0 => 0,
            rank => WIND_RING + WIND_RING_STEP * (u32::from(rank) - 1),
        }
    }

    /// The score multiplier now, in thousandths: the depth's quarters
    /// times 1.5 a fracture rank ([`multiplier_milli`]).
    pub fn multiplier_milli(&self) -> u32 {
        multiplier_milli(self.depth_quarters(), self.fractures.taken())
    }

    /// The multiplier as shown: `X2.75`, `X17`.
    pub fn multiplier_label(&self) -> String {
        multiplier_label(self.multiplier_milli())
    }

    /// The multiplier the next zone would bring, with a fracture taken
    /// (`fractured`) or not, for the DIVE card. Every dive the gate
    /// allows raises the depth a quarter.
    pub fn dive_label(&self, fractured: bool) -> String {
        let quarters = self.depth_quarters() + crate::zone::DEPTH_STEP_QUARTERS;
        let taken = self.fractures.taken() + u32::from(fractured && !self.fractures.maxed());
        multiplier_label(multiplier_milli(quarters, taken))
    }
}

/// The depth quarters of zone `zone` after `flat` dives that did not
/// raise it.
pub(crate) fn quarters_after(zone: u32, flat: u32) -> u32 {
    depth_quarters(zone).saturating_sub(flat * crate::zone::DEPTH_STEP_QUARTERS)
}
