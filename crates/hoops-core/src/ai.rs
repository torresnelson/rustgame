//! The computer players: each step [`decide`] turns what a player sees
//! into an [`Input`], the same controls a person has.
//!
//! - With the ball: drive at the rim, sliding round a defender in the
//!   lane; dunk in range (on turbo from further); shoot when open within
//!   range or when the shot clock runs low, letting go near the top of
//!   the jump (off by up to [`Skill::timing`] steps); pass out of
//!   pressure now and then.
//! - Without it on offence: spread to the far side of the hoop.
//! - On defence: the player nearer the ball guards it, the other their
//!   own man, each between man and hoop; near the hoop a good team
//!   double-teams. Defenders reach in for steals and jump at shooters.
//! - Shots, passes and loose balls: the nearer player of each team
//!   chases the ball and jumps for it as it comes down; the other
//!   crashes the boards or gets back.
//!
//! Levels ([`Skill::level`]) make the computer team faster, sharper and
//! more aggressive; [`Skill::PARTNER`] plays the person's teammate.

use crate::{
    BallState, CATCH_RANGE, COURT_D, DUNK_RANGE, HOOP_Z, Input, Match, PEAK_AIR, RIM_H,
    SHOT_CLOCK_STEPS, STEAL_RANGE, TURBO_DUNK_COST, TURBO_DUNK_RANGE, Vec3, attack_hoop, home_hoop,
    hoop_at, inward, shot_chance, team_of,
};

/// The highest level the computer gets better up to.
pub const MAX_LEVEL: u32 = 8;
/// A ball handler with no defender this close has an open lane.
pub const OPEN_GAP: f32 = 30.0;
/// The computer weighs a shot by its odds at this release quality and
/// takes it when they beat [`GOOD_ODDS`].
pub const LIKELY_TIMING: f32 = 0.8;
pub const GOOD_ODDS: f32 = 0.5;
/// A ball handler with a defender this close looks to pass.
pub const PRESSED_GAP: f32 = 20.0;
/// With fewer steps than this on the shot clock, shoot whatever.
pub const HURRY_STEPS: u32 = 150;
/// A possession this many steps old with no shot looks for one.
pub const STALL_STEPS: u32 = 300;
/// A ball handler with a defender in the lane drives at a point this far
/// beside the rim.
pub const DODGE: f32 = 50.0;
/// Defenders guard where their man will be this many steps on.
pub const READ_AHEAD: f32 = 10.0;
/// Defenders stand this far from their man towards the hoop.
pub const GUARD_GAP: f32 = 14.0;
/// A good team double-teams a ball handler this close to its hoop.
pub const DOUBLE_RANGE: f32 = 90.0;
/// A defender jumps at a shooter this close.
pub const BLOCK_TRY_RANGE: f32 = 24.0;
/// ...and at a dunker this close.
pub const DUNK_TRY_RANGE: f32 = 40.0;
/// Off-ball spots: this far out from the rim, this far across it.
pub const SPOT_OUT: f32 = 100.0;
pub const SPOT_ACROSS: f32 = 80.0;

/// How well a computer player plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skill {
    /// Times the running speed.
    pub speed: f32,
    /// Most steps off the top of the jump at the release.
    pub timing: i32,
    /// Added to the shot odds.
    pub aim: f32,
    /// Shoots when open inside this distance.
    pub range: f32,
    /// Steps between decisions.
    pub react: u32,
    /// Chances, per decision, to reach in for a steal or jump at a
    /// shooter in range, and to pass out of pressure.
    pub steal_try: f32,
    pub block_try: f32,
    pub pass_rate: f32,
    /// Double-teams near its hoop.
    pub double: bool,
    /// Turbo kept back: the meter is only used above this.
    pub reserve: f32,
}

impl Skill {
    /// The person's teammate: steady and unselfish.
    pub const PARTNER: Skill = Skill {
        speed: 1.0,
        timing: 3,
        aim: 0.0,
        range: 150.0,
        react: 14,
        steal_try: 0.2,
        block_try: 0.45,
        pass_rate: 0.3,
        double: false,
        reserve: 30.0,
    };

    /// The computer team at `level` (1 and up; better up to
    /// [`MAX_LEVEL`]).
    pub fn level(level: u32) -> Skill {
        let k = (level.clamp(1, MAX_LEVEL) - 1) as f32 / (MAX_LEVEL - 1) as f32;
        Skill {
            speed: 0.8 + 0.22 * k,
            timing: (7.0 - 5.0 * k).round() as i32,
            aim: -0.12 + 0.17 * k,
            range: 120.0 + 60.0 * k,
            react: (30.0 - 18.0 * k).round() as u32,
            steal_try: 0.05 + 0.3 * k,
            block_try: 0.2 + 0.4 * k,
            pass_rate: 0.2 + 0.2 * k,
            double: level >= 3,
            reserve: 80.0 - 60.0 * k,
        }
    }
}

/// A computer player's memory between steps.
#[derive(Clone, Debug)]
pub struct Brain {
    /// Steps until the next decision.
    pub wait: u32,
    /// The jump step to let a shot go at.
    pub release_at: u32,
    rng: fastrand::Rng,
}

impl Brain {
    pub fn new(seed: u64) -> Self {
        Self {
            wait: 0,
            release_at: PEAK_AIR,
            rng: fastrand::Rng::with_seed(seed),
        }
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new(0)
    }
}

/// A stick push from `from` towards `to` on the floor, easing off in the
/// last few pixels.
pub fn toward(from: Vec3, to: Vec3) -> (f32, f32) {
    let gap = to.floor() - from.floor();
    let length = gap.flat();
    if length < 3.0 {
        return (0.0, 0.0);
    }
    let push = (length / 12.0).min(1.0);
    (gap.x / length * push, gap.z / length * push)
}

/// What player `p` does this step.
pub fn decide(m: &Match, p: usize, brain: &mut Brain) -> Input {
    brain.wait = brain.wait.saturating_sub(1);
    if m.players[p].dunk.is_some() {
        return Input::default();
    }
    let team = team_of(p);
    match m.ball.state {
        BallState::Held(h) if h == p => with_ball(m, p, brain),
        BallState::Held(h) if team_of(h) == team => Input {
            stick: toward(m.players[p].pos, spot(m, p, h)),
            ..Input::default()
        },
        BallState::Held(h) => defend(m, p, h, brain),
        BallState::Pass { to, .. } if to == p => Input::default(),
        BallState::Pass { to, .. } if team_of(to) == team => Input {
            stick: toward(m.players[p].pos, spot(m, p, to)),
            ..Input::default()
        },
        BallState::Pass { to, .. } => defend(m, p, to, brain),
        BallState::Shot(shot) => chase(m, p, Some(shot.hoop)),
        BallState::Loose => chase(m, p, None),
        BallState::Through => Input {
            stick: toward(m.players[p].pos, back(p)),
            ..Input::default()
        },
    }
}

/// The nearest opponent of `p` and how far.
fn nearest_opponent(m: &Match, p: usize) -> (usize, f32) {
    let other = 1 - team_of(p);
    (other * 2..other * 2 + 2)
        .map(|q| (q, m.players[p].pos.flat_distance(m.players[q].pos)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, f32::MAX))
}

fn with_ball(m: &Match, p: usize, brain: &mut Brain) -> Input {
    let skill = m.skill(p);
    let me = &m.players[p];
    let mut input = Input::default();
    if me.air > 0 {
        input.shoot = me.shooting && me.air < brain.release_at;
        return input;
    }
    let rim = hoop_at(attack_hoop(team_of(p)));
    let distance = me.pos.flat_distance(rim);
    let (_, pressure) = nearest_opponent(m, p);
    input.stick = toward(me.pos, drive_target(m, p));
    if distance <= DUNK_RANGE - 2.0 {
        input.shoot = !me.held_shoot;
        return input;
    }
    let lane_open = pressure > OPEN_GAP * 0.6;
    let spare = me.turbo >= skill.reserve.max(TURBO_DUNK_COST + 5.0);
    if distance <= TURBO_DUNK_RANGE - 6.0 && spare && lane_open {
        input.turbo = true;
        input.shoot = !me.held_shoot;
        return input;
    }
    if brain.wait == 0 {
        brain.wait = skill.react;
        let roll = brain.rng.f32();
        let hurry = m.shot_clock < HURRY_STEPS;
        let odds = shot_chance(distance, LIKELY_TIMING, m.contest(p), me.hot, skill.aim);
        let good = distance < skill.range && odds > GOOD_ODDS && roll < 0.8;
        let stalled = SHOT_CLOCK_STEPS - m.shot_clock > STALL_STEPS
            && distance < skill.range + 40.0
            && roll < 0.5;
        if hurry || good || stalled {
            let off = brain.rng.i32(-skill.timing..=skill.timing);
            brain.release_at = (PEAK_AIR as i32 + off).max(2) as u32;
            input.shoot = true;
            input.stick = (0.0, 0.0);
            return input;
        }
        if pressure < PRESSED_GAP && roll < skill.pass_rate {
            input.pass = true;
            return input;
        }
    }
    input.turbo = me.turbo > skill.reserve && distance > 140.0;
    input
}

/// Where a ball handler drives: at the rim, or at a point beside it
/// away from a defender standing in the lane.
fn drive_target(m: &Match, p: usize) -> Vec3 {
    let me = m.players[p].pos;
    let rim = hoop_at(attack_hoop(team_of(p))).floor();
    let ahead = (rim - me).flat_unit();
    let beside = Vec3::new(-ahead.z, ahead.x, 0.0);
    let other = 1 - team_of(p);
    for q in other * 2..other * 2 + 2 {
        let gap = m.players[q].pos - me;
        let along = gap.x * ahead.x + gap.z * ahead.z;
        let across = gap.x * beside.x + gap.z * beside.z;
        if along > 0.0 && along < 40.0 && across.abs() < 16.0 {
            let away = if across > 0.0 { -1.0 } else { 1.0 };
            let target = rim + beside * (DODGE * away);
            return Vec3::new(target.x, target.z.clamp(10.0, COURT_D - 10.0), 0.0);
        }
    }
    rim
}

/// An open spot for a teammate of ball handler `h`: out from the rim on
/// the other side of it.
fn spot(m: &Match, p: usize, h: usize) -> Vec3 {
    let hoop = attack_hoop(team_of(p));
    let rim = hoop_at(hoop);
    let z = if m.players[h].pos.z < HOOP_Z {
        HOOP_Z + SPOT_ACROSS
    } else {
        HOOP_Z - SPOT_ACROSS
    };
    Vec3::new(rim.x + inward(hoop) * SPOT_OUT, z, 0.0)
}

/// Where player `p` heads back to after a basket.
fn back(p: usize) -> Vec3 {
    let hoop = home_hoop(team_of(p));
    let z = if p.is_multiple_of(2) {
        HOOP_Z + 40.0
    } else {
        HOOP_Z - 40.0
    };
    Vec3::new(hoop_at(hoop).x + inward(hoop) * 60.0, z, 0.0)
}

/// Guard ball handler (or pass receiver) `h`.
fn defend(m: &Match, p: usize, h: usize, brain: &mut Brain) -> Input {
    let skill = m.skill(p);
    let me = &m.players[p];
    let holder = &m.players[h];
    let mate = &m.players[p ^ 1];
    let hoop = hoop_at(home_hoop(team_of(p))).floor();
    let mine = me.pos.flat_distance(holder.pos);
    let on_ball = mine < mate.pos.flat_distance(holder.pos)
        || (mine == mate.pos.flat_distance(holder.pos) && p < (p ^ 1));
    let double = skill.double && !on_ball && holder.pos.flat_distance(hoop) < DOUBLE_RANGE;
    let man = if on_ball || double { h } else { h ^ 1 };
    // Read the man's run a few steps ahead and stand between it and the
    // hoop; beaten (further from the hoop than the man), turbo back.
    let man_pos = (m.players[man].pos + m.players[man].vel * READ_AHEAD).floor();
    let mut spot = man_pos + (hoop - man_pos).flat_unit() * GUARD_GAP;
    if double {
        spot.z += if me.pos.z < man_pos.z { -12.0 } else { 12.0 };
    }
    let beaten = me.pos.flat_distance(hoop) > man_pos.flat_distance(hoop);
    let far = me.pos.flat_distance(spot) > 30.0;
    let mut input = Input {
        stick: toward(me.pos, spot),
        turbo: (beaten || far) && me.turbo > skill.reserve,
        ..Input::default()
    };
    if man == h && m.holder() == Some(h) && brain.wait == 0 && me.air == 0 {
        let reach = if holder.rising_dunk() {
            DUNK_TRY_RANGE
        } else {
            BLOCK_TRY_RANGE
        };
        if holder.airborne() && mine < reach {
            brain.wait = skill.react;
            input.shoot = brain.rng.f32() < skill.block_try;
        } else if mine < STEAL_RANGE - 2.0 && me.steal_wait == 0 {
            brain.wait = skill.react;
            input.pass = brain.rng.f32() < skill.steal_try;
        }
    }
    input
}

/// A shot, pass gone astray or loose ball: the nearer player of each
/// team goes for it and jumps for it coming down; the other crashes the
/// boards (for a shot) or gets back.
fn chase(m: &Match, p: usize, shot_at: Option<usize>) -> Input {
    let me = &m.players[p];
    let mate = &m.players[p ^ 1];
    let ball = m.ball.pos;
    let mine = me.pos.flat_distance(ball);
    let mut input = Input::default();
    let chaser = mine < mate.pos.flat_distance(ball)
        || (mine == mate.pos.flat_distance(ball) && p.is_multiple_of(2));
    let target = if chaser {
        ball.floor() + Vec3::new(m.ball.vel.x, m.ball.vel.z, 0.0) * 6.0
    } else if let Some(hoop) = shot_at {
        let rim = hoop_at(hoop);
        let z = if p.is_multiple_of(2) { 24.0 } else { -24.0 };
        Vec3::new(rim.x + inward(hoop) * 34.0, rim.z + z, 0.0)
    } else {
        back(p)
    };
    input.stick = toward(me.pos, target);
    input.turbo = chaser && mine > 40.0 && me.turbo > m.skill(p).reserve;
    let coming_down = m.ball.vel.h < 0.0 && ball.h > me.pos.h + 24.0 && ball.h < RIM_H + 16.0;
    if chaser && me.air == 0 && mine < CATCH_RANGE + 4.0 && coming_down {
        input.shoot = !me.held_shoot;
    }
    input
}
