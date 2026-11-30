//! Rules tests for rally.

use super::*;

const GAS: Controls = Controls {
    left: false,
    right: false,
    gas: true,
    brake: false,
};
const NOTHING: Controls = Controls {
    left: false,
    right: false,
    gas: false,
    brake: false,
};

/// A race with nothing appearing on its own.
fn race() -> Race {
    let mut race = Race::new(7);
    race.spawning = false;
    race
}

/// A race at speed in the middle of the straight start.
fn cruising(speed: f32) -> Race {
    let mut race = race();
    race.distance = 40.0;
    race.car.speed = speed;
    race.car.x = race.road.at(race.distance).centre;
    race
}

/// A car `ahead` of the player's (behind when negative), in `lane`.
fn put(race: &mut Race, kind: Kind, ahead: f32, lane: usize) {
    let s = race.distance + ahead;
    race.traffic.push(Traffic::new(kind, s, lane, 1_000));
}

/// Steps until something other than nothing happens (at most `most`).
fn until(race: &mut Race, controls: Controls, most: u32) -> Event {
    for _ in 0..most {
        let event = race.step(controls);
        if event != Event::Nothing {
            return event;
        }
    }
    Event::Nothing
}

/// Put the car where it is safe: the middle, or left of an island near.
fn on_road(race: &mut Race) {
    let s = race.distance;
    let island = [-12.0, 0.0, 12.0]
        .iter()
        .any(|d| race.road.at(s + d).island > 0.0);
    let seg = race.road.at(s);
    race.car.x = if island { seg.lane_x(-0.5) } else { seg.centre };
}

/// The road's segments from the start to `s`, for a seed.
fn segments(seed: u64, s: f32) -> Vec<Segment> {
    let mut road = Road::new(seed);
    road.extend_to(s);
    road.segments().map(|(_, seg)| seg).collect()
}

#[test]
fn the_road_stays_within_its_width_and_curve_limits_and_is_continuous() {
    let (mut bridges, mut islands) = (0, 0);
    for seed in 0..40 {
        let segs = segments(seed, 5.0 * STAGE_LENGTH);
        let mut drift: f32 = 0.0;
        for (i, pair) in segs.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let at = format!("seed {seed} segment {i}: {a:?} {b:?}");
            assert!((MIN_HALF..=MAX_HALF).contains(&b.half), "{at}");
            assert!(b.centre - b.half >= MARGIN - 1e-3, "{at}");
            assert!(b.centre + b.half <= WIDTH - MARGIN + 1e-3, "{at}");
            assert!((b.half - a.half).abs() <= WIDEN + 1e-4, "{at}");
            let d = b.centre - a.centre;
            assert!(d.abs() <= MAX_DRIFT + 1e-4, "slope, {at}");
            assert!((d - drift).abs() <= DRIFT_ACCEL + 1e-4, "curve, {at}");
            drift = d;
            assert!((0.0..=ISLAND_HALF).contains(&b.island), "{at}");
            assert!((b.island - a.island).abs() <= ISLAND_GROW + 1e-4, "{at}");
            if b.island > 0.0 {
                assert!(b.half >= ISLAND_ROAD_HALF, "island on a narrow road, {at}");
                assert!(!b.bridge, "{at}");
                islands += 1;
            }
            if a.bridge && b.bridge {
                assert_eq!(
                    (a.centre, a.half),
                    (b.centre, b.half),
                    "bridges are straight"
                );
                bridges += 1;
            }
        }
        // The start line is straight and in the middle.
        assert!(
            segs[..START_SEGS as usize - 2]
                .iter()
                .all(|s| s.centre == WIDTH / 2.0)
        );
    }
    assert!(bridges > 1000 && islands > 1000, "{bridges} {islands}");
}

#[test]
fn the_road_between_segments_is_continuous() {
    let mut road = Road::new(3);
    road.extend_to(3.0 * STAGE_LENGTH);
    let mut last = road.at(0.0);
    for i in 1..(3.0 * STAGE_LENGTH) as i32 {
        let now = road.at(i as f32);
        assert!(
            (now.centre - last.centre).abs() <= MAX_DRIFT / SEG + 1e-3,
            "{i}"
        );
        assert!((now.half - last.half).abs() <= WIDEN / SEG + 1e-3, "{i}");
        last = now;
    }
    // Pruning keeps what is ahead the same.
    let ahead = road.at(2.0 * STAGE_LENGTH);
    road.prune(STAGE_LENGTH);
    assert_eq!(road.at(2.0 * STAGE_LENGTH), ahead);
    assert!(road.segments().next().unwrap().0 >= STAGE_LENGTH - SEG);
}

#[test]
fn every_lane_is_on_the_asphalt_with_room_between_lanes() {
    for seed in 0..10 {
        for seg in segments(seed, 3.0 * STAGE_LENGTH) {
            let mut last = f32::MIN;
            for u in LANE_U {
                let x = seg.lane_x(u);
                for w in [CAR_W, TRUCK_W] {
                    for edge in [x - w / 2.0 + 0.01, x, x + w / 2.0 - 0.01] {
                        assert_eq!(seg.surface(edge), Surface::Asphalt, "{seg:?} {u}");
                    }
                }
                // Two lanes side by side leave the cars apart.
                assert!(x - last > TRUCK_W, "{seg:?} {u}");
                last = x;
            }
        }
    }
}

#[test]
fn surfaces_go_asphalt_verge_barrier_out_from_the_middle() {
    let seg = Segment {
        centre: 120.0,
        half: 70.0,
        island: 16.0,
        bridge: false,
    };
    assert_eq!(seg.surface(120.0), Surface::Barrier, "island core");
    assert_eq!(seg.surface(120.0 + 14.0), Surface::Verge, "island grass");
    assert_eq!(seg.surface(120.0 + 40.0), Surface::Asphalt);
    assert_eq!(seg.surface(120.0 - 75.0), Surface::Verge);
    assert_eq!(seg.surface(120.0 - 83.0), Surface::Barrier);
    let bridge = Segment {
        island: 0.0,
        bridge: true,
        ..seg
    };
    assert_eq!(bridge.surface(120.0), Surface::Asphalt);
    assert_eq!(bridge.surface(120.0 + 71.0), Surface::Barrier, "railing");
}

#[test]
fn the_car_cannot_pass_through_traffic_at_top_speed() {
    // Every offset of a truck ahead, the car at top speed.
    for i in 0..200 {
        let mut race = cruising(MAX_SPEED);
        race.car.x = race.road.at(race.distance).lane_x(LANE_U[1]);
        put(&mut race, Kind::Truck, 30.0 + i as f32 * 0.37, 1);
        assert_eq!(until(&mut race, GAS, 200), Event::Crashed, "offset {i}");
    }
    // A racer from behind on a stopped car, every offset.
    for i in 0..200 {
        let mut race = cruising(0.0);
        race.car.x = race.road.at(race.distance).lane_x(LANE_U[2]);
        put(&mut race, Kind::Racer, -20.0 - i as f32 * 0.29, 2);
        let brake = Controls {
            brake: true,
            ..NOTHING
        };
        assert_eq!(until(&mut race, brake, 200), Event::Crashed, "offset {i}");
    }
    // Steering hard into a car alongside.
    for i in 0..40 {
        let mut race = cruising(3.0);
        race.car.x = race.road.at(race.distance).lane_x(LANE_U[0]) - i as f32 * 0.25;
        put(&mut race, Kind::Car, 6.0, 1);
        let right = Controls {
            right: true,
            gas: true,
            ..NOTHING
        };
        assert_eq!(until(&mut race, right, 60), Event::Crashed, "offset {i}");
    }
}

#[test]
fn off_the_road_the_car_slows_sharply_and_on_it_keeps_its_speed() {
    let mut race = cruising(MAX_SPEED);
    for _ in 0..20 {
        race.step(GAS);
    }
    assert_eq!(race.car.speed, MAX_SPEED);
    assert!(!race.car.offroad);
    let seg = race.road.at(race.distance);
    race.car.x = seg.centre + seg.half + 6.0;
    race.step(GAS);
    assert!(race.car.offroad);
    // From top speed to the verge's in under 0.3 s.
    for _ in 0..17 {
        race.step(GAS);
    }
    assert!(race.car.speed <= OFFROAD_SPEED + 1e-4, "{}", race.car.speed);
    assert_eq!(race.state, State::Running, "the verge is not a crash");
    // Back on the road it speeds up again.
    race.car.x = race.road.at(race.distance).centre;
    for _ in 0..20 {
        race.step(GAS);
    }
    assert!(race.car.speed > OFFROAD_SPEED + 0.5);
}

#[test]
fn a_barrier_crashes_and_a_new_car_passes_through_traffic_for_a_while() {
    let mut race = cruising(4.0);
    let seg = race.road.at(race.distance);
    race.car.x = seg.centre - seg.half - VERGE - 2.0;
    race.take_sounds();
    assert_eq!(race.step(GAS), Event::Crashed);
    assert_eq!(race.lives, LIVES - 1);
    assert!(!race.clean);
    assert!(race.take_sounds().contains(&Sound::Crash));
    assert!(matches!(race.state, State::Down(_, Cause::Crash)));
    let distance = race.distance;
    assert_eq!(until(&mut race, GAS, CRASH_STEPS + 2), Event::Respawned);
    assert_eq!(race.distance, distance, "nothing moves during a crash");
    assert_eq!(race.state, State::Running);
    assert_eq!(race.car.speed, RESPAWN_SPEED);
    assert_eq!(race.car.x, race.road.at(race.distance).centre);
    assert_eq!(race.car.invulnerable, INVULNERABLE_STEPS);
    // Through a car while invulnerable.
    put(&mut race, Kind::Car, 8.0, 1);
    race.traffic[0].lane = 1;
    race.car.x = race.traffic[0].x(&race.road);
    let mut steps = 0;
    while race.car.invulnerable > 0 {
        assert_eq!(race.step(NOTHING), Event::Nothing);
        race.car.x = race.traffic[0].x(&race.road);
        race.traffic[0].s = race.distance;
        steps += 1;
    }
    assert_eq!(steps, INVULNERABLE_STEPS);
    assert_eq!(race.step(NOTHING), Event::Crashed, "then it hits");
}

#[test]
fn a_new_car_starts_left_of_an_island_ahead() {
    for seed in 0..60 {
        let mut road = Road::new(seed);
        road.extend_to(4.0 * STAGE_LENGTH);
        let Some((s, _)) = road.segments().find(|(_, seg)| seg.island > 0.0) else {
            continue;
        };
        let mut race = race();
        race.road = road;
        race.distance = s - 100.0;
        race.car.speed = 2.0;
        race.lives = 2;
        race.crash();
        assert_eq!(race.step(NOTHING), Event::Crashed);
        assert_eq!(until(&mut race, NOTHING, CRASH_STEPS + 2), Event::Respawned);
        let seg = race.road.at(race.distance);
        assert_eq!(race.car.x, seg.lane_x(-0.5));
        // Driving straight on misses the island's core.
        race.car.invulnerable = 1_000;
        for _ in 0..60 {
            race.car.x = race.road.at(race.distance).lane_x(-0.5);
            assert_eq!(race.step(GAS), Event::Nothing, "seed {seed}");
        }
        return;
    }
    panic!("no island in 60 seeds");
}

#[test]
fn the_last_car_lost_ends_the_run() {
    let mut race = cruising(4.0);
    race.lives = 1;
    let seg = race.road.at(race.distance);
    race.car.x = seg.centre + seg.half + VERGE + 2.0;
    assert_eq!(race.step(GAS), Event::Crashed);
    assert_eq!(race.lives, 0);
    assert_eq!(until(&mut race, GAS, CRASH_STEPS + 2), Event::Over);
    assert_eq!(race.state, State::Over);
    assert_eq!(race.step(GAS), Event::Nothing);
}

#[test]
fn fuel_drains_with_distance_and_more_when_fast() {
    let per_px = |speed: f32| {
        let mut race = cruising(speed);
        let (fuel, distance) = (race.fuel, race.distance);
        for _ in 0..100 {
            race.car.speed = speed;
            race.step(NOTHING);
        }
        (fuel - race.fuel) / (race.distance - distance)
    };
    let (slow, fast) = (per_px(2.0), per_px(MAX_SPEED));
    assert!((fast - (FUEL_PER_PX + FUEL_FAST)).abs() < 1e-4, "{fast}");
    assert!(slow < fast);
    // A full tank lasts about 16 700 px at top speed.
    assert!(((FUEL_MAX / fast) - 16_700.0).abs() < 200.0);
    // Standing still burns nothing.
    let mut race = cruising(0.0);
    race.step(NOTHING);
    assert_eq!(race.fuel, FUEL_MAX);
}

#[test]
fn a_fuel_can_refills_up_to_full_and_scores() {
    let mut race = cruising(3.0);
    race.fuel = 50.0;
    let x = race.car.x;
    let s = race.distance + 20.0;
    let u = (x - race.road.at(s).centre) / 1000.0;
    race.items.push(Item {
        kind: ItemKind::Fuel,
        s,
        u,
        used: false,
    });
    race.take_sounds();
    for _ in 0..10 {
        race.step(NOTHING);
    }
    assert!(race.fuel > 50.0 + FUEL_CAN - 1.0, "{}", race.fuel);
    assert_eq!((race.cans, race.bonus), (1, CAN_POINTS));
    assert!(race.items.is_empty());
    assert!(race.take_sounds().contains(&Sound::Fuel));
    // Never past full.
    race.items.push(Item {
        kind: ItemKind::Fuel,
        s: race.distance + 10.0,
        u: 0.0,
        used: false,
    });
    race.car.x = race.road.at(race.distance).centre;
    for _ in 0..10 {
        race.step(NOTHING);
    }
    assert_eq!(race.fuel, FUEL_MAX.min(race.fuel));
    assert!(race.fuel <= FUEL_MAX);
}

#[test]
fn an_empty_tank_coasts_to_a_stop_and_ends_the_run_unless_a_can_comes() {
    let mut race = cruising(MAX_SPEED);
    race.fuel = 0.01;
    race.take_sounds();
    assert_eq!(race.step(GAS), Event::OutOfFuel);
    assert!(race.take_sounds().contains(&Sound::Dry));
    let speed = race.car.speed;
    race.step(GAS);
    assert!(race.car.speed < speed, "the gas does nothing");
    let mut over = false;
    for _ in 0..1_000 {
        on_road(&mut race);
        if race.step(GAS) == Event::Over {
            over = true;
            break;
        }
    }
    assert!(over);
    assert!(race.distance > 500.0, "it coasted a while");

    // A can in the way while coasting saves the run.
    let mut race = cruising(MAX_SPEED);
    race.fuel = 0.01;
    race.items.push(Item {
        kind: ItemKind::Fuel,
        s: race.distance + 200.0,
        u: 0.0,
        used: false,
    });
    for _ in 0..100 {
        on_road(&mut race);
        race.step(GAS);
    }
    assert!(race.fuel > 20.0);
    assert_eq!(race.state, State::Running);
}

#[test]
fn low_fuel_beeps_on_crossing_then_now_and_then() {
    let mut race = cruising(MAX_SPEED);
    race.fuel = LOW_FUEL + 0.01;
    race.take_sounds();
    let mut beeps = 0;
    for _ in 0..LOW_FUEL_EVERY * 3 {
        on_road(&mut race);
        race.step(GAS);
        beeps += race
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::LowFuel)
            .count();
    }
    assert!((3..=4).contains(&beeps), "{beeps}");
}

#[test]
fn oil_skids_the_car_sideways_with_no_steering() {
    let mut race = cruising(4.0);
    let x = race.car.x;
    race.items.push(Item {
        kind: ItemKind::Oil,
        s: race.distance + 12.0,
        u: (x - 7.0 - race.road.at(race.distance + 12.0).centre) / 49.0,
        used: false,
    });
    race.take_sounds();
    let left = Controls { left: true, ..GAS };
    for _ in 0..4 {
        race.step(left);
    }
    assert!(race.car.skid > 0);
    assert!(race.take_sounds().contains(&Sound::Skid));
    let skidding = race.car.x;
    for _ in 0..20 {
        race.step(left);
    }
    assert!(
        race.car.x > skidding + 10.0,
        "drifts right whatever is held"
    );
    assert!(race.items[0].used, "a slick skids once");
    // Invulnerable cars do not skid.
    let mut race = cruising(4.0);
    race.car.invulnerable = 100;
    race.items.push(Item {
        kind: ItemKind::Oil,
        s: race.distance + 12.0,
        u: 0.0,
        used: false,
    });
    for _ in 0..10 {
        race.step(GAS);
    }
    assert_eq!(race.car.skid, 0);
}

#[test]
fn steering_has_inertia_and_needs_speed() {
    let mut race = cruising(4.0);
    let right = Controls { right: true, ..GAS };
    race.step(right);
    assert!((race.car.vx - STEER_ACCEL).abs() < 1e-5, "builds up");
    for _ in 0..20 {
        race.step(right);
    }
    assert_eq!(race.car.vx, MAX_STEER);
    race.step(GAS);
    assert!(race.car.vx > 0.0 && race.car.vx < MAX_STEER, "slides on");
    let mut stopped = cruising(0.0);
    stopped.step(Controls {
        right: true,
        ..NOTHING
    });
    assert_eq!(stopped.car.vx, 0.0, "no steering standing still");
}

/// Drive a race with an autopilot that stays in the middle and never
/// crashes into traffic, checking `each` every step.
fn autopilot(seed: u64, stage: u32, steps: u32, mut each: impl FnMut(&Race)) {
    let mut race = Race::new(seed);
    race.stage = stage;
    for _ in 0..steps {
        // Under a racer's speed, so racers come too.
        race.car.speed = race.car.speed.min(4.0);
        race.car.invulnerable = 1_000;
        race.fuel = FUEL_MAX;
        on_road(&mut race);
        race.car.skid = 0;
        race.step(GAS);
        assert_eq!(race.state, State::Running, "seed {seed}");
        each(&race);
    }
}

#[test]
fn traffic_never_holds_every_lane_and_never_overlaps() {
    for seed in 0..24 {
        let stage = 1 + seed as u32 % 9;
        autopilot(seed, stage, 4_000, |race| {
            assert!(!every_lane_held(&race.traffic), "seed {seed}");
            for (i, a) in race.traffic.iter().enumerate() {
                for b in &race.traffic[i + 1..] {
                    let (ba, bb) = (a.bounds(&race.road), b.bounds(&race.road));
                    assert!(!ba.overlaps(&bb), "seed {seed}: {a:?} {b:?}");
                }
            }
        });
    }
}

#[test]
fn traffic_comes_in_every_kind_within_its_caps() {
    let mut seen = [false; 4];
    let kinds = [Kind::Car, Kind::Truck, Kind::Changer, Kind::Racer];
    for (seed, stage) in [(1, 1), (2, 4), (3, 9)] {
        let mut race_stage = stage;
        autopilot(seed, stage, 6_000, |race| {
            race_stage = race.stage;
            let (total, caps) = Race::caps(race.stage);
            assert!(race.traffic.len() <= total);
            for (i, kind) in kinds.iter().enumerate() {
                let count = race.traffic.iter().filter(|c| c.kind == *kind).count();
                assert!(count <= caps[i], "{kind:?} {count}");
                seen[i] |= count > 0;
            }
        });
        assert!(race_stage >= stage);
    }
    assert_eq!(seen, [true; 4]);
    // Later stages allow more.
    assert!(Race::caps(9).0 > Race::caps(1).0);
    assert!(Race::caps(4).1[3] > Race::caps(1).1[3]);
}

#[test]
fn changers_blink_before_they_move_and_stay_on_their_side() {
    let mut race = cruising(0.0);
    put(&mut race, Kind::Changer, 100.0, 2);
    race.traffic[0].change = Change::Cruise(1);
    race.step(NOTHING);
    assert_eq!(race.traffic[0].change, Change::Blink(BLINK_STEPS));
    assert_eq!(race.traffic[0].to, 3, "its own side");
    assert!(race.traffic[0].blinking());
    let u = race.traffic[0].u();
    for _ in 0..BLINK_STEPS - 1 {
        race.step(NOTHING);
        assert_eq!(race.traffic[0].u(), u, "no move while blinking");
    }
    for _ in 0..CHANGE_STEPS + 1 {
        race.step(NOTHING);
    }
    assert_eq!(race.traffic[0].lane, 3);
    assert_eq!(race.traffic[0].u(), LANE_U[3]);
    assert!(matches!(race.traffic[0].change, Change::Cruise(_)));
}

#[test]
fn a_changer_waits_when_its_new_lane_is_taken() {
    let mut race = cruising(0.0);
    put(&mut race, Kind::Changer, 100.0, 0);
    put(&mut race, Kind::Truck, 110.0, 1);
    race.traffic[0].change = Change::Cruise(1);
    race.step(NOTHING);
    assert!(matches!(race.traffic[0].change, Change::Cruise(_)));
    assert_eq!(race.traffic[0].to, 0);
}

#[test]
fn a_racer_is_warned_at_the_bottom_until_it_shows() {
    let mut race = cruising(2.0);
    put(&mut race, Kind::Racer, -BEHIND - RACER_LEAD, 1);
    assert_eq!(race.warnings().count(), 1);
    for _ in 0..40 {
        race.car.speed = 2.0;
        race.step(NOTHING);
    }
    assert_eq!(race.warnings().count(), 0, "now on the field");
    assert!(race.traffic[0].passed, "racers are not overtakes");
}

#[test]
fn overtaking_scores_each_car_once() {
    let mut race = cruising(MAX_SPEED);
    put(&mut race, Kind::Truck, 60.0, 0);
    race.take_sounds();
    for _ in 0..60 {
        race.step(GAS);
    }
    assert_eq!((race.overtakes, race.bonus), (1, OVERTAKE_POINTS));
    let sounds = race.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::Overtake).count(), 1);
}

#[test]
fn the_engine_hums_by_speed_at_most_every_few_steps_and_gears_change() {
    let mut race = cruising(0.0);
    race.take_sounds();
    let mut hums = Vec::new();
    let mut gears = 0;
    for _ in 0..120 {
        race.step(GAS);
        for sound in race.take_sounds() {
            match sound {
                Sound::Engine(band) => hums.push(band),
                Sound::Gear => gears += 1,
                _ => {}
            }
        }
    }
    assert!(hums.len() as u64 <= 120 / ENGINE_EVERY);
    assert!(hums.len() >= 10);
    assert!(hums.windows(2).all(|w| w[0] <= w[1]), "{hums:?}");
    assert_eq!(*hums.last().unwrap(), 3);
    assert_eq!(gears, GEARS.len());
}

#[test]
fn checkpoints_pay_a_bonus_and_the_next_stage_starts() {
    let mut race = cruising(MAX_SPEED);
    race.distance = STAGE_LENGTH - 3.0;
    race.road.extend_to(STAGE_LENGTH + 1000.0);
    on_road(&mut race);
    race.take_sounds();
    let event = race.step(GAS);
    let bonus = CHECKPOINT_BONUS + CLEAN_BONUS;
    assert_eq!(event, Event::Checkpoint { bonus, clean: true });
    assert_eq!((race.stage, race.theme()), (2, Theme::Desert));
    assert_eq!(race.bonus, bonus);
    assert!(race.take_sounds().contains(&Sound::Checkpoint));
    let mut started = None;
    for _ in 0..STAGE_DELAY + 1 {
        on_road(&mut race);
        match race.step(GAS) {
            Event::Nothing => {}
            other => started = Some(other),
        }
    }
    assert_eq!(started, Some(Event::StageStart(2)));
    assert!(race.take_sounds().contains(&Sound::Stage));

    // A crash in the stage: no clean bonus, and stage 2 pays double.
    race.clean = false;
    race.distance = 2.0 * STAGE_LENGTH - 1.0;
    race.road.extend_to(2.0 * STAGE_LENGTH + 1000.0);
    on_road(&mut race);
    let event = race.step(GAS);
    assert_eq!(
        event,
        Event::Checkpoint {
            bonus: 2 * CHECKPOINT_BONUS,
            clean: false
        }
    );
    assert_eq!(race.theme(), Theme::Night);
    assert_eq!(Theme::of_stage(4), Theme::Country, "round again");
}

#[test]
fn several_events_in_one_step_come_out_one_a_step() {
    let mut race = cruising(MAX_SPEED);
    race.bonus = EXTRA_LIFE_EVERY - 3_000;
    race.distance = STAGE_LENGTH - 3.0;
    race.road.extend_to(STAGE_LENGTH + 1000.0);
    on_road(&mut race);
    assert!(matches!(race.step(GAS), Event::Checkpoint { .. }));
    assert_eq!(race.step(GAS), Event::ExtraLife);
    assert_eq!(race.lives, LIVES + 1);
}

#[test]
fn difficulty_grows_with_the_stage_up_to_a_cap() {
    assert_eq!(difficulty(1), 0.0);
    assert!(difficulty(3) > difficulty(2));
    assert_eq!(difficulty(HARDEST_STAGE), 1.0);
    assert_eq!(difficulty(HARDEST_STAGE + 20), 1.0);
    assert_eq!(stage_at(0.0), 1);
    assert_eq!(stage_at(STAGE_LENGTH), 2);
}

/// A race driven by a scripted wobble, as a fingerprint of its state.
fn fingerprint(seed: u64) -> String {
    let mut race = Race::new(seed);
    let mut log = String::new();
    for i in 0..3_000u32 {
        let seg = race.road.at(race.distance + 30.0);
        let controls = Controls {
            left: race.car.x > seg.lane_x(0.25) + 4.0,
            right: race.car.x < seg.lane_x(0.25) - 4.0,
            gas: i % 7 != 0,
            brake: false,
        };
        race.step(controls);
        if i % 100 == 0 {
            log += &format!(
                "{:.3} {:.3} {} {} {:.3} {:?};",
                race.distance,
                race.car.x,
                race.traffic.len(),
                race.items.len(),
                race.fuel,
                race.state
            );
        }
    }
    log + &race.score().to_string()
}

#[test]
fn a_seed_and_the_same_inputs_make_the_same_race() {
    assert_eq!(fingerprint(5), fingerprint(5));
    assert_ne!(fingerprint(5), fingerprint(6));
    assert_eq!(Road::new(9).at(3000.0), Road::new(9).at(3000.0));
}
