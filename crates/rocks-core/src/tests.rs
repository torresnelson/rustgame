//! Rules tests for rocks: flying, wrapping, shooting, splitting, waves,
//! lives and sounds.

use super::*;

const NOTHING: Held = Held {
    left: false,
    right: false,
    thrust: false,
    fire: false,
};
const THRUST_ONLY: Held = Held {
    thrust: true,
    ..NOTHING
};
const FIRE_ONLY: Held = Held {
    fire: true,
    ..NOTHING
};

fn centre() -> Vec2 {
    Vec2::new(WIDTH / 2.0, HEIGHT / 2.0)
}

/// A field with no rocks and an unshielded ship at the centre.
fn empty() -> Field {
    let mut field = Field::new(7);
    field.rocks.clear();
    field.ship.as_mut().unwrap().shield = 0;
    field.take_sounds();
    field
}

fn rock(pos: Vec2, vel: Vec2, size: Size) -> Rock {
    Rock {
        pos,
        vel,
        size,
        angle: 0.0,
        spin: 0.0,
        seed: 1,
    }
}

fn run(field: &mut Field, held: Held, steps: u32) -> Vec<Event> {
    (0..steps).map(|_| field.step(held)).collect()
}

fn ship(field: &Field) -> Ship {
    field.ship.expect("a ship in play")
}

#[test]
fn a_new_game_has_three_ships_and_the_first_wave_away_from_the_ship() {
    let field = Field::new(1);
    assert_eq!((field.lives, field.wave, field.score), (START_LIVES, 1, 0));
    assert_eq!(field.rocks.len(), FIRST_WAVE_ROCKS);
    assert!(field.rocks.iter().all(|r| r.size == Size::Large));
    for rock in &field.rocks {
        assert!(distance(rock.pos, centre()) >= SPAWN_CLEARANCE);
    }
    assert_eq!(ship(&field).shield, SHIELD_STEPS, "starts shielded");
}

#[test]
fn offsets_take_the_short_way_across_the_edges() {
    let a = Vec2::new(2.0, 280.0);
    let b = Vec2::new(355.0, 4.0);
    assert_eq!(offset(a, b), Vec2::new(-7.0, 12.0));
    assert!((distance(a, b) - 193.0f32.sqrt()).abs() < 1e-3);
    assert_eq!(Vec2::new(-1.0, 290.0).wrapped(), Vec2::new(359.0, 2.0));
}

#[test]
fn the_ship_rocks_and_shots_wrap_at_every_edge() {
    let mut field = empty();
    field.ship.as_mut().unwrap().pos = Vec2::new(WIDTH - 1.0, 1.0);
    field.ship.as_mut().unwrap().vel = Vec2::new(2.0, -2.0);
    field.rocks.push(rock(
        Vec2::new(1.0, 150.0),
        Vec2::new(-2.0, 0.0),
        Size::Small,
    ));
    field.rocks.push(rock(
        Vec2::new(150.0, HEIGHT - 1.0),
        Vec2::new(0.0, 2.0),
        Size::Small,
    ));
    field.shots.push(Shot {
        pos: Vec2::new(100.0, 1.0),
        vel: Vec2::new(0.0, -3.0),
        life: 10,
    });
    field.step(NOTHING);
    let ship = ship(&field);
    assert!(ship.pos.x < 2.0 && ship.pos.y > HEIGHT - 2.0, "{ship:?}");
    assert!(field.rocks[0].pos.x > WIDTH - 2.0, "{:?}", field.rocks[0]);
    assert!(field.rocks[1].pos.y < 2.0, "{:?}", field.rocks[1]);
    assert!(field.shots[0].pos.y > HEIGHT - 3.0);
}

#[test]
fn the_ship_turns_both_ways_and_not_when_both_are_held() {
    let mut field = empty();
    let steps = (TAU / TURN_SPEED).round() as u32;
    assert!((70..=100).contains(&steps), "a full turn in {steps} steps");
    run(
        &mut field,
        Held {
            right: true,
            ..NOTHING
        },
        steps / 4,
    );
    let quarter = ship(&field).angle;
    assert!((quarter - TAU / 4.0).abs() < 0.1, "{quarter}");
    run(
        &mut field,
        Held {
            left: true,
            right: true,
            ..NOTHING
        },
        10,
    );
    assert_eq!(ship(&field).angle, quarter);
    run(
        &mut field,
        Held {
            left: true,
            ..NOTHING
        },
        steps / 4,
    );
    assert!(ship(&field).angle.min(TAU - ship(&field).angle) < 0.1);
}

#[test]
fn thrust_builds_speed_up_to_the_cap_and_drag_slows_a_coasting_ship() {
    let mut field = empty();
    let mut steps = 0;
    while ship(&field).vel.length() < SHIP_MAX_SPEED * 0.99 {
        field.step(THRUST_ONLY);
        steps += 1;
        assert!(steps < 200, "never reached top speed");
    }
    assert!((40..=90).contains(&steps), "top speed after {steps} steps");
    run(&mut field, THRUST_ONLY, 200);
    let top = ship(&field).vel.length();
    assert!((top - SHIP_MAX_SPEED).abs() < 1e-3, "capped at {top}");
    assert!(ship(&field).vel.y < 0.0, "nose up: moving up");

    // Letting go: it drifts on, losing about half its speed in 70 steps.
    run(&mut field, NOTHING, 70);
    let coasting = ship(&field).vel.length();
    assert!((0.4..0.6).contains(&(coasting / top)), "{coasting}");
}

#[test]
fn shots_leave_the_nose_with_a_cooldown_a_limit_and_a_short_life() {
    let mut field = empty();
    field.step(FIRE_ONLY);
    assert_eq!(field.shots.len(), 1);
    let shot = field.shots[0];
    assert!(shot.pos.y < centre().y - SHIP_NOSE, "flew from the nose up");
    assert!((shot.vel.length() - SHOT_SPEED).abs() < 1e-4);
    assert_eq!(field.take_sounds(), [Sound::Fire]);

    run(&mut field, FIRE_ONLY, FIRE_COOLDOWN - 1);
    assert_eq!(field.shots.len(), 1, "still cooling down");
    run(&mut field, FIRE_ONLY, 1);
    assert_eq!(field.shots.len(), 2);

    run(&mut field, FIRE_ONLY, FIRE_COOLDOWN * 6);
    assert!(field.shots.len() <= MAX_SHOTS);
    let fired = field.take_sounds();
    assert!(fired.iter().filter(|&&s| s == Sound::Fire).count() < 8);

    run(&mut field, NOTHING, SHOT_LIFE);
    assert!(field.shots.is_empty(), "every shot burns out");
}

#[test]
fn a_shot_flies_most_of_the_field() {
    let range = SHOT_SPEED * SHOT_LIFE as f32;
    assert!(range > WIDTH / 2.0 && range < WIDTH, "{range}");
}

#[test]
fn a_hit_splits_large_into_two_faster_medium_then_small_then_nothing() {
    let mut field = empty();
    let slow = Vec2::new(0.5, 0.0);
    field
        .rocks
        .push(rock(Vec2::new(60.0, 60.0), slow, Size::Large));
    field.break_rock(0);
    assert_eq!(field.rocks.len(), SPLIT_INTO);
    for child in &field.rocks {
        assert_eq!(child.size, Size::Medium);
        assert!(child.vel.length() > slow.length());
        assert_eq!(child.pos, Vec2::new(60.0, 60.0));
    }
    let (a, b) = (field.rocks[0].vel.angle(), field.rocks[1].vel.angle());
    assert!(a * b < 0.0 || (a - b).abs() > 0.5, "they part: {a} {b}");
    assert_eq!(field.score, Size::Large.points());

    field.break_rock(0);
    assert_eq!(field.rocks.len(), 3);
    assert_eq!(
        field.rocks.iter().filter(|r| r.size == Size::Small).count(),
        2
    );
    let small = field
        .rocks
        .iter()
        .position(|r| r.size == Size::Small)
        .unwrap();
    field.break_rock(small);
    assert_eq!(field.rocks.len(), 2, "a small rock just breaks up");
    assert_eq!(
        field.take_sounds(),
        [
            Sound::Break(Size::Large),
            Sound::Break(Size::Medium),
            Sound::Break(Size::Small)
        ]
    );
}

#[test]
fn smaller_rocks_score_more_and_move_faster() {
    for pair in Size::ALL.windows(2) {
        let (big, small) = (pair[0], pair[1]);
        assert!(small.points() > big.points());
        assert!(small.radius() < big.radius());
        assert!(small.speed().0 > big.speed().1, "ranges do not overlap");
        assert_eq!(big.smaller(), Some(small));
    }
    assert_eq!(Size::Small.smaller(), None);
    // A large rock broken all the way down is worth 520 points.
    let total = Size::Large.points() + 2 * Size::Medium.points() + 4 * Size::Small.points();
    assert_eq!(total, 520);
}

#[test]
fn a_shot_breaks_the_rock_it_flies_into() {
    let mut field = empty();
    field.rocks.push(rock(
        Vec2::new(centre().x, 60.0),
        Vec2::default(),
        Size::Large,
    ));
    let mut steps = 0;
    while field.rocks.len() == 1 {
        field.step(if steps == 0 { FIRE_ONLY } else { NOTHING });
        steps += 1;
        assert!(steps < SHOT_LIFE, "the shot missed");
    }
    assert!(field.shots.is_empty(), "the shot is used up");
    assert_eq!(field.rocks.len(), 2);
    assert_eq!(field.score, Size::Large.points());
}

#[test]
fn a_fast_shot_cannot_tunnel_through_a_small_rock() {
    // The fastest a shot meets a rock: shot, ship and small rock speeds
    // all lined up.
    let fastest = SHOT_SPEED + SHIP_MAX_SPEED + Size::Small.speed().1 * MAX_WAVE_SPEEDUP;
    let reach = Size::Small.radius() + SHOT_RADIUS;
    assert!(fastest > reach, "fast enough to skip past between steps");

    // A shot grazing the rock: before and after the step it is out of
    // reach, so a test of the end points alone misses it.
    let start = Vec2::new(100.0, 100.0);
    let rock_at = start + Vec2::new(fastest / 2.0, reach - 1.5);
    let end = start + Vec2::new(fastest, 0.0);
    assert!(distance(start, rock_at) > reach && distance(end, rock_at) > reach);
    let t = sweep_hit(start, Vec2::new(fastest, 0.0), rock_at, reach);
    assert!(t.is_some_and(|t| (0.0..=1.0).contains(&t)), "{t:?}");

    // On the field, at every phase and miss distance inside the reach.
    for phase in 0..20 {
        for miss in [0.0, 2.0, 4.0, 6.0, reach - 0.2] {
            let mut field = empty();
            field.ship = None;
            field.lives = 2;
            let rock_pos = Vec2::new(200.0, 100.0 + miss);
            let vel = Vec2::new(-Size::Small.speed().1, 0.0);
            field.rocks.push(rock(rock_pos, vel, Size::Small));
            field.shots.push(Shot {
                pos: Vec2::new(150.0 + phase as f32 * fastest / 20.0, 100.0),
                vel: Vec2::new(fastest + vel.x, 0.0),
                life: SHOT_LIFE,
            });
            run(&mut field, NOTHING, 10);
            assert!(field.rocks.is_empty(), "missed at {phase} {miss}");
        }
    }
}

#[test]
fn sweeps_miss_what_is_behind_or_out_of_reach() {
    let rock_at = Vec2::new(100.0, 100.0);
    let reach = 7.0;
    // Moving away.
    assert_eq!(
        sweep_hit(
            Vec2::new(90.0, 100.0),
            Vec2::new(-10.0, 0.0),
            rock_at,
            reach
        ),
        None
    );
    // Passing wide.
    assert_eq!(
        sweep_hit(Vec2::new(90.0, 92.0), Vec2::new(20.0, 0.0), rock_at, reach),
        None
    );
    // Stopping short.
    assert_eq!(
        sweep_hit(Vec2::new(80.0, 100.0), Vec2::new(5.0, 0.0), rock_at, reach),
        None
    );
    // Inside already.
    assert_eq!(
        sweep_hit(Vec2::new(98.0, 100.0), Vec2::new(5.0, 0.0), rock_at, reach),
        Some(0.0)
    );
    // Across the edge of the field.
    let near_edge = Vec2::new(2.0, 50.0);
    let t = sweep_hit(
        Vec2::new(WIDTH - 8.0, 50.0),
        Vec2::new(9.0, 0.0),
        near_edge,
        3.0,
    );
    assert!(t.is_some());
}

#[test]
fn a_rock_hitting_the_ship_costs_a_life_and_breaks() {
    let mut field = empty();
    field
        .rocks
        .push(rock(centre(), Vec2::default(), Size::Medium));
    field.step(NOTHING);
    assert!(field.ship.is_none());
    assert_eq!(field.lives, START_LIVES - 1);
    assert_eq!(field.rocks.len(), 2, "split in two");
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Explode), "{sounds:?}");
    assert!(sounds.contains(&Sound::Break(Size::Medium)));
    assert!(!field.sparks.is_empty());
}

#[test]
fn a_shielded_ship_passes_through_rocks() {
    let mut field = empty();
    field.ship.as_mut().unwrap().shield = 10;
    field
        .rocks
        .push(rock(centre(), Vec2::default(), Size::Large));
    run(&mut field, NOTHING, 9);
    assert!(field.ship.is_some());
    run(&mut field, NOTHING, 1);
    assert!(field.ship.is_none(), "hit once the shield is gone");
}

#[test]
fn the_next_ship_waits_for_a_clear_centre() {
    let mut field = empty();
    field.ship = None;
    field.lives = 2;
    // A still rock right at the centre.
    field
        .rocks
        .push(rock(centre(), Vec2::default(), Size::Small));
    assert!(!field.centre_clear());
    run(&mut field, NOTHING, RESPAWN_STEPS + 20);
    assert!(field.ship.is_none(), "not on top of a rock");
    // It moves off: the ship appears the next step.
    field.rocks[0].pos = Vec2::new(10.0, 10.0);
    assert!(field.centre_clear());
    field.step(NOTHING);
    let ship = ship(&field);
    assert_eq!(ship.pos, centre());
    assert_eq!(ship.vel, Vec2::default());
    assert_eq!(ship.shield, SHIELD_STEPS);
}

#[test]
fn the_next_ship_comes_after_a_timeout_shielded_whatever_is_there() {
    let mut field = empty();
    field.ship = None;
    field.lives = 2;
    field
        .rocks
        .push(rock(centre(), Vec2::default(), Size::Large));
    run(&mut field, NOTHING, RESPAWN_STEPS + RESPAWN_TIMEOUT - 1);
    assert!(field.ship.is_none());
    field.step(NOTHING);
    assert!(field.ship.is_some(), "it gave up waiting");
    run(&mut field, NOTHING, SHIELD_STEPS - 1);
    assert!(field.ship.is_some(), "the shield holds");
    assert_eq!(field.lives, 2);
}

#[test]
fn clearing_the_field_brings_a_bigger_wave_away_from_the_ship() {
    for seed in 0..40 {
        let mut field = Field::new(seed);
        field.rocks.clear();
        let mut ship_pos = Vec2::new(seed as f32 * 9.0 % WIDTH, seed as f32 * 7.0 % HEIGHT);
        field.ship.as_mut().unwrap().pos = ship_pos;
        field.ship.as_mut().unwrap().shield = SHIELD_STEPS * 10;
        field.take_sounds();
        let events = run(&mut field, NOTHING, WAVE_DELAY - 1);
        assert!(events.iter().all(|&e| e == Event::Nothing));
        assert!(field.rocks.is_empty(), "a pause between waves");
        ship_pos = ship(&field).pos;
        assert_eq!(field.step(NOTHING), Event::Wave);
        assert_eq!(field.wave, 2);
        assert_eq!(field.rocks.len(), FIRST_WAVE_ROCKS + 1);
        for rock in &field.rocks {
            assert!(
                distance(rock.pos, ship_pos) >= SPAWN_CLEARANCE,
                "seed {seed}: {rock:?} on top of the ship at {ship_pos:?}"
            );
        }
        assert_eq!(field.take_sounds(), [Sound::Wave]);
    }
}

#[test]
fn waves_grow_and_speed_up_to_a_limit() {
    assert_eq!(Field::wave_rocks(1), FIRST_WAVE_ROCKS);
    assert_eq!(Field::wave_rocks(2), FIRST_WAVE_ROCKS + 1);
    assert_eq!(Field::wave_rocks(100), MAX_WAVE_ROCKS);
    assert_eq!(Field::wave_speed(1), 1.0);
    assert!(Field::wave_speed(3) > Field::wave_speed(2));
    assert_eq!(Field::wave_speed(100), MAX_WAVE_SPEEDUP);
}

#[test]
fn a_wave_spawned_while_the_ship_is_away_keeps_off_the_centre() {
    let mut field = empty();
    field.ship = None;
    field.lives = 2;
    field.clear_for = WAVE_DELAY - 1;
    field.lost_for = 0;
    assert_eq!(field.step(NOTHING), Event::Wave);
    for rock in &field.rocks {
        assert!(distance(rock.pos, centre()) >= SPAWN_CLEARANCE);
    }
    assert!(field.centre_clear(), "room for the next ship");
}

#[test]
fn an_extra_ship_comes_at_each_threshold() {
    let mut field = empty();
    field.score = EXTRA_LIFE_POINTS - 10;
    field
        .rocks
        .push(rock(Vec2::new(30.0, 30.0), Vec2::default(), Size::Small));
    field
        .rocks
        .push(rock(Vec2::new(30.0, 200.0), Vec2::default(), Size::Small));
    field.shots.push(Shot {
        pos: Vec2::new(20.0, 30.0),
        vel: Vec2::new(5.0, 0.0),
        life: 10,
    });
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, START_LIVES + 1);
    assert!(field.take_sounds().contains(&Sound::ExtraLife));
    // Not again until the next threshold.
    field.break_rock(0);
    assert_eq!(field.lives, START_LIVES + 1);
    field.score = 2 * EXTRA_LIFE_POINTS - 1;
    field.add_score(1);
    assert_eq!(field.lives, START_LIVES + 2);
    field.lives = MAX_LIVES;
    field.add_score(EXTRA_LIFE_POINTS);
    assert_eq!(field.lives, MAX_LIVES, "capped");
}

#[test]
fn losing_the_last_ship_ends_the_game_after_the_explosion() {
    let mut field = empty();
    field.lives = 1;
    field
        .rocks
        .push(rock(centre(), Vec2::default(), Size::Small));
    field
        .rocks
        .push(rock(Vec2::new(20.0, 20.0), Vec2::default(), Size::Large));
    assert_eq!(field.step(NOTHING), Event::Nothing);
    assert_eq!(field.lives, 0);
    let events = run(&mut field, NOTHING, RESPAWN_STEPS - 1);
    assert!(
        events[..events.len() - 1]
            .iter()
            .all(|&e| e == Event::Nothing)
    );
    assert_eq!(events.last(), Some(&Event::GameOver));
    assert!(field.ship.is_none());
}

#[test]
fn thrust_sounds_now_and_then_while_held() {
    let mut field = empty();
    run(&mut field, THRUST_ONLY, THRUST_SOUND_STEPS * 3);
    let sounds = field.take_sounds();
    assert_eq!(sounds, [Sound::Thrust; 3], "throttled");
    run(&mut field, NOTHING, 30);
    assert!(field.take_sounds().is_empty());
}

#[test]
fn rock_outlines_are_irregular_fixed_by_seed_and_within_the_radius() {
    let a = rock(Vec2::default(), Vec2::default(), Size::Large);
    let b = Rock { seed: 2, ..a };
    assert_eq!(a.outline(), a.outline());
    assert_ne!(a.outline(), b.outline());
    for rock in [a, b] {
        let outline = rock.outline();
        assert!(outline.iter().all(|s| (SHAPE_MIN..=1.0).contains(s)));
        let (low, high) = outline
            .iter()
            .fold((1.0f32, 0.0f32), |(l, h), &s| (l.min(s), h.max(s)));
        assert!(high - low > 0.1, "lumpy, not round: {outline:?}");
        assert!(rock.covers(Vec2::default()));
        assert!(rock.covers(Vec2::new(0.0, -SHAPE_MIN * rock.radius() + 0.1)));
        assert!(!rock.covers(Vec2::new(rock.radius() + 0.1, 0.0)));
    }
    // Turning the rock turns its outline.
    let turned = Rock {
        angle: TAU / SHAPE_SPOKES as f32,
        ..a
    };
    let up = Vec2::new(0.0, -1.0).angle();
    assert!((turned.edge(up + TAU / SHAPE_SPOKES as f32) - a.edge(up)).abs() < 1e-3);
}

#[test]
fn rocks_drift_and_spin_slowly() {
    let field = Field::new(3);
    for rock in &field.rocks {
        let speed = rock.vel.length();
        let (slow, fast) = Size::Large.speed();
        assert!((slow..=fast).contains(&speed), "{speed}");
        assert!(rock.spin.abs() <= MAX_SPIN);
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed| {
        let mut field = Field::new(seed);
        for i in 0..600u32 {
            field.step(Held {
                fire: true,
                right: i % 120 < 30,
                thrust: i % 200 < 20,
                ..NOTHING
            });
        }
        (field.score, field.rocks.len(), field.lives)
    };
    assert_eq!(play(5), play(5));
}

#[test]
fn the_autopilot_breaks_rocks_and_lasts_on_fixed_seeds() {
    for seed in [1_u64, 2, 3, 4] {
        let mut field = Field::new(seed);
        let mut steps = 0;
        while steps < 1_800 && field.lives > 0 {
            let held = autopilot(&field, steps);
            if field.step(held) == Event::GameOver {
                break;
            }
            steps += 1;
        }
        assert!(field.score >= 500, "seed {seed}: scored {}", field.score);
        assert!(steps >= 900, "seed {seed}: over after {steps} steps");
    }
}

#[test]
fn the_autopilot_is_pure_and_rests_without_a_ship() {
    let field = Field::new(9);
    assert_eq!(autopilot(&field, 5), autopilot(&field, 5));
    let mut gone = Field::new(9);
    gone.ship = None;
    assert_eq!(autopilot(&gone, 5), Held::default());
}
