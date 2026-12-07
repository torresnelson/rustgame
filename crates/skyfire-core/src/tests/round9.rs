//! Round nine (`plans/claude/skyfire-round9.md`): the gear's grace in
//! lap 1 sectors 1 and 2, a HOUND dart's seek that runs out and takes
//! small fliers first, and CADET's kept gun.

use super::*;

/// The shots one volley of `family` at `level` puts on an empty field,
/// with `items` held.
fn volley(family: Family, level: u32, items: &[Item]) -> Vec<Shot> {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.ship.family = family;
    field.ship.level = level;
    field.step(FIRE);
    field.shots.clone()
}

#[test]
fn only_a_hound_dart_carries_a_seek() {
    for level in 0..=MAX_LEVEL {
        for dart in volley(Family::Hound, level, &[]) {
            assert_eq!(dart.seek, HOUND_SEEK_STEPS, "level {level}");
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
    field.lap = lap;
    field.stage = stage;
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
    // The grace ends with the plates and the rookie shields.
    assert_eq!(GEAR_EARLY_UNTIL, PLATE_FROM);
    assert_eq!(GEAR_EARLY_UNTIL, LAUNCH_SHIELD_UNTIL);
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
