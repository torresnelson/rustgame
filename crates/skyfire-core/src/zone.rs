//! Zones, gates and rungs: the run's endless shape (round fifteen,
//! `plans/claude/skyfire-endless-design.md`). A run is zone after zone of
//! [`ZONE_LEGS`](crate::route::ZONE_LEGS) legs; the danger climbs two
//! levels a zone and plateaus at the top from zone 6 ([`zone_danger`]).
//! After each zone's boss the ship reaches a [`Gate`]: the pilot takes
//! one [`Boon`], then BANKs (the run ends as a clear, with the
//! [`bank_bonus`]) or DIVEs (the next zone, every point worth a quarter
//! more: [`depth_quarters`]). Every second gate is a [`Rung`], where the
//! bank bonus doubles.

use crate::{DANGER_MAX, HP_UNIT, MAX_LIVES};
use fastrand::Rng;

/// Each zone's base danger climbs this much ...
pub const ZONE_DANGER_STEP: u32 = 2;
/// ... over these by leg (A, B, C, D) ...
pub const LEG_DANGER: [u32; 4] = [0, 1, 1, 2];
/// ... up to the top of the table ([`DANGER_MAX`]): zone 5's leg D
/// reaches it and zone 6 on stays there (the plateau).
pub const PLATEAU_ZONE: u32 = 6;

/// The base danger of `leg` (1 is A) of `zone`, before a hard node or a
/// nest and the heat: zone 1 0, 1, 1, 2; zone 2 2, 3, 3, 4; ...; the top
/// from zone 6.
pub fn zone_danger(zone: u32, leg: u32) -> u32 {
    let leg = LEG_DANGER[(leg.clamp(1, 4) - 1) as usize];
    (ZONE_DANGER_STEP * zone.saturating_sub(1) + leg).min(DANGER_MAX)
}

/// A zone boss's hit points (whole hits) at zone 1, and the hits each
/// zone adds up to [`PLATEAU_ZONE`] (flat after).
pub const ZONE_BOSS_HP: u32 = 150;
pub const ZONE_BOSS_HP_STEP: u32 = 60;

/// Zone `zone`'s boss's hit points, in tenths (`HP_UNIT`): 150 hits,
/// 60 more a zone, 450 from zone 6.
pub fn zone_boss_hp(zone: u32) -> u32 {
    let zones = zone.clamp(1, PLATEAU_ZONE) - 1;
    (ZONE_BOSS_HP + ZONE_BOSS_HP_STEP * zones) * HP_UNIT
}

/// Leg D's waves take this many steps (30 s) before the zone boss.
/// (Round sixteen, phase 6: 1 200 -> 1 800, so a zone lasts about three
/// minutes (G9); 2 100 and 2 400 made zone 1 a wall for G3.)
pub const BOSS_LEG_STEPS: u32 = 1800;

/// Every point scored is worth a quarter more each zone: x1.0 in zone 1,
/// x1.25 in zone 2, with no cap ([`depth_quarters`]).
pub const DEPTH_STEP_QUARTERS: u32 = 1;

/// Zone `zone`'s depth multiplier, in quarters (4 is x1.0).
pub fn depth_quarters(zone: u32) -> u32 {
    4 + DEPTH_STEP_QUARTERS * zone.saturating_sub(1)
}

/// The multiplier as shown: `X1`, `X1.25`, `X1.5`, `X1.75`, `X2`.
pub fn depth_label(zone: u32) -> String {
    let q = depth_quarters(zone);
    match q % 4 {
        0 => format!("X{}", q / 4),
        1 => format!("X{}.25", q / 4),
        2 => format!("X{}.5", q / 4),
        _ => format!("X{}.75", q / 4),
    }
}

/// The bank bonus: this much times the gate's number times (ships + 1),
/// doubled at a rung ([`bank_bonus`]), times the multiplier. Round
/// sixteen, phase 6: 5 000 -> 30 000, so banking at a rung with one ship
/// left is worth about what diving on is (G11; at 5 000 the bonus was
/// a tenth of a banked score).
pub const BANK_POINTS: u64 = 30_000;
pub const RUNG_BANK_MUL: u32 = 2;

/// What banking at gate `gate` with `ships` ships in stock pays:
/// `BANK_POINTS x gate x (ships + 1)`, doubled at a rung. FIRST LIGHT
/// with 2 ships: 30 000 x 2 x 3 x 2 = 360 000.
pub fn bank_bonus(gate: u32, ships: u32) -> u64 {
    let mul = if Rung::at(gate).is_some() {
        RUNG_BANK_MUL
    } else {
        1
    };
    BANK_POINTS
        .saturating_mul(u64::from(gate))
        .saturating_mul(u64::from(ships) + 1)
        .saturating_mul(u64::from(mul))
}

/// A named gate where banking is worth most: every [`RUNG_EVERY`]th.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rung {
    /// Gate 2: the first clear (the lap 1 win before round fifteen).
    FirstLight,
    /// Gate 4.
    OuterDark,
    /// Gate 6.
    Seam,
    /// Gate 8 and on, every second: STORM 1, STORM 2, ...
    Storm(u32),
}

/// A rung every this many gates.
pub const RUNG_EVERY: u32 = 2;
/// The gate of the first rung.
pub const FIRST_LIGHT: u32 = 2;

impl Rung {
    /// The rung at gate `gate`, if it is one.
    pub fn at(gate: u32) -> Option<Rung> {
        if gate == 0 || !gate.is_multiple_of(RUNG_EVERY) {
            return None;
        }
        Some(match gate / RUNG_EVERY {
            1 => Rung::FirstLight,
            2 => Rung::OuterDark,
            3 => Rung::Seam,
            n => Rung::Storm(n - 3),
        })
    }

    /// The next rung at or after gate `gate`, and its gate.
    pub fn next_from(gate: u32) -> (u32, Rung) {
        let gate = gate.max(1).next_multiple_of(RUNG_EVERY);
        (gate, Rung::at(gate).unwrap_or(Rung::FirstLight))
    }

    /// Its gate.
    pub fn gate(self) -> u32 {
        RUNG_EVERY
            * match self {
                Rung::FirstLight => 1,
                Rung::OuterDark => 2,
                Rung::Seam => 3,
                Rung::Storm(n) => n + 3,
            }
    }

    /// Its name, upper case (a STORM's number apart: [`Rung::label`]).
    pub fn name(self) -> &'static str {
        match self {
            Rung::FirstLight => "FIRST LIGHT",
            Rung::OuterDark => "OUTER DARK",
            Rung::Seam => "THE SEAM",
            Rung::Storm(_) => "STORM",
        }
    }

    /// Its name as shown: `FIRST LIGHT`, ..., `STORM 2`.
    pub fn label(self) -> String {
        match self {
            Rung::Storm(n) => format!("STORM {n}"),
            rung => rung.name().to_string(),
        }
    }
}

/// A gate's gift, one taken before BANK or DIVE.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Boon {
    /// The shield on (a curse that forbids shields still does).
    ShieldRefit,
    /// [`BOON_BOMBS`] more bombs, up to the ship's most.
    Bombs,
    /// The next shop has [`RESTOCK_SHELVES`] item shelves.
    Restock,
    /// One more ship: only at a rung, with fewer than `MAX_LIVES`.
    Ship,
}

/// Bombs the `Bombs` boon gives.
pub const BOON_BOMBS: u32 = 2;
/// Item shelves of a restocked shop (3 otherwise), the service apart.
pub const RESTOCK_SHELVES: usize = 4;
/// Boons a gate offers.
pub const BOONS: usize = 3;
/// Salts the run's seed for the gates' boons.
pub const BOON_SALT: u64 = 0xB005_6A7E_5EED_0015;

impl Boon {
    /// Its name on the card: at most 12 characters.
    pub fn name(self) -> &'static str {
        match self {
            Boon::ShieldRefit => "SHIELD REFIT",
            Boon::Bombs => "+2 BOMBS",
            Boon::Restock => "RE-STOCK",
            Boon::Ship => "+1 SHIP",
        }
    }

    /// One line on what it does: at most 20 characters.
    pub fn about(self) -> &'static str {
        match self {
            Boon::ShieldRefit => "SHIELD ON NOW",
            Boon::Bombs => "TWO MORE BOMBS",
            Boon::Restock => "NEXT SHOP: 4 ITEMS",
            Boon::Ship => "ONE MORE SHIP",
        }
    }

    /// The boons gate `gate` offers to a ship with `lives` in stock,
    /// drawn from the seed and the gate alone: +1 SHIP only at a rung
    /// with room in the stock, the rest in a seeded order.
    pub fn offer(seed: u64, gate: u32, lives: u32) -> Vec<Boon> {
        let mut rng =
            Rng::with_seed(seed ^ BOON_SALT ^ u64::from(gate).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut pool = vec![Boon::ShieldRefit, Boon::Bombs, Boon::Restock];
        rng.shuffle(&mut pool);
        if Rung::at(gate).is_some() && lives < MAX_LIVES {
            // The ship always shows at a rung: it takes a random place.
            pool.truncate(BOONS - 1);
            pool.insert(rng.usize(..=pool.len()), Boon::Ship);
        }
        pool.truncate(BOONS);
        pool
    }
}

/// The gate after a zone's boss: what it offers and what was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    /// Its number: the zone just cleared.
    pub number: u32,
    /// The rung it is, if any.
    pub rung: Option<Rung>,
    /// The boons on offer, and the one taken (BANK and DIVE wait for it).
    pub boons: Vec<Boon>,
    pub boon: Option<Boon>,
}

impl Gate {
    /// Whether the boon is taken, so BANK and DIVE are open.
    pub fn open(&self) -> bool {
        self.boon.is_some()
    }
}
