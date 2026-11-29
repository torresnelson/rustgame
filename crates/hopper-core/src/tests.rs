//! Rules tests for hopper: hops and bounds, riding, drowning, collisions,
//! goals, levels, scoring and the timer.

use super::*;

fn field() -> Field {
    Field::new(7)
}

/// The lane on `row`, to arrange.
fn lane(field: &mut Field, row: i32) -> &mut Lane {
    field.lanes.iter_mut().find(|lane| lane.row == row).unwrap()
}

/// Leave a single item on `row`, its left edge at `left`.
fn only(field: &mut Field, row: i32, left: f32) {
    let lane = lane(field, row);
    lane.offsets = vec![0.0];
    lane.shift = left + lane.len;
}

/// Take every item off `row`.
fn empty(field: &mut Field, row: i32) {
    lane(field, row).offsets.clear();
}

/// A field with an empty road, so hops there are safe.
fn quiet_road() -> Field {
    let mut field = field();
    for row in 7..START_ROW {
        empty(&mut field, row);
    }
    field
}

/// Ask for a hop and take one step: that step's event.
fn hop(field: &mut Field, dir: Dir) -> Event {
    field.hop(dir);
    field.step()
}

/// Step until the hopper may hop again.
fn rest(field: &mut Field) {
    while field.cooldown > 0 {
        assert_eq!(field.step(), Event::Nothing);
    }
}

/// Hop and rest, expecting nothing special.
fn hop_rest(field: &mut Field, dir: Dir) {
    assert_eq!(hop(field, dir), Event::Nothing);
    rest(field);
}

/// Put the hopper in `row` at `x`, ready to hop.
fn place(field: &mut Field, row: i32, x: f32) {
    field.hopper.row = row;
    field.hopper.x = x;
    field.furthest = field.furthest.min(row);
    field.cooldown = 0;
}

#[test]
fn rows_are_goal_river_bank_and_road_and_lanes_fill_them() {
    let kinds: Vec<Ground> = (0..ROWS).map(ground).collect();
    assert_eq!(kinds[0], Ground::Goal);
    assert!(kinds[1..6].iter().all(|&g| g == Ground::River));
    assert_eq!(kinds[6], Ground::Bank);
    assert!(kinds[7..12].iter().all(|&g| g == Ground::Road));
    assert_eq!(kinds[12], Ground::Bank);
    let field = field();
    for row in 0..ROWS {
        let lane = field.lane(row);
        match ground(row) {
            Ground::River => assert!(lane.unwrap().kind.floats(), "row {row}"),
            Ground::Road => assert!(!lane.unwrap().kind.floats(), "row {row}"),
            Ground::Goal | Ground::Bank => assert!(lane.is_none(), "row {row}"),
        }
    }
    // Goal slots sit inside the field, a hedge cell between each.
    for slot in 0..GOALS {
        assert!(goal_x(slot) > CELL && goal_x(slot) < WIDTH - CELL);
    }
}

#[test]
fn a_hop_moves_one_cell_then_the_hopper_rests() {
    let mut field = quiet_road();
    assert_eq!(field.hopper, Hopper::start());
    assert_eq!(hop(&mut field, Dir::Up), Event::Nothing);
    assert_eq!((field.hopper.x, field.hopper.row), (START_X, START_ROW - 1));
    assert_eq!(field.take_sounds(), [Sound::Hop]);
    // The next hop waits out the rest, then happens by itself.
    field.hop(Dir::Left);
    for _ in 1..HOP_STEPS {
        field.step();
        assert_eq!(field.hopper.x, START_X, "still resting");
    }
    field.step();
    assert_eq!(field.hopper.x, START_X - CELL);
    assert_eq!(field.hopper.facing, Dir::Left);
    rest(&mut field);
    hop_rest(&mut field, Dir::Right);
    hop_rest(&mut field, Dir::Down);
    assert_eq!((field.hopper.x, field.hopper.row), (START_X, START_ROW));
}

#[test]
fn only_one_hop_waits_during_a_rest() {
    let mut field = quiet_road();
    hop(&mut field, Dir::Up);
    for _ in 0..3 {
        field.hop(Dir::Up);
    }
    for _ in 0..HOP_STEPS * 3 {
        field.step();
    }
    assert_eq!(field.hopper.row, START_ROW - 2, "two hops, not four");
}

#[test]
fn hops_never_leave_the_field() {
    let mut field = quiet_road();
    assert_eq!(hop(&mut field, Dir::Down), Event::Nothing);
    assert_eq!(field.hopper.row, START_ROW);
    assert!(field.take_sounds().is_empty(), "no hop, no sound");
    assert_eq!(field.cooldown, 0, "and no rest");
    for _ in 0..COLUMNS {
        field.hop(Dir::Left);
        field.step();
        rest(&mut field);
    }
    assert_eq!(field.hopper.x, CELL / 2.0);
    for _ in 0..COLUMNS {
        field.hop(Dir::Right);
        field.step();
        rest(&mut field);
    }
    assert_eq!(field.hopper.x, WIDTH - CELL / 2.0);
    // Near the edge a hop is cut short; past it (carried) there is none.
    place(&mut field, START_ROW, 22.0);
    hop_rest(&mut field, Dir::Left);
    assert_eq!(field.hopper.x, CELL / 2.0);
    place(&mut field, START_ROW, 4.0);
    field.take_sounds();
    hop(&mut field, Dir::Left);
    assert_eq!(field.hopper.x, 4.0);
    assert!(field.take_sounds().is_empty());
}

#[test]
fn each_new_row_scores_once_per_crossing() {
    let mut field = quiet_road();
    for _ in 0..3 {
        hop_rest(&mut field, Dir::Up);
    }
    assert_eq!(field.score, 3 * ROW_POINTS);
    assert_eq!(field.furthest, START_ROW - 3);
    hop_rest(&mut field, Dir::Down);
    hop_rest(&mut field, Dir::Up);
    hop_rest(&mut field, Dir::Left);
    assert_eq!(field.score, 3 * ROW_POINTS, "no points twice");
    hop_rest(&mut field, Dir::Up);
    assert_eq!(field.score, 4 * ROW_POINTS);
}

#[test]
fn a_car_on_the_hopper_squashes_it_and_a_near_miss_does_not() {
    let mut field = quiet_road();
    hop_rest(&mut field, Dir::Up);
    let row = field.hopper.row;
    let x = field.hopper.x;
    let speed = field.lane(row).unwrap().speed;
    // A car whose edge will stop just short of the hit box.
    only(&mut field, row, x + HIT_HALF - speed);
    assert_eq!(field.step(), Event::Nothing);
    field.take_sounds();
    lane(&mut field, row).speed = 0.0;
    only(&mut field, row, x + HIT_HALF - 0.5);
    assert_eq!(field.step(), Event::Died(Cause::Hit));
    assert_eq!(field.take_sounds(), [Sound::Squash]);
    assert_eq!(field.lives, START_LIVES - 1);
}

#[test]
fn traffic_drives_into_a_hopper_that_waits() {
    let mut field = quiet_road();
    hop_rest(&mut field, Dir::Up); // row 11: cars going left
    let x = field.hopper.x;
    only(&mut field, START_ROW - 1, x + 40.0);
    let speed = field.lane(START_ROW - 1).unwrap().speed;
    assert!(speed < 0.0);
    // The car's left edge has 40 - HIT_HALF px to go.
    let steps = ((40.0 - HIT_HALF) / -speed).floor() as u32 + 1;
    for _ in 1..steps {
        assert_eq!(field.step(), Event::Nothing);
    }
    assert_eq!(field.step(), Event::Died(Cause::Hit));
}

#[test]
fn hopping_into_a_car_squashes_too() {
    let mut field = quiet_road();
    only(&mut field, START_ROW - 1, START_X - 10.0);
    lane(&mut field, START_ROW - 1).speed = 0.0;
    assert_eq!(hop(&mut field, Dir::Up), Event::Died(Cause::Hit));
}

#[test]
fn a_platform_carries_the_hopper_with_it() {
    let mut field = field();
    for row in [1, 2] {
        only(&mut field, row, 60.0);
        let speed = field.lane(row).unwrap().speed;
        place(&mut field, row, 90.0);
        for i in 1..=30 {
            assert_eq!(field.step(), Event::Nothing, "row {row}, step {i}");
            let carried = 90.0 + speed * i as f32;
            assert!((field.hopper.x - carried).abs() < 1e-3);
        }
        assert!(field.lane(row).unwrap().under(field.hopper.x));
    }
}

#[test]
fn hopping_off_a_platform_into_the_water_drowns() {
    let mut field = field();
    only(&mut field, 5, 100.0);
    lane(&mut field, 5).speed = 0.0;
    place(&mut field, SAFE_ROW, 110.0);
    assert_eq!(hop(&mut field, Dir::Up), Event::Nothing, "onto the pad");
    rest(&mut field);
    field.take_sounds();
    assert_eq!(hop(&mut field, Dir::Left), Event::Died(Cause::Drowned));
    assert_eq!(field.take_sounds(), [Sound::Hop, Sound::Splash]);
    assert!(matches!(field.state, State::Dead { .. }));
}

#[test]
fn the_water_takes_a_hopper_that_stays_while_its_platform_leaves() {
    let mut field = field();
    // Just behind a log going right: it moves away and the water is left.
    only(&mut field, 1, 100.0);
    place(&mut field, 1, 99.9);
    assert!(field.lane(1).unwrap().speed > 0.0);
    assert_eq!(field.step(), Event::Died(Cause::Drowned));
}

#[test]
fn a_platform_carrying_the_hopper_off_the_field_sweeps_it_away() {
    let mut field = field();
    only(&mut field, 1, WIDTH - 40.0); // a log going right, past the edge
    place(&mut field, 1, WIDTH - 2.0);
    let speed = field.lane(1).unwrap().speed;
    let steps = (2.0 / speed).floor() as u32 + 1;
    for _ in 1..steps {
        assert_eq!(field.step(), Event::Nothing);
    }
    assert_eq!(field.step(), Event::Died(Cause::Swept));
    assert_eq!(field.take_sounds(), [Sound::Splash]);
}

#[test]
fn a_hop_into_an_empty_slot_scores_with_the_time_left() {
    let mut field = field();
    only(&mut field, 1, goal_x(1) - 40.0);
    lane(&mut field, 1).speed = 0.0;
    place(&mut field, 1, goal_x(1) + GOAL_REACH);
    field.time_left = 20 * 60 + 59;
    field.take_sounds();
    let event = hop(&mut field, Dir::Up);
    let points = GOAL_POINTS + 20 * TIME_POINTS;
    assert_eq!(event, Event::Goal { points });
    assert_eq!(field.score, points);
    assert_eq!(field.slots, [false, true, false, false, false]);
    assert_eq!(field.take_sounds(), [Sound::Goal]);
    // A new hopper at the bottom with a full timer.
    assert_eq!(field.hopper, Hopper::start());
    assert_eq!(field.time_left, CROSSING_STEPS);
    assert_eq!(field.furthest, START_ROW);
    assert_eq!(field.lives, START_LIVES);
}

#[test]
fn the_hedge_and_a_filled_slot_cost_a_life() {
    for (x, filled) in [(goal_x(2) + GOAL_REACH + 0.5, false), (goal_x(3), true)] {
        let mut field = field();
        only(&mut field, 1, x - 40.0);
        lane(&mut field, 1).speed = 0.0;
        field.slots[3] = filled;
        place(&mut field, 1, x);
        assert_eq!(hop(&mut field, Dir::Up), Event::Died(Cause::Blocked));
        assert_eq!(field.take_sounds(), [Sound::Squash]);
        assert_eq!(field.lives, START_LIVES - 1);
    }
}

#[test]
fn filling_every_slot_clears_the_level_and_speeds_it_up() {
    let mut field = field();
    field.slots = [true, true, false, true, true];
    only(&mut field, 1, goal_x(2) - 40.0);
    lane(&mut field, 1).speed = 0.0;
    place(&mut field, 1, goal_x(2));
    field.time_left = 0; // no time bonus, to count the rest
    let before = field.score;
    assert_eq!(hop(&mut field, Dir::Up), Event::LevelClear);
    assert_eq!(field.score - before, GOAL_POINTS + LEVEL_POINTS);
    assert_eq!(field.level, 2);
    assert_eq!(field.slots, [false; GOALS]);
    assert_eq!(field.take_sounds(), [Sound::LevelClear]);
    assert_eq!(field.hopper, Hopper::start());
    for (lane, spec) in field.lanes.iter().zip(LANES) {
        assert!(
            (lane.speed - spec.speed * 1.2).abs() < 1e-5,
            "row {}",
            lane.row
        );
        assert_eq!(lane.offsets.len(), spec.count);
    }
}

#[test]
fn levels_speed_up_to_a_cap() {
    assert_eq!(speed_factor(1), 1.0);
    let factors: Vec<f32> = (1..=10).map(speed_factor).collect();
    assert!(factors.windows(2).all(|w| w[1] >= w[0]));
    assert!((speed_factor(3) - 1.4).abs() < 1e-6);
    assert_eq!(speed_factor(6), MAX_SPEED_FACTOR);
    assert_eq!(speed_factor(50), MAX_SPEED_FACTOR);
}

#[test]
fn the_timer_runs_down_and_ends_the_crossing() {
    let mut field = quiet_road();
    field.step();
    assert_eq!(field.time_left, CROSSING_STEPS - 1);
    field.time_left = 2;
    assert_eq!(field.step(), Event::Nothing);
    assert_eq!(field.step(), Event::Died(Cause::TimeUp));
    assert_eq!(field.take_sounds(), [Sound::Squash]);
}

#[test]
fn a_lost_hopper_shows_then_the_next_starts_and_the_last_ends_the_game() {
    let mut field = quiet_road();
    hop_rest(&mut field, Dir::Up);
    field.time_left = 1;
    assert_eq!(field.step(), Event::Died(Cause::TimeUp));
    // No hops while dead.
    field.hop(Dir::Up);
    for _ in 1..DEATH_STEPS {
        assert_eq!(field.step(), Event::Nothing);
    }
    assert_eq!(field.step(), Event::Respawn);
    assert_eq!(field.hopper, Hopper::start());
    assert_eq!(field.state, State::Alive);
    assert_eq!(field.lives, START_LIVES - 1);
    assert_eq!(field.time_left, CROSSING_STEPS);
    assert_eq!(field.queued, None);

    field.lives = 1;
    field.time_left = 1;
    assert_eq!(field.step(), Event::Died(Cause::TimeUp));
    assert_eq!(field.lives, 0);
    for _ in 1..DEATH_STEPS {
        field.step();
    }
    assert_eq!(field.step(), Event::GameOver);
    assert_eq!(field.state, State::Over);
    let lanes = field.lanes.clone();
    field.hop(Dir::Up);
    assert_eq!(field.step(), Event::Nothing);
    assert_eq!(field.lanes, lanes, "the game is over");
}

#[test]
fn items_never_overlap_and_wrap_only_off_the_field() {
    for seed in 0..20 {
        let mut field = Field::new(seed);
        field.level = 6;
        field.lanes = field.new_lanes();
        for lane in &mut field.lanes {
            assert!(lane.period >= WIDTH + lane.len + CELL);
            let spacing = lane.period / lane.offsets.len() as f32;
            assert!(spacing >= lane.len + CELL, "row {}: a gap", lane.row);
            let mut before: Vec<(f32, f32)> = lane.spans().collect();
            for _ in 0..(lane.period / lane.speed.abs()) as u32 + 2 {
                lane.step();
                let after: Vec<(f32, f32)> = lane.spans().collect();
                for (&(a, _), &(b, _)) in before.iter().zip(&after) {
                    let moved = (b - a - lane.speed).abs() < 1e-3;
                    // Off the field, give or take the step that wraps.
                    let unseen =
                        |left: f32| left + lane.len <= lane.speed.abs() + 1e-3 || left >= WIDTH;
                    assert!(moved || (unseen(a) && unseen(b)), "row {}", lane.row);
                }
                before = after;
            }
        }
    }
}

#[test]
fn a_seed_makes_the_same_field_and_other_seeds_differ() {
    let shifts = |seed| -> Vec<f32> { Field::new(seed).lanes.iter().map(|l| l.shift).collect() };
    assert_eq!(shifts(3), shifts(3));
    assert_ne!(shifts(3), shifts(4));
    let mut a = Field::new(9);
    let mut b = Field::new(9);
    for i in 0..600 {
        if i % 20 == 0 {
            a.hop(Dir::Up);
            b.hop(Dir::Up);
        }
        assert_eq!(a.step(), b.step());
    }
    assert_eq!(a.lanes, b.lanes);
    assert_eq!(a.hopper, b.hopper);
}

/// Waits between choices of the autopilot, in steps.
const WAIT: u32 = 4;

/// One autopilot move: a hop then its rest, or a short wait; `false` if
/// the hopper died.
fn act(field: &mut Field, dir: Option<Dir>) -> bool {
    if let Some(dir) = dir {
        field.hop(dir);
    }
    let steps = if dir.is_some() { HOP_STEPS } else { WAIT };
    for _ in 0..steps {
        if matches!(field.step(), Event::Died(_)) {
            return false;
        }
    }
    true
}

/// How good a field is for the autopilot: a goal beats everything, then
/// rows nearer the top, then (on the last river row) nearness to an empty
/// slot the log is carrying it towards. A log past every empty slot is
/// worth no more than the river's middle, so the autopilot gets off it.
fn value(field: &Field, slots: usize, level: u32) -> f32 {
    let filled = field.slots.iter().filter(|&&f| f).count();
    if field.level > level || filled > slots {
        return 1e6;
    }
    let hopper = field.hopper;
    if hopper.row != 1 {
        return -(hopper.row as f32) * 1000.0;
    }
    let speed = field.lane(1).unwrap().speed;
    let ahead = (0..GOALS)
        .filter(|&i| !field.slots[i])
        .map(|i| (goal_x(i) - hopper.x) * speed.signum())
        .filter(|&d| d >= -GOAL_REACH)
        .fold(None, |near: Option<f32>, d| {
            Some(near.map_or(d, |n| n.min(d)))
        });
    match ahead {
        Some(distance) => -1000.0 - distance.abs(),
        None => -3500.0,
    }
}

/// The autopilot's next move: the first of the best two-move plan in
/// which the hopper lives (fields are deterministic, so it looks ahead on
/// clones).
fn choose(field: &Field) -> Option<Dir> {
    let moves = [
        Some(Dir::Up),
        None,
        Some(Dir::Left),
        Some(Dir::Right),
        Some(Dir::Down),
    ];
    let slots = field.slots.iter().filter(|&&f| f).count();
    let mut best = (f32::MIN, None);
    for first in moves {
        let mut one = field.clone();
        if !act(&mut one, first) {
            continue;
        }
        for second in moves {
            let mut two = one.clone();
            if act(&mut two, second) && act(&mut two, None) {
                let score = value(&two, slots, field.level).max(value(&one, slots, field.level));
                if score > best.0 {
                    best = (score, first);
                }
            }
        }
    }
    best.1
}

#[test]
fn every_level_up_to_the_speed_cap_can_be_cleared() {
    for seed in 1..=5 {
        let mut field = Field::new(seed);
        field.lives = 1000;
        let mut deaths = 0;
        while field.level <= 6 {
            let level = field.level;
            let mut steps = 0;
            while field.level == level {
                let dir = choose(&field);
                if !act(&mut field, dir) {
                    deaths += 1;
                    while matches!(field.state, State::Dead { .. }) {
                        field.step();
                    }
                }
                steps += 1;
                assert!(steps < 5000, "seed {seed}: stuck on level {level}");
            }
        }
        assert_eq!(deaths, 0, "seed {seed}");
    }
}
