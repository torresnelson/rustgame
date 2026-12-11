//! A small pilot for the attract demo: it turns towards where the
//! nearest rock will be when a shot gets there, fires when lined up, and
//! thrusts away from a rock closing in. Pure: the same field and step
//! always give the same controls.

use std::f32::consts::{PI, TAU};

use super::{Field, Held, Rock, SHOT_SPEED, offset};

/// The pilot fires when its heading is within this many radians of the
/// lead point.
pub const AIM_TOLERANCE: f32 = 0.1;
/// A rock whose edge comes this close (px) and is closing is a danger.
pub const DANGER_GAP: f32 = 30.0;

/// The controls the pilot holds this step. `step` staggers its fire a
/// little, so the demo does not fire in lock step.
pub fn autopilot(field: &Field, step: u64) -> Held {
    let Some(ship) = field.ship else {
        return Held::default();
    };
    let nearest = field.rocks.iter().min_by(|a, b| {
        let gap = |r: &&Rock| offset(ship.pos, r.pos).length() - r.radius();
        gap(a).total_cmp(&gap(b))
    });
    let Some(rock) = nearest else {
        return Held::default();
    };
    let to = offset(ship.pos, rock.pos);
    let gap = to.length() - rock.radius();
    let closing = (rock.vel + ship.vel * -1.0).dot(to) < 0.0;
    // Lead the target: where it is when a shot crossing the gap arrives.
    let flight = to.length() / SHOT_SPEED;
    let lead = to + (rock.vel + ship.vel * -1.0) * flight;
    let error = turn_towards(ship.angle, lead.angle());
    let danger = gap < DANGER_GAP && closing;
    // In danger and pointing away: run; otherwise keep aiming.
    let away = ship.heading().dot(to) < -0.3 * to.length();
    let mut held = Held {
        left: error < -AIM_TOLERANCE / 2.0,
        right: error > AIM_TOLERANCE / 2.0,
        thrust: danger && away,
        fire: error.abs() < AIM_TOLERANCE && !step.is_multiple_of(3),
    };
    if danger && !away && gap < DANGER_GAP / 2.0 {
        // Too close to turn round: turn the short way off its line.
        let off = turn_towards(ship.angle, (to * -1.0).angle());
        held.left = off < 0.0;
        held.right = off >= 0.0;
        held.thrust = ship.vel.length() < 1.0;
    }
    held
}

/// The signed turn (radians, clockwise positive) from `from` to `to`,
/// the short way.
fn turn_towards(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}
