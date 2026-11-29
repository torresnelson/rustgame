//! Rules tests for defend.

use super::*;

/// Steps a player needs to see a new threat and act.
const REACTION_STEPS: u32 = 30;
/// Aim where the threat will be this many steps after the burst, so it
/// flies into the growing blast.
const LEAD: u32 = 4;
/// The last wave the plans are checked to: past every cap.
const LAST_WAVE: u32 = 14;

/// A field in the first wave with nothing in the sky or still to come.
fn quiet(seed: u64) -> Field {
    let mut field = Field::new(seed);
    field.plan.clear();
    field
}

/// A field with only `threat` in it, in wave `wave`.
fn lone(threat: Threat, wave: u32) -> Field {
    let mut field = quiet(7);
    field.wave = wave;
    field.threats = vec![threat];
    field
}

/// A warhead at `pos` falling straight down at `speed` to the dome at
/// `dome`.
fn warhead(id: u32, pos: Vec2, speed: f32) -> Threat {
    let target = Vec2::new(pos.x, GROUND_Y - TARGET_HEIGHT);
    Threat {
        id,
        kind: Kind::Warhead,
        start: pos,
        pos,
        vel: Vec2::new(0.0, speed),
        target,
        split_y: 0.0,
        children: 0,
        timer: 0,
    }
}

fn run(field: &mut Field, steps: u32) -> Vec<Event> {
    (0..steps).map(|_| field.step()).collect()
}

fn alive(field: &Field, id: u32) -> bool {
    field.threats.iter().any(|t| t.id == id)
}

fn all_standing(field: &Field) -> bool {
    field.domes_left() == 6 && field.towers.iter().all(|t| t.standing)
}

#[test]
fn a_blast_grows_holds_and_shrinks() {
    let mut blast = Blast::new(Vec2::new(100.0, 100.0), BlastKind::Burst);
    assert_eq!(blast.radius(), 0.0);
    let radii: Vec<f32> = (0..=BURST.steps())
        .map(|age| {
            blast.age = age;
            blast.radius()
        })
        .collect();
    let widest = BURST.grow as usize;
    assert!(radii[..=widest].windows(2).all(|w| w[0] < w[1]), "grows");
    let held = &radii[widest..widest + BURST.hold as usize];
    assert!(held.iter().all(|&r| r == BURST.radius), "holds");
    let after = widest + BURST.hold as usize;
    assert!(radii[after..].windows(2).all(|w| w[0] > w[1]), "shrinks");
    assert_eq!(*radii.last().unwrap(), 0.0);
    assert!(blast.done());
    assert!(CHAIN.radius < BURST.radius && CHAIN.steps() < BURST.steps());
}

#[test]
fn an_interceptor_flies_at_its_speed_and_bursts_at_the_point() {
    let mut field = quiet(1);
    let aim = Vec2::new(160.0, 62.0); // 150 px straight above the centre
    assert_eq!(field.fire(aim, None), Some(1));
    assert_eq!(field.take_sounds(), [Sound::Launch]);
    let flight = (launch_point(1).distance(aim) / INTERCEPTOR_SPEED).ceil() as u32;
    assert_eq!(flight, 30);
    run(&mut field, flight - 1);
    assert_eq!(field.interceptors.len(), 1);
    assert!(field.blasts.is_empty());
    field.step();
    assert!(field.interceptors.is_empty());
    assert_eq!(field.blasts.len(), 1);
    assert_eq!(field.blasts[0].pos, aim);
    assert_eq!(field.take_sounds(), [Sound::Burst]);
}

#[test]
fn aims_stay_on_the_field_and_above_the_domes() {
    assert_eq!(clamp_aim(Vec2::new(-5.0, 230.0)), Vec2::new(0.0, MAX_AIM_Y));
    assert_eq!(clamp_aim(Vec2::new(400.0, -3.0)), Vec2::new(WIDTH, 0.0));
    const { assert!(MAX_AIM_Y < GROUND_Y - DOME_RADIUS - 10.0) };
}

#[test]
fn the_nearest_ready_tower_fires_unless_one_is_chosen() {
    let mut field = quiet(1);
    assert_eq!(field.fire(Vec2::new(10.0, 100.0), None), Some(0));
    assert_eq!(field.fire(Vec2::new(150.0, 100.0), None), Some(1));
    assert_eq!(field.fire(Vec2::new(310.0, 20.0), None), Some(2));
    // A chosen tower fires wherever the point is.
    assert_eq!(field.fire(Vec2::new(10.0, 100.0), Some(2)), Some(2));
    let ammo: Vec<u32> = field.towers.iter().map(|t| t.ammo).collect();
    assert_eq!(ammo, [TOWER_AMMO - 1, TOWER_AMMO - 1, TOWER_AMMO - 2]);
    assert_eq!(field.interceptors.len(), 4);
}

#[test]
fn an_empty_or_fallen_tower_clicks_and_the_next_nearest_fires() {
    let mut field = quiet(1);
    field.towers[0].ammo = 0;
    field.towers[1].standing = false;
    field.take_sounds();
    let left = Vec2::new(10.0, 100.0);
    assert_eq!(field.fire(left, Some(0)), None);
    assert_eq!(field.fire(left, Some(1)), None);
    assert_eq!(field.take_sounds(), [Sound::Empty, Sound::Empty]);
    // Unchosen, the only ready tower fires however far it is.
    assert_eq!(field.fire(left, None), Some(2));
    field.towers[2].ammo = 0;
    assert_eq!(field.fire(left, None), None);
    assert_eq!(field.take_sounds(), [Sound::Launch, Sound::Empty]);
    assert_eq!(field.fire(left, Some(7)), None, "no such tower");
}

#[test]
fn nothing_fires_once_the_wave_is_over() {
    let mut field = quiet(1);
    field.step();
    assert_eq!(field.stage, Stage::Tally);
    assert_eq!(field.fire(Vec2::new(100.0, 100.0), None), None);
    assert!(field.interceptors.is_empty());
}

#[test]
fn a_threat_in_a_blast_is_destroyed_and_scores() {
    let mut field = quiet(1);
    let threat = warhead(1, Vec2::new(100.0, 100.0), 0.5);
    field.threats = vec![threat];
    field
        .blasts
        .push(Blast::new(Vec2::new(105.0, 100.0), BlastKind::Burst));
    field.take_sounds();
    run(&mut field, 5);
    assert!(!alive(&field, 1));
    assert_eq!(field.score, Kind::Warhead.points());
    let sounds = field.take_sounds();
    assert_eq!(sounds, [Sound::Destroyed]);
    // It burst with a chain blast of its own.
    assert!(field.blasts.iter().any(|b| b.kind == BlastKind::Chain));
}

#[test]
fn a_destroyed_threat_sets_off_a_chain() {
    let mut field = quiet(1);
    // The second is out of the burst's reach but inside the first's chain
    // blast; the third is out of every reach.
    let first = warhead(1, Vec2::new(100.0, 100.0), 0.0);
    let second = warhead(2, Vec2::new(100.0 + CHAIN.radius, 100.0), 0.0);
    let third = warhead(3, Vec2::new(150.0, 100.0), 0.0);
    field.threats = vec![first, second, third];
    let burst = Vec2::new(100.0 - BURST.radius + 6.0, 100.0);
    assert!(burst.distance(second.pos) > BURST.radius + THREAT_RADIUS);
    field.blasts.push(Blast::new(burst, BlastKind::Burst));
    field.take_sounds();
    run(&mut field, BURST.steps() + CHAIN.steps());
    assert!(!alive(&field, 1) && !alive(&field, 2));
    assert!(alive(&field, 3));
    let points = Kind::Warhead.points();
    assert_eq!(field.score, points + points * CHAIN_FACTOR);
    assert_eq!(field.take_sounds(), [Sound::Destroyed, Sound::Chain]);
}

#[test]
fn ground_bursts_do_not_destroy_threats() {
    let mut field = quiet(1);
    field.threats = vec![warhead(1, Vec2::new(150.0, 215.0), 0.0)];
    field
        .blasts
        .push(Blast::new(Vec2::new(150.0, 222.0), BlastKind::Impact));
    run(&mut field, IMPACT.steps());
    assert!(alive(&field, 1));
}

#[test]
fn a_threat_reaching_a_dome_or_tower_destroys_it() {
    let mut field = quiet(1);
    let dome = warhead(1, Vec2::new(DOME_X[2], 200.0), 1.0);
    let tower = warhead(2, Vec2::new(TOWER_X[1], 200.0), 1.0);
    field.threats = vec![dome, tower];
    field.take_sounds();
    run(&mut field, 30);
    assert!(field.threats.is_empty());
    assert_eq!(field.domes, [true, true, false, true, true, true]);
    assert_eq!(
        field.towers[1],
        Tower {
            standing: false,
            ammo: 0
        }
    );
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::DomeLost) && sounds.contains(&Sound::TowerLost));
    assert!(field.blasts.iter().all(|b| b.kind == BlastKind::Impact));
}

#[test]
fn splitters_fork_at_their_height_towards_different_targets() {
    let mut field = quiet(3);
    field.wave = MORE_FORKS_WAVE;
    let start = Vec2::new(150.0, 0.0);
    let mut splitter = field.aimed(Kind::Splitter, start, Vec2::new(62.0, 222.0), 5);
    splitter.split_y = 100.0;
    let id = splitter.id;
    field.threats = vec![splitter];
    let mut steps = 0;
    while alive(&field, id) {
        field.step();
        steps += 1;
        assert!(steps < 1000);
    }
    assert_eq!(field.threats.len(), Field::forks(5) as usize);
    let mut targets: Vec<f32> = field.threats.iter().map(|t| t.target.x).collect();
    targets.sort_by(f32::total_cmp);
    targets.dedup();
    assert_eq!(targets.len(), 3, "each fork aims elsewhere");
    for fork in &field.threats {
        assert_eq!(fork.kind, Kind::Warhead);
        assert!((fork.start.y - 100.0).abs() < Field::wave_speed(5) + 0.01);
        assert!((fork.vel.length() - Field::wave_speed(5)).abs() < 1e-4);
    }
    assert_eq!(Field::forks(1), FORKS);
}

#[test]
fn a_splitter_caught_before_its_height_does_not_fork() {
    let mut field = quiet(3);
    field.wave = 3;
    let mut splitter = field.aimed(
        Kind::Splitter,
        Vec2::new(150.0, 50.0),
        Vec2::new(150.0, 222.0),
        3,
    );
    splitter.split_y = 120.0;
    field.threats = vec![splitter];
    field
        .blasts
        .push(Blast::new(Vec2::new(150.0, 60.0), BlastKind::Burst));
    run(&mut field, 20);
    assert!(field.threats.is_empty());
    assert_eq!(field.score, Kind::Splitter.points() * Field::multiplier(3));
}

#[test]
fn a_drone_drops_warheads_over_the_field_and_leaves() {
    let mut field = quiet(5);
    let drone = field.drone();
    let id = drone.id;
    field.threats = vec![drone];
    let mut dropped = Vec::new();
    for _ in 0..2000 {
        field.step();
        for threat in &field.threats {
            if threat.id != id && !dropped.iter().any(|t: &Threat| t.id == threat.id) {
                dropped.push(*threat);
            }
        }
        if !alive(&field, id) {
            break;
        }
    }
    assert!(!alive(&field, id), "it leaves");
    assert_eq!(dropped.len(), DRONE_DROPS as usize);
    for warhead in &dropped {
        assert_eq!(warhead.kind, Kind::Warhead);
        let x = warhead.start.x;
        assert!((DRONE_MARGIN..=WIDTH - DRONE_MARGIN).contains(&x), "{x}");
        assert!((DRONE_Y.0..=DRONE_Y.1).contains(&warhead.start.y));
    }
}

#[test]
fn the_wave_bonus_counts_ammo_and_domes_times_the_multiplier() {
    assert_eq!(Field::wave_bonus(1, 6, 30), 6 * 100 + 30 * 5);
    assert_eq!(Field::wave_bonus(3, 4, 10), (400 + 50) * 2);
    assert_eq!(Field::multiplier(1), 1);
    assert_eq!(Field::multiplier(2), 1);
    assert_eq!(Field::multiplier(3), 2);
    assert_eq!(Field::multiplier(100), MAX_MULTIPLIER);

    let mut field = quiet(1);
    field.start_wave(3);
    field.plan.clear();
    field.domes[1] = false;
    field.domes[4] = false;
    field.towers[0].ammo = 3;
    field.towers[2] = Tower {
        standing: false,
        ammo: 0,
    };
    field.score = 1000;
    field.take_sounds();
    assert_eq!(field.step(), Event::Cleared);
    let items = field.tally.len() as u32;
    assert_eq!(items, 3 + TOWER_AMMO + 4);
    let mut steps = 0;
    while field.stage == Stage::Tally {
        field.step();
        steps += 1;
    }
    assert_eq!(steps, (items + 1) * TALLY_STEPS);
    let bonus = Field::wave_bonus(3, 4, 3 + TOWER_AMMO);
    assert_eq!(field.bonus, bonus);
    assert_eq!(field.score, 1000 + bonus);
    let counts = field
        .take_sounds()
        .iter()
        .filter(|&&s| s == Sound::Count)
        .count();
    assert_eq!(counts as u32, items);
    assert_eq!(field.ammo_left(), 0, "counted away");
    // After the break: rebuilt and restocked, the lost domes stay lost.
    let events = run(&mut field, BREAK_STEPS + 1);
    assert_eq!(events.last(), Some(&Event::Wave));
    assert_eq!(field.wave, 4);
    assert!(field.towers.iter().all(|t| *t
        == Tower {
            standing: true,
            ammo: TOWER_AMMO
        }));
    assert_eq!(field.domes_left(), 4);
    assert!(field.take_sounds().contains(&Sound::Wave));
}

#[test]
fn a_lost_dome_comes_back_at_the_score_threshold() {
    let mut field = quiet(1);
    field.domes[0] = false;
    field.domes[5] = false;
    field.score = RESTORE_POINTS - 10;
    field.add_score(20);
    assert_eq!(field.spares, 1);
    field.add_score(3 * RESTORE_POINTS);
    assert_eq!(field.spares, MAX_SPARES, "banked up to a limit");
    field.spares = 1;
    let events: Vec<Event> = (0..2000)
        .map(|_| field.step())
        .take_while(|&e| e != Event::Wave)
        .collect();
    assert!(events.contains(&Event::Restored));
    assert_eq!(field.domes, [true, true, true, true, true, false]);
    assert_eq!(field.spares, 0);
    assert!(field.take_sounds().contains(&Sound::Restore));
}

#[test]
fn the_game_ends_a_moment_after_the_last_dome_falls() {
    let mut field = quiet(1);
    field.domes = [false, false, false, true, false, false];
    field.plan = vec![Spawn {
        at: 500,
        threat: warhead(9, Vec2::new(10.0, 0.0), 0.5),
    }];
    field.threats = vec![warhead(1, Vec2::new(DOME_X[3], 210.0), 1.0)];
    let mut events = Vec::new();
    for _ in 0..FALL_STEPS + 30 {
        events.push(field.step());
        if events.last() == Some(&Event::GameOver) {
            break;
        }
    }
    assert_eq!(events.last(), Some(&Event::GameOver));
    assert!(events.len() as u32 > FALL_STEPS);
    assert!(field.plan.is_empty(), "nothing more comes");
}

#[test]
fn waves_get_faster_and_denser_up_to_the_caps() {
    let waves = 1..=40;
    for wave in waves.clone() {
        let next = wave + 1;
        assert!(Field::wave_threats(next) >= Field::wave_threats(wave));
        assert!(Field::wave_speed(next) >= Field::wave_speed(wave));
        assert!(Field::wave_interval(next) <= Field::wave_interval(wave));
        assert!(Field::wave_threats(wave) <= MAX_WAVE_THREATS);
        assert!(Field::wave_speed(wave) <= MAX_SPEED);
        assert!(Field::streak_speed(wave) <= MAX_STREAK_SPEED);
        assert!(Field::streak_speed(wave) > Field::wave_speed(wave));
        assert!(Field::wave_interval(wave) >= MIN_INTERVAL);
        assert!(Field::forks(wave) <= MAX_FORKS);
    }
    assert_eq!(Field::wave_threats(1), FIRST_WAVE_THREATS);
    assert_eq!(Field::wave_threats(40), MAX_WAVE_THREATS);
    assert_eq!(Field::wave_speed(1), BASE_SPEED);
    assert_eq!(Field::wave_speed(40), MAX_SPEED);
    assert_eq!(Field::wave_interval(40), MIN_INTERVAL);
    // Every interceptor a wave has outnumbers its threats (forks aside).
    const { assert!(3 * TOWER_AMMO > MAX_WAVE_THREATS + 1) };
}

#[test]
fn wave_plans_bring_new_kinds_in_their_time() {
    for wave in 1..=LAST_WAVE {
        let mut field = Field::new(u64::from(wave) * 31);
        field.start_wave(wave);
        let kinds: Vec<Kind> = field.plan.iter().map(|s| s.threat.kind).collect();
        let drones = kinds.iter().filter(|&&k| k == Kind::Drone).count();
        assert_eq!(drones, usize::from(wave >= DRONE_WAVE), "wave {wave}");
        assert_eq!(kinds.len() - drones, Field::wave_threats(wave) as usize);
        assert!(wave >= SPLITTER_WAVE || !kinds.contains(&Kind::Splitter));
        assert!(wave >= STREAK_WAVE || !kinds.contains(&Kind::Streak));
        assert!(
            field.plan.windows(2).all(|w| w[0].at >= w[1].at),
            "soonest last"
        );
        for spawn in &field.plan {
            let threat = spawn.threat;
            if threat.kind != Kind::Drone {
                assert_eq!(threat.start.y, 0.0);
                assert_eq!(threat.target.y, GROUND_Y - TARGET_HEIGHT);
                let targets: Vec<f32> = DOME_X.iter().chain(&TOWER_X).copied().collect();
                assert!(targets.contains(&threat.target.x));
                assert!((SPLIT_Y.0..=SPLIT_Y.1).contains(&threat.split_y));
            }
        }
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let play = |seed| {
        let mut field = Field::new(seed);
        for step in 0..1500 {
            if step % 50 == 0 {
                field.fire(Vec2::new(160.0, 120.0), None);
            }
            field.step();
        }
        (field.score, field.domes, field.threats.len(), field.wave)
    };
    assert_eq!(play(42), play(42));
    let first = |seed| Field::new(seed).plan.last().map(|s| s.threat.start);
    assert_ne!(first(1), first(2));
}

#[test]
fn new_waves_aim_only_at_standing_targets() {
    let mut field = quiet(1);
    field.domes = [false, true, false, false, false, false];
    field.start_wave(2);
    let standing = [DOME_X[1], TOWER_X[0], TOWER_X[1], TOWER_X[2]];
    for spawn in &field.plan {
        if spawn.threat.kind != Kind::Drone {
            assert!(standing.contains(&spawn.threat.target.x));
        }
    }
}

/// Where `threat` will be `t` steps from now, if it is still on its
/// straight path then and above [`MAX_AIM_Y`].
fn ahead(threat: &Threat, t: u32) -> Option<Vec2> {
    let p = threat.pos + threat.vel * t as f32;
    let on_path = match threat.kind {
        Kind::Splitter => p.y < threat.split_y,
        Kind::Drone => (0.0..=WIDTH).contains(&p.x),
        _ => p.y < threat.target.y,
    };
    (on_path && p.y <= MAX_AIM_Y).then_some(p)
}

/// A way for a player who needs [`REACTION_STEPS`] to catch `threat`:
/// how many steps from now to fire, from which tower, at which point.
fn catch_plan(threat: &Threat) -> Option<(u32, usize, Vec2)> {
    (REACTION_STEPS + LEAD..3000).find_map(|t| {
        let point = ahead(threat, t)?;
        (0..3).find_map(|tower| {
            let flight = (launch_point(tower).distance(point) / INTERCEPTOR_SPEED).ceil() as u32;
            let fire = t.checked_sub(LEAD + flight)?;
            (fire >= REACTION_STEPS).then_some((fire, tower, point))
        })
    })
}

/// Catch `threat` alone in a real field by its plan: it must be destroyed
/// before it reaches anything (or forks, or leaves).
fn assert_catchable(threat: Threat, wave: u32) {
    let (fire, tower, point) =
        catch_plan(&threat).unwrap_or_else(|| panic!("wave {wave}: no tower can catch {threat:?}"));
    let mut field = lone(threat, wave);
    run(&mut field, fire);
    assert_eq!(field.fire(point, Some(tower)), Some(tower));
    for _ in 0..1000 {
        field.step();
        if !alive(&field, threat.id) {
            break;
        }
    }
    assert!(!alive(&field, threat.id));
    assert!(field.score > 0, "wave {wave}: {threat:?} got through");
    if threat.kind == Kind::Splitter {
        assert!(
            field.threats.is_empty(),
            "wave {wave}: {threat:?} forked first"
        );
    }
    assert!(all_standing(&field));
}

/// The threats `threat` gives birth to (forks, drops) if left alone, each
/// as it is when born.
fn offspring(threat: Threat, wave: u32) -> Vec<Threat> {
    let mut field = lone(threat, wave);
    let mut born: Vec<Threat> = Vec::new();
    for _ in 0..3000 {
        field.step();
        for child in &field.threats {
            if child.id != threat.id && !born.iter().any(|b| b.id == child.id) {
                born.push(*child);
            }
        }
        if !alive(&field, threat.id) {
            break;
        }
    }
    born
}

#[test]
fn every_threat_of_every_wave_can_be_caught_in_time() {
    let mut checked = [0; 4];
    for wave in 1..=LAST_WAVE {
        for seed in 0..3 {
            let mut field = Field::new(u64::from(wave) * 101 + seed);
            field.start_wave(wave);
            for spawn in field.plan.clone() {
                assert_catchable(spawn.threat, wave);
                checked[spawn.threat.kind as usize] += 1;
                for child in offspring(spawn.threat, wave) {
                    assert_catchable(child, wave);
                    checked[child.kind as usize] += 1;
                }
            }
        }
    }
    assert!(checked.iter().all(|&n| n > 20), "{checked:?}");
}

#[test]
fn the_fastest_streak_is_caught_with_time_to_spare() {
    // Straight down onto the centre tower from the top at the cap: the
    // tower under it has the reaction time and then some.
    let threat = warhead(1, Vec2::new(TOWER_X[1], 0.0), MAX_STREAK_SPEED);
    let (fire, _, _) = catch_plan(&threat).unwrap();
    assert!(fire <= REACTION_STEPS + 1, "{fire}");
    assert_catchable(threat, LAST_WAVE);
}
