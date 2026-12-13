use super::*;

const NOTHING: Held = Held {
    left: false,
    right: false,
    fire: false,
    target: None,
};

const FIRE: Held = Held {
    fire: true,
    ..NOTHING
};

/// The fastest any enemy flies.
const FASTEST: f32 = DIVE_SPEED_MAX;

/// A field with every enemy of the first stage in its slot.
fn formed(seed: u64) -> Field {
    let mut field = Field::new(seed);
    let sway = field.sway();
    for enemy in &mut field.enemies {
        let (x, y) = slot(enemy.column, enemy.row);
        enemy.pos = (x + sway, y);
        enemy.state = State::Formation;
    }
    field
}

/// The positions an enemy flying `path` at `speed` takes, one per step.
fn walk(path: &Path, speed: f32) -> Vec<Point> {
    let steps = (path.length() / speed).ceil() as usize;
    (0..=steps).map(|i| path.at(i as f32 * speed)).collect()
}

/// The largest turn between two steps, in radians.
fn sharpest_turn(points: &[Point]) -> f32 {
    let moves: Vec<Point> = points
        .windows(2)
        .map(|w| sub(w[1], w[0]))
        .filter(|d| d.0.hypot(d.1) > 0.5)
        .collect();
    moves
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let cross = a.0 * b.1 - a.1 * b.0;
            let dot = a.0 * b.0 + a.1 * b.1;
            cross.atan2(dot).abs()
        })
        .fold(0.0, f32::max)
}

/// Every point keeps the sprite inside the side walls and between `top`
/// and `bottom`.
fn assert_on_field(points: &[Point], top: f32, bottom: f32, what: &str) {
    for &(x, y) in points {
        assert!(
            (HALF..=WIDTH - HALF).contains(&x),
            "{what}: x {x} off the field"
        );
        assert!(
            (top..=bottom).contains(&y),
            "{what}: y {y} not in {top}..{bottom}"
        );
    }
}

fn assert_smooth(points: &[Point], speed: f32, what: &str) {
    let turn = sharpest_turn(points);
    assert!(turn <= MAX_TURN, "{what}: turns {turn} rad in a step");
    for w in points.windows(2) {
        let d = distance(w[0], w[1]);
        assert!(d <= speed + 0.01, "{what}: jumps {d} px in a step");
    }
}

/// Starts of dives: every slot at both ends of the sway.
fn dive_starts() -> Vec<Point> {
    let mut starts = Vec::new();
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            for sway in [-SWAY, 0.0, SWAY] {
                let (x, y) = slot(column, row);
                starts.push((x + sway, y));
            }
        }
    }
    starts
}

#[test]
fn paths_are_walked_evenly() {
    let path = Path::through(ENTRY_PATHS[0]);
    let points = walk(&path, 3.0);
    for w in points.windows(2).take(points.len() - 2) {
        let d = distance(w[0], w[1]);
        assert!((2.9..=3.0001).contains(&d), "{d}");
    }
    assert_eq!(path.start(), ENTRY_PATHS[0][0]);
    assert_eq!(path.end(), *ENTRY_PATHS[0].last().unwrap());
    assert_eq!(path.at(-5.0), path.start());
    assert_eq!(path.at(path.length() + 5.0), path.end());
    let mirror = path.mirrored();
    assert_eq!(mirror.start().0, WIDTH - path.start().0);
    assert!((mirror.length() - path.length()).abs() < 0.01);
}

#[test]
fn entry_paths_are_smooth_and_stay_on_the_field() {
    for (i, template) in ENTRY_PATHS.iter().enumerate() {
        let path = Path::through(template);
        for path in [path.mirrored(), path] {
            let points = walk(&path, FASTEST);
            let what = format!("entry {i}");
            assert_on_field(&points, ABOVE, SHIP_Y - 4.0 * SIZE, &what);
            assert_smooth(&points, FASTEST, &what);
        }
    }
}

#[test]
fn bonus_paths_are_smooth_stay_on_the_field_and_leave() {
    for (i, template) in BONUS_PATHS.iter().enumerate() {
        let path = Path::through(template);
        for path in [path.mirrored(), path] {
            let points = walk(&path, FASTEST);
            let what = format!("bonus {i}");
            assert_on_field(&points, ABOVE, BELOW, &what);
            assert_smooth(&points, FASTEST, &what);
            assert!(path.end().1 >= HEIGHT + HALF, "{what} does not leave");
        }
    }
}

#[test]
fn dive_paths_are_smooth_and_stay_on_the_field() {
    let mut count = 0;
    for start in dive_starts() {
        for target in (0..=WIDTH as i32).step_by(8) {
            for exit in [false, true] {
                let target = target as f32;
                let (peel, swing) = dive_sides(start, target);
                let path = dive_path(start, target, peel, swing, exit);
                let points = walk(&path, FASTEST);
                let what = format!("dive from {start:?} at {target}, exit {exit}");
                assert_on_field(&points, 0.0, BELOW, &what);
                assert_smooth(&points, FASTEST, &what);
                // It comes down to the ship's line to threaten it ...
                let lowest = points.iter().map(|p| p.1).fold(0.0, f32::max);
                assert!(lowest >= SHIP_Y - SIZE * 2.0, "{what}");
                if exit {
                    assert!(path.end().1 >= HEIGHT + HALF, "{what} does not leave");
                } else {
                    // ... and a loop ends well above it, climbing.
                    assert!(path.end().1 < SHIP_Y - 100.0, "{what}");
                    assert!(path.end_heading().1 < 0.0, "{what}");
                }
                count += 1;
            }
        }
    }
    assert!(count > 9000, "{count} dives tried");
}

#[test]
fn escort_dives_stay_on_the_field() {
    // Escorts fly the lead's shape aimed off by their slot distance:
    // every commander with every wasp it can take along.
    let pairs = (3..=6).flat_map(|lead| {
        (1..=8)
            .filter(move |&e: &usize| e != lead && e.abs_diff(lead) <= ESCORT_COLUMNS)
            .map(move |e| (lead, e))
    });
    for (lead, escort) in pairs {
        for target in (0..=WIDTH as i32).step_by(8) {
            for sway in [-SWAY, SWAY] {
                let (lx, ly) = slot(lead, 0);
                let (ex, ey) = slot(escort, 1);
                let (start, from) = ((lx + sway, ly), (ex + sway, ey));
                let target = target as f32;
                let (peel, swing) = dive_sides(start, target);
                let path = dive_path(from, target + from.0 - start.0, peel, swing, false);
                let points = walk(&path, FASTEST);
                assert_on_field(&points, 0.0, BELOW, "escort");
                assert_smooth(&points, FASTEST, "escort");
            }
        }
    }
}

#[test]
fn home_paths_reach_the_slot_on_the_field() {
    let headings = [
        (0.0, 1.0),
        (0.0, -1.0),
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.6, -0.8),
    ];
    for &to in &[slot(0, 3), slot(9, 0), slot(4, 2), slot(6, 1)] {
        for from in [
            (EDGE, 300.0),
            (WIDTH - EDGE, 240.0),
            (160.0, ABOVE),
            (to.0, ABOVE),
            (to.0 + 2.0, to.1 + 2.0),
            (100.0, 200.0),
        ] {
            for heading in headings {
                let path = home_path(from, heading, to);
                assert_eq!(path.end(), to);
                let points = walk(&path, FASTEST);
                assert_on_field(&points, ABOVE, SHIP_Y - 50.0, "home");
            }
        }
    }
}

#[test]
fn whole_stages_fly_smoothly_on_the_field() {
    // Fly a few stages with a ship that dodges about and fires, and follow
    // every enemy step by step: no jumps (but the wrap from the bottom of
    // an exit dive to the top) and never off the sides.
    for seed in 0..12 {
        let mut field = Field::new(seed);
        let mut rng = Rng::with_seed(seed);
        let mut last: Vec<((usize, usize), Point)> = Vec::new();
        for step in 0..6000 {
            let held = Held {
                left: (step / 40) % 3 == 0,
                right: (step / 40) % 3 == 1,
                fire: rng.bool(),
                target: None,
            };
            if field.step(held) == Event::GameOver {
                field.lives = START_LIVES;
            }
            field.respawn = field.respawn.min(1); // a ship nearly always there
            let bonus = field.bonus();
            let now: Vec<((usize, usize), Point)> = field
                .enemies
                .iter()
                .filter(|e| e.present())
                .map(|e| ((e.column, e.row), e.pos))
                .collect();
            for &(key, (x, y)) in &now {
                assert!((HALF..=WIDTH - HALF).contains(&x), "x {x}");
                assert!((ABOVE..=BELOW + FASTEST).contains(&y), "y {y}");
                if bonus {
                    continue;
                }
                if let Some(&(_, before)) = last.iter().find(|(k, _)| *k == key) {
                    let wrapped = before.1 > HEIGHT && y < 0.0;
                    let d = distance(before, (x, y));
                    assert!(
                        wrapped || d <= 2.0 * FASTEST,
                        "seed {seed} {key:?} jumps {d}"
                    );
                }
            }
            last = now;
        }
        assert!(field.stage >= 1, "seed {seed} never cleared a stage");
    }
}

#[test]
fn a_shot_cannot_pass_through_the_fastest_diver() {
    // The worst case: closing speeds against the overlap windows.
    const { assert!(SHOT_SPEED + DIVE_SPEED_MAX < SIZE + SHOT_H) };
    const { assert!(DIVE_SPEED_MAX < SIZE + SHOT_W) };
    const { assert!(BONUS_SPEED <= DIVE_SPEED_MAX && ENTRY_SPEED <= DIVE_SPEED_MAX) };
    // A diver straight down at the top speed against a shot straight up,
    // from every quarter-pixel phase and across the whole hit box.
    for phase in 0..48 {
        for dx in [-HALF - 0.75, -4.0, 0.0, 4.0, HALF - 0.25] {
            let mut field = Field::new(1);
            field.enemies.truncate(1);
            let x = 160.0;
            let path = Path::polyline(vec![(x, 20.0), (x, BELOW)]);
            field.enemies[0].kind = Kind::Moth;
            field.enemies[0].state =
                State::Flying(Flight::new(path, DIVE_SPEED_MAX, Leg::Dive { exit: true }));
            let y = 150.0 + phase as f32 * 0.25;
            field.shots.push(Shot { x: x + dx, y });
            for _ in 0..40 {
                field.step(NOTHING);
            }
            assert_eq!(field.score, 100, "phase {phase} dx {dx}: passed through");
        }
    }
}

#[test]
fn bullets_and_divers_cannot_pass_through_the_ship() {
    const { assert!(BULLET_SPEED_MAX + SHIP_SPEED < SHIP_HIT + BULLET_H) };
    const { assert!(BULLET_DX_MAX + SHIP_SPEED < SHIP_HIT + BULLET_W) };
    const { assert!(DIVE_SPEED_MAX + SHIP_SPEED < SHIP_HIT + SIZE) };
    for phase in 0..48 {
        let offset = phase as f32 * 0.25;
        // The fastest bullet just clipping the edge of a still ship ...
        let mut field = formed(1);
        field.enemies.clear();
        field.ship_x = 160.0;
        field.bullets.push(Bullet {
            x: 160.0 + SHIP_HIT / 2.0 - 0.25,
            y: SHIP_Y - 60.0 - offset,
            dx: 0.0,
            dy: BULLET_SPEED_MAX,
        });
        let hit = (0..40).any(|_| field.step(NOTHING) == Event::ShipHit);
        assert!(hit, "bullet phase {phase} passed through");

        // ... and the ship running into one leaning towards it.
        let mut field = formed(1);
        field.enemies.clear();
        field.ship_x = 160.0;
        field.bullets.push(Bullet {
            x: 160.0 + SHIP_HIT,
            y: SHIP_Y - SHIP_HIT - offset,
            dx: -BULLET_DX_MAX,
            dy: BULLET_SPEED_MAX,
        });
        let right = Held {
            right: true,
            ..NOTHING
        };
        let hit = (0..40).any(|_| field.step(right) == Event::ShipHit);
        assert!(hit, "bullet phase {phase} missed a ship running into it");

        // A diver coming straight down on the edge of the hit box.
        let mut field = formed(1);
        field.enemies.truncate(1);
        field.ship_x = 160.0;
        let x = 160.0 + SHIP_HIT / 2.0 + HALF - 0.25;
        let path = Path::polyline(vec![(x, 200.0 - offset), (x, BELOW)]);
        field.enemies[0].state =
            State::Flying(Flight::new(path, DIVE_SPEED_MAX, Leg::Dive { exit: true }));
        let hit = (0..80).any(|_| field.step(NOTHING) == Event::ShipHit);
        assert!(hit, "diver phase {phase} passed through");
    }
}

#[test]
fn difficulty_ramps_and_stays_capped() {
    for stage in 0..1000 {
        let next = stage + 1;
        assert!(dive_speed(next) >= dive_speed(stage));
        assert!(max_divers(next) >= max_divers(stage));
        assert!(dive_gap(next) <= dive_gap(stage));
        assert!(bullet_speed(next) >= bullet_speed(stage));
        assert!(diver_shots(next) >= diver_shots(stage));
        assert!(dive_speed(stage) <= DIVE_SPEED_MAX);
        assert!(max_divers(stage) <= DIVERS_MAX as usize);
        assert!(dive_gap(stage) >= DIVE_GAP_FLOOR);
        assert!(bullet_speed(stage) <= BULLET_SPEED_MAX);
        assert!(diver_shots(stage) <= DIVER_SHOTS_MAX);
    }
    // It really ramps, and reaches every cap within a dozen stages.
    assert!(dive_speed(5) > dive_speed(0));
    assert!(max_divers(5) > max_divers(0));
    assert!(dive_gap(5) < dive_gap(0));
    for stage in [12, 1000, u32::MAX - 1] {
        assert_eq!(dive_speed(stage), DIVE_SPEED_MAX);
        assert_eq!(max_divers(stage), DIVERS_MAX as usize);
        assert_eq!(dive_gap(stage), DIVE_GAP_FLOOR);
        assert_eq!(bullet_speed(stage), BULLET_SPEED_MAX);
        assert_eq!(diver_shots(stage), DIVER_SHOTS_MAX);
    }
}

#[test]
fn a_stage_has_every_slot_once_in_its_row_kind() {
    let field = Field::new(3);
    assert_eq!(field.enemies.len(), 32);
    for (i, a) in field.enemies.iter().enumerate() {
        assert_eq!(a.kind, Kind::for_row(a.row));
        assert!(!a.present(), "all wait to come in");
        for b in &field.enemies[i + 1..] {
            assert_ne!((a.column, a.row), (b.column, b.row));
        }
    }
    let count = |kind| field.enemies.iter().filter(|e| e.kind == kind).count();
    assert_eq!((count(Kind::Beetle), count(Kind::Wasp)), (4, 8));
}

#[test]
fn enemies_fly_in_then_settle_into_the_swaying_formation() {
    let mut field = Field::new(5);
    let mut entered = false;
    for _ in 0..STAGE_HOLD {
        field.step(NOTHING);
    }
    assert!(field.enemies.iter().all(|e| !e.present()), "waits first");
    for _ in 0..1200 {
        field.step(NOTHING);
        entered |= field.enemies.iter().any(|e| e.leg() == Some(Leg::Entry));
        if field.enemies.iter().all(|e| e.state == State::Formation) {
            break;
        }
        // Keep the divers home for this test.
        field.dive_timer = 100;
    }
    assert!(entered);
    assert!(field.enemies.iter().all(|e| e.state == State::Formation));
    assert_eq!(field.enemies.len(), 32);
    let xs = |field: &Field| field.enemies[0].pos.0;
    let before = xs(&field);
    for _ in 0..SWAY_STEPS / 4 {
        field.step(NOTHING);
        field.dive_timer = 100;
    }
    assert_ne!(xs(&field), before, "the formation sways");
    for e in &field.enemies {
        let (x, y) = slot(e.column, e.row);
        assert!((e.pos.0 - x).abs() <= SWAY + 0.01 && e.pos.1 == y);
    }
}

#[test]
fn no_dive_comes_while_enemies_are_entering() {
    let mut field = Field::new(7);
    for _ in 0..600 {
        field.step(NOTHING);
        let entering = field
            .enemies
            .iter()
            .any(|e| !e.present() || e.leg() == Some(Leg::Entry));
        if entering {
            assert_eq!(field.divers(), 0);
        }
    }
}

#[test]
fn dives_whistle_and_stay_within_the_stage_limit() {
    let mut field = formed(2);
    field.stage = 6; // more divers allowed
    let mut dives = 0;
    let mut most = 0;
    for _ in 0..3000 {
        field.step(NOTHING);
        field.respawn = 0;
        field.lives = START_LIVES;
        dives += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Dive)
            .count();
        most = most.max(field.divers());
    }
    assert!(dives >= 20, "{dives} dives");
    // A commander may bring two escorts past the limit.
    assert!(most <= max_divers(6) + MAX_ESCORTS, "{most} at once");
    assert!(most > max_divers(0), "more divers than in stage 1");
}

#[test]
fn a_commander_dives_with_escorts() {
    let mut field = formed(4);
    let lead = field
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Beetle && e.column == 4)
        .unwrap();
    let escorts: Vec<usize> = field
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == Kind::Wasp && (e.column == 3 || e.column == 5))
        .map(|(i, _)| i)
        .collect();
    field.dive(lead, &escorts);
    assert_eq!(field.divers(), 3);
    assert_eq!(field.take_sounds(), [Sound::Dive], "one whistle a group");
    // They keep formation on the way down.
    for _ in 0..30 {
        field.step(NOTHING);
    }
    let x = |i: usize| field.enemies[i].pos.0;
    let (l, e0, e1) = (x(lead), x(escorts[0]), x(escorts[1]));
    assert!((l - e0).abs() > 10.0 && (l - e1).abs() > 10.0);
}

#[test]
fn launching_picks_escorts_near_the_commander() {
    // Over many dives, some are commanders leading wasps from close by.
    let mut groups = 0;
    for seed in 0..40 {
        let mut field = formed(seed);
        for _ in 0..400 {
            let before: Vec<bool> = field.enemies.iter().map(Enemy::diving).collect();
            field.step(NOTHING);
            field.respawn = 0;
            field.lives = START_LIVES;
            if field.enemies.len() != before.len() {
                continue;
            }
            let new: Vec<&Enemy> = field
                .enemies
                .iter()
                .zip(&before)
                .filter(|(e, was)| e.diving() && !**was)
                .map(|(e, _)| e)
                .collect();
            if let Some(lead) = new.iter().find(|e| e.kind == Kind::Beetle) {
                for escort in new.iter().filter(|e| e.kind != Kind::Beetle) {
                    assert_eq!(escort.kind, Kind::Wasp);
                    assert!(escort.column.abs_diff(lead.column) <= ESCORT_COLUMNS);
                }
                groups += usize::from(new.len() > 1);
            }
        }
    }
    assert!(groups > 0, "no commander ever brought escorts");
}

#[test]
fn divers_loop_back_or_come_in_from_the_top_to_their_slot() {
    for exit in [false, true] {
        let mut field = formed(9);
        let index = 25;
        let (column, row) = (field.enemies[index].column, field.enemies[index].row);
        let start = field.enemies[index].pos;
        let path = dive_path(start, 160.0, 1.0, 1.0, exit);
        field.enemies[index].state =
            State::Flying(Flight::new(path, dive_speed(0), Leg::Dive { exit }));
        field.ship_x = EDGE; // out of the way
        let mut seen_top = false;
        let mut back = false;
        for _ in 0..1000 {
            field.step(NOTHING);
            field.dive_timer = 100;
            let e = field
                .enemies
                .iter()
                .find(|e| (e.column, e.row) == (column, row))
                .unwrap();
            seen_top |= e.diving() && e.pos.1 < 0.0;
            if e.state == State::Formation {
                back = true;
                break;
            }
        }
        assert!(back, "exit {exit}: never got home");
        assert_eq!(seen_top, exit, "exit {exit}");
    }
}

#[test]
fn divers_fire_at_the_ship_and_formation_never_does() {
    let mut field = formed(6);
    field.ship_x = 160.0;
    for _ in 0..600 {
        field.step(NOTHING);
        field.dive_timer = 100;
    }
    assert!(field.bullets.is_empty(), "the formation holds its fire");
    let index = 20;
    let start = field.enemies[index].pos;
    field.dive(index, &[]);
    let _ = start;
    let mut fired = false;
    for _ in 0..200 {
        field.step(NOTHING);
        field.dive_timer = 100;
        fired |= !field.bullets.is_empty();
        for b in &field.bullets {
            assert!(b.dx.abs() <= BULLET_DX_MAX && b.dy == bullet_speed(0));
        }
    }
    assert!(fired);
}

#[test]
fn enemies_are_worth_more_diving() {
    for (kind, formation, diving) in [
        (Kind::Moth, 50, 100),
        (Kind::Wasp, 80, 160),
        (Kind::Beetle, 150, 400),
    ] {
        assert_eq!(kind.points(false), formation);
        assert_eq!(kind.points(true), diving);
    }
    // Shot in its slot ...
    let mut field = formed(1);
    let moth = field
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Moth)
        .unwrap();
    field.enemies.swap(0, moth);
    field.enemies.truncate(2);
    let (x, y) = field.enemies[0].pos;
    field.shots.push(Shot { x, y: y + 4.0 });
    field.step(NOTHING);
    assert_eq!(field.score, 50);
    // ... and diving.
    let mut field = formed(1);
    field.enemies.swap(0, moth);
    field.enemies.truncate(2);
    field.dive(0, &[]);
    for _ in 0..20 {
        field.step(NOTHING);
    }
    let (x, y) = field.enemies[0].pos;
    field.shots.push(Shot { x, y: y + 2.0 });
    field.step(NOTHING);
    assert_eq!(field.score, 100);
}

#[test]
fn a_commander_takes_two_hits() {
    let mut field = formed(1);
    let beetle = field
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Beetle)
        .unwrap();
    field.enemies.swap(0, beetle);
    field.enemies.truncate(2);
    field.take_sounds();
    let shoot = |field: &mut Field| {
        let (x, y) = field.enemies[0].pos;
        field.shots.push(Shot { x, y: y + 4.0 });
        field.step(NOTHING);
    };
    shoot(&mut field);
    assert_eq!(field.enemies.len(), 2);
    assert_eq!((field.enemies[0].hits, field.score), (1, 0));
    assert_eq!(field.take_sounds(), [Sound::CommanderHit]);
    shoot(&mut field);
    assert_eq!(field.enemies.len(), 1);
    assert_eq!(field.score, 150);
    assert_eq!(field.take_sounds(), [Sound::EnemyHit]);
}

#[test]
fn at_most_two_shots_and_holding_fire_refires() {
    let mut field = formed(1);
    field.enemies.clear();
    field.clear = 10_000; // no next stage
    let mut shots = 0;
    for _ in 0..120 {
        field.step(FIRE);
        assert!(field.shots.len() <= MAX_SHOTS);
        shots += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Shot)
            .count();
    }
    // A shot reaches the top in about 45 steps; two at a time, so held
    // fire gives about five in two seconds.
    assert!((4..=8).contains(&shots), "{shots} shots");
}

#[test]
fn the_ship_follows_keys_and_a_finger() {
    let mut field = formed(1);
    let x = field.ship_x;
    field.step(Held {
        right: true,
        ..NOTHING
    });
    assert_eq!(field.ship_x, x + SHIP_SPEED);
    // A finger far left: the ship flies there at its speed and stops on it.
    let finger = Held {
        target: Some(60.0),
        ..NOTHING
    };
    field.step(finger);
    assert_eq!(field.ship_x, x);
    for _ in 0..100 {
        field.step(finger);
    }
    assert_eq!(field.ship_x, 60.0);
    // Past the wall it stops at the wall.
    for _ in 0..100 {
        field.step(Held {
            target: Some(-50.0),
            ..NOTHING
        });
    }
    assert_eq!(field.ship_x, EDGE);
}

#[test]
fn a_hit_costs_a_ship_and_the_last_ends_the_game() {
    let mut field = formed(1);
    let drop = |field: &mut Field| {
        field.bullets.push(Bullet {
            x: field.ship_x,
            y: SHIP_Y - 10.0,
            dx: 0.0,
            dy: 3.0,
        });
        (0..10)
            .map(|_| field.step(NOTHING))
            .find(|&e| e != Event::Nothing)
    };
    assert_eq!(drop(&mut field), Some(Event::ShipHit));
    assert_eq!(field.lives, START_LIVES - 1);
    assert!(field.take_sounds().contains(&Sound::ShipHit));
    // No shooting and no new dives while the ship is away.
    let divers = field.divers();
    for _ in 0..RESPAWN_STEPS - 20 {
        field.step(FIRE);
    }
    assert!(field.shots.is_empty());
    assert_eq!(field.divers(), divers);
    for _ in 0..30 {
        field.step(NOTHING);
    }
    assert_eq!((field.respawn, field.ship_x), (0, WIDTH / 2.0));
    field.lives = 1;
    field.enemies.retain(|e| e.state == State::Formation);
    assert_eq!(drop(&mut field), Some(Event::GameOver));
    assert_eq!(field.lives, 0);
}

#[test]
fn ramming_a_diver_costs_the_ship_and_downs_the_diver() {
    let mut field = formed(1);
    field.enemies.truncate(1);
    let path = Path::polyline(vec![(160.0, 300.0), (160.0, BELOW)]);
    field.enemies[0].state = State::Flying(Flight::new(path, 3.0, Leg::Dive { exit: true }));
    let event = (0..40)
        .map(|_| field.step(NOTHING))
        .find(|&e| e != Event::Nothing);
    assert_eq!(event, Some(Event::ShipHit));
    assert!(field.enemies.is_empty());
    assert!(field.score > 0);
}

#[test]
fn clearing_a_stage_brings_the_next() {
    let mut field = formed(1);
    field.enemies.truncate(1);
    let (x, y) = field.enemies[0].pos;
    field.shots.push(Shot { x, y: y + 4.0 });
    assert_eq!(field.step(NOTHING), Event::StageCleared);
    field.take_sounds();
    let mut start = None;
    for i in 0..CLEAR_STEPS {
        if field.step(NOTHING) == Event::StageStart {
            start = Some(i);
        }
    }
    assert_eq!(start, Some(CLEAR_STEPS - 1));
    assert_eq!(field.stage, 1);
    assert_eq!(field.enemies.len(), 32);
    assert!(field.take_sounds().contains(&Sound::Stage));
}

#[test]
fn every_fourth_stage_is_a_harmless_bonus_stage() {
    let bonus: Vec<u32> = (0..12).filter(|&s| is_bonus(s)).collect();
    assert_eq!(bonus, [3, 7, 11]);
    let mut field = Field::new(1);
    field.stage = 2;
    field.enemies.clear();
    field.step(NOTHING);
    for _ in 0..CLEAR_STEPS {
        field.step(NOTHING);
    }
    assert!(field.bonus());
    assert_eq!(field.enemies.len(), BONUS_ENEMIES as usize);
    // Sit under them all: no bullets, no rams, every one flies away.
    let mut done = None;
    for _ in 0..3000 {
        let event = field.step(NOTHING);
        assert!(field.bullets.is_empty());
        assert_eq!(field.lives, START_LIVES);
        assert_eq!(field.divers(), 0);
        if let Event::BonusDone { .. } = event {
            done = Some(event);
            break;
        }
    }
    assert_eq!(
        done,
        Some(Event::BonusDone {
            hits: 0,
            perfect: false
        })
    );
    assert_eq!(field.score, 0);
    assert!(field.take_sounds().contains(&Sound::Bonus));
}

#[test]
fn hitting_every_bonus_enemy_pays_the_bonus() {
    let mut field = Field::new(1);
    field.stage = 3;
    field.lay_out();
    // Shoot each one as soon as it appears.
    let mut done = None;
    for _ in 0..3000 {
        let event = field.step(NOTHING);
        if let Event::BonusDone { .. } = event {
            done = Some(event);
            break;
        }
        let present: Vec<Point> = field
            .enemies
            .iter()
            .filter(|e| e.present())
            .map(|e| e.pos)
            .collect();
        for (x, y) in present {
            field.shots.push(Shot { x, y: y + 4.0 });
        }
    }
    let hits = BONUS_ENEMIES;
    assert_eq!(
        done,
        Some(Event::BonusDone {
            hits,
            perfect: true
        })
    );
    assert_eq!(field.score, hits * BONUS_HIT + BONUS_ALL);
}

#[test]
fn bonus_commanders_fall_to_one_shot() {
    let mut field = Field::new(1);
    field.stage = 3;
    field.lay_out();
    let beetle = field
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Beetle)
        .unwrap();
    field.enemies.swap(0, beetle);
    field.enemies.truncate(2);
    while !field.enemies[0].present() || field.enemies[0].pos.1 < 60.0 {
        field.step(NOTHING);
    }
    let (x, y) = field.enemies[0].pos;
    field.shots.push(Shot { x, y: y + 4.0 });
    field.step(NOTHING);
    assert_eq!(field.bonus_hits, 1);
    assert_eq!(field.score, BONUS_HIT);
}

#[test]
fn extra_ships_come_at_the_thresholds() {
    let mut field = formed(1);
    field.score = EXTRA_LIFE_FIRST - 1;
    field.step(NOTHING);
    assert_eq!(field.lives, START_LIVES);
    field.score = EXTRA_LIFE_FIRST;
    assert_eq!(field.step(NOTHING), Event::ExtraLife);
    assert_eq!(field.lives, START_LIVES + 1);
    assert!(field.take_sounds().contains(&Sound::ExtraLife));
    field.step(NOTHING);
    assert_eq!(field.lives, START_LIVES + 1, "once per threshold");
    field.score = EXTRA_LIFE_FIRST + EXTRA_LIFE_EVERY;
    field.step(NOTHING);
    assert_eq!(field.lives, START_LIVES + 2);
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let run = |seed| {
        let mut field = Field::new(seed);
        for step in 0..3000u32 {
            field.step(Held {
                fire: step % 7 == 0,
                left: step % 200 < 100,
                right: step % 200 >= 100,
                target: None,
            });
        }
        (
            field.score,
            field.lives,
            field.stage,
            field.ship_x,
            field.enemies.len(),
        )
    };
    assert_eq!(run(11), run(11));
    assert_ne!(run(11), run(12));
}

#[test]
fn the_autopilot_scores_and_lasts_on_fixed_seeds() {
    for seed in [1_u64, 2, 3, 4] {
        let mut field = Field::new(seed);
        let mut steps = 0;
        while steps < 1_800 {
            let held = autopilot(&field, steps);
            if field.step(held) == Event::GameOver {
                break;
            }
            steps += 1;
        }
        assert!(field.score >= 1_000, "seed {seed}: scored {}", field.score);
        assert!(steps >= 1_200, "seed {seed}: over after {steps} steps");
    }
}

#[test]
fn the_autopilot_is_pure_and_rests_while_the_ship_is_out() {
    let field = formed(9);
    assert_eq!(autopilot(&field, 5), autopilot(&field, 5));
    let mut out = formed(9);
    out.respawn = 10;
    assert_eq!(autopilot(&out, 5), Held::default());
}

#[test]
fn the_autopilot_flies_out_from_under_a_bullet() {
    let mut field = formed(3);
    field.ship_x = 160.0;
    field.bullets.push(Bullet {
        x: 159.0,
        y: SHIP_Y - 40.0,
        dx: 0.0,
        dy: 3.0,
    });
    let target = autopilot(&field, 1).target.expect("a column");
    assert!((target - 160.0).abs() >= BULLET_CLEAR, "{target}");
}
