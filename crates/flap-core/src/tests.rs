use super::*;

/// The fastest a player is assumed to tap: one flap every this many steps
/// (7.5 a second). Every reachability proof below holds at this pace.
const FLAP_PACE: u32 = 8;

/// A run in flight with one column, placed by the test, far away.
fn flying() -> Run {
    let mut run = Run::new(1);
    run.flap();
    run.take_sounds();
    run.flyer.vy = 0.0;
    run.columns = vec![Column {
        x: 1000.0,
        gap_y: START_Y,
        gap: START_GAP,
        passed: false,
    }];
    run
}

/// Step until something happens, at most `limit` steps.
fn until_event(run: &mut Run, limit: u32) -> Event {
    for _ in 0..limit {
        let event = run.step();
        if event != Event::Nothing {
            return event;
        }
    }
    Event::Nothing
}

#[test]
fn the_bat_bobs_in_place_until_the_first_flap() {
    let mut run = Run::new(3);
    let columns = run.columns.clone();
    let mut heights = Vec::new();
    for _ in 0..BOB_STEPS * 3 {
        assert_eq!(run.step(), Event::Nothing);
        heights.push(run.flyer.y);
    }
    assert_eq!(run.state, State::Ready);
    assert_eq!(run.columns, columns, "nothing comes until the first flap");
    let (low, high) = heights
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &y| (lo.min(y), hi.max(y)));
    assert!(high - low > BOB_HEIGHT, "it bobs");
    assert!(high - low <= 2.0 * BOB_HEIGHT + 0.01, "in place");
    assert!(run.scroll > 0.0, "the ground scrolls");
    assert!(run.take_sounds().is_empty());
    run.flap();
    assert_eq!(run.state, State::Flying);
    assert_eq!(run.flyer.vy, -FLAP_SPEED);
    assert_eq!(run.take_sounds(), [Sound::Flap]);
}

#[test]
fn gravity_pulls_down_to_the_fall_cap() {
    let mut run = flying();
    let y = run.flyer.y;
    run.step();
    assert_eq!(run.flyer.vy, GRAVITY);
    assert_eq!(run.flyer.y, y + GRAVITY);
    for _ in 0..100 {
        run.flyer.y = START_Y; // keep it in the air
        run.step();
    }
    assert_eq!(run.flyer.vy, MAX_FALL, "falling is capped");
}

#[test]
fn a_flap_rises_about_26_px_whatever_the_bat_was_doing() {
    for vy in [-2.0, 0.0, MAX_FALL] {
        let mut run = flying();
        run.flyer.vy = vy;
        run.flap();
        let start = run.flyer.y;
        let mut top = start;
        while run.flyer.vy < 0.0 || run.flyer.y < start {
            run.step();
            top = top.min(run.flyer.y);
        }
        let rise = start - top;
        assert!((24.0..28.0).contains(&rise), "rise {rise} from vy {vy}");
    }
}

#[test]
fn flaps_sound_once_each_and_not_after_a_hit() {
    let mut run = flying();
    run.flap();
    run.flap();
    assert_eq!(run.take_sounds(), [Sound::Flap, Sound::Flap]);
    run.flyer.y = CEILING + FLYER_RADIUS + 0.1;
    run.flyer.vy = -1.0;
    assert_eq!(run.step(), Event::Hit);
    run.take_sounds();
    run.flap();
    assert!(run.take_sounds().is_empty());
    assert!(run.flyer.vy >= 0.0, "no flap once hit");
}

#[test]
fn touching_the_ceiling_ends_the_run_with_a_fall() {
    let mut run = flying();
    run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
    run.flap();
    assert_eq!(run.step(), Event::Hit);
    assert_eq!(run.state, State::Falling);
    assert_eq!(run.take_sounds(), [Sound::Flap, Sound::Hit]);
    assert_eq!(until_event(&mut run, 200), Event::Over);
    assert_eq!(run.flyer.y, GROUND - FLYER_RADIUS, "it lies on the ground");
    assert!(run.take_sounds().is_empty(), "one hit sound");
}

#[test]
fn touching_the_ground_ends_the_run_after_a_rest() {
    let mut run = flying();
    run.flyer.y = GROUND - FLYER_RADIUS - 1.0;
    run.flyer.vy = 2.0;
    assert_eq!(run.step(), Event::Hit);
    assert_eq!(run.state, State::Down(DOWN_STEPS));
    assert_eq!(run.take_sounds(), [Sound::Hit]);
    for _ in 1..DOWN_STEPS {
        assert_eq!(run.step(), Event::Nothing);
    }
    assert_eq!(run.step(), Event::Over);
    assert_eq!(run.state, State::Over);
    assert_eq!(run.step(), Event::Nothing);
}

#[test]
fn a_column_is_stone_above_and_below_its_gap_only() {
    let column = Column {
        x: 100.0,
        gap_y: 150.0,
        gap: 80.0,
        passed: false,
    };
    let r = FLYER_RADIUS;
    // In the middle of the gap, and just clear of each edge.
    assert!(!column.touches(110.0, 150.0, r));
    assert!(!column.touches(110.0, 110.0 + r + 0.1, r));
    assert!(!column.touches(110.0, 190.0 - r - 0.1, r));
    // Grazing an edge, inside the stone, beside it.
    assert!(column.touches(110.0, 110.0 + r - 0.5, r));
    assert!(column.touches(110.0, 190.0 - r + 0.5, r));
    assert!(column.touches(110.0, 60.0, r));
    assert!(column.touches(100.0 - r + 0.5, 60.0, r));
    assert!(!column.touches(100.0 - r - 0.1, 60.0, r));
    assert!(!column.touches(126.0 + r + 0.1, 250.0, r));
    // A corner touches only within the radius.
    assert!(column.touches(98.0, 108.0, r));
    assert!(!column.touches(96.0, 114.0, r));
}

#[test]
fn flying_into_a_column_hits_it_and_the_bat_drops() {
    let mut run = flying();
    run.columns[0] = Column {
        x: FLYER_X + FLYER_RADIUS + 1.0,
        gap_y: START_Y - 80.0,
        gap: START_GAP,
        passed: false,
    };
    run.flyer.vy = -FLAP_SPEED;
    assert_eq!(until_event(&mut run, 10), Event::Hit);
    assert_eq!(run.state, State::Falling);
    assert!(run.flyer.vy >= 0.0, "it stops rising");
    assert_eq!(run.take_sounds(), [Sound::Hit]);
    // The columns stop while it falls.
    let x = run.columns[0].x;
    run.step();
    assert_eq!(run.columns[0].x, x);
}

#[test]
fn the_bat_cannot_slip_past_a_column_edge_at_full_fall() {
    // Falling at full speed onto the lower part of a column, from every
    // fraction of a pixel above it: it never ends up inside the stone.
    for i in 0..40 {
        let mut run = flying();
        run.columns[0] = Column {
            x: FLYER_X - 10.0,
            gap_y: 150.0,
            gap: START_GAP,
            passed: false,
        };
        run.flyer.vy = MAX_FALL;
        run.flyer.y = run.columns[0].gap_bottom() - 30.0 + i as f32 * 0.1;
        assert_eq!(until_event(&mut run, 20), Event::Hit);
        let bottom = run.columns[0].gap_bottom();
        assert!(run.flyer.y + FLYER_RADIUS - bottom < MAX_SUBSTEP, "{i}");
    }
}

#[test]
fn passing_a_column_scores_one_point_once() {
    let mut run = flying();
    run.columns[0] = Column {
        x: FLYER_X - COLUMN_WIDTH + 0.5,
        gap_y: START_Y,
        gap: START_GAP,
        passed: false,
    };
    run.flyer.vy = -1.0;
    assert_eq!(run.step(), Event::Point);
    assert_eq!(run.score, 1);
    assert!(run.columns[0].passed);
    assert_eq!(run.take_sounds(), [Sound::Point]);
    run.flyer.vy = -1.0;
    assert_eq!(run.step(), Event::Nothing);
    assert_eq!(run.score, 1);
}

#[test]
fn columns_come_in_evenly_spaced_and_leave_off_the_left() {
    let mut run = Run::new(9);
    run.flap();
    for _ in 0..2000 {
        run.flyer.y = START_Y;
        run.flyer.vy = 0.0;
        // Keep it alive: move every gap onto the bat.
        for column in &mut run.columns {
            column.gap_y = START_Y;
        }
        assert_ne!(run.step(), Event::Hit);
        for pair in run.columns.windows(2) {
            assert!((pair[1].x - pair[0].x - SPACING).abs() < 0.01);
        }
        let first = run.columns[0];
        assert!(first.x + COLUMN_WIDTH > 0.0, "gone once off screen");
        let last = run.columns.last().unwrap();
        assert!(last.x >= WIDTH, "made off screen");
        assert!(run.columns.len() <= 4);
    }
    assert!(run.score >= 25, "score {}", run.score);
}

#[test]
fn difficulty_ramps_slowly_and_stops_at_fair_limits() {
    assert_eq!(speed(0), START_SPEED);
    assert_eq!(gap(0), START_GAP);
    assert!(speed(10) > speed(5) && gap(10) < gap(5));
    assert!((speed(30) - MAX_SPEED).abs() < 0.001);
    assert_eq!(speed(1000), MAX_SPEED);
    assert_eq!(gap(24), MIN_GAP);
    assert_eq!(gap(1000), MIN_GAP);
    for score in 0..100 {
        assert!(speed(score + 1) >= speed(score));
        assert!(gap(score + 1) <= gap(score));
        assert!(speed(score + 1) - speed(score) <= 0.021, "slow");
        assert!(gap(score) - gap(score + 1) <= GAP_STEP);
    }
    // The ramp reaches play: a column made at a higher score is narrower,
    // and the columns move faster.
    let mut run = flying();
    run.score = 10;
    run.columns[0].x = WIDTH;
    run.step();
    assert_eq!(run.columns.last().unwrap().gap, gap(10));
    assert!((run.columns[0].x - (WIDTH - speed(10))).abs() < 0.001);
}

#[test]
fn the_same_seed_gives_the_same_columns() {
    let gaps = |seed: u64| {
        let mut course = Course::new(seed);
        (0..50).map(|_| course.next(START_GAP)).collect::<Vec<_>>()
    };
    assert_eq!(gaps(5), gaps(5));
    assert_ne!(gaps(5), gaps(6));
}

#[test]
fn every_gap_is_in_bounds_and_close_to_the_last() {
    for seed in 0..500 {
        let mut course = Course::new(seed);
        let mut last = START_Y;
        for i in 0..300 {
            // Gaps shrinking as they would in play, then at the minimum.
            let gap = gap(i);
            let centre = course.next(gap);
            let (low, high) = gap_bounds(gap);
            assert!((low..=high).contains(&centre), "seed {seed} gap {i}");
            assert!(centre - gap / 2.0 >= CEILING + EDGE_MARGIN);
            assert!(centre + gap / 2.0 <= GROUND - EDGE_MARGIN);
            assert!((centre - last).abs() <= MAX_SHIFT + 0.001, "seed {seed}");
            last = centre;
        }
    }
}

/// Steps between the bat's back clearing a column and its front reaching
/// the next, at `speed`.
fn steps_between_columns(speed: f32) -> u32 {
    ((SPACING - COLUMN_WIDTH - 2.0 * FLYER_RADIUS) / speed) as u32
}

#[test]
fn a_paced_flyer_can_climb_or_drop_a_full_shift_between_columns() {
    let steps = steps_between_columns(MAX_SPEED);
    assert_eq!(steps, 40);
    // Climbing: flap every FLAP_PACE steps from a standstill.
    let mut flyer = Flyer { y: 0.0, vy: 0.0 };
    for i in 0..steps {
        if i.is_multiple_of(FLAP_PACE) {
            flyer.flap();
        }
        flyer.y += flyer.fall();
    }
    assert!(-flyer.y > MAX_SHIFT, "climbs {}", -flyer.y);
    // Dropping: no flaps from a standstill.
    let mut flyer = Flyer { y: 0.0, vy: 0.0 };
    for _ in 0..steps {
        flyer.y += flyer.fall();
    }
    assert!(flyer.y > 1.5 * MAX_SHIFT, "drops {}", flyer.y);
}

/// Plays `run` like a player who taps at most every [`FLAP_PACE`] steps:
/// it aims a little under the centre of the gap ahead (a flap rises 26 px,
/// so it swings around the centre), leaning towards the gap after it, and
/// flaps whenever it sinks below that. Returns the score, or panics on
/// any hit.
fn autopilot(run: &mut Run, points: u32) -> u32 {
    run.flap();
    let mut since = 0;
    while run.score < points {
        let column = run.next_column().copied().expect("a column ahead");
        let after = run
            .columns
            .iter()
            .find(|c| c.x > column.x)
            .map_or(column.gap_y, |c| c.gap_y);
        let lean = (after - column.gap_y) / MAX_SHIFT * column.gap / 5.0;
        let target = column.gap_y + column.gap / 6.0 + lean;
        since += 1;
        if since >= FLAP_PACE && run.flyer.y > target {
            run.flap();
            since = 0;
        }
        let event = run.step();
        assert_ne!(
            event,
            Event::Hit,
            "seed {} hit at score {}: bat {:?}, column {:?}",
            run.seed,
            run.score,
            run.flyer,
            column
        );
    }
    run.score
}

#[test]
fn a_paced_player_can_pass_every_gap_from_the_start() {
    for seed in 0..200 {
        let mut run = Run::new(seed);
        assert_eq!(autopilot(&mut run, 150), 150);
    }
}

#[test]
fn a_paced_player_can_pass_every_gap_at_the_hardest() {
    for seed in 1000..1200 {
        let mut run = Run::new(seed);
        // Start at the hardest: narrowest gaps, fastest columns.
        run.score = 40;
        let gap = gap(40);
        run.columns[0].gap = gap;
        run.columns[0].gap_y = run.columns[0]
            .gap_y
            .clamp(gap_bounds(gap).0, gap_bounds(gap).1);
        assert_eq!(speed(run.score), MAX_SPEED);
        assert_eq!(autopilot(&mut run, 340), 340);
    }
}

#[test]
fn the_worst_shifts_happen_and_are_still_passed() {
    // The proofs above are only worth something if the course really
    // makes big jumps up and down at the hardest.
    let mut course = Course::new(77);
    let mut last = START_Y;
    let (mut up, mut down) = (0.0f32, 0.0f32);
    for _ in 0..2000 {
        let centre = course.next(MIN_GAP);
        up = up.max(last - centre);
        down = down.max(centre - last);
        last = centre;
    }
    assert!(
        up > 0.9 * MAX_SHIFT && down > 0.9 * MAX_SHIFT,
        "{up} {down}"
    );
}
