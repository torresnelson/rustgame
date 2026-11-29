//! Rules tests: jumps, ducking, the ground, collisions, gems, the speed
//! ramp, scoring and a course that can always be cleared.

use super::*;

const NOTHING: Controls = Controls {
    jump: false,
    duck: false,
};
const HOLD: Controls = Controls {
    jump: true,
    duck: false,
};
const DUCK: Controls = Controls {
    jump: false,
    duck: true,
};

/// A run with nothing in the way for as long as a test needs.
fn open_run() -> Run {
    let mut run = Run::new(1);
    run.course.obstacles.clear();
    run.course.gems.clear();
    run.course.next_x = f32::MAX;
    run
}

/// Step `n` times, failing on a crash.
fn steps(run: &mut Run, controls: Controls, n: u32) {
    for _ in 0..n {
        assert_eq!(run.step(controls), Event::Nothing, "crashed");
    }
}

/// Jump and keep `controls` until back on the ground: the steps in the air
/// and the highest the feet got.
fn jump(run: &mut Run, controls: Controls) -> (u32, f32) {
    run.press_jump();
    run.step(controls);
    assert!(!run.runner.on_ground, "took off");
    let mut airtime = 1;
    let mut apex = GROUND_Y - run.runner.y;
    while !run.runner.on_ground {
        assert_eq!(run.step(controls), Event::Nothing);
        airtime += 1;
        apex = apex.max(GROUND_Y - run.runner.y);
    }
    (airtime, apex)
}

fn block(x: f32, (w, h): (f32, f32)) -> Obstacle {
    Obstacle {
        kind: Kind::Block,
        x,
        w,
        h,
    }
}

fn gap(x: f32, w: f32) -> Obstacle {
    Obstacle {
        kind: Kind::Gap,
        x,
        w,
        h: 0.0,
    }
}

fn flyer(x: f32) -> Obstacle {
    Obstacle {
        kind: Kind::Flyer,
        x,
        w: FLYER_W,
        h: FLYER_H,
    }
}

#[test]
fn a_tap_hops_low_and_short() {
    let mut run = open_run();
    let (airtime, apex) = jump(&mut run, NOTHING);
    assert!((22..=26).contains(&airtime), "{airtime} steps");
    assert!((29.0..=34.0).contains(&apex), "{apex} px");
    assert_eq!(run.take_sounds(), [Sound::Jump, Sound::Land]);
}

#[test]
fn holding_the_jump_goes_higher_up_to_a_cap() {
    let mut run = open_run();
    let (tap_time, tap) = jump(&mut run, NOTHING);
    let (full_time, full) = jump(&mut run, HOLD);
    assert!((62.0..=72.0).contains(&full), "{full} px");
    assert!((35..=41).contains(&full_time), "{full_time} steps");
    assert!(full > 2.0 * tap && full_time > tap_time);
    // Halfway is in between.
    let half = jump_path(HOLD_STEPS / 2);
    let half_apex = half.iter().copied().fold(0.0, f32::max);
    assert!(tap < half_apex && half_apex < full, "{half_apex}");
    // Holding longer than the cap changes nothing.
    assert_eq!(jump_path(HOLD_STEPS), jump_path(1000));
    assert_ne!(jump_path(HOLD_STEPS - 1), jump_path(HOLD_STEPS));
}

#[test]
fn letting_go_ends_the_boost_for_that_jump() {
    let mut run = open_run();
    run.press_jump();
    steps(&mut run, HOLD, 3);
    run.step(NOTHING);
    // Holding again does not bring the boost back.
    let mut again = run.clone();
    let mut released = run.clone();
    for _ in 0..10 {
        again.step(HOLD);
        released.step(NOTHING);
    }
    assert_eq!(again.runner.y, released.runner.y);
}

#[test]
fn gravity_pulls_harder_each_step_and_caps_the_fall() {
    let mut run = open_run();
    run.runner.on_ground = false;
    run.runner.y = -5000.0;
    run.step(NOTHING);
    assert_eq!(run.runner.vy, GRAVITY);
    run.step(NOTHING);
    assert_eq!(run.runner.vy, 2.0 * GRAVITY);
    steps(&mut run, NOTHING, 100);
    assert_eq!(run.runner.vy, MAX_FALL);
}

#[test]
fn no_jump_in_the_air_but_a_late_press_jumps_on_landing() {
    let mut run = open_run();
    run.press_jump();
    run.step(NOTHING);
    // Pressed again near the top: too early to keep.
    steps(&mut run, NOTHING, 5);
    run.press_jump();
    while !run.runner.on_ground {
        run.step(NOTHING);
    }
    steps(&mut run, NOTHING, 2);
    assert!(run.runner.on_ground, "no second jump");
    // Pressed just before landing: it jumps as soon as it lands.
    run.press_jump();
    run.step(NOTHING);
    while run.runner.vy < 0.0 || run.runner.y < GROUND_Y - 10.0 {
        run.step(NOTHING);
    }
    run.press_jump();
    while !run.runner.on_ground {
        run.step(NOTHING);
    }
    run.step(NOTHING);
    assert!(!run.runner.on_ground, "jumped on landing");
}

#[test]
fn ducking_shrinks_the_runner_and_sounds_once() {
    let mut run = open_run();
    assert_eq!(run.runner.height(), STAND_H);
    steps(&mut run, DUCK, 5);
    assert!(run.runner.ducking);
    assert_eq!(run.runner.height(), DUCK_H);
    assert_eq!(run.take_sounds(), [Sound::Duck]);
    run.step(NOTHING);
    assert!(!run.runner.ducking);
}

#[test]
fn ducking_in_the_air_drops_faster() {
    let mut run = open_run();
    let (normal, _) = jump(&mut run, NOTHING);
    run.press_jump();
    steps(&mut run, NOTHING, 3);
    let mut airtime = 3;
    while !run.runner.on_ground {
        run.step(DUCK);
        airtime += 1;
    }
    assert!(airtime + 5 < normal, "{airtime} vs {normal}");
    // Ducking also cuts a held jump short.
    let (diving, _) = jump(
        &mut run,
        Controls {
            jump: true,
            duck: true,
        },
    );
    assert!(diving < normal);
}

#[test]
fn a_flyer_hits_a_standing_runner_and_misses_a_ducking_one() {
    let mut run = open_run();
    run.course.obstacles.push(flyer(60.0));
    for _ in 0..40 {
        assert_eq!(run.step(DUCK), Event::Nothing);
    }
    assert!(run.runner.x > 60.0 + FLYER_W, "passed under");

    let mut run = open_run();
    run.course.obstacles.push(flyer(60.0));
    let crashed = (0..40).any(|_| run.step(NOTHING) == Event::Crashed(Cause::Hit));
    assert!(crashed);
    assert_eq!(run.state, State::Down(DOWN_STEPS, Cause::Hit));
    assert!(run.take_sounds().contains(&Sound::Hit));
}

#[test]
fn running_into_a_block_ends_the_run_and_jumping_it_does_not() {
    let mut run = open_run();
    run.course.obstacles.push(block(40.0, BLOCKS[0]));
    let crashed = (0..30).any(|_| run.step(NOTHING) == Event::Crashed(Cause::Hit));
    assert!(crashed);
    // Nothing moves after a crash, then the run is over.
    let x = run.runner.x;
    for _ in 1..DOWN_STEPS {
        assert_eq!(run.step(HOLD), Event::Nothing);
    }
    assert_eq!(run.runner.x, x);
    assert_eq!(run.step(NOTHING), Event::Over);
    assert_eq!(run.state, State::Over);
    assert_eq!(run.step(NOTHING), Event::Nothing);

    let mut run = open_run();
    run.course.obstacles.push(block(40.0, BLOCKS[0]));
    run.press_jump();
    steps(&mut run, NOTHING, 40);
}

#[test]
fn landing_on_a_block_is_a_hit_too() {
    let mut run = open_run();
    run.course.obstacles.push(block(60.0, (60.0, 20.0)));
    run.press_jump();
    let crashed = (0..60).any(|_| run.step(HOLD) == Event::Crashed(Cause::Hit));
    assert!(crashed);
}

#[test]
fn running_off_into_a_gap_falls_and_a_jump_crosses_it() {
    let mut run = open_run();
    run.course.obstacles.push(gap(30.0, 40.0));
    let fell = (0..30).any(|_| run.step(NOTHING) == Event::Crashed(Cause::Fell));
    assert!(fell);
    assert!(run.take_sounds().contains(&Sound::Fall));
    // The runner keeps falling while the crash shows.
    let y = run.runner.y;
    run.step(NOTHING);
    assert!(run.runner.y > y);

    let mut run = open_run();
    run.course.obstacles.push(gap(30.0, 40.0));
    run.press_jump();
    steps(&mut run, NOTHING, 40);
    assert!(run.runner.on_ground);
}

#[test]
fn a_toe_on_the_ground_is_enough() {
    let mut run = open_run();
    // Only the last pixel of the feet is over ground: still standing.
    run.course.obstacles.push(gap(1.0, 40.0));
    assert!(run.supported());
    run.runner.x = 1.0;
    assert!(!run.supported());
    // A landing with the front pixel over the far side holds.
    let mut run = open_run();
    run.runner.x = 41.0 - RUNNER_W - START_SPEED;
    run.runner.on_ground = false;
    run.runner.y = GROUND_Y - 1.0;
    run.runner.vy = 2.0;
    run.course.obstacles.push(gap(0.0, 40.0));
    assert_eq!(run.step(NOTHING), Event::Nothing);
    assert!(run.runner.on_ground);
}

#[test]
fn gems_score_once_and_sound() {
    let mut run = open_run();
    run.course.gems.push(Gem {
        x: 40.0,
        y: GROUND_Y - 6.0,
    });
    run.course.gems.push(Gem {
        x: 48.0,
        y: GROUND_Y - 6.0,
    });
    // One out of reach overhead.
    run.course.gems.push(Gem {
        x: 60.0,
        y: GROUND_Y - 40.0,
    });
    steps(&mut run, NOTHING, 30);
    assert_eq!(run.gems, 2);
    assert_eq!(run.course.gems.len(), 1);
    let gem_sounds = run
        .take_sounds()
        .iter()
        .filter(|&&s| s == Sound::Gem)
        .count();
    assert!((1..=2).contains(&gem_sounds));
    assert_eq!(run.score(), run.metres() + 2 * GEM_POINTS);
}

#[test]
fn the_speed_ramps_up_with_distance_to_a_cap() {
    assert_eq!(speed_at(0.0), START_SPEED);
    assert_eq!(speed_at(-10.0), START_SPEED);
    assert!((speed_at(RAMP_DISTANCE / 2.0) - 4.5).abs() < 1e-3);
    assert_eq!(speed_at(RAMP_DISTANCE), MAX_SPEED);
    assert_eq!(speed_at(1e9), MAX_SPEED);
    let mut last = 0.0;
    for i in 0..400 {
        let speed = speed_at(i as f32 * 100.0);
        assert!(speed >= last);
        last = speed;
    }
    // Top speed comes between two and three minutes in.
    let mut run = open_run();
    let mut steps_taken = 0;
    while run.speed() < MAX_SPEED {
        run.step(NOTHING);
        steps_taken += 1;
    }
    assert!((120 * 60..180 * 60).contains(&steps_taken), "{steps_taken}");
}

#[test]
fn the_score_is_metres_plus_gems_and_ticks_every_hundred() {
    let mut run = open_run();
    let mut ticks = 0;
    while run.metres() < 350 {
        run.step(NOTHING);
        ticks += run
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Tick)
            .count();
    }
    assert_eq!(ticks, 3);
    assert_eq!(run.metres(), (run.runner.x / PX_PER_METRE) as u32);
    run.gems = 4;
    assert_eq!(run.score(), run.metres() + 40);
}

/// Every pattern of `seed`'s course up to `x`.
fn course(seed: u64, x: f32) -> Course {
    let mut course = Course::new(seed);
    course.extend_to(x);
    course
}

#[test]
fn the_same_seed_makes_the_same_course() {
    assert_eq!(course(5, 20_000.0).obstacles, course(5, 20_000.0).obstacles);
    assert_eq!(course(5, 20_000.0).gems, course(5, 20_000.0).gems);
    assert_ne!(course(5, 20_000.0).obstacles, course(6, 20_000.0).obstacles);
    // The run makes it as it goes, with the same result.
    let apex = full_apex_steps() as f32;
    let mut run = Run::new(5);
    let made = course(5, 20_000.0);
    let mut seen = 0;
    for _ in 0..2000 {
        let controls = autopilot(&mut run, apex);
        assert_eq!(run.step(controls), Event::Nothing);
        for o in &run.course.obstacles {
            assert!(made.obstacles.contains(o), "{o:?}");
        }
        seen = seen.max(run.course.obstacles.len());
    }
    assert!(seen > 0);
}

#[test]
fn courses_start_easy_and_use_every_kind() {
    for seed in 0..50 {
        let course = course(seed, 60_000.0);
        assert!(course.obstacles[0].x >= FIRST_X);
        for o in &course.obstacles {
            match o.kind {
                Kind::Block => {
                    let size = (o.w, o.h);
                    assert!(BLOCKS.contains(&size), "{o:?}");
                    if o.x < EASY_UNTIL {
                        assert!(BLOCKS[..2].contains(&size), "{o:?}");
                    }
                }
                Kind::Gap => {
                    let speed = speed_at(o.x);
                    let longest = if o.x < EASY_UNTIL {
                        EASY_GAP_FLIGHT
                    } else {
                        MAX_GAP_FLIGHT_END
                    };
                    assert!(o.w >= speed * MIN_GAP_FLIGHT - 1.0, "{o:?}");
                    assert!(o.w <= speed * longest + 1.0, "{o:?}");
                }
                Kind::Flyer => assert!(o.x >= EASY_UNTIL, "{o:?}"),
            }
        }
        for kind in [Kind::Block, Kind::Gap, Kind::Flyer] {
            assert!(course.obstacles.iter().any(|o| o.kind == kind));
        }
        assert!(!course.gems.is_empty());
    }
}

#[test]
fn obstacles_keep_their_spacing_and_gems_stay_clear_of_them() {
    for seed in 0..50 {
        let course = course(seed, 60_000.0);
        for pair in course.obstacles.windows(2) {
            let room = pair[1].x - pair[0].end();
            let need = speed_at(pair[0].end()) * MIN_SPACING_STEPS;
            assert!(room >= need - 0.01, "{pair:?}");
        }
        for gem in &course.gems {
            for o in course.obstacles.iter().filter_map(Obstacle::bounds) {
                assert!(!gem.bounds().overlaps(&o), "{gem:?} in {o:?}");
            }
        }
    }
}

/// Steps from take-off to the highest point of a full jump.
fn full_apex_steps() -> usize {
    let path = jump_path(HOLD_STEPS);
    let top = path.iter().copied().fold(0.0, f32::max);
    path.iter().position(|&h| h == top).unwrap() + 1
}

#[test]
fn a_full_jump_clears_every_block_at_every_speed() {
    let path = jump_path(HOLD_STEPS);
    for &(w, h) in &BLOCKS {
        // Steps with the feet (less the inset) over the block's top.
        let over = path.iter().filter(|&&y| y >= h - HIT_INSET).count();
        let mut speed = START_SPEED;
        while speed <= MAX_SPEED {
            // The feet must pass the block's width plus their own.
            let reach = speed * (over as f32 - 1.0);
            assert!(reach >= w + RUNNER_W, "{w}x{h} at {speed}: {reach}");
            speed += 0.25;
        }
    }
    // A tap clears the low blocks of the early course.
    let tap = jump_path(0);
    for &(w, h) in &BLOCKS[..2] {
        let over = tap.iter().filter(|&&y| y >= h - HIT_INSET).count();
        assert!(START_SPEED * (over as f32 - 1.0) >= w + RUNNER_W, "{w}x{h}");
    }
}

#[test]
fn a_full_jump_flies_over_the_widest_gap_with_room_to_spare() {
    let airtime = jump_path(HOLD_STEPS).len() as f32;
    // Taking off with the back pixel on the near edge, the front pixel
    // must be past the far edge when the feet come down.
    assert!(airtime >= MAX_GAP_FLIGHT_END + 8.0, "{airtime}");
    let tap = jump_path(0).len() as f32;
    assert!(tap >= EASY_GAP_FLIGHT + 8.0, "{tap}");
}

#[test]
fn the_spacing_fits_a_full_jump_and_a_landing() {
    let airtime = jump_path(HOLD_STEPS).len() as f32;
    assert!(MIN_SPACING_STEPS >= airtime + LAND_STEPS, "{airtime}");
    const { assert!(MAX_SPACING_END > MIN_SPACING_STEPS) };
}

/// What a player who only looks ahead does: duck when a flyer is near,
/// jump with a full hold when the next block or gap is half a jump away.
fn autopilot(run: &mut Run, apex_steps: f32) -> Controls {
    let runner = run.runner;
    let next = run
        .course
        .obstacles
        .iter()
        .find(|o| o.end() > runner.x)
        .copied();
    let Some(next) = next else {
        return HOLD;
    };
    let ahead = next.x + next.w / 2.0 - (runner.x + RUNNER_W / 2.0);
    match next.kind {
        Kind::Flyer => Controls {
            jump: false,
            duck: next.x - (runner.x + RUNNER_W) < run.speed() * 30.0,
        },
        _ => {
            if runner.on_ground && ahead <= run.speed() * apex_steps {
                run.press_jump();
            }
            HOLD
        }
    }
}

#[test]
fn every_course_can_be_cleared_past_top_speed() {
    let apex = full_apex_steps() as f32;
    for seed in 0..20 {
        let mut run = Run::new(seed);
        let mut cleared = 0;
        while run.runner.x < RAMP_DISTANCE + 20_000.0 {
            let controls = autopilot(&mut run, apex);
            let before = run.course.obstacles.first().copied();
            let event = run.step(controls);
            assert_eq!(
                event,
                Event::Nothing,
                "seed {seed} at x {}: {:?}",
                run.runner.x,
                run.course.obstacles.iter().find(|o| o.end() > run.runner.x)
            );
            if run.course.obstacles.first().copied() != before {
                cleared += 1;
            }
        }
        assert_eq!(run.speed(), MAX_SPEED);
        assert!(cleared > 100, "seed {seed}: {cleared}");
        assert!(run.gems > 0);
    }
}

#[test]
fn the_course_ahead_is_made_and_the_course_behind_dropped() {
    let apex = full_apex_steps() as f32;
    let mut run = Run::new(3);
    for _ in 0..3000 {
        let controls = autopilot(&mut run, apex);
        run.step(controls);
        let left = run.view_left();
        assert!(run.course.next_x >= left + WIDTH + AHEAD);
        assert!(
            run.course
                .obstacles
                .iter()
                .all(|o| o.end() >= left - BEHIND)
        );
        assert!(run.course.gems.iter().all(|g| g.x >= left - BEHIND));
    }
    assert_eq!(run.state, State::Running);
    assert!(run.course.obstacles.len() < 10);
}
