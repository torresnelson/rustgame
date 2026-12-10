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

/// Start the next zone's leg A (a new map, its pools and shields).
fn next_zone(field: &mut Field) {
    field.start_stage(zone_stage(field.zone() + 1, 1));
}

/// The field at the gate of zone `zone` (its leg D just left).
fn at_gate(pace: Pace, zone: u32) -> Field {
    let mut field = Field::new(5);
    field.set_pace(pace);
    field.start_stage(zone_stage(zone, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    field.leave_stage();
    field
}

/// An enemy of `kind` standing still at `(x, y)`.
fn parked(kind: Kind, x: f32, y: f32) -> Enemy {
    Enemy::new(kind, (x, y), Path::Line { vx: 0.0, vy: 0.0 })
}

/// `enemy` as if it had flown `QUICK_AGE` steps: no quick kill.
fn aged(mut enemy: Enemy) -> Enemy {
    enemy.time = QUICK_AGE as f32;
    enemy.age = QUICK_AGE;
    enemy
}

fn bullet_at(x: f32, y: f32) -> Bullet {
    Bullet {
        x,
        y,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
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

/// Steps a drag takes to bring the ship `dx` px across from its start.
fn drag_steps(dx: f32) -> u32 {
    let mut field = empty();
    let goal = (SHIP_START.0 + dx, SHIP_START.1);
    let held = Held {
        target: Some(goal),
        ..NOTHING
    };
    (1..=100)
        .find(|_| {
            field.step(held);
            field.ship.pos() == goal
        })
        .unwrap_or(u32::MAX)
}

#[test]
fn a_fast_drag_lands_in_eight_steps() {
    // A 40 px dodge in 8 steps, a 120 px flick in 24: twice the keys'
    // pace (16 and 48), no longer 2.8 times.
    assert!(drag_steps(-40.0) <= 8, "{}", drag_steps(-40.0));
    assert!(drag_steps(40.0) > 6, "{}", drag_steps(40.0));
    assert!(drag_steps(110.0) <= 24, "{}", drag_steps(110.0));
    assert!(drag_steps(-112.0) <= 24, "{}", drag_steps(-112.0));
    let mut field = empty();
    field.ship.x = SHIP_LEFT;
    let goal = (SHIP_LEFT + 120.0, SHIP_START.1);
    let held = Held {
        target: Some(goal),
        ..NOTHING
    };
    run(&mut field, held, 23);
    assert_ne!(field.ship.pos(), goal, "not before step 24");
    field.step(held);
    assert_eq!(field.ship.pos(), goal);
}

#[test]
fn keys_still_move_at_ship_speed() {
    let mut field = empty();
    let (x, y) = field.ship.pos();
    field.step(Held {
        left: true,
        up: true,
        ..NOTHING
    });
    assert_eq!(field.ship.pos(), (x - SHIP_SPEED, y - SHIP_SPEED));
    const { assert!(SHIP_SPEED < DRAG_SPEED) };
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
        field.collect(Pickup::Gun(Family::Fan), 0);
        assert_eq!(field.ship.level, level);
    }
    assert_eq!(field.score, 0);
    field.collect(Pickup::Gun(Family::Fan), 0);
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
fn the_full_fan_is_three_narrow_shots() {
    // Round eight: the gun stops at level 1, and its fan is about 42 px
    // wide (plus the 6 px at the nose) 280 px up.
    let mut field = empty();
    field.ship.level = MAX_LEVEL;
    field.step(FIRE);
    assert_eq!(field.shots.len(), 3);
    let steps = 280.0 / SHOT_SPEED;
    let xs: Vec<f32> = field.shots.iter().map(|s| s.x + s.vx * steps).collect();
    let width =
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
    assert!((40.0..=50.0).contains(&width), "{width}");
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
        aged(parked(Kind::Dart, 40.0, 40.0)),
        aged(parked(Kind::Turret, 120.0, 60.0)),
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
    let mut dart = aged(parked(Kind::Dart, SHIP_START.0, 100.0));
    dart.carries = Some(Pickup::Gun(Family::Fan));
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
fn each_extra_ship_costs_more_than_the_last() {
    // 60 000, 180 000, 420 000, 900 000: each gap twice the last.
    let mut field = empty();
    for (n, at) in [60_000, 180_000, 420_000, 900_000].into_iter().enumerate() {
        field.lives = START_LIVES;
        assert_eq!(field.next_ship_at(), at, "ship {}", n + 1);
        field.score = at - 1;
        assert_eq!(field.step(NOTHING), Event::Nothing);
        field.score = at;
        assert_eq!(field.step(NOTHING), Event::ExtraLife);
        assert_eq!(field.lives, START_LIVES + 1);
        assert!(field.take_sounds().contains(&Sound::ExtraLife));
        assert_eq!(field.step(NOTHING), Event::Nothing, "once per threshold");
        assert_eq!(field.ships_earned, n as u32 + 1);
    }
    // The nth ship at 60 000 (2^n - 1).
    assert_eq!(field.next_ship_at(), 60_000 * 31);
}

#[test]
fn the_stock_holds_four_ships_at_most() {
    assert_eq!(MAX_LIVES, 4);
    let mut field = empty();
    field.lives = MAX_LIVES - 1;
    field.score = field.next_ship_at();
    field.step(NOTHING);
    assert_eq!(field.lives, MAX_LIVES);
    field.score = field.next_ship_at();
    field.step(NOTHING);
    assert_eq!(field.lives, MAX_LIVES);
}

#[test]
fn a_ship_earned_on_a_full_stock_pays_points() {
    let mut field = empty();
    field.lives = MAX_LIVES;
    let at = field.next_ship_at();
    field.score = at;
    field.take_sounds();
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, MAX_LIVES);
    assert_eq!(field.score, at + FULL_STOCK_POINTS);
    assert!(field.take_sounds().contains(&Sound::ExtraLife));
    // A FULL pop over the ship, scoring nothing as a kill.
    let pop = field.pops.last().unwrap();
    assert!(pop.full && pop.points == 0, "{pop:?}");
    // The schedule moved on all the same.
    assert!(field.next_ship_at() > at);
}

#[test]
fn a_big_score_jump_grants_one_ship_a_step() {
    // A victory bonus passes two thresholds: two ships, on two steps.
    let mut field = empty();
    field.lives = 1;
    field.score = 300_000;
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, 2);
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, 3);
    assert_eq!(field.step(NOTHING), Event::Nothing);
    assert_eq!(field.next_ship_at(), 420_000);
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
    for d in 1..=DANGER_MAX + 3 {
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
    assert_eq!(difficulty(100), DANGER_MAX);
    // The caps are reached, and hold for ever.
    let far = 1000;
    assert_eq!(bullet_speed(far), BULLET_SPEED_MAX);
    assert_eq!(bullet_speed(DANGER_MAX), BULLET_SPEED_MAX);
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
    // (Round eight: the RAY's fastest bolt is capped there too.)
    let fastest_gun = Stats {
        shot_speed: items::SHOT_SPEED_MAX,
        ..Stats::default()
    };
    for family in Family::ALL {
        let gun = family.gun(&fastest_gun, MAX_LEVEL);
        assert!(gun.shot_speed <= items::SHOT_SPEED_MAX, "{family:?}");
        assert!(gun.shot_h >= items::SHOT_H_MIN, "{family:?}");
    }
    let shot = (items::SHOT_SPEED_MAX + DART_SPEED * ENEMY_SPEED_MAX) / part;
    let sideways = (items::SHOT_SPEED_MAX + SWEEP_SPEED * ENEMY_SPEED_MAX) / part;
    let ship = (DRAG_SPEED * 2f32.sqrt() + BULLET_SPEED_MAX) / part;
    let (dart_w, dart_h) = Kind::Dart.size();
    assert!(shot < (items::SHOT_H_MIN + dart_h) / 2.0, "{shot}");
    assert!(sideways < (items::SHOT_W_MIN + dart_w) / 2.0, "{sideways}");
    assert!(ship < (SHIP_HIT + BULLET_R), "{ship}");
    // The fastest ship the items make, with the smallest core, into the
    // fastest bullet (a late lap's revenge bullet).
    let fastest = (items::DRAG_MAX * 2f32.sqrt() + BULLET_SPEED_MAX) / part;
    assert!(fastest < items::HIT_MIN + BULLET_R, "{fastest}");
    let late = (items::DRAG_MAX * 2f32.sqrt() + REVENGE_SPEED_LATE_MAX) / part;
    assert!(late < items::HIT_MIN + BULLET_R, "{late}");
    const { assert!(items::SPEED_MAX <= items::DRAG_MAX) };
    // The smallest new kind, a hunter, at its fastest down and sideways;
    // it stays slower than a dart, its turn slower than the slowest ship
    // the items make, and mines slower than any bullet.
    let (vy, vx) = (
        HUNTER_SPEED * ENEMY_SPEED_MAX,
        HUNTER_TURN * ENEMY_SPEED_MAX,
    );
    let (hunter_w, hunter_h) = Kind::Hunter.size();
    let head_on = (items::SHOT_SPEED_MAX + vy) / part;
    let across = (items::SHOT_SPEED_MAX + vx) / part;
    assert!(head_on < (items::SHOT_H_MIN + hunter_h) / 2.0, "{head_on}");
    assert!(across < (items::SHOT_W_MIN + hunter_w) / 2.0, "{across}");
    assert!(vx.hypot(vy) < DART_SPEED * ENEMY_SPEED_MAX);
    const { assert!(HUNTER_TURN * ENEMY_SPEED_MAX < items::SPEED_MIN) };
    const { assert!(SCROLL_SPEED <= BULLET_SPEED_MAX) };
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
                    ttl: None,
                    revenge: false,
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

/// `script` with every gun pod back to `stages::DROPS`'s placeholder:
/// the plan alone, before the field letters its pods (round eight).
fn unlettered(script: &[Cue]) -> Vec<Cue> {
    script
        .iter()
        .map(|&cue| match cue.drop {
            Some(Pickup::Gun(_)) => Cue {
                drop: Some(Pickup::Gun(Family::Fan)),
                ..cue
            },
            _ => cue,
        })
        .collect()
}

#[test]
fn the_same_seed_makes_the_same_script() {
    for stage in 1..=9 {
        assert_eq!(script(5, stage), script(5, stage));
    }
    // A stage's script does not depend on the stages before it.
    let mut field = Field::new(5);
    field.start_stage(3);
    assert_eq!(unlettered(&field.script), script(5, 3));
    assert_eq!(unlettered(&Field::new(5).script), script(5, 1));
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
            let freighters = script
                .iter()
                .filter(|c| matches!(c.wave, Wave::Freighter { .. }))
                .count();
            assert!(freighters <= 1, "{at}: {freighters} freighters");
            let xs = script.iter().flat_map(|c| match c.wave {
                Wave::Column { x, .. }
                | Wave::Vee { x, .. }
                | Wave::Gunship { x }
                | Wave::Hunters { x, .. }
                | Wave::Stackers { x, .. } => vec![x],
                Wave::Waller { .. } => vec![],
                Wave::Freighter { x } => {
                    let half = Kind::Freighter.size().0 / 2.0;
                    assert!((half..=WIDTH - half).contains(&x), "{at}: freighter {x}");
                    vec![x]
                }
                Wave::Turrets(guns) => guns.xs().to_vec(),
                Wave::Layers { y, .. } => {
                    let low = y + LAYER_DIP + Kind::Layer.size().1;
                    assert!(y <= 60.0 && low <= PLAYER_TOP, "{at}: layers fly high");
                    vec![]
                }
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
                    field.spawn_led(cue.wave, cue.drop, cue.elite);
                }
                run(&mut field, NOTHING, 100);
                kinds.extend(field.enemies.iter().map(|e| e.kind));
            }
        }
    }
    let all = [
        Kind::Dart,
        Kind::Sweeper,
        Kind::Gunship,
        Kind::Turret,
        Kind::Freighter,
        Kind::Layer,
        Kind::Hunter,
    ];
    for kind in all {
        assert!(kinds.contains(&kind), "no {kind:?}");
    }
}

/// FNV-1a over `text`: a hash that never changes between builds.
fn fnv(hash: u64, text: &str) -> u64 {
    text.bytes().fold(hash, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The hash of every lap 1 script of seeds 0 to 199, stages 1 to 8, on
/// each fight node.
fn lap_one_scripts_hash() -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325;
    for seed in 0..200 {
        for stage in 1..=RUN_STAGES {
            for node in [Node::Normal, Node::Hard, Node::Nest] {
                let mut field = Field::new(seed);
                field.node = node;
                field.start_stage(stage);
                hash = fnv(hash, &format!("{:?}", unlettered(&field.script)));
            }
        }
    }
    hash
}

#[test]
fn lap_one_scripts_are_unchanged_on_200_seeds() {
    // Recorded before lap 2 brought blocks of its own.
    assert_eq!(lap_one_scripts_hash(), LAP_ONE_SCRIPTS);
}

/// [`lap_one_scripts_hash`] before round two's lap blocks (round eight:
/// re-recorded for the `Pickup::Gun` name, gun letters left out; round
/// fifteen for the zones' bases and leg D's short waves; round sixteen,
/// phase 6, for leg D's 30 s of waves).
const LAP_ONE_SCRIPTS: u64 = 4_998_682_816_724_212_921;

/// The hash of fights played by keys alone (no drag, no salvage), each
/// set up by `setup` first: seeds 1 to 12, a random way held 15 steps,
/// fire held, the ship stock topped up, the Dilator fired at step 900;
/// every step's enemies, bullets, boss, ship, score, clock and danger,
/// until the fight ends or 4 000 steps pass.
fn fights_hash(setup: fn(&mut Field)) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325;
    for seed in 1..=12 {
        let mut field = Field::new(seed);
        setup(&mut field);
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut way = (0, 0);
        for step in 0..4_000u32 {
            if !matches!(field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss) {
                break;
            }
            if step.is_multiple_of(15) {
                way = WAYS[rng.usize(..WAYS.len())];
            }
            if step == 900 {
                field.active = Some(Item::Dilator);
                field.charge = field.full_charge().unwrap_or(0);
                field.use_active();
            }
            field.lives = START_LIVES;
            let event = field.step(Held {
                fire: true,
                ..keys(way)
            });
            let state = format!(
                "{event:?}{:?}{:?}{:?}{:?}{} {} {} {}",
                field.enemies,
                field.bullets,
                field.boss,
                field.ship,
                field.score,
                field.clock,
                field.combat,
                field.difficulty()
            );
            hash = fnv(hash, &state);
        }
    }
    hash
}

/// [`fights_hash`] on master before round four's pace (round eight:
/// re-recorded for the gun families and the level cap; round nine for
/// the gear's grace in lap 1 sectors 1 and 2; round fourteen for the
/// per-sector loot streams: another cargo item, once taken, changes the
/// gun).
/// Round fifteen: zones of four legs change every base past leg 2.
/// Round sixteen phase 2: fight legs end with a warden (its share of
/// the hit points, one attack, its cap and clock), so the fights move.
/// Phase 4: a warden is hit on its own hull (SKIFF, PICKET), not its
/// kind's, with half (not three fifths) of the hit points, and a
/// beacon may stand on leg C.
/// Phase 5: re-recorded for the two new fields every enemy prints
/// (`gap`, `regrouped`); zone 1's play is unchanged.
const FULL_PACE_FIGHTS: u64 = 5_125_608_733_730_217_460;

#[test]
fn full_pace_is_unchanged() {
    assert_eq!(fights_hash(|_| {}), FULL_PACE_FIGHTS);
    assert_eq!(
        fights_hash(|field| field.set_pace(Pace::Full)),
        FULL_PACE_FIGHTS
    );
    assert_ne!(
        fights_hash(|field| field.set_pace(Pace::Cadet)),
        FULL_PACE_FIGHTS
    );
}

#[test]
fn every_cadet_ship_comes_shielded() {
    for pace in [Pace::Full, Pace::Cadet] {
        let cadet = pace == Pace::Cadet;
        let mut field = Field::new(3);
        field.set_pace(pace);
        assert_eq!(field.ship.shield, cadet, "{pace:?}: the first ship");
        field.enemies.clear();
        field.pending.clear();
        let mut lost = 0;
        for hit in 0..2 {
            field.ship.invulnerable = 0;
            field.bullets.push(bullet_at(field.ship.x, field.ship.y));
            let event = field.step(NOTHING);
            // CADET's shield takes the first hit of every ship.
            let expected = if cadet && hit == 0 {
                Event::Nothing
            } else {
                Event::ShipLost
            };
            assert_eq!(event, expected, "{pace:?} hit {hit}");
            lost += u32::from(event == Event::ShipLost);
            if event == Event::ShipLost {
                break;
            }
        }
        assert_eq!(lost, 1, "{pace:?}");
        assert!(!field.ship.shield);
        for _ in 0..RESPAWN_STEPS {
            field.bullets.clear();
            field.step(NOTHING);
        }
        assert!(field.ship.in_play(), "{pace:?}");
        assert_eq!(field.ship.shield, cadet, "{pace:?}: the next ship");
    }
}

/// Lose the ship in play bare, wait for the next: is it shielded?
fn next_ship_shielded(field: &mut Field) -> bool {
    field.enemies.clear();
    field.pending.clear();
    field.lives = START_LIVES;
    field.ship.shield = false;
    field.ship.invulnerable = 0;
    assert_eq!(shoot_ship(field), Event::ShipLost);
    while !field.ship.in_play() {
        field.bullets.clear();
        field.step(NOTHING);
    }
    field.ship.shield
}

#[test]
fn rookie_ships_come_shielded_only_in_sector_1() {
    // Round thirteen, decision 1 B: sector 1 only (round seven's 1 C
    // shielded sectors 1 and 2); the graduation keeps its sector.
    assert_eq!(LAUNCH_SHIELD_UNTIL, 2, "sector 1 only (round 13, 1 B)");
    assert_eq!(ROOKIE_GRADUATE, 3);
    let mut field = Field::new(3);
    assert!(!field.ship.shield, "no launch shield unless asked");
    field.launch_shield();
    assert!(field.ship.shield, "the first ship");
    field.enemies.clear();
    field.pending.clear();
    field.ship.invulnerable = 0;
    // The shield takes the first hit; the next costs the ship.
    assert_eq!(shoot_ship(&mut field), Event::Nothing);
    assert!(!field.ship.shield);
    field.ship.invulnerable = 0;
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert_eq!(field.ships_lost(), 1);
    while !field.ship.in_play() {
        field.bullets.clear();
        field.step(NOTHING);
    }
    assert!(field.ship.shield, "sector 1: the next ship too");
    // Every new ship in lap 1 before `LAUNCH_SHIELD_UNTIL`, then none.
    for (stage, shielded) in [
        (1, true),
        (2, false),
        (LAUNCH_SHIELD_UNTIL, false),
        (ROOKIE_GRADUATE, false),
        (RUN_STAGES, false),
        (RUN_STAGES + 1, false),
    ] {
        field.stage = stage;
        assert_eq!(next_ship_shielded(&mut field), shielded, "run leg {stage}");
    }
    // A run without the launch shield: never.
    let mut field = Field::new(3);
    assert!(!next_ship_shielded(&mut field));
    // A curse that forbids shields forbids these too.
    let mut field = Field::new(3);
    field.stats.no_shield = true;
    field.launch_shield();
    assert!(!field.ship.shield);
    assert!(!next_ship_shielded(&mut field));
}

#[test]
fn ships_lost_counts_each_lost_ship() {
    // A shield's hit costs no ship; each ship hit bare counts, the last
    // one too, and the count runs over the whole run (not per sector).
    for pace in [Pace::Full, Pace::Cadet] {
        let mut field = empty();
        field.set_pace(pace);
        field.shield_on();
        assert_eq!(field.ships_lost(), 0, "{pace:?}");
        assert_eq!(shoot_ship(&mut field), Event::Nothing, "{pace:?}");
        assert_eq!(field.ships_lost(), 0, "{pace:?}: the shield took it");
        for lost in 1..=START_LIVES {
            field.ship.shield = false;
            field.ship.invulnerable = 0;
            let event = shoot_ship(&mut field);
            assert_eq!(field.ships_lost(), lost, "{pace:?}");
            if lost == START_LIVES {
                assert_eq!(event, Event::GameOver, "{pace:?}");
                break;
            }
            assert_eq!(event, Event::ShipLost, "{pace:?}");
            field.sector_losses = 0;
            while !field.ship.in_play() {
                field.step(NOTHING);
            }
        }
    }
}

/// An empty field at `pace`.
fn paced(pace: Pace) -> Field {
    let mut field = empty();
    field.set_pace(pace);
    field
}

/// The boss of sector `stage` of seed `seed`'s run at `pace`, on a ship
/// of power `power`.
fn boss_paced(seed: u64, stage: u32, pace: Pace, power: u32) -> Boss {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    field.start_stage(stage);
    field.ship.level = power;
    field.start_boss();
    field.boss.unwrap()
}

#[test]
fn cadet_bosses_have_half_their_hit_points() {
    for seed in 1..=4 {
        // Sector 1, a middle one, and the final (tougher), with and
        // without gear.
        for stage in [1, 4, RUN_STAGES] {
            for power in [0u32, 6] {
                // (CADET's free power is higher: a full-pace ship with
                // that much less power carries the same gear.)
                // (Round nine: full pace counts `GEAR_FREE_EARLY` free
                // in lap 1 sectors 1 and 2.)
                let free = if stage < GEAR_EARLY_UNTIL {
                    GEAR_FREE_EARLY
                } else {
                    GEAR_FREE
                };
                let less = power.saturating_sub(CADET_GEAR_FREE - free);
                let full = boss_paced(seed, stage, Pace::Full, less);
                let cadet = boss_paced(seed, stage, Pace::Cadet, power);
                assert_eq!(cadet.kind, full.kind);
                let half = full.hp * CADET_BOSS_HP.0 / CADET_BOSS_HP.1;
                assert_eq!(cadet.hp, half, "seed {seed} stage {stage} power {power}");
                assert_eq!(cadet.max_hp, cadet.hp);
            }
        }
    }
}

/// A field at `pace` whose lap 1 final has just fallen: the step after
/// reports the victory.
#[test]
fn a_cadet_run_banks_itself_at_first_light() {
    let mut field = at_gate(Pace::Cadet, FIRST_LIGHT);
    assert_eq!(field.leg, Leg::Gate);
    assert!(!field.pick_boon(0) && !field.dive(), "no choice");
    assert_eq!(field.step(NOTHING), Event::GateOpen, "the news first");
    assert!(field.cadet_clear(), "then banked");
    // At FIRST LIGHT's x1.25 (round sixteen: the bonus takes the
    // multiplier).
    assert_eq!(
        field.banked,
        Some(field.deep(bank_bonus(FIRST_LIGHT, field.lives)))
    );
    assert_eq!(field.step(NOTHING), Event::GameOver);
    assert!(field.lives > 0);
    assert_eq!(field.zone(), FIRST_LIGHT, "no zone 3");
    // Over once: the field stays as it is.
    let after = run(&mut field, NOTHING, 100);
    assert!(after.iter().all(|e| *e == Event::Nothing), "{after:?}");
    assert!(!field.dive(), "no dive once banked");
    // CADET's first gate does not bank.
    let mut field = at_gate(Pace::Cadet, 1);
    assert_eq!(field.step(NOTHING), Event::GateOpen);
    assert!(!field.cadet_clear());
    // At full pace the gate waits for the pilot, then dives to zone 3.
    let mut field = at_gate(Pace::Full, FIRST_LIGHT);
    assert_eq!(field.step(NOTHING), Event::GateOpen);
    let wait = run(&mut field, NOTHING, 600);
    assert!(wait.iter().all(|e| *e == Event::Nothing), "the gate waits");
    assert!(!field.dive(), "a boon first");
    assert!(field.pick_boon(0));
    assert!(field.dive());
    let jump = run(&mut field, NOTHING, CLEAR_STEPS);
    assert_eq!(jump.last(), Some(&Event::ZoneStart));
    assert!(!field.cadet_clear());
    assert_eq!((field.zone(), field.zone_leg()), (3, 1));
}

#[test]
fn cadet_slows_threats_not_the_ship() {
    for (pace, rate) in [(Pace::Full, 1.0), (Pace::Cadet, CADET_RATE)] {
        let mut field = paced(pace);
        let fall = Path::Line { vx: 0.0, vy: 2.0 };
        field
            .enemies
            .push(Enemy::new(Kind::Dart, (40.0, 40.0), fall));
        let mut bullet = bullet_at(200.0, 40.0);
        bullet.vy = 2.0;
        field.bullets.push(bullet);
        field
            .shots
            .push(Shot::fired(&Stats::default(), (120.0, 200.0), 0.0));
        field.ship.invulnerable = 10;
        field.bomb_steps = 0;
        let (x, y) = field.ship.pos();
        field.step(Held {
            left: true,
            ..NOTHING
        });
        assert_eq!(field.enemies[0].y, 40.0 + 2.0 * rate, "{pace:?}");
        assert_eq!(field.bullets[0].y, 40.0 + 2.0 * rate, "{pace:?}");
        assert_eq!(field.shots[0].y, 200.0 - SHOT_SPEED, "{pace:?}");
        assert_eq!(field.ship.pos(), (x - SHIP_SPEED, y), "{pace:?}");
        assert_eq!(field.ship.invulnerable, 9, "timers keep full speed");
    }
    // Under the Dilator the rates multiply.
    let mut field = paced(Pace::Cadet);
    field.dilate = 100;
    let fall = Path::Line { vx: 0.0, vy: 2.0 };
    field
        .enemies
        .push(Enemy::new(Kind::Dart, (40.0, 40.0), fall));
    field.step(NOTHING);
    assert_eq!(field.enemies[0].y, 40.0 + 2.0 * DILATE_RATE * CADET_RATE);
}

/// Bullets a parked turret fires over `steps` at `pace`, and the boss's
/// sway after as many steps.
fn guns_over(pace: Pace, steps: u32) -> (usize, u32) {
    let mut field = paced(pace);
    field.enemies.push(parked(Kind::Turret, 120.0, 60.0));
    let mut fired = 0;
    for _ in 0..steps {
        field.step(NOTHING);
        fired += field.bullets.len();
        field.bullets.clear();
    }
    let mut field = boss_at_height(BossKind::ALL[0], 1);
    field.set_pace(pace);
    for _ in 0..steps {
        field.ship.invulnerable = 10;
        field.step(NOTHING);
    }
    (fired, field.boss.unwrap().sway)
}

#[test]
fn cadet_slows_guns_the_boss_and_the_wave_clock() {
    let (full_fired, full_sway) = guns_over(Pace::Full, 1_200);
    let (fired, sway) = guns_over(Pace::Cadet, 1_200);
    assert_eq!(full_sway, 1_200);
    assert_eq!(sway, 900);
    // 12 volleys a minute at danger 0 become 9.
    assert_eq!((full_fired, fired), (12, 9));
    for (pace, clock) in [(Pace::Full, 400), (Pace::Cadet, 300)] {
        let mut field = Field::new(3);
        field.set_pace(pace);
        for _ in 0..400 {
            field.ship.invulnerable = 10;
            field.step(NOTHING);
        }
        assert_eq!(field.clock, clock, "{pace:?}");
        // Combat time (the danger's ramp) runs with the world.
        assert_eq!(field.combat, clock, "{pace:?}");
    }
}

#[test]
fn the_wave_clock_meets_every_cue_on_its_step() {
    for pace in [Pace::Full, Pace::Cadet] {
        for clock in [0, 1, 2, 3, 4, 5, 100, 2_399, 2_400, 3_000] {
            let s = pace.steps_to(clock);
            assert!(pace.clock_at(s) >= clock, "{pace:?} {clock}");
            assert!(s == 0 || pace.clock_at(s - 1) < clock, "{pace:?} {clock}");
        }
        // The clock rises at most one a step.
        for s in 1..5_000 {
            assert!(pace.clock_at(s) - pace.clock_at(s - 1) <= 1);
        }
    }
    assert_eq!(Pace::Cadet.steps_to(STAGE_STEPS), 3_200);
}

/// The mean count of enemies on the field over seed `seed`'s sector 1
/// waves at `pace`, an untouchable ship holding still, firing nothing.
fn wave_count(seed: u64, pace: Pace) -> f32 {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    let (mut sum, mut steps) = (0, 0);
    while field.leg == Leg::Waves {
        field.ship.invulnerable = 10;
        field.step(NOTHING);
        sum += field.enemies.iter().filter(|e| e.on_screen()).count();
        steps += 1;
    }
    sum as f32 / steps as f32
}

#[test]
fn cadet_halves_the_enemies_on_screen() {
    // R7: half the waves over a wave clock a third longer, each enemy
    // on screen a third longer: 0.5 of full pace's crowd.
    let (mut full, mut cadet) = (0.0, 0.0);
    for seed in 1..=8 {
        full += wave_count(seed, Pace::Full);
        cadet += wave_count(seed, Pace::Cadet);
    }
    assert!(cadet <= 0.55 * full, "{full} -> {cadet}");
}

/// The enemies a scripted wave brings (before the danger's extras).
fn wave_size(wave: Wave) -> u32 {
    match wave {
        Wave::Column { count, .. }
        | Wave::Sweep { count, .. }
        | Wave::Layers { count, .. }
        | Wave::Hunters { count, .. }
        | Wave::Stackers { count, .. } => count,
        Wave::Vee { arm, .. } => 2 * arm + 1,
        Wave::Turrets(guns) => guns.xs().len() as u32,
        Wave::Gunship { .. } | Wave::Freighter { .. } | Wave::Waller { .. } => 1,
    }
}

/// The script of sector `stage` of seed `seed`'s run at `pace`.
fn script_at(seed: u64, stage: u32, pace: Pace) -> Vec<stages::Cue> {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    field.start_stage(stage);
    field.script
}

#[test]
fn cadet_flies_half_the_waves() {
    // Leg D's waves are cut short before the zone boss: not counted.
    for stage in (1..=RUN_STAGES).filter(|&s| leg_of(s) != ZONE_LEGS) {
        let (mut full, mut cadet) = (0, 0);
        for seed in 1..=50 {
            let (f, c) = (
                script_at(seed, stage, Pace::Full),
                script_at(seed, stage, Pace::Cadet),
            );
            let at = |s: &[stages::Cue]| s.first().map(|c| c.at);
            assert_eq!(at(&c), at(&f), "seed {seed} stage {stage}: first cue");
            let drops = |s: &[stages::Cue]| s.iter().filter(|c| c.drop.is_some()).count();
            assert_eq!(drops(&c), stages::DROPS.len(), "seed {seed} stage {stage}");
            full += f.iter().map(|c| wave_size(c.wave)).sum::<u32>();
            cadet += c.iter().map(|c| wave_size(c.wave)).sum::<u32>();
        }
        assert!(cadet * 100 <= full * 55, "stage {stage}: {full} -> {cadet}");
    }
}

#[test]
fn set_pace_plans_the_stage_for_the_pace() {
    for seed in 1..=5 {
        let full = Field::new(seed);
        let cadet = |seed| {
            let mut field = Field::new(seed);
            field.set_pace(Pace::Cadet);
            field
        };
        let (a, b) = (cadet(seed), cadet(seed));
        assert_ne!(a.script, full.script, "seed {seed}");
        assert_eq!(a.script, b.script, "seed {seed}: from seed and pace alone");
        // The same plan as a CADET sector 1 started afresh.
        let mut again = a.clone();
        again.start_stage(1);
        assert_eq!(again.script, a.script, "seed {seed}");
        let mut back = Field::new(seed);
        back.set_pace(Pace::Full);
        assert_eq!(back.script, full.script, "seed {seed}");
    }
}

#[test]
fn every_block_comes_in_at_its_difficulty() {
    for (stage, blocks) in [(1, 11), (2, 13), (3, 16)] {
        let names: std::collections::HashSet<&str> = (1..=30)
            .flat_map(|seed| stages::plan_at(stage - 1, &mut plan_rng(seed, stage)))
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
    // Leg A's boss is a warden, with half the zone boss's siren.
    assert_eq!(field.take_sounds(), [Sound::WardenWarning]);
    run(&mut field, NOTHING, WARNING_STEPS - 1);
    assert!(field.boss.is_none());
    field.step(NOTHING);
    let boss = field.boss.expect("the boss came");
    let hp = boss_hp(0) * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1;
    assert_eq!((boss.hp, boss.max_hp), (hp, hp));
    assert!(boss.warden.is_some());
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
    // A plain boss (round sixteen's wardens fire one attack, its zone
    // bosses one a phase).
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    field.boss = Some(Boss::new(field.base(), BossKind::Core));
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
    let tally = field.tally.expect("a tally");
    assert_eq!(tally.boss, boss_points(0));
    assert_eq!(field.score - score, boss_points(0) + tally.bonus());
    assert!(field.bullets.is_empty());
    assert!(field.take_sounds().contains(&Sound::BossDown));
    // It leaves two pods to choose from, and the stage waits for a pick.
    assert_eq!(field.leg, Leg::Salvage);
    assert_eq!(field.pedestals.len(), 2);
    // Only its scrap drops.
    let scrap = field.drops.iter().filter(|d| d.item == Pickup::Scrap);
    assert_eq!(scrap.count() as u32, BOSS_SCRAP);
    assert_eq!(field.drops.len() as u32, BOSS_SCRAP);
}

#[test]
fn legs_follow_the_map_harder_each_zone_to_the_boss() {
    let mut field = Field::new(5);
    for stage in 1..=RUN_STAGES {
        assert_eq!(field.stage, stage);
        let harder = u32::from(matches!(field.node, Node::Hard | Node::Nest));
        let want = (difficulty(stage) + harder).min(DANGER_MAX);
        assert_eq!(field.difficulty(), want, "stage {stage} {:?}", field.node);
        assert_eq!(
            field.node,
            field.map.node(field.zone_leg(), field.lane).unwrap()
        );
        // As if its boss fell and a pod was taken, or its dock closed.
        field.leave_stage();
        match field.zone_leg() {
            1 | 2 => {
                let next = field.choices()[0];
                assert_eq!(pick(&mut field, 0), Event::StageStart);
                assert_eq!((field.lane, field.node), next);
            }
            3 => {
                assert_eq!(
                    field.leg,
                    Leg::Clear(CLEAR_STEPS),
                    "no pick before the boss"
                );
                assert_eq!(
                    run(&mut field, NOTHING, CLEAR_STEPS).last(),
                    Some(&Event::StageStart)
                );
                assert_eq!((field.node, field.lane), (Node::Boss, MIDDLE));
            }
            _ => {
                assert_eq!(field.leg, Leg::Gate);
                assert!(field.pick_boon(0) && field.dive());
                assert_eq!(
                    run(&mut field, NOTHING, CLEAR_STEPS).last(),
                    Some(&Event::ZoneStart)
                );
            }
        }
        let leg = if field.node.fights() {
            Leg::Waves
        } else {
            Leg::Dock(DOCK_STEPS)
        };
        assert_eq!((field.leg, field.clock, field.next_cue), (leg, 0, 0));
    }
    assert_eq!((field.zone(), field.zone_leg()), (3, 1));
    // The plateau: zone 6 and on start at the top.
    assert_eq!(difficulty(zone_stage(PLATEAU_ZONE, 1)), DANGER_MAX);
    assert_eq!(difficulty(zone_stage(PLATEAU_ZONE - 1, 3)), DANGER_MAX - 1);
    // A later leg brings more enemies in each wave.
    let count = |stage: u32| {
        let mut field = empty();
        field.stage = stage;
        field.spawn(Wave::Column { x: 100.0, count: 4 }, None);
        run(&mut field, NOTHING, 10 * COLUMN_DELAY);
        field.enemies.len() as u32
    };
    assert_eq!(count(1), 4);
    assert_eq!(count(zone_stage(2, 1)), 5);
    assert_eq!(
        count(zone_stage(PLATEAU_ZONE, 1)),
        4 + extra_enemies(DANGER_MAX)
    );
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
    turrets_ride_on_hull(Pace::Full);
}

#[test]
fn every_cadet_turret_rides_on_station_hull() {
    turrets_ride_on_hull(Pace::Cadet);
}

/// Every turret of stages 1 to 3, seeds 1 to 10, at `pace`, sits on
/// hull wherever it is on the field.
fn turrets_ride_on_hull(pace: Pace) {
    for seed in 1..=10 {
        let mut field = Field::new(seed);
        field.set_pace(pace);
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

/// [`dodge`], firing all the while (so enemies die, and on later laps
/// fire back as they go): every `REPLAN` steps hold the way, with fire,
/// that stays clear for `HORIZON` steps, nearest `HOME` first.
fn dodge_firing(field: &mut Field, steps: u32) -> u32 {
    let with_fire = |way| Held {
        fire: true,
        ..keys(way)
    };
    let clear = |field: &Field, way| {
        let mut field = field.clone();
        let hits = field.hits;
        for step in 0..HORIZON {
            field.step(with_fire(way));
            if field.hits != hits {
                return step;
            }
        }
        HORIZON
    };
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
            .find(|&w| clear(field, w) == HORIZON)
            .unwrap_or_else(|| ways.into_iter().max_by_key(|&w| clear(field, w)).unwrap());
        for _ in 0..REPLAN {
            field.step(with_fire(way));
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
        // The old cap (base 6): zone 3's leg D and zone 4's leg A.
        for stage in [zone_stage(3, 4), zone_stage(4, 1)] {
            assert_eq!(difficulty(stage), 6);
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
        for stage in (1..=3).chain([zone_stage(3, 4), zone_stage(4, 1)]) {
            let (waves, boss, _) = dodge_stage(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage}");
        }
        for stage in 1..=3 {
            let (waves, boss, most) = dodge_at_max(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage} at max");
            assert!(
                most <= BULLETS_READABLE,
                "seed {seed} stage {stage}: {most}"
            );
        }
        // Laps 3 to 8, firing, every twist of each on (lap 3's dodge
        // above, without firing, meets lap 2's bosses and blocks).
        for lap in PLATEAU_ZONE..=11 {
            for stage in [2, 3] {
                let (hits, most) = dodge_twists(seed, lap, stage);
                assert_eq!(hits, 0, "seed {seed} stage {stage} lap {lap}");
                assert!(
                    most <= BULLETS_READABLE,
                    "seed {seed} stage {stage} lap {lap}: {most}"
                );
            }
        }
        // Lap 2 at the top, firing: revenge fire on every air enemy.
        let (hits, most) = dodge_lap_two_firing(seed);
        assert_eq!(hits, 0, "seed {seed} lap 2");
        assert!(most <= BULLETS_READABLE, "seed {seed} lap 2: {most}");
    }
}

/// [`dodge_stage`] at leg `stage` (1 to 3) of the plateau's first zone,
/// whose base is `DANGER_MAX`, the in-leg ramp full.
fn dodge_at_max(seed: u64, stage: u32) -> (u32, u32, usize) {
    dodge_at_max_paced(seed, stage, Pace::Full)
}

/// [`dodge_at_max`] at `pace`.
fn dodge_at_max_paced(seed: u64, stage: u32, pace: Pace) -> (u32, u32, usize) {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    field.start_stage(zone_stage(PLATEAU_ZONE, stage));
    assert_eq!(field.base(), DANGER_MAX);
    field.sector_combat = SURGE_STEPS as u32;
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
    assert_eq!(field.difficulty(), DANGER_MAX);
    (waves, boss, most)
}

#[test]
fn every_wave_and_boss_attack_can_be_dodged_at_danger_max() {
    for seed in [1, 2] {
        for stage in 1..=3 {
            let (waves, boss, most) = dodge_at_max(seed, stage);
            assert_eq!((waves, boss), (0, 0), "seed {seed} stage {stage}");
            assert!(
                (12..=BULLETS_READABLE).contains(&most),
                "seed {seed} stage {stage}: {most} at once"
            );
        }
    }
}

#[test]
fn every_wave_and_boss_attack_can_be_dodged_at_danger_max_in_cadet() {
    for stage in 1..=3 {
        let (waves, boss, most) = dodge_at_max_paced(1, stage, Pace::Cadet);
        assert_eq!((waves, boss), (0, 0), "stage {stage}");
        assert!(most <= BULLETS_READABLE, "stage {stage}: {most} at once");
    }
}

#[test]
fn a_fully_geared_ship_can_dodge_everything_at_danger_max() {
    // Power 10 at base 10: the danger at its cap, the boss at half
    // again its hit points.
    for seed in [1, 2] {
        let mut field = Field::new(seed);
        field.ship.level = MAX_LEVEL;
        for item in [
            Item::FusionCell,
            Item::CoolantLoop,
            Item::HeavySlugs,
            Item::NeedleRounds,
            Item::ArcEmitter,
            Item::ThermiteTips,
        ] {
            field.take_item(item);
        }
        field.take_item(Item::Lance);
        assert_eq!(field.power(), 8);
        field.start_stage(zone_stage(PLATEAU_ZONE, 2));
        assert_eq!(field.base(), DANGER_MAX);
        field.sector_combat = SURGE_STEPS as u32;
        let (mut hits, mut most) = (0, 0);
        while field.leg == Leg::Waves {
            hits += dodge(&mut field, REPLAN);
            most = most.max(field.bullets.len());
        }
        field.start_boss();
        let boss = field.boss.unwrap();
        let warden = boss_hp(DANGER_MAX) * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1;
        assert_eq!(boss.max_hp, warden * 3 / 2);
        field.boss.as_mut().unwrap().hp = u32::MAX;
        for _ in 0..(150 + 4 * ATTACK_STEPS) / REPLAN {
            hits += dodge(&mut field, REPLAN);
            most = most.max(field.bullets.len());
        }
        assert_eq!(field.difficulty(), DANGER_MAX);
        assert_eq!(hits, 0, "seed {seed}");
        assert!(most <= BULLETS_READABLE, "seed {seed}: {most}");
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

/// Every order of `items`.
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
    // Every order of the first six passives ...
    let first = &Item::PASSIVES[..6];
    let all = orders(first);
    assert_eq!(all.len(), 720);
    let gun = Stats::from_items(first);
    for order in all {
        assert_eq!(Stats::from_items(&order), gun, "{order:?}");
    }
    // ... and seeded shuffles of all of them.
    let gun = Stats::from_items(&Item::PASSIVES);
    let mut rng = Rng::with_seed(9);
    for _ in 0..50 {
        let mut order = Item::PASSIVES.to_vec();
        rng.shuffle(&mut order);
        assert_eq!(Stats::from_items(&order), gun, "{order:?}");
    }
    // Actives change no stats.
    assert_eq!(Stats::from_items(&Item::ACTIVES), Stats::default());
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
        assert!((items::HIT_MIN..=items::HIT_MAX).contains(&gun.hit));
        assert!((items::SPEED_MIN..=items::SPEED_MAX).contains(&gun.speed));
        assert!(gun.drag <= items::DRAG_MAX);
        assert!(gun.wings < items::MAX_VOLLEY);
        assert!(gun.drones <= items::DRONES_MAX);
        assert!((1..=items::CHARGE_GAIN_MAX).contains(&gun.charge_gain));
        assert!(gun.grace <= items::GRACE_MAX);
        assert!(gun.salvage <= items::SALVAGE_MAX);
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
        assert!(!info.pools.is_empty(), "{item:?}");
        let active = matches!(info.slot, Slot::Active { .. });
        assert_eq!(active, Item::ACTIVES.contains(&item), "{item:?}");
        let kept = Item::PASSIVES.contains(&item) || Item::CURSES.contains(&item);
        assert_eq!(item.kept(), kept, "{item:?}");
        assert_eq!(
            item.is_service(),
            Item::SERVICES.contains(&item),
            "{item:?}"
        );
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
    kill_boss(&mut field);
    field
}

/// Bring the stage's boss in and shoot it down at once.
fn kill_boss(field: &mut Field) {
    field.leg = Leg::Boss;
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    let boss = field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    field.ship.x = boss.x;
    // A shot as wide as the field under it, so the sway cannot dodge
    // it (a warden's own hull is narrow).
    let mut shot = Shot::fired(&Stats::default(), (WIDTH / 2.0, BOSS_Y + 20.0), 0.0);
    shot.w = WIDTH;
    field.shots.push(shot);
    while field.boss.is_some() {
        field.step(FIRE);
    }
    field.shots.clear();
}

/// Step until the pods have come to rest.
fn settle(field: &mut Field) {
    while !field.pedestals.iter().all(Pedestal::stopped) {
        field.step(NOTHING);
    }
}

#[test]
fn a_salvage_left_alone_ends_after_ten_seconds() {
    let mut field = salvage(3);
    assert_eq!(field.leg, Leg::Salvage);
    assert!(field.exit_open(), "the beacon is out");
    assert_eq!(field.salvage_left(), None, "not while the pods come down");
    settle(&mut field);
    let left = field.salvage_left().expect("the pods rest: the clock runs");
    assert!(
        (SALVAGE_STEPS - 1..=SALVAGE_STEPS).contains(&left),
        "{left}"
    );
    for _ in 1..left {
        field.step(NOTHING);
        assert_eq!(field.leg, Leg::Salvage);
    }
    assert_eq!(field.salvage_left(), Some(1));
    field.step(NOTHING);
    assert_eq!(field.leg, Leg::Route(0), "the run goes on");
    assert!(field.pedestals.is_empty(), "the pods drift off");
    assert!(field.items.is_empty() && field.taken.is_none());
    assert_eq!(field.salvage_left(), None);
    assert!(!field.exit_open());
}

#[test]
fn leaving_a_salvage_takes_nothing() {
    let mut field = salvage(3);
    field.ship.y = EXIT.1 - 40.0;
    field.ship.x = EXIT.0;
    field.step(NOTHING);
    field.ship.y = EXIT.1;
    field.step(NOTHING);
    assert_eq!(field.leg, Leg::Route(0));
    assert!(field.pedestals.is_empty());
    assert!(field.items.is_empty() && field.taken.is_none());
}

#[test]
fn a_ship_arriving_on_the_beacon_does_not_leave() {
    let mut field = salvage(3);
    (field.ship.x, field.ship.y) = EXIT;
    run(&mut field, NOTHING, 10);
    assert_eq!(field.leg, Leg::Salvage, "not on arrival");
}

#[test]
fn an_escaped_boss_pod_times_out_too() {
    let mut field = boss_after(Node::Normal, 2, BOSS_TIMEOUT);
    for _ in 0..1_000 {
        if field.leg == Leg::Salvage {
            break;
        }
        field.step(NOTHING);
    }
    assert_eq!(field.leg, Leg::Salvage);
    assert_eq!(field.pedestals.len(), 1);
    settle(&mut field);
    run(&mut field, NOTHING, SALVAGE_STEPS);
    assert_eq!(field.leg, Leg::Route(0));
    assert!(field.items.is_empty());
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
    assert_eq!(field.leg, Leg::Route(0));
    assert!(field.take_sounds().contains(&Sound::Item));
    // Then a pick on the route, and the next stage.
    pick(&mut field, 0);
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
fn no_item_is_offered_twice_and_a_spent_pool_leaves_refits() {
    let mut field = Field::new(5);
    let mut offered = Vec::new();
    while field.offer_items() {
        offered.extend(field.pedestals.drain(..).map(|p| p.item));
    }
    let mut sorted = offered.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), offered.len(), "{offered:?}");
    // The stage's cargo and boss pods were drawn as it started: put them
    // back to see them all.
    let mut field = Field::new(5);
    field.seen = 0;
    field.boss_offer = None;
    let mut offered = Vec::new();
    while field.offer_items() {
        offered.extend(field.pedestals.drain(..).map(|p| p.item));
    }
    offered.sort();
    let boss: Vec<Item> = Item::ALL
        .into_iter()
        .filter(|i| i.info().pools.contains(&Pool::Boss))
        .collect();
    assert_eq!(offered, boss);
    // With every item offered, the boss leaves refits instead.
    let mut field = Field::new(5);
    field.seen = Item::ALL.iter().fold(0, |set, i| set | i.bit());
    field.boss_offer = None;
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
    // (Round fourteen: the boss leaves both refits instead of a gun pod.)
    let mut left: Vec<Item> = field.pedestals.iter().map(|p| p.item).collect();
    left.sort();
    assert_eq!(left, Item::SERVICES.to_vec());
    assert_eq!(field.leg, Leg::Salvage);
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
            // Every active in turn, fired as soon as it is taken.
            if i % 150 == 0 {
                field.take_item(Item::ACTIVES[(i / 150) as usize % 5]);
                field.use_active();
            }
            field.step(held);
            let shots: f32 = field.shots.iter().map(|s| s.x + s.y).sum();
            let drops: f32 = field.drops.iter().map(|d| d.x + d.y).sum();
            log.push((
                (field.score, field.lives, field.scrap, field.charge),
                (field.shots.len(), shots.to_bits(), drops.to_bits()),
            ));
        }
        log
    };
    assert_eq!(play(), play());
}

// Actives.

/// Shoot down an enemy of `kind` with id `id` where it stands.
fn kill(field: &mut Field, kind: Kind, id: u32) {
    field.enemies.push(tagged(kind, id, 40.0, 60.0));
    let last = field.enemies.len() - 1;
    assert!(field.damage(last, u32::MAX, 0));
}

fn count(sounds: &[Sound], sound: Sound) -> usize {
    sounds.iter().filter(|&&s| s == sound).count()
}

#[test]
fn an_active_needs_full_charge_and_kills_charge_it() {
    let mut field = empty();
    assert!(!field.use_active(), "none held");
    field.take_item(Item::MissileRack);
    assert_eq!((field.active, field.charge), (Some(Item::MissileRack), 5));
    assert!(field.items.is_empty(), "actives are not passives");
    field.charge = 0;
    assert!(!field.use_active(), "not charged");
    for id in 1..=5 {
        assert!(!field.use_active());
        kill(&mut field, Kind::Dart, id);
    }
    assert_eq!(field.charge, 5);
    field.shots.clear();
    field.take_sounds();
    assert!(field.use_active());
    assert_eq!(field.charge, 0);
    assert!(field.take_sounds().contains(&Sound::Active));
    assert_eq!(field.shots.len() as u32, MISSILES);
    // Overclock: two a kill.
    field.take_item(Item::Overclock);
    kill(&mut field, Kind::Dart, 6);
    assert_eq!(field.charge, 2);
    // No ship, no active.
    field.charge = 5;
    field.ship.respawn = 10;
    assert!(!field.use_active());
}

#[test]
fn a_sector_clear_fills_the_charge() {
    let mut field = empty();
    field.take_item(Item::Lance);
    field.charge = 1;
    field.start_boss();
    let boss = field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    field.take_sounds();
    assert!(field.bomb());
    assert!(field.boss.is_none());
    assert_eq!(field.charge, 8);
    assert!(field.take_sounds().contains(&Sound::Charged));
}

#[test]
fn the_charged_sound_plays_once() {
    let mut field = empty();
    field.take_item(Item::PulseWave);
    field.charge = 0;
    field.take_sounds();
    for id in 1..=12 {
        kill(&mut field, Kind::Dart, id);
    }
    assert_eq!(field.charge, 6);
    assert_eq!(count(&field.take_sounds(), Sound::Charged), 1);
}

#[test]
fn taking_a_second_active_leaves_the_first_in_a_pod_that_can_be_taken_back() {
    let mut field = empty();
    field.take_item(Item::PulseWave);
    field.charge = 0;
    let pod = Pedestal {
        armed: true,
        ..Pedestal::new(Item::Lance, 60.0, items::PEDESTAL_Y + 30.0, 99)
    };
    field.pedestals.push(pod);
    (field.ship.x, field.ship.y) = (pod.x, pod.y);
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!(field.taken, Some(Item::Lance));
    assert_eq!((field.active, field.charge), (Some(Item::Lance), 8));
    // The pulse wave waits in a pod where the ship was, not armed yet.
    assert_eq!(field.pedestals.len(), 1);
    let left = field.pedestals[0];
    assert_eq!((left.item, left.armed), (Item::PulseWave, false));
    run(&mut field, NOTHING, 30);
    assert_eq!(field.active, Some(Item::Lance), "not taken straight back");
    assert_eq!(field.leg, Leg::Boss, "the stage goes on as it was");
    // Fly off and back: it swaps again.
    field.ship.x = left.x + 40.0;
    field.step(NOTHING);
    assert!(field.pedestals[0].armed);
    (field.ship.x, field.ship.y) = (left.x, left.y);
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!(field.active, Some(Item::PulseWave));
    assert_eq!(field.pedestals[0].item, Item::Lance);
}

#[test]
fn a_pulse_clears_bullets_within_70_and_hurts_in_range_only() {
    let mut field = empty();
    field.take_item(Item::PulseWave);
    let (x, y) = field.ship.pos();
    field
        .bullets
        .extend([bullet_at(x, y - 65.0), bullet_at(x, y - 90.0)]);
    field.enemies.extend([
        tagged(Kind::Gunship, 1, x, y - 70.0),
        tagged(Kind::Gunship, 2, x, y - 120.0),
    ]);
    assert!(field.use_active());
    assert_eq!(field.bullets, [bullet_at(x, y - 90.0)]);
    let hp: Vec<u32> = field.enemies.iter().map(|e| e.hp).collect();
    let full = Kind::Gunship.hp();
    assert_eq!(hp, [full - PULSE_DAMAGE, full]);
    assert_eq!(field.pulse, Some((x, y, PULSE_STEPS)));
    run(&mut field, NOTHING, PULSE_STEPS);
    assert_eq!(field.pulse, None);
}

#[test]
fn dilation_halves_enemy_and_bullet_motion_for_180_steps_and_turrets_stay_on_the_hull() {
    let mut field = empty();
    field.take_item(Item::Dilator);
    let dart = Enemy::new(Kind::Dart, (40.0, 20.0), Path::Line { vx: 0.0, vy: 0.5 });
    let turret = Enemy::new(
        Kind::Turret,
        (200.0, -40.0),
        Path::Line {
            vx: 0.0,
            vy: SCROLL_SPEED,
        },
    );
    field.enemies.extend([dart, turret]);
    field.bullets.push(Bullet {
        vy: 1.0,
        ..bullet_at(200.0, 150.0)
    });
    assert!(field.use_active());
    run(&mut field, NOTHING, DILATE_STEPS);
    assert_eq!(field.dilate, 0);
    // Half the way: the dart flew 90 steps' worth, the bullet 90 px.
    assert!((field.enemies[0].y - (20.0 + 0.5 * 90.0)).abs() < 1e-3);
    assert_eq!(field.enemies[0].age, 90);
    assert!((field.bullets[0].y - 240.0).abs() < 1e-3);
    // The turret rides the hull at the scroll's speed all along.
    let ridden = -40.0 + SCROLL_SPEED * DILATE_STEPS as f32;
    assert!((field.enemies[1].y - ridden).abs() < 1e-3);
    // Then full speed again.
    field.step(NOTHING);
    assert!((field.enemies[0].y - (20.0 + 0.5 * 91.0)).abs() < 1e-3);
    assert!((field.bullets[0].y - 241.0).abs() < 1e-3);
}

#[test]
fn dilated_guns_fire_half_as_often() {
    // Bullets from a hovering gunship over 200 steps.
    let volleys = |dilated: bool| {
        let mut field = empty();
        field.ship.invulnerable = u32::MAX;
        field.spawn(Wave::Gunship { x: 60.0 }, None);
        run(&mut field, NOTHING, 100);
        field.bullets.clear();
        let mut bullets = 0;
        for _ in 0..200 {
            if dilated {
                field.dilate = DILATE_STEPS;
            }
            let before = field.bullets.len();
            field.step(NOTHING);
            bullets += field.bullets.len().saturating_sub(before);
            field.bullets.clear();
        }
        bullets
    };
    let (slow, fast) = (volleys(true), volleys(false));
    assert!(slow > 0 && slow * 2 <= fast, "{slow} vs {fast}");
}

#[test]
fn the_lance_hits_every_4_steps_only_in_its_beam() {
    let mut field = empty();
    field.take_item(Item::Lance);
    let x = field.ship.x;
    for (id, at) in [(1, x), (2, x - 40.0)] {
        let mut gunship = tagged(Kind::Gunship, id, at, 60.0);
        gunship.hp = 1000;
        field.enemies.push(gunship);
    }
    assert!(field.use_active());
    run(&mut field, NOTHING, LANCE_STEPS + 10);
    let hits = (1000 - field.enemies[0].hp) / LANCE_DAMAGE;
    assert_eq!(hits, LANCE_STEPS / LANCE_EVERY);
    assert_eq!(field.enemies[1].hp, 1000, "outside the beam");
    assert_eq!(field.lance, 0);
}

#[test]
fn aimed_fire_follows_the_decoy_but_safe_distance_uses_the_ship() {
    let mut field = empty();
    field.take_item(Item::Decoy);
    assert!(field.use_active());
    let decoy = field.ship.pos();
    assert_eq!(field.aim_point(), decoy);
    field.ship.x = 30.0;
    field.enemies.push(parked(Kind::Turret, 200.0, 40.0));
    field.step(NOTHING);
    assert_eq!(field.bullets.len(), 1);
    let b = field.bullets[0];
    let (dx, dy) = (decoy.0 - b.x, decoy.1 - b.y);
    assert!((b.vx * dy - b.vy * dx).abs() < 1e-3, "aimed at the decoy");
    // A gun close to the ship holds fire, though the decoy is far.
    let mut field = empty();
    field.take_item(Item::Decoy);
    field.use_active();
    (field.ship.x, field.ship.y) = (30.0, PLAYER_TOP);
    field
        .enemies
        .push(parked(Kind::Turret, 30.0, PLAYER_TOP - 40.0));
    run(&mut field, NOTHING, 3 * fire_gap(0));
    assert!(field.bullets.is_empty());
    // It goes after `DECOY_STEPS`.
    run(&mut field, NOTHING, DECOY_STEPS);
    assert_eq!(field.decoy, None);
    assert_eq!(field.aim_point(), field.ship.pos());
}

#[test]
fn missiles_home_and_carry_mods_within_max_shots() {
    let mut field = empty();
    field.take_item(Item::ShatterShells);
    field.take_item(Item::MissileRack);
    assert!(field.use_active());
    assert_eq!(field.shots.len() as u32, MISSILES);
    let mut vx: Vec<f32> = field.shots.iter().map(|s| s.vx).collect();
    vx.sort_by(f32::total_cmp);
    vx.dedup();
    assert_eq!(vx.len() as u32, MISSILES, "a fan");
    for shot in &field.shots {
        assert!(shot.mods.homing >= MISSILE_HOMING);
        assert_eq!(shot.mods.split, 2);
        assert!((shot.vx.hypot(shot.vy) - field.stats.shot_speed).abs() < 1e-4);
        assert!(shot.vy < 0.0);
    }
    // Never past the cap.
    let spare = field.shots[0];
    field.shots.resize(MAX_SHOTS - 2, spare);
    field.charge = 5;
    assert!(field.use_active());
    assert_eq!(field.shots.len(), MAX_SHOTS);
}

// Scrap.

#[test]
fn scrap_drops_are_the_same_for_the_same_seed() {
    assert_eq!(scrap_roll(4, 9), scrap_roll(4, 9));
    assert_ne!(scrap_roll(4, 9), scrap_roll(5, 9));
    let rolls: Vec<f32> = (1..=6000).map(|id| scrap_roll(4, id)).collect();
    assert!(rolls.iter().all(|r| (0.0..1.0).contains(r)));
    let small = rolls.iter().filter(|&&r| r < SCRAP_CHANCE_SMALL).count();
    assert!((850..1150).contains(&small), "{small} of 6000");
    let play = || {
        let mut field = Field::new(21);
        let mut log = Vec::new();
        for i in 0..2000u32 {
            let held = Held {
                left: i % 300 < 150,
                right: i % 300 >= 150,
                ..FIRE
            };
            field.step(held);
            let drops = field.drops.iter().filter(|d| d.item == Pickup::Scrap);
            log.push((drops.count(), field.scrap));
        }
        log
    };
    let log = play();
    assert!(log.iter().any(|&(drops, _)| drops > 0), "scrap dropped");
    assert_eq!(log, play());
}

#[test]
fn scrap_does_not_shift_the_offers() {
    let mut fresh = Field::new(11);
    let mut played = Field::new(11);
    let mut dropped = false;
    for i in 0..2000u32 {
        let held = Held {
            left: i % 300 < 150,
            right: i % 300 >= 150,
            ..FIRE
        };
        played.step(held);
        dropped |= played.drops.iter().any(|d| d.item == Pickup::Scrap);
    }
    assert!(dropped && played.score > 0, "kills that dropped scrap");
    assert!(fresh.offer_items() && played.offer_items());
    let items = |field: &Field| field.pedestals.iter().map(|p| p.item).collect::<Vec<_>>();
    assert_eq!(items(&fresh), items(&played));
}

#[test]
fn scrap_caps_at_99_then_scores() {
    let mut field = empty();
    field.collect(Pickup::Scrap, 0);
    assert_eq!((field.scrap, field.score), (1, 0));
    field.scrap = SCRAP_MAX - 1;
    field.collect(Pickup::Scrap, 0);
    assert_eq!((field.scrap, field.score), (SCRAP_MAX, 0));
    field.collect(Pickup::Scrap, 0);
    assert_eq!((field.scrap, field.score), (SCRAP_MAX, SCRAP_POINTS));
    let sounds = field.take_sounds();
    assert!(sounds.iter().all(|&s| s == Sound::Scrap), "{sounds:?}");
}

#[test]
fn every_kill_can_drop_scrap_and_big_ones_always_do() {
    let mut field = empty();
    kill(&mut field, Kind::Gunship, 1);
    let scrap = |field: &Field| {
        let drops = field.drops.iter().filter(|d| d.item == Pickup::Scrap);
        drops.count() as u32
    };
    assert_eq!(scrap(&field), GUNSHIP_SCRAP);
    // A dart drops one exactly when its roll says so.
    for id in 2..40 {
        let mut field = empty();
        kill(&mut field, Kind::Dart, id);
        let roll = scrap_roll(7, id) < SCRAP_CHANCE_SMALL;
        assert_eq!(scrap(&field), roll as u32, "id {id}");
    }
    // A salvage rig no longer changes a kill's roll (round fourteen: it
    // gives SALVAGE, for wiped-out waves).
    for id in 2..40 {
        let mut field = empty();
        field.take_item(Item::SalvageRig);
        assert_eq!(field.stats.salvage, 1);
        kill(&mut field, Kind::Dart, id);
        let roll = scrap_roll(7, id) < SCRAP_CHANCE_SMALL;
        assert_eq!(scrap(&field), roll as u32, "id {id}");
    }
}

#[test]
fn the_magnet_pulls_drops() {
    let pull = |magnet: bool| {
        let mut field = empty();
        if magnet {
            field.take_item(Item::ScrapMagnet);
        }
        let (x, y) = field.ship.pos();
        for dy in [40.0, 100.0] {
            field.drops.push(Drop {
                item: Pickup::Scrap,
                x,
                y: y - dy,
            });
        }
        field.step(NOTHING);
        [
            field.drops[0].y - (y - 40.0),
            field.drops[1].y - (y - 100.0),
        ]
    };
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let [near, far] = pull(false);
    assert!(close(near, ITEM_SPEED) && close(far, ITEM_SPEED));
    let [near, far] = pull(true);
    assert!(close(near, MAGNET_SPEED + ITEM_SPEED), "{near}");
    assert!(close(far, ITEM_SPEED), "out of range");
}

// More passives.

#[test]
fn wing_pods_add_two_shots_never_past_max_volley() {
    let mut field = empty();
    // (On the FAN they form HALO and fan out: `halo_fans_the_wing_shots`.)
    field.ship.family = Family::Ray;
    field.take_item(Item::WingPods);
    field.step(FIRE);
    assert_eq!(field.shots.len(), 3);
    let x = field.ship.x;
    let mut wings: Vec<f32> = field.shots[1..].iter().map(|s| s.x - x).collect();
    wings.sort_by(f32::total_cmp);
    assert_eq!(wings, [-WING_DX, WING_DX]);
    assert!(field.shots.iter().all(|s| s.vx == 0.0));
    for level in 0..=MAX_LEVEL {
        let mut field = empty();
        field.ship.level = level;
        field.stats.wings = 8;
        field.step(FIRE);
        assert_eq!(field.shots.len() as u32, items::MAX_VOLLEY, "{level}");
    }
}

#[test]
fn drones_fire_and_cap_at_three() {
    let mut field = empty();
    for _ in 0..5 {
        field.take_item(Item::EscortDrone);
    }
    assert_eq!(field.stats.drones, items::DRONES_MAX);
    run(&mut field, FIRE, 60);
    assert_eq!(field.drones.len(), 3);
    let (x, y) = field.ship.pos();
    for (drone, (dx, dy)) in field.drones.iter().zip(DRONE_OFFSETS) {
        assert!(distance(*drone, (x + dx, y + dy)) < 1.0, "{drone:?}");
    }
    for dx in [-18.0, 18.0] {
        let from_drone = field.shots.iter().filter(|s| (s.x - (x + dx)).abs() < 0.5);
        assert!(from_drone.count() >= 2, "a drone at {dx} fires");
    }
    // No fire held, no drone shots.
    let mut field = empty();
    field.take_item(Item::EscortDrone);
    run(&mut field, NOTHING, 30);
    assert!(field.shots.is_empty());
}

#[test]
fn arcs_and_burns_damage_as_stated() {
    let mut field = empty();
    field.take_item(Item::ArcEmitter);
    field.enemies.extend([
        tagged(Kind::Gunship, 1, 100.0, 100.0),
        tagged(Kind::Gunship, 2, 135.0, 100.0),
        tagged(Kind::Gunship, 3, 200.0, 100.0),
    ]);
    field
        .shots
        .push(shot_with(&[Item::ArcEmitter], 100.0, 130.0));
    run(&mut field, NOTHING, 10);
    let full = Kind::Gunship.hp();
    let shot = items::SHOT_DAMAGE;
    let hp: Vec<u32> = field.enemies.iter().map(|e| e.hp).collect();
    let share = (shot as f32 * ARC_SHARE) as u32;
    assert_eq!(hp, [full - shot, full - share, full]);

    let mut field = empty();
    field.enemies.push(tagged(Kind::Gunship, 1, 100.0, 100.0));
    field
        .shots
        .push(shot_with(&[Item::ThermiteTips], 100.0, 130.0));
    while field.enemies[0].burn == 0 {
        field.step(NOTHING);
    }
    assert_eq!(field.enemies[0].burn, BURN_STEPS);
    run(&mut field, NOTHING, BURN_STEPS + 20);
    let ticks = BURN_STEPS / BURN_EVERY;
    assert_eq!(field.enemies[0].hp, full - shot - ticks * BURN_DAMAGE);
    assert_eq!(field.enemies[0].burn, 0);
}

#[test]
fn plating_pulses_on_a_hit() {
    let mut field = empty();
    field.take_item(Item::ReactivePlating);
    field.ship.shield = true;
    let (x, y) = field.ship.pos();
    field
        .bullets
        .extend([bullet_at(x + 40.0, y), bullet_at(x, y - 100.0)]);
    assert_eq!(shoot_ship(&mut field), Event::Nothing);
    assert_eq!((field.hits, field.ship.shield), (1, false));
    assert!(field.pulse.is_some());
    assert_eq!(field.bullets, [bullet_at(x, y - 100.0)]);
}

#[test]
fn phase_shunt_lengthens_the_grace() {
    let mut field = empty();
    field.take_item(Item::PhaseShunt);
    field.ship.shield = true;
    shoot_ship(&mut field);
    assert_eq!(field.ship.invulnerable, SHIELD_GRACE + 60);
}

#[test]
fn deflector_rim_gives_a_shield_each_stage() {
    for rim in [false, true] {
        let mut field = Field::new(2);
        if rim {
            field.take_item(Item::DeflectorRim);
        }
        for stage in 2..=3 {
            field.ship.shield = false;
            field.leg = Leg::Clear(1);
            field.step(NOTHING);
            assert_eq!(field.stage, stage);
            assert_eq!(field.ship.shield, rim);
        }
    }
}

#[test]
fn spare_parts_give_bombs_and_a_shield_once() {
    let mut field = empty();
    field.bombs = MAX_BOMBS - 1;
    field.take_item(Item::SpareParts);
    assert_eq!((field.bombs, field.ship.shield), (MAX_BOMBS, true));
    assert_eq!(field.stats, Stats::default());
}

/// Start the next stage on `field` with no shield (the rim's turn).
fn next_stage_bare(field: &mut Field) {
    field.ship.shield = false;
    field.leg = Leg::Clear(1);
    field.step(NOTHING);
}

/// What the field's enemies, in and waiting, carry.
fn carried(field: &Field) -> Vec<Pickup> {
    let waiting = field.pending.iter().map(|(_, e)| e);
    field
        .enemies
        .iter()
        .chain(waiting)
        .filter_map(|e| e.carries)
        .collect()
}

/// A shield drop falls on the ship with none held: whether the ship has
/// a shield after.
fn shield_drop_taken(field: &mut Field) -> bool {
    field.ship.shield = false;
    field.leg = Leg::Boss;
    field.drops.push(Drop {
        item: Pickup::Shield,
        x: field.ship.x,
        y: field.ship.y,
    });
    field.step(NOTHING);
    field.ship.shield
}

#[test]
fn shield_supply_is_unrationed_before_zone_seven_then_falls_to_a_floor() {
    assert_eq!(SHIELD_ZONE, 7);
    for zone in 1..SHIELD_ZONE {
        assert_eq!(shield_supply(zone), None, "zone {zone}");
    }
    let want = [(7, 2), (8, 2), (9, 1), (10, 1), (20, 1), (u32::MAX, 1)];
    for (zone, supply) in want {
        assert_eq!(shield_supply(zone), Some(supply), "zone {zone}");
    }
    assert_eq!(SHIELD_SUPPLY_MIN, 1);
}

#[test]
fn the_zones_before_the_ration_give_every_free_shield() {
    for lap in [1, SHIELD_ZONE - 1] {
        let mut field = Field::new(2);
        field.start_stage(zone_stage(lap, 1));
        field.take_item(Item::DeflectorRim);
        for stage in 2..ZONE_LEGS {
            next_stage_bare(&mut field);
            assert_eq!(field.zone_leg(), stage);
            assert!(field.ship.shield, "lap {lap} stage {stage}: the rim's");
        }
        for _ in 0..20 {
            assert!(shield_drop_taken(&mut field), "lap {lap}: a drop");
        }
        assert_eq!(field.free_shields_left(), None);
        // A wave's shield drop stays a shield.
        field.spawn(Wave::Column { x: 60.0, count: 2 }, Some(Pickup::Shield));
        assert_eq!(carried(&field), [Pickup::Shield], "lap {lap}");
    }
}

#[test]
fn from_lap_three_free_shields_run_out() {
    let mut field = Field::new(2);
    field.set_zone(SHIELD_ZONE);
    field.take_item(Item::DeflectorRim);
    let supply = SHIELD_SUPPLY;
    for given in 0..supply {
        assert_eq!(field.free_shields_left(), Some(supply - given));
        next_stage_bare(&mut field);
        assert!(field.ship.shield, "the rim's shield {given}");
    }
    assert_eq!(field.free_shields_left(), Some(0));
    next_stage_bare(&mut field);
    assert!(!field.ship.shield, "the rim has nothing left this lap");
    assert!(!shield_drop_taken(&mut field), "nor a drop");
    // A wave's shield drop comes as scrap instead, and says so.
    field.spawn(Wave::Column { x: 60.0, count: 2 }, Some(Pickup::Shield));
    assert_eq!(carried(&field), [Pickup::Scrap]);
    // A shield bought at a dock is not rationed.
    field.ship.shield = false;
    field.take_item(Item::ShieldRefit);
    assert!(field.ship.shield);
    assert_eq!(field.free_shields_left(), Some(0));
    // A drop taken with a shield held uses none of the supply.
    let mut field = Field::new(2);
    field.set_zone(SHIELD_ZONE);
    field.leg = Leg::Boss;
    field.ship.shield = true;
    field.drops.push(Drop {
        item: Pickup::Shield,
        x: field.ship.x,
        y: field.ship.y,
    });
    field.step(NOTHING);
    assert_eq!(field.free_shields_left(), Some(supply));
}

#[test]
fn each_late_lap_brings_its_own_smaller_supply_down_to_the_floor() {
    let mut field = Field::new(2);
    field.set_zone(SHIELD_ZONE);
    for lap in SHIELD_ZONE..SHIELD_ZONE + 6 {
        assert_eq!(field.zone(), lap);
        let supply = shield_supply(lap).unwrap();
        assert!(supply >= SHIELD_SUPPLY_MIN);
        let mut given = 0;
        for _ in 0..ZONE_LEGS {
            given += u32::from(shield_drop_taken(&mut field));
        }
        assert_eq!(given, supply, "lap {lap}");
        next_zone(&mut field);
    }
}

#[test]
fn ship_items_change_its_speed_and_core() {
    let mut field = empty();
    field.take_item(Item::Afterburner);
    let x = field.ship.x;
    field.step(Held {
        left: true,
        ..NOTHING
    });
    assert_eq!(x - field.ship.x, SHIP_SPEED + 0.5);
    let mut field = empty();
    field.take_item(Item::MicroHull);
    let (x, y) = field.ship.pos();
    // A bullet 4 px off: it would hit the plain core, not the small one.
    field.bullets.push(bullet_at(x + 4.0, y));
    field.step(NOTHING);
    assert_eq!(field.hits, 0);
}

// The freighter.

/// A seed whose first sector has a freighter (and so a cargo item).
fn freighter_seed() -> u64 {
    (1..100)
        .find(|&seed| Field::new(seed).cargo.is_some())
        .expect("some first sector has a freighter")
}

#[test]
fn only_a_sector_with_a_freighter_draws_a_cargo_item() {
    for seed in 1..30 {
        let field = Field::new(seed);
        let freighter = field
            .script
            .iter()
            .any(|c| matches!(c.wave, Wave::Freighter { .. }));
        assert_eq!(field.cargo.is_some(), freighter, "seed {seed}");
    }
}

#[test]
fn the_freighter_never_enters_the_ships_zone_and_drops_a_cargo_pod_without_ending_the_stage() {
    let mut field = Field::new(3);
    field.next_cue = usize::MAX;
    field.spawn(Wave::Freighter { x: 120.0 }, None);
    let mut lowest: f32 = -100.0;
    let mut steps = 0;
    while !field.enemies.is_empty() {
        field.step(NOTHING);
        assert!(field.bullets.is_empty(), "it never fires");
        if let Some(f) = field.enemies.first() {
            lowest = lowest.max(f.rect().y + f.rect().h);
        }
        steps += 1;
        assert!(steps < 2000);
    }
    assert_eq!(lowest, FREIGHTER_STOP + Kind::Freighter.size().1 / 2.0);
    assert!(lowest < PLAYER_TOP - items::HIT_MAX);
    // Shot down, it drops scrap and its pod.
    let mut field = Field::new(freighter_seed());
    field.next_cue = usize::MAX;
    let cargo = field.cargo.expect("stage 1 has cargo");
    assert!(cargo.info().pools.contains(&Pool::Cargo));
    field.spawn(Wave::Freighter { x: 120.0 }, None);
    run(&mut field, NOTHING, 200);
    assert!(field.damage(0, u32::MAX, 0));
    let scrap = field.drops.iter().filter(|d| d.item == Pickup::Scrap);
    assert_eq!(scrap.count() as u32, FREIGHTER_SCRAP);
    assert_eq!(field.pedestals.len(), 1);
    assert_eq!(field.pedestals[0].item, cargo);
    settle(&mut field);
    let pod = field.pedestals[0];
    (field.ship.x, field.ship.y) = (pod.x, pod.y);
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!(field.taken, Some(cargo));
    assert_eq!(field.leg, Leg::Waves, "the stage goes on");
    // A second freighter in the stage drops a bomb instead.
    field.spawn(Wave::Freighter { x: 120.0 }, None);
    let last = field.enemies.len() - 1;
    field.damage(last, u32::MAX, 0);
    assert!(field.drops.iter().any(|d| d.item == Pickup::Bomb));
}

#[test]
fn leftover_pods_go_at_the_next_stage() {
    let mut field = empty();
    field
        .pedestals
        .push(Pedestal::new(Item::Lance, 60.0, 180.0, 5));
    field.leg = Leg::Clear(1);
    field.step(NOTHING);
    assert!(field.pedestals.is_empty());
}

#[test]
fn a_priced_pod_waits_for_the_scrap() {
    let mut field = empty();
    let pod = Pedestal {
        price: 10,
        armed: true,
        ..Pedestal::new(Item::RailCoil, 60.0, items::PEDESTAL_Y, 3)
    };
    field.pedestals.push(pod);
    (field.ship.x, field.ship.y) = (pod.x, pod.y);
    field.scrap = 9;
    field.step(NOTHING);
    assert!(field.items.is_empty());
    field.scrap = 12;
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!(
        (field.items.as_slice(), field.scrap),
        (&[Item::RailCoil][..], 2)
    );
}

// Elites, new kinds and boss kinds.

#[test]
fn elites_are_seeded_capped_and_always_drop() {
    let mut found = Vec::new();
    for seed in 1..=30 {
        for stage in 1..=9 {
            let d = difficulty(stage);
            let script = script(seed, stage);
            let elites: Vec<Elite> = script.iter().filter_map(|c| c.elite).collect();
            assert!(
                elites.len() <= stages::ELITES_MAX,
                "seed {seed} stage {stage}"
            );
            if d < stages::ELITE_FROM {
                assert!(elites.is_empty(), "none on the first stage");
            }
            if d < stages::GUNNER_FROM {
                assert!(
                    !elites.contains(&Elite::Gunner),
                    "gunners from difficulty 2"
                );
            }
            found.extend(elites);
        }
    }
    for elite in [Elite::Armoured, Elite::Shielded, Elite::Gunner] {
        assert!(found.contains(&elite), "no {elite:?}");
    }
    assert!(stages::elite_chance(DANGER_MAX + 10) <= stages::ELITE_MAX);
    // The wave's last enemy, the one with the drop, is the elite.
    let mut field = empty();
    let wave = Wave::Column { x: 100.0, count: 3 };
    field.spawn_led(wave, Some(Pickup::Bomb), Some(Elite::Armoured));
    run(&mut field, NOTHING, 3 * COLUMN_DELAY);
    let elites: Vec<&Enemy> = field.enemies.iter().filter(|e| e.elite.is_some()).collect();
    assert_eq!(elites.len(), 1);
    let elite = *elites[0];
    assert_eq!(elite.carries, Some(Pickup::Bomb));
    assert_eq!(elite.hp, Kind::Dart.hp() * ELITE_HP_MUL);
    assert_eq!(field.enemies.last().map(|e| e.id), Some(elite.id));
    let index = field.enemies.len() - 1;
    assert!(field.damage(index, u32::MAX, 0));
    assert!(field.drops.iter().any(|d| d.item == Pickup::Bomb));
    // One that carries nothing drops scrap instead.
    let mut field = empty();
    let mut elite = tagged(Kind::Dart, 1, 100.0, 60.0);
    elite.promote(Elite::Gunner);
    field.enemies.push(elite);
    assert!(field.damage(0, u32::MAX, 0));
    let scrap = field.drops.iter().filter(|d| d.item == Pickup::Scrap);
    assert_eq!(scrap.count() as u32, ELITE_SCRAP);
}

#[test]
fn an_elite_kill_sounds_elite_down_once() {
    let mut field = empty();
    let mut elite = tagged(Kind::Dart, 1, 100.0, 60.0);
    elite.promote(Elite::Armoured);
    field.enemies.push(elite);
    field.enemies.push(tagged(Kind::Dart, 2, 160.0, 60.0));
    let from = field.sounds.len();
    assert!(field.damage(0, u32::MAX, from));
    assert_eq!(field.take_sounds(), [Sound::EliteDown]);
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.take_sounds(), [Sound::Explosion], "a plain kill");
}

#[test]
fn a_shielded_elite_absorbs_its_ward_first() {
    let mut field = empty();
    let mut turret = parked(Kind::Turret, 100.0, 60.0);
    turret.promote(Elite::Shielded);
    field.enemies.push(turret);
    assert!(!field.damage(0, HP_UNIT, 0));
    let hit = field.enemies[0];
    assert_eq!(
        (hit.ward, hit.hp),
        (ELITE_WARD - HP_UNIT, Kind::Turret.hp())
    );
    // The rest of the ward goes, then the hull takes what is left.
    assert!(!field.damage(0, HP_UNIT + 5, 0));
    let hit = field.enemies[0];
    assert_eq!((hit.ward, hit.hp), (0, Kind::Turret.hp() - 5));
}

#[test]
fn a_gunner_fires_one_extra_bullet() {
    let fired = |kind: Kind, elite: Option<Elite>| {
        let mut field = empty();
        let mut enemy = parked(kind, 120.0, 40.0);
        enemy.elite = elite;
        field.enemies.push(enemy);
        run(&mut field, NOTHING, DART_FIRE_AGE + 1);
        field.bullets.len()
    };
    // A turret fires one bullet at once; a gunner two.
    assert_eq!(fired(Kind::Turret, None), 1);
    assert_eq!(fired(Kind::Turret, Some(Elite::Gunner)), 2);
    // Darts hold fire on the first stage, but not gunners.
    assert_eq!(fired(Kind::Dart, None), 0);
    assert_eq!(fired(Kind::Dart, Some(Elite::Gunner)), 2);
    assert_eq!(fired(Kind::Turret, Some(Elite::Armoured)), 1);
}

#[test]
fn mines_expire_and_never_drop_near_the_ship() {
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.enemies.push(parked(Kind::Layer, 60.0, 40.0));
    run(&mut field, NOTHING, MINE_GAP + 1);
    assert_eq!(field.bullets.len(), 1);
    let mine = field.bullets[0];
    assert_eq!(
        (mine.vx, mine.vy, mine.ttl),
        (0.0, SCROLL_SPEED, Some(MINE_STEPS))
    );
    field.enemies.clear();
    run(&mut field, NOTHING, MINE_STEPS - 1);
    assert_eq!(field.bullets.len(), 1, "still there");
    field.step(NOTHING);
    assert!(field.bullets.is_empty(), "gone after its time");
    // Within the safe distance of the ship, no mines.
    let mut field = empty();
    let (x, y) = field.ship.pos();
    field
        .enemies
        .push(parked(Kind::Layer, x, y - SAFE_FIRE_DISTANCE + 4.0));
    run(&mut field, NOTHING, 3 * MINE_GAP + 1);
    assert!(field.bullets.is_empty());
}

#[test]
fn a_hunter_turns_at_most_max_vx() {
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.ship.x = 200.0;
    field.spawn(Wave::Hunters { x: 40.0, count: 1 }, None);
    let (mut x, mut y) = (field.enemies[0].x, field.enemies[0].y);
    let mut closest = f32::MAX;
    for _ in 0..200 {
        field.step(NOTHING);
        let Some(hunter) = field.enemies.first() else {
            break;
        };
        let (dx, dy) = (hunter.x - x, hunter.y - y);
        assert!((0.0..=HUNTER_TURN + 1e-4).contains(&dx), "{dx}");
        assert!((dy - HUNTER_SPEED).abs() < 1e-4, "{dy}");
        (x, y) = (hunter.x, hunter.y);
        closest = closest.min((field.ship.x - x).abs());
    }
    assert!(closest < 1.0, "it caught up sideways: {closest}");
    // Past the ship it goes straight on.
    let mut field = empty();
    let path = Path::Chase {
        vy: HUNTER_SPEED,
        max_vx: HUNTER_TURN,
    };
    field
        .enemies
        .push(tagged_on(Kind::Hunter, 1, (100.0, 290.0), path));
    run(&mut field, NOTHING, 5);
    assert_eq!(field.enemies[0].x, 100.0);
}

/// An enemy of `kind` with its own id, on `path` from `at`.
fn tagged_on(kind: Kind, id: u32, at: (f32, f32), path: Path) -> Enemy {
    Enemy {
        id,
        ..Enemy::new(kind, at, path)
    }
}

/// A field on `stage` (with `seed`) whose boss of `kind` never falls.
fn boss_field(seed: u64, kind: BossKind, stage: u32) -> Field {
    let mut field = Field::new(seed);
    field.stage = stage;
    field.leg = Leg::Boss;
    let mut boss = Boss::new(field.difficulty(), kind);
    boss.hp = u32::MAX;
    field.boss = Some(boss);
    field
}

/// The same, the boss already at its height.
fn boss_at_height(kind: BossKind, stage: u32) -> Field {
    let mut field = boss_field(7, kind, stage);
    field.boss.as_mut().unwrap().y = BOSS_Y;
    field
}

/// The attacks a boss takes in turn over `steps`, and those that fired.
fn attacks_seen(field: &mut Field, steps: u32) -> (Vec<Attack>, Vec<Attack>) {
    let mut attacks = Vec::new();
    let mut fired = Vec::new();
    for _ in 0..steps {
        let enemies = field.enemies.len();
        field.step(NOTHING);
        let attack = field.boss.unwrap().attack;
        if attacks.last() != Some(&attack) {
            attacks.push(attack);
        }
        let shot = !field.bullets.is_empty() || field.enemies.len() > enemies;
        if shot && !fired.contains(&attack) {
            fired.push(attack);
        }
        field.bullets.clear();
    }
    (attacks, fired)
}

#[test]
fn lap_one_bosses_keep_two_attacks() {
    let today = [
        (BossKind::Core, [Attack::Fan, Attack::Stream], "CORE"),
        (BossKind::Carrier, [Attack::Ring, Attack::Spawn], "CARRIER"),
        (BossKind::Lancer, [Attack::Sweep, Attack::Stream], "LANCER"),
    ];
    for (kind, attacks, label) in today {
        assert_eq!(kind.attacks(1), attacks);
        assert_eq!(kind.label(1), label);
        let mut field = boss_at_height(kind, 1);
        field.ship.invulnerable = u32::MAX;
        let (seen, fired) = attacks_seen(&mut field, 3 * ATTACK_STEPS + 10);
        let [first, second] = attacks;
        assert_eq!(seen, [first, second, first, second], "{kind:?}");
        assert_eq!(fired, attacks, "{kind:?}");
    }
}

#[test]
fn a_boss_counts_down_to_its_next_attack() {
    let mut field = boss_at_height(BossKind::Lancer, 2);
    let mut boss = Boss::in_zone(5, BossKind::Lancer, SECOND_FORM_ZONE);
    boss.y = BOSS_Y;
    boss.hp = u32::MAX;
    field.boss = Some(boss);
    let [first, second, third] = [Attack::Sweep, Attack::Stream, Attack::Fan];
    assert_eq!(
        BossKind::Lancer.attacks(SECOND_FORM_ZONE),
        [first, second, third]
    );
    assert_eq!(field.boss.unwrap().steps_to(first), Some(0));
    assert_eq!(field.boss.unwrap().steps_to(third), None);
    // Through the second attack, the third's count falls to its lead,
    // then 0 as it starts.
    let mut last = None;
    for _ in 0..3 * ATTACK_STEPS {
        field.ship.invulnerable = u32::MAX;
        field.step(NOTHING);
        let boss = field.boss.unwrap();
        let to = boss.steps_to(third);
        if boss.attack == second {
            assert_eq!(to, Some(boss.attack_left + ATTACK_LEAD));
        }
        if boss.attack == third {
            assert_eq!(to, Some(0));
            assert!(last.is_some_and(|l: u32| l <= ATTACK_LEAD + 1), "{last:?}");
            break;
        }
        last = to;
    }
    assert_eq!(field.boss.unwrap().attack, third);
}

#[test]
fn lap_two_bosses_cycle_three_attacks_in_order() {
    for kind in BossKind::ALL {
        let attacks = kind.attacks(SECOND_FORM_ZONE);
        assert_eq!(attacks.len(), 3);
        assert_eq!(attacks[..2], *kind.attacks(1), "the first two stay");
        assert!(!kind.attacks(1).contains(&attacks[2]), "a new third");
        let label = kind.label(SECOND_FORM_ZONE);
        assert!(label.ends_with(" II") && label.len() <= 10, "{label}");
        let mut field = boss_at_height(kind, 1);
        field.ship.invulnerable = u32::MAX;
        let mut boss = Boss::in_zone(field.difficulty(), kind, SECOND_FORM_ZONE);
        boss.y = BOSS_Y;
        boss.hp = u32::MAX;
        field.boss = Some(boss);
        assert_eq!(field.boss.unwrap().label(), label);
        let (seen, fired) = attacks_seen(&mut field, 4 * ATTACK_STEPS + 10);
        let want: Vec<Attack> = attacks.iter().chain(&attacks[..2]).copied().collect();
        assert_eq!(seen, want, "{kind:?}");
        assert_eq!(fired, attacks, "{kind:?}");
    }
    // A field in zone 3 brings its bosses, the zone boss too, in that
    // form.
    let mut field = Field::new(5);
    field.start_stage(zone_stage(SECOND_FORM_ZONE, 2));
    field.start_boss();
    assert_eq!(field.boss.unwrap().zone, SECOND_FORM_ZONE);
    field.start_stage(zone_stage(SECOND_FORM_ZONE, ZONE_LEGS));
    field.start_boss();
    assert_eq!(field.boss.unwrap().kind.attacks(SECOND_FORM_ZONE).len(), 3);
    assert_eq!(field.boss.unwrap().zone, SECOND_FORM_ZONE);
}

#[test]
fn lap_blocks_appear_only_from_lap_two() {
    let lap_block = |p: &stages::Placed| stages::LAP_BLOCKS.iter().any(|b| b.name == p.block.name);
    let (mut lap1, mut lap2) = (0, 0);
    for seed in 0..100 {
        for d in 3..=DANGER_MAX {
            let stage = d as u64;
            lap1 += stages::plan_lap(d, &mut plan_rng(seed, stage as u32), 1)
                .iter()
                .filter(|p| lap_block(p))
                .count();
            let plan = stages::plan_lap(
                d,
                &mut plan_rng(seed, stage as u32),
                stages::LAP_BLOCKS_ZONE,
            );
            lap2 += plan.iter().filter(|p| lap_block(p)).count();
            assert!(plan.iter().all(|p| p.block.from <= d), "seed {seed} d {d}");
        }
    }
    assert_eq!(lap1, 0);
    assert!(lap2 > 100, "{lap2}");
    // In play: a lap 2 field draws them, lap 1 never.
    let names = |lap: u32| {
        let mut seen = Vec::new();
        for seed in 0..40 {
            let mut field = Field::new(seed);
            let stage = zone_stage(lap, 2);
            field.start_stage(stage);
            let blocks = stages::plan_lap(field.base(), &mut plan_rng(field.seed, stage), lap);
            seen.extend(blocks.iter().map(|p| p.block.name));
        }
        seen
    };
    assert!(!names(2).contains(&"escort"));
    let late = names(stages::LAP_BLOCKS_ZONE);
    assert!(late.contains(&"escort") && late.contains(&"pincer"));
}

#[test]
fn every_lap_block_fits_the_budget_and_screen() {
    for block in &stages::LAP_BLOCKS {
        assert!(block.cost <= stages::budget(block.from), "{}", block.name);
        assert!(block.last() < block.span, "{}", block.name);
        assert!(!block.has_turrets() && !block.has_freighter());
    }
    for seed in 1..=30 {
        for d in 3..=DANGER_MAX {
            let at = format!("seed {seed} d {d}");
            let plan = stages::plan_lap(d, &mut plan_rng(seed, d), 2);
            let spent: u32 = plan.iter().map(|p| p.block.cost).sum();
            assert!(spent <= stages::budget(d), "{at}: spent {spent}");
            let script = stages::generate_lap(d, &mut plan_rng(seed, d), false, 2);
            assert!(script.windows(2).all(|w| w[0].at <= w[1].at), "{at}");
            let drops: Vec<Pickup> = script.iter().filter_map(|c| c.drop).collect();
            assert_eq!(drops, stages::DROPS, "{at}");
            for cue in &script {
                assert!(
                    (stages::FIRST_CUE..=stages::LAST_CUE).contains(&cue.at),
                    "{at}"
                );
                match cue.wave {
                    Wave::Column { x, .. } | Wave::Gunship { x } | Wave::Hunters { x, .. } => {
                        assert!((8.0..=WIDTH - 8.0).contains(&x), "{at}: x {x}");
                    }
                    Wave::Sweep { y, .. } => {
                        let half = Kind::Sweeper.size().1 / 2.0;
                        assert!(y + SWEEP_DIP + half <= PLAYER_TOP, "{at}");
                    }
                    Wave::Layers { y, .. } => {
                        let low = y + LAYER_DIP + Kind::Layer.size().1;
                        assert!(low <= PLAYER_TOP, "{at}: layers fly high");
                    }
                    _ => {}
                }
            }
        }
    }
}

/// A field in zone 5 (a base a level up, leg C) whose base is
/// `DANGER_MAX`, its surge full: the second form, revenge fire and the
/// late blocks.
fn lap_two_at_max(seed: u64) -> Field {
    let mut field = Field::new(seed);
    field.lift = 1;
    field.start_stage(zone_stage(5, 3));
    assert_eq!(field.base(), DANGER_MAX);
    field.sector_combat = SURGE_STEPS as u32;
    field
}

#[test]
fn lap_two_attacks_and_blocks_can_be_dodged_at_danger_max() {
    // (Firing, with revenge fire: `lap_two_revenge_fire_can_be_dodged`.)
    for seed in [1, 2] {
        // Each boss's third attack, through two of its turns.
        for kind in BossKind::ALL {
            let mut field = lap_two_at_max(seed);
            field.script.clear();
            field.leg = Leg::Boss;
            let mut boss = Boss::in_zone(DANGER_MAX, kind, SECOND_FORM_ZONE);
            boss.y = BOSS_Y;
            boss.hp = u32::MAX;
            boss.attack = kind.attacks(SECOND_FORM_ZONE)[2];
            field.boss = Some(boss);
            let (mut hits, mut most) = (0, 0);
            for _ in 0..ATTACK_STEPS / REPLAN - 1 {
                hits += dodge(&mut field, REPLAN);
                most = most.max(field.bullets.len());
            }
            assert_eq!(
                field.boss.unwrap().attack,
                kind.attacks(SECOND_FORM_ZONE)[2]
            );
            assert_eq!(field.difficulty(), DANGER_MAX);
            assert_eq!(hits, 0, "seed {seed} {kind:?}");
            assert!(most <= BULLETS_READABLE, "seed {seed} {kind:?}: {most}");
        }
        // Each lap block, both ways round.
        for block in &stages::LAP_BLOCKS {
            for mirror in [false, true] {
                let mut field = lap_two_at_max(seed);
                let placed = stages::Placed {
                    at: stages::FIRST_CUE,
                    block,
                    mirror,
                    shift: 0.0,
                };
                field.script = placed.cues().collect();
                field.script.sort_by_key(|c| c.at);
                let (mut hits, mut most) = (0, 0);
                for _ in 0..(stages::FIRST_CUE + block.span + 400) / REPLAN {
                    hits += dodge(&mut field, REPLAN);
                    most = most.max(field.bullets.len());
                }
                assert_eq!(hits, 0, "seed {seed} {} {mirror}", block.name);
                assert!(most <= BULLETS_READABLE, "{}: {most}", block.name);
            }
        }
    }
}

/// Lap 2 sector 7 at the top danger (heat 1), its waves then its boss,
/// dodged with the gun firing so revenge fire flies: the hits, the most
/// bullets at once and the revenge bullets fired.
fn dodge_lap_two_firing(seed: u64) -> (u32, usize) {
    let (hits, most, _) = lap_two_firing(seed);
    (hits, most)
}

fn lap_two_firing(seed: u64) -> (u32, usize, usize) {
    let mut field = lap_two_at_max(seed);
    assert!(field.zone() >= REVENGE_ZONE);
    let (mut hits, mut most, mut revenge) = (0, 0, 0);
    let mut play = |field: &mut Field| {
        let flying = field.bullets.iter().filter(|b| b.revenge).count();
        hits += dodge_firing(field, 1);
        let now = field.bullets.iter().filter(|b| b.revenge).count();
        revenge += now.saturating_sub(flying);
        most = most.max(field.bullets.len());
    };
    while field.leg == Leg::Waves {
        play(&mut field);
    }
    field.start_boss();
    field.boss.as_mut().unwrap().hp = u32::MAX;
    for _ in 0..150 + 3 * ATTACK_STEPS {
        play(&mut field);
    }
    (hits, most, revenge)
}

#[test]
fn lap_two_revenge_fire_can_be_dodged() {
    let mut revenge = 0;
    for seed in [1, 2] {
        let (hits, most, fired) = lap_two_firing(seed);
        assert_eq!(hits, 0, "seed {seed}");
        assert!(most <= BULLETS_READABLE, "seed {seed}: {most}");
        revenge += fired;
    }
    assert!(revenge >= 10, "{revenge} revenge bullets");
}

#[test]
fn a_tall_boss_comes_in_from_wholly_above_the_field() {
    let lancer = Boss::new(0, BossKind::Lancer);
    assert_eq!(lancer.rect().y + lancer.rect().h, -20.0);
    for kind in BossKind::ALL {
        let field = boss_at_height(kind, 1);
        let (w, h) = kind.size();
        let rect = field.boss.unwrap().rect();
        assert_eq!((rect.w, rect.h), (w, h));
    }
}

#[test]
fn the_ring_leaves_gaps_wider_than_the_ship() {
    // Neighbouring bullets of the fullest ring, at the top of the ship's
    // zone, are further apart than the ship's core plus a bullet each side.
    let gap = TAU / RING_COUNT_MAX as f32;
    for kind in BossKind::ALL {
        let nearest = PLAYER_TOP - SHIP_HIT - (BOSS_Y + kind.size().1 / 2.0);
        let room = 2.0 * nearest * (gap / 2.0).sin();
        assert!(room > 2.0 * (SHIP_HIT + BULLET_R) + 2.0, "{kind:?}: {room}");
    }
    assert_eq!(ring_count(0), RING_COUNT);
    assert_eq!(ring_count(DANGER_MAX), RING_COUNT_MAX);
    let angles = ring_angles(RING_COUNT_MAX, 0.0);
    assert_eq!(angles.len() as u32, RING_COUNT_MAX);
    assert_eq!(angles[0], 0.0, "one straight down");
    let turned = ring_angles(RING_COUNT_MAX, 0.5);
    assert!((turned[0] - gap / 2.0).abs() < 1e-6);
}

#[test]
fn the_sweep_line_can_be_crossed() {
    // At the hardest, every two bullets of the sweep in the ship's zone are
    // far enough apart for the ship's core and a bullet each side.
    let mut field = boss_at_height(BossKind::Lancer, zone_stage(PLATEAU_ZONE, 1));
    field.ship.invulnerable = u32::MAX;
    (field.ship.x, field.ship.y) = (WIDTH / 2.0, SHIP_BOTTOM);
    let room = 2.0 * (SHIP_HIT + BULLET_R) + 2.0;
    let mut closest = f32::MAX;
    for _ in 0..ATTACK_STEPS - 1 {
        field.step(NOTHING);
        assert_eq!(field.boss.unwrap().attack, Attack::Sweep);
        let zone: Vec<(f32, f32)> = field
            .bullets
            .iter()
            .filter(|b| b.y >= PLAYER_TOP - SHIP_HIT)
            .map(|b| (b.x, b.y))
            .collect();
        for (i, &a) in zone.iter().enumerate() {
            for &b in &zone[i + 1..] {
                closest = closest.min(distance(a, b));
            }
        }
    }
    assert!(closest > room && closest < 100.0, "{closest}");
    // Each sweep swings all the way across, back and forth.
    assert_eq!(sweep_angle(0, false), -SWEEP_ARC);
    assert!((sweep_angle(SWEEP_SHOTS - 1, false) - SWEEP_ARC).abs() < 1e-6);
    assert_eq!(sweep_angle(0, true), SWEEP_ARC);
}

#[test]
fn minions_cap_at_six() {
    let mut field = empty();
    let boss = Boss::new(0, BossKind::Carrier);
    field.launch(&boss);
    assert_eq!(field.enemies.len(), SPAWN_COUNT);
    let ids: Vec<u32> = field.enemies.iter().map(|e| e.id).collect();
    assert!(ids[0] > 0 && ids[0] != ids[1], "{ids:?}");
    assert!(field.enemies.iter().all(|e| e.carries.is_none()));
    for _ in 0..5 {
        field.launch(&boss);
    }
    assert_eq!(field.enemies.len(), MINIONS_MAX);
    // Shot down, they drop nothing at all, not even scrap.
    while !field.enemies.is_empty() {
        assert!(field.damage(0, u32::MAX, 0));
    }
    assert!(field.drops.is_empty());
}

#[test]
fn boss_kind_sequence_is_seeded_and_never_repeats() {
    let run_of = |seed| (1..=12).map(|s| boss_kind(seed, s)).collect::<Vec<_>>();
    let mut seen = Vec::new();
    for seed in 1..=20 {
        let kinds = run_of(seed);
        assert_eq!(kinds, run_of(seed));
        assert_eq!(kinds[0], BossKind::Core);
        assert!(kinds.windows(2).all(|w| w[0] != w[1]), "{kinds:?}");
        seen.extend(kinds);
    }
    assert!(BossKind::ALL.iter().all(|k| seen.contains(k)));
    assert!((2..=20).any(|seed| run_of(seed) != run_of(1)));
    // The field brings in the boss its seed and stage pick.
    let mut field = Field::new(4);
    field.stage = 5;
    field.start_boss();
    assert_eq!(field.boss.unwrap().kind, boss_kind(4, 5));
}

/// A boss of `kind` coming in, then through both its attacks twice, for
/// the autopilot: the hits taken and the most bullets on the field.
fn dodge_boss(seed: u64, kind: BossKind, stage: u32) -> (u32, usize) {
    let mut field = boss_field(seed, kind, stage);
    let (mut hits, mut most) = (0, 0);
    for _ in 0..(150 + 4 * ATTACK_STEPS) / REPLAN {
        hits += dodge(&mut field, REPLAN);
        most = most.max(field.bullets.len());
    }
    (hits, most)
}

#[test]
fn every_boss_kind_can_be_dodged() {
    for kind in BossKind::ALL {
        for stage in [2, 8] {
            for seed in [1, 2] {
                let (hits, most) = dodge_boss(seed, kind, stage);
                assert_eq!(hits, 0, "{kind:?} stage {stage} seed {seed}");
                assert!(most >= 8, "{kind:?} stage {stage} fired only {most}");
            }
        }
    }
}

#[test]
fn a_hunter_slows_when_dilated_and_chases_a_decoy() {
    let mut field = empty();
    field.ship.invulnerable = u32::MAX;
    field.spawn(Wave::Hunters { x: 120.0, count: 1 }, None);
    // A decoy far to the left pulls it that way, not towards the ship.
    field.decoy = Some((20.0, 250.0, 1_000));
    field.dilate = 1_000;
    let (x, y) = (field.enemies[0].x, field.enemies[0].y);
    field.step(NOTHING);
    let hunter = field.enemies[0];
    let (dx, dy) = (hunter.x - x, hunter.y - y);
    assert!((dy - HUNTER_SPEED * DILATE_RATE).abs() < 1e-4, "{dy}");
    assert!((dx + HUNTER_TURN * DILATE_RATE).abs() < 1e-4, "{dx}");
}

// Routes.

/// Step until the route cards take picks.
fn open_route(field: &mut Field) {
    for _ in 0..=ROUTE_WAIT {
        if matches!(field.leg, Leg::Route(s) if s >= ROUTE_WAIT) {
            return;
        }
        field.step(NOTHING);
    }
    panic!("no route: {:?}", field.leg);
}

/// Pick route card `index` once it can be, and fly the jump to the next
/// sector; what the jump's last step brought.
fn pick(field: &mut Field, index: usize) -> Event {
    open_route(field);
    assert!(field.choose(index));
    let mut event = Event::Nothing;
    while matches!(field.leg, Leg::Clear(_)) {
        event = field.step(NOTHING);
    }
    event
}

/// A field at the start of a dock of kind `node` (stage 2).
fn dock(seed: u64, node: Node) -> Field {
    let mut field = Field::new(seed);
    field.node = node;
    field.leg = Leg::Clear(1);
    assert_eq!(field.step(NOTHING), Event::StageStart);
    assert_eq!(field.leg, Leg::Dock(DOCK_STEPS));
    field
}

/// Fly into a pod and take it.
fn take(field: &mut Field, pod: Pedestal) -> Event {
    (field.ship.x, field.ship.y) = (pod.x, pod.y);
    field.step(NOTHING)
}

#[test]
fn the_map_is_the_same_for_the_same_seed_and_zone_and_differs_across_them() {
    assert_eq!(Map::new(3, 1), Map::new(3, 1));
    assert_eq!(Field::new(3).map, Map::new(3, 1));
    let first = Map::new(1, 1);
    let seeds = (2..22).filter(|&seed| Map::new(seed, 1) != first).count();
    assert!(seeds >= 15, "{seeds}");
    let zones = (2..12)
        .filter(|&zone| Map::new(1, zone).nodes != first.nodes)
        .count();
    assert!(zones >= 7, "{zones}");
}

/// The links of `map` from leg `leg` (1 is A), as (from lane, to lane).
fn links_of(map: &Map, leg: usize) -> Vec<(usize, usize)> {
    let mut links = Vec::new();
    for from in 0..LANES {
        for to in 0..LANES {
            if map.links[leg - 1][from][to] {
                links.push((from, to));
            }
        }
    }
    links
}

#[test]
fn ten_thousand_maps_keep_every_rule() {
    use std::collections::HashSet;
    let (mut fallbacks, mut maps) = (0, 0);
    let mut kinds = HashSet::new();
    let mut lanes_used = [false; LANES];
    for seed in 0..1_000u64 {
        let mut shops_in_pair = 0;
        let mut derelicts_in_pair = 0;
        for zone in 1..=10 {
            let map = Map::new(seed, zone);
            maps += 1;
            fallbacks += usize::from(map.fallback);
            let at = format!("seed {seed} zone {zone}");
            // Legs A and D: one node each, in the middle.
            assert_eq!(map.nodes[0], [None, Some(Node::Normal), None], "{at}");
            assert_eq!(map.nodes[3], [None, Some(Node::Boss), None], "{at}");
            for leg in [1, 2] {
                let count = map.nodes[leg].iter().flatten().count();
                assert!((2..=3).contains(&count), "{at}: {count} at leg {leg}");
                for (lane, node) in map.nodes[leg].iter().enumerate() {
                    if let Some(node) = node {
                        assert_ne!(*node, Node::Boss, "{at}");
                        kinds.insert(*node);
                        lanes_used[lane] = true;
                    }
                }
            }
            // B to C: next lanes only, one or two each, none crossing,
            // every C node reached.
            let bc = links_of(&map, 2);
            for &(from, to) in &bc {
                assert!(from.abs_diff(to) <= 1, "{at}: {from} -> {to}");
                assert!(map.nodes[1][from].is_some() && map.nodes[2][to].is_some());
                for &(f2, t2) in &bc {
                    assert!(!(from < f2 && to > t2), "{at}: links cross");
                }
            }
            for lane in 0..LANES {
                let out = bc.iter().filter(|l| l.0 == lane).count();
                if map.nodes[1][lane].is_some() {
                    assert!((1..=2).contains(&out), "{at}: lane {lane} has {out}");
                }
                if map.nodes[2][lane].is_some() {
                    assert!(bc.iter().any(|l| l.1 == lane), "{at}: C {lane} unreached");
                }
            }
            // A leads to every B node; every C node to the boss.
            assert_eq!(
                links_of(&map, 1).len(),
                map.nodes[1].iter().flatten().count()
            );
            assert_eq!(
                links_of(&map, 3).len(),
                map.nodes[2].iter().flatten().count()
            );
            // Every path holds a fight at B or C.
            let paths = map.paths();
            assert!(!paths.is_empty(), "{at}");
            for (b, c) in paths {
                let fights = [map.node(2, b), map.node(3, c)];
                assert!(fights.iter().flatten().any(|n| n.fights()), "{at}: {b} {c}");
            }
            // Zone 1's leg B teaches: a patrol, no nest.
            if zone == 1 {
                assert!(map.nodes[1].contains(&Some(Node::Normal)), "{at}");
                assert!(!map.nodes[1].contains(&Some(Node::Nest)), "{at}");
            }
            let all: Vec<Node> = map.nodes.iter().flatten().flatten().copied().collect();
            let derelicts = all.iter().filter(|&&n| n == Node::Derelict).count();
            assert!(zone >= route::DERELICT_FROM || derelicts == 0, "{at}");
            shops_in_pair += all.iter().filter(|&&n| n == Node::Shop).count();
            derelicts_in_pair += derelicts;
            if zone % 2 == 0 {
                assert!(shops_in_pair >= 1, "{at}: no shop in two zones");
                assert!(derelicts_in_pair <= 1, "{at}: two derelicts");
                (shops_in_pair, derelicts_in_pair) = (0, 0);
            }
        }
    }
    assert!(fallbacks * 100 <= maps, "{fallbacks} fallbacks of {maps}");
    for node in [
        Node::Normal,
        Node::Hard,
        Node::Nest,
        Node::Treasure,
        Node::Shop,
        Node::Derelict,
        Node::Repair,
    ] {
        assert!(kinds.contains(&node), "{node:?}");
        assert!(node.name().len() <= route::NODE_NAME_MAX);
    }
    assert_eq!(lanes_used, [true; LANES]);
}

#[test]
fn locked_docks_never_show_on_the_map() {
    let locked = Unlocks {
        shop: false,
        derelict: false,
    };
    for seed in 0..200 {
        for zone in 1..=4 {
            let (open, shut) = (Map::new(seed, zone), Map::with(seed, zone, locked));
            assert_eq!(open.links, shut.links);
            for (a, b) in open.nodes.iter().flatten().zip(shut.nodes.iter().flatten()) {
                match a {
                    Some(Node::Shop | Node::Derelict) => {
                        assert!(matches!(b, Some(Node::Treasure | Node::Repair)))
                    }
                    other => assert_eq!(other, b),
                }
            }
        }
    }
}

#[test]
fn every_path_of_a_zone_reaches_its_boss() {
    for seed in 0..20 {
        let map = Map::new(seed, 1);
        for (b, c) in map.paths() {
            let mut field = Field::new(seed);
            for lane in [b, c] {
                field.leave_stage();
                field.leg = Leg::Route(ROUTE_WAIT);
                assert!(field.choose_lane(lane), "seed {seed} lane {lane}");
                field.leg = Leg::Clear(1);
                assert_eq!(field.step(NOTHING), Event::StageStart);
                assert_eq!(field.lane, lane);
            }
            field.leave_stage();
            assert_eq!(field.leg, Leg::Clear(CLEAR_STEPS));
            field.leg = Leg::Clear(1);
            field.step(NOTHING);
            assert_eq!((field.zone_leg(), field.node), (ZONE_LEGS, Node::Boss));
        }
        // A lane the map does not link to is refused.
        let mut field = Field::new(seed);
        field.leave_stage();
        field.leg = Leg::Route(ROUTE_WAIT);
        let b = field.choices()[0].0;
        assert!(field.choose_lane(b));
        field.leg = Leg::Clear(1);
        field.step(NOTHING);
        field.leave_stage();
        field.leg = Leg::Route(ROUTE_WAIT);
        let reached: Vec<usize> = field.choices().iter().map(|c| c.0).collect();
        for lane in (0..LANES).filter(|l| !reached.contains(l)) {
            assert!(!field.choose_lane(lane), "seed {seed}: lane {lane}");
        }
    }
}

#[test]
fn a_choice_waits_for_route_wait() {
    let mut field = empty();
    assert!(!field.choose(0), "not during a fight");
    field.leave_stage();
    assert_eq!(field.leg, Leg::Route(0));
    field.take_sounds();
    let mut events = run(&mut field, NOTHING, ROUTE_WAIT - 1);
    assert!(!field.choose(0), "too soon");
    events.push(field.step(NOTHING));
    let opened = events.iter().filter(|&&e| e == Event::RouteOpen).count();
    assert_eq!((opened, events.last()), (1, Some(&Event::RouteOpen)));
    assert_eq!(field.take_sounds(), [Sound::Route]);
    let choices = field.choices();
    assert!(!field.choose(choices.len()), "the map's nodes only");
    assert!(field.choose(1));
    assert_eq!(field.next_node, Some(choices[1].1));
    assert_eq!(field.leg, Leg::Clear(CLEAR_STEPS));
    assert_eq!(field.take_sounds(), [Sound::Pick]);
    assert!(!field.choose(0), "once");
}

#[test]
fn the_picked_node_applies_when_the_next_sector_starts() {
    for index in [0, 1] {
        let mut field = Field::new(5);
        field.leave_stage();
        open_route(&mut field);
        let pair: Vec<Node> = field.choices().iter().map(|c| c.1).collect();
        let before = (field.node, field.base());
        assert!(field.choose(index));
        // Through the jump the sector is still the one just cleared.
        while matches!(field.leg, Leg::Clear(_)) {
            assert_eq!((field.node, field.base()), before);
            field.step(NOTHING);
        }
        assert_eq!((field.stage, field.node), (2, pair[index]));
        assert_eq!(field.next_node, None);
        assert_eq!(field.base(), field.base_for(2, pair[index]));
    }
}

#[test]
fn hard_and_nest_add_difficulty_and_pods() {
    for (node, extra, pods) in [(Node::Normal, 0, 2), (Node::Hard, 1, 3), (Node::Nest, 1, 2)] {
        let mut field = Field::new(3);
        field.stage = 2;
        field.node = node;
        assert_eq!(field.difficulty(), difficulty(2) + extra, "{node:?}");
        // On the plateau the node's step stops at the cap.
        field.stage = zone_stage(PLATEAU_ZONE, 2);
        assert_eq!(field.difficulty(), DANGER_MAX, "{node:?}");
        field.stage = 2;
        kill_boss(&mut field);
        assert_eq!(field.pedestals.len(), pods, "{node:?}");
        let set = field.pedestals[0].set;
        assert!(field.pedestals.iter().all(|p| p.set == set && p.price == 0));
        let xs: Vec<f32> = field.pedestals.iter().map(|p| p.x).collect();
        assert!(xs.windows(2).all(|w| w[1] - w[0] >= 40.0), "{xs:?}");
        let rare = field.pedestals.iter().any(|p| p.item.info().quality == 3);
        if node == Node::Nest {
            assert!(rare, "a nest offers the rare ones first");
        }
        // Taking one takes the set and opens the route.
        settle(&mut field);
        let pod = field.pedestals[pods - 1];
        assert_eq!(take(&mut field, pod), Event::ItemTaken);
        assert_eq!(field.taken, Some(pod.item));
        assert_eq!(field.leg, Leg::Route(0));
        assert!(field.pedestals.is_empty());
    }
}

#[test]
fn docks_have_no_enemies_and_end_by_pick_beacon_or_timeout() {
    for (node, pods) in [
        (Node::Treasure, 2),
        (Node::Shop, 4),
        (Node::Derelict, 2),
        (Node::Repair, 2),
    ] {
        let mut field = dock(4, node);
        assert!(field.safe());
        assert!(field.script.is_empty(), "no script, no guns");
        for _ in 0..300 {
            field.step(FIRE);
            assert!(
                field.enemies.is_empty() && field.bullets.is_empty(),
                "{node:?}"
            );
            assert!(field.boss.is_none(), "{node:?}");
        }
        assert!(matches!(field.leg, Leg::Dock(_)), "{node:?}");
        assert_eq!(field.pedestals.len(), pods, "{node:?}");
        assert!(field.pedestals.iter().all(Pedestal::stopped));
        let pool = match node {
            Node::Treasure => Pool::Cargo,
            Node::Shop => Pool::Shop,
            Node::Derelict => Pool::Derelict,
            _ => Pool::Repair,
        };
        for (i, pod) in field.pedestals.iter().enumerate() {
            let service = node == Node::Shop && i == 3;
            assert!(service || pod.item.info().pools.contains(&pool), "{pod:?}");
        }
    }
    // A pick ends a dock that offers one set.
    for node in [Node::Treasure, Node::Derelict] {
        let mut field = dock(4, node);
        settle(&mut field);
        let pod = field.pedestals[0];
        assert_eq!(take(&mut field, pod), Event::ItemTaken);
        assert_eq!(field.taken, Some(pod.item));
        assert_eq!(field.leg, Leg::Route(0), "{node:?}");
        assert!(field.pedestals.is_empty(), "{node:?}");
    }
    // A shop sells one pod at a time and stays open.
    let mut field = dock(4, Node::Shop);
    field.scrap = items::SERVICE_PRICE + 60;
    settle(&mut field);
    let pod = field.pedestals[0];
    take(&mut field, pod);
    assert_eq!(field.taken, Some(pod.item));
    assert_eq!(field.pedestals.len(), 3);
    assert!(matches!(field.leg, Leg::Dock(_)));
    // The beacon takes a ship that comes to it, not one that starts there.
    let mut field = dock(4, Node::Shop);
    (field.ship.x, field.ship.y) = EXIT;
    run(&mut field, NOTHING, 10);
    assert!(matches!(field.leg, Leg::Dock(_)), "not on arrival");
    field.ship.y = EXIT.1 - 40.0;
    field.step(NOTHING);
    field.ship.y = EXIT.1;
    field.step(NOTHING);
    assert_eq!(field.leg, Leg::Route(0));
    assert!(field.pedestals.is_empty(), "the shelves are left behind");
    // A dock closes in time.
    let mut field = dock(4, Node::Repair);
    run(&mut field, NOTHING, DOCK_STEPS - 1);
    assert_eq!(field.leg, Leg::Dock(1));
    field.step(NOTHING);
    assert_eq!(field.leg, Leg::Route(0));
}

#[test]
fn shop_prices_by_quality_and_scrap_is_spent() {
    assert_eq!(items::price(Item::FusionCell, false), 25);
    assert_eq!(items::price(Item::HeavySlugs, false), 40);
    assert_eq!(items::price(Item::SeekerChip, false), 60);
    assert_eq!(items::price(Item::ShieldRefit, false), items::SERVICE_PRICE);
    // A black market takes two fifths off.
    assert_eq!(items::price(Item::FusionCell, true), 15);
    assert_eq!(items::price(Item::HeavySlugs, true), 24);
    assert_eq!(items::price(Item::SeekerChip, true), 36);
    assert_eq!(items::price(Item::ShieldRefit, true), 9);
    let mut field = dock(6, Node::Shop);
    field.scrap = 99;
    settle(&mut field);
    let xs: Vec<f32> = field.pedestals.iter().map(|p| p.x).collect();
    assert_eq!(xs, SHOP_XS);
    let mut sets: Vec<u32> = field.pedestals.iter().map(|p| p.set).collect();
    sets.dedup();
    assert_eq!(sets.len(), 4, "each pod its own set");
    for (i, pod) in field.pedestals.iter().enumerate() {
        assert_eq!(pod.price, items::price(pod.item, false));
        assert_eq!(pod.item.is_service(), i == 3, "{:?}", pod.item);
        assert!(i == 3 || pod.item.info().pools.contains(&Pool::Shop));
    }
    // Buying spends the price, and only that pod goes.
    let pod = field.pedestals[1];
    assert_eq!(take(&mut field, pod), Event::ItemTaken);
    assert_eq!(field.taken, Some(pod.item));
    assert_eq!(field.scrap, 99 - pod.price);
    assert_eq!(field.pedestals.len(), 3);
    assert!(matches!(field.leg, Leg::Dock(_)));
    // With a black market held, the shelves are cheaper.
    let mut field = dock(6, Node::Shop);
    field.take_item(Item::BlackMarket);
    field.start_stage(2);
    for pod in &field.pedestals {
        assert_eq!(pod.price, items::price(pod.item, true), "{pod:?}");
    }
}

#[test]
fn unaffordable_pods_stay() {
    let mut field = dock(6, Node::Shop);
    settle(&mut field);
    let pod = field.pedestals[0];
    field.scrap = pod.price - 1;
    field.take_sounds();
    assert_eq!(take(&mut field, pod), Event::Nothing);
    run(&mut field, NOTHING, 30);
    assert_eq!(field.pedestals.len(), 4, "still on the shelf");
    assert_eq!((field.scrap, field.taken), (pod.price - 1, None));
    assert!(!field.take_sounds().contains(&Sound::Item));
    // Once it is paid for, it goes (it was armed while the ship was
    // still away from it).
    field.scrap = pod.price;
    assert_eq!(field.step(NOTHING), Event::ItemTaken);
    assert_eq!((field.scrap, field.taken), (0, Some(pod.item)));
}

#[test]
fn repair_services_are_not_items() {
    for item in Item::SERVICES {
        assert!(!item.kept() && item.is_service());
        assert_eq!(item.info().slot, Slot::Service);
        assert_eq!(item.info().pools, [Pool::Repair]);
        assert_eq!(Stats::from_items(&[item]), Stats::default());
    }
    let mut field = dock(4, Node::Repair);
    settle(&mut field);
    field.ship.shield = false;
    field.bombs = 0;
    let pod = *field
        .pedestals
        .iter()
        .find(|p| p.item == Item::BombRefill)
        .unwrap();
    let seen = field.seen;
    field.take_sounds();
    assert_eq!(take(&mut field, pod), Event::ItemTaken);
    assert_eq!(field.bombs, START_BOMBS);
    assert_eq!(field.taken, Some(Item::BombRefill));
    assert!(
        field.items.is_empty() && field.seen == seen,
        "not held, not seen"
    );
    assert!(!field.ship.shield, "one or the other");
    assert!(field.pedestals.is_empty());
    assert_eq!(field.leg, Leg::Route(0));
    assert!(field.take_sounds().contains(&Sound::Item));
    // The shield refit, and a refill never takes bombs away.
    field.take_item(Item::ShieldRefit);
    assert!(field.ship.shield);
    field.bombs = MAX_BOMBS;
    field.take_item(Item::BombRefill);
    assert_eq!(field.bombs, MAX_BOMBS);
    assert!(field.items.is_empty());
}

#[test]
fn nothing_fires_and_nothing_hits_on_the_route_at_docks_or_at_a_gate() {
    let fired = |leg: Leg| {
        let mut field = empty();
        field.leg = leg;
        field.enemies.push(parked(Kind::Turret, 120.0, 40.0));
        field.bullets.push(bullet_at(field.ship.x, field.ship.y));
        run(&mut field, NOTHING, CLEAR_STEPS - 1);
        (field.hits, field.bullets.len())
    };
    for leg in [Leg::Route(0), Leg::Dock(DOCK_STEPS), Leg::Gate] {
        assert_eq!(fired(leg), (0, 1), "{leg:?}");
    }
    let (hits, bullets) = fired(Leg::Boss);
    assert!(hits > 0 && bullets > 0, "in a fight it does");
}

#[test]
fn the_zone_boss_is_the_maps_kind_and_its_salvage_leads_to_the_gate() {
    let mut field = Field::new(2);
    field.stage = zone_stage(1, ZONE_LEGS - 1);
    field.leave_stage();
    assert_eq!(
        field.leg,
        Leg::Clear(CLEAR_STEPS),
        "no pick before the boss"
    );
    let events = run(&mut field, NOTHING, CLEAR_STEPS);
    assert_eq!(events.last(), Some(&Event::StageStart));
    assert_eq!((field.zone_leg(), field.node), (ZONE_LEGS, Node::Boss));
    assert_eq!((field.leg, field.theme()), (Leg::Waves, Theme::Fortress));
    assert_eq!(field.stage_steps(), BOSS_LEG_STEPS);
    assert!(field.script.iter().all(|c| c.at < BOSS_LEG_STEPS));
    field.start_boss();
    let boss = field.boss.unwrap();
    assert_eq!(boss.kind, field.map.boss);
    assert_eq!(boss.max_hp, zone_boss_hp(1));
    // Its attacks start at the leg's danger.
    assert_eq!(field.base(), zone_danger(1, ZONE_LEGS));
    // It never escapes; its fall leaves pods, then the gate.
    assert_eq!(field.boss_steps_left(), None);
    kill_boss(&mut field);
    assert_eq!(field.leg, Leg::Salvage);
    assert!(!field.pedestals.is_empty());
    field.take_sounds();
    field.leave_stage();
    assert_eq!(field.leg, Leg::Gate);
    assert!(field.pedestals.is_empty());
    assert!(field.take_sounds().contains(&Sound::Gate));
    assert_eq!(field.step(NOTHING), Event::GateOpen);
    let gate = field.gate.clone().unwrap();
    assert_eq!((gate.number, gate.rung, gate.boon), (1, None, None));
    assert_eq!(gate.boons.len(), zone::BOONS);
    assert!(field.pick_boon(1));
    assert!(!field.pick_boon(0), "one boon");
    assert!(field.dive());
    let events = run(&mut field, NOTHING, CLEAR_STEPS);
    assert_eq!(events.last(), Some(&Event::ZoneStart));
    assert!(
        events[..events.len() - 1]
            .iter()
            .all(|&e| e == Event::Nothing)
    );
    assert_eq!(
        (field.zone(), field.zone_leg(), field.leg),
        (2, 1, Leg::Waves)
    );
    assert_eq!(field.map, Map::new(2, 2));
}

/// What `play_run` logs each step: stage, node, score and items held.
type RunLog = Vec<(u32, Node, u64, usize)>;

/// A whole run, always taking the left card and the first pod, with an
/// unhittable ship, waves cut short and bosses that fall to one shot:
/// the log of each step, and the field at the end.
fn play_run(seed: u64) -> (RunLog, Field) {
    let mut field = Field::new(seed);
    field.ship.invulnerable = u32::MAX;
    let mut log = Vec::new();
    for i in 0..60_000u32 {
        let mut held = Held {
            left: i % 200 < 100,
            right: i % 200 >= 100,
            ..FIRE
        };
        match field.leg {
            Leg::Waves if field.clock > 600 => {
                field.clock = STAGE_STEPS;
                field.next_cue = usize::MAX;
                field.enemies.clear();
                field.pending.clear();
            }
            Leg::Boss => {
                if let Some(boss) = field.boss.as_mut() {
                    boss.hp = boss.hp.min(1);
                    let target = Some((boss.x, SHIP_START.1));
                    held = Held { target, ..FIRE };
                }
            }
            Leg::Salvage | Leg::Dock(_) => {
                let scrap = field.scrap;
                let pod = field
                    .pedestals
                    .iter()
                    .find(|p| p.stopped() && p.price <= scrap);
                let target = pod.map(|p| (p.x, p.y));
                held = Held { target, ..NOTHING };
            }
            Leg::Route(_) => {
                field.choose(0);
            }
            _ => {}
        }
        let event = field.step(held);
        log.push((field.stage, field.node, field.score, field.items.len()));
        if event == Event::GateOpen && field.zone() == FIRST_LIGHT {
            break;
        }
        if field.leg == Leg::Gate && field.zone() < FIRST_LIGHT {
            field.pick_boon(0);
            field.dive();
        }
    }
    (log, field)
}

#[test]
fn the_same_seed_plays_the_same_run_to_first_light_picking_left() {
    let (log, field) = play_run(9);
    assert_eq!(log, play_run(9).0);
    assert_eq!((field.stage, field.leg), (RUN_STAGES, Leg::Gate));
    assert_eq!(field.hits, 0);
    // It went the leftmost way: zone 2's leg B is its map's leftmost.
    let left = Map::new(9, 2).next(1, MIDDLE)[0].1;
    assert_eq!(
        log.iter().find(|l| l.0 == zone_stage(2, 2)).unwrap().1,
        left
    );
    assert!(!field.items.is_empty() || field.active.is_some());
}

#[test]
fn the_zone_boss_kind_is_seeded_and_leg_c_never_matches_it() {
    let mut kinds = Vec::new();
    for seed in 0..60 {
        for zone in 1..=3 {
            let map = Map::new(seed, zone);
            kinds.push(map.boss);
            let mut field = Field::new(seed);
            field.set_zone(zone);
            field.stage = zone_stage(zone, ZONE_LEGS - 1);
            let third = field.boss_kind();
            assert_ne!(third, map.boss, "seed {seed}");
            assert_ne!(third, boss_kind(seed, field.stage - 1), "seed {seed}");
            if boss_kind(seed, field.stage) != map.boss {
                assert_eq!(third, boss_kind(seed, field.stage), "kept");
            }
            field.start_boss();
            assert_eq!(field.boss.unwrap().kind, third);
        }
    }
    assert!(BossKind::ALL.iter().all(|k| kinds.contains(k)));
}

#[test]
fn every_zone_boss_kind_can_be_dodged() {
    for kind in BossKind::ALL {
        for seed in [1, 2] {
            // Zone 3's boss: base 6, the old final's.
            let mut field = Field::new(seed);
            field.set_zone(3);
            field.map.boss = kind;
            field.start_stage(zone_stage(3, ZONE_LEGS));
            field.start_boss();
            let boss = field.boss.as_mut().unwrap();
            assert_eq!(boss.kind, kind);
            assert_eq!(boss.max_hp, zone_boss_hp(3));
            boss.hp = u32::MAX;
            let (mut hits, mut most) = (0, 0);
            for _ in 0..(150 + 4 * ATTACK_STEPS) / REPLAN {
                hits += dodge(&mut field, REPLAN);
                most = most.max(field.bullets.len());
            }
            assert_eq!(hits, 0, "{kind:?} seed {seed}");
            assert!(most >= 8, "{kind:?} seed {seed} fired only {most}");
        }
    }
}

#[test]
fn a_nest_brings_more_elites() {
    use stages::{NEST_ELITE_MAX, NEST_ELITES_MAX, elite_chance, nest_elite_chance};
    for d in 1..=DANGER_MAX {
        let chance = nest_elite_chance(d);
        assert!(chance <= NEST_ELITE_MAX && chance >= elite_chance(d), "{d}");
    }
    assert_eq!(nest_elite_chance(DANGER_MAX), NEST_ELITE_MAX);
    let elites = |cues: &[Cue]| cues.iter().filter(|c| c.elite.is_some()).count();
    let at = |cues: &[Cue]| cues.iter().map(|c| (c.at, c.drop)).collect::<Vec<_>>();
    let (mut plain, mut nest) = (0, 0);
    for seed in 0..40 {
        let a = generate_for(4, &mut plan_rng(seed, 4), false);
        let b = generate_for(4, &mut plan_rng(seed, 4), true);
        assert_eq!(at(&a), at(&b), "the same blocks");
        assert!(elites(&a) <= stages::ELITES_MAX);
        assert!(elites(&b) <= NEST_ELITES_MAX && elites(&b) >= elites(&a));
        plain += elites(&a);
        nest += elites(&b);
    }
    assert!(nest > plain * 3 / 2, "{plain} {nest}");
    // A nest node plays its script this way, a difficulty up.
    let mut field = Field::new(3);
    field.node = Node::Nest;
    field.start_stage(6);
    assert_eq!(
        unlettered(&field.script),
        generate_at(difficulty(6) + 1, &mut plan_rng(3, 6), true)
    );
}

// Curses.

#[test]
fn curses_apply_and_stay_in_items() {
    for item in Item::CURSES {
        let info = item.info();
        assert_eq!(info.slot, Slot::Curse);
        assert_eq!(info.pools, [Pool::Derelict]);
        assert!(item.kept());
    }
    let plain = Stats::default();
    // GLASS REACTOR: double damage, no shield ever.
    let mut field = empty();
    field.ship.shield = true;
    field.take_item(Item::GlassReactor);
    assert_eq!(field.items, [Item::GlassReactor]);
    assert_eq!(field.stats.damage, plain.damage * 2);
    assert!(!field.ship.shield, "the shield goes at once");
    field.collect(Pickup::Shield, 0);
    field.take_item(Item::ShieldRefit);
    assert!(!field.ship.shield);
    // HOT CORE: a faster gun, faster bullets.
    let mut field = empty();
    field.take_item(Item::HotCore);
    assert_eq!(field.stats.cooldown, plain.cooldown - 2);
    field.shoot((120.0, 40.0), 0.0);
    let speed = bullet_speed(field.difficulty()) * items::HOT_BULLET_MUL;
    assert!((field.bullets[0].vy - speed).abs() < 1e-4);
    // BLACK MARKET: double scrap, two bombs at most, at once.
    let mut field = empty();
    field.bombs = MAX_BOMBS;
    field.take_item(Item::BlackMarket);
    assert_eq!(field.bombs, items::MARKET_BOMBS);
    field.collect(Pickup::Bomb, 0);
    field.take_item(Item::BombRefill);
    field.take_item(Item::SpareParts);
    assert_eq!(field.bombs, items::MARKET_BOMBS);
    field.collect(Pickup::Scrap, 0);
    assert_eq!(field.scrap, items::MARKET_SCRAP);
    assert!(field.stats.market);
    assert_eq!(
        field.items,
        [Item::BlackMarket, Item::SpareParts],
        "curses stay held"
    );
}

#[test]
fn hot_core_bullets_stay_under_the_contact_limit() {
    let stats = Stats::from_items(&Item::CURSES);
    assert_eq!(stats.bullet_mul, items::BULLET_MUL_MAX);
    let fastest = BULLET_SPEED_MAX * items::BULLET_MUL_MAX;
    assert!((fastest - 3.22).abs() < 1e-3, "{fastest}");
    let part = (items::DRAG_MAX * 2f32.sqrt() + fastest) / SUBSTEPS as f32;
    assert!(part < items::HIT_MIN + BULLET_R, "{part}");
    // In play, at the hardest.
    let mut field = empty();
    field.stage = RUN_STAGES;
    field.take_item(Item::HotCore);
    field.shoot((120.0, 40.0), 0.7);
    let b = field.bullets[0];
    assert!(b.vx.hypot(b.vy) <= fastest + 1e-4);
}

// The kill chain and quick kills.

/// Shoot down an old dart (no quick bonus) parked high up; the points.
fn kill_dart(field: &mut Field) -> u64 {
    let score = field.score;
    field.enemies.push(aged(parked(Kind::Dart, 60.0, 40.0)));
    let last = field.enemies.len() - 1;
    assert!(field.damage(last, u32::MAX, 0));
    field.score - score
}

#[test]
fn kills_within_the_gauge_build_a_chain_and_multiply() {
    let mut field = empty();
    field.take_sounds();
    for links in 1..CHAIN_TIERS[0] {
        assert_eq!(kill_dart(&mut field), Kind::Dart.points(), "link {links}");
        run(&mut field, NOTHING, CHAIN_STEPS / 2);
    }
    assert!(
        !field
            .take_sounds()
            .iter()
            .any(|s| matches!(s, Sound::ChainUp(_)))
    );
    // The eighth link reaches x2, and scores at it.
    assert_eq!(kill_dart(&mut field), 2 * Kind::Dart.points());
    assert_eq!(field.chain.links, CHAIN_TIERS[0]);
    assert_eq!(field.chain.gauge, CHAIN_STEPS);
    assert_eq!(count(&field.take_sounds(), Sound::ChainUp(2)), 1);
    for (links, mul) in [(CHAIN_TIERS[1], 3), (CHAIN_TIERS[2], 5)] {
        field.chain.links = links - 1;
        assert_eq!(kill_dart(&mut field), u64::from(mul) * Kind::Dart.points());
        assert!(field.take_sounds().contains(&Sound::ChainUp(mul)));
    }
    assert_eq!(field.chain.best, CHAIN_TIERS[2]);
}

/// A field in sector 1's waves with nothing coming in (the script held
/// back), the ship out of reach on the QUICK line (where the gauge
/// drains one a step), a chain of `links` with a full gauge.
fn chained(links: u32) -> Field {
    let mut field = Field::new(4);
    field.script.clear();
    field.ship.invulnerable = u32::MAX;
    field.ship.y = QUICK_LINE;
    field.chain.links = links;
    field.chain.best = links;
    field.chain.gauge = CHAIN_STEPS;
    field.take_sounds();
    field
}

/// Bring a dart on screen and away again: the sector has met its first
/// enemy.
fn engage(field: &mut Field) {
    field.enemies.push(aged(parked(Kind::Dart, 60.0, 40.0)));
    field.step(NOTHING);
    field.enemies.clear();
    field.chain.gauge = CHAIN_STEPS;
}

#[test]
fn the_gauge_waits_for_the_sectors_first_enemy() {
    let mut field = chained(5);
    // Nothing on screen yet: the gauge holds, however long.
    hold(&mut field, 5 * CHAIN_STEPS);
    assert_eq!((field.chain.links, field.chain.gauge), (5, CHAIN_STEPS));
    // One waiting above the field does not count.
    field.enemies.push(parked(Kind::Turret, 60.0, -30.0));
    hold(&mut field, 2 * CHAIN_STEPS);
    assert_eq!(field.chain.gauge, CHAIN_STEPS);
    // The first on screen starts the drain.
    field.enemies[0].y = 40.0;
    field.enemies[0].origin.1 = 40.0;
    hold(&mut field, 10);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 10);
    // The next sector waits again.
    field.enemies.clear();
    field.start_stage(2);
    field.script.clear();
    field.chain.gauge = CHAIN_STEPS;
    hold(&mut field, 2 * CHAIN_STEPS);
    assert_eq!(field.chain.gauge, CHAIN_STEPS);
}

#[test]
fn the_gauge_drains_in_a_lull_between_waves() {
    let mut field = chained(5);
    engage(&mut field);
    assert!(field.enemies.is_empty() && field.leg == Leg::Waves);
    let gauge = field.chain.gauge;
    hold(&mut field, 20);
    assert_eq!(field.chain.gauge, gauge - 20, "no enemy on screen");
    // A boss fight drains too, once the boss has come down.
    let mut field = boss_at_height(BossKind::Core, 1);
    field.ship.invulnerable = u32::MAX;
    field.ship.y = QUICK_LINE;
    field.chain.links = 5;
    field.chain.gauge = CHAIN_STEPS;
    run(&mut field, NOTHING, 20);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 20);
    field.boss.as_mut().unwrap().y = -20.0;
    field.chain.gauge = CHAIN_STEPS;
    field.step(NOTHING);
    assert_eq!(field.chain.gauge, CHAIN_STEPS, "not while it comes down");
}

#[test]
fn below_the_quick_line_the_gauge_drains_twice_as_fast() {
    let mut field = chained(5);
    engage(&mut field);
    field.ship.y = QUICK_LINE + 1.0;
    hold(&mut field, 10);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 10 * CHAIN_LOW_DRAIN);
    // The low window is under a typical wave gap (40 to 90 steps).
    let window = CHAIN_STEPS.div_ceil(CHAIN_LOW_DRAIN);
    assert!(window < 40, "{window}");
    // It still empties to exactly one tier's drop.
    field.chain.links = CHAIN_TIERS[1] + 2;
    field.chain.gauge = CHAIN_STEPS;
    hold(&mut field, window);
    assert_eq!(field.chain.links, CHAIN_TIERS[0]);
    assert_eq!(field.chain.gauge, CHAIN_DROP_GAUGE);
}

#[test]
fn above_the_quick_line_the_gauge_drains_as_before() {
    // On the line counts as above (the comparison is `>`).
    for y in [QUICK_LINE, PLAYER_TOP] {
        let mut field = chained(5);
        engage(&mut field);
        field.ship.y = y;
        hold(&mut field, 10);
        assert_eq!(field.chain.gauge, CHAIN_STEPS - 10, "y {y}");
    }
}

/// [`chained`] in CADET, in a lull: the sector has met its first enemy
/// and none is on screen.
fn cadet_chained(links: u32) -> Field {
    let mut field = chained(links);
    field.set_pace(Pace::Cadet);
    field.script.clear();
    engage(&mut field);
    field
}

#[test]
fn cadet_holds_the_chain_between_waves_up_high() {
    let (n, d) = CADET_LULL_DRAIN;
    assert_eq!((n, d), (1, 5), "five steps cost one gauge step");
    // On the QUICK line and above it, a lull costs `n` steps in `d`.
    for y in [QUICK_LINE, PLAYER_TOP] {
        let mut field = cadet_chained(5);
        field.ship.y = y;
        assert!(field.gauge_holding(), "y {y}");
        assert!(!field.gauge_burning(), "y {y}");
        hold(&mut field, d);
        assert_eq!(field.chain.gauge, CHAIN_STEPS - n, "y {y}");
        hold(&mut field, 9 * d);
        assert_eq!(field.chain.gauge, CHAIN_STEPS - 10 * n, "y {y}");
        assert!(field.gauge_holding(), "y {y}");
    }
    // Below it the gauge burns as at full pace.
    let mut field = cadet_chained(5);
    field.ship.y = QUICK_LINE + 1.0;
    assert!(!field.gauge_holding() && field.gauge_burning());
    hold(&mut field, 10);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 10 * CHAIN_LOW_DRAIN);
    // With an enemy on screen, one a step.
    let mut field = cadet_chained(5);
    field.enemies.push(aged(parked(Kind::Turret, 60.0, 40.0)));
    hold(&mut field, 10);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 10);
    assert!(!field.gauge_holding());
    // The same lull at full pace: one a step.
    let mut field = chained(5);
    engage(&mut field);
    assert!(!field.gauge_holding());
    hold(&mut field, 10);
    assert_eq!(field.chain.gauge, CHAIN_STEPS - 10);
    // No chain, nothing held; nor before the sector's first enemy.
    assert!(!cadet_chained(0).gauge_holding());
    let mut field = chained(5);
    field.set_pace(Pace::Cadet);
    assert!(!field.gauge_holding());
    // A held gauge still empties, and drops a tier as ever.
    let mut field = cadet_chained(CHAIN_TIERS[0] + 2);
    hold(&mut field, CHAIN_STEPS * d / n);
    assert_eq!(field.chain.links, 0);
}

#[test]
fn in_lull_holds_whenever_the_cadet_gauge_holds() {
    // CADET: every step the gauge holds is a lull, in whole runs.
    let mut held = 0;
    for seed in 1..=6 {
        let mut field = Field::new(seed);
        field.set_pace(Pace::Cadet);
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut way = (0, -1);
        for step in 0..6_000u32 {
            if step.is_multiple_of(30) {
                way = (rng.i8(-1..=1), -1);
            }
            field.lives = START_LIVES;
            field.step(Held {
                fire: true,
                ..keys(way)
            });
            if field.gauge_holding() {
                held += 1;
                assert!(field.in_lull(), "seed {seed} step {step}");
            }
        }
    }
    assert!(held > 0, "no held gauge to check");
    // At full pace too: in the waves, engaged, nothing on screen; the
    // ship's height and the chain do not matter.
    let mut field = chained(0);
    assert!(!field.in_lull(), "before the sector's first enemy");
    engage(&mut field);
    for y in [PLAYER_TOP, QUICK_LINE + 1.0] {
        field.ship.y = y;
        assert!(field.in_lull(), "y {y}");
    }
    field.enemies.push(aged(parked(Kind::Turret, 60.0, 40.0)));
    assert!(!field.in_lull(), "an enemy on screen");
    field.enemies.clear();
    for leg in [Leg::Boss, Leg::Salvage, Leg::Route(0)] {
        field.leg = leg;
        assert!(!field.in_lull(), "{leg:?}");
    }
}

#[test]
fn the_gauge_never_drains_in_the_warning_salvage_route_or_dock() {
    for leg in [
        Leg::Warning(WARNING_STEPS * 10),
        Leg::Salvage,
        Leg::Route(0),
        Leg::Clear(CLEAR_STEPS * 10),
        Leg::Dock(DOCK_STEPS),
        Leg::Gate,
    ] {
        let mut field = chained(5);
        engage(&mut field);
        field.leg = leg;
        // Even with an enemy on screen (a straggler).
        field.enemies.push(aged(parked(Kind::Turret, 60.0, 40.0)));
        run(&mut field, NOTHING, 2 * CHAIN_STEPS);
        assert_eq!(field.chain.links, 5, "{leg:?}");
        assert_eq!(field.chain.gauge, CHAIN_STEPS, "{leg:?}");
    }
}

#[test]
fn an_empty_gauge_drops_one_tier_and_refills_the_drop_gauge() {
    for (links, left, gauge) in [
        (CHAIN_TIERS[2] + 5, CHAIN_TIERS[1], CHAIN_DROP_GAUGE),
        (CHAIN_TIERS[1] + 5, CHAIN_TIERS[0], CHAIN_DROP_GAUGE),
        (CHAIN_TIERS[0] + 5, 0, 0),
        (CHAIN_TIERS[0] - 1, 0, 0),
    ] {
        let mut field = chained(links);
        engage(&mut field);
        field.chain.gauge = 2;
        hold(&mut field, 1);
        assert_eq!(field.chain.links, links, "not yet");
        hold(&mut field, 1);
        assert_eq!(
            (field.chain.links, field.chain.gauge),
            (left, gauge),
            "{links}"
        );
        assert_eq!(field.chain.best, links, "the best stays");
    }
    // x5 falls step by step, each drop a second chance.
    let mut field = chained(CHAIN_TIERS[2]);
    engage(&mut field);
    let mut muls = vec![field.chain.mul()];
    for _ in 0..CHAIN_STEPS + 2 * CHAIN_DROP_GAUGE {
        hold(&mut field, 1);
        if field.chain.mul() != *muls.last().unwrap() {
            muls.push(field.chain.mul());
        }
    }
    assert_eq!(muls, [5, 3, 2, 1]);
}

#[test]
fn a_shield_hit_or_a_bomb_drops_one_tier() {
    let mut field = empty();
    field.chain.links = CHAIN_TIERS[1] + 3;
    field.chain.gauge = CHAIN_STEPS;
    field.ship.shield = true;
    shoot_ship(&mut field);
    assert_eq!(field.lives, START_LIVES, "the shield took it");
    assert_eq!(
        (field.chain.links, field.chain.gauge),
        (CHAIN_TIERS[0], CHAIN_DROP_GAUGE)
    );
    // A bomb's kills score at the chain's multiplier, then it drops.
    let mut field = empty();
    field.chain.links = CHAIN_TIERS[1];
    field.enemies.push(aged(parked(Kind::Dart, 60.0, 40.0)));
    assert!(field.bomb());
    assert_eq!(field.score, 3 * Kind::Dart.points());
    assert_eq!(field.chain.links, CHAIN_TIERS[0]);
    // The active never touches it.
    let mut field = empty();
    field.chain.links = CHAIN_TIERS[1];
    field.take_item(Item::PulseWave);
    assert!(field.use_active());
    assert_eq!(field.chain.links, CHAIN_TIERS[1]);
}

#[test]
fn a_lost_ship_breaks_the_whole_chain() {
    let mut field = empty();
    field.chain.links = CHAIN_TIERS[2] + 10;
    field.chain.gauge = CHAIN_STEPS;
    field.take_sounds();
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert_eq!((field.chain.links, field.chain.gauge), (0, 0));
    let sounds = field.take_sounds();
    assert_eq!(count(&sounds, Sound::ChainBreak), 1);
    assert!(!sounds.iter().any(|s| matches!(s, Sound::ChainDrop(_))));
}

#[test]
fn a_tier_drop_sounds_chain_drop_once() {
    let mut field = chained(CHAIN_TIERS[1] + 3);
    engage(&mut field);
    field.take_sounds();
    field.chain.gauge = 1;
    hold(&mut field, 1);
    let sounds = field.take_sounds();
    assert_eq!(count(&sounds, Sound::ChainDrop(2)), 1);
    assert_eq!(count(&sounds, Sound::ChainBreak), 0);
    hold(&mut field, CHAIN_DROP_GAUGE - 1);
    assert!(field.take_sounds().is_empty());
    // x2 to nothing sounds the drop to x1; a few links with no
    // multiplier fade quietly.
    hold(&mut field, 1);
    assert_eq!(count(&field.take_sounds(), Sound::ChainDrop(1)), 1);
    let mut field = chained(3);
    engage(&mut field);
    field.chain.gauge = 1;
    field.take_sounds();
    hold(&mut field, 1);
    assert_eq!(field.chain.links, 0);
    assert!(field.take_sounds().is_empty());
}

#[test]
fn hitting_the_boss_keeps_the_gauge_full() {
    let mut field = boss_at_height(BossKind::Core, 1);
    field.ship.invulnerable = u32::MAX;
    field.chain.links = 3;
    field.chain.gauge = CHAIN_STEPS;
    let x = field.boss.unwrap().x;
    (field.ship.x, field.ship.y) = (x, QUICK_LINE);
    let mut lowest = CHAIN_STEPS;
    for _ in 0..3 * CHAIN_STEPS {
        let x = field.boss.unwrap().x;
        field.step(Held {
            target: Some((x, QUICK_LINE)),
            ..FIRE
        });
        lowest = lowest.min(field.chain.gauge);
    }
    assert_eq!(field.chain.links, 3, "still chained");
    assert!(lowest > CHAIN_STEPS / 2, "{lowest}");
    // Without hits it drains while the boss is in the fight.
    field.shots.clear();
    field.chain.gauge = CHAIN_STEPS;
    run(&mut field, NOTHING, CHAIN_STEPS);
    assert_eq!(field.chain.links, 0);
}

#[test]
fn the_top_tier_pays_five() {
    let chain = |links| Chain {
        links,
        ..Chain::default()
    };
    for (links, tier, mul) in [
        (0, 0, 1),
        (CHAIN_TIERS[0] - 1, 0, 1),
        (CHAIN_TIERS[0], 1, 2),
        (CHAIN_TIERS[1], 2, 3),
        (CHAIN_TIERS[2] - 1, 2, 3),
        (CHAIN_TIERS[2], 3, 5),
        (u32::MAX, 3, 5),
    ] {
        assert_eq!(
            (chain(links).tier(), chain(links).mul()),
            (tier, mul),
            "{links}"
        );
    }
    // A kill at the top tier scores five times, and sounds the tier.
    let mut field = empty();
    field.take_sounds();
    field.chain.links = CHAIN_TIERS[2] - 1;
    assert_eq!(kill_dart(&mut field), 5 * Kind::Dart.points());
    assert_eq!(count(&field.take_sounds(), Sound::ChainUp(5)), 1);
}

#[test]
fn a_drop_from_the_top_tier_lands_on_the_third_tiers_floor() {
    let mut field = chained(CHAIN_TIERS[2] + 7);
    engage(&mut field);
    field.chain.gauge = 1;
    field.take_sounds();
    hold(&mut field, 1);
    assert_eq!(field.chain.links, CHAIN_TIERS[1]);
    assert_eq!((field.chain.tier(), field.chain.mul()), (2, 3));
    assert_eq!(count(&field.take_sounds(), Sound::ChainDrop(3)), 1);
}

#[test]
fn boss_points_take_the_chain_multiplier() {
    let mut field = empty();
    field.chain.links = CHAIN_TIERS[1] - CHAIN_BOSS_LINKS;
    field.chain.gauge = CHAIN_STEPS;
    let score = field.score;
    kill_boss(&mut field);
    // The fall's links reach x3 first; the bonuses are not multiplied.
    let tally = field.tally.unwrap();
    assert_eq!(tally.boss, 3 * boss_points(0));
    assert_eq!(field.score - score, 3 * boss_points(0) + tally.bonus());
    assert_eq!(field.chain.links, CHAIN_TIERS[1]);
    let pop = field.pops.iter().find(|p| p.points > 0).unwrap();
    assert_eq!((pop.points, pop.mul), (3 * boss_points(0), 3));
}

#[test]
fn minion_kills_never_refill_the_gauge() {
    let mut field = empty();
    field.chain.links = 2;
    field.chain.gauge = 10;
    let mut minion = parked(Kind::Dart, 60.0, 40.0);
    minion.minion = true;
    field.enemies.push(minion);
    let score = field.score;
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.score - score, Kind::Dart.points(), "never quick");
    assert_eq!((field.chain.links, field.chain.gauge), (3, 10));
}

#[test]
fn a_kill_younger_than_quick_age_scores_triple() {
    let mut field = empty();
    field.ship.y = QUICK_LINE;
    let mut young = parked(Kind::Gunship, 60.0, 40.0);
    young.age = QUICK_AGE - 1;
    field.enemies.push(young);
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.score, 3 * Kind::Gunship.points());
    let pop = field.pops.last().unwrap();
    assert!(pop.quick && pop.points == field.score);
}

#[test]
fn a_kill_at_quick_age_scores_once() {
    let mut field = empty();
    field.ship.y = QUICK_LINE;
    let mut old = parked(Kind::Gunship, 60.0, 40.0);
    old.age = QUICK_AGE;
    field.enemies.push(old);
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.score, Kind::Gunship.points());
    assert!(!field.pops.last().unwrap().quick);
}

#[test]
fn a_kill_inside_the_safe_distance_has_no_bonus_unless_quick() {
    let mut field = empty();
    let ship = field.ship.pos();
    field
        .enemies
        .push(aged(parked(Kind::Dart, ship.0, ship.1 - 40.0)));
    run(&mut field, FIRE, 10);
    assert!(field.enemies.is_empty());
    assert_eq!(field.score, Kind::Dart.points());
}

#[test]
fn minions_are_never_quick() {
    let mut field = boss_at_height(BossKind::Carrier, 2);
    field.ship.y = QUICK_LINE;
    field.launch(&field.boss.unwrap());
    let index = field.enemies.iter().position(|e| e.minion).unwrap();
    assert!(field.enemies[index].age < QUICK_AGE);
    let score = field.score;
    assert!(field.damage(index, u32::MAX, 0));
    assert_eq!(field.score - score, Kind::Dart.points());
}

/// Shoot down enemy `index` at once; whether it was quick.
fn quick_kill(field: &mut Field, index: usize) -> bool {
    assert!(field.damage(index, u32::MAX, 0));
    field.pops.last().unwrap().quick
}

#[test]
fn a_quick_kill_needs_the_ship_above_the_quick_line() {
    for (y, quick) in [
        (PLAYER_TOP, true),
        (QUICK_LINE, true),
        (QUICK_LINE + 1.0, false),
        (SHIP_BOTTOM, false),
    ] {
        let mut field = empty();
        field.ship.y = y;
        field.enemies.push(parked(Kind::Gunship, 60.0, 40.0));
        assert_eq!(quick_kill(&mut field, 0), quick, "ship at {y}");
    }
    // Not while the next ship waits to come in.
    let mut field = empty();
    field.ship.y = QUICK_LINE;
    field.ship.respawn = 10;
    field.enemies.push(parked(Kind::Gunship, 60.0, 40.0));
    assert!(!quick_kill(&mut field, 0));
}

#[test]
fn followers_in_a_column_are_never_quick_the_leader_can_be() {
    for wave in [
        Wave::Column { x: 60.0, count: 4 },
        Wave::Sweep {
            left: true,
            y: 60.0,
            count: 4,
        },
        Wave::Hunters { x: 60.0, count: 3 },
        Wave::Layers {
            left: false,
            y: 40.0,
            count: 2,
        },
    ] {
        let mut field = empty();
        field.ship.y = QUICK_LINE;
        field.spawn(wave, None);
        assert_eq!(field.enemies.len(), 1, "{wave:?}: the leader comes first");
        assert!(!field.enemies[0].follower);
        assert!(
            !field.pending.is_empty() && field.pending.iter().all(|(_, e)| e.follower),
            "{wave:?}"
        );
        // The rest arrive and are shot down young: none is quick.
        let mut leader = field.enemies.remove(0);
        while !field.pending.is_empty() {
            field.step(NOTHING);
        }
        while !field.enemies.is_empty() {
            assert!(field.enemies[0].age < QUICK_AGE);
            assert!(!quick_kill(&mut field, 0), "{wave:?}");
        }
        leader.age = 0;
        field.enemies.push(leader);
        assert!(quick_kill(&mut field, 0), "{wave:?}: the leader can be");
    }
}

#[test]
fn every_dart_of_a_vee_can_be_quick() {
    let mut field = empty();
    field.ship.y = QUICK_LINE;
    field.spawn(Wave::Vee { x: 120.0, arm: 2 }, None);
    assert_eq!(field.enemies.len(), 5);
    assert!(field.pending.is_empty());
    while !field.enemies.is_empty() {
        assert!(quick_kill(&mut field, 0));
    }
    // A battery of turrets arrives together: each can be quick too.
    let guns = Guns::new(&[60.0, 180.0]);
    field.spawn(Wave::Turrets(guns), None);
    assert!(field.enemies.iter().all(|e| !e.follower));
}

// Gear.

#[test]
fn power_counts_spread_items_and_the_active_not_curses() {
    let mut field = empty();
    assert_eq!(field.power(), 0);
    field.ship.level = 2;
    assert_eq!(field.power(), 2);
    field.take_item(Item::FusionCell);
    field.take_item(Item::WingPods);
    assert_eq!(field.power(), 4);
    field.take_item(Item::GlassReactor);
    field.take_item(Item::ShieldRefit);
    assert_eq!(field.power(), 4, "curses and services do not count");
    field.take_item(Item::Lance);
    assert_eq!(field.power(), 5);
    field.take_item(Item::Decoy);
    assert_eq!(field.power(), 5, "one active at a time");
}

#[test]
fn gear_raises_the_live_danger_not_the_base() {
    let mut field = held_in_waves();
    // Sector 3 first: act two's opening fight (round ten) is behind.
    field.start_stage(3);
    field.start_stage(4);
    field.script.clear();
    let (base, d) = (field.base(), field.difficulty());
    assert_eq!(field.gear(), 0.0);
    // A full spread gun is free; two items more are one level.
    field.ship.level = MAX_LEVEL;
    assert_eq!(field.difficulty(), d);
    field.take_item(Item::FusionCell);
    assert_eq!(field.gear(), GEAR_STEP);
    field.take_item(Item::CoolantLoop);
    assert_eq!(field.gear(), 2.0 * GEAR_STEP);
    assert_eq!(field.difficulty(), d + 1);
    assert_eq!(field.base(), base, "the base keeps");
    // So does the script of a sector started with that gear.
    let script = |level: u32, items: &[Item]| {
        let mut field = Field::new(4);
        field.ship.level = level;
        for &item in items {
            field.take_item(item);
        }
        field.start_stage(4);
        field.script
    };
    let geared = [Item::FusionCell, Item::CoolantLoop, Item::HeavySlugs];
    assert_eq!(script(MAX_LEVEL, &geared), script(0, &[]));
}

#[test]
fn gear_adds_at_most_gear_max_and_never_passes_danger_max() {
    let mut field = held_in_waves();
    field.ship.level = MAX_LEVEL;
    for item in [
        Item::FusionCell,
        Item::CoolantLoop,
        Item::HeavySlugs,
        Item::NeedleRounds,
        Item::WingPods,
        Item::EscortDrone,
        Item::Afterburner,
        Item::ArcEmitter,
    ] {
        field.take_item(item);
    }
    field.take_item(Item::Lance);
    assert_eq!(field.power(), 10);
    assert_eq!(field.gear(), GEAR_MAX_BY_ZONE[0]);
    assert_eq!(
        field.difficulty(),
        field.base() + GEAR_MAX_BY_ZONE[0] as u32
    );
    field.stage = zone_stage(PLATEAU_ZONE, 3);
    field.sector_combat = SURGE_STEPS as u32;
    field.combat = 1_000_000;
    assert_eq!(field.base(), DANGER_MAX);
    assert_eq!(field.difficulty(), DANGER_MAX);
}

#[test]
fn a_lost_ship_lowers_the_gear_with_its_spread_level() {
    let mut field = held_in_waves();
    // Past lap 1's grace (round nine), where the gear bites from one
    // power.
    field.stage = GEAR_EARLY_UNTIL;
    field.ship.invulnerable = 0;
    field.ship.level = MAX_LEVEL;
    field.take_item(Item::FusionCell);
    field.take_item(Item::CoolantLoop);
    assert_eq!(field.gear(), 2.0 * GEAR_STEP);
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    assert_eq!(field.power(), 2);
    assert_eq!(field.gear(), GEAR_STEP);
}

#[test]
fn a_boss_of_a_strong_ship_has_more_hit_points_up_to_half_again() {
    let hp = |level: u32, items: &[Item]| {
        let mut field = Field::new(3);
        field.stage = 3;
        field.ship.level = level;
        for &item in items {
            field.take_item(item);
        }
        field.start_boss();
        field.boss.unwrap().max_hp
    };
    let plain = hp(0, &[]);
    let share = WARDEN_HP_SHARE;
    assert_eq!(
        plain,
        boss_hp(difficulty(3)) * share.0 / share.1,
        "a warden"
    );
    assert_eq!(hp(MAX_LEVEL, &[]), plain, "free");
    assert_eq!(hp(MAX_LEVEL, &[Item::FusionCell]), plain * 11 / 10);
    let many = [
        Item::FusionCell,
        Item::CoolantLoop,
        Item::HeavySlugs,
        Item::NeedleRounds,
        Item::WingPods,
        Item::EscortDrone,
        Item::Afterburner,
    ];
    assert_eq!(hp(MAX_LEVEL, &many), plain * 3 / 2);
    // The hardest warden so made still falls to the plain gun inside
    // its timeout: 10 hits a second, under its cap's rate.
    let worst = BOSS_HP_MAX * (GEAR_HP_DIV + GEAR_HP_OVER_MAX) / GEAR_HP_DIV;
    let worst = worst * share.0 / share.1;
    assert!(worst * 60 / 10 < WARDEN_TIMEOUT, "{worst} hits");
    assert!(10 * HP_UNIT * WARDEN_ARMOR_STEPS < worst * HP_UNIT * 60);
}

#[test]
fn taking_an_item_that_raises_the_danger_sounds_danger_up() {
    // After a boss, at the pods: the second item over the free power
    // takes the danger up a level.
    let mut field = salvage(3);
    // Past lap 1's grace (round nine), where the gear bites from one
    // power.
    field.stage = GEAR_EARLY_UNTIL;
    field.ship.level = MAX_LEVEL;
    field.take_item(Item::FusionCell);
    field.take_sounds();
    let d = field.difficulty();
    field.take_item(Item::CoolantLoop);
    assert_eq!(field.difficulty(), d + 1);
    assert_eq!(count(&field.take_sounds(), Sound::DangerUp), 1);
    // One that does not raise it is quiet.
    field.take_item(Item::GlassReactor);
    assert_eq!(count(&field.take_sounds(), Sound::DangerUp), 0);
}

// Lap twists.

/// A dart shot down at `(x, y)` on lap `lap`, the ship where it starts:
/// the revenge bullets that brings.
fn revenge_from(lap: u32, at: (f32, f32)) -> usize {
    let mut field = empty();
    field.set_zone(lap);
    field.enemies.push(parked(Kind::Dart, at.0, at.1));
    assert!(field.damage(0, u32::MAX, 0));
    field.bullets.iter().filter(|b| b.revenge).count()
}

#[test]
fn revenge_fire_starts_in_zone_three() {
    // With the MK II bosses.
    assert_eq!(REVENGE_ZONE, SECOND_FORM_ZONE);
    let far = (SHIP_START.0, 60.0);
    assert_eq!(revenge_from(1, far), 0);
    assert_eq!(revenge_from(REVENGE_ZONE - 1, far), 0);
    assert_eq!(revenge_from(REVENGE_ZONE, far), 1);
    assert_eq!(revenge_from(REVENGE_ZONE + 3, far), 1);
    // Aimed at the ship, at the danger's bullet speed.
    let mut field = empty();
    field.set_zone(REVENGE_ZONE);
    field
        .enemies
        .push(parked(Kind::Sweeper, SHIP_START.0, 60.0));
    field.damage(0, u32::MAX, 0);
    let bullet = field.bullets[0];
    assert!(bullet.vx.abs() < 0.01 && bullet.vy > 0.0);
    let speed = bullet.vx.hypot(bullet.vy);
    assert!((speed - bullet_speed(field.difficulty())).abs() < 0.01);
    // Never from ground guns, freighters or minions, nor in a bomb.
    for kind in [Kind::Turret, Kind::Freighter] {
        let mut field = empty();
        field.set_zone(REVENGE_ZONE);
        field.enemies.push(parked(kind, 60.0, 60.0));
        field.damage(0, u32::MAX, 0);
        assert!(field.bullets.is_empty(), "{kind:?}");
    }
    let mut field = boss_at_height(BossKind::Carrier, 2);
    field.set_zone(REVENGE_ZONE);
    field.launch(&field.boss.unwrap());
    let minion = field.enemies.iter().position(|e| e.minion).unwrap();
    field.damage(minion, u32::MAX, 0);
    assert!(field.bullets.iter().all(|b| !b.revenge));
    let mut field = empty();
    field.set_zone(REVENGE_ZONE);
    field.enemies.push(parked(Kind::Dart, 60.0, 60.0));
    assert!(field.bomb());
    assert!(field.bullets.is_empty());
}

/// The speed of the revenge bullet a dart at `at` fires on lap `lap`
/// at the top danger, if it fires.
fn revenge_speed(lap: u32, at: (f32, f32)) -> Option<f32> {
    let mut field = empty();
    field.lift = HEAT_LEVELS;
    field.stage = zone_stage(lap, 2);
    field.sector_combat = SURGE_STEPS as u32;
    field.combat = 1_000_000;
    assert_eq!(field.difficulty(), DANGER_MAX, "zone {lap}");
    field.enemies.push(parked(Kind::Dart, at.0, at.1));
    assert!(field.damage(0, u32::MAX, 0));
    let bullet = field.bullets.iter().find(|b| b.revenge)?;
    Some(bullet.vx.hypot(bullet.vy))
}

#[test]
fn revenge_bullets_speed_up_each_lap_from_lap_three() {
    let far = (SHIP_START.0, 40.0);
    let speed = |lap| revenge_speed(lap, far).expect("fired");
    assert!((speed(REVENGE_ZONE) - REVENGE_SPEED_MAX).abs() < 0.01);
    let mut before = speed(REVENGE_ZONE);
    for lap in REVENGE_ZONE + 1..=12 {
        let now = speed(lap);
        let steps = late_steps(lap, REVENGE_ZONE) as f32;
        let want = (REVENGE_SPEED_MAX + REVENGE_SPEEDUP * steps).min(REVENGE_SPEED_LATE_MAX);
        assert!((now - want).abs() < 0.01, "zone {lap}: {now}");
        assert!(now >= before, "zone {lap}");
        before = now;
    }
    assert!((speed(9) - REVENGE_SPEED_LATE_MAX).abs() < 0.01);
    const { assert!(REVENGE_SPEED_LATE_MAX > REVENGE_SPEED_MAX) };
}

#[test]
fn a_faster_revenge_bullet_still_leaves_time_to_react() {
    // A revenge bullet never arrives sooner than `REVENGE_WARN_STEPS`,
    // a reaction (`REACTION_STEPS`) plus the steps to sidestep its
    // width: closer kills fire nothing, on every lap.
    let sidestep = (SHIP_HIT + BULLET_R) / SHIP_SPEED;
    assert!(REVENGE_WARN_STEPS >= REACTION_STEPS + sidestep);
    for lap in REVENGE_ZONE..=8 {
        for gap in (40..=120).step_by(2) {
            let at = (SHIP_START.0, SHIP_START.1 - gap as f32);
            if let Some(speed) = revenge_speed(lap, at) {
                let steps = gap as f32 / speed;
                assert!(
                    steps >= REVENGE_WARN_STEPS - 0.01,
                    "lap {lap} gap {gap}: {steps} steps"
                );
            }
        }
        // Past the warning distance it does fire.
        let far = SAFE_FIRE_DISTANCE.max(revenge_distance(lap)) + 2.0;
        let at = (SHIP_START.0, SHIP_START.1 - far);
        assert!(revenge_speed(lap, at).is_some(), "lap {lap}");
    }
}

/// Every enemy lap 1 sector `stage` (a plain fight) of `seed` sends,
/// with its spite flag: the scripted waves spawned in turn.
fn lap_one_enemies(seed: u64, stage: u32) -> Vec<Enemy> {
    let mut field = Field::new(seed);
    field.node = Node::Normal;
    field.start_stage(stage);
    for cue in field.script.clone() {
        field.spawn_led(cue.wave, cue.drop, cue.elite);
    }
    let pending = field.pending.iter().map(|(_, e)| *e);
    field.enemies.iter().copied().chain(pending).collect()
}

#[test]
fn no_spite_enemy_before_sector_four() {
    for seed in 1..=50 {
        for stage in 1..=3 {
            let enemies = lap_one_enemies(seed, stage);
            assert!(
                enemies.iter().all(|e| !e.spite),
                "seed {seed} sector {stage}"
            );
        }
    }
    // Nor from lap 2 (every flier fires back there), nor on the ground,
    // a freighter or a minion.
    let mut field = Field::new(3);
    field.start_stage(zone_stage(REVENGE_ZONE, 2));
    for cue in field.script.clone() {
        field.spawn_led(cue.wave, cue.drop, cue.elite);
    }
    assert!(field.enemies.iter().all(|e| !e.spite));
    for stage in [4, 5, 6, 8] {
        for seed in 1..=50 {
            for enemy in lap_one_enemies(seed, stage) {
                if enemy.spite {
                    assert!(!enemy.kind.on_ground() && enemy.kind != Kind::Freighter);
                }
            }
        }
    }
}

#[test]
fn spite_enemies_follow_the_shares() {
    for stage in 1..=RUN_STAGES {
        let (mut spite, mut fliers) = (0, 0);
        for seed in 1..=200 {
            for enemy in lap_one_enemies(seed, stage) {
                let flier = !enemy.kind.on_ground() && enemy.kind != Kind::Freighter;
                fliers += usize::from(flier);
                spite += usize::from(enemy.spite);
            }
        }
        let share = spite as f32 / fliers.max(1) as f32;
        let want = SPITE_SHARES[stage as usize - 1];
        assert!(
            (share - want).abs() <= 0.05,
            "sector {stage}: {share} for {want}"
        );
    }
}

#[test]
fn a_spite_enemy_killed_point_blank_fires_nothing() {
    let mut field = empty();
    let (x, y) = field.ship.pos();
    let mut dart = parked(Kind::Dart, x, y - SAFE_FIRE_DISTANCE + 1.0);
    dart.spite = true;
    field.enemies.push(dart);
    assert!(field.damage(0, u32::MAX, 0));
    assert!(field.bullets.is_empty());
}

#[test]
fn a_spite_enemy_shot_from_afar_fires_one_aimed_bullet() {
    let mut field = empty();
    assert!(field.zone() < REVENGE_ZONE);
    let (x, _) = field.ship.pos();
    let mut dart = parked(Kind::Dart, x, 60.0);
    dart.spite = true;
    field.enemies.push(dart);
    // A plain dart beside it fires nothing on lap 1.
    field.enemies.push(parked(Kind::Dart, x + 40.0, 60.0));
    assert!(field.damage(1, u32::MAX, 0));
    assert!(field.bullets.is_empty());
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.bullets.len(), 1);
    let bullet = field.bullets[0];
    assert!(bullet.revenge);
    assert!(
        bullet.vx.abs() < 0.01 && bullet.vy > 0.0,
        "aimed down at the ship"
    );
    let speed = bullet.vx.hypot(bullet.vy);
    assert!(speed <= REVENGE_SPEED_MAX + 0.01);
}

#[test]
fn every_lap_one_sector_with_spite_can_be_dodged() {
    // Lap 1's final at the top danger (heat 3, the surge full), with
    // the most spite enemies of the lap: the firing oracle takes no hit.
    let most = SPITE_SHARES.iter().copied().fold(0.0, f32::max);
    assert!(SPITE_SHARES[RUN_STAGES as usize - 1] >= 0.4 && most <= 0.5);
    let mut spite_fired = 0;
    for seed in [1, 2, 3] {
        let mut field = Field::new(seed);
        field.lift = HEAT_LEVELS;
        // Sector 3 first: act two's opening fight (round ten) is behind.
        field.start_stage(3);
        field.start_stage(RUN_STAGES);
        field.sector_combat = SURGE_STEPS as u32;
        field.combat = 1_000_000;
        field.ship.level = MAX_LEVEL;
        field.take_item(Item::Lance);
        field.take_item(Item::FusionCell);
        assert_eq!(field.difficulty(), DANGER_MAX);
        let (mut hits, mut most) = (0, 0);
        while field.leg == Leg::Waves {
            let flying = field.bullets.iter().filter(|b| b.revenge).count();
            hits += dodge_firing(&mut field, 1);
            let now = field.bullets.iter().filter(|b| b.revenge).count();
            spite_fired += now.saturating_sub(flying);
            most = most.max(field.bullets.len());
        }
        assert_eq!(hits, 0, "seed {seed}");
        assert!(most <= BULLETS_READABLE, "seed {seed}: {most}");
    }
    assert!(spite_fired >= 5, "{spite_fired} spite bullets");
}

#[test]
fn no_revenge_within_the_safe_distance_or_past_revenge_max() {
    let ship = SHIP_START;
    let near = (ship.0, ship.1 - SAFE_FIRE_DISTANCE + 1.0);
    let edge = (ship.0, ship.1 - SAFE_FIRE_DISTANCE);
    assert_eq!(revenge_from(REVENGE_ZONE, near), 0);
    assert_eq!(revenge_from(REVENGE_ZONE, edge), 1);
    // A wiped line of ten sends at most six.
    let mut field = empty();
    field.set_zone(REVENGE_ZONE);
    for i in 0..10 {
        field
            .enemies
            .push(parked(Kind::Dart, 20.0 + 20.0 * i as f32, 40.0));
    }
    while !field.enemies.is_empty() {
        field.damage(0, u32::MAX, 0);
    }
    assert_eq!(field.bullets.len(), REVENGE_MAX);
    // Other bullets do not count against it.
    let mut field = empty();
    field.set_zone(REVENGE_ZONE);
    for _ in 0..REVENGE_MAX {
        field.bullets.push(bullet_at(10.0, 10.0));
    }
    field.enemies.push(parked(Kind::Dart, 120.0, 40.0));
    field.damage(0, u32::MAX, 0);
    assert_eq!(field.bullets.iter().filter(|b| b.revenge).count(), 1);
}

#[test]
fn the_tide_on_lap_three() {
    // Plain waves at the sector's base danger (no ramp): no promotion
    // before the tide, about `TIDE_ELITE_CHANCE` of them in it.
    let led = |lap: u32| {
        let (mut led, mut waves) = (0, 0);
        for seed in 0..200 {
            let mut field = Field::new(seed);
            field.heat = 0;
            field.start_stage(zone_stage(lap, 2));
            field.combat = 0;
            field.sector_combat = 0;
            assert_eq!(field.difficulty(), field.base());
            led += usize::from(field.promotion().is_some());
            waves += 1;
        }
        led as f32 / waves as f32
    };
    assert_eq!(TIDE_ZONE, 5);
    assert_eq!(led(TIDE_ZONE - 1), 0.0);
    let tide = led(TIDE_ZONE);
    assert!((0.3..=0.5).contains(&tide), "{tide}");
    // The tide's cap is higher.
    let mut field = Field::new(3);
    field.start_stage(zone_stage(TIDE_ZONE, 3));
    let plain = stages::elites_max(field.base());
    assert_eq!(field.elites_cap(), plain + TIDE_ELITES_EXTRA);
    field.start_stage(zone_stage(TIDE_ZONE - 1, 3));
    assert_eq!(field.elites_cap(), stages::elites_max(field.base()));
}

#[test]
fn the_tide_rises_each_lap_after_lap_three() {
    // Promotion's least chance, and the elites a sector may bring.
    assert_eq!(tide_elite_chance(TIDE_ZONE - 1), 0.0);
    assert_eq!(tide_elite_chance(TIDE_ZONE), TIDE_ELITE_CHANCE);
    let mut before = 0.0;
    for lap in TIDE_ZONE..=10 {
        let chance = tide_elite_chance(lap);
        let steps = late_steps(lap, TIDE_ZONE) as f32;
        let want = (TIDE_ELITE_CHANCE + TIDE_ELITE_STEP * steps).min(TIDE_ELITE_CHANCE_MAX);
        assert!((chance - want).abs() < 1e-6, "lap {lap}: {chance}");
        assert!(chance >= before && chance <= TIDE_ELITE_CHANCE_MAX);
        before = chance;
    }
    assert!(tide_elite_chance(TIDE_ZONE + LATE_STEP_ZONES) > TIDE_ELITE_CHANCE);
    let cap = |lap: u32| {
        let mut field = Field::new(3);
        field.start_stage(zone_stage(lap, 3));
        field.elites_cap() - stages::elites_max(field.base())
    };
    assert_eq!(cap(TIDE_ZONE), TIDE_ELITES_EXTRA);
    assert_eq!(cap(TIDE_ZONE + 1), TIDE_ELITES_EXTRA);
    assert_eq!(cap(TIDE_ZONE + 2), TIDE_ELITES_EXTRA + TIDE_ELITES_STEP);
    assert_eq!(cap(20), TIDE_ELITES_EXTRA_MAX);
    // In play: at base, about that share of plain waves is led.
    let led = |lap: u32| {
        let led: usize = (0..200)
            .map(|seed| {
                let mut field = Field::new(seed);
                field.start_stage(zone_stage(lap, 2));
                field.combat = 0;
                field.sector_combat = 0;
                usize::from(field.promotion().is_some())
            })
            .sum();
        led as f32 / 200.0
    };
    let late = led(TIDE_ZONE + 2);
    let want = tide_elite_chance(TIDE_ZONE + 2);
    assert!((late - want).abs() < 0.1, "{late} against {want}");
}

#[test]
fn every_vee_fits_the_field() {
    for lap in 1..=12 {
        for arm in 1..=4 {
            let mut field = empty();
            field.stage = zone_stage(lap, 2);
            field.lift = HEAT_LEVELS;
            field.spawn(Wave::Vee { x: 120.0, arm }, None);
            for dart in &field.enemies {
                let (w, _) = dart.kind.size();
                assert!(
                    dart.x - w / 2.0 >= 0.0 && dart.x + w / 2.0 <= WIDTH,
                    "lap {lap} arm {arm}: a dart at {}",
                    dart.x
                );
            }
        }
    }
}

#[test]
fn late_laps_bring_bigger_waves() {
    assert_eq!(late_extra(1), 0);
    assert_eq!(late_extra(LATE_EXTRA_ZONE - 1), 0);
    for lap in LATE_EXTRA_ZONE..=14 {
        let steps = late_steps(lap, LATE_EXTRA_ZONE);
        let want = (LATE_EXTRA_STEP * (steps + 1)).min(LATE_EXTRA_MAX);
        assert_eq!(late_extra(lap), want, "lap {lap}");
    }
    assert!(late_extra(LATE_EXTRA_ZONE) > 0);
    // A column, a vee and a sweep at the same danger, lap by lap.
    let size = |lap: u32, wave: Wave| {
        let mut field = empty();
        field.stage = zone_stage(lap.max(PLATEAU_ZONE), 2);
        field.lift = HEAT_LEVELS;
        assert_eq!(field.difficulty(), DANGER_MAX);
        field.spawn(wave, None);
        field.enemies.len() + field.pending.len()
    };
    for lap in [PLATEAU_ZONE, LATE_EXTRA_ZONE, LATE_EXTRA_ZONE + 1, 9] {
        let more = late_extra(lap) as usize;
        let column = Wave::Column { x: 100.0, count: 4 };
        let vee = Wave::Vee { x: 120.0, arm: 2 };
        let sweep = Wave::Sweep {
            left: true,
            y: 60.0,
            count: 4,
        };
        assert_eq!(size(lap, column), size(2, column) + more, "lap {lap}");
        let arm = (2 + EXTRA_MAX + more as u32).min(VEE_ARM_MAX) as usize;
        assert_eq!(size(lap, vee), 1 + 2 * arm, "lap {lap}");
        assert_eq!(size(lap, sweep), size(2, sweep) + more, "lap {lap}");
    }
}

#[test]
fn bosses_keep_their_full_clock_in_every_zone() {
    // Round fifteen drops the short fuse: the deep zones end runs by
    // their twists, not by a shorter boss clock.
    for zone in [1, 4, 9, 30] {
        let mut field = Field::new(1);
        field.set_zone(zone);
        assert_eq!(field.boss_timeout(), WARDEN_TIMEOUT, "zone {zone}");
    }
}

/// A field in zone `zone`, at least `TIDE_ZONE`, at leg `leg`, whose
/// base is `DANGER_MAX`, the surge full.
fn every_twist(seed: u64, zone: u32, leg: u32) -> Field {
    assert!(zone >= TIDE_ZONE);
    let mut field = Field::new(seed);
    field.start_stage(zone_stage(zone, leg));
    assert_eq!(field.base(), DANGER_MAX);
    field.sector_combat = SURGE_STEPS as u32;
    field
}

/// [`dodge_at_max`] with every twist on and the gun firing: the hits
/// in the waves and the boss's turns, and the most bullets at once.
fn dodge_twists(seed: u64, lap: u32, stage: u32) -> (u32, usize) {
    let mut field = every_twist(seed, lap, stage);
    let (mut hits, mut most) = (0, 0);
    while field.leg == Leg::Waves {
        hits += dodge_firing(&mut field, REPLAN);
        most = most.max(field.bullets.len());
    }
    field.start_boss();
    field.boss.as_mut().unwrap().hp = u32::MAX;
    for _ in 0..(150 + 4 * ATTACK_STEPS) / REPLAN {
        hits += dodge_firing(&mut field, REPLAN);
        most = most.max(field.bullets.len());
    }
    (hits, most)
}

#[test]
fn every_lap_twist_is_dodgeable_at_danger_max() {
    let mut revenge = 0;
    for (seed, lap) in [(1, 9), (2, 9), (1, 10), (2, 10)] {
        // Leg B is base 10 from zone 6; zone 9's waves bring revenge
        // fire at its fastest, the tide's elites and bigger waves.
        let (hits, most) = dodge_twists(seed, lap, 2);
        assert_eq!(hits, 0, "seed {seed} zone {lap}");
        assert!(most <= BULLETS_READABLE, "seed {seed} zone {lap}: {most}");
        // Revenge bullets did fly (counted as they appear).
        let mut field = every_twist(seed, lap, 2);
        let mut flying = 0;
        for _ in 0..900 {
            dodge_firing(&mut field, 1);
            let now = field.bullets.iter().filter(|b| b.revenge).count();
            revenge += now.saturating_sub(flying);
            flying = now;
        }
    }
    assert!(revenge >= 20, "{revenge}");
}

#[test]
fn late_laps_can_be_dodged_at_danger_max() {
    // Lap 3, and laps 6 to 8 with every late rule at its most (faster
    // revenge, the tide, bigger waves): the firing oracle takes no hit,
    // the field stays readable, and revenge flies.
    let mut revenge = 0;
    for lap in [PLATEAU_ZONE, 7, 9, 11] {
        for seed in [1, 2] {
            let (hits, most) = dodge_twists(seed, lap, 2);
            assert_eq!(hits, 0, "seed {seed} zone {lap}");
            assert!(most <= BULLETS_READABLE, "seed {seed} zone {lap}: {most}");
        }
        let mut field = every_twist(1, lap, 2);
        let mut flying = 0;
        for _ in 0..900 {
            dodge_firing(&mut field, 1);
            let now = field.bullets.iter().filter(|b| b.revenge).count();
            revenge += now.saturating_sub(flying);
            flying = now;
        }
    }
    assert!(revenge >= 10, "{revenge}");
}

// The danger.

#[test]
fn the_danger_table_rises_to_its_cap_and_holds() {
    type Column = (&'static str, fn(u32) -> f32, bool);
    let columns: [Column; 12] = [
        ("bullet speed", bullet_speed, true),
        ("fire gap", |d| fire_gap(d) as f32, false),
        ("enemy speed", enemy_speed, true),
        ("extra", |d| extra_enemies(d) as f32, true),
        ("elite chance", stages::elite_chance, true),
        ("elites", |d| stages::elites_max(d) as f32, true),
        ("budget", |d| stages::budget(d) as f32, true),
        ("boss hp", |d| boss_hp(d) as f32, true),
        ("fan count", |d| fan_count(d) as f32, true),
        ("fan gap", |d| fan_gap(d) as f32, false),
        ("stream gap", |d| stream_gap(d) as f32, false),
        ("ring", |d| ring_count(d) as f32, true),
    ];
    for d in 1..=DANGER_MAX {
        let mut changed = false;
        for (name, curve, rises) in columns {
            let (before, now) = (curve(d - 1), curve(d));
            let harder = if rises { now >= before } else { now <= before };
            assert!(harder, "{name} eases at {d}");
            changed |= now != before;
        }
        assert!(changed, "a plateau at {d}");
    }
    for far in [DANGER_MAX + 1, 50, 1000] {
        for (name, curve, _) in columns {
            assert_eq!(curve(far), curve(DANGER_MAX), "{name} at {far}");
        }
    }
    // Rows 0 to 6 are the curves of the first version.
    for d in 0..=6 {
        let old_speed = (1.6 + 0.2 * d as f32).min(2.8);
        assert!((bullet_speed(d) - old_speed).abs() < 1e-5, "{d}");
        assert_eq!(fire_gap(d), 100u32.saturating_sub(10 * d).max(50));
        assert!((enemy_speed(d) - (1.0 + 0.05 * d as f32).min(1.3)).abs() < 1e-5);
        assert_eq!(extra_enemies(d), (d / 2).min(2));
        assert_eq!(boss_hp(d), (80 + 20 * d).min(200) * HP_UNIT);
        assert_eq!(fan_count(d), (5 + 2 * (d / 3)).min(7));
        assert_eq!(fan_gap(d), 72u32.saturating_sub(4 * d).max(48));
        assert_eq!(stream_gap(d), 90u32.saturating_sub(6 * d).max(60));
        assert_eq!(ring_count(d), if d >= 4 { 18 } else { 16 });
        assert_eq!(stages::budget(d), 18 + 3 * d);
        let chance = if d < 1 {
            0.0
        } else {
            (0.1 + 0.05 * d as f32).min(0.35)
        };
        assert!((stages::elite_chance(d) - chance).abs() < 1e-5, "{d}");
        assert_eq!(stages::elites_max(d), 3);
    }
}

#[test]
fn danger_fair_limits() {
    // Bullets barely outrun the ship and leave a reaction's time from
    // the nearest gun; one gun's volleys stay far apart; darts stay
    // slower than half a shot.
    const { assert!(BULLET_SPEED_MAX <= SHIP_SPEED * 1.15) };
    const { assert!(SAFE_FIRE_DISTANCE / BULLET_SPEED_MAX >= REACTION_STEPS) };
    const { assert!(FIRE_GAP_FLOOR as f32 * BULLET_SPEED_MAX >= 96.0) };
    const { assert!(DART_SPEED * ENEMY_SPEED_MAX < SHOT_SPEED / 2.0) };
    // A dart at the cap still takes over twice a reaction to reach the
    // ship's zone.
    const { assert!(PLAYER_TOP / (DART_SPEED * ENEMY_SPEED_MAX) > 2.0 * REACTION_STEPS) };
    assert_eq!(FAN_MAX % 2, 1);
    // The hardest boss falls to the plain gun (ten volleys a second) in
    // under half the time a boss stays.
    let volleys = (BOSS_HP_MAX * HP_UNIT / Stats::default().damage) as f32;
    assert!(volleys * FIRE_COOLDOWN as f32 <= 1500.0, "{volleys}");
}

/// A field at base 0 held in its waves (no script, the clock held back),
/// with a ship that cannot be hit.
fn held_in_waves() -> Field {
    let mut field = Field::new(4);
    field.script.clear();
    field.ship.invulnerable = u32::MAX;
    field
}

/// Step `field` `steps` times, holding its stage clock back.
fn hold(field: &mut Field, steps: u32) {
    for _ in 0..steps {
        field.clock = 0;
        field.step(NOTHING);
    }
}

#[test]
fn danger_rises_with_combat_time() {
    // The ramp table: levels added at 0, 30, 60, 120 and 300 s of
    // combat (the sector as long as the run).
    for (seconds, want) in [(0, 0.0), (30, 0.8), (60, 1.5), (120, 1.75), (300, 2.07)] {
        let t = seconds * 60;
        assert!(
            (ramp(t, t) - want).abs() < 0.005,
            "{seconds} s: {}",
            ramp(t, t)
        );
    }
    assert!(ramp(u32::MAX, u32::MAX) <= RISE_MAX + SURGE_MAX);
    let mut field = held_in_waves();
    assert_eq!(field.difficulty(), 0);
    let mut last = 0;
    let mut seen = Vec::new();
    for step in 1..=300 * 60 {
        hold(&mut field, 1);
        let d = field.difficulty();
        assert!(d >= last && d <= DANGER_MAX, "step {step}");
        last = d;
        if [30, 60, 120, 300].map(|s| s * 60).contains(&step) {
            seen.push(d);
        }
    }
    assert_eq!(seen, [0, 1, 1, 2]);
    assert_eq!(field.combat, 300 * 60);
}

#[test]
fn danger_does_not_count_docks_route_or_respawn() {
    for leg in [
        Leg::Route(0),
        Leg::Dock(DOCK_STEPS),
        Leg::Salvage,
        Leg::Clear(CLEAR_STEPS),
        Leg::Gate,
    ] {
        let mut field = empty();
        field.leg = leg;
        field.step(NOTHING);
        assert_eq!((field.combat, field.sector_combat), (0, 0), "{leg:?}");
    }
    let mut field = empty();
    field.ship.respawn = RESPAWN_STEPS;
    field.step(NOTHING);
    assert_eq!(field.combat, 0, "waiting for the next ship");
    for leg in [Leg::Waves, Leg::Warning(10), Leg::Boss] {
        let mut field = empty();
        field.leg = leg;
        field.script.clear();
        field.step(NOTHING);
        assert_eq!(field.combat, 1, "{leg:?}");
    }
}

#[test]
fn danger_eases_after_a_ship_is_lost_but_never_below_the_base() {
    let mut field = held_in_waves();
    field.stage = 4;
    hold(&mut field, 3600);
    let base = field.base();
    assert_eq!((base, field.difficulty()), (2, 3));
    let combat = field.combat;
    field.ship.invulnerable = 0;
    shoot_ship(&mut field);
    assert_eq!(field.lives, START_LIVES - 1);
    assert_eq!(field.difficulty(), base, "eased");
    // A second loss never takes it under the base.
    field.ship.respawn = 0;
    field.ship.invulnerable = 0;
    shoot_ship(&mut field);
    assert_eq!(field.difficulty(), base);
    assert_eq!(field.combat, combat + 2, "the run's time runs on");
    field.ship.respawn = 0;
    field.ship.invulnerable = u32::MAX;
    hold(&mut field, EASE_STEPS);
    assert_eq!(field.difficulty(), 3, "back after the ease");
}

#[test]
fn each_sector_starts_a_base_higher_and_resets_the_surge() {
    let mut field = held_in_waves();
    hold(&mut field, 3000);
    assert_eq!(field.difficulty(), 1);
    let combat = field.combat;
    field.node = Node::Normal;
    field.start_stage(2);
    assert_eq!(field.sector_combat, 0);
    assert_eq!(field.combat, combat, "the run's ramp stays");
    let rise = ramp(combat, 0);
    assert!(rise < 1.0);
    assert_eq!((field.base(), field.difficulty()), (1, 1));
    field.node = Node::Hard;
    field.start_stage(3);
    assert_eq!(field.base(), 2);
    // The map reads the next leg's base.
    assert_eq!(field.base_for(4, Node::Boss), 2);
    assert_eq!(field.base_for(6, Node::Nest), 4);
    field.lift = 1;
    assert_eq!(field.base_for(zone_stage(2, 1), Node::Normal), 3);
    assert_eq!(field.base_for(zone_stage(5, 4), Node::Boss), DANGER_MAX);
}

#[test]
fn a_rise_past_the_sectors_highest_sounds_once() {
    let mut field = held_in_waves();
    field.take_sounds();
    hold(&mut field, 3000);
    assert_eq!(field.difficulty(), 1);
    assert_eq!(count(&field.take_sounds(), Sound::DangerUp), 1);
    // Back from an ease to a level reached before: quiet.
    field.ease = 2;
    hold(&mut field, 4);
    assert!(!field.take_sounds().contains(&Sound::DangerUp));
}

#[test]
fn a_raging_boss_fires_one_danger_level_harder() {
    // The core's fan: five bullets at level 2, seven at level 3.
    let fan = |hp_share: (u32, u32)| {
        let mut field = boss_at_height(BossKind::Core, 4);
        field.ship.invulnerable = u32::MAX;
        assert_eq!(field.difficulty(), 2);
        let boss = field.boss.as_mut().unwrap();
        boss.hp = boss.max_hp * hp_share.0 / hp_share.1;
        let mut most = 0;
        for _ in 0..60 {
            let before = field.bullets.len();
            field.step(NOTHING);
            most = most.max(field.bullets.len().saturating_sub(before));
        }
        most as u32
    };
    assert_eq!(fan((1, 2)), fan_count(2));
    assert_eq!(fan((1, 4)), fan_count(2 + RAGE_BONUS));
}

#[test]
fn a_boss_rages_under_a_third_of_its_hit_points() {
    let mut boss = Boss::new(3, BossKind::Core);
    boss.max_hp = 300;
    for (hp, raging) in [
        (300, false),
        (101, false),
        (100, false),
        (99, true),
        (1, true),
    ] {
        boss.hp = hp;
        assert_eq!(boss.raging(), raging, "{hp} of 300");
    }
}

#[test]
fn the_boss_clock_counts_down_to_its_escape() {
    let mut field = boss_after(Node::Normal, 2, 0);
    assert_eq!(field.boss_steps_left(), Some(WARDEN_TIMEOUT));
    field.boss.as_mut().unwrap().sway = WARDEN_TIMEOUT - 10;
    assert_eq!(field.boss_steps_left(), Some(10));
    field.boss.as_mut().unwrap().sway = WARDEN_TIMEOUT;
    assert_eq!(field.boss_steps_left(), Some(0));
    for _ in 0..3 {
        field.step(NOTHING);
    }
    assert!(field.boss.unwrap().leaving);
    assert_eq!(field.boss_steps_left(), Some(0));
    // No boss, or the zone boss before its last phase (it sheds): no
    // clock.
    field.boss = None;
    assert_eq!(field.boss_steps_left(), None);
    let field = boss_after(Node::Normal, ZONE_LEGS, 0);
    assert!(field.is_final());
    assert_eq!(field.boss_steps_left(), None);
}

#[test]
fn the_gear_ceiling_rises_from_lap_two() {
    // A ship at power 12 (greedy's median at lap 2 sector 3).
    let geared = |lap: u32| {
        let mut field = held_in_waves();
        field.start_stage(zone_stage(lap, 1));
        field.ship.level = MAX_LEVEL;
        for item in [
            Item::FusionCell,
            Item::CoolantLoop,
            Item::HeavySlugs,
            Item::NeedleRounds,
            Item::WingPods,
            Item::EscortDrone,
            Item::Afterburner,
            Item::ArcEmitter,
        ] {
            field.take_item(item);
        }
        field.take_item(Item::Lance);
        assert_eq!(field.power(), 10);
        field
    };
    let lap1 = geared(1);
    assert_eq!(lap1.gear(), GEAR_MAX_BY_ZONE[0]);
    assert_eq!(geared(2).gear(), GEAR_MAX_BY_ZONE[0]);
    let lap2 = geared(GEAR_LATE_ZONE);
    assert_eq!(lap2.gear(), GEAR_MAX_BY_ZONE[1]);
    assert!(lap2.gear() > lap1.gear());
    // Zone 4's leg A (base 6) with two zones of combat behind it (the
    // run's ramp at 1.1) reaches the top; zone 2's ceiling stops lower.
    let mut lap2 = geared(4);
    lap2.combat = 20_000;
    assert_eq!(lap2.base(), 6);
    assert_eq!(lap2.difficulty(), DANGER_MAX);
    let mut lap1 = geared(2);
    lap1.combat = 20_000;
    lap1.stage = zone_stage(2, 4);
    assert!(lap1.difficulty() < DANGER_MAX);
    assert_eq!(geared(9).gear(), GEAR_MAX_BY_ZONE[1]);
}

#[test]
fn a_strong_ship_meets_elites_at_the_cap() {
    // Base 10 with power 12: the danger is capped, but the gear over it
    // still brings elites (within the sector's cap and the chance cap).
    let mut promoted = 0;
    for id in 1..=1000 {
        // Zone 4's leg D two levels up (base 10, before the tide).
        let mut field = Field::new(11);
        field.lift = 2;
        field.start_stage(zone_stage(4, 4));
        field.script.clear();
        assert_eq!(field.base(), DANGER_MAX);
        field.ship.level = MAX_LEVEL;
        for item in [
            Item::FusionCell,
            Item::CoolantLoop,
            Item::HeavySlugs,
            Item::NeedleRounds,
            Item::WingPods,
            Item::EscortDrone,
            Item::Afterburner,
            Item::ArcEmitter,
        ] {
            field.take_item(item);
        }
        assert_eq!(field.difficulty(), DANGER_MAX);
        field.next_id = id;
        promoted += usize::from(field.promotion().is_some());
    }
    let share = promoted as f32 / 1000.0;
    assert!((0.15..=0.25).contains(&share), "{share}");
}

#[test]
fn time_promotes_plain_waves_to_elites_within_the_cap() {
    // At the base nothing is promoted.
    let mut field = Field::new(11);
    field.stage = 3;
    assert_eq!(field.promotion(), None);
    // Two levels over it, a fifth of the plain waves are, up to the cap.
    let mut promoted = 0;
    for id in 1..=1000 {
        let mut field = held_in_waves();
        field.stage = 3;
        field.combat = 1_000_000;
        field.sector_combat = SURGE_STEPS as u32;
        assert_eq!(field.difficulty() - field.base(), 2);
        field.next_id = id;
        promoted += usize::from(field.promotion().is_some());
        field.sector_elites = field.elites_cap();
        assert_eq!(field.promotion(), None, "capped");
    }
    assert!((150..250).contains(&promoted), "{promoted}");
    // The rolls draw from no generator: the run's script is the same.
    let plain = Field::new(5);
    let mut late = Field::new(5);
    late.combat = 1_000_000;
    late.start_stage(1);
    assert_eq!(late.script, plain.script);
}

// The sector tally and the boss timeout.

/// A boss at its height that has stayed `sway` steps, one hit from
/// falling, the ship under it and unhittable.
fn boss_after(node: Node, stage: u32, sway: u32) -> Field {
    let mut field = Field::new(7);
    field.stage = stage;
    field.node = node;
    field.leg = Leg::Boss;
    field.script.clear();
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    let boss = field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.sway = sway;
    field
}

/// Shoot the boss down with one shot; what it paid.
fn down(field: &mut Field) -> Tally {
    let boss = field.boss.as_mut().unwrap();
    boss.hp = 1;
    // A shot as wide as the field, so the sway cannot dodge it.
    let mut shot = Shot::fired(&Stats::default(), (WIDTH / 2.0, boss.y + 20.0), 0.0);
    shot.w = WIDTH;
    field.shots.push(shot);
    let score = field.score;
    while field.boss.is_some() {
        field.step(NOTHING);
    }
    let tally = field.tally.unwrap();
    assert_eq!(field.score - score, tally.boss + tally.bonus());
    tally
}

#[test]
fn a_boss_fall_pays_the_chain_held_times_its_multiplier() {
    // 29 links, and the fall adds the boss's 5: 34 at x3.
    let mut field = boss_after(Node::Normal, 2, 0);
    field.chain.links = 29;
    field.chain.gauge = CHAIN_STEPS;
    let tally = down(&mut field);
    assert_eq!(tally.chain, 29 + CHAIN_BOSS_LINKS);
    assert_eq!(tally.chain_mul, 3);
    assert_eq!(tally.chain_bonus, 34 * CHAIN_TALLY_POINTS * 3);
    assert!(tally.bonus() >= tally.chain_bonus);
    // The top tier pays five times its links.
    let mut field = boss_after(Node::Normal, 2, 0);
    field.chain.links = CHAIN_TIERS[2];
    field.chain.gauge = CHAIN_STEPS;
    let links = CHAIN_TIERS[2] + CHAIN_BOSS_LINKS;
    assert_eq!(
        down(&mut field).chain_bonus,
        u64::from(links) * CHAIN_TALLY_POINTS * 5
    );
    // No chain, no bonus; the final pays it too.
    let mut field = boss_after(Node::Normal, 2, 0);
    assert_eq!(
        down(&mut field).chain_bonus,
        u64::from(CHAIN_BOSS_LINKS) * CHAIN_TALLY_POINTS
    );
    let mut field = boss_after(Node::Boss, ZONE_LEGS, 0);
    field.chain.links = 10;
    field.chain.gauge = CHAIN_STEPS;
    assert_eq!(down(&mut field).chain_bonus, 15 * CHAIN_TALLY_POINTS * 2);
    // Deeper zones pay the depth multiplier on it.
    let mut field = boss_after(Node::Boss, RUN_STAGES, 0);
    field.chain.links = 10;
    field.chain.gauge = CHAIN_STEPS;
    assert_eq!(
        down(&mut field).chain_bonus,
        15 * CHAIN_TALLY_POINTS * 2 * u64::from(depth_quarters(2)) / 4
    );
}

#[test]
fn a_lost_ship_leaves_no_chain_bonus() {
    // The ship is lost with a long chain and a shot in flight; the shot
    // downs the boss while the next ship waits (round two's O1 case):
    // the chain is broken, the tally pays nothing for it.
    let mut field = boss_after(Node::Normal, 2, 0);
    field.chain.links = 30;
    field.chain.gauge = CHAIN_STEPS;
    field.ship.invulnerable = 0;
    field.boss.as_mut().unwrap().hp = 1;
    let mut shot = Shot::fired(&Stats::default(), (WIDTH / 2.0, BOSS_Y + 40.0), 0.0);
    shot.w = WIDTH;
    field.shots.push(shot);
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    while field.boss.is_some() {
        field.step(NOTHING);
    }
    let tally = field.tally.unwrap();
    assert!(
        !field.ship.in_play(),
        "the boss fell while the ship was out"
    );
    assert_eq!((tally.chain, tally.chain_bonus), (0, 0));
}

#[test]
fn cleared_is_true_only_on_the_step_the_boss_falls() {
    let mut field = boss_after(Node::Normal, 2, 0);
    field.boss.as_mut().unwrap().hp = 1;
    let mut shot = Shot::fired(&Stats::default(), (WIDTH / 2.0, BOSS_Y + 40.0), 0.0);
    shot.w = WIDTH;
    field.shots.push(shot);
    let mut falls = 0;
    for _ in 0..20 {
        let had = field.boss.is_some();
        field.step(NOTHING);
        let fell = had && field.boss.is_none();
        assert_eq!(field.cleared(), fell);
        falls += u32::from(fell);
    }
    assert_eq!(falls, 1);
    // A bomb's fall between steps counts for the next step.
    let mut field = boss_after(Node::Normal, 2, 0);
    field.boss.as_mut().unwrap().hp = 1;
    assert!(field.bomb());
    assert!(field.boss.is_none());
    assert_eq!(field.step(NOTHING), Event::StageClear);
    assert!(field.cleared());
    field.step(NOTHING);
    assert!(!field.cleared());
}

#[test]
fn no_miss_and_no_bomb_pay_once_per_sector() {
    let tally = down(&mut boss_after(Node::Normal, 3, 0));
    assert_eq!(
        (tally.sector, tally.no_miss, tally.no_bomb),
        (3, 3 * NO_MISS_POINTS, 3 * NO_BOMB_POINTS)
    );
    let mut field = boss_after(Node::Normal, 3, 0);
    field.bomb();
    run(&mut field, NOTHING, BOMB_STEPS);
    let tally = down(&mut field);
    assert_eq!((tally.no_miss, tally.no_bomb), (3 * NO_MISS_POINTS, 0));
    // The next sector counts afresh.
    field.leave_stage();
    field.node = Node::Normal;
    field.start_stage(5);
    assert_eq!((field.sector_losses, field.sector_bombs), (0, 0));
    // Zone 3's leg C counts as leg 11, at zone 3's depth.
    let mut field = boss_after(Node::Normal, 11, 0);
    assert_eq!(
        down(&mut field).no_bomb,
        11 * NO_BOMB_POINTS * u64::from(depth_quarters(3)) / 4
    );
}

#[test]
fn a_lost_ship_voids_no_miss_a_shield_hit_does_not() {
    let mut field = boss_after(Node::Normal, 2, 0);
    field.ship.invulnerable = 0;
    field.ship.shield = true;
    shoot_ship(&mut field);
    assert_eq!(field.lives, START_LIVES);
    field.ship.invulnerable = u32::MAX;
    assert_eq!(down(&mut field).no_miss, 2 * NO_MISS_POINTS);
    let mut field = boss_after(Node::Normal, 2, 0);
    field.ship.invulnerable = 0;
    shoot_ship(&mut field);
    run(&mut field, NOTHING, RESPAWN_STEPS);
    field.ship.invulnerable = u32::MAX;
    assert_eq!(down(&mut field).no_miss, 0);
}

#[test]
fn hard_and_nest_pay_double_for_no_miss() {
    for (node, mul) in [
        (Node::Normal, 1),
        (Node::Hard, NO_MISS_HARD_MUL),
        (Node::Nest, NO_MISS_HARD_MUL),
    ] {
        let tally = down(&mut boss_after(node, 3, 0));
        assert_eq!(
            tally.no_miss,
            3 * NO_MISS_POINTS * u64::from(mul),
            "{node:?}"
        );
        assert_eq!(tally.no_bomb, 3 * NO_BOMB_POINTS, "{node:?}");
    }
}

#[test]
fn a_boss_escapes_after_the_timeout_with_one_pod_and_no_points() {
    let mut field = boss_after(Node::Hard, 2, WARDEN_TIMEOUT - 1);
    field.take_sounds();
    field.step(NOTHING);
    assert!(!field.boss.unwrap().leaving, "one step to go");
    let score = field.score;
    let mut events = Vec::new();
    let mut fired = 0;
    for _ in 0..300 {
        let before = field.bullets.len();
        events.push(field.step(FIRE));
        fired += field.bullets.len().saturating_sub(before);
        if field.boss.is_none() {
            break;
        }
        let boss = field.boss.unwrap();
        assert!(boss.leaving && boss.entering(), "out of reach");
    }
    assert!(field.take_sounds().contains(&Sound::BossEscaped));
    assert_eq!(events.last(), Some(&Event::BossEscaped));
    assert_eq!(fired, 0, "it fires nothing on its way");
    assert_eq!(field.score, score, "no points");
    assert!(field.drops.is_empty(), "no scrap");
    // Untouched, it paid its share of nothing (round seventeen, 2.2).
    assert_eq!(field.tally.map(|t| (t.escaped, t.boss)), Some((Some(0), 0)));
    assert_eq!(field.leg, Leg::Salvage);
    assert_eq!(field.pedestals.len(), 1, "one pod, even on a hard node");
}

#[test]
fn the_final_overloads_instead_of_escaping() {
    let mut field = boss_after(Node::Boss, RUN_STAGES, FINAL_OVERLOAD - 1);
    assert!(!field.overloaded());
    field.chain.links = 5;
    field.chain.gauge = CHAIN_STEPS;
    run(&mut field, NOTHING, 2);
    assert!(field.overloaded());
    assert!(!field.boss.unwrap().leaving, "it never escapes");
    assert!(
        field.difficulty() < DANGER_MAX,
        "the live level is not raised"
    );
    // Its hits no longer feed the chain.
    let x = field.boss.unwrap().x;
    field.ship.x = x;
    let gauge = field.chain.gauge;
    run(&mut field, FIRE, 30);
    assert!(field.chain.gauge < gauge, "draining");
    // Its fans come at `DANGER_MAX`.
    let mut most = 0;
    field.boss.as_mut().unwrap().attack = Attack::Fan;
    for _ in 0..200 {
        let before = field.bullets.len();
        field.step(NOTHING);
        most = most.max(field.bullets.len().saturating_sub(before));
    }
    assert_eq!(most as u32, fan_count(DANGER_MAX));
    // A carrier final's minions are worth nothing.
    let mut field = boss_after(Node::Boss, RUN_STAGES, FINAL_OVERLOAD + 5);
    field.boss.as_mut().unwrap().kind = BossKind::Carrier;
    field.launch(&field.boss.unwrap());
    let score = field.score;
    let index = field.enemies.iter().position(|e| e.minion).unwrap();
    assert!(field.damage(index, u32::MAX, 0));
    assert_eq!(field.score, score);
}

// Unlocks.

#[test]
fn unlocking_everything_gives_todays_map() {
    for seed in 0..50 {
        assert_eq!(Map::with(seed, 1, Unlocks::ALL), Map::new(seed, 1));
    }
    let field = Field::with(3, Setup::default());
    assert_eq!(field.map, Map::new(3, 1));
    assert_eq!(field.script, Field::new(3).script);
}

#[test]
fn every_path_still_reaches_the_boss_with_docks_locked() {
    let setup = Setup {
        unlocks: Unlocks {
            shop: false,
            derelict: false,
        },
        heat: 0,
    };
    for seed in 0..10 {
        let map = Field::with(seed, setup).map;
        for (b, c) in map.paths() {
            let mut field = Field::with(seed, setup);
            for lane in [b, c] {
                field.leave_stage();
                field.leg = Leg::Route(ROUTE_WAIT);
                assert!(field.choose_lane(lane));
                field.leg = Leg::Clear(1);
                assert_eq!(field.step(NOTHING), Event::StageStart);
                assert!(!matches!(field.node, Node::Shop | Node::Derelict));
            }
            field.leave_stage();
            field.leg = Leg::Clear(1);
            field.step(NOTHING);
            assert_eq!((field.zone_leg(), field.node), (ZONE_LEGS, Node::Boss));
        }
    }
}

// Zones.

/// Dive from the gate of the field's zone to the next zone's leg A.
fn dive_on(field: &mut Field) {
    assert!(field.pick_boon(0));
    assert!(field.dive());
    let events = run(field, NOTHING, CLEAR_STEPS);
    assert_eq!(events.last(), Some(&Event::ZoneStart));
}

#[test]
fn zone_bases_climb_two_a_zone_and_plateau() {
    let bases: Vec<Vec<u32>> = (1..=7)
        .map(|zone| (1..=ZONE_LEGS).map(|leg| zone_danger(zone, leg)).collect())
        .collect();
    assert_eq!(
        bases,
        [
            [0, 1, 1, 2],
            [2, 3, 3, 4],
            [4, 5, 5, 6],
            [6, 7, 7, 8],
            [8, 9, 9, 10],
            [10, 10, 10, 10],
            [10, 10, 10, 10],
        ]
    );
    // Never falling from one leg to the next, at any heat.
    for heat in 0..=HEAT_LEVELS {
        let field = Field::with(
            6,
            Setup {
                unlocks: Unlocks::ALL,
                heat,
            },
        );
        for stage in 2..=zone_stage(12, 4) {
            let (a, b) = (
                field.base_for(stage - 1, Node::Normal),
                field.base_for(stage, Node::Normal),
            );
            assert!(b >= a, "heat {heat} leg {stage}");
        }
    }
    // Zone bosses: 150 hits, 60 more a zone, flat from the plateau.
    assert_eq!(zone_boss_hp(1), 150 * HP_UNIT);
    assert_eq!(zone_boss_hp(2), 210 * HP_UNIT);
    assert_eq!(zone_boss_hp(PLATEAU_ZONE), 450 * HP_UNIT);
    assert_eq!(zone_boss_hp(40), zone_boss_hp(PLATEAU_ZONE));
}

#[test]
fn a_dive_keeps_items_lives_and_score_and_brings_a_new_map() {
    let mut field = at_gate(Pace::Full, 1);
    field.take_item(Item::SeekerChip);
    field.scrap = 17;
    field.chain.links = 33;
    field.free_shields = 2;
    field.seen = Item::ALL.iter().fold(0, |set, i| set | i.bit());
    let kept = (
        field.score,
        field.lives,
        field.scrap,
        field.items.clone(),
        field.chain.links,
    );
    field.step(NOTHING);
    dive_on(&mut field);
    let now = (
        field.score,
        field.lives,
        field.scrap,
        field.items.clone(),
        field.chain.links,
    );
    assert_eq!(now, kept);
    assert_eq!(field.map, Map::new(5, 2));
    // Only this leg's own draws are seen again: the pools reset.
    let drawn = field
        .cargo
        .iter()
        .chain(field.boss_offer.iter().flat_map(|o| &o.1))
        .fold(0, |set, i| set | i.bit());
    assert_eq!(
        (field.free_shields, field.seen & !field.claimed),
        (0, drawn)
    );
    assert_eq!(field.run_sector(), ZONE_LEGS + 1);
}

#[test]
fn the_map_of_each_zone_is_seeded_and_keeps_the_docks_locked() {
    let locked = Setup {
        unlocks: Unlocks {
            shop: false,
            derelict: true,
        },
        heat: 0,
    };
    let mut field = Field::with(5, locked);
    for zone in 2..=6 {
        field.start_stage(zone_stage(zone, 1));
        assert_eq!(field.map, Map::with(5, zone, locked.unlocks));
        let all = field.map.nodes.iter().flatten().flatten();
        assert!(!all.clone().any(|&n| n == Node::Shop));
    }
}

#[test]
fn points_grow_a_quarter_each_zone() {
    assert_eq!(depth_quarters(1), 4);
    assert_eq!(depth_quarters(2), 5);
    assert_eq!(depth_quarters(9), 12);
    assert_eq!(
        [1, 2, 3, 4, 5].map(depth_label),
        ["X1", "X1.25", "X1.5", "X1.75", "X2"]
    );
    for zone in [1, 2, 5] {
        let mut field = empty();
        field.set_zone(zone);
        field.enemies.push(aged(parked(Kind::Dart, 100.0, 100.0)));
        field.chain = Chain::default();
        assert!(field.damage(0, u32::MAX, 0));
        let want = Kind::Dart.points() * u64::from(depth_quarters(zone)) / 4;
        assert_eq!(field.score, want, "zone {zone}");
        assert_eq!(field.pops.last().unwrap().points, want);
    }
}

#[test]
fn bank_ends_the_run_with_the_bonus_doubled_at_a_rung() {
    assert_eq!(bank_bonus(1, 2), 90_000);
    assert_eq!(bank_bonus(FIRST_LIGHT, 2), 360_000, "the design's example");
    assert_eq!(bank_bonus(3, 0), 90_000);
    assert_eq!(bank_bonus(4, 1), 480_000);
    for (zone, lives) in [(1, 3), (FIRST_LIGHT, 2), (3, 1)] {
        let mut field = at_gate(Pace::Full, zone);
        field.lives = lives;
        assert!(!field.bank(), "a boon first");
        assert!(
            field.pick_boon(
                field
                    .gate
                    .as_ref()
                    .unwrap()
                    .boons
                    .iter()
                    .position(|&b| b != Boon::Ship)
                    .unwrap()
            )
        );
        let score = field.score;
        field.take_sounds();
        assert!(field.bank());
        assert!(!field.bank() && !field.dive(), "once");
        let bonus = field.deep(bank_bonus(zone, lives));
        assert_eq!(field.banked, Some(bonus));
        assert_eq!(field.score - score, bonus);
        assert!(field.take_sounds().contains(&Sound::Bank));
        let events = run(&mut field, NOTHING, 2);
        assert!(events.contains(&Event::GameOver), "{events:?}");
        assert!(field.lives > 0);
        assert!(!field.cadet_clear(), "not CADET");
    }
    // A run that ends by a loss keeps its score, without a bonus.
    let mut field = empty();
    field.lives = 1;
    assert_eq!(shoot_ship(&mut field), Event::GameOver);
    assert_eq!(field.banked, None);
}

#[test]
fn rungs_are_every_second_gate_with_names() {
    assert_eq!(Rung::at(1), None);
    assert_eq!(Rung::at(2), Some(Rung::FirstLight));
    assert_eq!(Rung::at(4), Some(Rung::OuterDark));
    assert_eq!(Rung::at(6), Some(Rung::Seam));
    assert_eq!(Rung::at(8), Some(Rung::Storm(1)));
    assert_eq!(Rung::at(10).map(Rung::label), Some("STORM 2".to_string()));
    for gate in 1..40 {
        if let Some(rung) = Rung::at(gate) {
            assert_eq!(rung.gate(), gate);
            assert!(rung.label().len() <= 12);
        }
        let (at, rung) = Rung::next_from(gate);
        assert!(at >= gate && Rung::at(at) == Some(rung));
    }
    assert_eq!(Rung::FirstLight.name(), "FIRST LIGHT");
    assert_eq!(Rung::FirstLight.gate(), FIRST_LIGHT);
}

#[test]
fn the_boons_offer_three_and_a_ship_only_at_a_rung() {
    for seed in 0..200 {
        for gate in 1..=6 {
            for lives in [1, MAX_LIVES] {
                let boons = Boon::offer(seed, gate, lives);
                assert_eq!(boons.len(), zone::BOONS);
                let ship = boons.contains(&Boon::Ship);
                assert_eq!(ship, Rung::at(gate).is_some() && lives < MAX_LIVES);
                for (i, b) in boons.iter().enumerate() {
                    assert!(!boons[i + 1..].contains(b));
                    assert!(b.name().len() <= 12 && b.about().len() <= 20);
                }
                assert_eq!(boons, Boon::offer(seed, gate, lives));
            }
        }
    }
    // Each does what it says.
    let take = |boon: Boon| {
        let mut field = at_gate(Pace::Full, FIRST_LIGHT);
        field.lives = 1;
        field.bombs = 1;
        field.ship.shield = false;
        let gate = field.gate.as_mut().unwrap();
        gate.boons = vec![boon];
        assert!(field.pick_boon(0));
        field
    };
    assert!(take(Boon::ShieldRefit).ship.shield);
    assert_eq!(take(Boon::Bombs).bombs, 1 + zone::BOON_BOMBS);
    assert_eq!(take(Boon::Ship).lives, 2);
    let mut restocked = take(Boon::Restock);
    assert!(restocked.restock);
    restocked.next_node = Some(Node::Shop);
    restocked.start_stage(zone_stage(3, 2));
    assert_eq!(restocked.pedestals.len(), zone::RESTOCK_SHELVES + 1);
    assert!(!restocked.restock, "once");
}

#[test]
fn heat_starts_fractures_not_higher_bases() {
    // Round sixteen: heat is fractures (`heat_fractures`); it lifts no
    // base, so the waves planned are a plain run's.
    for heat in 0..=HEAT_LEVELS {
        let setup = Setup {
            unlocks: Unlocks::ALL,
            heat,
        };
        let field = Field::with(6, setup);
        assert_eq!((field.base(), field.difficulty()), (0, 0));
        assert_eq!(field.fractures.taken(), heat);
        for stage in 1..=RUN_STAGES {
            let plain = Field::new(6).base_for(stage, Node::Normal);
            assert_eq!(field.base_for(stage, Node::Normal), plain);
        }
    }
}

// Bots and balance probes.

mod bots;
mod probe_kit;
mod qa;
mod round10;
mod round13;
mod round14;
mod round15;
mod round16;
mod round16_rules;
mod round17;
mod round17_rules;
mod round8;
mod round9;

#[test]
fn greedy_bot_survives_the_first_sectors() {
    // A decent player (the greedy bot, lapses and all) loses at most
    // one ship in the first sector, whose first 30 s stay at danger 0.
    for seed in 1..=5 {
        let run = bots::bot_run_to(seed, bots::Bot::Greedy, 1);
        let lost = run.sector_losses.first().copied().unwrap_or(0);
        assert!(lost <= 1, "seed {seed} lost {lost}");
        assert_eq!(run.danger.first().map(|d| d.1), Some(0));
    }
}

#[test]
fn the_probe_bot_never_waits_on_an_unarmed_pod() {
    // Greedy seed 5 swaps its active in lap 1 sector 3's salvage: the
    // old one lies in a pod under the ship, unarmed until the ship moves
    // away. The bot goes for an armed pod and leaves the sector.
    let run = bots::bot_run_for(5, bots::Bot::Greedy, 3, 30_000);
    assert!(
        run.longest_salvage <= 3_000,
        "waited {} steps in a salvage",
        run.longest_salvage
    );
    assert!(run.sector > 3 || run.first_loss.is_some(), "{}", run.sector);
}

/// How a newcomer proxy's runs went: median steps to the first lost
/// ship and of the run, and the runs that ended in sector 1.
#[derive(Clone, Copy, Debug)]
struct Newcomer {
    first: u32,
    run: u32,
    in_sector_1: usize,
}

/// [`Newcomer`] over seeds 1 to 20 of `bot` at lapse `lapse` and
/// `pace`, each run stopped after `cap` steps.
fn newcomer(bot: bots::Bot, lapse: f32, pace: Pace, cap: u32) -> Newcomer {
    let runs: Vec<bots::RunStats> = std::thread::scope(|scope| {
        let handles: Vec<_> = (1..=20)
            .map(|seed| {
                scope.spawn(move || bots::bot_run_lapsing(seed, bot, lapse, u32::MAX, cap, pace))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut first: Vec<u32> = runs
        .iter()
        .map(|r| r.first_loss.unwrap_or(r.steps))
        .collect();
    let mut steps: Vec<u32> = runs.iter().map(|r| r.steps).collect();
    Newcomer {
        first: bots::median(&mut first),
        run: bots::median(&mut steps),
        in_sector_1: runs.iter().filter(|r| !r.won && r.sector <= 1).count(),
    }
}

#[test]
fn cadet_gives_a_newcomer_more_time() {
    // The random bot (R1 to R3 of round five, T10 and T11 of round
    // four). At full pace it loses its first ship at 855 steps (14 s),
    // its run at 3 202 (53 s; 3 271 before the wardens' own hulls,
    // 3 442 before round sixteen's wardens, 3 355
    // before round eight's guns), and 19
    // of 20 runs end in sector 1. In
    // CADET (half the waves, every ship shielded, half bosses) 3 941
    // (66 s), 8 339 (139 s) and 2.
    let random = |pace| newcomer(bots::Bot::Random, bots::LAPSE, pace, 20_000);
    let full = random(Pace::Full);
    assert_eq!((full.first, full.run), (855, 3_202), "full pace moved");
    let cadet = random(Pace::Cadet);
    assert!(cadet.first >= 30 * 60, "first loss {cadet:?}");
    assert!(cadet.run >= 120 * 60, "run {cadet:?}");
    assert!(cadet.in_sector_1 <= 5, "{cadet:?}");
}

#[test]
fn cadet_rescues_a_lapsing_pilot() {
    // R4, R5: the lapsing pilot (it misses what is coming on 60 % of
    // its replans) ends 6 of 20 runs in sector 1 at full pace, after
    // 80 s; in CADET none, after 376 s.
    let lapsing = |pace| newcomer(bots::Bot::Greedy, bots::LAPSING, pace, 40_000);
    let (full, cadet) = (lapsing(Pace::Full), lapsing(Pace::Cadet));
    assert!(cadet.in_sector_1 <= 2, "{cadet:?}");
    assert!(cadet.run >= 2 * full.run, "{full:?} -> {cadet:?}");
}

#[test]
fn cadet_teaches_the_chain() {
    // Round six's S1, S2, S4: with the gauge held in CADET's lulls up
    // high, the greedy bot keeps its chain about as NORMAL does (x2 share
    // 0.64 against NORMAL's 0.59; was 0.18) and reaches CHAIN 25 in 17
    // of 20 runs (was 2); the safe bot, hanging back below the QUICK
    // line, still burns its chain (0.14).
    let runs = |bot| -> Vec<bots::RunStats> {
        std::thread::scope(|scope| {
            let handles: Vec<_> = (1..=20)
                .map(|seed| {
                    scope.spawn(move || {
                        bots::bot_run_paced(seed, bot, u32::MAX, bots::RUN_CAP, Pace::Cadet)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        })
    };
    let x2 = |runs: &[bots::RunStats]| {
        let total = |f: fn(&bots::Kills) -> u64| runs.iter().map(|r| f(&r.lap1)).sum::<u64>();
        total(|k| k.points_x2) as f32 / total(|k| k.points).max(1) as f32
    };
    let greedy = runs(bots::Bot::Greedy);
    let share = x2(&greedy);
    assert!((0.50..=0.75).contains(&share), "greedy x2 share {share:.2}");
    let long = greedy.iter().filter(|r| r.lap1.best_chain >= 25).count();
    assert!(long >= 8, "CHAIN 25 in {long} of 20");
    let safe = x2(&runs(bots::Bot::Safe));
    assert!(safe <= 0.20, "safe x2 share {safe:.2}");
}

/// The balance metrics of `plans/claude/skyfire-round2.md` over seeds
/// 1 to 20 (or 1 to `SKYFIRE_PROBE_SEEDS`), at full pace (or in CADET
/// with `SKYFIRE_PROBE_PACE=cadet`), for the greedy, safe and random
/// bots and the lapsing pilot (the greedy bot at `bots::LAPSING`), the
/// greedy and safe ones steering by keys (or by drag targets that many
/// px away with `SKYFIRE_PROBE_DRAG=20`), the lapsing pilot at
/// `SKYFIRE_PROBE_LAPSE` (the ladder: 0.2 to 0.6), printed (CSV rows,
/// then a summary, each bot's newcomer row: first loss, run length,
/// runs ending in sector 1, lap 1 clears, and its clears by ships lost;
/// then risk per run: greedy against safe seed by seed, and the best
/// of 3 and of 10 runs); every run a new pilot's (the first ship and
/// the rookie shields) with `SKYFIRE_PROBE_LAUNCH_SHIELD=1`
/// ([`Field::launch_shield`]; lap 1 only, as round seven measured
/// rookies). Round eight adds the aiming bot, a row per bot of the gun
/// family held at each boss (FAN/RAY/HOUND), lap 1 boss times and runs
/// reaching sector 3, and `SKYFIRE_PROBE_FAMILY=fan|ray|hound` to hold
/// one family all run (`bots::probe_family`). Round nine adds a line
/// per lap 1 sector (1 to 4): runs reaching it, the median danger at
/// its start, boss and end, ships lost and hits a minute, and the share
/// of its combat at gun level 0 (round ten: all eight sectors), and
/// round ten a line for act two's first fight wherever the route puts
/// it: its sector, runs reaching and ending there, and its danger at
/// the start, boss and end. Slow, so run by hand:
/// `cargo test -p skyfire-core --release probe_metrics -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_metrics() {
    use bots::{Bot, RunStats, median};
    let count = std::env::var("SKYFIRE_PROBE_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20u64);
    let pace = match std::env::var("SKYFIRE_PROBE_PACE").as_deref() {
        Ok("cadet") => Pace::Cadet,
        _ => Pace::Full,
    };
    let steering = match std::env::var("SKYFIRE_PROBE_DRAG").map(|r| r.parse()) {
        Ok(Ok(reach)) => bots::Steering::Drag(reach),
        _ => bots::Steering::Keys,
    };
    let lapsing = std::env::var("SKYFIRE_PROBE_LAPSE")
        .ok()
        .and_then(|l| l.parse().ok())
        .unwrap_or(bots::LAPSING);
    let launch = std::env::var("SKYFIRE_PROBE_LAUNCH_SHIELD").is_ok_and(|v| v == "1");
    println!(
        "pace {pace:?}, steering {steering:?}, lapsing pilot's lapse {lapsing}, launch shield {launch}, family {:?}",
        bots::probe_family()
    );
    let bot_run = |seed, (_, bot, lapse): (&str, Bot, f32)| {
        let mut field = Field::new(seed);
        field.set_pace(pace);
        if launch {
            field.launch_shield();
        }
        let last = if launch { RUN_STAGES } else { u32::MAX };
        bots::bot_run_field(field, seed, bot, lapse, steering, last, bots::RUN_CAP)
    };
    let seeds: Vec<u64> = (1..=count).collect();
    let pilots = [
        ("Greedy", Bot::Greedy, bots::LAPSE),
        ("Safe", Bot::Safe, bots::LAPSE),
        ("Random", Bot::Random, bots::LAPSE),
        ("Lapsing", Bot::Greedy, lapsing),
        ("Aiming", Bot::Aiming, bots::LAPSE),
    ];
    let all: Vec<(&str, Vec<(u64, RunStats)>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = pilots
            .iter()
            .flat_map(|&pilot| seeds.iter().map(move |&seed| (pilot, seed)))
            .map(|(pilot, seed)| scope.spawn(move || (pilot.0, seed, bot_run(seed, pilot))))
            .collect();
        let done: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        pilots
            .iter()
            .map(|&(name, _, _)| {
                let runs = done
                    .iter()
                    .filter(|(b, _, _)| *b == name)
                    .map(|(_, seed, run)| (*seed, run.clone()))
                    .collect();
                (name, runs)
            })
            .collect()
    });
    println!(
        "bot,seed,steps,first_loss,sector,laps,won,win_score,score,kills,quick,kill_points,x2_points,x3_points,best_chain,drops,breaks,extra_lives,x4_points,lap2_step,lap3_step (kills to breaks and x4: lap 1)"
    );
    for (bot, runs) in &all {
        for (seed, r) in runs {
            println!(
                "{bot},{seed},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                r.steps,
                r.first_loss.unwrap_or(0),
                r.sector,
                r.laps,
                r.won,
                r.win_score.unwrap_or(0),
                r.score,
                r.lap1.kills,
                r.lap1.quick,
                r.lap1.points,
                r.lap1.points_x2,
                r.lap1.points_x3,
                r.lap1.best_chain,
                r.lap1.drops,
                r.lap1.breaks,
                r.extra_lives,
                r.lap1.points_x4,
                r.lap_starts.get(1).copied().unwrap_or(0),
                r.lap_starts.get(2).copied().unwrap_or(0)
            );
        }
    }
    let per_min = |hits: u32, steps: u32| hits as f32 / (steps.max(1) as f32 / 3600.0);
    let mut summary = Vec::new();
    for (bot, runs) in &all {
        let n = runs.len();
        let pick = |f: &dyn Fn(&RunStats) -> u32| {
            let mut v: Vec<u32> = runs.iter().map(|(_, r)| f(r)).collect();
            median(&mut v)
        };
        let wins = runs.iter().filter(|(_, r)| r.won).count();
        // Rates up to the lap 1 end (the win or the death), so they
        // compare with round one's probe; then over the whole run.
        let score_min: f32 = runs
            .iter()
            .map(|(_, r)| r.lap1_score as f32 / (r.lap1_steps as f32 / 3600.0))
            .sum::<f32>()
            / n as f32;
        let mut winners: Vec<u64> = runs.iter().filter_map(|(_, r)| r.win_score).collect();
        let winners_median = median(&mut winners);
        let shares = |part: &str, get: &dyn Fn(&RunStats) -> bots::Kills| {
            let total =
                |f: &dyn Fn(bots::Kills) -> u64| runs.iter().map(|(_, r)| f(get(r))).sum::<u64>();
            let kp = total(&|k| k.points).max(1) as f32;
            let mut best: Vec<u32> = runs.iter().map(|(_, r)| get(r).best_chain).collect();
            let chain = |links: u32| {
                runs.iter()
                    .filter(|(_, r)| get(r).best_chain >= links)
                    .count()
            };
            let mut drops: Vec<u32> = runs.iter().map(|(_, r)| get(r).drops).collect();
            let mut breaks: Vec<u32> = runs.iter().map(|(_, r)| get(r).breaks).collect();
            println!(
                "{bot} {part}: kills {}, quick share {:.3}, x2 share {:.2}, x3 share {:.2}, top tier share {:.2}, best chain {}, CHAIN 25 in {}/{n}, CHAIN 60 in {}/{n}, drops/run {}, breaks/run {}",
                total(&|k| u64::from(k.kills)),
                total(&|k| u64::from(k.quick)) as f32
                    / total(&|k| u64::from(k.kills)).max(1) as f32,
                total(&|k| k.points_x2) as f32 / kp,
                total(&|k| k.points_x3) as f32 / kp,
                total(&|k| k.points_x4) as f32 / kp,
                median(&mut best),
                chain(25),
                chain(60),
                median(&mut drops),
                median(&mut breaks),
            );
        };
        println!(
            "{bot}: wins {wins}/{n}, sector {}, laps {}, score {}, lap 1 score/min {score_min:.0}, winners' median {winners_median}, first loss {}, run steps {}, extra lives {}",
            pick(&|r| r.sector),
            pick(&|r| r.laps),
            median(&mut runs.iter().map(|(_, r)| r.score).collect::<Vec<_>>()),
            pick(&|r| r.first_loss.unwrap_or(r.steps)),
            pick(&|r| r.steps),
            pick(&|r| r.extra_lives),
        );
        // Round five's newcomer row (R1 to R6): seconds to the first lost
        // ship and of the run, runs that end in sector 1, lap 1 clears
        // and the median time to one.
        let seconds = |steps: u32| steps as f32 / 60.0;
        let in_sector_1 = runs.iter().filter(|(_, r)| !r.won && r.sector <= 1).count();
        let mut clears: Vec<u32> = runs
            .iter()
            .filter(|(_, r)| r.won)
            .map(|(_, r)| r.lap1_steps)
            .collect();
        println!(
            "{bot} newcomer: first loss {:.1} s, run {:.1} s, runs ending in sector 1 {in_sector_1}/{n}, lap 1 cleared {wins}/{n} (median {:.0} s)",
            seconds(pick(&|r| r.first_loss.unwrap_or(r.steps))),
            seconds(pick(&|r| r.steps)),
            seconds(median(&mut clears)),
        );
        // Round eight: the family at each boss, lap 1 boss times (median
        // and slowest tenth), runs reaching sector 3, lap 1 kills a
        // fight minute.
        let mut family = [0; 3];
        for (_, r) in runs {
            for (sum, n) in family.iter_mut().zip(r.boss_family) {
                *sum += n;
            }
        }
        let mut boss: Vec<u32> = runs
            .iter()
            .flat_map(|(_, r)| r.boss_steps.iter().copied())
            .collect();
        boss.sort_unstable();
        let slow = boss.get(boss.len() * 9 / 10).copied().unwrap_or(0);
        let reach_3 = runs.iter().filter(|(_, r)| r.won || r.sector >= 3).count();
        let kills: u32 = runs.iter().map(|(_, r)| r.lap1.kills).sum();
        let fight: u32 = runs
            .iter()
            .map(|(_, r)| {
                let lap1 = r.sector_hits.iter().take(RUN_STAGES as usize);
                lap1.map(|h| h.1).sum::<u32>()
            })
            .sum();
        println!(
            "{bot} round eight: family at boss FAN/RAY/HOUND {}/{}/{}, lap 1 boss {:.1} s ({:.1}), reach sector 3 {reach_3}/{n}, lap 1 kills/fight min {:.1}, median score {}",
            family[0],
            family[1],
            family[2],
            seconds(median(&mut boss.clone())),
            seconds(slow),
            per_min(kills, fight),
            median(&mut runs.iter().map(|(_, r)| r.score).collect::<Vec<_>>()),
        );
        // Round six's gate: lap 1 clears by the ships lost in lap 1.
        let mut by_lost = [0; 4];
        for (_, r) in runs.iter().filter(|(_, r)| r.won) {
            by_lost[(r.lap_ships[0].1 as usize).min(3)] += 1;
        }
        println!(
            "{bot} lap 1 clears by ships lost 0, 1, 2, 3+: {by_lost:?}; with no ship lost {}/{n}, at most 1 {}/{n}",
            by_lost[0],
            by_lost[0] + by_lost[1],
        );
        shares("lap 1", &|r| r.lap1);
        shares("whole run", &|r| r.all);
        summary.push((*bot, score_min, winners_median));
        // Where runs ended: a lap 1 sector, or "won".
        let mut ends = [0; RUN_STAGES as usize];
        for (_, r) in runs.iter().filter(|(_, r)| !r.won) {
            ends[(r.sector.clamp(1, RUN_STAGES) - 1) as usize] += 1;
        }
        println!("{bot} run ends by lap 1 sector {ends:?}, won {wins}");
        // Round nine: each lap 1 sector (round ten: all eight), the runs
        // reaching it (a fight there), its median danger at the start,
        // boss and end, ships lost and hits a minute, and the share of
        // its combat flown with the gun at level 0.
        let mut line = format!("{bot} lap 1 sectors:");
        for s in 1..=RUN_STAGES {
            let i = (s - 1) as usize;
            let (mut lost, mut steps, mut hits, mut low) = (0, 0, 0, 0);
            for (_, r) in runs {
                low += r.sector_lvl0.get(i).copied().unwrap_or(0);
                lost += r.sector_losses.get(i).copied().unwrap_or(0);
                if let Some(&(h, st)) = r.sector_hits.get(i) {
                    hits += h;
                    steps += st;
                }
            }
            let danger = |pick: fn(&(u32, u32, u32, u32)) -> u32| {
                let mut v: Vec<u32> = runs
                    .iter()
                    .filter_map(|(_, r)| r.danger.iter().find(|d| d.0 == s).map(pick))
                    .collect();
                (median(&mut v), v.len())
            };
            let (start, reached) = danger(|d| d.1);
            let (boss, _) = danger(|d| d.2);
            let (end, _) = danger(|d| d.3);
            line += &format!(
                " s{s}[reach {reached} danger {start}/{boss}/{end} lost/min {:.2} hits/min {:.2} lvl0 {:.2}]",
                per_min(lost, steps),
                per_min(hits, steps),
                low as f32 / steps.max(1) as f32
            );
        }
        println!("{line}");
        // Round ten: act two's first fight (the first lap 1 fight sector
        // at or past `PLATE_FROM`), wherever the route put it: runs
        // reaching it in sector 3 and in 4 or later, runs ending there,
        // and its median danger at the start, boss and end.
        let opening: Vec<_> = runs
            .iter()
            .filter_map(|(_, r)| {
                let first = r
                    .danger
                    .iter()
                    .find(|d| (PLATE_FROM..=RUN_STAGES).contains(&d.0));
                first.map(|&d| (r, d))
            })
            .collect();
        let in_3 = opening.iter().filter(|(_, d)| d.0 == PLATE_FROM).count();
        let ended = opening
            .iter()
            .filter(|(r, d)| !r.won && r.sector == d.0)
            .count();
        let at = |pick: fn(&(u32, u32, u32, u32)) -> u32| {
            median(&mut opening.iter().map(|(_, d)| pick(d)).collect::<Vec<_>>())
        };
        println!(
            "{bot} act two's first fight: reach {} (sector {PLATE_FROM} {in_3}, later {}), ends {ended} ({:.0} %), danger {}/{}/{}",
            opening.len(),
            opening.len() - in_3,
            100.0 * ended as f32 / opening.len().max(1) as f32,
            at(|d| d.1),
            at(|d| d.2),
            at(|d| d.3),
        );
        // Round eleven: ships lost a fight (lost over reach) in each lap
        // 1 fight sector, then in act two's first and second fights,
        // wherever the route put them; the runs reaching each in
        // brackets. A flat rate runs three ships out around the fourth
        // fight (the attrition clock).
        let lost_a_fight = |fights: Vec<(&RunStats, u32)>| {
            let lost: u32 = fights
                .iter()
                .map(|&(r, s)| r.sector_losses.get(s as usize - 1).copied().unwrap_or(0))
                .sum();
            (lost as f32 / fights.len().max(1) as f32, fights.len())
        };
        let mut line = format!("{bot} ships lost a fight, lap 1:");
        for s in 1..=RUN_STAGES {
            let fights = runs
                .iter()
                .filter(|(_, r)| r.danger.iter().any(|d| d.0 == s))
                .map(|(_, r)| (r, s))
                .collect();
            let (rate, reach) = lost_a_fight(fights);
            if reach > 0 {
                line += &format!(" s{s} {rate:.2} ({reach})");
            }
        }
        for (k, name) in ["opening", "second"].into_iter().enumerate() {
            let fights = runs
                .iter()
                .filter_map(|(_, r)| {
                    let mut act_two = r
                        .danger
                        .iter()
                        .filter(|d| (PLATE_FROM..=RUN_STAGES).contains(&d.0));
                    act_two.nth(k).map(|d| (r, d.0))
                })
                .collect();
            let (rate, reach) = lost_a_fight(fights);
            line += &format!(", act two's {name} {rate:.2} ({reach})");
        }
        println!("{line}");
        let lap3 = runs.iter().filter(|(_, r)| r.won && r.laps >= 3).count();
        println!("{bot} lap 1 winners alive at lap 3: {lap3} of {wins}");
        let mut line = format!("{bot} hits/min by lap 1 sector:");
        let hits_in = |range: std::ops::Range<usize>| {
            runs.iter()
                .flat_map(|(_, r)| {
                    r.sector_hits
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| range.contains(i))
                        .map(|(_, &h)| h)
                })
                .fold((0, 0), |(h, s), (a, b)| (h + a, s + b))
        };
        let lap = RUN_STAGES as usize;
        for sector in 0..lap {
            let (hits, steps) = hits_in(sector..sector + 1);
            line += &format!(" {}:{:.2}({steps})", sector + 1, per_min(hits, steps));
        }
        for (name, range) in [
            ("lap2", lap..2 * lap),
            ("lap3", 2 * lap..3 * lap),
            ("lap4+", 3 * lap..usize::MAX),
        ] {
            let (hits, steps) = hits_in(range);
            line += &format!(" {name}:{:.2}({steps})", per_min(hits, steps));
        }
        println!("{line}");
        let mut line = format!("{bot} hits/min by lap 2 sector:");
        for sector in lap..2 * lap {
            let (hits, steps) = hits_in(sector..sector + 1);
            line += &format!(" {}:{:.2}({steps})", sector - lap + 1, per_min(hits, steps));
        }
        println!("{line}");
        // T9: each lap 1 fight sector (4 to 8, the dock 7 aside) at
        // least 90 percent of the fight sector before, and 8 at least 3.
        let rate = |sector: usize| {
            let (hits, steps) = hits_in(sector - 1..sector);
            per_min(hits, steps)
        };
        let fights = [3, 4, 5, 6, 8];
        let mut line = format!("{bot} T9 check:");
        for pair in fights.windows(2) {
            let (a, b) = (rate(pair[0]), rate(pair[1]));
            let ok = b >= 0.9 * a;
            line += &format!(
                " {}/{}={:.2}{}",
                pair[1],
                pair[0],
                b / a.max(1e-6),
                if ok { "" } else { "!" }
            );
        }
        let ok = rate(8) >= rate(3);
        line += &format!(
            " 8/3={:.2}{}",
            rate(8) / rate(3).max(1e-6),
            if ok { "" } else { "!" }
        );
        println!("{line}");
        // Run lengths: at the cap, winners' (minutes), laps reached.
        let capped = runs
            .iter()
            .filter(|(_, r)| r.steps >= bots::RUN_CAP)
            .count();
        let mut lengths: Vec<u32> = runs
            .iter()
            .filter(|(_, r)| r.won)
            .map(|(_, r)| r.steps)
            .collect();
        lengths.sort_unstable();
        let minutes = |steps: u32| steps as f32 / bots::MINUTE;
        let (low, mid, high) = (
            lengths.first().copied().unwrap_or(0),
            median(&mut lengths.clone()),
            lengths.last().copied().unwrap_or(0),
        );
        let mut laps = [0; 8];
        for (_, r) in runs {
            laps[(r.laps as usize).clamp(1, laps.len()) - 1] += 1;
        }
        let lap_start = |lap: usize| {
            let mut v: Vec<u32> = runs
                .iter()
                .filter_map(|(_, r)| r.lap_starts.get(lap - 1).copied())
                .collect();
            let reached = v.len();
            (minutes(median(&mut v)), reached)
        };
        let ((lap2, at2), (lap3, at3)) = (lap_start(2), lap_start(3));
        println!(
            "{bot} runs at the cap {capped}/{n}; winners' run minutes min {:.1} median {:.1} max {:.1}; runs ending in lap 1..8 {laps:?}; lap 2 starts at {lap2:.1} min ({at2} runs), lap 3 at {lap3:.1} min ({at3} runs)",
            minutes(low),
            minutes(mid),
            minutes(high),
        );
        // Ships by lap, summed over the runs: earned, lost.
        let mut ships = [(0, 0); 6];
        for (_, r) in runs {
            for (lap, &(earned, lost)) in r.lap_ships.iter().enumerate() {
                let slot = &mut ships[lap.min(ships.len() - 1)];
                slot.0 += earned;
                slot.1 += lost;
            }
        }
        println!("{bot} ships earned/lost by lap 1..5, 6+: {ships:?}");
        // Laps 3 to 8: hits a minute; shields taken (drops, pods and
        // docks, sector starts) and hits they took, a run that reached
        // the lap.
        let mut line = format!("{bot} late laps, hits/min and shields drops+pods+starts/absorbed:");
        for late in 3..=8 {
            let (hits, steps) = hits_in((late - 1) * lap..late * lap);
            let mut sum = bots::Shields::default();
            for (_, r) in runs {
                if let Some(s) = r.lap_shields.get(late - 1) {
                    sum.drops += s.drops;
                    sum.pods += s.pods;
                    sum.starts += s.starts;
                    sum.absorbed += s.absorbed;
                }
            }
            line += &format!(
                " {late}:{:.2}({steps}) {}+{}+{}/{}",
                per_min(hits, steps),
                sum.drops,
                sum.pods,
                sum.starts,
                sum.absorbed
            );
        }
        let mut sum = bots::Shields::default();
        for (_, r) in runs {
            for s in r.lap_shields.iter().take(2) {
                sum.drops += s.drops;
                sum.pods += s.pods;
                sum.starts += s.starts;
                sum.absorbed += s.absorbed;
            }
        }
        line += &format!(
            "; laps 1-2 {}+{}+{}/{}",
            sum.drops, sum.pods, sum.starts, sum.absorbed
        );
        println!("{line}");
        let mut scores: Vec<u64> = runs
            .iter()
            .filter_map(|(_, r)| r.lap_scores.get(1).copied())
            .collect();
        let mut scores3: Vec<u64> = runs
            .iter()
            .filter_map(|(_, r)| r.lap_scores.get(2).copied())
            .collect();
        println!(
            "{bot} median score at lap 2 start {}, lap 3 start {}",
            median(&mut scores),
            median(&mut scores3)
        );
        // Lap 1's score by source, summed over the runs.
        let sum = |f: &dyn Fn(&RunStats) -> u64| runs.iter().map(|(_, r)| f(r)).sum::<u64>() as f32;
        let all = sum(&|r| r.lap1_score).max(1.0);
        let parts = [
            // (Kill points count each boss's blast too: take it out.)
            (
                "kills",
                sum(&|r| r.lap1.points) - sum(&|r| r.sources.bosses),
            ),
            ("bosses", sum(&|r| r.sources.bosses)),
            ("no-hit", sum(&|r| r.sources.no_hit)),
            ("no miss", sum(&|r| r.sources.no_miss)),
            ("no bomb", sum(&|r| r.sources.no_bomb)),
            ("chain", sum(&|r| r.sources.chain)),
            ("victory", sum(&|r| r.sources.victory)),
        ];
        let other = all - parts.iter().map(|p| p.1).sum::<f32>();
        let mut line = format!("{bot} lap 1 score by source:");
        for (name, part) in parts.iter().chain([("other", other)].iter()) {
            line += &format!(" {name} {:.3}", part / all);
        }
        println!("{line}");
        let mut line = format!("{bot} median power at sector start:");
        for sector in 0..lap + 4 {
            let mut v: Vec<u32> = runs
                .iter()
                .filter_map(|(_, r)| r.sector_power.get(sector).copied())
                .collect();
            if !v.is_empty() {
                line += &format!(" {}:{}({})", sector + 1, median(&mut v), v.len());
            }
        }
        println!("{line}");
        // The danger curve of the longest run, its first two laps.
        if *bot == "Greedy"
            && let Some((seed, run)) = runs.iter().max_by_key(|(_, r)| r.steps)
        {
            let laps = &run.danger[..run.danger.len().min(16)];
            println!("greedy danger (seed {seed}): sector, start, boss, end: {laps:?}");
        }
        // T13: the danger at each lap 2 sector's start, and lap 1 sector
        // 8's end, medians over the lap 1 winners.
        let mut line =
            format!("{bot} winners' danger at lap 1 sector 8 end, then lap 2 sector starts:");
        let mut ends: Vec<u32> = runs
            .iter()
            .filter(|(_, r)| r.won)
            .filter_map(|(_, r)| r.danger.iter().find(|d| d.0 == RUN_STAGES).map(|d| d.3))
            .collect();
        line += &format!(" {}", median(&mut ends));
        for sector in RUN_STAGES + 1..=2 * RUN_STAGES {
            let mut v: Vec<u32> = runs
                .iter()
                .filter(|(_, r)| r.won)
                .filter_map(|(_, r)| r.danger.iter().find(|d| d.0 == sector).map(|d| d.1))
                .collect();
            if !v.is_empty() {
                line += &format!(" {}:{}({})", sector - RUN_STAGES, median(&mut v), v.len());
            }
        }
        println!("{line}");
    }
    let (_, greedy_min, greedy_win) = summary[0];
    let (_, safe_min, safe_win) = summary[1];
    println!(
        "risk pays: score/min greedy/safe {:.2}, winners' median greedy/safe {:.2}",
        greedy_min / safe_min.max(1.0),
        greedy_win as f32 / safe_win.max(1) as f32
    );
    // Round six: risk per run, same seed against same seed, and as the
    // player keeps it (the best of a few runs).
    let runs_of = |name: &str| {
        all.iter()
            .find(|(bot, _)| *bot == name)
            .map(|(_, runs)| runs.iter().map(|(_, r)| r.score).collect::<Vec<u64>>())
            .unwrap_or_default()
    };
    let (greedy, safe) = (runs_of("Greedy"), runs_of("Safe"));
    let paired = greedy.iter().zip(&safe).filter(|(g, s)| g > s).count();
    let geomean = |scores: &[u64]| {
        let logs: f64 = scores.iter().map(|&s| (s.max(1) as f64).ln()).sum();
        (logs / scores.len().max(1) as f64).exp()
    };
    let (g, s) = (geomean(&greedy), geomean(&safe));
    println!(
        "risk per run: greedy higher on {paired} of {} seeds; geometric means greedy {g:.0}, safe {s:.0} ({:.2})",
        greedy.len(),
        g / s.max(1.0)
    );
    for block in [3, 10] {
        let best = |scores: &[u64]| -> Vec<u64> {
            scores
                .chunks(block)
                .map(|c| c.iter().copied().max().unwrap_or(0))
                .collect()
        };
        let (gb, sb) = (best(&greedy), best(&safe));
        let wins = gb.iter().zip(&sb).filter(|(g, s)| g > s).count();
        println!(
            "best of {block}: greedy higher in {wins} of {} blocks",
            gb.len()
        );
    }
    let over = |scores: &[u64], at: u64| scores.iter().filter(|&&s| s >= at).count();
    let under = |scores: &[u64], at: u64| scores.iter().filter(|&&s| s < at).count();
    println!(
        "runs over a million greedy {}, safe {}; under 50 000 greedy {}, safe {}",
        over(&greedy, 1_000_000),
        over(&safe, 1_000_000),
        under(&greedy, 50_000),
        under(&safe, 50_000)
    );
}

/// Careers (`plans/claude/skyfire-round7.md`, section 7; round twelve's
/// newcomer measure, `skyfire-round12.md`, section 2.2): 30 pilots (or
/// `SKYFIRE_PROBE_SEEDS`) at lapse 0.6 and 0.4 (or `SKYFIRE_PROBE_LAPSE`),
/// each playing 8 lap 1 runs on fresh seeds, printed. With
/// `SKYFIRE_PROBE_LAPSE_TO` the lapse falls evenly over the 8 runs to
/// it (a learning pilot: 0.6 to 0.3). CADET (seeds `2000 + 37c + i`):
/// the run whose clear would first say `NOW TRY NORMAL` under each gate
/// (no ship lost; at most 1 lost; at most 2 lost, the game's gate from
/// round nine). NORMAL (seeds `1000 + 37c + i`): full lap 1 runs, each
/// a rookie run ([`Field::launch_shield`]) until the pilot graduates,
/// once a run reaches sector `SKYFIRE_PROBE_GRADUATE` (the game's rule:
/// sector [`ROOKIE_GRADUATE`]; 9 is the first clear). Per run:
/// pilots still rookie, runs ending in each sector, clears, runs that
/// earned a ship and the median score; then all runs' ends. Run by hand:
/// `cargo test -p skyfire-core --release probe_careers -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_careers() {
    use bots::{Bot, RunStats, median};
    const RUNS: u32 = 8;
    /// A run's end: its sector, or `CLEAR` for a lap 1 clear.
    const CLEAR: usize = RUN_STAGES as usize + 1;
    let env = |name: &str| std::env::var(name).ok();
    let pilots: u64 = env("SKYFIRE_PROBE_SEEDS")
        .and_then(|n| n.parse().ok())
        .unwrap_or(30);
    let graduate: usize = env("SKYFIRE_PROBE_GRADUATE")
        .and_then(|s| s.parse().ok())
        .unwrap_or(ROOKIE_GRADUATE as usize);
    let lapses = match env("SKYFIRE_PROBE_LAPSE").map(|l| l.parse()) {
        Some(Ok(lapse)) => vec![lapse],
        _ => vec![0.6, 0.4],
    };
    let lapse_to: Option<f32> = env("SKYFIRE_PROBE_LAPSE_TO").and_then(|l| l.parse().ok());
    // Run `i`'s lapse (0 first), falling evenly from `from`.
    let lapse_at = |from: f32, i: u32| {
        let to = lapse_to.unwrap_or(from);
        from + (to - from) * i as f32 / (RUNS - 1) as f32
    };
    let play = |seed: u64, pace: Pace, lapse: f32, rookie: bool| -> RunStats {
        let mut field = Field::new(seed);
        field.set_pace(pace);
        if rookie {
            field.launch_shield();
        }
        let keys = bots::Steering::Keys;
        bots::bot_run_field(
            field,
            seed,
            Bot::Greedy,
            lapse,
            keys,
            RUN_STAGES,
            bots::RUN_CAP,
        )
    };
    let end = |r: &RunStats| {
        if r.won {
            CLEAR
        } else {
            (r.sector as usize).min(CLEAR - 1)
        }
    };
    // The run (1 first) at which `done` first holds, or `RUNS + 1`.
    let first = |runs: &[bool]| {
        runs.iter()
            .position(|&d| d)
            .map_or(RUNS + 1, |i| i as u32 + 1)
    };
    let within = |at: &[u32]| at.iter().filter(|&&r| r <= RUNS).count();
    for from in lapses {
        let to = lapse_at(from, RUNS - 1);
        // Each pilot's runs in order, with whether each was a rookie run.
        let careers = |pace: Pace, base: u64| -> Vec<Vec<(RunStats, bool)>> {
            std::thread::scope(|scope| {
                let handles: Vec<_> = (0..pilots)
                    .map(|c| {
                        scope.spawn(move || {
                            let mut furthest = 0;
                            (0..RUNS)
                                .map(|i| {
                                    let rookie = pace == Pace::Full && furthest < graduate;
                                    let seed = base + 37 * c + u64::from(i);
                                    let r = play(seed, pace, lapse_at(from, i), rookie);
                                    furthest = furthest.max(end(&r));
                                    (r, rookie)
                                })
                                .collect()
                        })
                    })
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap()).collect()
            })
        };
        // CADET: every run plays the same whatever the gate says.
        let cadet = careers(Pace::Cadet, 2000);
        for (gate, most) in [
            ("no ship lost", 0),
            ("at most 1 lost", 1),
            ("at most 2 lost", 2),
        ] {
            let mut at: Vec<u32> = cadet
                .iter()
                .map(|runs| {
                    let passed: Vec<bool> = runs
                        .iter()
                        .map(|(r, _)| r.won && r.lap_ships[0].1 <= most)
                        .collect();
                    first(&passed)
                })
                .collect();
            println!(
                "lapse {from} -> {to} CADET gate {gate}: graduates within {RUNS} runs {}/{pilots}, median runs {}",
                within(&at),
                median(&mut at)
            );
        }
        // NORMAL: rookie runs until one reaches `graduate`.
        let normal = careers(Pace::Full, 1000);
        println!("lapse {from} -> {to} NORMAL, rookie until a run reaches sector {graduate}:");
        let mut all = [0u32; CLEAR + 1];
        for i in 0..RUNS as usize {
            let mut ends = [0u32; CLEAR + 1];
            let (mut rookies, mut earned) = (0, 0);
            let mut scores = Vec::new();
            for (r, rookie) in normal.iter().map(|runs| &runs[i]) {
                ends[end(r)] += 1;
                rookies += u32::from(*rookie);
                earned += u32::from(r.first_ship.is_some());
                scores.push(r.lap1_score);
            }
            for (a, e) in all.iter_mut().zip(ends) {
                *a += e;
            }
            println!(
                "  run {}: still rookie {rookies}/{pilots}, ends s1..s8 {:?}, clears {}, earned a ship {earned}, median score {}",
                i + 1,
                &ends[1..CLEAR],
                ends[CLEAR],
                median(&mut scores)
            );
        }
        let failed: u32 = all[1..CLEAR].iter().sum();
        let reach4: u32 = all[4..].iter().sum();
        println!(
            "  all runs: ends s1..s8 {:?}, clears {}; failed {failed}, in s1 and s2 {}; s4 ends / reach {} / {reach4}",
            &all[1..CLEAR],
            all[CLEAR],
            all[1] + all[2],
            all[4]
        );
    }
}

// Round four: the shown danger counts the late laps.

/// How hard lap `lap`'s late rules are, each as a number that grows
/// with danger: revenge fire on, its top speed, the tide's elite chance,
/// the tide's extra elites, the bigger waves, the scarcity of free
/// shields, and the boss's fuse (as steps taken off it).
fn late_rules(lap: u32) -> Vec<f32> {
    let mut field = Field::new(1);
    field.start_stage(zone_stage(lap, 2));
    let elites = field.elites_cap() - stages::elites_max(field.base());
    let scarce = shield_supply(lap).map_or(0, |n| SHIELD_SUPPLY + 1 - n);
    vec![
        f32::from(u8::from(lap >= REVENGE_ZONE)),
        revenge_speed_max(lap),
        tide_elite_chance(lap),
        elites as f32,
        late_extra(lap) as f32,
        scarce as f32,
        (BOSS_TIMEOUT - field.boss_timeout()) as f32,
    ]
}

#[test]
fn each_late_level_raises_a_late_rule() {
    // A zone whose late level is new raises a rule; one that is not
    // raises none.
    for lap in 2..=30 {
        let (before, now) = (late_rules(lap - 1), late_rules(lap));
        assert!(
            before.iter().zip(&now).all(|(b, n)| n >= b),
            "zone {lap}: {before:?} -> {now:?}"
        );
        let rose = late_level(lap) > late_level(lap - 1);
        assert_eq!(before != now, rose, "zone {lap}: {before:?} -> {now:?}");
    }
    assert_eq!(late_level(2), 0);
    assert_eq!(late_level(3), 1);
    assert_eq!(late_level(13), LATE_LEVELS);
}

#[test]
fn no_late_rule_rises_after_the_last_late_level() {
    let last = late_rules(13);
    for lap in 14..=30 {
        assert_eq!(late_rules(lap), last, "zone {lap}");
    }
}

#[test]
fn the_shown_danger_rises_with_the_late_levels_on_a_long_run() {
    // A greedy run (seed 5) whose table danger reaches its cap on the
    // plateau; the shown danger still climbs with each late level.
    let run = (1..=40)
        .map(|seed| bots::bot_run_to(seed, bots::Bot::Greedy, 40))
        .find(|run| run.sector >= 24)
        .expect("a long run");
    for s in &run.shown {
        let zone = zone_of(s.0);
        assert_eq!(s.3, s.2 + late_level(zone), "{s:?}");
        if zone >= PLATEAU_ZONE {
            assert_eq!(s.2, DANGER_MAX, "{s:?}");
        }
    }
    for pair in run.shown.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if late_level(zone_of(b.0)) > late_level(zone_of(a.0)) && a.2 == DANGER_MAX {
            assert!(b.3 > a.3, "rises: {pair:?}");
        }
    }
}

#[test]
fn the_danger_up_sounds_when_a_late_level_starts() {
    for lap in 2..=12 {
        let mut field = Field::new(18);
        field.start_stage(zone_stage(lap - 1, ZONE_LEGS));
        field.danger_peak = DANGER_MAX;
        field.leg = Leg::Clear(1);
        field.take_sounds();
        assert_eq!(field.step(NOTHING), Event::ZoneStart);
        assert_eq!(field.zone(), lap);
        let rose = late_level(lap) > late_level(lap - 1);
        assert_eq!(
            field.take_sounds().contains(&Sound::DangerUp),
            rose,
            "zone {lap}"
        );
        // The shown base on the map counts the late levels too.
        assert_eq!(
            field.shown_base_for(field.stage + 1, Node::Hard),
            field.base_for(field.stage + 1, Node::Hard) + field.late_level()
        );
    }
}

#[test]
fn every_item_flavour_fits_a_banner() {
    // The banner's second line is drawn at scale 2: 18 characters.
    assert_eq!(items::FLAVOUR_MAX, 18);
    for item in Item::ALL {
        let flavour = item.info().flavour;
        assert!(flavour.len() <= items::FLAVOUR_MAX, "{item:?}: {flavour}");
    }
}
