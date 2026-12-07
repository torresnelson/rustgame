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
        for (lap, stage) in (3..=RUN_STAGES)
            .map(|s| (1, s))
            .chain((1..=RUN_STAGES).map(|s| (2, s)))
        {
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
    field
        .enemies
        .push(aged(parked(Kind::Gunship, SHIP_START.0, 100.0)));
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
            assert!(
                damage > HP_UNIT && !sparked && !clinked,
                "RAY {pace:?} {lap} {stage}"
            );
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
fn a_plated_hit_clinks_at_most_once_in_clink_gap_steps() {
    let mut field = empty();
    field.stage = PLATE_FROM;
    let mut freighter = aged(parked(Kind::Freighter, 120.0, 60.0));
    freighter.hp = 1_000;
    field.enemies.push(freighter);
    field.take_sounds();
    let mut clinks = 0;
    for _ in 0..4 * CLINK_GAP {
        let from = field.sounds.len();
        field.damage(0, HP_UNIT, from);
        clinks += count(&field.take_sounds(), Sound::Clink);
        // A spark for every plated hit, where it landed.
        assert_eq!(field.plate_sparks().len(), 1);
        field.step(NOTHING);
        assert!(field.plate_sparks().is_empty(), "cleared each step");
    }
    assert_eq!(clinks, 4);
    // A hit the plate cannot eat (1 tenth) neither clinks nor sparks.
    let mut field = empty();
    field.stage = PLATE_FROM;
    field
        .enemies
        .push(aged(parked(Kind::Freighter, 120.0, 60.0)));
    field.take_sounds();
    field.damage(0, 1, 0);
    assert_eq!(count(&field.take_sounds(), Sound::Clink), 0);
    assert!(field.plate_sparks().is_empty());
}

#[test]
fn gear_is_free_at_one_power() {
    let geared = |pace: Pace, items: &[Item]| {
        let mut field = Field::new(4);
        field.set_pace(pace);
        // Past lap 1's grace (round nine: `GEAR_FREE_EARLY` before
        // sector `GEAR_EARLY_UNTIL`).
        field.stage = GEAR_EARLY_UNTIL;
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

/// The shots one volley of `family` at `level` puts on an empty field,
/// with `items` held, and the sounds.
fn volley(family: Family, level: u32, items: &[Item]) -> (Vec<Shot>, Vec<Sound>) {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.ship.family = family;
    field.ship.level = level;
    field.take_sounds();
    field.step(FIRE);
    (field.shots.clone(), field.take_sounds())
}

#[test]
fn each_family_fires_its_own_volley() {
    // The FAN: today's gun, narrowed.
    let (fan, sounds) = volley(Family::Fan, 1, &[]);
    assert_eq!(fan.len(), 3);
    assert!(
        fan.iter()
            .all(|s| s.damage == HP_UNIT && s.from == Some(Family::Fan))
    );
    assert!(!fan.iter().any(|s| s.mods.keen));
    assert_eq!(count(&sounds, Sound::Shot), 1);
    // The RAY: two long fast bolts straight up, RAY_GAP apart, piercing,
    // passing plating.
    let (ray, sounds) = volley(Family::Ray, 1, &[]);
    assert_eq!(ray.len(), 2);
    assert!((ray[1].x - ray[0].x - RAY_GAP).abs() < 1e-4);
    for bolt in &ray {
        assert_eq!(bolt.vx, 0.0);
        assert_eq!(bolt.damage, HP_UNIT * RAY_DAMAGE / 10);
        assert_eq!(bolt.mods.pierce, RAY_PIERCE);
        assert!(bolt.mods.keen);
        assert_eq!(-bolt.vy, SHOT_SPEED * RAY_SPEED);
        assert_eq!(bolt.h, SHOT_H * RAY_LENGTH);
        assert_eq!(bolt.family(), Some(Family::Ray));
    }
    let shot_sounds = (count(&sounds, Sound::Ray), count(&sounds, Sound::Shot));
    assert_eq!(shot_sounds, (1, 0));
    // The HOUND: two slower darts leaving apart, homing, x0.6 each.
    let (hound, sounds) = volley(Family::Hound, 1, &[]);
    assert_eq!(hound.len(), 2);
    let mut vx: Vec<f32> = hound.iter().map(|s| s.vx).collect();
    vx.sort_by(f32::total_cmp);
    assert_eq!(vx, [-HOUND_SPREAD, HOUND_SPREAD]);
    for dart in &hound {
        assert_eq!(dart.damage, HP_UNIT * HOUND_DAMAGE / 10);
        assert_eq!(dart.mods.homing, HOUND_HOMING);
        assert!((dart.vx.hypot(dart.vy) - SHOT_SPEED * HOUND_SPEED).abs() < 0.05);
    }
    assert_eq!(count(&sounds, Sound::Hound), 1);
    // Level 0: one shot each, the HOUND's at full damage, homing gently.
    for family in Family::ALL {
        let (shots, _) = volley(family, 0, &[]);
        assert_eq!(shots.len(), 1, "{family:?}");
        assert_eq!(shots[0].vx, 0.0, "{family:?}");
    }
    let lone = volley(Family::Hound, 0, &[]).0[0];
    assert_eq!(lone.damage, HP_UNIT * HOUND_LONE_DAMAGE / 10);
    assert_eq!(lone.damage, HP_UNIT);
    assert_eq!(lone.mods.homing, HOUND_LONE_HOMING);
}

#[test]
fn the_items_shape_each_familys_shots_within_the_caps() {
    // NEEDLE ROUNDS: the RAY's pierce adds on top of the items' cap.
    let (ray, _) = volley(Family::Ray, 1, &[Item::NeedleRounds]);
    let needle = Stats::from_items(&[Item::NeedleRounds]).mods.pierce;
    assert_eq!(ray[0].mods.pierce, needle + RAY_PIERCE);
    // SEEKER CHIP: a HOUND turns at the chip's rate when it is more,
    // never past `HOMING_MAX`.
    let (hound, _) = volley(Family::Hound, 1, &[Item::SeekerChip]);
    let chip = Stats::from_items(&[Item::SeekerChip]).mods.homing;
    assert_eq!(hound[0].mods.homing, chip.max(HOUND_HOMING));
    assert!(hound[0].mods.homing <= items::HOMING_MAX);
    // The RAY never outruns `SHOT_SPEED_MAX`.
    let fast = Stats {
        shot_speed: items::SHOT_SPEED_MAX,
        ..Stats::default()
    };
    assert_eq!(Family::Ray.gun(&fast, 1).shot_speed, items::SHOT_SPEED_MAX);
    // Wing shots stay plain, and the volley within `MAX_VOLLEY`.
    for family in Family::ALL {
        let (shots, _) = volley(family, MAX_LEVEL, &[Item::WingPods]);
        assert!(shots.len() as u32 <= items::MAX_VOLLEY, "{family:?}");
        let wings = shots.iter().filter(|s| s.from.is_none()).count();
        assert_eq!(wings as u32, Stats::from_items(&[Item::WingPods]).wings);
    }
}

#[test]
fn a_ray_shard_is_plated() {
    // SHATTER SHELLS on a RAY: the bolt passes plating and pierces, its
    // shards neither.
    let (ray, _) = volley(Family::Ray, 0, &[Item::ShatterShells]);
    let bolt = ray[0];
    assert!(bolt.mods.keen && bolt.mods.split > 0);
    let shards = bolt.fragments(1);
    assert!(!shards.is_empty());
    for shard in shards {
        assert!(!shard.mods.keen);
        assert_eq!(shard.mods.pierce, 0);
        assert_eq!(shard.family(), None);
    }
    // Another gun's shards keep the items' pierce, as before.
    let both = [Item::ShatterShells, Item::NeedleRounds];
    let (fan, _) = volley(Family::Fan, 0, &both);
    let pierce = fan[0].mods.pierce;
    assert!(pierce > 0);
    assert!(fan[0].fragments(1).iter().all(|s| s.mods.pierce == pierce));
}

#[test]
fn a_hound_dart_never_makes_a_quick_kill() {
    for family in Family::ALL {
        let mut field = empty();
        field.ship.y = QUICK_LINE;
        let mut young = parked(Kind::Gunship, 60.0, 40.0);
        young.age = QUICK_AGE - 1;
        field.enemies.push(young);
        let (shots, _) = volley(family, 0, &[]);
        assert!(field.damage_by(0, u32::MAX, 0, Some(&shots[0])));
        let quick = family != Family::Hound;
        let mul = if quick { QUICK_MUL } else { 1 };
        assert_eq!(field.score, mul * Kind::Gunship.points(), "{family:?}");
        assert_eq!(field.pops.last().unwrap().quick, quick, "{family:?}");
    }
    // Its wing, drone and fragment shots (no family) still can.
    let mut field = empty();
    field.ship.y = QUICK_LINE;
    let mut young = parked(Kind::Gunship, 60.0, 40.0);
    young.age = QUICK_AGE - 1;
    field.enemies.push(young);
    let (mut shots, _) = volley(Family::Hound, 0, &[]);
    shots[0].from = None;
    assert!(field.damage_by(0, u32::MAX, 0, Some(&shots[0])));
    assert!(field.pops.last().unwrap().quick);
}
