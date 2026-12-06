//! Round eight (`plans/claude/skyfire-round8.md`): three gun families
//! at power level 1, gun pods with fixed letters, plated heavies, and
//! the gear's free power.

use super::*;

#[test]
fn a_gun_pod_of_another_family_swaps_and_keeps_the_level() {
    let mut field = empty();
    field.collect(Pickup::Gun(Family::Ray), 0);
    assert_eq!((field.ship.family, field.ship.level), (Family::Ray, 1));
    // At the cap a swap keeps the level and pays nothing.
    field.ship.level = MAX_LEVEL;
    field.collect(Pickup::Gun(Family::Hound), 0);
    assert_eq!(
        (field.ship.family, field.ship.level, field.score),
        (Family::Hound, MAX_LEVEL, 0)
    );
    assert!(field.take_sounds().iter().all(|&s| s == Sound::PowerUp));
}

#[test]
fn a_gun_pod_of_the_held_family_at_the_cap_pays_points() {
    for family in Family::ALL {
        let mut field = empty();
        field.ship.family = family;
        field.ship.level = MAX_LEVEL;
        field.collect(Pickup::Gun(family), 0);
        assert_eq!(
            (field.ship.family, field.ship.level, field.score),
            (family, MAX_LEVEL, ITEM_POINTS)
        );
    }
}

#[test]
fn death_keeps_the_family_and_drops_a_level() {
    for family in Family::ALL {
        let mut field = empty();
        field.lives = 9;
        field.ship.family = family;
        field.ship.level = MAX_LEVEL;
        assert_eq!(shoot_ship(&mut field), Event::ShipLost);
        assert_eq!(field.ship.family, family);
        assert_eq!(field.ship.level, MAX_LEVEL - 1);
    }
}

/// The families of the gun pods in the script of lap `lap`'s sector
/// `stage` on `seed` at `pace`, in order.
fn gun_pods(seed: u64, lap: u32, stage: u32, pace: Pace) -> Vec<Family> {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    field.lap = lap;
    field.start_stage(stage);
    field
        .script
        .iter()
        .filter_map(|cue| match cue.drop {
            Some(Pickup::Gun(family)) => Some(family),
            _ => None,
        })
        .collect()
}

#[test]
fn the_first_gun_pod_of_a_run_is_the_fan() {
    use Family::{Fan, Hound, Ray};
    for pace in [Pace::Full, Pace::Cadet] {
        for seed in 1..=40 {
            // Teach: the plain upgrade first, the RAY met once early ...
            assert_eq!(gun_pods(seed, 1, 1, pace), [Fan, Ray, Fan], "seed {seed}");
            // ... then the HOUND once.
            assert_eq!(gun_pods(seed, 1, 2, pace), [Fan, Hound, Ray], "seed {seed}");
        }
    }
}

#[test]
fn every_sector_offers_each_family_from_sector_3() {
    let mut orders = std::collections::HashSet::new();
    for seed in 1..=20 {
        for (lap, stage) in (3..=RUN_STAGES).map(|s| (1, s)).chain((1..=RUN_STAGES).map(|s| (2, s))) {
            let pods = gun_pods(seed, lap, stage, Pace::Full);
            let mut sorted = pods.clone();
            sorted.sort_by_key(|f| f.letter());
            assert_eq!(
                sorted,
                [Family::Fan, Family::Hound, Family::Ray],
                "seed {seed} lap {lap} sector {stage}"
            );
            // The same seed and sector always letter the same.
            assert_eq!(gun_pods(seed, lap, stage, Pace::Full), pods);
            orders.insert(pods);
        }
    }
    // Shuffled: every order turns up.
    assert_eq!(orders.len(), 6, "{orders:?}");
}

/// What one shot of `family` at level 0 does to a parked gunship in
/// sector `stage` of lap `lap` at `pace`: the damage, whether it
/// sparked and whether it clinked.
fn hit_gunship(family: Family, lap: u32, stage: u32, pace: Pace) -> (u32, bool, bool) {
    let mut field = empty();
    field.set_pace(pace);
    field.lap = lap;
    field.stage = stage;
    field.ship.family = family;
    field.ship.invulnerable = u32::MAX;
    field.enemies.push(aged(parked(Kind::Gunship, SHIP_START.0, 100.0)));
    field.take_sounds();
    field.step(FIRE);
    for _ in 0..120 {
        let hp = field.enemies[0].hp;
        if hp < Kind::Gunship.hp() {
            let sparked = !field.plate_sparks().is_empty();
            let clinked = field.take_sounds().contains(&Sound::Clink);
            return (Kind::Gunship.hp() - hp, sparked, clinked);
        }
        field.step(NOTHING);
    }
    panic!("{family:?} never hit");
}

#[test]
fn plating_takes_five_tenths_but_not_from_a_ray() {
    let plated = (HP_UNIT - PLATE, true, true);
    let bare = (HP_UNIT, false, false);
    for pace in [Pace::Full, Pace::Cadet] {
        for (lap, stage) in [(1, 1), (1, PLATE_FROM - 1), (1, PLATE_FROM), (1, 6), (2, 1)] {
            let on = pace == Pace::Full && (lap > 1 || stage >= PLATE_FROM);
            for family in [Family::Fan, Family::Hound] {
                let want = if on { plated } else { bare };
                assert_eq!(
                    hit_gunship(family, lap, stage, pace),
                    want,
                    "{family:?} {pace:?} lap {lap} sector {stage}"
                );
            }
            let (damage, sparked, clinked) = hit_gunship(Family::Ray, lap, stage, pace);
            assert!(damage > HP_UNIT && !sparked && !clinked, "RAY {pace:?} {lap} {stage}");
        }
    }
}

#[test]
fn plating_leaves_at_least_one_tenth_and_spares_the_light_kinds() {
    let mut field = empty();
    field.stage = PLATE_FROM;
    for kind in [Kind::Gunship, Kind::Turret, Kind::Layer, Kind::Freighter] {
        field.enemies = vec![aged(parked(kind, 120.0, 60.0))];
        assert!(field.is_plated(&field.enemies[0]), "{kind:?}");
        field.damage(0, 3, 0);
        assert_eq!(field.enemies[0].hp, kind.hp() - 1, "{kind:?}");
        field.damage(0, 9, 0);
        assert_eq!(field.enemies[0].hp, kind.hp() - 1 - (9 - PLATE), "{kind:?}");
    }
    for kind in [Kind::Dart, Kind::Sweeper, Kind::Hunter] {
        field.enemies = vec![aged(parked(kind, 120.0, 60.0))];
        assert!(!field.is_plated(&field.enemies[0]), "{kind:?}");
        field.enemies[0].hp = 100;
        field.damage(0, 6, 0);
        assert_eq!(field.enemies[0].hp, 94, "{kind:?}");
    }
}


#[test]
fn gear_is_free_at_one_power() {
    let geared = |pace: Pace, items: &[Item]| {
        let mut field = Field::new(4);
        field.set_pace(pace);
        field.ship.level = MAX_LEVEL;
        for &item in items {
            field.take_item(item);
        }
        field.gear()
    };
    let one = [Item::FusionCell];
    let two = [Item::FusionCell, Item::CoolantLoop];
    let three = [Item::FusionCell, Item::CoolantLoop, Item::HeavySlugs];
    // NORMAL: the level 1 gun is free, and each item is a step.
    assert_eq!(geared(Pace::Full, &[]), 0.0);
    assert_eq!(geared(Pace::Full, &one), GEAR_STEP);
    assert_eq!(geared(Pace::Full, &two), 2.0 * GEAR_STEP);
    // CADET: three power is free.
    assert_eq!(geared(Pace::Cadet, &two), 0.0);
    assert_eq!(geared(Pace::Cadet, &three), GEAR_STEP);
}
