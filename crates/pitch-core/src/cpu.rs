//! The computer's manager: it pitches, bats and sends runners for the
//! team the human does not play (its fielders run themselves, see
//! [`crate::field`]).
//!
//! - **Pitching**: after a short wait it picks a pitch (mostly
//!   fastballs) and a spot, in the zone more often when behind in the
//!   count and off it when ahead, and sometimes leans on it with
//!   aftertouch.
//! - **Batting**: it reads where the pitch will cross as it leaves the
//!   hand (aftertouch fools it), swings at most strikes and some balls,
//!   with its timing and its bat a little off by lot.
//! - **Running**: now and then it sends a runner from first to steal,
//!   more often a fast one.
//! - **Bullpen**: it brings in a reliever between batters once its
//!   pitcher tires.
//!
//! It is seeded, so a game with the same seed and inputs plays the same.

use crate::V2;
use crate::pitch::{
    AIM_HIGH, AIM_LOW, AIM_X, BAT_SPEED, Batter, Pitch, PitchKind, SWING_TO_CONTACT, ZONE_HALF_W,
    ZONE_HIGH, ZONE_LOW, in_zone,
};

/// The shortest and longest wait before it pitches, steps.
pub const PITCH_WAIT: (u32, u32) = (45, 90);
/// Chance it swings at a strike, and at a ball.
pub const SWING_STRIKE: f32 = 0.8;
pub const SWING_BALL: f32 = 0.22;
/// Its timing is off by up to this many steps either way.
pub const TIMING_ERROR: i32 = 6;
/// Its bat is off the ball by up to this much (x, y).
pub const BAT_ERROR: V2 = V2::new(0.5, 0.6);
/// Chance it sends a runner from first to steal on a pitch.
pub const STEAL_CHANCE: f32 = 0.12;
/// Chance it leans on a pitch with aftertouch.
pub const STEER_CHANCE: f32 = 0.4;
/// It changes pitchers between batters once the one on the mound is
/// this tired (and a reliever is left).
pub const HOOK_FATIGUE: f32 = 0.5;

/// What it will throw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitchPlan {
    pub kind: PitchKind,
    pub target: V2,
    /// Steps of windup before it throws.
    pub wait: u32,
    /// Its aftertouch while the ball flies.
    pub steer: V2,
}

/// How it will swing at the pitch in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwingPlan {
    /// The pitch step at which it presses swing, if it swings.
    pub press: Option<u32>,
    /// Where it puts the sweet spot.
    pub spot: V2,
}

/// The computer's manager.
#[derive(Clone, Debug)]
pub struct Manager {
    rng: fastrand::Rng,
    pub pitch: Option<PitchPlan>,
    pub swing: Option<SwingPlan>,
}

impl Manager {
    pub fn new(seed: u64) -> Self {
        Manager {
            rng: fastrand::Rng::with_seed(seed),
            pitch: None,
            swing: None,
        }
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.f32()
    }

    /// Choose the next pitch for the count.
    pub fn plan_pitch(&mut self, balls: u32, strikes: u32) -> PitchPlan {
        let kind = match self.rng.u32(0..10) {
            0..=4 => PitchKind::Fast,
            5..=7 => PitchKind::Curve,
            _ => PitchKind::Change,
        };
        let strike_chance = match (balls, strikes) {
            (3, _) => 0.85,
            (_, 2) => 0.45,
            _ => 0.65,
        };
        let target = if self.rng.f32() < strike_chance {
            V2::new(
                self.between(-ZONE_HALF_W + 0.1, ZONE_HALF_W - 0.1),
                self.between(ZONE_LOW + 0.15, ZONE_HIGH - 0.15),
            )
        } else {
            let side = if self.rng.bool() { 1.0 } else { -1.0 };
            V2::new(
                side * self.between(ZONE_HALF_W + 0.2, AIM_X),
                self.between(AIM_LOW, AIM_HIGH),
            )
        };
        let steer = if self.rng.f32() < STEER_CHANCE {
            V2::new(self.between(-1.0, 1.0), self.between(-1.0, 1.0))
        } else {
            V2::ZERO
        };
        let plan = PitchPlan {
            kind,
            target,
            wait: self.rng.u32(PITCH_WAIT.0..=PITCH_WAIT.1),
            steer,
        };
        self.pitch = Some(plan);
        plan
    }

    /// Read the pitch just thrown and choose whether and when to swing.
    pub fn plan_swing(&mut self, pitch: &Pitch, strikes: u32) -> SwingPlan {
        let cross = pitch.crossing();
        let chance = match (in_zone(cross), strikes) {
            (true, 2) => 0.95,
            (true, _) => SWING_STRIKE,
            (false, 2) => SWING_BALL * 1.5,
            (false, _) => SWING_BALL,
        };
        // Two lots summed: timing errors near zero are likelier.
        let error = self.rng.i32(-2..=2) + self.rng.i32(-(TIMING_ERROR - 2)..=TIMING_ERROR - 2);
        let arrive = pitch.total as i32;
        let press = (self.rng.f32() < chance)
            .then(|| (arrive + 1 - SWING_TO_CONTACT - error).max(1) as u32);
        let spot = cross
            + V2::new(
                self.between(-BAT_ERROR.x, BAT_ERROR.x),
                self.between(-BAT_ERROR.y, BAT_ERROR.y),
            );
        let plan = SwingPlan { press, spot };
        self.swing = Some(plan);
        plan
    }

    /// The batter's moves this pitch step: shift towards the planned
    /// spot, swing on the planned step.
    pub fn bat(&self, batter: &mut Batter, pitch_step: u32) {
        let Some(plan) = self.swing else {
            return;
        };
        let way = plan.spot - batter.at;
        if way.length() > 0.01 {
            batter.shift(way.clamped(BAT_SPEED) * (1.0 / BAT_SPEED));
        }
        if plan.press == Some(pitch_step) {
            batter.swing();
        }
    }

    /// Whether to send a runner on this pitch: only with first base
    /// taken and second free; a runner `speed` times the average one
    /// goes more often (twice as often at 1.2, under half at 0.8).
    pub fn steal(&mut self, first: bool, second: bool, speed: f32) -> bool {
        first && !second && self.rng.f32() < STEAL_CHANCE * speed.powi(4)
    }

    /// Whether to bring in a reliever for the next batter: the pitcher
    /// is at least [`HOOK_FATIGUE`] tired.
    pub fn hook(&self, fatigue: f32) -> bool {
        fatigue >= HOOK_FATIGUE
    }
}
