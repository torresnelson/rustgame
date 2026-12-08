//! Round thirteen (`plans/claude/skyfire-round13.md`): a flier's core
//! is lit only where its kill fires back ([`Field::fires_back_now`],
//! [`DEFUSE_MARGIN`]), and a dark core keeps its promise. (The rookie
//! shields in sector 1 only: `rookie_ships_come_shielded_only_in_sector_1`
//! in `tests.rs`.)

use super::*;

/// A field on lap `lap` (heat 1, sector 7) at the top danger, its
/// surge full: the fastest fliers.
fn late_lap_at_max(seed: u64, lap: u32) -> Field {
    let mut field = Field::with(
        seed,
        Setup {
            heat: 1,
            ..Setup::default()
        },
    );
    field.start_stage(zone_stage(lap.max(PLATEAU_ZONE), 3));
    field.sector_combat = SURGE_STEPS as u32;
    assert_eq!(field.difficulty(), DANGER_MAX);
    field
}

#[test]
fn the_defuse_margin_covers_a_step_of_closing() {
    // The ship's fastest step: a drag at `DRAG_MAX` on both axes (keys
    // at `SPEED_MAX` are slower).
    let ship = items::DRAG_MAX.hypot(items::DRAG_MAX);
    assert!(ship >= items::SPEED_MAX.hypot(items::SPEED_MAX));
    // The fastest flier at the top danger.
    let speed = ENEMY_SPEED_MAX;
    let dart = DART_SPEED * speed;
    let hunter = (HUNTER_SPEED * speed).hypot(HUNTER_TURN * speed);
    // A sweeper across at full speed while its dip is steepest.
    let across = SWEEP_SPEED * speed;
    let sweeper = across.hypot(SWEEP_DIP * PI * across / (WIDTH + 2.0 * ENTRY));
    let flier = dart.max(hunter).max(sweeper);
    assert!(
        ship + flier <= DEFUSE_MARGIN,
        "{ship} + {flier} > {DEFUSE_MARGIN}"
    );
    // The dark zone is still a place to fly to: more than three ship
    // lengths round the ship on lap 2, growing with the revenge speed.
    let zone = |lap| revenge_distance(lap) - DEFUSE_MARGIN;
    assert!(zone(REVENGE_ZONE) >= 3.0 * SHIP_H, "{}", zone(REVENGE_ZONE));
    assert!(zone(5) > zone(REVENGE_ZONE));
}

#[test]
fn the_core_goes_dark_inside_the_revenge_distance() {
    let spite = |mut enemy: Enemy| {
        enemy.spite = true;
        enemy
    };
    for lap in [1, REVENGE_ZONE, REVENGE_ZONE + 1, 5] {
        let mut field = empty();
        field.set_zone(lap);
        let (x, y) = field.ship.pos();
        let edge = revenge_distance(lap) - DEFUSE_MARGIN;
        let dart = |gap: f32| spite(parked(Kind::Dart, x, y - gap));
        // Lit from the edge out, dark inside it.
        assert!(field.fires_back_now(&dart(edge + 0.01)), "lap {lap}");
        assert!(field.fires_back_now(&dart(200.0)), "lap {lap}");
        assert!(!field.fires_back_now(&dart(edge - 0.5)), "lap {lap}");
        assert!(!field.fires_back_now(&dart(10.0)), "lap {lap}");
        // A plain flier: lit only from the revenge lap (lap 1 marks its
        // spite fliers alone).
        let plain = parked(Kind::Sweeper, x, y - 200.0);
        assert_eq!(field.fires_back_now(&plain), lap >= REVENGE_ZONE);
        // Never what cannot fire back: a ground gun, a freighter, a
        // boss's minion.
        let mut minion = dart(200.0);
        minion.minion = true;
        for enemy in [
            spite(parked(Kind::Turret, x, 40.0)),
            spite(parked(Kind::Freighter, x, 40.0)),
            minion,
        ] {
            assert!(!field.fires_back_now(&enemy), "lap {lap} {:?}", enemy.kind);
        }
        // While the ship is away, the core reads from where the next
        // ship comes in.
        field.ship.respawn = RESPAWN_STEPS;
        (field.ship.x, field.ship.y) = (SHIP_LEFT, PLAYER_TOP);
        let start = |gap: f32| spite(parked(Kind::Dart, SHIP_START.0, SHIP_START.1 - gap));
        assert!(!field.fires_back_now(&start(edge - 0.5)), "lap {lap}");
        assert!(field.fires_back_now(&start(edge + 0.01)), "lap {lap}");
    }
}

#[test]
fn a_dark_core_is_never_shot_into_revenge() {
    // The rule under the core: a dark flier shot down where it stands
    // fires nothing; a lit one far enough out fires.
    let mut field = empty();
    field.set_zone(REVENGE_ZONE);
    let (x, y) = field.ship.pos();
    let edge = revenge_distance(REVENGE_ZONE) - DEFUSE_MARGIN;
    field.enemies.push(parked(Kind::Dart, x, y - edge + 1.0));
    assert!(!field.fires_back_now(&field.enemies[0]));
    assert!(field.damage(0, u32::MAX, 0));
    assert!(field.bullets.is_empty());
    field.enemies.push(parked(Kind::Dart, x, 60.0));
    assert!(field.fires_back_now(&field.enemies[0]));
    assert!(field.damage(0, u32::MAX, 0));
    assert_eq!(field.bullets.iter().filter(|b| b.revenge).count(), 1);
}

/// What the ship does in [`a_dark_core_never_fires_back`], firing all
/// the while: `DIVE_STEPS` dragging at the nearest flier as fast as it
/// can (kills up close, and rams, so ships are lost and come back in),
/// then as long dragging straight away from it (kills as the gap
/// opens, the case the margin is for).
fn dive(field: &Field, step: u32) -> Held {
    const DIVE_STEPS: u32 = 12;
    let ship = field.ship.pos();
    let nearest = field
        .enemies
        .iter()
        .filter(|e| e.avenges() && e.on_screen())
        .min_by(|a, b| {
            let d = |e: &Enemy| distance((e.x, e.y), ship);
            d(a).total_cmp(&d(b))
        });
    let target = nearest.map(|e| {
        if (step / DIVE_STEPS).is_multiple_of(2) {
            (e.x, e.y)
        } else {
            let far = 4.0 * items::DRAG_MAX / distance((e.x, e.y), ship).max(1.0);
            (ship.0 + (ship.0 - e.x) * far, ship.1 + (ship.1 - e.y) * far)
        }
    });
    Held {
        fire: true,
        target,
        ..NOTHING
    }
}

#[test]
fn a_dark_core_never_fires_back() {
    // Lap 2 and lap 5 (the widest zone) at the top danger, the ship
    // diving at the fliers and away with the widest drag: every kill of
    // a flier whose core was dark after the step before draws no
    // revenge.
    let (mut dark, mut lit, mut fired) = (0, 0, 0);
    for lap in [REVENGE_ZONE, 5] {
        for seed in 1..=4 {
            let mut field = late_lap_at_max(seed, lap);
            field.stats.drag = items::DRAG_MAX;
            for step in 0..3_000 {
                if field.leg != Leg::Waves {
                    break;
                }
                field.lives = START_LIVES;
                let unlit: Vec<u32> = field
                    .enemies
                    .iter()
                    .filter(|e| e.avenges() && !field.fires_back_now(e))
                    .map(|e| e.id)
                    .collect();
                field.avenged.clear();
                let held = dive(&field, step);
                field.step(held);
                for &(id, shot) in &field.avenged {
                    if unlit.contains(&id) {
                        assert!(!shot, "lap {lap} seed {seed} step {step}: {id}");
                        dark += 1;
                    } else {
                        lit += 1;
                        fired += u32::from(shot);
                    }
                }
            }
        }
    }
    assert!(dark >= 20, "{dark} kills of dark fliers");
    assert!(lit >= 20 && fired >= 10, "{lit} lit kills, {fired} fired");
}
