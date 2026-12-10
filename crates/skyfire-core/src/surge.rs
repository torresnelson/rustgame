//! The SURGE (round seventeen, `plans/claude/skyfire-round17.md`, 2.4):
//! from zone [`SURGE_ZONE`], a fight leg brings a window of
//! [`SURGE_STEPS`] in which every wave flies [`SURGE_EXTRA`] more
//! fliers, every elite shot down sheds a ring of [`SURGE_RING`]
//! bullets, and each kill adds [`SURGE_POINTS`] to a pot paid when the
//! window closes, lost with a ship. It starts [`SURGE_START`] into the
//! leg's combat, after a warning of [`SURGE_WARN`] steps; which legs of
//! a zone have one is [`surge_legs`] (every fight leg from
//! [`SURGE_ZONE`]), and whether its elites shed rings [`surge_rings`].
//!
//! A surge belongs to its leg: it closes (and pays) when the leg's waves
//! end, so it never reaches a boss, a gate or a save.

use crate::{Enemy, Field, Leg, Sound, ZONE_LEGS};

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
    /// Its pot so far (at the multiplier; 0 once lost), and the kills
    /// that filled it.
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
/// before [`SURGE_ZONE`], every one from it. Phase 2 probed this
/// against a teach, test, twist schedule (zone 4 leg B alone without
/// rings, zone 5 legs A and C): that one left the middle calmer than
/// zone 3 (aiming 0.31 ships lost a minute in zones 4-6 against 0.33)
/// and BANK at 0.24 of DIVE, where every leg holds 0.33 and 1.07 (plan
/// 6.3, phase 2).
pub fn surge_legs(zone: u32) -> [bool; 3] {
    [zone >= SURGE_ZONE; 3]
}

/// Whether zone `zone`'s surges shed rings: all of them, from
/// [`SURGE_ZONE`].
pub fn surge_rings(zone: u32) -> bool {
    zone >= SURGE_ZONE
}

/// The surge of the leg in play: the one under way, whether this leg
/// has had its one, whether a ship was lost in it, and the ends not yet
/// taken by the game.
#[derive(Clone, Debug, Default)]
pub(crate) struct SurgeRun {
    pub(crate) now: Option<Surge>,
    done: bool,
    lost: bool,
    ends: Vec<SurgeEnd>,
}

impl Field {
    /// The surge under way (its warning included), if any.
    pub fn surge(&self) -> Option<Surge> {
        self.surge_run.now
    }

    /// The surges ended since the last call, for the game's pot pop.
    /// Only a surge whose window opened ends; one whose waves ran out
    /// during its warning leaves nothing.
    pub fn take_surge_ends(&mut self) -> Vec<SurgeEnd> {
        std::mem::take(&mut self.surge_run.ends)
    }

    /// Whether the leg in play brings a surge: a fight leg A to C whose
    /// zone's schedule ([`surge_legs`]) names it.
    pub fn surges_here(&self) -> bool {
        let leg = self.zone_leg();
        (1..ZONE_LEGS).contains(&leg)
            && self.node.fights()
            && surge_legs(self.zone())[leg as usize - 1]
    }

    /// The surge's window is open (its warning over).
    fn surging(&self) -> bool {
        self.surge_run.now.is_some_and(|s| s.warn == 0)
    }

    /// Fliers the surge adds to a wave now.
    pub(crate) fn surge_extra(&self) -> u32 {
        if self.surging() { SURGE_EXTRA } else { 0 }
    }

    /// Bullets in the ring a shot-down elite sheds in the surge now (0:
    /// none).
    pub(crate) fn surge_ring(&self) -> u32 {
        if self.surging() && surge_rings(self.zone()) {
            SURGE_RING
        } else {
            0
        }
    }

    /// A new leg: no surge yet (one left open is closed first).
    pub(crate) fn reset_surge(&mut self, from: usize) {
        self.close_surge(from);
        self.surge_run.done = false;
        self.surge_run.lost = false;
    }

    /// Run the leg's surge for a step: its warning starts (with
    /// [`Sound::Surge`]) `SURGE_WARN` combat steps before
    /// [`SURGE_START`]; it counts down on combat steps (`ticked`, as the
    /// sector's combat does) and closes when its window ends or the
    /// leg's waves do.
    pub(crate) fn run_surge(&mut self, ticked: bool, from: usize) {
        let waves = self.leg == Leg::Waves;
        match self.surge_run.now {
            None => {
                let due = self.sector_combat >= SURGE_START - SURGE_WARN;
                if waves && due && !self.surge_run.done && self.surges_here() {
                    self.surge_run.done = true;
                    self.surge_run.lost = false;
                    self.surge_run.now = Some(Surge {
                        warn: SURGE_WARN,
                        left: SURGE_STEPS,
                        pot: 0,
                        kills: 0,
                    });
                    self.sound(Sound::Surge, from);
                }
            }
            Some(_) if !waves => self.close_surge(from),
            Some(mut surge) => {
                if ticked {
                    if surge.warn > 0 {
                        surge.warn -= 1;
                    } else {
                        surge.left = surge.left.saturating_sub(1);
                    }
                }
                self.surge_run.now = Some(surge);
                if surge.left == 0 {
                    self.close_surge(from);
                }
            }
        }
    }

    /// Close the surge under way, if any: its pot is paid (with
    /// [`Sound::SurgeEnd`] when it holds something) unless a ship was
    /// lost in it.
    fn close_surge(&mut self, from: usize) {
        let Some(surge) = self.surge_run.now.take() else {
            return;
        };
        if surge.warn > 0 {
            return;
        }
        let lost = self.surge_run.lost;
        let pot = if lost { 0 } else { surge.pot };
        self.score = self.score.saturating_add(pot);
        self.surge_run.ends.push(SurgeEnd { pot, lost });
        if pot > 0 {
            self.sound(Sound::SurgeEnd, from);
        }
    }

    /// A kill of `enemy` in the window adds [`SURGE_POINTS`] to the pot,
    /// at the multiplier (not a boss's minion, nor a worthless one, nor
    /// once the pot is lost).
    pub(crate) fn surge_kill(&mut self, enemy: &Enemy) {
        if !self.surging() || self.surge_run.lost || enemy.minion || enemy.worthless {
            return;
        }
        let points = self.deep(SURGE_POINTS);
        if let Some(surge) = &mut self.surge_run.now {
            surge.pot = surge.pot.saturating_add(points);
            surge.kills += 1;
        }
    }

    /// A ship lost while the surge is up (its warning too): the pot is
    /// gone, and stays empty to the window's end.
    pub(crate) fn surge_ship_lost(&mut self) {
        if let Some(surge) = &mut self.surge_run.now {
            surge.pot = 0;
            self.surge_run.lost = true;
        }
    }
}
