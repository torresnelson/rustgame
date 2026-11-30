use super::*;

const NOTHING: Held = Held {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
    target: None,
};
const FIRE: Held = Held {
    fire: true,
    ..NOTHING
};

/// A field with no script running (the stage sits in its boss leg with
/// no boss), so a test puts in only what it needs.
fn empty() -> Field {
    let mut field = Field::new(7);
    field.leg = Leg::Boss;
    field
}

fn run(field: &mut Field, held: Held, steps: u32) -> Vec<Event> {
    (0..steps).map(|_| field.step(held)).collect()
}

/// An enemy of `kind` standing still at `(x, y)`.
fn parked(kind: Kind, x: f32, y: f32) -> Enemy {
    Enemy::new(kind, (x, y), Path::Line { vx: 0.0, vy: 0.0 })
}

fn bullet_at(x: f32, y: f32) -> Bullet {
    Bullet {
        x,
        y,
        vx: 0.0,
        vy: 0.0,
    }
}

/// Put a still bullet on the ship and step once.
fn shoot_ship(field: &mut Field) -> Event {
    field.bullets.push(bullet_at(field.ship.x, field.ship.y));
    field.step(NOTHING)
}

#[test]
fn a_new_field_starts_on_stage_one_with_a_plain_gun() {
    let field = Field::new(1);
    assert_eq!((field.stage, field.difficulty()), (1, 0));
    assert_eq!(
        (field.lives, field.bombs, field.score),
        (START_LIVES, START_BOMBS, 0)
    );
    assert_eq!(field.ship.pos(), SHIP_START);
    assert_eq!((field.ship.level, field.ship.shield), (0, false));
    assert!(field.vulnerable());
}

#[test]
fn keys_move_the_ship_inside_the_lower_part_of_the_field() {
    let mut field = empty();
    field.step(Held {
        left: true,
        up: true,
        ..NOTHING
    });
    assert_eq!(
        field.ship.pos(),
        (SHIP_START.0 - SHIP_SPEED, SHIP_START.1 - SHIP_SPEED)
    );
    run(
        &mut field,
        Held {
            left: true,
            up: true,
            ..NOTHING
        },
        200,
    );
    assert_eq!(field.ship.pos(), (SHIP_LEFT, PLAYER_TOP));
    run(
        &mut field,
        Held {
            right: true,
            down: true,
            ..NOTHING
        },
        200,
    );
    assert_eq!(field.ship.pos(), (SHIP_RIGHT, SHIP_BOTTOM));
}

#[test]
fn a_drag_target_pulls_the_ship_at_drag_speed_and_keys_win() {
    let mut field = empty();
    let goal = (SHIP_START.0 + 10.0, SHIP_START.1 - 2.0);
    let held = Held {
        target: Some(goal),
        ..NOTHING
    };
    field.step(held);
    assert_eq!(
        field.ship.pos(),
        (SHIP_START.0 + DRAG_SPEED, SHIP_START.1 - 2.0)
    );
    run(&mut field, held, 5);
    assert_eq!(field.ship.pos(), goal, "stops on the target");
    // Off the field: as near as the bounds allow.
    run(
        &mut field,
        Held {
            target: Some((-50.0, 0.0)),
            ..NOTHING
        },
        100,
    );
    assert_eq!(field.ship.pos(), (SHIP_LEFT, PLAYER_TOP));
    let x = field.ship.x;
    field.step(Held {
        right: true,
        target: Some((-50.0, 0.0)),
        ..NOTHING
    });
    assert_eq!(field.ship.x, x + SHIP_SPEED);
}

#[test]
fn held_fire_shoots_ten_volleys_a_second_with_one_sound_each() {
    let mut field = empty();
    run(&mut field, FIRE, 60);
    let shots = field
        .take_sounds()
        .iter()
        .filter(|&&s| s == Sound::Shot)
        .count();
    assert_eq!(shots, 60 / FIRE_COOLDOWN as usize);
}

#[test]
fn each_spread_level_adds_two_shots_fanned_out() {
    for level in 0..=MAX_LEVEL {
        let mut field = empty();
        field.ship.level = level;
        field.step(FIRE);
        assert_eq!(field.shots.len() as u32, 1 + 2 * level);
        let mut vx: Vec<f32> = field.shots.iter().map(|s| s.vx).collect();
        vx.sort_by(f32::total_cmp);
        assert_eq!(vx[level as usize], 0.0, "one goes straight up");
        assert!(
            vx.windows(2)
                .all(|w| (w[1] - w[0] - SPREAD_DX).abs() < 1e-5)
        );
    }
}

#[test]
fn spread_items_raise_the_level_up_to_the_cap_then_score() {
    let mut field = empty();
    for level in 1..=MAX_LEVEL {
        field.collect(Pickup::Spread, 0);
        assert_eq!(field.ship.level, level);
    }
    assert_eq!(field.score, 0);
    field.collect(Pickup::Spread, 0);
    assert_eq!((field.ship.level, field.score), (MAX_LEVEL, ITEM_POINTS));
    assert!(field.take_sounds().iter().all(|&s| s == Sound::PowerUp));
}

#[test]
fn losing_a_life_drops_the_spread_level_by_one_never_below_zero() {
    let mut field = empty();
    field.lives = 9;
    field.ship.level = MAX_LEVEL;
    for expected in (0..MAX_LEVEL).rev().chain([0, 0]) {
        assert_eq!(shoot_ship(&mut field), Event::ShipLost);
        assert_eq!(field.ship.level, expected);
        run(&mut field, NOTHING, RESPAWN_STEPS + INVULNERABLE_STEPS);
        assert!(field.vulnerable());
    }
}

#[test]
fn the_shield_takes_one_hit_then_the_ship_blinks() {
    let mut field = empty();
    field.collect(Pickup::Shield, 0);
    assert!(field.ship.shield);
    field.take_sounds();
    assert_eq!(shoot_ship(&mut field), Event::Nothing);
    assert_eq!((field.lives, field.ship.shield), (START_LIVES, false));
    assert_eq!(field.take_sounds(), [Sound::ShieldHit]);
    assert!(!field.vulnerable());
    // A bullet on the blinking ship does nothing ...
    field.bullets.push(bullet_at(field.ship.x, field.ship.y));
    run(&mut field, NOTHING, SHIELD_GRACE - 1);
    assert_eq!(field.lives, START_LIVES);
    // ... and once it stops blinking the next hit costs a life.
    field.bullets.clear();
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert_eq!(field.lives, START_LIVES - 1);
    assert_eq!(field.hits, 2);
    // A second shield item while shielded scores instead.
    field.collect(Pickup::Shield, 0);
    field.collect(Pickup::Shield, 0);
    assert_eq!(field.score, ITEM_POINTS);
}

#[test]
fn a_lost_ship_clears_the_bullets_and_the_next_comes_in_blinking() {
    let mut field = empty();
    field.bombs = 0;
    field.bullets.push(bullet_at(10.0, 10.0));
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert!(field.bullets.is_empty());
    assert!(field.take_sounds().contains(&Sound::PlayerHit));
    assert!(!field.ship.in_play());
    // No gun fires at a missing ship.
    field.enemies.push(parked(Kind::Turret, 120.0, 40.0));
    run(&mut field, NOTHING, RESPAWN_STEPS - 1);
    assert!(field.bullets.is_empty());
    field.step(NOTHING);
    assert!(field.ship.in_play());
    assert_eq!(field.ship.pos(), SHIP_START);
    assert_eq!(field.ship.invulnerable, INVULNERABLE_STEPS);
    assert_eq!(field.bombs, 0, "bombs are not handed back");
}

#[test]
fn the_last_ship_ends_the_game() {
    let mut field = empty();
    field.lives = 1;
    assert_eq!(shoot_ship(&mut field), Event::GameOver);
    assert_eq!(field.lives, 0);
    run(&mut field, NOTHING, RESPAWN_STEPS * 2);
    assert!(!field.ship.in_play(), "no new ship");
    assert!(!field.bomb());
}

#[test]
fn a_bomb_clears_bullets_and_hurts_everything_on_the_field() {
    let mut field = empty();
    field
        .bullets
        .extend([bullet_at(50.0, 50.0), bullet_at(200.0, 100.0)]);
    field.enemies.extend([
        parked(Kind::Dart, 40.0, 40.0),
        parked(Kind::Turret, 120.0, 60.0),
        parked(Kind::Gunship, 200.0, 60.0),
        // Not yet on the field: untouched.
        parked(Kind::Dart, 120.0, -30.0),
    ]);
    field.take_sounds();
    assert!(field.bomb());
    assert_eq!(field.bombs, START_BOMBS - 1);
    assert!(field.bullets.is_empty());
    let kinds: Vec<Kind> = field.enemies.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [Kind::Gunship, Kind::Dart]);
    assert_eq!(field.enemies[0].hp, Kind::Gunship.hp() - BOMB_DAMAGE);
    assert_eq!(field.score, Kind::Dart.points() + Kind::Turret.points());
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Bomb) && sounds.contains(&Sound::Explosion));
    // While it goes off no bullet lives and the ship cannot be hit.
    field.enemies.clear();
    assert!(!field.vulnerable());
    shoot_ship(&mut field);
    assert_eq!(field.hits, 0);
    assert!(field.bullets.is_empty());
    // No bombs, no bomb.
    field.bombs = 0;
    assert!(!field.bomb());
}

#[test]
fn a_bomb_hurts_a_boss_and_can_finish_it() {
    let mut field = empty();
    field.start_boss();
    let mut boss = field.boss.unwrap();
    assert!(field.bomb());
    assert_eq!(field.boss.unwrap().hp, boss.hp, "not while it comes in");
    boss.y = BOSS_Y;
    boss.hp = BOMB_BOSS_DAMAGE;
    field.boss = Some(boss);
    assert!(field.bomb());
    assert!(field.boss.is_none());
    assert_eq!(field.step(NOTHING), Event::StageClear);
}

#[test]
fn bomb_items_add_bombs_up_to_the_cap() {
    let mut field = empty();
    for bombs in START_BOMBS + 1..=MAX_BOMBS {
        field.collect(Pickup::Bomb, 0);
        assert_eq!(field.bombs, bombs);
    }
    field.collect(Pickup::Bomb, 0);
    assert_eq!((field.bombs, field.score), (MAX_BOMBS, ITEM_POINTS));
}

#[test]
fn a_marked_enemy_drops_its_item_and_the_ship_picks_it_up() {
    let mut field = empty();
    let mut dart = parked(Kind::Dart, SHIP_START.0, 100.0);
    dart.carries = Some(Pickup::Spread);
    field.enemies.push(dart);
    for _ in 0..30 {
        field.step(FIRE);
        if !field.drops.is_empty() {
            break;
        }
    }
    assert_eq!(field.drops.len(), 1, "it dropped the item");
    assert_eq!(field.score, Kind::Dart.points());
    field.take_sounds();
    for _ in 0..400 {
        field.step(NOTHING);
        if field.drops.is_empty() {
            break;
        }
    }
    assert_eq!(field.ship.level, 1);
    assert!(field.take_sounds().contains(&Sound::PowerUp));
}

#[test]
fn a_wave_marks_only_its_last_enemy() {
    let mut field = empty();
    field.spawn(Wave::Column { x: 100.0, count: 4 }, Some(Pickup::Bomb));
    run(&mut field, NOTHING, 4 * COLUMN_DELAY);
    let marks: Vec<bool> = field.enemies.iter().map(|e| e.carries.is_some()).collect();
    assert_eq!(marks, [false, false, false, true]);
}

#[test]
fn tough_enemies_take_several_shots_and_flash() {
    let mut field = empty();
    field
        .enemies
        .push(parked(Kind::Gunship, SHIP_START.0, 100.0));
    field.take_sounds();
    for _ in 0..40 {
        field.step(FIRE);
        if field.enemies[0].hp < Kind::Gunship.hp() {
            break;
        }
    }
    assert_eq!(field.enemies[0].hp, Kind::Gunship.hp() - items::SHOT_DAMAGE);
    assert_eq!(field.enemies[0].flash, FLASH_STEPS);
    assert!(field.take_sounds().contains(&Sound::Hit));
}

#[test]
fn an_enemy_that_rams_the_ship_costs_a_life_and_breaks() {
    let mut field = empty();
    field
        .enemies
        .push(parked(Kind::Dart, SHIP_START.0, SHIP_START.1));
    assert_eq!(field.step(NOTHING), Event::ShipLost);
    assert!(field.enemies.is_empty());
    // Ground turrets pass under the ship.
    let mut field = empty();
    field
        .enemies
        .push(parked(Kind::Turret, SHIP_START.0, SHIP_START.1));
    assert_eq!(field.step(NOTHING), Event::Nothing);
}

#[test]
fn an_extra_ship_comes_every_so_many_points_up_to_the_cap() {
    let mut field = empty();
    field.score = EXTRA_LIFE_EVERY - 1;
    assert_eq!(field.step(NOTHING), Event::Nothing);
    field.score = EXTRA_LIFE_EVERY;
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, START_LIVES + 1);
    assert!(field.take_sounds().contains(&Sound::ExtraLife));
    assert_eq!(field.step(NOTHING), Event::Nothing, "once per threshold");
    field.score = 2 * EXTRA_LIFE_EVERY;
    field.step(NOTHING);
    assert_eq!(field.lives, START_LIVES + 2);
    field.lives = MAX_LIVES;
    field.score = 3 * EXTRA_LIFE_EVERY;
    field.step(NOTHING);
    assert_eq!(field.lives, MAX_LIVES);
}

#[test]
fn turrets_aim_at_the_ship_but_never_from_close_by() {
    let mut field = empty();
    field.enemies.push(parked(Kind::Turret, 60.0, 40.0));
    field.step(NOTHING);
    assert_eq!(field.bullets.len(), 1);
    let b = field.bullets[0];
    let (dx, dy) = (field.ship.x - b.x, field.ship.y - b.y);
    assert!((b.vx * dy - b.vy * dx).abs() < 1e-3, "aimed at the ship");
    assert!((b.vx.hypot(b.vy) - bullet_speed(0)).abs() < 1e-4);

    let mut field = empty();
    field.ship.y = PLAYER_TOP;
    field.enemies.push(parked(
        Kind::Turret,
        field.ship.x,
        PLAYER_TOP - SAFE_FIRE_DISTANCE + 4.0,
    ));
    run(&mut field, NOTHING, 3 * fire_gap(0));
    assert!(field.bullets.is_empty(), "too close to fire");
}

#[test]
fn a_gunship_comes_down_hovers_fires_volleys_and_leaves() {
    let mut field = empty();
    field.spawn(Wave::Gunship { x: 60.0 }, None);
    let mut lowest: f32 = -100.0;
    let mut volleys = 0;
    for _ in 0..600 {
        let before = field.bullets.len();
        field.step(NOTHING);
        if field.bullets.len() >= before + 3 {
            volleys += 1;
        }
        if let Some(g) = field.enemies.first() {
            lowest = lowest.max(g.y);
        }
        field.bullets.clear();
    }
    assert_eq!(lowest, GUNSHIP_STOP);
    assert!(field.enemies.is_empty(), "it left");
    // The first comes half a gap after it stops.
    let gap = fire_gap(0);
    assert_eq!(volleys, (GUNSHIP_WAIT as u32 - gap / 2) / gap + 1);
}

#[test]
fn the_waves_come_in_their_shapes() {
    let mut field = empty();
    field.spawn(Wave::Vee { x: 120.0, arm: 2 }, None);
    let mut xs: Vec<f32> = field.enemies.iter().map(|e| e.x).collect();
    xs.sort_by(f32::total_cmp);
    assert_eq!(xs, [88.0, 104.0, 120.0, 136.0, 152.0]);
    let leader = field.enemies[0];
    assert!(
        field.enemies[1..].iter().all(|e| e.y < leader.y),
        "point first"
    );

    let mut field = empty();
    field.spawn(
        Wave::Sweep {
            left: false,
            y: 50.0,
            count: 3,
        },
        None,
    );
    let mut lowest: f32 = 0.0;
    for _ in 0..400 {
        field.step(NOTHING);
        for e in &field.enemies {
            lowest = lowest.max(e.y);
            assert!(e.x <= WIDTH + ENTRY);
        }
    }
    assert!((lowest - (50.0 + SWEEP_DIP)).abs() < 1.0, "{lowest}");
    assert!(field.enemies.is_empty(), "all crossed");
}

#[test]
fn later_stages_are_harder_up_to_fixed_caps() {
    for d in 1..=MAX_DIFFICULTY + 3 {
        assert!(bullet_speed(d) >= bullet_speed(d - 1));
        assert!(fire_gap(d) <= fire_gap(d - 1));
        assert!(enemy_speed(d) >= enemy_speed(d - 1));
        assert!(extra_enemies(d) >= extra_enemies(d - 1));
        assert!(boss_hp(d) >= boss_hp(d - 1));
        assert!(fan_count(d) >= fan_count(d - 1));
        assert!(fan_gap(d) <= fan_gap(d - 1));
        assert!(stream_gap(d) <= stream_gap(d - 1));
    }
    assert!(bullet_speed(1) > bullet_speed(0));
    assert!(fire_gap(1) < fire_gap(0));
    assert_eq!(difficulty(1), 0);
    assert_eq!(difficulty(100), MAX_DIFFICULTY);
    // The caps are reached, and hold for ever.
    let far = 1000;
    assert_eq!(bullet_speed(far), BULLET_SPEED_MAX);
    assert_eq!(bullet_speed(MAX_DIFFICULTY), BULLET_SPEED_MAX);
    assert_eq!(fire_gap(far), FIRE_GAP_FLOOR);
    assert_eq!(enemy_speed(far), ENEMY_SPEED_MAX);
    assert_eq!(extra_enemies(far), EXTRA_MAX);
    assert_eq!(boss_hp(far), BOSS_HP_MAX * HP_UNIT);
    assert_eq!(fan_count(far), FAN_MAX);
    assert_eq!(fan_gap(far), FAN_GAP_FLOOR);
    assert_eq!(stream_gap(far), STREAM_GAP_FLOOR);
    // Fair caps: bullets barely outrun the ship, and darts stay slower
    // than a shot.
    const { assert!(BULLET_SPEED_MAX <= SHIP_SPEED * 1.15) };
    const { assert!(DART_SPEED * ENEMY_SPEED_MAX < SHOT_SPEED / 2.0) };
    assert_eq!(FAN_MAX % 2, 1);
}

#[test]
fn the_fan_leaves_gaps_wider_than_the_ship() {
    // Neighbouring bullets of the widest fan, at the top of the ship's
    // zone (the nearest the ship gets to the boss), are further apart
    // than the ship's core plus a bullet on each side.
    let gap = FAN_ANGLE / (FAN_MAX - 1) as f32;
    let nearest = PLAYER_TOP - SHIP_HIT - (BOSS_Y + BOSS_H / 2.0);
    let room = 2.0 * nearest * (gap / 2.0).sin();
    assert!(room > 2.0 * (SHIP_HIT + BULLET_R) + 2.0, "{room}");
    let angles = fan_angles(FAN_MAX, 0.0);
    assert_eq!(angles.len() as u32, FAN_MAX);
    assert_eq!(angles[FAN_MAX as usize / 2], 0.0, "one straight down");
    assert!(angles.iter().all(|a| a.abs() <= FAN_ANGLE / 2.0));
    let turned = fan_angles(FAN_MAX, 0.5);
    assert!((turned[0] - angles[0] - gap / 2.0).abs() < 1e-6);
}

#[test]
fn per_part_motion_is_well_under_the_thinnest_contact() {
    let part = SUBSTEPS as f32;
    // A shot into a diving dart, and the ship dragged diagonally into the
    // fastest bullet.
    // The fastest and smallest shot the items can make, too, head on or
    // turned sideways by a seeker.
    let shot = (items::SHOT_SPEED_MAX + DART_SPEED * ENEMY_SPEED_MAX) / part;
    let sideways = (items::SHOT_SPEED_MAX + SWEEP_SPEED * ENEMY_SPEED_MAX) / part;
    let ship = (DRAG_SPEED * 2f32.sqrt() + BULLET_SPEED_MAX) / part;
    let (dart_w, dart_h) = Kind::Dart.size();
    assert!(shot < (items::SHOT_H_MIN + dart_h) / 2.0, "{shot}");
    assert!(sideways < (items::SHOT_W_MIN + dart_w) / 2.0, "{sideways}");
    assert!(ship < (SHIP_HIT + BULLET_R), "{ship}");
}

#[test]
fn a_shot_cannot_pass_a_fast_dart() {
    let speed = DART_SPEED * ENEMY_SPEED_MAX;
    // A plain shot, and the fastest, thinnest shard the items can make.
    let plain = Shot::fired(&Stats::default(), (0.0, 0.0), 0.0);
    let shard = Shot {
        vy: -items::SHOT_SPEED_MAX,
        w: items::SHOT_W_MIN,
        h: items::SHOT_H_MIN,
        ..plain
    };
    // Every start a step or two before they meet, every few tenths of a
    // pixel, and across the dart's width.
    for shot in [plain, shard] {
        for offset in 0..80 {
            for dx in [-6.0, 0.0, 6.0] {
                let mut field = empty();
                let dart = Enemy::new(Kind::Dart, (100.0, 40.0), Path::Line { vx: 0.0, vy: speed });
                field.enemies.push(dart);
                field.shots.push(Shot {
                    x: 100.0 + dx,
                    y: 40.0 + 12.0 + offset as f32 * 0.25,
                    ..shot
                });
                run(&mut field, NOTHING, 4);
                assert!(
                    field.enemies.is_empty(),
                    "{shot:?} offset {offset}, dx {dx}"
                );
            }
        }
    }
}

#[test]
fn a_fast_bullet_cannot_pass_a_ship_dragged_into_it() {
    let reach = SHIP_HIT + BULLET_R;
    for (sx, sy) in [
        (0.0, -1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (1.0, 0.0),
        (0.0, 1.0),
    ] {
        let (vx, vy): (f32, f32) = (DRAG_SPEED * sx, DRAG_SPEED * sy);
        let length = vx.hypot(vy);
        let (ux, uy) = (vx / length, vy / length);
        // Every path that passes the ship's centre within 90% of the reach.
        for lane in -9..=9 {
            for start in 0..8 {
                let lane = lane as f32 * reach / 10.0;
                let ahead = 30.0 + start as f32 * 0.7;
                let mut field = empty();
                field.ship.x = 120.0;
                field.ship.y = 230.0;
                let (x, y) = (
                    field.ship.x + ux * ahead - uy * lane,
                    field.ship.y + uy * ahead + ux * lane,
                );
                field.bullets.push(Bullet {
                    x,
                    y,
                    vx: -ux * BULLET_SPEED_MAX,
                    vy: -uy * BULLET_SPEED_MAX,
                });
                let target = Some((field.ship.x + sx * 200.0, field.ship.y + sy * 200.0));
                run(&mut field, Held { target, ..NOTHING }, 8);
                assert_eq!(field.hits, 1, "from {sx},{sy} lane {lane} ahead {ahead}");
            }
        }
    }
}

/// Stage `stage`'s script in the run seeded `seed`.
fn script(seed: u64, stage: u32) -> Vec<Cue> {
    generate(stage, &mut plan_rng(seed, stage))
}

#[test]
fn the_same_seed_makes_the_same_script() {
    for stage in 1..=9 {
        assert_eq!(script(5, stage), script(5, stage));
    }
    // A stage's script does not depend on the stages before it.
    let mut field = Field::new(5);
    field.start_stage(4);
    assert_eq!(field.script, script(5, 4));
    assert_eq!(Field::new(5).script, script(5, 1));
}

#[test]
fn different_seeds_make_different_scripts() {
    let first = script(1, 1);
    let differ = (2..=20).filter(|&seed| script(seed, 1) != first).count();
    assert!(differ >= 15, "{differ} of 19 differ");
    let stages = (2..=9).filter(|&stage| script(1, stage) != first).count();
    assert_eq!(stages, 8, "every stage differs from the first");
}

#[test]
fn the_scripts_are_well_formed() {
    let mut kinds = Vec::new();
    for seed in 1..=30 {
        for stage in 1..=9 {
            let at = format!("seed {seed} stage {stage}");
            let d = difficulty(stage);
            let plan = stages::plan(stage, &mut plan_rng(seed, stage));
            let spent: u32 = plan.iter().map(|p| p.block.cost).sum();
            assert!(spent <= stages::budget(d), "{at}: spent {spent}");
            assert!(plan.iter().all(|p| p.block.from <= d), "{at}");
            let guns: Vec<u32> = plan
                .iter()
                .filter(|p| p.block.has_turrets())
                .map(|p| p.at)
                .collect();
            assert!(
                guns.windows(2)
                    .all(|w| w[1] >= w[0] + stages::TURRET_SPACING),
                "{at}: turret blocks too close {guns:?}"
            );
            let script = script(seed, stage);
            assert!(script.windows(2).all(|w| w[0].at <= w[1].at), "{at}");
            assert!(
                script
                    .iter()
                    .all(|c| (stages::FIRST_CUE..=stages::LAST_CUE).contains(&c.at)),
                "{at}"
            );
            let drops: Vec<Pickup> = script.iter().filter_map(|c| c.drop).collect();
            assert_eq!(drops, stages::DROPS, "{at}: each drop on its own wave");
            let xs = script.iter().flat_map(|c| match c.wave {
                Wave::Column { x, .. } | Wave::Vee { x, .. } | Wave::Gunship { x } => vec![x],
                Wave::Turrets(guns) => guns.xs().to_vec(),
                Wave::Sweep { y, .. } => {
                    let half = Kind::Sweeper.size().1 / 2.0;
                    assert!(
                        y + SWEEP_DIP + half <= PLAYER_TOP,
                        "{at}: sweeps dip above the ship"
                    );
                    vec![]
                }
            });
            for x in xs {
                assert!((8.0..=WIDTH - 8.0).contains(&x), "{at}: x {x}");
            }
            if seed <= 3 {
                let mut field = empty();
                for cue in &script {
                    field.spawn(cue.wave, cue.drop);
                }
                run(&mut field, NOTHING, 100);
                kinds.extend(field.enemies.iter().map(|e| e.kind));
            }
        }
    }
    for kind in [Kind::Dart, Kind::Sweeper, Kind::Gunship, Kind::Turret] {
        assert!(kinds.contains(&kind), "no {kind:?}");
    }
}

#[test]
fn every_block_comes_in_at_its_difficulty() {
    for (stage, blocks) in [(1, 10), (3, 13)] {
        let names: std::collections::HashSet<&str> = (1..=30)
            .flat_map(|seed| stages::plan(stage, &mut plan_rng(seed, stage)))
            .map(|p| p.block.name)
            .collect();
        assert_eq!(names.len(), blocks, "stage {stage}: {names:?}");
    }
}

#[test]
fn a_stage_runs_its_waves_then_a_warning_then_the_boss() {
    let mut field = Field::new(3);
    let mut seen = 0;
    for _ in 0..STAGE_STEPS - 1 {
        field.step(NOTHING);
        seen = seen.max(field.enemies.len());
        field.bullets.clear();
        field.ship.invulnerable = 10;
    }
    assert!(seen > 0, "waves came");
    assert_eq!(field.next_cue, field.script.len(), "the whole script ran");
    field.enemies.clear();
    field.take_sounds();
    assert_eq!(field.step(NOTHING), Event::BossWarning);
    assert_eq!(field.take_sounds(), [Sound::BossWarning]);
    run(&mut field, NOTHING, WARNING_STEPS - 1);
    assert!(field.boss.is_none());
    field.step(NOTHING);
    let boss = field.boss.expect("the boss came");
    assert_eq!((boss.hp, boss.max_hp), (boss_hp(0), boss_hp(0)));
    assert!(boss.entering());
}

#[test]
fn the_boss_waits_for_a_lingering_wave_but_not_for_ever() {
    let mut field = Field::new(3);
    field.clock = STAGE_STEPS;
    field.next_cue = usize::MAX;
    field.enemies.push(parked(Kind::Turret, 30.0, 10.0));
    run(&mut field, NOTHING, LINGER_STEPS - 1);
    assert_eq!(field.leg, Leg::Waves);
    assert_eq!(field.step(NOTHING), Event::BossWarning);
}

#[test]
fn the_boss_swaps_attacks_and_its_fall_clears_the_stage() {
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    let mut attacks = Vec::new();
    for _ in 0..(BOSS_Y + BOSS_H) as u32 * 2 + 3 * ATTACK_STEPS {
        field.step(NOTHING);
        let attack = field.boss.unwrap().attack;
        if attacks.last() != Some(&attack) {
            attacks.push(attack);
        }
    }
    assert_eq!(
        attacks,
        [Attack::Fan, Attack::Stream, Attack::Fan, Attack::Stream]
    );
    let boss = field.boss.unwrap();
    assert!((boss.y - BOSS_Y).abs() < 1e-3);
    assert!((boss.x - WIDTH / 2.0).abs() <= BOSS_SWAY);

    field.boss.as_mut().unwrap().hp = 1;
    field.bullets.push(bullet_at(10.0, 200.0));
    field.ship.x = boss.x;
    field.take_sounds();
    let score = field.score;
    let mut events = Vec::new();
    for _ in 0..60 {
        events.push(field.step(FIRE));
        if field.boss.is_none() {
            break;
        }
    }
    assert_eq!(events.last(), Some(&Event::StageClear));
    assert_eq!(field.score - score, boss_points(0));
    assert!(field.bullets.is_empty());
    assert!(field.take_sounds().contains(&Sound::BossDown));
    // It leaves two pods to choose from, and the stage waits for a pick.
    assert_eq!(field.leg, Leg::Salvage);
    assert_eq!(field.pedestals.len(), 2);
    assert!(field.drops.is_empty());
}

#[test]
fn stages_follow_one_another_and_loop_harder() {
    let mut field = Field::new(5);
    for stage in 1..=7 {
        assert_eq!(field.stage, stage);
        assert_eq!(field.difficulty(), (stage - 1).min(MAX_DIFFICULTY));
        field.leg = Leg::Clear(1);
        assert_eq!(field.step(NOTHING), Event::StageStart);
        assert_eq!((field.leg, field.clock, field.next_cue), (Leg::Waves, 0, 0));
    }
    assert_eq!(field.stage, 8);
    assert_eq!(field.difficulty(), MAX_DIFFICULTY);
    // A looped stage brings more enemies in each wave.
    let count = |stage: u32| {
        let mut field = empty();
        field.stage = stage;
        field.spawn(Wave::Column { x: 100.0, count: 4 }, None);
        run(&mut field, NOTHING, 10 * COLUMN_DELAY);
        field.enemies.len() as u32
    };
    assert_eq!(count(1), 4);
    assert_eq!(count(4), 5);
    assert_eq!(count(50), 4 + EXTRA_MAX);
}

/// The rows of a plan with no hull (masts, pipes and arms may reach in).
fn open_rows(station: &Station) -> Vec<bool> {
    (0..station::PLAN_ROWS)
        .map(|row| (0..station::COLUMNS).all(|c| !station.tile(c, row).is_hull()))
        .collect()
}

#[test]
fn a_station_plan_is_the_same_for_the_same_seed() {
    let guns = [(60.0, 300.0), (180.0, 300.0)];
    for theme in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let a = Station::new(theme, 5, &guns);
        assert_eq!(a, Station::new(theme, 5, &guns), "{theme:?}");
        assert_ne!(a, Station::new(theme, 6, &guns), "{theme:?}");
    }
}

#[test]
fn stations_come_and_go_with_open_space_between() {
    use station::{GAP_MIN, OPEN_END, OPEN_START, PLAN_ROWS};
    for seed in 0..20 {
        for stage in 1..=3 {
            let mut field = Field::new(seed);
            for _ in 1..stage {
                field.leg = Leg::Clear(1);
                field.step(NOTHING);
            }
            let station = &field.station;
            let open = open_rows(station);
            // Open at both ends, so the plan starts open and repeats.
            assert!(open[..OPEN_START as usize].iter().all(|&o| o));
            assert!(open[(PLAN_ROWS - OPEN_END) as usize..].iter().all(|&o| o));
            // Structures and gaps of open space of at least `GAP_MIN` rows.
            let mut gaps = 0;
            let mut run = 0;
            let mut built = false;
            for &o in &open {
                if o {
                    run += 1;
                } else {
                    if run > 0 && built {
                        assert!(run >= GAP_MIN, "seed {seed} stage {stage}: {run}");
                        gaps += 1;
                    }
                    run = 0;
                    built = true;
                }
            }
            let hull = open.iter().filter(|&&o| !o).count();
            assert!(gaps >= 4, "seed {seed} stage {stage}: {gaps} gaps");
            assert!(
                (60..200).contains(&hull),
                "seed {seed} stage {stage}: {hull} station rows"
            );
        }
    }
}

#[test]
fn hull_edges_face_open_space() {
    let station = Field::new(3).station;
    let hull = |c, r| station.tile(c, r).is_hull();
    for row in 0..station::PLAN_ROWS {
        for column in 0..station::COLUMNS {
            let tile = station.tile(column, row);
            let up = hull(column, row + 1);
            let left = hull(column - 1, row);
            match tile {
                Tile::Top | Tile::TopRight => assert!(!up, "{column}, {row}"),
                Tile::TopLeft => assert!(!up && !left, "{column}, {row}"),
                Tile::Left => assert!(!left, "{column}, {row}"),
                Tile::PanelTopLeft | Tile::Window | Tile::Vent => {
                    assert!(up && left && hull(column, row - 1) && hull(column + 1, row))
                }
                _ => {}
            }
        }
    }
}

#[test]
fn each_station_has_its_own_pieces() {
    for (stage, theme) in [
        (1, Theme::Outpost),
        (2, Theme::Refinery),
        (3, Theme::Fortress),
    ] {
        assert_eq!(Theme::of_stage(stage), theme);
        assert_eq!(Theme::of_stage(stage + 3), theme);
    }
    let count = |field: &Field, tile: Tile| {
        (0..station::PLAN_ROWS)
            .flat_map(|r| (0..station::COLUMNS).map(move |c| (c, r)))
            .filter(|&(c, r)| field.station.tile(c, r) == tile)
            .count()
    };
    let mut field = Field::new(9);
    for kind in [Tile::Window, Tile::Special, Tile::PanelTopLeft, Tile::Top] {
        assert!(count(&field, kind) > 0, "{kind:?}");
    }
    assert_eq!(count(&field, Tile::Grate), 0, "grates are the refinery's");
    field.leg = Leg::Clear(1);
    field.step(NOTHING);
    assert_eq!(field.theme(), Theme::Refinery);
    assert!(count(&field, Tile::Grate) > 0);
}

#[test]
fn every_turret_rides_on_station_hull() {
    for seed in 1..=10 {
        let mut field = Field::new(seed);
        let mut seen = 0;
        for stage in 1..=3 {
            while field.stage == stage && field.leg == Leg::Waves {
                field.ship.invulnerable = 10;
                field.lives = 3;
                field.step(NOTHING);
                for turret in field.enemies.iter().filter(|e| e.kind == Kind::Turret) {
                    let r = turret.rect();
                    // Every corner of the turret (inset a pixel) is on hull.
                    for (x, y) in [
                        (r.x + 1.0, r.y + 1.0),
                        (r.x + r.w - 1.0, r.y + 1.0),
                        (r.x + 1.0, r.y + r.h - 1.0),
                        (r.x + r.w - 1.0, r.y + r.h - 1.0),
                    ] {
                        if !(0.0..HEIGHT).contains(&y) {
                            continue;
                        }
                        let world = field.scroll - y;
                        let tile = field.tile_at((x / TILE) as i32, (world / TILE).floor() as i64);
                        assert!(tile.is_hull(), "stage {stage}: {tile:?} under ({x}, {y})");
                        seen += 1;
                    }
                }
            }
            field.leg = Leg::Clear(1);
            field.step(NOTHING);
        }
        assert!(seen > 200, "seed {seed}: {seen}");
    }
}

#[test]
fn a_new_stage_jumps_to_open_space_and_its_station_comes_from_the_top() {
    let mut field = Field::new(1);
    field.leg = Leg::Clear(1);
    field.step(NOTHING);
    assert_eq!(field.stage, 2);
    let top = (field.scroll / TILE).floor() as i64;
    // Everything on screen is open space.
    for row in top - 41..=top {
        for column in 0..station::COLUMNS {
            assert_eq!(field.tile_at(column, row), Tile::Space);
        }
    }
    // The new station is laid out from just above the screen.
    let ahead = (top + 1..top + 200)
        .any(|row| (0..station::COLUMNS).any(|c| field.tile_at(c, row).is_hull()));
    assert!(ahead);
    assert_eq!(field.theme(), Theme::Refinery);
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = || {
        let mut field = Field::new(42);
        let mut log = Vec::new();
        for i in 0..1500u32 {
            let held = Held {
                left: i % 200 < 100,
                right: i % 200 >= 100,
                fire: true,
                ..NOTHING
            };
            field.step(held);
            log.push((field.score, field.lives, field.bullets.len()));
        }
        log
    };
    assert_eq!(play(), play());
}

/// The nine ways the autopilot can hold the keys.
const WAYS: [(i8, i8); 9] = [
    (0, 0),
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];
/// The autopilot looks this far ahead ...
const HORIZON: u32 = 45;
/// ... and thinks again this often.
const REPLAN: u32 = 4;
/// It likes to sit here.
const HOME: (f32, f32) = (WIDTH / 2.0, 250.0);

fn keys((x, y): (i8, i8)) -> Held {
    Held {
        left: x < 0,
        right: x > 0,
        up: y < 0,
        down: y > 0,
        ..NOTHING
    }
}

/// Steps holding `way` before the ship is hit (`HORIZON` if never).
fn clear_steps(field: &Field, way: (i8, i8)) -> u32 {
    let mut field = field.clone();
    let hits = field.hits;
    for step in 0..HORIZON {
        field.step(keys(way));
        if field.hits != hits {
            return step;
        }
    }
    HORIZON
}

/// Play `steps` steps without ever firing (so no enemy dies and every gun
/// keeps firing), steering only with the keys: every `REPLAN` steps pick
/// a way to hold that stays clear for `HORIZON` steps, the one ending
/// nearest `HOME` first. Returns the hits taken.
fn dodge(field: &mut Field, steps: u32) -> u32 {
    let hits = field.hits;
    let mut done = 0;
    while done < steps {
        let ends = |(x, y): (i8, i8)| {
            let far = SHIP_SPEED * HORIZON as f32;
            let end = (
                (field.ship.x + x as f32 * far).clamp(SHIP_LEFT, SHIP_RIGHT),
                (field.ship.y + y as f32 * far).clamp(PLAYER_TOP, SHIP_BOTTOM),
            );
            distance(end, HOME)
        };
        let mut ways = WAYS;
        ways.sort_by(|a, b| ends(*a).total_cmp(&ends(*b)));
        let way = ways
            .into_iter()
            .find(|&w| clear_steps(field, w) == HORIZON)
            .unwrap_or_else(|| {
                ways.into_iter()
                    .max_by_key(|&w| clear_steps(field, w))
                    .unwrap()
            });
        for _ in 0..REPLAN {
            field.step(keys(way));
        }
        done += REPLAN;
    }
    field.hits - hits
}

/// A stage's waves, then its boss (never falling) through both attacks
/// twice, for the autopilot: the hits taken in each, and the most bullets
/// on the field at once.
fn dodge_stage(seed: u64, stage: u32) -> (u32, u32, usize) {
    let mut field = Field::new(seed);
    field.start_stage(stage);
    let (mut waves, mut boss, mut most) = (0, 0, 0);
    while field.leg == Leg::Waves {
        waves += dodge(&mut field, REPLAN);
        most = most.max(field.bullets.len());
    }
    field.start_boss();
    field.boss.as_mut().unwrap().hp = u32::MAX;
    for _ in 0..(150 + 4 * ATTACK_STEPS) / REPLAN {
        boss += dodge(&mut field, REPLAN);
        most = most.max(field.bullets.len());
    }
    (waves, boss, most)
}

#[test]
fn every_wave_and_boss_attack_can_be_dodged_on_the_first_stages() {
    for seed in [1, 2] {
        for stage in 1..=3 {
            let (waves, boss, most) = dodge_stage(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage}");
            assert!(
                most >= 8,
                "seed {seed} stage {stage} fired only {most} at once"
            );
        }
    }
}

#[test]
fn every_wave_and_boss_attack_can_be_dodged_at_the_hardest() {
    for seed in [1, 2] {
        for stage in 7..=9 {
            assert_eq!(difficulty(stage), MAX_DIFFICULTY);
            let (waves, boss, most) = dodge_stage(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage}");
            assert!(
                most >= 12,
                "seed {seed} stage {stage} fired only {most} at once"
            );
        }
    }
}

/// The dodge tests over many seeds; slow, so run by hand:
/// `cargo test -p skyfire-core --release -- --ignored`.
#[test]
#[ignore]
fn every_seed_can_be_dodged() {
    for seed in 1..=20 {
        for stage in (1..=3).chain(7..=9) {
            let (waves, boss, _) = dodge_stage(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage}");
        }
    }
}

#[test]
fn a_ship_that_never_moves_does_not_last_at_the_hardest() {
    // So the autopilot's clean runs above are real dodging.
    let mut field = Field::new(8);
    field.stage = 8;
    field.lives = MAX_LIVES;
    while field.leg == Leg::Waves && field.lives > 0 {
        field.step(NOTHING);
    }
    assert!(field.hits >= 2, "{} hits", field.hits);
}

// Items.

/// Every order of `items` (all of them for up to six).
fn orders(items: &[Item]) -> Vec<Vec<Item>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut all = Vec::new();
    for (i, &first) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, first);
            all.push(order);
        }
    }
    all
}

#[test]
fn the_same_items_make_the_same_gun_in_any_order() {
    let all = orders(&Item::ALL);
    assert_eq!(all.len(), 720);
    let gun = Stats::from_items(&Item::ALL);
    for order in all {
        assert_eq!(Stats::from_items(&order), gun, "{order:?}");
    }
}

#[test]
fn each_item_changes_the_gun_as_it_says() {
    let plain = Stats::default();
    assert_eq!(
        (plain.damage, plain.cooldown, plain.shot_speed),
        (HP_UNIT, FIRE_COOLDOWN, SHOT_SPEED)
    );
    assert_eq!((plain.shot_w, plain.shot_h), (SHOT_W, SHOT_H));
    assert_eq!(plain.mods, ShotMods::default());
    let gun = |item: Item| Stats::from_items(&[item]);
    assert_eq!(gun(Item::FusionCell).damage, 15);
    assert_eq!(gun(Item::CoolantLoop).cooldown, FIRE_COOLDOWN - 1);
    let heavy = gun(Item::HeavySlugs);
    assert_eq!((heavy.damage, heavy.cooldown), (16, FIRE_COOLDOWN + 2));
    assert_eq!((heavy.shot_w, heavy.shot_h), (4.0, 12.0));
    let needle = gun(Item::NeedleRounds);
    assert_eq!((needle.mods.pierce, needle.shot_w), (1, 1.0));
    assert_eq!(gun(Item::ShatterShells).mods.split, 2);
    let seeker = gun(Item::SeekerChip);
    assert_eq!(seeker.shot_speed, SHOT_SPEED - 1.0);
    assert!(seeker.mods.homing > 0.0);
    // Added amounts come before factors: a fusion cell's half hit is
    // multiplied by heavy slugs too.
    let both = Stats::from_items(&[Item::HeavySlugs, Item::FusionCell]);
    assert_eq!(both.damage, 24);
}

#[test]
fn no_pile_of_items_breaks_the_guns_limits() {
    let pile: Vec<Item> = Item::ALL.iter().flat_map(|&i| [i; 10]).collect();
    for items in [&pile[..], &Item::ALL[..], &[]] {
        let gun = Stats::from_items(items);
        assert!((items::DAMAGE_MIN..=items::DAMAGE_MAX).contains(&gun.damage));
        assert!((items::COOLDOWN_MIN..=items::COOLDOWN_MAX).contains(&gun.cooldown));
        assert!((items::SHOT_SPEED_MIN..=items::SHOT_SPEED_MAX).contains(&gun.shot_speed));
        assert!((items::SHOT_W_MIN..=items::SHOT_W_MAX).contains(&gun.shot_w));
        assert!((items::SHOT_H_MIN..=items::SHOT_H_MAX).contains(&gun.shot_h));
        assert!(gun.mods.pierce <= items::PIERCE_MAX);
        assert!(gun.mods.split <= items::SPLIT_MAX);
        assert!(gun.mods.homing <= items::HOMING_MAX);
    }
    // Ten coolant loops still leave the floor.
    let cold = Stats::from_items(&[Item::CoolantLoop; 10]);
    assert_eq!(cold.cooldown, items::COOLDOWN_MIN);
}

#[test]
fn every_item_has_a_short_name_a_flavour_line_and_a_pool() {
    let mut names = Vec::new();
    for item in Item::ALL {
        let info = item.info();
        assert!(!info.name.is_empty() && info.name.len() <= items::NAME_MAX);
        assert!(!info.flavour.is_empty() && info.flavour.len() <= items::FLAVOUR_MAX);
        assert!((1..=3).contains(&info.quality), "{item:?}");
        assert!(info.pools.contains(&Pool::Boss));
        assert!(!names.contains(&info.name));
        names.push(info.name);
    }
}

/// A shot from the gun `items` make, going straight up from `(x, y)`.
fn shot_with(items: &[Item], x: f32, y: f32) -> Shot {
    Shot::fired(&Stats::from_items(items), (x, y), 0.0)
}

/// A still enemy of `kind` with its own id.
fn tagged(kind: Kind, id: u32, x: f32, y: f32) -> Enemy {
    Enemy {
        id,
        ..parked(kind, x, y)
    }
}

#[test]
fn a_piercing_shot_passes_through_one_enemy_and_stops_in_the_next() {
    let mut field = empty();
    for (id, y) in [(1, 120.0), (2, 90.0), (3, 60.0)] {
        field.enemies.push(tagged(Kind::Dart, id, 100.0, y));
    }
    field
        .shots
        .push(shot_with(&[Item::NeedleRounds], 100.0, 150.0));
    run(&mut field, NOTHING, 15);
    let left: Vec<u32> = field.enemies.iter().map(|e| e.id).collect();
    assert_eq!(left, [3]);
    assert!(field.shots.is_empty());
    // It hits a tough enemy once, not on every part of every step.
    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 100.0, 100.0));
    field
        .shots
        .push(shot_with(&[Item::NeedleRounds], 100.0, 130.0));
    run(&mut field, NOTHING, 25);
    assert_eq!(field.enemies[0].hp, Kind::Gunship.hp() - items::SHOT_DAMAGE);
    assert!(field.shots.is_empty(), "gone off the top");
}

#[test]
fn a_shattering_shot_bursts_into_two_shards_that_do_not_burst_again() {
    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 100.0, 100.0));
    field
        .shots
        .push(shot_with(&[Item::ShatterShells], 100.0, 130.0));
    // Step until the hit.
    for _ in 0..10 {
        field.step(NOTHING);
        if field.enemies[0].hp < Kind::Gunship.hp() {
            break;
        }
    }
    assert_eq!(field.shots.len(), 2);
    let shards = field.shots.clone();
    for shard in &shards {
        assert_eq!(shard.mods.split, 0);
        assert_eq!(shard.damage, items::SHOT_DAMAGE / 2);
        assert_eq!(shard.last_hit, Some(1));
        assert!(shard.vy < 0.0, "still going up");
        let speed = shard.vx.hypot(shard.vy);
        assert!((speed - SHOT_SPEED).abs() < 1e-3);
    }
    assert!(shards[0].vx * shards[1].vx < 0.0, "one each way");
    // They pass the gunship they came from, then hit others but make no
    // shards of their own.
    let hp = field.enemies[0].hp;
    for (i, shard) in shards.iter().enumerate() {
        let x = shard.x + shard.vx * 5.0;
        field.enemies.push(tagged(
            Kind::Gunship,
            2 + i as u32,
            x,
            shard.y + shard.vy * 5.0,
        ));
    }
    run(&mut field, NOTHING, 8);
    assert_eq!(field.enemies[0].hp, hp);
    assert!(field.enemies[1..].iter().all(|e| e.hp < Kind::Gunship.hp()));
    assert!(field.shots.is_empty());
}

#[test]
fn a_seeking_shot_turns_towards_the_nearest_enemy_a_little_each_step() {
    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 130.0, 80.0));
    field
        .shots
        .push(shot_with(&[Item::SeekerChip], 100.0, 160.0));
    let limit = Stats::from_items(&[Item::SeekerChip]).mods.homing;
    let mut heading = -PI / 2.0;
    let mut hit = false;
    for step in 0..30 {
        field.step(NOTHING);
        let Some(shot) = field.shots.first() else {
            hit = true;
            break;
        };
        let now = shot.vy.atan2(shot.vx);
        if step == 0 {
            assert!(now > heading, "it turns right, towards the enemy");
        }
        assert!(
            (now - heading).abs() <= limit + 1e-4,
            "at most its limit a step"
        );
        heading = now;
    }
    assert!(hit, "it found the enemy off to the side");
    assert!(field.enemies[0].hp < Kind::Gunship.hp());
    // A plain shot fired the same way misses.
    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 130.0, 80.0));
    field.shots.push(shot_with(&[], 100.0, 160.0));
    run(&mut field, NOTHING, 30);
    assert_eq!(field.enemies[0].hp, Kind::Gunship.hp());
}

#[test]
fn shards_of_a_seeking_shot_seek_too() {
    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 100.0, 100.0));
    let both = [Item::ShatterShells, Item::SeekerChip];
    field.shots.push(shot_with(&both, 100.0, 130.0));
    for _ in 0..10 {
        field.step(NOTHING);
        if field.shots.len() == 2 {
            break;
        }
    }
    assert_eq!(field.shots.len(), 2);
    assert!(field.shots.iter().all(|s| s.mods.homing > 0.0));
    // A second enemy off to one side pulls both shards round.
    field.enemies.push(tagged(Kind::Gunship, 2, 40.0, 50.0));
    let before: Vec<f32> = field.shots.iter().map(|s| s.vx).collect();
    field.step(NOTHING);
    for (shot, vx) in field.shots.iter().zip(before) {
        assert!(shot.vx < vx, "turned left");
    }
}

#[test]
fn the_ships_shots_never_pass_their_cap() {
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.ship.level = MAX_LEVEL;
    for item in Item::ALL {
        field.take_item(item);
    }
    // Tough targets everywhere, so shots split and pierce all the time.
    for i in 0..8 {
        let mut gunship = tagged(Kind::Gunship, i + 1, 20.0 + 28.0 * i as f32, 40.0);
        gunship.hp = u32::MAX;
        field.enemies.push(gunship);
    }
    let mut most = 0;
    for _ in 0..600 {
        field.step(FIRE);
        most = most.max(field.shots.len());
        assert!(field.shots.len() <= MAX_SHOTS);
    }
    assert!(most > 40, "only {most} shots");
}

/// A field whose boss has just fallen, its pods on the way down.
fn salvage(seed: u64) -> Field {
    let mut field = Field::new(seed);
    field.leg = Leg::Boss;
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    let boss = field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    field.ship.x = boss.x;
    while field.boss.is_some() {
        field.step(FIRE);
    }
    field.shots.clear();
    field
}

/// Step until the pods have come to rest.
fn settle(field: &mut Field) {
    while !field.pedestals.iter().all(Pedestal::stopped) {
        field.step(NOTHING);
    }
}

#[test]
fn a_fallen_boss_leaves_two_pods_and_taking_one_takes_both() {
    let mut field = salvage(3);
    assert_eq!(field.leg, Leg::Salvage);
    let offers: Vec<Item> = field.pedestals.iter().map(|p| p.item).collect();
    assert_eq!(offers.len(), 2);
    assert_ne!(offers[0], offers[1]);
    // Nothing is taken on the way down (the pod passes the ship), and the
    // stage waits.
    field.ship.x = field.pedestals[0].x;
    field.ship.y = items::PEDESTAL_Y - 20.0;
    settle(&mut field);
    assert!(field.items.is_empty());
    field.ship.y = SHIP_START.1;
    run(&mut field, NOTHING, 500);
    assert_eq!(field.leg, Leg::Salvage, "it waits for a pick");
    let pod = field.pedestals[1];
    (field.ship.x, field.ship.y) = (pod.x, pod.y);
    field.take_sounds();
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!(field.items, [offers[1]]);
    assert_eq!(field.stats, Stats::from_items(&[offers[1]]));
    assert!(field.pedestals.is_empty(), "the other pod goes");
    assert_eq!(field.leg, Leg::Clear(CLEAR_STEPS));
    assert!(field.take_sounds().contains(&Sound::Item));
    // Then the next stage, as before.
    run(&mut field, NOTHING, CLEAR_STEPS);
    assert_eq!(field.stage, 2);
}

#[test]
fn the_offers_depend_on_the_seed_alone() {
    let offers = |field: &mut Field| {
        field.offer_items();
        let items: Vec<Item> = field.pedestals.iter().map(|p| p.item).collect();
        field.pedestals.clear();
        items
    };
    let mut fresh = Field::new(11);
    let mut played = Field::new(11);
    // Play a while first: turrets draw from the fight's generator.
    for i in 0..2000u32 {
        let held = Held {
            left: i % 300 < 150,
            right: i % 300 >= 150,
            ..FIRE
        };
        played.step(held);
    }
    for _ in 0..3 {
        assert_eq!(offers(&mut fresh), offers(&mut played));
    }
    // Some other seed offers something else first.
    let first = offers(&mut Field::new(11));
    assert!((12..40).any(|seed| offers(&mut Field::new(seed)) != first));
}

#[test]
fn no_item_is_offered_twice_and_a_spent_pool_drops_a_spread() {
    let mut field = Field::new(5);
    let mut offered = Vec::new();
    while field.offer_items() {
        offered.extend(field.pedestals.drain(..).map(|p| p.item));
    }
    let mut sorted = offered.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), offered.len(), "{offered:?}");
    assert_eq!(sorted, Item::ALL);
    // With every item offered, the boss drops a wider shot instead.
    let mut field = Field::new(5);
    field.seen = Item::ALL.iter().fold(0, |set, i| set | i.bit());
    field.leg = Leg::Boss;
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    let boss = field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    field.ship.x = boss.x;
    while field.boss.is_some() {
        field.step(FIRE);
    }
    assert!(field.pedestals.is_empty());
    assert_eq!(field.leg, Leg::Clear(CLEAR_STEPS));
    assert_eq!(field.drops.last().map(|d| d.item), Some(Pickup::Spread));
}

#[test]
fn the_same_seed_with_the_same_items_plays_the_same_game() {
    let play = || {
        let mut field = Field::new(42);
        field.ship.level = 2;
        for item in Item::ALL {
            field.take_item(item);
        }
        let mut log = Vec::new();
        for i in 0..1500u32 {
            let held = Held {
                left: i % 200 < 100,
                right: i % 200 >= 100,
                fire: true,
                ..NOTHING
            };
            field.step(held);
            let shots: f32 = field.shots.iter().map(|s| s.x + s.y).sum();
            log.push((field.score, field.lives, field.shots.len(), shots.to_bits()));
        }
        log
    };
    assert_eq!(play(), play());
}
