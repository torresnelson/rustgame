//! Newcomer help and assist options (round sixteen,
//! `plans/claude/skyfire-round16.md`, 2.3 and 2.8): the help level that grows
//! and tapers over a pilot's runs, and GAME SPEED and EXTRA SHIELD.
//!
//! - **Help.** A pilot's help level `H` is the number of ships that
//!   launch shielded in zone 1, the first included ([`Field::set_help`]).
//!   A NORMAL run that ends before zone 1's leg D raises it, one that
//!   reaches leg D lowers it ([`next_help`]). THIN HULL takes it, as it
//!   takes every shield.
//! - **Assist.** GAME SPEED slows the enemy world as CADET does (decision
//!   5; [`Field::world_rate`]); EXTRA SHIELD gives one free shield a zone
//!   at the first leg start without one, THIN HULL or not.

use crate::{Field, Pace};

/// A new pilot's help level: ships launched shielded in zone 1.
/// (Measured, 200 learning pilots: 2 nearly tripled run 1's leg-1 losses,
/// 13 -> 36.)
pub const HELP_START: u32 = 3;
/// The most help a pilot gets.
pub const HELP_MAX: u32 = 3;
/// A NORMAL run that reaches this leg of zone 1 (D) tapers the help;
/// one that ends before it grows it. (Measured: the one rule that meets
/// G12, runs 2 to 4 at 93, 105 and 95 % of run 1, and still weans a
/// quarter of the pilots by run 8.)
pub const HELP_TAPER_LEG: u32 = 4;

/// The help level after a run that reached run leg `reached_leg` with
/// help `help` (`normal`: a NORMAL run, not CADET, assisted or SEEDED,
/// which leave it alone): one less from leg [`HELP_TAPER_LEG`] on, one
/// more (up to [`HELP_MAX`]) before it.
pub fn next_help(help: u32, reached_leg: u32, normal: bool) -> u32 {
    if !normal {
        return help;
    }
    if reached_leg >= HELP_TAPER_LEG {
        help.saturating_sub(1)
    } else {
        (help + 1).min(HELP_MAX)
    }
}

/// GAME SPEED settings, in percent of the enemy world's full speed.
pub const ASSIST_SPEEDS: [u8; 4] = [100, 90, 80, 70];
/// Free shields EXTRA SHIELD gives a zone.
pub const ASSIST_SHIELDS: u32 = 1;

/// The assist options a run is flown with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Assist {
    /// GAME SPEED: one of [`ASSIST_SPEEDS`].
    pub speed: u8,
    /// EXTRA SHIELD: one free shield each zone.
    pub shield: bool,
}

impl Assist {
    /// No assist: full speed, no extra shield.
    pub const OFF: Assist = Assist {
        speed: 100,
        shield: false,
    };

    /// The enemy world's speed it sets, 0.7 to 1 (a speed off the
    /// table reads the nearest setting).
    pub fn rate(self) -> f32 {
        let lowest = ASSIST_SPEEDS[ASSIST_SPEEDS.len() - 1];
        f32::from(self.speed.clamp(lowest, 100)) / 100.0
    }
}

impl Default for Assist {
    fn default() -> Self {
        Assist::OFF
    }
}

impl Field {
    /// Help for this run: `ships` ships launch shielded in zone 1, the
    /// first included (none under THIN HULL); call before the first
    /// step. It replaces [`Field::launch_shield`].
    pub fn set_help(&mut self, ships: u32) {
        self.help = ships;
        if ships > 0 && self.zone() == 1 {
            self.shield_on();
        }
    }

    /// The run launched with help.
    pub fn helped(&self) -> bool {
        self.help > 0 || self.rookie
    }

    /// The help level the run launched with (ships shielded in zone
    /// 1): fixed for the whole run, whatever the pilot's level does as
    /// it ends.
    pub fn help_ships(&self) -> u32 {
        self.help
    }

    /// Ship number `launched` (the first is 1) comes shielded by help:
    /// in zone 1, within the help level.
    pub(crate) fn help_shields(&self, launched: u32) -> bool {
        self.zone() == 1 && launched <= self.help
    }

    /// Fly this run with `assist`; call before the first step.
    pub fn set_assist(&mut self, assist: Assist) {
        if assist == self.assist {
            return;
        }
        self.assist = assist;
        // The guns' emplacements meet the turrets at the new wave clock,
        // and the first leg's shield comes now.
        self.station = self.plan_station(self.scroll);
        self.assist_shield();
    }

    /// The assist options flown with.
    pub fn assist(&self) -> Assist {
        self.assist
    }

    /// The run is flown with an assist on.
    pub fn assisted(&self) -> bool {
        self.assist != Assist::OFF
    }

    /// How fast the enemy world runs: the pace's rate ([`Pace::rate`])
    /// times GAME SPEED's.
    pub fn world_rate(&self) -> f32 {
        self.pace.rate() * self.assist.rate()
    }

    /// The enemy world runs at full speed (no CADET, no GAME SPEED).
    pub(crate) fn full_world(&self) -> bool {
        self.pace == Pace::Full && self.assist.rate() >= 1.0
    }

    /// EXTRA SHIELD as a leg starts: the zone's free shield, if the ship
    /// has none and the zone has not had it. THIN HULL does not block it:
    /// the player set it.
    pub(crate) fn assist_shield(&mut self) {
        let zone = self.zone();
        if !self.assist.shield || self.assist_zone == zone || self.ship.shield {
            return;
        }
        self.assist_zone = zone;
        self.ship.shield = true;
    }
}
