//! A frog that plays by itself, for the title's attract demo and the
//! fairness tests: it looks two moves ahead on copies of the field
//! (fields are deterministic) and takes the first move of the best plan
//! in which the frog lives.

use super::{CELL, Dir, Event, Field, LIFT_ROW, NEST_REACH, NESTS, WIDTH};

/// Steps the autopilot waits when it chooses not to hop, before it
/// chooses again.
pub const AUTOPILOT_WAIT: u32 = 4;

/// The moves the autopilot weighs: up first, so ties go up.
const MOVES: [Option<Dir>; 5] = [
    Some(Dir::Up),
    None,
    Some(Dir::Left),
    Some(Dir::Right),
    Some(Dir::Down),
];

/// The worth of reaching the lifts: above any other place.
const NESTED: f32 = 1e6;
/// The top canal row with no empty nest it can reach while it rides
/// there: worth less than the row under it, so the frog gets off.
const STRANDED: f32 = -2500.0;
/// The longest wait (steps) for a nest worth riding for.
const PATIENCE: f32 = 900.0;

/// One move on `field`: a hop then its rest, or a short wait; `false` if
/// the frog was lost.
fn act(field: &mut Field, dir: Option<Dir>) -> bool {
    if let Some(dir) = dir {
        field.hop(dir);
    }
    let steps = if dir.is_some() {
        super::HOP_STEPS
    } else {
        AUTOPILOT_WAIT
    };
    (0..steps).all(|_| !matches!(field.step(), Event::Died(_)))
}

/// How long (steps) until an empty nest passes over a frog riding the
/// top canal row, if one does before the ride takes it off the field
/// and within [`PATIENCE`].
fn wait_for_nest(field: &Field) -> Option<f32> {
    let x = field.hopper.x;
    let ride =
        field
            .lane(LIFT_ROW + 1)
            .map_or(0.0, |lane| if lane.under(x) { lane.speed } else { 0.0 });
    let gain = field.lifts.speed - ride;
    let period = field.lifts.period;
    (0..NESTS)
        .filter(|&i| !field.nests[i])
        .flat_map(|i| {
            let middle = field.lift_x(i);
            [middle - period, middle, middle + period]
        })
        .filter_map(|middle| {
            let gap = x - middle;
            // Already over it, or closing on it.
            let steps = if gap.abs() <= NEST_REACH / 2.0 {
                0.0
            } else if gain != 0.0 && gap.signum() == gain.signum() {
                (gap.abs() - NEST_REACH / 2.0) / gain.abs()
            } else {
                return None;
            };
            let there = x + ride * steps;
            let safe = CELL / 2.0..=WIDTH - CELL / 2.0;
            (steps <= PATIENCE && safe.contains(&there)).then_some(steps)
        })
        .reduce(f32::min)
}

/// How good `field` is for the autopilot, which started with `nests`
/// filled on `level`: a nest beats everything, then rows nearer the top,
/// then on the top canal row a shorter wait for an empty nest.
fn value(field: &Field, nests: usize, level: u32) -> f32 {
    let filled = field.nests.iter().filter(|&&f| f).count();
    if field.level > level || filled > nests {
        return NESTED;
    }
    let row = field.hopper.row;
    let worth = if row != LIFT_ROW + 1 {
        -(row as f32) * 1000.0
    } else {
        match wait_for_nest(field) {
            Some(steps) => -1000.0 - steps,
            None => STRANDED,
        }
    };
    worth - edge_risk(field)
}

/// A ride carrying the frog near the edge of the field: worth less the
/// fewer steps are left before it is swept off ([`EDGE_STEPS`] or more
/// cost nothing), so the frog hops off in time.
fn edge_risk(field: &Field) -> f32 {
    let x = field.hopper.x;
    let Some(lane) = field.lane(field.hopper.row) else {
        return 0.0;
    };
    if !lane.kind.floats() || lane.speed == 0.0 {
        return 0.0;
    }
    let room = if lane.speed > 0.0 { WIDTH - x } else { x };
    let steps = room / lane.speed.abs();
    (EDGE_STEPS - steps).max(0.0) * 8.0
}

/// Steps of ride before the edge that the autopilot starts to mind.
const EDGE_STEPS: f32 = 200.0;

/// The autopilot's next move for `field` (`None`: wait
/// [`AUTOPILOT_WAIT`] steps): the first of the best two-move plan in
/// which the frog lives. Ask it when the frog may hop (no hop waiting,
/// no rest left).
pub fn autopilot(field: &Field) -> Option<Dir> {
    let nests = field.nests.iter().filter(|&&f| f).count();
    let level = field.level;
    let mut best = (f32::MIN, None);
    for first in MOVES {
        let mut one = field.clone();
        if !act(&mut one, first) {
            continue;
        }
        let now = value(&one, nests, level);
        for second in MOVES {
            let mut two = one.clone();
            if act(&mut two, second) && act(&mut two, None) {
                let score = value(&two, nests, level).max(now);
                if score > best.0 {
                    best = (score, first);
                }
            }
        }
    }
    best.1
}
