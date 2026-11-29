//! Rules tests for the arena.

use super::*;

const STILL: Input = Input {
    mv: Vec2::ZERO,
    aim: None,
};

/// An arena with no wave coming, the robot in the middle.
fn quiet() -> Arena {
    let mut arena = Arena::new(7);
    arena.between = 1_000_000;
    arena
}

/// Put an enemy of `kind` at `pos`; its index.
fn put(arena: &mut Arena, kind: Kind, pos: Vec2) -> usize {
    let enemy = arena.new_enemy(kind, pos);
    arena.enemies.push(enemy);
    arena.enemies.len() - 1
}

fn close(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < 1e-3
}

fn in_pillar(pos: Vec2, radius: f32) -> bool {
    PILLARS
        .iter()
        .any(|block| (block.closest(pos) - pos).length() < radius - 1e-3)
}

#[test]
fn movement_and_aim_are_independent() {
    let mut arena = quiet();
    let start = arena.player.pos;
    // Walk right while aiming up: the robot goes right, the shot goes up.
    let event = arena.step(Input {
        mv: Vec2::new(1.0, 0.0),
        aim: Some(Vec2::new(0.0, -1.0)),
    });
    assert_eq!(event, Event::Nothing);
    assert!(close(
        arena.player.pos,
        start + Vec2::new(PLAYER_SPEED, 0.0)
    ));
    assert_eq!(arena.bullets.len(), 1);
    let bullet = arena.bullets[0];
    assert!(bullet.vel.x.abs() < 1e-4 && bullet.vel.y < 0.0);
    assert_eq!(
        arena.player.facing,
        Vec2::new(0.0, -1.0),
        "it faces its aim"
    );

    // Aim alone does not move; walking alone does not fire.
    let mut arena = quiet();
    for _ in 0..30 {
        arena.step(Input {
            mv: Vec2::ZERO,
            aim: Some(Vec2::new(-1.0, 1.0)),
        });
    }
    assert_eq!(arena.player.pos, start);
    assert!(!arena.bullets.is_empty());
    let mut arena = quiet();
    for _ in 0..30 {
        arena.step(Input {
            mv: Vec2::new(0.0, 1.0),
            aim: None,
        });
    }
    assert!(arena.player.pos.y > start.y + 40.0);
    assert!(arena.bullets.is_empty());
    assert_eq!(
        arena.player.facing,
        Vec2::new(0.0, 1.0),
        "it faces its walk"
    );
}

#[test]
fn diagonal_movement_is_not_faster() {
    for (up, down, left, right) in [
        (true, false, false, true),
        (false, true, true, false),
        (true, false, false, false),
        (false, false, true, false),
    ] {
        let mut arena = quiet();
        let start = arena.player.pos;
        let mv = dir8(up, down, left, right);
        arena.step(Input { mv, aim: None });
        let moved = (arena.player.pos - start).length();
        assert!((moved - PLAYER_SPEED).abs() < 1e-4, "{mv:?} moved {moved}");
    }
    // A stick (or anything) pushed past 1 is no faster either.
    let mut arena = quiet();
    let start = arena.player.pos;
    arena.step(Input {
        mv: Vec2::new(3.0, -4.0),
        aim: None,
    });
    assert!(((arena.player.pos - start).length() - PLAYER_SPEED).abs() < 1e-4);
}

#[test]
fn keys_give_eight_directions_and_opposites_cancel() {
    assert_eq!(dir8(true, false, false, false), Vec2::new(0.0, -1.0));
    assert_eq!(dir8(false, true, false, true), Vec2::new(1.0, 1.0));
    assert_eq!(dir8(true, true, true, false), Vec2::new(-1.0, 0.0));
    assert_eq!(dir8(false, false, false, false), Vec2::ZERO);
}

#[test]
fn bullets_cannot_tunnel_through_any_enemy() {
    // Bullets at full speed against every kind, coming the other way at
    // its full speed, at every lateral offset that should hit and at
    // every phase of the step.
    for kind in [
        Kind::Chaser,
        Kind::Wanderer,
        Kind::Splitter,
        Kind::Bit,
        Kind::Shooter,
        Kind::Brute,
    ] {
        let reach = kind.radius() + BULLET_RADIUS;
        let mut offset = -reach + 0.05;
        while offset < reach {
            for phase in 0..20 {
                let mut arena = quiet();
                // The robot behind the bullet: everything comes at it.
                arena.player.pos = Vec2::new(20.0, 128.0);
                let index = put(&mut arena, kind, Vec2::new(150.0, 128.0));
                let enemy = &mut arena.enemies[index];
                // Heading for the bullet at full speed, and staying so.
                enemy.vel = Vec2::new(-kind.speed(), 0.0);
                enemy.turn = 1_000;
                arena.bullets.push(Bullet {
                    pos: Vec2::new(120.0 + phase as f32 * 0.25, 128.0 + offset),
                    vel: Vec2::new(BULLET_SPEED, 0.0),
                });
                for _ in 0..10 {
                    arena.step(STILL);
                }
                let sounds = arena.take_sounds();
                let hit = [Sound::Hit, Sound::Death, Sound::Split]
                    .iter()
                    .any(|sound| sounds.contains(sound));
                assert!(hit, "{kind:?} offset {offset} phase {phase}");
                assert!(arena.bullets.is_empty());
            }
            offset += 0.5;
        }
    }
}

#[test]
fn a_bullet_that_misses_flies_on() {
    let mut arena = quiet();
    arena.player.pos = Vec2::new(300.0, 30.0);
    put(&mut arena, Kind::Bit, Vec2::new(150.0, 128.0));
    arena.enemies[0].turn = 1_000;
    let reach = Kind::Bit.radius() + BULLET_RADIUS;
    arena.bullets.push(Bullet {
        pos: Vec2::new(120.0, 128.0 + reach + 1.5),
        vel: Vec2::new(BULLET_SPEED, 0.0),
    });
    for _ in 0..12 {
        arena.step(STILL);
    }
    assert_eq!(arena.enemies[0].hp, 1);
    assert_eq!(arena.bullets.len(), 1);
}

#[test]
fn bullets_cannot_pass_through_pillars_or_walls() {
    // Straight at a pillar from every side, every phase and offset.
    for block in PILLARS {
        let centre = block.center();
        for dir in [
            Vec2::new(1.0, 0.0),
            Vec2::new(-1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(0.0, -1.0),
            Vec2::new(1.0, 1.0).normalized(),
            Vec2::new(-1.0, 1.0).normalized(),
        ] {
            for phase in 0..20 {
                for offset in [-9.0, -4.0, 0.0, 4.0, 9.0] {
                    let mut arena = quiet();
                    arena.player.pos = Vec2::new(10.0, 10.0);
                    let start = centre - dir * (30.0 + phase as f32 * 0.25) + dir.perp() * offset;
                    arena.bullets.push(Bullet {
                        pos: start,
                        vel: dir * BULLET_SPEED,
                    });
                    for _ in 0..20 {
                        arena.step(STILL);
                        for bullet in &arena.bullets {
                            let past = (bullet.pos - centre).dot(dir);
                            assert!(past < 0.0, "through {block:?} from {start:?}");
                        }
                    }
                    assert!(arena.bullets.is_empty());
                }
            }
        }
    }
    // Anywhere, any way: bullets never leave the floor.
    let mut rng = fastrand::Rng::with_seed(3);
    let mut arena = quiet();
    arena.player.pos = Vec2::new(-100.0, -100.0); // out of the way
    for _ in 0..400 {
        let pos = Vec2::new(rng.f32() * WIDTH, rng.f32() * HEIGHT);
        let vel = Vec2::from_angle(rng.f32() * TAU) * BULLET_SPEED;
        arena.bullets.push(Bullet { pos, vel });
    }
    for _ in 0..120 {
        arena.fly_bullets();
        for bullet in &arena.bullets {
            assert!(inside(bullet.pos), "{bullet:?}");
            assert!(!in_pillar(bullet.pos, 0.5), "{bullet:?}");
        }
    }
    assert!(arena.bullets.is_empty(), "all gone in two seconds");
}

#[test]
fn the_robot_stays_on_the_floor_and_out_of_the_pillars() {
    let mut rng = fastrand::Rng::with_seed(5);
    let mut arena = quiet();
    let mut mv = Vec2::ZERO;
    for step in 0..6000 {
        if step % 40 == 0 {
            mv = Vec2::from_angle(rng.f32() * TAU);
        }
        arena.step(Input { mv, aim: None });
        let pos = arena.player.pos;
        assert!(pos.x >= PLAYER_RADIUS && pos.x <= WIDTH - PLAYER_RADIUS);
        assert!(pos.y >= PLAYER_RADIUS && pos.y <= HEIGHT - PLAYER_RADIUS);
        assert!(!in_pillar(pos, PLAYER_RADIUS), "{pos:?}");
    }
}

/// Walk the robot about, visiting every gate, and check every enemy that
/// comes in: through a gate that warned for it, never near the robot.
#[test]
fn spawns_never_land_on_or_next_to_the_robot() {
    let mut spawns = 0;
    for seed in 0..12 {
        let mut arena = Arena::new(seed);
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut goal = Gate::Top.spawn_point();
        for step in 0..9000 {
            if step % 150 == 0 {
                // Head for a gate, or somewhere at random.
                goal = if rng.bool() {
                    Gate::ALL[rng.usize(..4)].spawn_point()
                } else {
                    Vec2::new(rng.f32() * WIDTH, rng.f32() * HEIGHT)
                };
            }
            if step % 400 == 0 {
                arena.enemies.clear(); // let waves end
            }
            arena.lives = 5;
            arena.player.invulnerable = 10;
            let due: Vec<Gate> = arena
                .warnings
                .iter()
                .filter(|w| w.timer == 1)
                .map(|w| w.gate)
                .collect();
            let mv = (goal - arena.player.pos).clamped(1.0);
            arena.step(Input { mv, aim: None });
            for enemy in arena.enemies.iter().filter(|e| e.age == 0) {
                spawns += 1;
                let gap = (enemy.pos - arena.player.pos).length();
                assert!(gap >= SPAWN_CLEARANCE, "seed {seed} step {step}: {gap}");
                let warned = due.iter().any(|gate| close(gate.spawn_point(), enemy.pos));
                assert!(warned, "seed {seed} step {step}: no warning");
            }
        }
    }
    assert!(spawns > 1000, "only {spawns} spawns");
}

#[test]
fn a_warning_moves_away_when_the_robot_walks_up_to_its_gate() {
    let mut arena = quiet();
    arena.warnings.push(Warning {
        gate: Gate::Left,
        kind: Kind::Chaser,
        timer: 1,
    });
    arena.player.pos = Gate::Left.spawn_point() + Vec2::new(10.0, 0.0);
    arena.step(STILL);
    assert!(arena.enemies.is_empty());
    assert_eq!(arena.warnings.len(), 1);
    assert_eq!(arena.warnings[0].gate, Gate::Right);
    assert_eq!(arena.warnings[0].timer, WARN_STEPS);
    for _ in 0..WARN_STEPS {
        arena.step(STILL);
    }
    assert_eq!(arena.enemies.len(), 1);
}

#[test]
fn some_gate_is_always_far_enough() {
    for x in 0..=WIDTH as i32 {
        for y in 0..=HEIGHT as i32 {
            let pos = Vec2::new(x as f32, y as f32);
            let gap = (farthest_gate(pos).spawn_point() - pos).length();
            assert!(gap >= 2.0 * SPAWN_CLEARANCE, "{pos:?}");
        }
    }
}

#[test]
fn kills_build_the_multiplier_and_a_hit_resets_it() {
    let mut arena = quiet();
    assert_eq!(arena.multiplier(), 1);
    arena.streak = MULTIPLIER_KILLS - 1;
    assert_eq!(arena.multiplier(), 1);
    arena.streak = MULTIPLIER_KILLS;
    assert_eq!(arena.multiplier(), 2);
    arena.streak = 1_000;
    assert_eq!(arena.multiplier(), MAX_MULTIPLIER);

    // A kill scores its points times the multiplier, then counts.
    let mut arena = quiet();
    arena.streak = 2 * MULTIPLIER_KILLS;
    put(&mut arena, Kind::Chaser, Vec2::new(168.0, 60.0));
    for _ in 0..20 {
        arena.step(Input {
            mv: Vec2::ZERO,
            aim: Some(Vec2::new(0.0, -1.0)),
        });
        if arena.enemies.is_empty() {
            break;
        }
    }
    assert_eq!(arena.score, 3 * Kind::Chaser.points());
    assert_eq!(arena.streak, 2 * MULTIPLIER_KILLS + 1);

    // A hit costs a life and the streak.
    let at = arena.player.pos + Vec2::new(4.0, 0.0);
    put(&mut arena, Kind::Chaser, at);
    assert_eq!(arena.step(STILL), Event::Hit);
    assert_eq!(arena.streak, 0);
    assert_eq!(arena.multiplier(), 1);
    assert_eq!(arena.lives, START_LIVES - 1);
    assert!(arena.take_sounds().contains(&Sound::PlayerHit));
}

#[test]
fn eight_kills_in_a_row_double_the_points() {
    let mut arena = quiet();
    let mut scored = Vec::new();
    for _ in 0..10 {
        let before = arena.score;
        let index = put(&mut arena, Kind::Wanderer, Vec2::new(30.0, 30.0));
        arena.damage(index, Vec2::ZERO);
        scored.push(arena.score - before);
    }
    let one = Kind::Wanderer.points();
    assert_eq!(scored[..8], [one; 8]);
    assert_eq!(scored[8..], [2 * one; 2]);
}

#[test]
fn a_hit_blinks_then_the_last_life_ends_the_game() {
    let mut arena = quiet();
    arena.lives = 2;
    arena.shots.push(Bullet {
        pos: arena.player.pos + Vec2::new(0.0, -8.0),
        vel: Vec2::new(0.0, ENEMY_SHOT_SPEED),
    });
    // A slime close by is pushed back by the hit.
    let at = arena.player.pos + Vec2::new(20.0, 0.0);
    put(&mut arena, Kind::Chaser, at);
    assert_eq!(arena.step(STILL), Event::Hit);
    assert_eq!(arena.lives, 1);
    assert!(arena.shots.is_empty());
    let gap = (arena.enemies[0].pos - arena.player.pos).length();
    assert!(gap >= BLAST_RADIUS - 1.0, "{gap}");
    // Blinking: touching it does nothing.
    arena.enemies[0].pos = arena.player.pos;
    for _ in 0..INVULNERABLE_STEPS - 2 {
        arena.enemies[0].pos = arena.player.pos;
        assert_eq!(arena.step(STILL), Event::Nothing);
    }
    assert_eq!(arena.lives, 1);
    arena.enemies[0].pos = arena.player.pos;
    arena.step(STILL);
    arena.enemies[0].pos = arena.player.pos;
    assert_eq!(arena.step(STILL), Event::GameOver);
    assert_eq!(arena.lives, 0);
}

#[test]
fn wave_composition_grows_within_caps() {
    let core = |wave: u32| -> usize {
        wave_counts(wave)
            .iter()
            .filter(|(kind, _)| *kind != Kind::Brute)
            .map(|(_, count)| count)
            .sum()
    };
    let core_cap: usize = Kind::WAVE
        .iter()
        .filter(|kind| **kind != Kind::Brute)
        .map(|kind| kind.cap())
        .sum();
    for wave in 1..200 {
        assert!(wave_size(wave) <= MAX_WAVE_SIZE);
        for (kind, count) in wave_counts(wave) {
            assert!(count <= kind.cap(), "wave {wave}: {kind:?}");
        }
        // Bigger every wave until the caps, never smaller.
        let (now, next) = (core(wave), core(wave + 1));
        if now < core_cap {
            assert!(next > now, "wave {wave}");
        } else {
            assert_eq!(next, now);
        }
        let brutes = wave_counts(wave)[4].1;
        assert_eq!(brutes > 0, wave.is_multiple_of(BRUTE_EVERY), "wave {wave}");
        assert!(spawn_interval(wave + 1) <= spawn_interval(wave));
    }
    let count = |wave, kind| wave_counts(wave).iter().find(|c| c.0 == kind).unwrap().1;
    // Harder types come in later.
    assert_eq!(wave_size(1), 5);
    assert_eq!(count(1, Kind::Splitter), 0);
    assert!(count(2, Kind::Splitter) > 0);
    assert_eq!(count(2, Kind::Shooter), 0);
    assert!(count(3, Kind::Shooter) > 0);
    assert_eq!(count(5, Kind::Brute), 1);
    assert_eq!(count(100, Kind::Brute), Kind::Brute.cap());
    assert_eq!(wave_size(1000), MAX_WAVE_SIZE);
}

#[test]
fn a_wave_brings_its_whole_plan_with_the_brutes_last() {
    let mut arena = quiet();
    arena.wave = 4;
    arena.between = 1;
    assert_eq!(arena.step(STILL), Event::Wave);
    assert_eq!(arena.wave, 5);
    assert!(arena.take_sounds().contains(&Sound::Wave));
    let mut plan = arena.pending.clone();
    plan.extend(arena.warnings.iter().map(|w| w.kind));
    assert_eq!(plan.len(), wave_size(5));
    for (kind, count) in wave_counts(5) {
        assert_eq!(
            plan.iter().filter(|k| **k == kind).count(),
            count,
            "{kind:?}"
        );
    }
    assert_eq!(arena.pending[0], Kind::Brute, "taken from the end: last");
}

#[test]
fn the_first_wave_comes_and_a_cleared_wave_scores_and_leads_to_the_next() {
    let mut arena = Arena::new(1);
    for _ in 0..FIRST_DELAY - 1 {
        assert_eq!(arena.step(STILL), Event::Nothing);
    }
    assert_eq!(arena.step(STILL), Event::Wave);
    assert_eq!(arena.wave, 1);
    // Something warns straight away, and comes in after the warning.
    arena.step(STILL);
    assert_eq!(arena.warnings.len(), 1);
    // Clear everything.
    arena.pending.clear();
    arena.warnings.clear();
    arena.take_sounds();
    assert_eq!(arena.step(STILL), Event::Clear);
    assert_eq!(arena.score, WAVE_BONUS);
    assert!(arena.take_sounds().contains(&Sound::Clear));
    for _ in 0..WAVE_DELAY - 1 {
        assert_eq!(arena.step(STILL), Event::Nothing);
    }
    assert_eq!(arena.step(STILL), Event::Wave);
    assert_eq!(arena.wave, 2);
}

#[test]
fn never_more_than_the_cap_on_the_floor() {
    let mut arena = Arena::new(9);
    arena.wave = 40;
    arena.between = 1;
    for _ in 0..4000 {
        arena.lives = 3;
        arena.player.invulnerable = 10;
        arena.step(STILL);
        assert!(arena.enemies.len() + arena.warnings.len() <= MAX_ALIVE);
    }
}

#[test]
fn a_splitter_takes_two_hits_and_breaks_into_two_bits() {
    let mut arena = quiet();
    let index = put(&mut arena, Kind::Splitter, Vec2::new(100.0, 40.0));
    arena.damage(index, Vec2::ZERO);
    assert_eq!(arena.enemies[0].hp, 1);
    assert_eq!(arena.enemies[0].flash, FLASH_STEPS);
    assert_eq!(arena.take_sounds(), [Sound::Hit]);
    arena.damage(index, Vec2::ZERO);
    assert_eq!(arena.enemies.len(), 2);
    assert!(arena.enemies.iter().all(|e| e.kind == Kind::Bit));
    assert_eq!(arena.take_sounds(), [Sound::Split]);
    assert_eq!(arena.score, Kind::Splitter.points());
}

#[test]
fn a_brute_takes_many_hits_and_is_knocked_back() {
    let mut arena = quiet();
    let index = put(&mut arena, Kind::Brute, Vec2::new(100.0, 128.0));
    for hit in 1..BRUTE_HP {
        arena.damage(index, Vec2::new(1.0, 0.0));
        assert_eq!(arena.enemies[0].hp, BRUTE_HP - hit);
    }
    assert!(arena.enemies[0].pos.x > 100.0 + BRUTE_KNOCKBACK * 5.0);
    arena.damage(index, Vec2::new(1.0, 0.0));
    assert!(arena.enemies.is_empty());
    assert_eq!(arena.score, Kind::Brute.points());
}

#[test]
fn turrets_keep_their_distance_and_fire_slow_shots() {
    let mut arena = quiet();
    let at = arena.player.pos + Vec2::new(30.0, 0.0);
    put(&mut arena, Kind::Shooter, at);
    let mut fired = false;
    for _ in 0..400 {
        arena.player.invulnerable = 10;
        arena.step(STILL);
        fired |= arena.take_sounds().contains(&Sound::EnemyShot);
        for shot in &arena.shots {
            assert!((shot.vel.length() - ENEMY_SHOT_SPEED).abs() < 1e-4);
        }
    }
    assert!(fired);
    let gap = (arena.enemies[0].pos - arena.player.pos).length();
    assert!(
        (SHOOTER_NEAR - 10.0..=SHOOTER_FAR + 10.0).contains(&gap),
        "{gap}"
    );
}

#[test]
fn chasers_get_round_a_pillar() {
    // Straight behind a pillar from the robot, square to a face or
    // across a corner, for every pillar.
    let ways = |centre: Vec2| {
        [
            (Vec2::new(WIDTH / 2.0, HEIGHT / 2.0) - centre).normalized(),
            Vec2::new(0.0, if centre.y < HEIGHT / 2.0 { 1.0 } else { -1.0 }),
            Vec2::new(if centre.x < WIDTH / 2.0 { 1.0 } else { -1.0 }, 0.0),
        ]
    };
    for (block, way) in PILLARS
        .iter()
        .flat_map(|block| ways(block.center()).map(|way| (*block, way)))
    {
        let centre = block.center();
        let mut arena = quiet();
        arena.player.pos = centre + way * 40.0;
        put(&mut arena, Kind::Chaser, centre - way * 25.0);
        let mut reached = false;
        for _ in 0..300 {
            if arena.step(STILL) == Event::Hit {
                reached = true;
                break;
            }
        }
        assert!(reached, "stuck behind {block:?}");
    }
}

#[test]
fn enemies_stay_on_the_floor_and_out_of_the_pillars() {
    let mut arena = Arena::new(4);
    arena.wave = 12;
    arena.between = 1;
    for _ in 0..3000 {
        arena.lives = 3;
        arena.player.invulnerable = 10;
        arena.step(STILL);
        for enemy in &arena.enemies {
            let r = enemy.radius();
            let pos = enemy.pos;
            assert!(pos.x >= r - 1e-3 && pos.x <= WIDTH - r + 1e-3, "{enemy:?}");
            assert!(pos.y >= r - 1e-3 && pos.y <= HEIGHT - r + 1e-3, "{enemy:?}");
            assert!(!in_pillar(pos, r - 1.0), "{enemy:?}");
        }
    }
    assert!(arena.enemies.len() > 5);
}

#[test]
fn every_enemy_is_slower_than_the_robot() {
    for kind in [Kind::Bit].iter().chain(&Kind::WAVE) {
        assert!(kind.speed() < PLAYER_SPEED, "{kind:?}");
    }
    const { assert!(ENEMY_SHOT_SPEED < BULLET_SPEED) };
}

#[test]
fn shots_sound_once_each_at_the_fire_rate() {
    let mut arena = quiet();
    let aim = Input {
        mv: Vec2::ZERO,
        aim: Some(Vec2::new(1.0, 0.0)),
    };
    let mut shots = 0;
    for _ in 0..FIRE_COOLDOWN * 4 {
        arena.step(aim);
        shots += arena
            .take_sounds()
            .iter()
            .filter(|s| **s == Sound::Shot)
            .count();
    }
    assert_eq!(shots, 4);
}

#[test]
fn pickups_give_rapid_fire_triple_shot_and_a_life() {
    let mut arena = quiet();
    let pos = arena.player.pos;
    for power in [Power::Rapid, Power::Triple, Power::Life] {
        arena.pickups.push(Pickup {
            pos,
            power,
            life: 10,
        });
        let event = arena.step(STILL);
        let sound = if power == Power::Life {
            assert_eq!(event, Event::ExtraLife);
            Sound::Life
        } else {
            assert_eq!(event, Event::Power(power));
            Sound::Pickup
        };
        assert_eq!(arena.take_sounds(), [sound]);
    }
    assert_eq!(arena.lives, START_LIVES + 1);
    assert_eq!(arena.player.rapid, POWER_STEPS - 3);
    // Triple shot: three bullets at once; rapid: twice the rate.
    let aim = Input {
        mv: Vec2::ZERO,
        aim: Some(Vec2::new(0.0, -1.0)),
    };
    arena.step(aim);
    assert_eq!(arena.bullets.len(), 3);
    assert_eq!(arena.player.cooldown, RAPID_COOLDOWN);
    // Both run out.
    for _ in 0..POWER_STEPS {
        arena.step(STILL);
    }
    assert_eq!((arena.player.rapid, arena.player.triple), (0, 0));
    // Lives stop at the most.
    arena.lives = MAX_LIVES;
    arena.pickups.push(Pickup {
        pos: arena.player.pos,
        power: Power::Life,
        life: 10,
    });
    arena.step(STILL);
    assert_eq!(arena.lives, MAX_LIVES);
}

#[test]
fn pickups_fade_and_drop_now_and_then() {
    let mut arena = quiet();
    arena.pickups.push(Pickup {
        pos: Vec2::new(20.0, 20.0),
        power: Power::Rapid,
        life: 3,
    });
    for _ in 0..3 {
        arena.step(STILL);
    }
    assert!(arena.pickups.is_empty());
    let mut drops = 0;
    for _ in 0..1000 {
        let index = put(&mut arena, Kind::Chaser, Vec2::new(30.0, 30.0));
        arena.damage(index, Vec2::ZERO);
        drops += arena.pickups.len();
        arena.pickups.clear();
    }
    assert!((30..=120).contains(&drops), "{drops} drops");
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed| {
        let mut arena = Arena::new(seed);
        for step in 0..2000 {
            let angle = step as f32 * 0.01;
            arena.step(Input {
                mv: Vec2::from_angle(angle),
                aim: Some(Vec2::from_angle(-angle * 3.0)),
            });
        }
        (arena.score, arena.lives, arena.wave, arena.enemies.len())
    };
    assert_eq!(play(42), play(42));
}

fn finger(start: (f32, f32), at: (f32, f32)) -> Finger {
    Finger {
        start: Vec2::new(start.0, start.1),
        at: Vec2::new(at.0, at.1),
    }
}

#[test]
fn two_thumbs_move_and_aim_at_once() {
    let split = 320.0;
    let fingers = [
        finger((100.0, 200.0), (100.0 + STICK_RADIUS, 200.0)),
        finger((500.0, 200.0), (500.0, 200.0 - STICK_RADIUS * 2.0)),
    ];
    let sticks = sticks(&fingers, split);
    let left = sticks.left.unwrap();
    assert_eq!(left.origin, Vec2::new(100.0, 200.0));
    assert_eq!(left.tilt, Vec2::new(1.0, 0.0));
    let right = sticks.right.unwrap();
    assert_eq!(right.tilt, Vec2::new(0.0, -1.0), "clamped at full tilt");
    let input = sticks.input();
    assert_eq!(input.mv, Vec2::new(1.0, 0.0));
    assert_eq!(input.aim, Some(Vec2::new(0.0, -1.0)));
    // Either alone works too.
    assert_eq!(super::sticks(&fingers[..1], split).input().aim, None);
    assert_eq!(super::sticks(&fingers[1..], split).input().mv, Vec2::ZERO);
}

#[test]
fn a_thumb_keeps_the_half_it_landed_in() {
    // The move thumb slides far into the right half: it still moves, and
    // the aim thumb is not disturbed.
    let fingers = [
        finger((300.0, 200.0), (420.0, 200.0)),
        finger((400.0, 100.0), (390.0, 100.0)),
    ];
    let sticks = sticks(&fingers, 320.0);
    assert_eq!(sticks.left.unwrap().tilt, Vec2::new(1.0, 0.0));
    let aim = sticks.right.unwrap();
    assert_eq!(aim.origin, Vec2::new(400.0, 100.0));
    assert!(aim.tilt.x < 0.0);
}

#[test]
fn the_newest_thumb_in_a_half_works_its_stick() {
    let fingers = [
        finger((50.0, 50.0), (50.0, 90.0)),
        finger((150.0, 250.0), (110.0, 250.0)),
    ];
    let left = sticks(&fingers, 320.0).left.unwrap();
    assert_eq!(left.origin, Vec2::new(150.0, 250.0));
    assert_eq!(left.tilt, Vec2::new(-1.0, 0.0));
    assert_eq!(sticks(&[], 320.0), Sticks::default());
}

#[test]
fn a_resting_thumb_neither_drifts_nor_fires() {
    let small = STICK_RADIUS * STICK_DEAD * 0.8;
    let fingers = [
        finger((100.0, 100.0), (100.0 + small, 100.0)),
        finger((500.0, 100.0), (500.0, 100.0 + small)),
    ];
    let input = sticks(&fingers, 320.0).input();
    assert_eq!(input, Input::default());
    // Half a tilt walks at half speed.
    let half = [finger((100.0, 100.0), (100.0, 100.0 + STICK_RADIUS / 2.0))];
    let mut arena = quiet();
    let start = arena.player.pos;
    arena.step(sticks(&half, 320.0).input());
    assert!(((arena.player.pos - start).length() - PLAYER_SPEED / 2.0).abs() < 1e-4);
}

#[test]
fn keys_take_over_from_the_sticks_where_they_are_held() {
    let keys = Input {
        mv: Vec2::new(1.0, 0.0),
        aim: None,
    };
    let touch = Input {
        mv: Vec2::new(0.0, 1.0),
        aim: Some(Vec2::new(-1.0, 0.0)),
    };
    assert_eq!(
        keys.or(touch),
        Input {
            mv: Vec2::new(1.0, 0.0),
            aim: Some(Vec2::new(-1.0, 0.0)),
        }
    );
    assert_eq!(Input::default().or(touch), touch);
}

#[test]
fn swept_tests_find_the_first_contact() {
    let t = sweep_hit(
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(8.0, 0.0),
        3.0,
    );
    assert!((t.unwrap() - 0.5).abs() < 1e-4);
    assert_eq!(
        sweep_hit(Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(8.0, 5.0), 3.0),
        None
    );
    let block = Block::new(10.0, -5.0, 10.0, 10.0);
    let t = segment_box(Vec2::ZERO, Vec2::new(20.0, 0.0), block, 1.0);
    assert!((t.unwrap() - 0.45).abs() < 1e-4);
    assert_eq!(
        segment_box(Vec2::ZERO, Vec2::new(8.0, 0.0), block, 1.0),
        None
    );
    assert_eq!(
        segment_box(Vec2::ZERO, Vec2::new(20.0, 20.0), block, 0.0),
        None
    );
}
