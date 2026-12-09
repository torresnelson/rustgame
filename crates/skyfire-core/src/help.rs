//! Newcomer help and assist options (round sixteen,
//! `plans/claude/skyfire-round16.md`, 2.3 and 2.8): the help level that grows
//! and tapers over a pilot's runs, and GAME SPEED and EXTRA SHIELD.
//!
//! Phase 0 stubs: the names and types are fixed; help still works as
//! the rookie shields ([`Field::launch_shield`]) and assist changes
//! nothing yet.

use crate::Field;

/// A new pilot's help level: ships launched shielded in zone 1.
pub const HELP_START: u32 = 3;
/// The most help a pilot gets.
pub const HELP_MAX: u32 = 3;
/// A NORMAL run that reaches this leg of zone 1 (D) tapers the help;
/// one that ends before it grows it.
pub const HELP_TAPER_LEG: u32 = 4;

/// The help level after a run that reached run leg `reached_leg` with
/// help `help` (`normal`: a NORMAL run, not CADET, assisted or SEEDED).
/// Phase 0: unchanged.
pub fn next_help(help: u32, reached_leg: u32, normal: bool) -> u32 {
    let _ = (reached_leg, normal);
    help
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
}

impl Default for Assist {
    fn default() -> Self {
        Assist::OFF
    }
}

impl Field {
    /// Help for this run: `ships` ships launch shielded in zone 1; call
    /// before the first step. It replaces [`Field::launch_shield`].
    /// Phase 0: any help is the rookie shields.
    pub fn set_help(&mut self, ships: u32) {
        if ships > 0 {
            self.launch_shield();
        }
    }

    /// The run launched with help.
    pub fn helped(&self) -> bool {
        self.rookie
    }

    /// Fly this run with `assist`; call before the first step. Phase 0:
    /// kept, with no effect.
    pub fn set_assist(&mut self, assist: Assist) {
        self.assist = assist;
    }

    /// The run is flown with an assist on.
    pub fn assisted(&self) -> bool {
        self.assist != Assist::OFF
    }
}
