//! A small pilot for the attract demo: it weighs every column the ship
//! could fly to by the bullets and divers coming down on it, keeps to the
//! safe ones, and among them lines up under the lowest enemy it can reach,
//! firing while something is overhead. Pure: the same field and step
//! always give the same controls.

use super::{BULLET_W, EDGE, Field, HALF, Held, Leg, SHIP_SPEED, SHIP_Y, State, WIDTH};

/// A bullet that will cross the ship's line within this many steps is one
/// to keep clear of ...
pub const BULLET_LOOKAHEAD: f32 = 70.0;
/// ... by at least this much (px) either side of the ship's centre.
pub const BULLET_CLEAR: f32 = 13.0;
/// A diver this far (px) above the ship's line, or lower, and this close
/// sideways, is one to keep clear of.
pub const DIVER_ABOVE: f32 = 110.0;
pub const DIVER_CLEAR: f32 = 22.0;
/// The pilot fires when an enemy is this close (px) to over the ship.
pub const AIM_TOLERANCE: f32 = 8.0;
/// Columns the pilot weighs, this far apart (px).
const PROBE: f32 = 4.0;

/// The controls the pilot holds this step. `step` makes it hold fire one
/// step in eight, so the demo does not fire in lock step.
pub fn autopilot(field: &Field, step: u64) -> Held {
    if field.respawn > 0 {
        return Held::default();
    }
    let ship = field.ship_x;
    let goal = aim(field).unwrap_or(WIDTH / 2.0);
    let mut best = (f32::MAX, ship);
    let mut x = EDGE;
    while x <= WIDTH - EDGE {
        let cost = danger(field, x) * 1_000.0 + (x - goal).abs() + (x - ship).abs() * 0.25;
        if cost < best.0 {
            best = (cost, x);
        }
        x += PROBE;
    }
    let overhead = field
        .enemies
        .iter()
        .filter(|e| e.present() && e.pos.1 < SHIP_Y - HALF)
        .any(|e| (e.pos.0 - ship).abs() <= AIM_TOLERANCE);
    Held {
        target: Some(best.1),
        fire: overhead && !step.is_multiple_of(8),
        ..Held::default()
    }
}

/// How dangerous it is to be at column `x` soon: the bullets that will
/// cross the ship's line near it before the ship could get away, and the
/// divers low and close to it.
fn danger(field: &Field, x: f32) -> f32 {
    // Steps to fly there from here: a bullet arriving before then is met
    // on the way.
    let travel = (x - field.ship_x).abs() / SHIP_SPEED;
    let mut danger = 0.0;
    for bullet in &field.bullets {
        let mid = bullet.x + BULLET_W / 2.0;
        let t = (SHIP_Y - HALF - bullet.y) / bullet.dy.max(0.1);
        if !(-4.0..=BULLET_LOOKAHEAD).contains(&t) {
            continue;
        }
        let cross = mid + bullet.dx * t.max(0.0);
        // Where the ship would be when the bullet arrives on its way to x.
        let there = if t >= travel {
            x
        } else {
            field.ship_x + (x - field.ship_x).signum() * SHIP_SPEED * t
        };
        if (cross - there).abs() < BULLET_CLEAR {
            danger += 1.0 + (BULLET_LOOKAHEAD - t) / BULLET_LOOKAHEAD;
        }
    }
    for enemy in &field.enemies {
        let flying = matches!(enemy.state, State::Flying(_)) && enemy.leg() != Some(Leg::Bonus);
        if !flying || enemy.pos.1 < SHIP_Y - DIVER_ABOVE {
            continue;
        }
        if (enemy.pos.0 - x).abs() < DIVER_CLEAR {
            danger += 2.0;
        }
    }
    danger
}

/// The column to line up under: the lowest enemy on the field above the
/// ship's reach.
fn aim(field: &Field) -> Option<f32> {
    field
        .enemies
        .iter()
        .filter(|e| e.present() && e.pos.1 > 0.0 && e.pos.1 < SHIP_Y - DIVER_ABOVE)
        .max_by(|a, b| a.pos.1.total_cmp(&b.pos.1))
        .map(|e| e.pos.0.clamp(EDGE, WIDTH - EDGE))
}
