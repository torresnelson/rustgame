//! Round nine (`plans/claude/skyfire-round9.md`): the gear's grace in
//! lap 1 sectors 1 and 2, a HOUND dart's seek that runs out and takes
//! small fliers first, and CADET's kept gun.

use super::*;

/// The shots one volley of `family` at `level` puts on an empty field,
/// with `items` held, the ship at the `QUICK_LINE` (where a dart seeks
/// its full `HOUND_SEEK_STEPS`; round ten).
fn volley(family: Family, level: u32, items: &[Item]) -> Vec<Shot> {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.ship.family = family;
    field.ship.level = level;
    field.ship.y = QUICK_LINE;
    field.step(FIRE);
    field.shots.clone()
}

#[test]
fn only_a_hound_dart_carries_a_seek() {
    for level in 0..=MAX_LEVEL {
        // (The step that fired it spent one step of the seek.)
        for dart in volley(Family::Hound, level, &[]) {
            assert_eq!(dart.seek, HOUND_SEEK_STEPS - 1, "level {level}");
            assert!(dart.seeking());
        }
        for family in [Family::Fan, Family::Ray] {
            let shots = volley(family, level, &[Item::SeekerChip, Item::WingPods]);
            assert!(shots.iter().all(|s| s.seek == 0 && !s.seeking()));
        }
    }
    // Wing shots beside HOUND darts are not darts.
    let wings = volley(Family::Hound, 1, &[Item::WingPods]);
    assert!(
        wings
            .iter()
            .filter(|s| s.from.is_none())
            .all(|s| !s.seeking())
    );
}

/// The gear of a ship at gun level 1 holding `items` in lap `lap`'s
/// sector `stage` at `pace`, and the free power there.
fn geared(pace: Pace, lap: u32, stage: u32, items: &[Item]) -> (f32, u32) {
    let mut field = Field::new(4);
    field.set_pace(pace);
    field.stage = RUN_STAGES * (lap - 1) + stage;
    field.ship.level = MAX_LEVEL;
    for &item in items {
        field.take_item(item);
    }
    (field.gear(), field.gear_free())
}

const TWO: [Item; 2] = [Item::FusionCell, Item::CoolantLoop];
const THREE: [Item; 3] = [Item::FusionCell, Item::CoolantLoop, Item::HeavySlugs];

#[test]
fn gear_is_free_to_three_power_in_lap_1_sectors_1_and_2() {
    for stage in 1..GEAR_EARLY_UNTIL {
        // A level 1 gun and two items cost nothing ...
        assert_eq!(geared(Pace::Full, 1, stage, &TWO), (0.0, GEAR_FREE_EARLY));
        // ... and a third item is a step.
        assert_eq!(geared(Pace::Full, 1, stage, &THREE).0, GEAR_STEP);
    }
}

#[test]
fn gear_bites_from_sector_3_and_in_lap_2() {
    // The grace ends with the plates and the rookie runs (round
    // thirteen: their shields end a sector sooner).
    assert_eq!(GEAR_EARLY_UNTIL, PLATE_FROM);
    assert_eq!(GEAR_EARLY_UNTIL, ROOKIE_GRADUATE);
    const { assert!(LAUNCH_SHIELD_UNTIL < GEAR_EARLY_UNTIL) };
    for (lap, stage) in [(1, GEAR_EARLY_UNTIL), (1, RUN_STAGES), (2, 1), (2, 2)] {
        let (gear, free) = geared(Pace::Full, lap, stage, &TWO);
        assert_eq!(free, GEAR_FREE, "lap {lap} sector {stage}");
        assert_eq!(gear, 2.0 * GEAR_STEP, "lap {lap} sector {stage}");
    }
    // CADET's free power is the same everywhere.
    for (lap, stage) in [(1, 1), (1, 2), (1, 3), (2, 1)] {
        let cadet = geared(Pace::Cadet, lap, stage, &TWO);
        assert_eq!(cadet, (0.0, CADET_GEAR_FREE), "lap {lap} sector {stage}");
    }
}

/// A shot of `family` at level 1 with `items`, as `fire` makes it, at
/// `(x, y)` going straight up.
fn shot_of(family: Family, items: &[Item], x: f32, y: f32) -> Shot {
    let mut shot = volley(family, 1, items)
        .into_iter()
        .find(|s| s.from == Some(family))
        .unwrap();
    let speed = shot.vx.hypot(shot.vy);
    (shot.x, shot.y, shot.vx, shot.vy) = (x, y, 0.0, -speed);
    // As it leaves the gun (the volley's step spent one of the seek).
    if shot.seeking() {
        shot.seek = HOUND_SEEK_STEPS;
    }
    shot
}

/// How far the one shot on `field` turned each step for `steps` steps,
/// with a small flier kept `HOMING_RANGE / 2` to its right all along
/// (so a seeking shot always wants to turn its full rate).
fn turns(mut field: Field, steps: u32) -> Vec<f32> {
    let mut out = Vec::new();
    for _ in 0..steps {
        let shot = field.shots[0];
        let heading = shot.vy.atan2(shot.vx);
        let side = heading + PI / 2.0;
        let reach = HOMING_RANGE / 2.0;
        let at = (shot.x + reach * side.cos(), shot.y + reach * side.sin());
        field.enemies = vec![tagged(Kind::Dart, 1, at.0, at.1)];
        field.step(NOTHING);
        assert_eq!(field.shots.len(), 1, "the shot is still flying");
        let now = field.shots[0];
        out.push((now.vy.atan2(now.vx) - heading).abs());
    }
    out
}

/// An empty field holding `items`, with the one `shot` on it.
fn flying(shot: Shot, items: &[Item]) -> Field {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.shots.push(shot);
    field
}

#[test]
fn a_hound_dart_seeks_for_25_steps_then_flies_straight() {
    let dart = shot_of(Family::Hound, &[], 50.0, 200.0);
    let turned = turns(flying(dart, &[]), HOUND_SEEK_STEPS + 10);
    let seeking = HOUND_SEEK_STEPS as usize;
    assert!(
        turned[..seeking]
            .iter()
            .all(|&t| (t - HOUND_HOMING).abs() < 1e-4),
        "{turned:?}"
    );
    assert!(turned[seeking..].iter().all(|&t| t < 1e-6), "{turned:?}");
}

#[test]
fn a_seeker_chip_keeps_turning_a_spent_dart_at_its_own_rate() {
    let chip = [Item::SeekerChip];
    let rate = Stats::from_items(&chip).mods.homing;
    let dart = shot_of(Family::Hound, &chip, 50.0, 200.0);
    let mut field = flying(dart, &chip);
    let turned = turns(field.clone(), HOUND_SEEK_STEPS + 10);
    let seeking = HOUND_SEEK_STEPS as usize;
    // During the seek the dart turns at the faster of the two ...
    let both = rate.max(HOUND_HOMING);
    assert!(turned[..seeking].iter().all(|&t| (t - both).abs() < 1e-4));
    // ... and after it at the chip's own rate alone.
    assert!(turned[seeking..].iter().all(|&t| (t - rate).abs() < 1e-4));
    run(&mut field, NOTHING, HOUND_SEEK_STEPS);
    assert!(!field.shots[0].seeking());
    assert_eq!(field.shots[0].mods.homing, rate);
}

#[test]
fn other_families_seek_for_life() {
    let chip = [Item::SeekerChip];
    let rate = Stats::from_items(&chip).mods.homing;
    for family in [Family::Fan, Family::Ray] {
        // (From the left edge: the RAY's fast bolt circles wide.)
        let shot = shot_of(family, &chip, 10.0, 200.0);
        let turned = turns(flying(shot, &chip), HOUND_SEEK_STEPS + 2);
        assert!(
            turned.iter().all(|&t| (t - rate).abs() < 1e-4),
            "{family:?} {turned:?}"
        );
    }
}

/// The family and gun level of the next ship after the one at `level`
/// holding `family` is lost at `pace`.
fn after_a_lost_ship(pace: Pace, family: Family, level: u32) -> (Family, u32) {
    let mut field = empty();
    field.set_pace(pace);
    field.lives = 9;
    field.ship.family = family;
    field.ship.level = level;
    field.ship.shield = false;
    assert_eq!(shoot_ship(&mut field), Event::ShipLost);
    (field.ship.family, field.ship.level)
}

#[test]
fn a_lost_cadet_ship_keeps_its_gun() {
    for family in Family::ALL {
        for level in 0..=MAX_LEVEL {
            let next = after_a_lost_ship(Pace::Cadet, family, level);
            assert_eq!(next, (family, level));
        }
    }
}

#[test]
fn a_lost_normal_ship_still_drops_a_level() {
    for family in Family::ALL {
        let next = after_a_lost_ship(Pace::Full, family, MAX_LEVEL);
        assert_eq!(next, (family, MAX_LEVEL - 1));
        assert_eq!(after_a_lost_ship(Pace::Full, family, 0), (family, 0));
    }
}

/// Which way a HOUND dart at (120, 250) going up turns in one step with
/// `enemies` about: negative is left, positive right.
fn dart_turns_among(enemies: &[Enemy], boss: bool) -> f32 {
    let mut field = flying(shot_of(Family::Hound, &[], 120.0, 250.0), &[]);
    field.enemies = enemies.to_vec();
    if boss {
        field.start_boss();
        let boss = field.boss.as_mut().unwrap();
        (boss.x, boss.y) = (200.0, BOSS_Y);
        field.shots[0].y = 120.0;
    }
    field.step(NOTHING);
    field.shots[0].vx
}

#[test]
fn a_hound_dart_takes_a_small_flier_over_a_nearer_gunship() {
    // A gunship 30 px off to the left, a dart 60 px off to the right.
    let gunship = tagged(Kind::Gunship, 1, 90.0, 230.0);
    let flier = tagged(Kind::Dart, 2, 180.0, 200.0);
    assert!(dart_turns_among(&[gunship, flier], false) > 0.0);
    for kind in [Kind::Turret, Kind::Layer, Kind::Freighter] {
        let heavy = tagged(kind, 1, 90.0, 230.0);
        let hunter = tagged(Kind::Hunter, 2, 180.0, 200.0);
        assert!(dart_turns_among(&[heavy, hunter], false) > 0.0, "{kind:?}");
    }
}

#[test]
fn a_hound_dart_takes_a_heavy_or_the_boss_when_nothing_small_is_near() {
    // The gunship alone, or with the small flier out of range.
    let gunship = tagged(Kind::Gunship, 1, 90.0, 230.0);
    assert!(dart_turns_among(&[gunship], false) < 0.0);
    let far = tagged(Kind::Dart, 2, 120.0 + HOMING_RANGE + 10.0, 250.0);
    assert!(dart_turns_among(&[gunship, far], false) < 0.0);
    // The boss, off to the right.
    assert!(dart_turns_among(&[], true) > 0.0);
}
