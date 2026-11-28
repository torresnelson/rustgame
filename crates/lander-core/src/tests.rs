use super::*;

const NONE: Controls = Controls {
    left: false,
    right: false,
    thrust: false,
};
const THRUST_ON: Controls = Controls {
    left: false,
    right: false,
    thrust: true,
};

/// A level 1 mission with the craft at `pos`, still and upright.
fn at(pos: (f32, f32)) -> Mission {
    let mut mission = Mission::new(7);
    mission.craft = Craft {
        pos: pos.into(),
        vel: Vec2::default(),
        angle: 0.0,
    };
    mission
}

/// Step with `controls` until something happens, at most `limit` steps.
fn run(mission: &mut Mission, controls: Controls, limit: u32) -> Event {
    for _ in 0..limit {
        let event = mission.step(controls);
        if event != Event::Nothing {
            return event;
        }
    }
    Event::Nothing
}

/// Flat ground at `y` across the field with one pad from `x0` to `x1`.
fn flat(x0: f32, x1: f32, y: f32) -> Terrain {
    Terrain {
        points: vec![
            Vec2::new(0.0, y),
            Vec2::new(x0, y),
            Vec2::new(x1, y),
            Vec2::new(WIDTH, y),
        ],
        pads: vec![Pad {
            x0,
            x1,
            y,
            multiplier: 2,
        }],
    }
}

/// A craft at `x` over a pad (100 to 140 at y 200), its lowest corner half
/// a pixel above it, moving at `vel` and turned to `angle`; the first step
/// touches down.
fn touchdown(x: f32, vel: (f32, f32), angle: f32) -> (Mission, Event) {
    let mut mission = at((x, 0.0));
    mission.terrain = flat(100.0, 140.0, 200.0);
    mission.craft.angle = angle;
    mission.craft.vel = vel.into();
    let lowest = mission
        .craft
        .hull()
        .iter()
        .map(|p| p.y)
        .fold(f32::MIN, f32::max);
    mission.craft.pos.y = 200.0 - 0.5 - lowest;
    let event = run(&mut mission, NONE, 5);
    (mission, event)
}

fn landed(event: Event) -> bool {
    matches!(event, Event::Landed { .. })
}

#[test]
fn gravity_pulls_the_craft_down_harder_each_level() {
    let mut mission = at((180.0, 30.0));
    run(&mut mission, NONE, 60);
    assert!((mission.craft.vel.y - 60.0 * GRAVITY).abs() < 1e-4);
    // 0.48 px per step is 29 px/s: a second of free fall is still safe,
    // a second and a half is not.
    assert!(mission.safety().vertical);
    run(&mut mission, NONE, 30);
    assert!(!mission.safety().vertical);

    assert_eq!(gravity(1), GRAVITY);
    assert!(gravity(2) > gravity(1));
    assert_eq!(gravity(50), MAX_GRAVITY);
}

#[test]
fn thrust_pushes_along_the_heading() {
    let mut mission = at((180.0, 100.0));
    mission.step(THRUST_ON);
    assert!((mission.craft.vel.y - (GRAVITY - THRUST)).abs() < 1e-6);
    assert_eq!(mission.craft.vel.x, 0.0);
    assert!(mission.thrusting);

    // Turned a quarter turn clockwise the nose points right.
    let mut mission = at((180.0, 100.0));
    mission.craft.angle = PI / 2.0;
    mission.step(THRUST_ON);
    assert!((mission.craft.vel.x - THRUST).abs() < 1e-6);
    assert!((mission.craft.vel.y - GRAVITY).abs() < 1e-6);
}

#[test]
fn thrust_drains_the_tank_and_an_empty_tank_does_nothing() {
    let mut mission = at((180.0, 100.0));
    run(&mut mission, THRUST_ON, 10);
    assert_eq!(mission.fuel, FUEL - 10);
    run(&mut mission, NONE, 10);
    assert_eq!(mission.fuel, FUEL - 10, "no burn, no use");

    mission.fuel = 0;
    let before = mission.craft.vel.y;
    mission.step(THRUST_ON);
    assert!(!mission.thrusting);
    assert!((mission.craft.vel.y - before - GRAVITY).abs() < 1e-6);
    assert_eq!(mission.fuel, 0);
}

#[test]
fn turning_keys_rotate_the_craft_and_the_angle_wraps() {
    let mut mission = at((180.0, 100.0));
    let right = Controls {
        right: true,
        ..NONE
    };
    run(&mut mission, right, 10);
    assert!((mission.craft.angle - 10.0 * ROTATE_SPEED).abs() < 1e-5);
    let both = Controls {
        left: true,
        right: true,
        thrust: false,
    };
    run(&mut mission, both, 10);
    assert!((mission.craft.angle - 10.0 * ROTATE_SPEED).abs() < 1e-5);
    assert!((wrap_angle(3.0 * PI / 2.0) + PI / 2.0).abs() < 1e-5);
    assert_eq!(wrap_angle(-PI), PI);
    // A quarter turn takes about 0.6 s.
    let quarter = (PI / 2.0 / ROTATE_SPEED).ceil();
    assert!((30.0..=40.0).contains(&quarter), "{quarter} steps");
}

#[test]
fn the_engine_sounds_every_few_steps_and_low_fuel_warns_once() {
    let mut mission = at((180.0, 100.0));
    run(&mut mission, THRUST_ON, 3 * THRUST_SOUND_STEPS);
    let sounds = mission.take_sounds();
    assert_eq!(sounds, [Sound::Thrust; 3]);
    run(&mut mission, NONE, 1);
    run(&mut mission, THRUST_ON, 1);
    assert_eq!(mission.take_sounds(), [Sound::Thrust], "a new burn sounds");

    mission.fuel = LOW_FUEL + 2;
    run(&mut mission, THRUST_ON, 10);
    let sounds = mission.take_sounds();
    let warnings = sounds.iter().filter(|&&s| s == Sound::LowFuel).count();
    assert_eq!(warnings, 1, "{sounds:?}");
}

#[test]
fn the_sides_and_the_top_stop_the_craft() {
    let mut mission = at((20.0, 40.0));
    mission.craft.vel = Vec2::new(-2.0, -2.0);
    run(&mut mission, NONE, 25);
    assert_eq!(mission.craft.pos.x, SIDE_MARGIN);
    assert_eq!(mission.craft.vel.x, 0.0);
    // Stopped at the top, then falling again from it.
    assert!((CEILING..CEILING + 1.0).contains(&mission.craft.pos.y));
    let mut mission = at((340.0, 100.0));
    mission.craft.vel = Vec2::new(2.0, 0.0);
    run(&mut mission, NONE, 30);
    assert_eq!(mission.craft.pos.x, WIDTH - SIDE_MARGIN);
}

#[test]
fn a_slow_upright_touchdown_on_a_pad_lands() {
    let (mission, event) = touchdown(120.0, (0.0, 0.3), 0.0);
    assert!(landed(event), "{event:?}");
    assert_eq!(mission.state, State::Landed(LANDED_STEPS));
    assert_eq!(mission.craft.vel, Vec2::default());
    // Just inside every limit at once, near the pad's edge.
    let near = SAFE_VY - 2.0 * GRAVITY;
    let (_, event) = touchdown(107.0, (SAFE_VX - 0.01, near), SAFE_TILT - 0.01);
    assert!(landed(event), "{event:?}");
    let (_, event) = touchdown(133.0, (-SAFE_VX + 0.01, near), -SAFE_TILT + 0.01);
    assert!(landed(event), "{event:?}");
}

#[test]
fn each_landing_limit_alone_crashes() {
    let fast_down = SAFE_VY + 0.05;
    let (mission, event) = touchdown(120.0, (0.0, fast_down), 0.0);
    assert_eq!(event, Event::Crashed, "too fast down");
    assert_eq!(mission.lives, START_CRAFT - 1);
    let (_, event) = touchdown(120.0, (SAFE_VX + 0.05, 0.3), 0.0);
    assert_eq!(event, Event::Crashed, "too fast sideways");
    let (_, event) = touchdown(120.0, (-SAFE_VX - 0.05, 0.3), 0.0);
    assert_eq!(event, Event::Crashed, "too fast sideways, leftwards");
    let (_, event) = touchdown(120.0, (0.0, 0.3), SAFE_TILT + 0.05);
    assert_eq!(event, Event::Crashed, "too tilted");
    let (_, event) = touchdown(120.0, (0.0, 0.3), -SAFE_TILT - 0.05);
    assert_eq!(event, Event::Crashed, "too tilted, leftwards");
}

#[test]
fn a_foot_off_the_pad_or_the_wrong_ground_crashes() {
    // The pad runs 100 to 140 and the feet are 6 px either side.
    let (_, event) = touchdown(98.0, (0.0, 0.3), 0.0);
    assert_eq!(event, Event::Crashed, "left foot off the pad");
    let (_, event) = touchdown(142.0, (0.0, 0.3), 0.0);
    assert_eq!(event, Event::Crashed, "right foot off the pad");
    let (_, event) = touchdown(60.0, (0.0, 0.3), 0.0);
    assert_eq!(event, Event::Crashed, "flat ground is not a pad");
    // Upside down on the pad: the nose touches.
    let (_, event) = touchdown(120.0, (0.0, 0.3), PI);
    assert_eq!(event, Event::Crashed, "nose first");
}

#[test]
fn landing_pays_the_pad_times_its_multiplier_and_level_plus_fuel() {
    let (mut mission, event) = touchdown(120.0, (0.0, 0.3), 0.0);
    let pad_points = PAD_POINTS * 2;
    let fuel_bonus = FUEL / FUEL_PER_POINT;
    assert_eq!(
        event,
        Event::Landed {
            pad_points,
            fuel_bonus
        }
    );
    assert_eq!(mission.score, pad_points + fuel_bonus);
    assert_eq!(mission.take_sounds(), [Sound::Landed]);

    let mut mission = at((0.0, 0.0));
    mission.level = 3;
    mission.fuel = 100;
    let pad = Pad {
        x0: 0.0,
        x1: 22.0,
        y: 0.0,
        multiplier: 4,
    };
    assert_eq!(
        mission.land(pad),
        Event::Landed {
            pad_points: PAD_POINTS * 4 * 3,
            fuel_bonus: 50
        }
    );
    // Narrower pads pay more.
    for pair in PAD_KINDS.windows(2) {
        assert!(pair[1].width < pair[0].width);
        assert!(pair[1].multiplier > pair[0].multiplier);
    }
}

#[test]
fn a_landing_leads_to_the_next_level_after_a_rest() {
    let (mut mission, _) = touchdown(120.0, (0.0, 0.3), 0.0);
    mission.take_sounds();
    let first = mission.terrain.clone();
    let event = run(&mut mission, NONE, LANDED_STEPS + 1);
    assert_eq!(event, Event::Level);
    assert_eq!(mission.level, 2);
    assert_eq!(mission.state, State::Flying);
    assert_eq!(mission.fuel, FUEL);
    assert_ne!(mission.terrain, first);
    assert_eq!(mission.terrain, Terrain::new(2, mission.seed));
    // Level 2 starts on the right, drifting left.
    assert_eq!(mission.craft, spawn(2));
    assert!(mission.craft.pos.x > WIDTH / 2.0 && mission.craft.vel.x < 0.0);
    assert_eq!(mission.take_sounds(), [Sound::LevelStart]);
}

#[test]
fn a_crash_retries_the_level_and_the_last_craft_ends_the_game() {
    let mut mission = Mission::new(3);
    let terrain = mission.terrain.clone();
    mission.craft.vel = Vec2::new(0.0, MAX_SPEED);
    assert_eq!(run(&mut mission, NONE, 300), Event::Crashed);
    assert_eq!(mission.lives, START_CRAFT - 1);
    assert_eq!(run(&mut mission, NONE, CRASH_STEPS + 1), Event::Retry);
    assert_eq!(mission.terrain, terrain, "the same ground again");
    assert_eq!((mission.fuel, mission.craft), (FUEL, spawn(1)));

    mission.lives = 1;
    mission.craft.vel = Vec2::new(0.0, MAX_SPEED);
    assert_eq!(run(&mut mission, NONE, 300), Event::Crashed);
    assert_eq!(mission.lives, 0);
    assert_eq!(run(&mut mission, NONE, CRASH_STEPS + 1), Event::GameOver);
    assert_eq!(mission.state, State::Over);
    assert_eq!(run(&mut mission, THRUST_ON, 10), Event::Nothing);
}

#[test]
fn readouts_show_altitude_and_the_pad_below() {
    let mut mission = at((120.0, 150.0));
    mission.terrain = flat(100.0, 140.0, 200.0);
    // The feet are 6 px under the centre.
    assert!((mission.altitude() - 44.0).abs() < 1e-4);
    assert_eq!(mission.pad_below().map(|p| p.x0), Some(100.0));
    mission.craft.pos.x = 98.0;
    assert_eq!(mission.pad_below(), None);
    mission.craft.pos.y = 250.0;
    assert_eq!(mission.altitude(), 0.0, "never negative");
}

#[test]
fn harder_levels_are_rougher_with_fewer_pads() {
    assert_eq!(pad_kinds(1).len(), 3);
    assert_eq!(pad_kinds(2).len(), 2);
    assert!(pad_kinds(9).iter().all(|kind| kind.multiplier >= 2));
    assert!(roughness(4) > roughness(1));
    assert_eq!(roughness(99), MAX_ROUGHNESS);
}

#[test]
fn terrain_is_a_jagged_line_with_flat_separate_pads() {
    for seed in 0..200 {
        for level in 1..=10 {
            let terrain = Terrain::new(level, seed);
            let points = &terrain.points;
            assert_eq!(points[0].x, 0.0);
            assert_eq!(points.last().unwrap().x, WIDTH);
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                assert!(b.x > a.x, "seed {seed} level {level}: x must grow");
                let slope = (b.y - a.y).abs() / (b.x - a.x);
                assert!(slope <= roughness(level) + 1e-3, "slope {slope}");
            }
            assert!(
                points
                    .iter()
                    .all(|p| (GROUND_TOP..=GROUND_BOTTOM).contains(&p.y))
            );
            assert_eq!(terrain.pads.len(), pad_kinds(level).len());
            for (i, pad) in terrain.pads.iter().enumerate() {
                assert!(pad.x0 >= 0.0 && pad.x1 <= WIDTH);
                let width = pad.x1 - pad.x0;
                assert!(width + 1e-3 >= 2.0 * HULL[2].0 + 10.0, "room for both feet");
                for k in 0..=10 {
                    let x = pad.x0 + width * k as f32 / 10.0;
                    assert!((terrain.ground_y(x) - pad.y).abs() < 1e-3, "flat");
                }
                if let Some(next) = terrain.pads.get(i + 1) {
                    assert!(next.x0 > pad.x1, "pads apart");
                }
            }
            assert_eq!(terrain, Terrain::new(level, seed), "same seed, same ground");
        }
    }
    assert_ne!(Terrain::new(1, 1), Terrain::new(1, 2));
}

/// A simple pilot for the tests: fly across high up to over `pad`, kill
/// the drift, then come down slower near the ground, upright at the end.
fn autopilot(mission: &Mission, pad: Pad) -> Controls {
    let craft = mission.craft;
    let dx = (pad.x0 + pad.x1) / 2.0 - craft.pos.x;
    let altitude = mission.altitude();
    let want_vx = (dx * 0.03).clamp(-0.8, 0.8);
    let over = dx.abs() < 2.0 && craft.vel.x.abs() < 0.1;
    let want_vy = if over || craft.pos.y > 60.0 && dx.abs() < 6.0 {
        (altitude * 0.012).clamp(0.2, 1.2)
    } else {
        ((60.0 - craft.pos.y) * 0.02).clamp(-0.5, 0.5)
    };
    let want_angle = if altitude < 12.0 {
        0.0
    } else {
        ((want_vx - craft.vel.x) * 0.15 / THRUST)
            .clamp(-0.5, 0.5)
            .asin()
    };
    Controls {
        left: craft.angle > want_angle + ROTATE_SPEED / 2.0,
        right: craft.angle < want_angle - ROTATE_SPEED / 2.0,
        thrust: craft.vel.y > want_vy,
    }
}

#[test]
fn every_pad_of_every_level_can_be_reached_with_the_fuel_in_the_tank() {
    for seed in 0..25 {
        for level in 1..=8 {
            let mut mission = Mission::new(seed);
            mission.start_level(level);
            mission.terrain = Terrain::new(level, seed);
            for &pad in &mission.terrain.pads.clone() {
                mission.start_level(level);
                let mut event = Event::Nothing;
                for _ in 0..3000 {
                    event = mission.step(autopilot(&mission, pad));
                    if event != Event::Nothing {
                        break;
                    }
                }
                assert!(
                    landed(event),
                    "seed {seed} level {level} pad {pad:?}: {event:?} at {:?} fuel {}",
                    mission.craft,
                    mission.fuel
                );
                mission.lives = START_CRAFT;
            }
        }
    }
}

/// How far `p` is from the ground line.
fn distance_to_ground(terrain: &Terrain, p: Vec2) -> f32 {
    terrain
        .points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let ab = b - a;
            let t = ((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / (ab.x * ab.x + ab.y * ab.y);
            (p - (a + ab * t.clamp(0.0, 1.0))).length()
        })
        .fold(f32::MAX, f32::min)
}

/// The deepest any hull corner is under the ground (its distance to the
/// ground line), or any ground corner inside the hull.
fn penetration(mission: &Mission) -> f32 {
    let terrain = &mission.terrain;
    let hull = mission.craft.hull();
    let corners = hull
        .iter()
        .filter(|p| p.y >= terrain.ground_y(p.x))
        .map(|&p| distance_to_ground(terrain, p))
        .fold(0.0, f32::max);
    let ground = terrain
        .points
        .iter()
        .map(|&p| depth_inside(&hull, p))
        .fold(f32::MIN, f32::max);
    corners.max(ground)
}

#[test]
fn the_craft_never_tunnels_into_the_ground_at_top_speed() {
    let mut throws = 0;
    for seed in 0..20 {
        for level in [1, 4, 8] {
            for i in 0..24 {
                let mut mission = Mission::new(seed);
                mission.start_level(level);
                mission.terrain = Terrain::new(level, seed);
                // Every direction from straight left to straight right
                // through straight down, spinning at random.
                let direction = PI * (i as f32 + 0.5) / 24.0;
                let x = 20.0 + (seed as f32 * 37.0 + i as f32 * 13.0) % (WIDTH - 40.0);
                mission.craft = Craft {
                    pos: Vec2::new(x, GROUND_TOP - 12.0),
                    vel: Vec2::new(direction.cos(), direction.sin()) * MAX_SPEED,
                    angle: i as f32 * 0.7,
                };
                let mut event = Event::Nothing;
                for step in 0..1200 {
                    // Spin, under power for the first second.
                    let spin = Controls {
                        right: i % 2 == 0,
                        thrust: step < 60,
                        ..NONE
                    };
                    event = mission.step(spin);
                    // A dive under power stays at the speed cap.
                    let deep = penetration(&mission);
                    assert!(
                        deep <= MAX_SUBSTEP + INSET + ROTATE_SPEED * HULL_REACH,
                        "seed {seed} level {level} throw {i}: {deep} px in"
                    );
                    if event != Event::Nothing {
                        break;
                    }
                }
                assert_ne!(event, Event::Nothing, "never touched down");
                throws += 1;
            }
        }
    }
    assert_eq!(throws, 20 * 3 * 24);
}

#[test]
fn a_sharp_peak_cannot_slip_between_the_feet() {
    // A spike 2 px wide rising 60 px: no hull corner ever goes under the
    // ground beside it, only the spike's tip enters the hull.
    let terrain = Terrain {
        points: vec![
            Vec2::new(0.0, 250.0),
            Vec2::new(179.0, 250.0),
            Vec2::new(180.0, 190.0),
            Vec2::new(181.0, 250.0),
            Vec2::new(WIDTH, 250.0),
        ],
        pads: vec![],
    };
    for vel in [(MAX_SPEED, 0.0), (0.0, MAX_SPEED), (2.0, 2.0)] {
        let mut mission = at((150.0, 160.0));
        mission.terrain = terrain.clone();
        mission.craft.pos = Vec2::new(180.0, 190.0) - Vec2::from(vel) * 12.0;
        mission.craft.vel = vel.into();
        let event = run(&mut mission, NONE, 60);
        assert_eq!(event, Event::Crashed, "{vel:?}");
        let deep = penetration(&mission);
        assert!(deep <= MAX_SUBSTEP + INSET, "{vel:?}: {deep} px in");
    }
}
