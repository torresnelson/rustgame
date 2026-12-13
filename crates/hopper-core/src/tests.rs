//! Rules tests for hopper: hops and bounds, riding, sinking, collisions,
//! nests on the sliding lifts, levels, scoring and the mainspring, and
//! the autopilot that proves every level can be cleared.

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

/// A calm yard: no carts or trains, and every canal lane one still barge
/// or raft across the start column, so hops straight up are safe.
fn calm() -> Field {
    let mut field = field();
    for row in 1..START_ROW {
        match ground(row) {
            Ground::Rail => empty(&mut field, row),
            Ground::Canal => {
                let len = lane(&mut field, row).len;
                only(&mut field, row, START_X - len / 2.0);
                lane(&mut field, row).speed = 0.0;
            }
            Ground::Lifts | Ground::Platform => {}
        }
    }
    field
}

/// Park the lifts, still, their middles at `middles`.
fn park(field: &mut Field, middles: [f32; NESTS]) {
    field.lifts.speed = 0.0;
    field.lifts.shift = 0.0;
    field.lifts.offsets = middles.iter().map(|m| m + CELL / 2.0).collect();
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
fn rows_interleave_canal_and_rail_and_lanes_fill_them() {
    use Ground::{Canal as C, Lifts as L, Platform as P, Rail as R};
    let rows: Vec<Ground> = (0..ROWS).map(ground).collect();
    assert_eq!(rows, [L, C, C, R, R, C, C, P, R, R, C, R, P]);
    assert_eq!(ground(LIFT_ROW), L);
    assert_eq!(ground(PLATFORM_ROW), P);
    assert_eq!(ground(START_ROW), P);
    let field = field();
    for row in 0..ROWS {
        let lane = field.lane(row);
        match ground(row) {
            Ground::Canal => assert!(lane.unwrap().kind.floats(), "row {row}"),
            Ground::Rail => assert!(!lane.unwrap().kind.floats(), "row {row}"),
            Ground::Lifts | Ground::Platform => assert!(lane.is_none(), "row {row}"),
        }
    }
    assert_eq!(field.lifts.kind, Kind::Lift);
    assert_eq!(field.lifts.offsets.len(), NESTS);
}

#[test]
fn the_lifts_slide_along_the_top_and_always_show_three() {
    let mut field = field();
    assert!(field.lifts.speed > 0.0, "rightward at the start");
    // Lifts never overlap, and at least three are wholly on the field.
    for _ in 0..(field.lifts.period / LIFT_SPEED) as u32 + 2 {
        let spans: Vec<(f32, f32)> = field.lifts.spans().collect();
        let shown = spans
            .iter()
            .filter(|&&(l, r)| l >= 0.0 && r <= WIDTH)
            .count();
        assert!(shown >= 3, "{spans:?}");
        field.lifts.step();
    }
    // Every column of the top row meets a nest within one turn.
    let mut field = Field::new(3);
    let mut met = [false; COLUMNS as usize];
    for _ in 0..(field.lifts.period / LIFT_SPEED) as u32 + 2 {
        for (column, met) in met.iter_mut().enumerate() {
            let x = (column as f32 + 0.5) * CELL;
            *met |= (0..NESTS).any(|i| (field.lift_x(i) - x).abs() <= NEST_REACH);
        }
        field.lifts.step();
    }
    assert!(met.iter().all(|&m| m), "{met:?}");
}

#[test]
fn a_hop_moves_one_cell_then_the_frog_rests() {
    let mut field = calm();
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
    let mut field = calm();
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
    let mut field = calm();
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
    let mut field = calm();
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
fn a_cart_on_the_frog_knocks_it_over_and_a_near_miss_does_not() {
    let mut field = calm();
    hop_rest(&mut field, Dir::Up);
    let row = field.hopper.row;
    let x = field.hopper.x;
    let speed = field.lane(row).unwrap().speed;
    // A cart whose edge will stop just short of the hit box.
    only(&mut field, row, x + HIT_HALF - speed);
    assert_eq!(field.step(), Event::Nothing);
    field.take_sounds();
    lane(&mut field, row).speed = 0.0;
    only(&mut field, row, x + HIT_HALF - 0.5);
    assert_eq!(field.step(), Event::Died(Cause::Hit));
    assert_eq!(field.take_sounds(), [Sound::Clang]);
    assert_eq!(field.lives, START_LIVES - 1);
}

#[test]
fn carts_run_into_a_frog_that_waits() {
    let mut field = calm();
    hop_rest(&mut field, Dir::Up); // row 11: carts going right
    let x = field.hopper.x;
    only(&mut field, START_ROW - 1, x - 40.0 - CELL);
    let speed = field.lane(START_ROW - 1).unwrap().speed;
    assert!(speed > 0.0);
    // The cart's right edge has 40 - HIT_HALF px to go.
    let steps = ((40.0 - HIT_HALF) / speed).floor() as u32 + 1;
    for _ in 1..steps {
        assert_eq!(field.step(), Event::Nothing);
    }
    assert_eq!(field.step(), Event::Died(Cause::Hit));
}

#[test]
fn hopping_into_a_cart_knocks_it_over_too() {
    let mut field = calm();
    only(&mut field, START_ROW - 1, START_X - 10.0);
    lane(&mut field, START_ROW - 1).speed = 0.0;
    assert_eq!(hop(&mut field, Dir::Up), Event::Died(Cause::Hit));
}

#[test]
fn barges_and_crates_carry_the_frog_with_them() {
    let mut field = field();
    for row in [1, 2, 10] {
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
fn hopping_off_the_crates_into_the_canal_sinks() {
    let mut field = field();
    only(&mut field, 6, 100.0);
    lane(&mut field, 6).speed = 0.0;
    place(&mut field, PLATFORM_ROW, 110.0);
    assert_eq!(hop(&mut field, Dir::Up), Event::Nothing, "onto the crates");
    rest(&mut field);
    field.take_sounds();
    assert_eq!(hop(&mut field, Dir::Left), Event::Died(Cause::Sank));
    assert_eq!(field.take_sounds(), [Sound::Hop, Sound::Splash]);
    assert!(matches!(field.state, State::Dead { .. }));
}

#[test]
fn the_canal_takes_a_frog_that_stays_while_its_barge_leaves() {
    let mut field = field();
    // Just behind a barge going right: it moves away and the water is left.
    only(&mut field, 2, 100.0);
    place(&mut field, 2, 99.9);
    assert!(field.lane(2).unwrap().speed > 0.0);
    assert_eq!(field.step(), Event::Died(Cause::Sank));
}

#[test]
fn a_barge_carrying_the_frog_off_the_field_sweeps_it_away() {
    let mut field = field();
    only(&mut field, 2, WIDTH - 40.0); // a barge going right, past the edge
    place(&mut field, 2, WIDTH - 2.0);
    let speed = field.lane(2).unwrap().speed;
    let steps = (2.0 / speed).floor() as u32 + 1;
    for _ in 1..steps {
        assert_eq!(field.step(), Event::Nothing);
    }
    assert_eq!(field.step(), Event::Died(Cause::Swept));
    assert_eq!(field.take_sounds(), [Sound::Splash]);
}

/// A frog on still crates in the top canal row at `x`, the lifts parked
/// at `middles`.
fn under_lifts(x: f32, middles: [f32; NESTS]) -> Field {
    let mut field = field();
    only(&mut field, 1, x - 30.0);
    lane(&mut field, 1).speed = 0.0;
    park(&mut field, middles);
    place(&mut field, 1, x);
    field.take_sounds();
    field
}

const PARKED: [f32; NESTS] = [30.0, 100.0, 170.0, 240.0];

#[test]
fn a_hop_into_an_empty_nest_scores_with_the_time_left_and_turns_the_lifts() {
    let mut field = under_lifts(PARKED[1] + NEST_REACH, PARKED);
    field.lifts.speed = LIFT_SPEED;
    field.time_left = 20 * 60 + 59;
    let event = hop(&mut field, Dir::Up);
    let points = NEST_POINTS + 20 * TIME_POINTS;
    assert_eq!(
        event,
        Event::Nested {
            lift: 1,
            x: PARKED[1] as i32,
            points
        }
    );
    assert_eq!(field.score, points);
    assert_eq!(field.nests, [false, true, false, false]);
    assert_eq!(field.lifts.speed, -LIFT_SPEED, "the lifts turn round");
    assert_eq!(field.take_sounds(), [Sound::Nest]);
    // A new frog at the bottom with a wound-up mainspring.
    assert_eq!(field.hopper, Hopper::start());
    assert_eq!(field.time_left, CROSSING_STEPS);
    assert_eq!(field.furthest, START_ROW);
    assert_eq!(field.lives, START_LIVES);
}

#[test]
fn the_gaps_between_lifts_and_a_filled_nest_cost_a_frog() {
    for (x, filled) in [(PARKED[2] + NEST_REACH + 0.5, false), (PARKED[3], true)] {
        let mut field = under_lifts(x, PARKED);
        field.nests[3] = filled;
        assert_eq!(hop(&mut field, Dir::Up), Event::Died(Cause::Missed));
        assert_eq!(field.take_sounds(), [Sound::Clang]);
        assert_eq!(field.lives, START_LIVES - 1);
        assert_eq!(field.lifts.speed, 0.0, "no turn for a miss");
    }
}

#[test]
fn filling_every_nest_clears_the_level_and_speeds_it_up() {
    let mut field = under_lifts(PARKED[2], PARKED);
    field.nests = [true, true, false, true];
    field.time_left = 0; // no time bonus, to count the rest
    let before = field.score;
    let points = NEST_POINTS + LEVEL_POINTS;
    let x = PARKED[2] as i32;
    assert_eq!(hop(&mut field, Dir::Up), Event::LevelClear { x, points });
    assert_eq!(field.score - before, points);
    assert_eq!(field.level, 2);
    assert_eq!(field.nests, [false; NESTS]);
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
    assert!((field.lifts.speed - LIFT_SPEED * 1.2).abs() < 1e-5);
    assert_eq!(field.lifts.offsets.len(), NESTS);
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
fn the_mainspring_runs_down_and_ends_the_crossing() {
    let mut field = calm();
    field.step();
    assert_eq!(field.time_left, CROSSING_STEPS - 1);
    field.time_left = 2;
    assert_eq!(field.step(), Event::Nothing);
    assert_eq!(field.step(), Event::Died(Cause::WoundDown));
    assert_eq!(field.take_sounds(), [Sound::Clang]);
}

#[test]
fn a_lost_frog_shows_then_the_next_starts_and_the_last_ends_the_game() {
    let mut field = calm();
    hop_rest(&mut field, Dir::Up);
    field.time_left = 1;
    assert_eq!(field.step(), Event::Died(Cause::WoundDown));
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
    assert_eq!(field.step(), Event::Died(Cause::WoundDown));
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
        field.lanes.push(Lane::new(LIFTS, 6, 0.5));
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
    assert_eq!(a.lifts, b.lifts);
    assert_eq!(a.hopper, b.hopper);
}

/// One autopilot move, as the demo makes it: its hop and the rest, or a
/// short wait; `false` if the frog was lost.
fn autopilot_move(field: &mut Field) -> bool {
    let dir = autopilot(field);
    if let Some(dir) = dir {
        field.hop(dir);
    }
    let steps = if dir.is_some() {
        HOP_STEPS
    } else {
        AUTOPILOT_WAIT
    };
    (0..steps).all(|_| !matches!(field.step(), Event::Died(_)))
}

/// What the autopilot did with one seed: losses by cause and the
/// longest crossing (steps of mainspring used).
#[derive(Debug, Default)]
struct Run {
    /// Each loss: its cause and the row it happened on.
    losses: Vec<(Cause, i32)>,
    longest: u32,
}

/// The autopilot plays `seed` up to `last_level`, with lives enough
/// never to end.
fn run(seed: u64, last_level: u32) -> Run {
    let mut field = Field::new(seed);
    field.lives = 1000;
    let mut run = Run::default();
    let mut moves = 0;
    while field.level <= last_level {
        let level = field.level;
        if !autopilot_move(&mut field) {
            if let State::Dead { cause, .. } = field.state {
                run.losses.push((cause, field.hopper.row));
            }
            while matches!(field.state, State::Dead { .. }) {
                field.step();
            }
            continue;
        }
        run.longest = run.longest.max(CROSSING_STEPS - field.time_left);
        moves += 1;
        assert!(moves < 40_000, "seed {seed}: stuck on level {level}");
    }
    run
}

/// The sliding nests are fair: on every seed the autopilot fills every
/// nest of every level up to the speed cap, losing no frog to the
/// mainspring, and almost none at all.
#[test]
fn every_level_up_to_the_speed_cap_can_be_cleared() {
    let mut losses = Vec::new();
    for seed in 1..=40 {
        let run = run(seed, 6);
        assert!(
            run.losses
                .iter()
                .all(|&(cause, _)| cause != Cause::WoundDown),
            "seed {seed}: {run:?}"
        );
        losses.extend(run.losses);
    }
    // 40 seeds x 6 levels x 4 nests = 960 crossings.
    assert!(losses.len() <= 4, "{losses:?}");
}

/// Probe: losses and the longest crossing over many seeds (`cargo test
/// -p hopper-core --release probe_autopilot -- --ignored --nocapture`).
#[test]
#[ignore]
fn probe_autopilot() {
    for seed in 1..=40 {
        let run = run(seed, 6);
        println!("seed {seed}: {:?} longest {}", run.losses, run.longest);
    }
}
