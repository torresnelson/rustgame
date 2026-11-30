//! Rules tests for shield.

use super::*;

/// The two sky heights the game makes fields with.
const LANDSCAPE: f32 = 240.0;
const PORTRAIT: f32 = 336.0;
/// The last wave the plans are checked to: past every cap.
const LAST_WAVE: u32 = 16;

/// A field in the first wave with nothing in the sky or still to come.
fn quiet(height: f32) -> Field {
    let mut field = Field::new(7, height);
    field.plan.clear();
    field.take_sounds();
    field
}

/// A warhead at `pos` falling at `vel`, aimed at the ground under it.
fn warhead(id: u32, pos: Vec2, vel: Vec2) -> Threat {
    Threat {
        id,
        kind: Kind::Warhead,
        start: pos,
        prev: pos,
        pos,
        vel,
        target: Vec2::new(pos.x, LANDSCAPE - GROUND_DEPTH - TARGET_HEIGHT),
        split_y: 0.0,
        children: 0,
        timer: 0,
    }
}

/// A blast of `kind` at `pos`, `age` steps old.
fn blast(pos: Vec2, kind: BlastKind, age: u32) -> Blast {
    Blast { pos, kind, age }
}

fn run(field: &mut Field, steps: u32) -> Vec<Event> {
    (0..steps).map(|_| field.step()).collect()
}

fn alive(field: &Field, id: u32) -> bool {
    field.threats.iter().any(|t| t.id == id)
}

#[test]
fn the_nearest_battery_with_bolts_fires() {
    let mut field = quiet(LANDSCAPE);
    assert_eq!(field.fire(Vec2::new(10.0, 50.0), None), Some(0));
    assert_eq!(field.fire(Vec2::new(150.0, 100.0), None), Some(1));
    assert_eq!(field.fire(Vec2::new(310.0, 20.0), None), Some(2));
    // Between two batteries the closer launch point wins.
    assert_eq!(field.fire(Vec2::new(100.0, 100.0), None), Some(1));
    assert_eq!(field.fire(Vec2::new(85.0, 100.0), None), Some(0));
    assert_eq!(field.batteries.map(|b| b.ammo), [8, 8, 9]);
    assert_eq!(
        field.take_sounds(),
        [Sound::Launch; 5],
        "a launch sound each"
    );
}

#[test]
fn an_empty_or_lost_battery_falls_back_to_the_next_nearest() {
    let mut field = quiet(LANDSCAPE);
    let left = Vec2::new(5.0, 100.0);
    field.batteries[0].ammo = 0;
    assert_eq!(field.fire(left, None), Some(1), "empty: the centre fires");
    field.batteries[1] = Battery::LOST;
    assert_eq!(field.fire(left, None), Some(2), "lost too: the right");
    field.batteries[2].ammo = 0;
    field.take_sounds();
    assert_eq!(field.fire(left, None), None, "none ready");
    assert_eq!(field.take_sounds(), [Sound::Empty]);
    assert_eq!(field.bolts.len(), 2);
}

#[test]
fn a_chosen_battery_fires_even_when_far_and_clicks_when_empty() {
    let mut field = quiet(LANDSCAPE);
    let aim = Vec2::new(5.0, 100.0);
    assert_eq!(field.fire(aim, Some(2)), Some(2));
    field.batteries[1].ammo = 0;
    field.take_sounds();
    assert_eq!(field.fire(aim, Some(1)), None, "no fallback when chosen");
    assert_eq!(field.take_sounds(), [Sound::Empty]);
    field.batteries[0] = Battery::LOST;
    assert_eq!(field.fire(aim, Some(0)), None);
    assert_eq!(field.fire(aim, Some(7)), None, "no such battery");
    assert_eq!(field.bolts.len(), 1);
}

#[test]
fn nothing_fires_between_waves() {
    let mut field = quiet(LANDSCAPE);
    field.stage = Stage::Tally;
    assert_eq!(field.fire(Vec2::new(100.0, 100.0), None), None);
    assert!(field.take_sounds().is_empty() && field.bolts.is_empty());
}

#[test]
fn aim_points_stay_on_the_field_above_the_cities() {
    for height in [LANDSCAPE, PORTRAIT] {
        let field = quiet(height);
        let low = field.clamp_aim(Vec2::new(-20.0, height));
        assert_eq!(low, Vec2::new(0.0, field.max_aim_y()));
        assert!(field.max_aim_y() < field.ground_y() - 14.0, "above a city");
        let high = field.clamp_aim(Vec2::new(500.0, -3.0));
        assert_eq!(high, Vec2::new(WIDTH, 0.0));
    }
}

#[test]
fn a_bolt_flies_to_its_point_and_opens_a_shield_there() {
    let mut field = quiet(LANDSCAPE);
    let aim = Vec2::new(160.0, 40.0);
    field.fire(aim, None);
    let from = field.launch_point(1);
    let steps = (from.distance(aim) / BOLT_SPEED).ceil() as u32;
    run(&mut field, steps - 1);
    assert_eq!(field.bolts.len(), 1, "still flying");
    assert!(field.blasts.is_empty());
    field.step();
    assert!(field.bolts.is_empty());
    assert_eq!(field.blasts.len(), 1);
    assert_eq!(field.blasts[0].pos, aim);
    assert_eq!(field.blasts[0].kind, BlastKind::Shield);
    assert!(field.take_sounds().contains(&Sound::Burst));
}

#[test]
fn a_shield_grows_holds_shrinks_and_ends() {
    let mut shield = blast(Vec2::new(100.0, 100.0), BlastKind::Shield, 0);
    let mut radii = Vec::new();
    while !shield.done() {
        radii.push(shield.radius());
        shield.age += 1;
    }
    assert_eq!(radii.len() as u32, SHIELD.steps());
    let grow = SHIELD.grow as usize;
    let hold = SHIELD.hold as usize;
    assert_eq!(radii[0], 0.0);
    assert!(radii[..=grow].windows(2).all(|w| w[1] > w[0]), "grows");
    assert!(radii[grow..grow + hold].iter().all(|&r| r == SHIELD.radius));
    assert!(
        radii[grow + hold..].windows(2).all(|w| w[1] < w[0]),
        "shrinks"
    );
    assert!(*radii.last().unwrap() < 2.0);
    for kind in [BlastKind::Spark, BlastKind::Impact] {
        let mut b = blast(Vec2::default(), kind, 0);
        let widest = (0..b.shape().steps())
            .map(|age| {
                b.age = age;
                b.radius()
            })
            .fold(0.0, f32::max);
        assert_eq!(widest, b.shape().radius);
    }
}

#[test]
fn a_warhead_touching_a_shield_is_destroyed_and_sparks() {
    let mut field = quiet(LANDSCAPE);
    let pos = Vec2::new(100.0, 100.0);
    field
        .blasts
        .push(blast(pos, BlastKind::Shield, SHIELD.grow));
    let edge = SHIELD.radius + WARHEAD_RADIUS - 0.5;
    field.threats = vec![
        warhead(1, Vec2::new(100.0 + edge, 100.0), Vec2::new(0.0, 0.1)),
        warhead(2, Vec2::new(100.0 + edge + 6.0, 100.0), Vec2::new(0.0, 0.1)),
    ];
    field.step();
    assert!(!alive(&field, 1), "inside the rim");
    assert!(alive(&field, 2), "out of reach");
    assert_eq!(field.score, Kind::Warhead.points());
    let spark = field.blasts.iter().find(|b| b.kind == BlastKind::Spark);
    assert!(spark.is_some(), "a spark where it was");
    assert!(field.take_sounds().contains(&Sound::Destroyed));
}

#[test]
fn an_impact_on_the_ground_destroys_nothing_in_the_sky() {
    let mut field = quiet(LANDSCAPE);
    let pos = Vec2::new(100.0, 150.0);
    field
        .blasts
        .push(blast(pos, BlastKind::Impact, IMPACT.grow));
    field.threats = vec![warhead(1, pos, Vec2::new(0.0, 0.1))];
    field.step();
    assert!(alive(&field, 1));
}

#[test]
fn sparks_set_off_chains() {
    let mut field = quiet(LANDSCAPE);
    // A row of slow warheads 12 px apart: a shield catches the first, and
    // each spark (11 px, plus the warhead's own 1.5) catches the next.
    field.threats = (0..4)
        .map(|i| {
            let pos = Vec2::new(60.0 + i as f32 * 12.0, 100.0);
            warhead(i + 1, pos, Vec2::new(0.0, 0.05))
        })
        .collect();
    field.blasts.push(blast(
        Vec2::new(44.0, 100.0),
        BlastKind::Shield,
        SHIELD.grow,
    ));
    let mut gone = Vec::new();
    for _ in 0..60 {
        field.step();
        for id in 1..=4 {
            if !alive(&field, id) && !gone.contains(&id) {
                gone.push(id);
            }
        }
    }
    assert_eq!(gone, [1, 2, 3, 4], "one after another");
    let sparks = field.take_sounds();
    assert_eq!(sparks.iter().filter(|&&s| s == Sound::Destroyed).count(), 4);
    assert_eq!(field.score - field.bonus, 4 * Kind::Warhead.points());
}

#[test]
fn warheads_never_tunnel_past_a_blast_at_the_highest_speed() {
    // The fastest warhead there is, in the taller sky.
    let field = quiet(PORTRAIT);
    let speed = MAX_FAST_SPEED * field.ground_y() / (BASE_HEIGHT - GROUND_DEPTH);
    assert!(speed > 3.0, "{speed}");
    let centre = Vec2::new(160.0, 150.0);
    // A spark about to end is small (2.2 px after this step's ageing):
    // cross it on every line within reach, at every phase of the step,
    // at several angles. A test of the end points alone misses some.
    let mut fading = blast(centre, BlastKind::Spark, SPARK.steps() - 3);
    let mut aged = fading;
    aged.age += 1;
    let reach = aged.radius() + WARHEAD_RADIUS;
    let mut point_misses = 0;
    for angle in [0.0f32, 0.4, 0.9, 1.3] {
        let dir = Vec2::new(angle.sin(), angle.cos());
        let side = Vec2::new(dir.y, -dir.x);
        for k in 0..=20 {
            let offset = reach * (k as f32 / 10.0 - 1.0) * 0.98;
            for p in 0..10 {
                let pos = centre + side * offset - dir * (speed * (p as f32 + 0.5) / 10.0);
                let end = pos + dir * speed;
                if pos.distance(centre) > reach && end.distance(centre) > reach {
                    point_misses += 1;
                }
                let mut field = quiet(PORTRAIT);
                field.blasts = vec![fading];
                field.threats = vec![warhead(1, pos, dir * speed)];
                field.step();
                assert!(!alive(&field, 1), "angle {angle} offset {offset} step {p}");
            }
        }
    }
    assert!(point_misses > 20, "{point_misses}");
    fading.age = SPARK.steps();
    assert!(fading.done());
}

#[test]
fn a_point_test_alone_would_miss_what_the_swept_test_catches() {
    // A warhead jumping clean over a small blast in one step.
    let centre = Vec2::new(100.0, 100.0);
    let b = blast(centre, BlastKind::Spark, 1);
    let (from, to) = (Vec2::new(100.0, 96.5), Vec2::new(100.0, 103.5));
    let reach = b.radius() + WARHEAD_RADIUS;
    assert!(from.distance(centre) > reach && to.distance(centre) > reach);
    assert!(b.touches(from, to, WARHEAD_RADIUS));
    assert_eq!(segment_distance(from, to, Vec2::new(103.0, 100.0)), 3.0);
    assert_eq!(segment_distance(from, from, Vec2::new(100.0, 100.0)), 3.5);
}

#[test]
fn a_splitter_forks_into_warheads_at_different_targets() {
    for (wave, forks) in [(2, 2), (5, 3)] {
        let mut field = quiet(LANDSCAPE);
        field.wave = wave;
        let mut splitter = warhead(1, Vec2::new(150.0, 70.0), Vec2::new(0.0, 0.5));
        splitter.kind = Kind::Splitter;
        splitter.split_y = 70.8;
        splitter.children = Field::forks(wave);
        field.threats = vec![splitter];
        run(&mut field, 3);
        assert!(!alive(&field, 1), "the splitter is gone");
        assert_eq!(field.threats.len(), forks, "wave {wave}");
        let mut targets: Vec<f32> = field.threats.iter().map(|t| t.target.x).collect();
        targets.sort_by(f32::total_cmp);
        targets.dedup();
        assert_eq!(targets.len(), forks, "each fork has its own target");
        for fork in &field.threats {
            assert_eq!(fork.kind, Kind::Warhead);
            let speed = fork.vel.length();
            assert!((speed - Field::wave_speed(wave)).abs() < 1e-4);
        }
    }
}

#[test]
fn a_splitter_forks_only_into_the_room_left() {
    let mut field = quiet(LANDSCAPE);
    field.wave = 5;
    let cap = Field::active_cap(5) as usize;
    let mut threats: Vec<Threat> = (0..cap as u32 - 1)
        .map(|i| {
            warhead(
                10 + i,
                Vec2::new(10.0 + i as f32 * 30.0, 20.0),
                Vec2::new(0.0, 0.1),
            )
        })
        .collect();
    let mut splitter = warhead(1, Vec2::new(150.0, 70.0), Vec2::new(0.0, 0.5));
    splitter.kind = Kind::Splitter;
    splitter.split_y = 71.0;
    splitter.children = 3;
    threats.push(splitter);
    field.threats = threats;
    run(&mut field, 3);
    assert_eq!(field.threats.len(), cap, "one fork in the splitter's place");
}

#[test]
fn bombers_and_satellites_cross_and_drop_warheads() {
    for (wave, kind, drops, dropped) in [
        (BOMBER_WAVE, Kind::Bomber, BOMBER_DROPS, Kind::Warhead),
        (SATELLITE_WAVE, Kind::Satellite, SATELLITE_DROPS, Kind::Fast),
    ] {
        let mut field = quiet(LANDSCAPE);
        field.wave = wave;
        let crosser = field.crosser(kind);
        let id = crosser.id;
        field.threats = vec![crosser];
        let mut seen = Vec::new();
        let mut steps = 0;
        while alive(&field, id) {
            field.step();
            steps += 1;
            for t in &field.threats {
                if t.id != id && !seen.contains(&t.id) {
                    seen.push(t.id);
                    assert_eq!(t.kind, dropped);
                    assert!(t.start.x >= DROP_MARGIN && t.start.x <= WIDTH - DROP_MARGIN);
                }
            }
            assert!(steps < 2_000, "it leaves");
        }
        assert_eq!(seen.len() as u32, drops, "{kind:?}");
    }
}

#[test]
fn a_warhead_on_the_ground_destroys_a_city_or_a_battery() {
    let mut field = quiet(LANDSCAPE);
    let ground = field.ground_y() - TARGET_HEIGHT;
    field.threats = vec![
        warhead(1, Vec2::new(CITY_X[2], ground - 1.0), Vec2::new(0.0, 2.0)),
        warhead(
            2,
            Vec2::new(BATTERY_X[0], ground - 1.0),
            Vec2::new(0.0, 2.0),
        ),
    ];
    field.step();
    assert!(!field.cities[2]);
    assert_eq!(field.cities_left(), 5);
    assert_eq!(field.batteries[0], Battery::LOST);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::CityLost) && sounds.contains(&Sound::BatteryLost));
    assert_eq!(
        field.fire(Vec2::new(5.0, 50.0), None),
        Some(1),
        "the lost battery cannot fire"
    );
}

#[test]
fn a_lost_battery_is_rebuilt_for_the_next_wave() {
    let mut field = quiet(LANDSCAPE);
    field.batteries[2] = Battery::LOST;
    field.batteries[0].ammo = 3;
    while field.wave == 1 {
        field.step();
    }
    assert_eq!(field.batteries, [Battery::FULL; 3]);
}

#[test]
fn the_bonus_counts_bolts_then_cities_with_the_multiplier() {
    let mut field = quiet(LANDSCAPE);
    field.wave = 3;
    field.cities[1] = false;
    field.batteries[0].ammo = 4;
    field.batteries[2] = Battery::LOST;
    field.score = 50;
    assert_eq!(field.step(), Event::Cleared);
    assert_eq!(field.stage, Stage::Tally);
    let mut counted = 0;
    while field.stage == Stage::Tally {
        field.step();
        counted += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Count)
            .count();
    }
    let ammo = 4 + BATTERY_AMMO;
    assert_eq!(counted as u32, ammo + 5, "one tick an item");
    let bonus = Field::wave_bonus(3, 5, ammo);
    assert_eq!(bonus, (5 * CITY_BONUS + ammo * AMMO_BONUS) * 2);
    assert_eq!(field.bonus, bonus);
    assert_eq!(field.score, 50 + bonus);
    assert_eq!(field.ammo_left(), 0, "the bolts were counted out");
    assert_eq!(field.stage, Stage::Break(BREAK_STEPS));
    run(&mut field, BREAK_STEPS);
    assert_eq!(field.step(), Event::Wave);
    assert_eq!(field.wave, 4);
    assert!(field.take_sounds().contains(&Sound::Wave));
}

#[test]
fn the_multiplier_grows_every_two_waves_up_to_six() {
    let got: Vec<u32> = (1..=14).map(Field::multiplier).collect();
    assert_eq!(got, [1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 6, 6]);
}

#[test]
fn every_ten_thousand_points_banks_a_city_that_rebuilds_a_lost_one() {
    let mut field = quiet(LANDSCAPE);
    field.add_score(BONUS_CITY_POINTS - 10);
    assert_eq!(field.spares, 0);
    field.add_score(20);
    assert_eq!(field.spares, 1);
    field.add_score(5 * BONUS_CITY_POINTS);
    assert_eq!(field.spares, MAX_SPARES, "banked up to the most");

    field.cities = [false, true, false, true, true, false];
    let mut events = vec![field.step()];
    while field.stage == Stage::Tally {
        events.push(field.step());
    }
    assert!(events.contains(&Event::BonusCity));
    assert_eq!(field.cities, [true; 6], "three lost, three rebuilt");
    assert_eq!(field.spares, 0);
    let sounds = field.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::BonusCity).count(), 3);
}

#[test]
fn a_banked_city_waits_for_a_city_to_be_lost() {
    let mut field = quiet(LANDSCAPE);
    field.add_score(BONUS_CITY_POINTS);
    while field.stage == Stage::Attack || field.stage == Stage::Tally {
        field.step();
    }
    assert_eq!(field.spares, 1, "nothing to rebuild yet");
    assert!(!field.take_sounds().contains(&Sound::BonusCity));
}

#[test]
fn the_game_ends_a_moment_after_the_last_city_falls() {
    let mut field = quiet(LANDSCAPE);
    field.cities = [false, false, false, true, false, false];
    let ground = field.ground_y() - TARGET_HEIGHT;
    field.threats = vec![warhead(
        1,
        Vec2::new(CITY_X[3], ground - 1.0),
        Vec2::new(0.0, 2.0),
    )];
    field.step();
    assert_eq!(field.stage, Stage::Fallen(FALL_STEPS));
    let events = run(&mut field, FALL_STEPS);
    assert!(!events.contains(&Event::GameOver));
    assert_eq!(field.step(), Event::GameOver);
}

#[test]
fn waves_grow_within_their_caps() {
    let mut last = (0, 0, 0.0, u32::MAX);
    for wave in 1..=LAST_WAVE {
        let count = Field::wave_threats(wave);
        let cap = Field::active_cap(wave);
        let speed = Field::wave_speed(wave);
        let interval = Field::wave_interval(wave);
        assert!(count >= last.0 && cap >= last.1 && speed >= last.2 && interval <= last.3);
        assert!(count <= MAX_WAVE_THREATS && cap <= MAX_ACTIVE);
        assert!(speed <= MAX_SPEED && Field::fast_speed(wave) <= MAX_FAST_SPEED);
        assert!(interval >= MIN_INTERVAL);
        last = (count, cap, speed, interval);

        let mut field = Field::new(wave as u64, LANDSCAPE);
        field.start_wave(wave);
        let (bombers, satellites) = Field::crossers(wave);
        assert_eq!(field.plan.len() as u32, count + bombers + satellites);
        let kinds: Vec<Kind> = field.plan.iter().map(|s| s.threat.kind).collect();
        let has = |kind| kinds.contains(&kind);
        assert_eq!(
            kinds.iter().filter(|&&k| k == Kind::Bomber).count() as u32,
            bombers
        );
        assert!(!has(Kind::Splitter) || wave >= SPLITTER_WAVE);
        assert!(!has(Kind::Fast) || wave >= FAST_WAVE);
        assert_eq!(has(Kind::Satellite), wave >= SATELLITE_WAVE);
        for spawn in &field.plan {
            let t = spawn.threat;
            if !t.kind.crosses() {
                assert!(t.vel.length() <= MAX_FAST_SPEED + 1e-4);
                assert!(t.target.y < field.ground_y());
            }
        }
    }
    assert_eq!(Field::wave_threats(LAST_WAVE), MAX_WAVE_THREATS);
    assert_eq!(Field::active_cap(LAST_WAVE), MAX_ACTIVE);
    assert_eq!(Field::wave_speed(LAST_WAVE), MAX_SPEED);
    assert_eq!(Field::wave_interval(LAST_WAVE), MIN_INTERVAL);
    assert_eq!(Field::crossers(LAST_WAVE), (2, 1));
    // Every wave has more bolts than its plan has threats to stop.
    const { assert!(MAX_WAVE_THREATS <= 3 * BATTERY_AMMO) };
}

#[test]
fn the_sky_never_holds_more_than_the_cap() {
    for wave in [1, 4, 9, 14] {
        let mut field = Field::new(3, PORTRAIT);
        field.start_wave(wave);
        let cap = Field::active_cap(wave) as usize;
        let mut most = 0;
        while field.wave == wave && field.stage != Stage::Fallen(0) {
            field.step();
            most = most.max(field.threats.len());
            assert!(field.threats.len() <= cap, "wave {wave}");
        }
        assert_eq!(most, cap, "wave {wave} fills its sky");
    }
}

#[test]
fn a_fall_takes_as_long_in_either_sky() {
    let fall_steps = |height: f32| {
        let mut field = quiet(height);
        let start = Vec2::new(CITY_X[0], 0.0);
        let target = Vec2::new(CITY_X[0], field.ground_y() - TARGET_HEIGHT);
        let threat = field.aimed(Kind::Warhead, start, target, 1);
        (threat.start.distance(threat.target) / threat.vel.length()).round()
    };
    let (wide, tall) = (fall_steps(LANDSCAPE), fall_steps(PORTRAIT));
    assert!((wide - tall).abs() <= 0.02 * wide, "{wide} vs {tall}");
    assert!(wide > 7.5 * 60.0, "the first warheads take their time");
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed: u64, height: f32| {
        let mut field = Field::new(seed, height);
        for i in 0..1_500u32 {
            if i % 40 == 20
                && let Some(t) = field.threats.first().copied()
            {
                let aim = t.pos + t.vel * 30.0;
                field.fire(aim, None);
            }
            field.step();
        }
        field
    };
    let a = play(42, PORTRAIT);
    assert_eq!(a, play(42, PORTRAIT));
    assert!(a.score > 0, "some shots hit");
    assert_ne!(a.plan, play(43, PORTRAIT).plan);
    assert_ne!(
        Field::new(42, LANDSCAPE).plan,
        Field::new(43, LANDSCAPE).plan
    );
}

#[test]
fn an_untouched_wave_reaches_the_ground_and_ends() {
    // No stalls: with nobody firing, every wave ends or the game does.
    let mut field = Field::new(9, LANDSCAPE);
    let mut over = false;
    for _ in 0..60_000 {
        if field.step() == Event::GameOver {
            over = true;
            break;
        }
    }
    assert!(over, "the cities fall in the end");
    assert!(field.wave >= 1);
}
