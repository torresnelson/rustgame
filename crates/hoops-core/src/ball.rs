//! The ball in the air: gravity, the two rims, the two backboards, the
//! floor and the walls round the court. Each step is split into
//! substeps of at most [`MAX_SUBSTEP`] px so the ball can never skip the
//! rim (a ring [`RIM_THICK`] thick round each hoop) or a board.
//!
//! A ball that drops down through a hoop scores only when the flight
//! allows it ([`Net::Make`], a shot rolled as a make); any other ball
//! that would fall through rattles out off the rim instead, so a miss
//! never counts and every basket is decided by the shot odds.

use crate::{
    BALL_GRAVITY, BALL_R, BOARD_BOUNCE, BOARD_HALF, BOARD_HIGH, BOARD_LOW, COURT_D, COURT_W,
    FLOOR_BOUNCE, FLOOR_FRICTION, RIM_BOUNCE, RIM_H, RIM_R, RIM_THICK, Vec3, board_x, hoop_at,
};

/// The most a ball moves in one substep, well under the reach of the rim
/// (`BALL_R + RIM_THICK` = 4 px).
pub const MAX_SUBSTEP: f32 = 2.0;
/// The ball cannot pass the stands at either end.
pub const WALL_X: f32 = 8.0;
/// Below this upward speed after a floor bounce the ball stops bouncing
/// and rolls.
pub const REST_SPEED: f32 = 0.6;
/// How hard a ball that would drop through on a miss is thrown back up
/// and out (px per step).
pub const RATTLE_UP: f32 = 1.4;
pub const RATTLE_OUT: f32 = 1.5;

/// Where a ball may score this flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Net {
    /// A made shot at this hoop: dropping through it scores.
    Make(usize),
    /// Anything else: a ball dropping through rattles out.
    Miss,
    /// Already through a net after a basket: no checks.
    Off,
}

/// What a step of flight touched.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contacts {
    /// Hit a rim (or rattled out of one).
    pub rim: bool,
    pub board: bool,
    /// Dropped through this hoop and scored.
    pub scored: Option<usize>,
    /// Bounced on the floor, at this downward speed.
    pub floor: Option<f32>,
}

/// The velocity that takes a ball from `from` to `to` in exactly `steps`
/// steps under [`BALL_GRAVITY`], with the step order of [`fly`] (speed
/// first, then position).
pub fn launch(from: Vec3, to: Vec3, steps: u32) -> Vec3 {
    let t = steps.max(1) as f32;
    Vec3::new(
        (to.x - from.x) / t,
        (to.z - from.z) / t,
        (to.h - from.h) / t + BALL_GRAVITY * (t + 1.0) / 2.0,
    )
}

/// One step of flight under gravity.
pub fn fly(pos: &mut Vec3, vel: &mut Vec3, net: Net) -> Contacts {
    vel.h -= BALL_GRAVITY;
    let mut contacts = Contacts::default();
    let substeps = (vel.length() / MAX_SUBSTEP).ceil().max(1.0) as u32;
    for _ in 0..substeps {
        let before = *pos;
        *pos += *vel * (1.0 / substeps as f32);
        for hoop in 0..2 {
            through(hoop, before, pos, vel, net, &mut contacts);
            rim(hoop, pos, vel, &mut contacts);
            board(hoop, before, pos, vel, &mut contacts);
        }
        floor_and_walls(pos, vel, &mut contacts);
    }
    contacts
}

/// A ball centre crossing the rim's plane downwards inside the hoop:
/// a basket for a make, else rattled back up and out.
fn through(hoop: usize, before: Vec3, pos: &mut Vec3, vel: &mut Vec3, net: Net, c: &mut Contacts) {
    if net == Net::Off || before.h < RIM_H || pos.h >= RIM_H {
        return;
    }
    let t = (before.h - RIM_H) / (before.h - pos.h);
    let at = before + (*pos - before) * t;
    let centre = hoop_at(hoop);
    if at.flat_distance(centre) >= RIM_R - 1.0 {
        return;
    }
    if net == Net::Make(hoop) {
        c.scored = Some(hoop);
        return;
    }
    // Out it comes, away from the middle of the hoop.
    let mut out = (at - centre).flat_unit();
    if out == Vec3::ZERO {
        out = Vec3::new(if hoop == 0 { 1.0 } else { -1.0 }, 0.0, 0.0);
    }
    *pos = Vec3::new(at.x, at.z, RIM_H + 0.1);
    *vel = Vec3::new(
        out.x * RATTLE_OUT,
        out.z * RATTLE_OUT,
        vel.h.abs() * 0.4 + RATTLE_UP,
    );
    c.rim = true;
}

/// The ring of the rim: the ball bounces off its nearest point.
fn rim(hoop: usize, pos: &mut Vec3, vel: &mut Vec3, c: &mut Contacts) {
    let centre = hoop_at(hoop);
    let mut out = (*pos - centre).flat_unit();
    if out == Vec3::ZERO {
        out = Vec3::new(1.0, 0.0, 0.0);
    }
    let ring = Vec3::new(centre.x + out.x * RIM_R, centre.z + out.z * RIM_R, RIM_H);
    let gap = *pos - ring;
    let distance = gap.length();
    let reach = BALL_R + RIM_THICK;
    if distance >= reach || distance < 1e-5 {
        return;
    }
    let normal = gap * (1.0 / distance);
    *pos = ring + normal * reach;
    let into = vel.dot(normal);
    if into < 0.0 {
        *vel = *vel - normal * ((1.0 + RIM_BOUNCE) * into);
    }
    c.rim = true;
}

/// The backboard: a thin upright panel across the court behind the rim.
fn board(hoop: usize, before: Vec3, pos: &mut Vec3, vel: &mut Vec3, c: &mut Contacts) {
    let x = board_x(hoop);
    let z = hoop_at(hoop).z;
    if (pos.z - z).abs() > BOARD_HALF || pos.h < BOARD_LOW || pos.h > BOARD_HIGH {
        return;
    }
    if (pos.x - x).abs() >= BALL_R {
        return;
    }
    let side = if before.x >= x { 1.0 } else { -1.0 };
    pos.x = x + side * BALL_R;
    if vel.x * side < 0.0 {
        vel.x = -vel.x * BOARD_BOUNCE;
    }
    c.board = true;
}

fn floor_and_walls(pos: &mut Vec3, vel: &mut Vec3, c: &mut Contacts) {
    if pos.h < BALL_R {
        pos.h = BALL_R;
        if vel.h < 0.0 {
            c.floor = Some(c.floor.unwrap_or(0.0).max(-vel.h));
            vel.h = -vel.h * FLOOR_BOUNCE;
            if vel.h < REST_SPEED {
                vel.h = 0.0;
            }
            vel.x *= FLOOR_FRICTION;
            vel.z *= FLOOR_FRICTION;
        }
    }
    if pos.h <= BALL_R + 0.01 && vel.h == 0.0 {
        // Rolling.
        vel.x *= FLOOR_FRICTION;
        vel.z *= FLOOR_FRICTION;
    }
    if pos.x < WALL_X {
        pos.x = WALL_X;
        vel.x = vel.x.abs() * 0.5;
    }
    if pos.x > COURT_W - WALL_X {
        pos.x = COURT_W - WALL_X;
        vel.x = -vel.x.abs() * 0.5;
    }
    if pos.z < 0.0 {
        pos.z = 0.0;
        vel.z = vel.z.abs() * 0.5;
    }
    if pos.z > COURT_D {
        pos.z = COURT_D;
        vel.z = -vel.z.abs() * 0.5;
    }
}
