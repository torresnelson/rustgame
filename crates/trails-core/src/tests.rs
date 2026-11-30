//! Rule tests for trails.

use super::*;
use crate::computer::{Choice, choose, room};

/// Ticks until the round ends (or `limit` passes), with these boosts.
fn run_round(round: &mut Round, boost: [bool; 2], limit: u32) -> Status {
    for _ in 0..limit {
        let status = round.step(boost);
        if status != Status::Running {
            return status;
        }
    }
    round.status
}

/// Ticks until either rider has moved one cell.
fn one_move(round: &mut Round) {
    let start = round.riders.clone().map(|r| r.path.len());
    while round.status == Status::Running
        && round
            .riders
            .iter()
            .zip(start)
            .all(|(r, n)| r.path.len() == n)
        && !round.riders.iter().any(|r| r.crashed)
    {
        round.step([false, false]);
    }
}

#[test]
fn riders_start_mirrored_facing_each_other() {
    for offset in -START_SPREAD..=START_SPREAD {
        let round = Round::new(offset);
        let [one, two] = &round.riders;
        assert_eq!(one.heading, Direction::Right);
        assert_eq!(two.heading, Direction::Left);
        assert_eq!(two.head, (COLUMNS - 1 - one.head.0, ROWS - 1 - one.head.1));
        assert_eq!(round.owner(one.head), Some(0));
        assert_eq!(round.owner(two.head), Some(1));
        assert!(one.head.0 < COLUMNS / 2 && two.head.0 >= COLUMNS / 2);
    }
}

#[test]
fn riders_move_a_cell_at_their_speed_and_leave_a_trail() {
    let mut round = Round::new(0);
    let head = round.riders[0].head;
    // 120 thousandths a tick: the ninth tick reaches a cell.
    for _ in 0..8 {
        round.step([false, false]);
    }
    assert_eq!(round.riders[0].head, head);
    round.step([false, false]);
    assert_eq!(round.riders[0].head, (head.0 + 1, head.1));
    assert_eq!(round.riders[0].path, vec![head, (head.0 + 1, head.1)]);
    assert_eq!(round.owner(head), Some(0));
    assert_eq!(round.owner((head.0 + 1, head.1)), Some(0));
}

#[test]
fn a_rider_never_reverses() {
    let mut round = Round::new(0);
    assert!(!round.turn(0, Direction::Left), "straight back");
    assert!(!round.turn(0, Direction::Right), "the same way");
    assert!(round.turn(0, Direction::Up));
    assert!(!round.turn(0, Direction::Down), "back from the queued turn");
    assert_eq!(round.riders[0].next_heading(), Direction::Up);
    assert!(round.turn(0, Direction::Left));
    assert!(!round.turn(0, Direction::Up), "the queue is full");
    // The computer's steering cannot reverse either.
    round.steer(1, Direction::Right);
    assert_eq!(round.riders[1].next_heading(), Direction::Left);
}

#[test]
fn whatever_is_pressed_a_rider_never_steps_back_onto_its_trail() {
    let mut rng = fastrand::Rng::with_seed(7);
    for _ in 0..200 {
        let mut round = Round::new(rng.i32(-4..=4));
        while round.status == Status::Running {
            for player in PLAYERS {
                if rng.u32(..4) == 0 {
                    let way = Direction::ALL[rng.usize(..4)];
                    round.turn(player, way);
                }
            }
            let before = round.riders.clone();
            round.step([rng.bool(), rng.bool()]);
            for (old, new) in before.iter().zip(&round.riders) {
                if new.heading != old.heading {
                    assert_ne!(new.heading, old.heading.opposite());
                }
            }
        }
    }
}

#[test]
fn a_crash_into_the_wall_loses_the_round() {
    let mut round = Round::with_riders([
        ((COLUMNS - 1, 5), Direction::Right),
        ((5, 20), Direction::Up),
    ]);
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Won(1));
    assert!(round.riders[0].crashed);
    assert!(!round.riders[1].crashed);
    assert_eq!(round.riders[0].head, (COLUMNS - 1, 5), "the head stays put");
}

#[test]
fn trails_block_both_riders() {
    // Player one runs into player two's trail.
    let mut round = Round::with_riders([((5, 5), Direction::Right), ((20, 20), Direction::Up)]);
    round.lay(1, (6, 5));
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Won(1));
    // Player two runs into player one's trail.
    let mut round = Round::with_riders([((5, 5), Direction::Right), ((20, 20), Direction::Up)]);
    round.lay(0, (20, 19));
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Won(0));
    // A rider runs into its own trail.
    let mut round = Round::with_riders([((5, 5), Direction::Right), ((20, 20), Direction::Up)]);
    round.lay(0, (6, 5));
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Won(1));
    // A rider runs into the path the other laid across its way.
    let mut round = Round::with_riders([((5, 10), Direction::Right), ((10, 5), Direction::Down)]);
    round.lay(1, (10, 6));
    round.lay(1, (10, 7));
    round.lay(1, (10, 8));
    round.lay(1, (10, 9));
    round.lay(1, (10, 10));
    round.lay(1, (10, 11));
    round.riders[1].head = (10, 11);
    round.steer(1, Direction::Right);
    assert_eq!(run_round(&mut round, [false, false], 1_000), Status::Won(1));
    assert_eq!(round.riders[0].head, (9, 10));
}

#[test]
fn a_head_on_into_the_same_cell_is_a_draw() {
    // One empty cell between them: both enter it on the same tick.
    let mut round = Round::with_riders([((10, 10), Direction::Right), ((12, 10), Direction::Left)]);
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Draw);
    assert!(round.riders.iter().all(|r| r.crashed));
    assert_eq!(round.owner((11, 10)), None, "nobody took the cell");
}

#[test]
fn swapping_cells_head_on_is_a_draw() {
    let mut round = Round::with_riders([((10, 10), Direction::Right), ((11, 10), Direction::Left)]);
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Draw);
}

#[test]
fn two_crashes_on_the_same_tick_are_a_draw() {
    let mut round = Round::with_riders([
        ((COLUMNS - 3, 4), Direction::Right),
        ((2, ROWS - 9), Direction::Left),
    ]);
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Draw);
    // Into trails at the same time too.
    let mut round = Round::with_riders([((5, 5), Direction::Right), ((20, 20), Direction::Up)]);
    round.lay(1, (6, 5));
    round.lay(0, (20, 19));
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Draw);
}

#[test]
fn a_rider_a_tick_late_into_the_same_cell_loses_alone() {
    // Player two is a tick behind: player one takes the cell first.
    let mut round = Round::with_riders([((10, 10), Direction::Right), ((12, 10), Direction::Left)]);
    round.riders[0].progress = START_SPEED;
    assert_eq!(run_round(&mut round, [false, false], 100), Status::Won(0));
    assert_eq!(round.owner((11, 10)), Some(0));
}

#[test]
fn speed_rises_slowly_and_stops_at_the_cap() {
    let mut round = Round::with_riders([((0, 0), Direction::Right), ((0, 2), Direction::Right)]);
    assert_eq!(round.speed(), START_SPEED);
    round.ticks = SPEEDUP_TICKS * 10;
    assert_eq!(round.speed(), START_SPEED + 10);
    round.ticks = SPEEDUP_TICKS * (MAX_SPEED - START_SPEED);
    assert_eq!(round.speed(), MAX_SPEED);
    round.ticks = u32::MAX / 2;
    assert_eq!(round.speed(), MAX_SPEED);
    // The cap comes after most of a minute (53 s at 60 ticks a second).
    let ticks_to_cap = SPEEDUP_TICKS * (MAX_SPEED - START_SPEED);
    assert!((45 * 60..=70 * 60).contains(&ticks_to_cap));
}

#[test]
fn even_boosted_at_top_speed_a_rider_moves_at_most_a_cell_a_tick() {
    const { assert!(MAX_SPEED * BOOST_FACTOR < CELL) };
    let mut round = Round::with_riders([((0, 0), Direction::Right), ((0, 29), Direction::Right)]);
    round.ticks = u32::MAX / 2;
    for _ in 0..30 {
        let before = round.riders[0].path.len();
        round.step([true, false]);
        assert!(round.riders[0].path.len() <= before + 1);
    }
}

#[test]
fn boost_doubles_speed_until_the_meter_runs_dry() {
    let mut plain = Round::with_riders([((0, 0), Direction::Right), ((0, 29), Direction::Right)]);
    let mut fast = plain.clone();
    let ticks = BOOST_FULL / BOOST_DRAIN;
    for _ in 0..ticks {
        plain.step([false, false]);
        fast.step([true, false]);
    }
    let (slow, quick) = (plain.riders[0].path.len(), fast.riders[0].path.len());
    assert!(quick >= 2 * slow - 2, "{slow} vs {quick}");
    assert!(fast.riders[0].boosting);
    assert_eq!(fast.riders[0].boost, 0);
    // Dry: holding on does nothing and the meter starts refilling.
    fast.step([true, false]);
    assert!(!fast.riders[0].boosting);
    assert_eq!(fast.riders[0].boost, BOOST_RECHARGE);
    assert_eq!(
        plain.riders[0].boost, BOOST_FULL,
        "the meter never overfills"
    );
}

#[test]
fn a_boost_needs_a_little_charge_to_start() {
    let mut round = Round::with_riders([((0, 0), Direction::Right), ((0, 29), Direction::Right)]);
    round.riders[0].boost = BOOST_MIN - 1;
    round.step([true, false]);
    assert!(!round.riders[0].boosting);
    assert_eq!(round.riders[0].boost, BOOST_MIN);
    round.step([true, false]);
    assert!(round.riders[0].boosting);
    // Once going it runs down to empty.
    while round.riders[0].boosting {
        round.step([true, false]);
    }
    assert!(round.riders[0].boost < BOOST_DRAIN + BOOST_RECHARGE);
    // A full refill takes three seconds.
    let mut ticks = 0;
    while round.riders[0].boost < BOOST_FULL {
        round.step([false, false]);
        ticks += 1;
    }
    assert!((170..=180).contains(&ticks), "{ticks}");
}

#[test]
fn sounds_come_once_per_turn_boost_and_crash() {
    let mut round = Round::with_riders([((5, 5), Direction::Right), ((30, 20), Direction::Left)]);
    round.turn(0, Direction::Down);
    assert!(round.take_sounds().is_empty(), "a turn sounds when taken");
    one_move(&mut round);
    assert_eq!(round.take_sounds(), [Sound::Turn(0)]);
    round.step([false, true]);
    round.step([false, true]);
    assert_eq!(round.take_sounds(), [Sound::Boost(1)]);
    round.riders[0].head = (5, ROWS - 1);
    run_round(&mut round, [false, false], 100);
    let sounds = round.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::Crash).count(), 1);
}

#[test]
fn a_finished_round_stands_still() {
    let mut round = Round::with_riders([((10, 10), Direction::Right), ((11, 10), Direction::Left)]);
    run_round(&mut round, [false, false], 100);
    let done = round.clone();
    round.step([true, true]);
    assert_eq!(round, done);
}

#[test]
fn a_match_goes_to_the_first_to_five_rounds() {
    let mut duel = Duel::new(3, None);
    assert_eq!(duel.round_number, 1);
    let mut rounds = 0;
    while duel.winner().is_none() {
        // Player one turns up into the near top wall; player two drives
        // on towards the far side wall and wins every round.
        duel.turn(0, Direction::Up);
        while duel.step([false, false]).is_none() {}
        rounds += 1;
        if duel.winner().is_none() {
            duel.next_round();
        }
        assert!(rounds < 20);
    }
    assert_eq!(duel.winner(), Some(1));
    assert_eq!(duel.scores, [0, WIN_ROUNDS]);
    assert_eq!(rounds, WIN_ROUNDS);
    assert_eq!(duel.round_number, rounds);
}

#[test]
fn a_draw_scores_nothing() {
    let mut duel = Duel::new(1, None);
    duel.round = Round::with_riders([((10, 10), Direction::Right), ((11, 10), Direction::Left)]);
    let mut result = None;
    while result.is_none() {
        result = duel.step([false, false]);
    }
    assert_eq!(result, Some(Status::Draw));
    assert_eq!(duel.scores, [0, 0]);
    duel.next_round();
    assert_eq!(duel.round.status, Status::Running);
    assert_eq!(duel.round.ticks, 0);
    assert_eq!(duel.round_number, 2);
}

#[test]
fn the_computer_rider_ignores_turns_from_people() {
    let mut duel = Duel::new(1, Some(Level::Hard));
    assert!(duel.is_human(0) && !duel.is_human(1));
    duel.turn(1, Direction::Up);
    assert_eq!(duel.round.riders[1].next_heading(), Direction::Left);
    duel.turn(0, Direction::Up);
    assert_eq!(duel.round.riders[0].next_heading(), Direction::Up);
}

/// A computer against a computer for one round; returns the result.
fn computer_round(seed: u64, levels: [Level; 2]) -> Status {
    let mut duel = Duel::new(seed, Some(levels[1]));
    let mut rng = fastrand::Rng::with_seed(seed ^ 0xabcd);
    let mut boost = false;
    loop {
        if duel.round.will_move(0, boost) {
            let Choice { heading, boost: b } = choose(&duel.round, 0, levels[0], &mut rng);
            duel.round.steer(0, heading);
            boost = b;
        }
        if let Some(result) = duel.step([boost, false]) {
            return result;
        }
    }
}

#[test]
fn a_match_with_one_seed_plays_the_same_every_time() {
    let play = |seed: u64| {
        let mut duel = Duel::new(seed, Some(Level::Medium));
        let mut trace = Vec::new();
        for tick in 0..3_000u32 {
            if tick % 37 == 0 {
                duel.turn(0, Direction::ALL[(tick / 37 % 4) as usize]);
            }
            if duel.step([tick % 200 < 30, false]).is_some() {
                trace.push(duel.round.clone());
                if duel.winner().is_some() {
                    break;
                }
                duel.next_round();
            }
        }
        (trace, duel.scores)
    };
    assert_eq!(play(42), play(42));
    assert_ne!(play(42), play(43));
    for levels in [[Level::Easy, Level::Hard], [Level::Medium, Level::Medium]] {
        assert_eq!(computer_round(9, levels), computer_round(9, levels));
    }
}

#[test]
fn the_computer_never_turns_into_a_crash_while_a_way_out_exists() {
    for level in Level::ALL {
        for seed in 0..60 {
            let mut duel = Duel::new(seed, Some(level));
            let mut rng = fastrand::Rng::with_seed(seed);
            while duel.round.status == Status::Running {
                // A random human, to make all sorts of boards.
                if rng.u32(..6) == 0 {
                    duel.turn(0, Direction::ALL[rng.usize(..4)]);
                }
                let me = duel.round.riders[1].clone();
                let escape = [me.heading, me.heading.left(), me.heading.right()]
                    .into_iter()
                    .any(|way| duel.round.is_free(next_cell(me.head, way)));
                duel.step([false, false]);
                let now = &duel.round.riders[1];
                if now.crashed && escape {
                    // Only a head-on with the other rider is allowed: it
                    // took a free cell the other rider took too.
                    let other = &duel.round.riders[0];
                    let into = next_cell(me.head, now.heading);
                    assert!(
                        other.crashed && next_cell(other.head, other.heading) == into
                            || other.head == into,
                        "{level:?} seed {seed}: crashed at {:?} going {:?} with a way out",
                        me.head,
                        now.heading
                    );
                }
            }
        }
    }
}

#[test]
fn the_computer_takes_the_only_way_out() {
    let mut rng = fastrand::Rng::with_seed(1);
    for level in Level::ALL {
        for _ in 0..50 {
            // A wall ahead and a trail to its left: only a right turn lives.
            let mut round =
                Round::with_riders([((20, 20), Direction::Up), ((10, 10), Direction::Right)]);
            round.lay(0, (11, 10));
            round.lay(0, (10, 9));
            let choice = choose(&round, 1, level, &mut rng);
            assert_eq!(choice.heading, Direction::Down, "{level:?}");
            // In a corner going up the left side: only right.
            let round = Round::with_riders([((20, 20), Direction::Up), ((0, 0), Direction::Up)]);
            assert_eq!(choose(&round, 1, level, &mut rng).heading, Direction::Right);
        }
    }
}

#[test]
fn the_computer_picks_the_bigger_room() {
    // The computer is in a gap of a wall of trail along row 15 with a
    // trail ahead: up leads into row 14 alone (40 cells), down into rows
    // 16 and 17 (80 cells), walled off from the rest at row 18.
    let mut round = Round::with_riders([((20, 25), Direction::Up), ((10, 15), Direction::Right)]);
    for x in 0..COLUMNS {
        round.lay(0, (x, 13));
        round.lay(0, (x, 18));
        if x != 10 {
            round.lay(0, (x, 15));
        }
    }
    assert_eq!(room(&round, (10, 14), usize::MAX), 40);
    assert_eq!(room(&round, (10, 16), usize::MAX), 80);
    let mut rng = fastrand::Rng::with_seed(5);
    for level in [Level::Medium, Level::Hard] {
        for _ in 0..30 {
            let choice = choose(&round, 1, level, &mut rng);
            if level == Level::Hard {
                assert_eq!(choice.heading, Direction::Down, "{level:?}");
            } else {
                // Medium wanders now and then, but never into the wall.
                assert_ne!(choice.heading, Direction::Right);
            }
        }
        let downs = (0..100)
            .filter(|_| choose(&round, 1, level, &mut rng).heading == Direction::Down)
            .count();
        assert!(downs >= 90, "{level:?}: {downs}");
    }
}

#[test]
fn room_counts_free_cells_up_to_the_cap() {
    let round = Round::with_riders([
        ((0, 0), Direction::Right),
        ((COLUMNS - 1, ROWS - 1), Direction::Left),
    ]);
    assert_eq!(
        room(&round, (5, 5), usize::MAX),
        (COLUMNS * ROWS - 2) as usize
    );
    assert_eq!(room(&round, (5, 5), 30), 30);
    assert_eq!(room(&round, (0, 0), 30), 0, "a trail cell has no room");
    assert_eq!(room(&round, (-1, 0), 30), 0, "nor has a wall");
}

#[test]
fn harder_computers_win_more() {
    let mut wins = [0, 0];
    for seed in 0..40 {
        if let Status::Won(player) = computer_round(seed, [Level::Easy, Level::Hard]) {
            wins[player] += 1;
        }
    }
    assert!(
        wins[1] > 2 * wins[0],
        "easy {} vs hard {}",
        wins[0],
        wins[1]
    );
}

#[test]
fn turns_are_quarter_turns() {
    for way in Direction::ALL {
        assert_eq!(way.left().right(), way);
        assert_eq!(way.left().left(), way.opposite());
        assert_ne!(way.left(), way.opposite());
        let (x, y) = way.delta();
        let (lx, ly) = way.left().delta();
        assert_eq!(x * lx + y * ly, 0);
    }
    // On screen (y down), left of right is up.
    assert_eq!(Direction::Right.left(), Direction::Up);
}
