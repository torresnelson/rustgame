//! Round sixteen's rules (`plans/claude/skyfire-round16.md`): fractures,
//! the long boss, wardens, help, assist, the gate save and late
//! variety.

use super::*;

#[test]
fn fracture_names_and_lines_fit_their_cards() {
    for fracture in Fracture::ALL {
        assert!(fracture.name().len() <= 11, "{fracture:?}");
        for rank in 1..=fracture.max_rank() {
            assert!(
                fracture.about(rank).len() <= fracture::ABOUT_MAX,
                "{fracture:?} {rank}"
            );
        }
        assert_eq!(Fracture::ALL[fracture.index()], fracture);
    }
    assert_eq!(Fracture::ThinHull.max_rank(), 1);
    assert_eq!(Fractures::default().taken(), 0);
    let held = Fractures::default()
        .with(Fracture::Crowded, 2)
        .with(Fracture::ThinHull, 5);
    assert_eq!(held.rank(Fracture::Crowded), 2);
    assert_eq!(held.rank(Fracture::ThinHull), 1, "capped at its top");
    assert_eq!(held.taken(), 3);
}

#[test]
fn with_no_fracture_the_multiplier_is_the_depths() {
    let mut field = Field::new(3);
    for zone in 1..=12 {
        field.set_zone(zone);
        assert_eq!(field.multiplier_milli(), 250 * depth_quarters(zone));
        assert_eq!(field.multiplier_label(), depth_label(zone));
        assert_eq!(field.dive_label(false), depth_label(zone + 1));
    }
}

#[test]
fn every_attack_names_its_phase_plate() {
    let all = [
        Attack::Fan,
        Attack::Stream,
        Attack::Ring,
        Attack::Sweep,
        Attack::Spawn,
    ];
    let names: Vec<&str> = all.iter().map(|a| a.name()).collect();
    assert_eq!(names, ["FAN", "STREAM", "RING", "SWEEP", "DARTS"]);
}

#[test]
fn the_dive_card_names_the_next_zones_boss() {
    let mut field = Field::new(41);
    for zone in 1..=6 {
        field.set_zone(zone);
        let (kind, label) = field.next_zone_boss();
        assert_eq!(kind, Map::new(41, zone + 1).boss, "zone {zone}");
        assert_eq!(label, kind.label(zone + 1));
    }
}

#[test]
fn a_new_boss_is_a_plain_full_boss() {
    let boss = Boss::in_zone(4, BossKind::Lancer, 3);
    assert_eq!((boss.phase, boss.breaking, boss.capped), (1, 0, 0));
    assert_eq!(
        (boss.struck, boss.warden, boss.champion),
        (None, None, None)
    );
    assert_eq!(boss.armoured, u32::MAX);
    assert_eq!(boss.phase_attack(), boss.attack);
    for warden in [Warden::Skiff, Warden::Picket] {
        let (w, h) = warden.size();
        assert!(w <= BOSS_W && h <= BOSS_H, "{warden:?}");
    }
}

#[test]
fn a_helped_run_launches_shielded() {
    let mut field = Field::new(2);
    field.set_help(0);
    assert!(!field.helped() && !field.ship.shield);
    field.set_help(HELP_START);
    assert!(field.helped() && field.ship.shield);
}

#[test]
fn only_an_assist_on_marks_the_run() {
    let mut field = Field::new(2);
    assert!(!field.assisted());
    field.set_assist(Assist::default());
    assert!(!field.assisted());
    assert!(ASSIST_SPEEDS.contains(&Assist::OFF.speed));
    field.set_assist(Assist {
        speed: ASSIST_SPEEDS[2],
        shield: false,
    });
    assert!(field.assisted());
}

#[test]
fn a_bad_or_old_save_is_dropped() {
    for text in ["", "garbage", "v=0;seed=1;"] {
        assert_eq!(RunSave::parse(text), None, "{text}");
    }
    // Nothing waits at a fresh run's first leg.
    let field = Field::new(9);
    assert_eq!(field.gate_save(), None);
    assert_eq!(field.flight_save(), None);
}

#[test]
fn synergy_names_fit_and_pairs_differ() {
    for synergy in Synergy::ALL {
        assert!(synergy.name().len() <= 10, "{synergy:?}");
        assert!(synergy.about().len() <= 20, "{synergy:?}");
        let (a, b) = synergy.pair();
        assert_ne!(a, b, "{synergy:?}");
    }
    let pairs: std::collections::HashSet<_> = Synergy::ALL.iter().map(|s| s.pair()).collect();
    assert_eq!(pairs.len(), Synergy::ALL.len());
}

#[test]
fn the_late_kinds_and_the_beacon_keep_their_shapes() {
    assert_eq!(Kind::Stacker.size(), (16.0, 16.0));
    assert_eq!(Kind::Waller.size(), (32.0, 16.0));
    assert!(Kind::Waller.plated() && !Kind::Stacker.plated());
    assert!(Node::Beacon.fights());
    assert!(Node::Beacon.name().len() <= route::NODE_NAME_MAX);
}

/// The field at gate `gate` with its boon taken: BANK and DIVE open.
fn gate_open(gate: u32) -> Field {
    let mut field = at_gate(Pace::Full, gate);
    assert_eq!(field.leg, Leg::Gate);
    assert!(field.pick_boon(0), "gate {gate}");
    field.take_sounds();
    field
}

#[test]
fn fracture_cards_come_from_gate_four() {
    let none = Fractures::default();
    for seed in 0..50 {
        for gate in 1..FRACTURE_GATE {
            assert!(Fracture::offer(seed, gate, &none).is_empty());
        }
        for gate in FRACTURE_GATE..20 {
            let cards = Fracture::offer(seed, gate, &none);
            assert_eq!(
                cards.len(),
                fracture::FRACTURE_CARDS,
                "seed {seed} gate {gate}"
            );
            assert_ne!(cards[0], cards[1]);
            assert_eq!(cards, Fracture::offer(seed, gate, &none), "seeded");
        }
    }
    // Every card turns up somewhere.
    let seen: std::collections::HashSet<Fracture> = (0..50)
        .flat_map(|seed| Fracture::offer(seed, 4, &none))
        .collect();
    assert_eq!(seen.len(), Fracture::ALL.len());
}

#[test]
fn a_fracture_at_its_top_rank_is_never_offered() {
    let mut held = Fractures::default();
    for _ in 0..3 {
        assert!(held.take(Fracture::Crowded));
        assert!(held.take(Fracture::HeavySky));
        assert!(held.take(Fracture::SecondWind));
    }
    assert!(!held.take(Fracture::Crowded), "III is the top");
    assert_eq!(held.taken(), 9);
    for gate in FRACTURE_GATE..30 {
        assert_eq!(Fracture::offer(7, gate, &held), [Fracture::ThinHull]);
    }
    assert!(held.take(Fracture::ThinHull) && !held.take(Fracture::ThinHull));
    assert!(held.maxed() && held.taken() == 10);
    assert!(Fracture::offer(7, 14, &held).is_empty());
}

#[test]
fn from_gate_four_a_dive_takes_a_card() {
    // Before gate 4 DIVE is plain, as always.
    let mut field = gate_open(FRACTURE_GATE - 1);
    assert!(field.fracture_cards().is_empty() && field.dive_clean_open());
    assert!(field.dive());
    assert_eq!(field.take_sounds(), [Sound::Dive]);
    assert_eq!(field.fractures.taken(), 0);
    // From gate 4 there is no clean dive (decision 2): only a card.
    let mut field = gate_open(FRACTURE_GATE);
    let cards = field.fracture_cards();
    assert_eq!(cards.len(), 2);
    assert!(!field.dive_clean_open());
    assert!(!field.dive() && !field.dive_with(None) && !field.dive_with(Some(2)));
    assert_eq!(field.leg, Leg::Gate, "still waiting");
    assert!(field.dive_with(Some(1)));
    assert_eq!(field.fractures.rank(cards[1]), 1);
    assert_eq!(field.fractures.taken(), 1);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Fracture) && sounds.contains(&Sound::Dive));
    assert!(field.fracture_cards().is_empty(), "the gate is left");
    // BANK stays the way out.
    let mut field = gate_open(FRACTURE_GATE);
    assert!(field.bank());
    assert!(!field.dive_with(Some(0)));
}

#[test]
fn a_card_needs_the_boon_first() {
    let mut field = at_gate(Pace::Full, FRACTURE_GATE + 1);
    assert_eq!(field.fracture_cards().len(), 2);
    assert!(!field.dive_with(Some(0)));
    assert_eq!(field.fractures.taken(), 0);
}

#[test]
fn with_every_fracture_maxed_dive_needs_no_card_and_still_deepens() {
    let mut field = gate_open(14);
    for f in Fracture::ALL {
        while field.take_fracture(f) {}
    }
    assert!(field.fracture_cards().is_empty() && field.dive_clean_open());
    let before = field.multiplier_milli();
    assert_eq!(field.dive_label(false), field.dive_label(true));
    assert!(field.dive());
    field.start_stage(field.stage + 1);
    assert_eq!(field.zone(), 15);
    assert_eq!(
        field.multiplier_milli(),
        fracture::multiplier_milli(depth_quarters(15), 10)
    );
    assert!(field.multiplier_milli() > before);
}

#[test]
fn each_rank_pays_half_again_compounding() {
    use fracture::{multiplier_label, multiplier_milli};
    assert_eq!(multiplier_milli(4, 0), 1000);
    assert_eq!(multiplier_milli(4, 1), 1500);
    assert_eq!(multiplier_milli(4, 2), 2250);
    assert_eq!(multiplier_milli(11, 0), 2750);
    for (milli, label) in [
        (1000, "X1"),
        (1500, "X1.5"),
        (2250, "X2.25"),
        (2750, "X2.75"),
        (3375, "X3.37"),
        (9999, "X9.99"),
        (17_085, "X17"),
    ] {
        assert_eq!(multiplier_label(milli), label);
    }
    let mut field = Field::new(3);
    field.set_zone(5);
    assert_eq!(field.multiplier_label(), "X2");
    assert!(field.take_fracture(Fracture::Crowded));
    assert_eq!(field.multiplier_milli(), 3000);
    assert_eq!(field.multiplier_label(), "X3");
    // DIVE's card: zone 6 is X2.25 deep, times 1.5 or 2.25.
    assert_eq!(field.dive_label(false), "X3.37");
    assert_eq!(field.dive_label(true), "X5.06");
    // Every point and the bank bonus take it.
    assert_eq!(field.deep(1000u32), 3000);
    assert_eq!(
        field.bank_bonus(),
        zone::bank_bonus(5, field.lives) * 3,
        "the bank bonus grows with the multiplier"
    );
}

#[test]
fn scores_are_64_bit_and_pass_u32_max_without_a_cap() {
    let mut field = Field::new(11);
    field.set_zone(14);
    for f in Fracture::ALL {
        while field.take_fracture(f) {}
    }
    // x4.25 deep, x57.7 fractured: about x245.
    let milli = field.multiplier_milli();
    assert_eq!(milli, fracture::multiplier_milli(17, 10));
    assert!((245_000..246_000).contains(&milli), "{milli}");
    // The biggest boss, chained, at that multiplier fits with room.
    let boss = field.deep(boss_points(DANGER_MAX) * u64::from(CHAIN_MAX_MUL));
    assert!(boss * 100 < u64::from(u32::MAX), "{boss}");
    // Decision 7: a score past `u32::MAX` goes on counting (it used to
    // stop there), and a top score still saturates rather than wraps.
    assert_eq!(
        field.deep(u32::MAX),
        u64::from(u32::MAX) * u64::from(milli) / 1000
    );
    assert!(field.deep(u32::MAX) > u64::from(u32::MAX));
    let mut gate = gate_open(14);
    gate.score = u64::from(u32::MAX) - 10;
    let bonus = gate.bank_bonus();
    assert!(gate.bank());
    assert_eq!(gate.score, u64::from(u32::MAX) - 10 + bonus);
    assert!(gate.score > u64::from(u32::MAX));
    let mut gate = gate_open(14);
    gate.score = u64::MAX - 10;
    assert!(gate.bank());
    assert_eq!(gate.score, u64::MAX);
}

#[test]
fn crowded_adds_to_every_wave_a_rank_at_a_time() {
    let count = |rank: u8| {
        let mut field = Field::new(4);
        field.enemies.clear();
        field.pending.clear();
        for _ in 0..rank {
            field.take_fracture(Fracture::Crowded);
        }
        field.spawn_led(Wave::Column { x: 120.0, count: 3 }, None, None);
        field.enemies.len() + field.pending.len()
    };
    let plain = count(0);
    for rank in 1..=3 {
        let more = fracture::CROWDED_EXTRA as usize * usize::from(rank);
        assert_eq!(count(rank), plain + more, "rank {rank}");
    }
}

#[test]
fn heavy_sky_slows_the_ship_and_holds_more_bombs() {
    let mut field = Field::new(4);
    let (speed, drag, most) = (field.stats.speed, field.stats.drag, field.stats.bombs_max);
    let bombs = field.bombs;
    assert!(field.take_fracture(Fracture::HeavySky));
    let mul = fracture::HEAVY_SPEED_MUL;
    assert!((field.stats.speed - speed * mul).abs() < 1e-5);
    assert!((field.stats.drag - drag * mul).abs() < 1e-5);
    assert_eq!(field.stats.bombs_max, most + 1);
    assert_eq!(field.bombs, bombs + 1, "one given as it is taken");
    field.take_fracture(Fracture::HeavySky);
    field.take_fracture(Fracture::HeavySky);
    // Rank III would be 1.54 px a step: the floor holds it.
    assert_eq!(field.stats.speed, fracture::HEAVY_SPEED_MIN);
    assert!(field.stats.drag >= fracture::HEAVY_SPEED_MIN);
    assert_eq!(field.stats.bombs_max, most + 3);
    // An item taken later keeps the fracture (the stats are made again).
    field.take_item(Item::ShieldRefit);
    assert_eq!(field.stats.bombs_max, most + 3);
}

/// Shoot down an elite at `y` above the ship in a run holding SECOND
/// WIND at `rank`: the field after.
fn elite_down(rank: u8, y: f32, bullets: usize) -> Field {
    let mut field = Field::new(4);
    field.enemies.clear();
    field.pending.clear();
    field.bullets = vec![bullet_at(10.0, 10.0); bullets];
    for _ in 0..rank {
        field.take_fracture(Fracture::SecondWind);
    }
    let mut elite = parked(Kind::Dart, field.ship.x, y);
    elite.promote(Elite::Gunner);
    field.enemies.push(elite);
    assert!(field.damage(0, 10_000, 0));
    field
}

#[test]
fn second_wind_rings_an_elite_shot_down_far_off() {
    let ring = |rank, y| {
        let field = elite_down(rank, y, 0);
        field.bullets.iter().filter(|b| !b.revenge).count()
    };
    assert_eq!(ring(0, 40.0), 0);
    assert_eq!(ring(1, 40.0), 10);
    assert_eq!(ring(2, 40.0), 12);
    assert_eq!(ring(3, 40.0), 14);
    // Never within SAFE_FIRE_DISTANCE of the ship.
    let close = SHIP_START.1 - SAFE_FIRE_DISTANCE + 4.0;
    assert_eq!(ring(3, close), 0);
    // And never past what reads.
    let crowded = elite_down(3, 40.0, BULLETS_READABLE - 5);
    assert!(crowded.bullets.len() <= BULLETS_READABLE);
}

#[test]
fn thin_hull_takes_every_shield() {
    let mut field = Field::new(4);
    field.ship.shield = true;
    assert!(field.take_fracture(Fracture::ThinHull));
    assert!(field.thin_hull() && !field.ship.shield);
    assert!(!field.take_fracture(Fracture::ThinHull), "rank I only");
    // No refit, no free shield, no help.
    field.take_item(Item::ShieldRefit);
    assert!(!field.ship.shield);
    assert!(!field.free_shield());
    field.launch_shield();
    assert!(!field.ship.shield);
    // A wave's shield drop becomes scrap.
    field.enemies.clear();
    field.pending.clear();
    field.spawn_led(
        Wave::Column { x: 120.0, count: 1 },
        Some(Pickup::Shield),
        None,
    );
    let carried: Vec<Pickup> = field
        .enemies
        .iter()
        .chain(field.pending.iter().map(|(_, e)| e))
        .filter_map(|e| e.carries)
        .collect();
    assert_eq!(carried, [Pickup::Scrap]);
    // Its gates offer no SHIELD REFIT.
    for gate in 1..12 {
        let mut field = at_gate(Pace::Full, gate);
        field.leg = Leg::Waves;
        field.take_fracture(Fracture::ThinHull);
        field.open_gate();
        let boons = &field.gate.as_ref().unwrap().boons;
        assert!(!boons.contains(&Boon::ShieldRefit), "gate {gate}");
        assert!(!boons.is_empty());
    }
}

#[test]
fn heat_is_fractures_drawn_from_the_seed() {
    for seed in 0..40 {
        for heat in 0..=HEAT_LEVELS {
            let field = Field::with(
                seed,
                Setup {
                    heat,
                    ..Setup::default()
                },
            );
            assert_eq!(field.fractures.taken(), heat, "seed {seed}");
            assert_eq!(field.fractures.rank(Fracture::ThinHull), 0);
            assert!(Fracture::ALL.iter().all(|&f| field.fractures.rank(f) <= 1));
            assert_eq!(field.fractures, heat_fractures(seed, heat));
            assert_eq!(
                field.multiplier_milli(),
                fracture::multiplier_milli(4, heat)
            );
            // No danger level of its own any more.
            let plain = Field::new(seed);
            assert_eq!(
                field.base_for(5, Node::Normal),
                plain.base_for(5, Node::Normal)
            );
            if field.fractures.rank(Fracture::HeavySky) > 0 {
                assert!(field.stats.speed < plain.stats.speed);
                assert_eq!(field.bombs, plain.bombs + 1);
            }
        }
    }
    assert_eq!(HEAT_STEP, 0);
}

/// Leg `leg` of zone `zone` of seed 7 at its boss (a warden on legs A
/// to C, the zone boss on D), the boss at its height, the ship out of
/// reach of bullets and the sounds taken.
fn boss_fight(zone: u32, leg: u32) -> Field {
    let mut field = Field::new(7);
    field.set_zone(zone);
    field.stage = zone_stage(zone, leg);
    field.node = if leg == ZONE_LEGS {
        Node::Boss
    } else {
        Node::Normal
    };
    field.leg = Leg::Boss;
    field.script.clear();
    field.enemies.clear();
    field.pending.clear();
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    field.boss.as_mut().unwrap().y = BOSS_Y;
    field.take_sounds();
    field
}

/// Hit the boss in play for `amount` at its centre.
fn strike(field: &mut Field, amount: u32) -> Event {
    let boss = field.boss.unwrap();
    let from = field.sounds.len();
    field.hurt_boss(amount, Some((boss.x, boss.y)), from)
}

/// Step until the boss is gone (or 400 steps), saying whether it
/// escaped.
fn until_gone(field: &mut Field) -> bool {
    let mut escaped = false;
    for _ in 0..400 {
        escaped |= field.step(NOTHING) == Event::BossEscaped;
        if field.boss.is_none() {
            break;
        }
    }
    escaped
}

#[test]
fn fight_legs_end_with_a_warden_and_leg_d_with_the_zone_boss() {
    for zone in 1..=8 {
        for leg in 1..ZONE_LEGS {
            let field = boss_fight(zone, leg);
            let boss = field.boss.unwrap();
            let (warden, attack) = warden_of(7, field.stage, zone);
            assert_eq!(boss.warden, Some(warden), "zone {zone} leg {leg}");
            assert_eq!((boss.phases(), boss.attack), (1, attack));
            assert_eq!(boss.phase_attack(), attack);
            let share = boss_hp(field.base()) * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1;
            assert_eq!(boss.max_hp, share, "zone {zone} leg {leg}");
            assert_eq!(field.boss_steps_left(), Some(WARDEN_TIMEOUT));
        }
        let field = boss_fight(zone, ZONE_LEGS);
        let boss = field.boss.unwrap();
        assert_eq!((boss.warden, boss.phases()), (None, PHASES), "zone {zone}");
        assert_eq!(boss.max_hp, zone_boss_hp(zone));
        assert_eq!(boss.phase_attack(), boss.kind.attacks(zone)[0]);
        assert_eq!(boss.phase_left(), Some(PHASE_STEPS));
        // It sheds, it does not escape, before its last phase.
        assert_eq!(field.boss_steps_left(), None);
    }
}

#[test]
fn warden_attacks_come_from_the_zones_pool() {
    let mut hulls = [false; 2];
    let mut darts = false;
    for seed in 0..60 {
        for zone in 1..=8 {
            for leg in 1..ZONE_LEGS {
                let (hull, attack) = warden_of(seed, zone_stage(zone, leg), zone);
                hulls[usize::from(hull == Warden::Picket)] = true;
                assert!(warden_attacks(zone).contains(&attack), "zone {zone}");
                darts |= attack == Attack::Spawn;
            }
        }
    }
    assert_eq!(warden_attacks(2), [Attack::Fan, Attack::Stream]);
    assert_eq!(warden_attacks(4).len(), 4);
    assert_eq!(warden_attacks(5).last(), Some(&Attack::Spawn));
    assert!(hulls[0] && hulls[1] && darts);
}

#[test]
fn a_warden_sounds_half_a_siren_and_the_zone_boss_the_whole() {
    for (leg, siren) in [(1, Sound::WardenWarning), (ZONE_LEGS, Sound::BossWarning)] {
        let mut field = boss_fight(2, leg);
        field.boss = None;
        field.leg = Leg::Waves;
        field.clock = field.stage_steps();
        assert_eq!(field.step(NOTHING), Event::BossWarning, "leg {leg}");
        let sounds = field.take_sounds();
        assert!(sounds.contains(&siren), "leg {leg}: {sounds:?}");
    }
}

#[test]
fn the_cap_spends_its_budget_then_lets_a_tenth_through() {
    let mut boss = Boss::zone_boss(5, BossKind::Core, 5);
    boss.set_hp(3_000);
    let budget = 3_000 * ARMOR_WINDOW / ARMOR_MIN_STEPS;
    assert_eq!(budget, 300, "a full window: 180 steps of refill");
    assert_eq!(boss.armour(200), (200, 0));
    assert_eq!(
        boss.armour(200),
        (100 + 10, 90),
        "100 left, a tenth of the rest"
    );
    assert_eq!(boss.armour(5), (1, 4), "never 0");
    // It refills at max_hp / ARMOR_MIN_STEPS a step: 3 000 / 1 800.
    for _ in 0..ARMOR_MIN_STEPS {
        boss.refill();
    }
    assert_eq!(boss.armour(10_000).0, 300 + (10_000 - 300) / 10);
    // Zones 1 and 2 refill faster; a plain boss has no cap.
    assert_eq!(
        Boss::zone_boss(1, BossKind::Core, 2).armor_steps,
        ARMOR_MIN_EARLY
    );
    assert_eq!(Boss::in_zone(1, BossKind::Core, 2).armour(500), (500, 0));
}

#[test]
fn the_cap_holds_a_strong_ship_near_its_window() {
    // Three times the cap's rate, a hit every tenth step: about 1 / 1.2
    // of ARMOR_MIN_STEPS less the window, never much faster.
    let mut field = boss_fight(5, ZONE_LEGS);
    let max = field.boss.unwrap().max_hp;
    let hit = 30 * max / ARMOR_MIN_STEPS;
    let mut steps = 0;
    while field.boss.is_some_and(|b| !b.leaving) && steps < 3 * ARMOR_MIN_STEPS {
        field.step(NOTHING);
        if field.boss.is_some_and(|b| !b.entering()) && steps % 10 == 0 {
            strike(&mut field, hit);
        }
        steps += 1;
    }
    assert!(field.boss.is_none() && field.tally.is_some(), "it fell");
    let floor = ARMOR_MIN_STEPS * 10 / 12 - ARMOR_WINDOW - 60;
    assert!((floor..ARMOR_MIN_STEPS).contains(&steps), "{steps} steps");
}

#[test]
fn a_phase_line_holds_the_damage_and_breaks_the_fight() {
    let mut field = boss_fight(3, ZONE_LEGS);
    field.boss.as_mut().unwrap().armor_steps = 0;
    field.bullets.push(bullet_at(10.0, 10.0));
    let (max, kind) = (field.boss.unwrap().max_hp, field.boss.unwrap().kind);
    let score = field.score;
    // A hit past the line stops at it.
    assert_eq!(strike(&mut field, max), Event::Nothing);
    let boss = field.boss.unwrap();
    assert_eq!(boss.hp, max * 2 / 3);
    assert_eq!((boss.phase, boss.breaking), (2, PHASE_BREAK_STEPS));
    assert_eq!(boss.phase_attack(), kind.attacks(3)[1]);
    assert_eq!(boss.attack, kind.attacks(3)[1]);
    assert!(field.bullets.is_empty(), "the break clears the bullets");
    // Round seventeen: a zone boss's phase pays no NO-HIT of its own.
    assert_eq!(
        field.take_phases(),
        [PhaseEnd {
            phase: 1,
            timed_out: false,
            no_hit: true,
            bonus: 0,
            x: boss.x,
            y: boss.y,
        }]
    );
    assert_eq!(field.score, score);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::PhaseBreak) && !sounds.contains(&Sound::NoHit));
    // It holds fire through the break, its clock waiting.
    for _ in 0..PHASE_BREAK_STEPS {
        assert_eq!(field.boss.unwrap().phase_left(), None);
        field.step(NOTHING);
        assert!(field.bullets.is_empty());
    }
    assert_eq!(field.boss.unwrap().phase_left(), Some(PHASE_STEPS));
}

#[test]
fn a_hit_or_a_bomb_costs_the_phase_its_no_hit() {
    for bomb in [false, true] {
        let mut field = boss_fight(4, ZONE_LEGS);
        field.boss.as_mut().unwrap().armor_steps = 0;
        let max = field.boss.unwrap().max_hp;
        if bomb {
            field.bombs = 1;
            assert!(field.bomb());
        } else {
            field.ship.shield = true;
            let from = field.sounds.len();
            field.hit_ship(from);
        }
        let score = field.score;
        strike(&mut field, max);
        let end = field.take_phases()[0];
        assert!(!end.no_hit && end.bonus == 0, "bomb {bomb}");
        assert_eq!(field.score, score);
        assert!(!field.take_sounds().contains(&Sound::NoHit));
        // The next phase starts clean.
        strike(&mut field, max);
        assert!(field.take_phases()[0].no_hit, "bomb {bomb}");
    }
}

#[test]
fn a_phase_out_of_time_sheds_to_its_line_with_no_bonus() {
    let mut field = boss_fight(3, ZONE_LEGS);
    let max = field.boss.unwrap().max_hp;
    field.boss.as_mut().unwrap().sway = PHASE_STEPS;
    let score = field.score;
    field.step(NOTHING);
    let boss = field.boss.unwrap();
    assert_eq!((boss.phase, boss.hp, boss.leaving), (2, max * 2 / 3, false));
    let end = field.take_phases()[0];
    assert!(end.timed_out && !end.no_hit && end.bonus == 0);
    assert_eq!(field.score, score);
    assert!(field.take_sounds().contains(&Sound::PhaseBreak));
}

#[test]
fn a_zone_boss_out_of_time_in_its_last_phase_escapes_with_no_pod() {
    let mut field = boss_fight(3, ZONE_LEGS);
    let boss = field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 4;
    boss.phase = PHASES;
    boss.sway = PHASE_STEPS - 5;
    assert_eq!(field.boss_steps_left(), Some(5));
    let score = field.score;
    assert!(until_gone(&mut field) && field.boss.is_none());
    assert!(field.take_phases()[0].timed_out);
    // Round seventeen: it pays the 7 tenths the pilot destroyed.
    let share = field.deep(boss_points(field.base()) * 7 / 10);
    assert_eq!(field.score, score + share, "its share of the points");
    assert_eq!(field.tally.unwrap().escaped, Some(7));
    assert!(!field.cleared());
    assert!(field.pedestals.is_empty(), "no pod");
    assert_eq!(field.leg, Leg::Gate, "the leg still ends");
}

#[test]
fn a_warden_out_of_time_escapes_with_one_pod() {
    let mut field = boss_fight(2, 2);
    field.boss.as_mut().unwrap().sway = WARDEN_TIMEOUT;
    assert!(until_gone(&mut field));
    assert!(field.take_phases()[0].timed_out);
    assert_eq!(field.pedestals.len(), 1);
}

#[test]
fn a_clean_zone_boss_pays_no_hit_once_and_its_time_bonus() {
    let mut field = boss_fight(6, ZONE_LEGS);
    field.boss.as_mut().unwrap().armor_steps = 0;
    let (max, par) = (field.boss.unwrap().max_hp, field.boss.unwrap().par_steps());
    let score = field.score;
    for _ in 0..PHASES {
        while field.boss.is_some_and(|b| b.breaking > 0) {
            field.step(NOTHING);
        }
        strike(&mut field, max);
    }
    assert!(field.boss.is_none() && field.cleared());
    let tally = field.tally.unwrap();
    // Round seventeen: one NO-HIT for the whole fight, and the time
    // under par (two phase breaks long) pays.
    assert_eq!(tally.no_hit, field.deep(NO_HIT_POINTS));
    let fight = tally.steps;
    assert_eq!(fight, 2 * PHASE_BREAK_STEPS);
    assert_eq!(tally.time_bonus, field.deep(time_bonus_for(par, fight)));
    assert_eq!(
        tally.bonus(),
        tally.no_miss + tally.no_bomb + tally.chain_bonus + tally.no_hit + tally.time_bonus
    );
    assert_eq!(field.score, score + tally.boss + tally.bonus());
    // Three pods, the first of quality 2 or more.
    let pods: Vec<Item> = field.pedestals.iter().map(|p| p.item).collect();
    assert_eq!(pods.len(), ZONE_BOSS_PODS as usize);
    assert!(
        pods[0].info().quality >= 2 || pods[0].is_service(),
        "{pods:?}"
    );
}

#[test]
fn a_warden_pays_its_no_hit_once() {
    let mut field = boss_fight(2, 1);
    field.boss.as_mut().unwrap().armor_steps = 0;
    let max = field.boss.unwrap().max_hp;
    strike(&mut field, max);
    let ends = field.take_phases();
    assert_eq!(ends.len(), 1);
    assert_eq!(ends[0].bonus, field.deep(WARDEN_NO_HIT));
    assert_eq!(field.tally.unwrap().no_hit, ends[0].bonus);
}

#[test]
fn a_hit_marks_where_it_struck_while_it_flashes() {
    let mut field = boss_fight(2, ZONE_LEGS);
    let boss = field.boss.unwrap();
    let from = field.sounds.len();
    field.hurt_boss(10, Some((boss.x - 12.4, boss.y + 5.0)), from);
    assert_eq!(field.boss.unwrap().struck, Some((-12, 5)));
    assert_eq!(field.boss.unwrap().flash, FLASH_STEPS);
    for _ in 1..FLASH_STEPS {
        field.step(NOTHING);
        assert_eq!(field.boss.unwrap().struck, Some((-12, 5)));
    }
    // A bomb's hit (no point) flashes and keeps the last point; the
    // next hit with a point moves it.
    let from = field.sounds.len();
    field.hurt_boss(10, None, from);
    assert_eq!(field.boss.unwrap().struck, Some((-12, 5)));
    let boss = field.boss.unwrap();
    field.hurt_boss(10, Some((boss.x + 3.0, boss.y)), from);
    assert_eq!(field.boss.unwrap().struck, Some((3, 0)));
    for _ in 0..FLASH_STEPS {
        field.step(NOTHING);
    }
    assert_eq!(field.boss.unwrap().struck, None, "gone once the flash is");
    // A real shot sets it too.
    let boss = field.boss.unwrap();
    field.shots.push(Shot::fired(
        &Stats::default(),
        (boss.x + 8.0, boss.y + 30.0),
        0.0,
    ));
    let mut struck = None;
    for _ in 0..20 {
        field.step(NOTHING);
        struck = struck.or(field.boss.unwrap().struck);
    }
    let (dx, dy) = struck.expect("the shot struck");
    let (w, h) = boss.kind.size();
    let near = |d: i16, half: f32| f32::from(d.abs()) <= half + SHOT_H;
    assert!(near(dx, w / 2.0) && near(dy, h / 2.0), "{dx} {dy}");
}

#[test]
fn a_capped_hit_shows_armour_and_ticks_at_most_six_a_second() {
    let mut field = boss_fight(5, ZONE_LEGS);
    assert_eq!(field.boss.unwrap().armoured, u32::MAX);
    let mut ticks = 0;
    for _ in 0..60 {
        strike(&mut field, 400);
        ticks += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Armour)
            .count();
        field.step(NOTHING);
    }
    let boss = field.boss.unwrap();
    assert!(boss.capped > 0);
    assert_eq!(boss.armoured, 1, "steps since the last capped hit");
    assert!((1..=6).contains(&ticks), "{ticks} ticks");
    // A capped hit flashes too, and resets the count to 0.
    strike(&mut field, 400);
    let boss = field.boss.unwrap();
    assert_eq!((boss.armoured, boss.flash), (0, FLASH_STEPS));
    for step in 1..=5 {
        field.step(NOTHING);
        assert_eq!(field.boss.unwrap().armoured, step);
    }
}

#[test]
fn a_posed_attack_tells_as_its_break_ends() {
    // A first-form carrier: RING, then DARTS, whose bays open.
    let mut field = boss_fight(1, ZONE_LEGS);
    let boss = field.boss.as_mut().unwrap();
    boss.kind = BossKind::Carrier;
    boss.attack = Attack::Ring;
    boss.armor_steps = 0;
    let max = boss.max_hp;
    strike(&mut field, max / 2);
    assert_eq!(field.boss.unwrap().attack, Attack::Spawn);
    let mut told = 0;
    for _ in 0..PHASE_BREAK_STEPS {
        field.step(NOTHING);
        told += field
            .take_sounds()
            .iter()
            .filter(|&&s| s == Sound::Tell)
            .count();
    }
    assert_eq!(told, 1);
    assert_eq!(field.boss.unwrap().steps_to(Attack::Spawn), Some(0));
    // A first form alternates both in its third phase.
    strike(&mut field, max);
    let boss = field.boss.unwrap();
    assert_eq!((boss.phase, boss.attack), (3, Attack::Ring));
    assert!(boss.rotates());
}

#[test]
fn a_capped_spread_ticks_its_armour_once_a_step() {
    // Five capped hits in one step (a spread volley): one tick, then
    // none until `ARMOUR_SOUND_GAP` steps have passed.
    let mut field = boss_fight(5, ZONE_LEGS);
    let mut ticks = Vec::new();
    for _ in 0..=ARMOUR_SOUND_GAP {
        for _ in 0..5 {
            strike(&mut field, 400);
        }
        let sounds = field.take_sounds();
        ticks.push(sounds.iter().filter(|&&s| s == Sound::Armour).count());
        field.step(NOTHING);
        field.take_sounds();
    }
    let mut want = vec![0; ticks.len()];
    want[0] = 1;
    want[ARMOUR_SOUND_GAP as usize] = 1;
    assert_eq!(ticks, want);
}

#[test]
fn help_grows_before_leg_d_and_tapers_from_it() {
    assert_eq!((HELP_START, HELP_MAX, HELP_TAPER_LEG), (3, 3, 4));
    // A run that ends early in zone 1 adds one, up to the most.
    assert_eq!(next_help(0, 1, true), 1);
    assert_eq!(next_help(2, HELP_TAPER_LEG - 1, true), 3);
    assert_eq!(next_help(HELP_MAX, 2, true), HELP_MAX);
    // One that reaches leg D takes one away, down to none.
    assert_eq!(next_help(3, HELP_TAPER_LEG, true), 2);
    assert_eq!(next_help(1, 20, true), 0);
    assert_eq!(next_help(0, 20, true), 0);
    // CADET, assisted and SEEDED runs leave it alone.
    for (help, leg) in [(0, 1), (2, 1), (2, 9)] {
        assert_eq!(next_help(help, leg, false), help);
    }
}

/// Lose the ship in play and fly until the next one is in: whether it
/// came shielded.
fn next_launch_shielded(field: &mut Field) -> bool {
    field.enemies.clear();
    field.pending.clear();
    field.lives = START_LIVES;
    field.ship.shield = false;
    field.ship.invulnerable = 0;
    field.bullets.push(Bullet {
        x: field.ship.x,
        y: field.ship.y,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    assert_eq!(field.step(NOTHING), Event::ShipLost);
    while !field.ship.in_play() {
        field.bullets.clear();
        field.step(NOTHING);
    }
    field.ship.shield
}

#[test]
fn help_shields_the_first_ships_of_zone_one_only() {
    for help in 0..=HELP_MAX {
        let mut field = Field::new(4);
        field.set_help(help);
        assert_eq!(field.helped(), help > 0);
        assert_eq!(field.ship.shield, help > 0, "help {help}: the first ship");
        // Ships 2 to 4: shielded while within the help level.
        for ship in 2..=4 {
            assert_eq!(
                next_launch_shielded(&mut field),
                ship <= help,
                "help {help}, ship {ship}"
            );
        }
    }
    // Zone 2 has no help, whatever is left of it.
    let mut field = Field::new(4);
    field.set_help(HELP_MAX);
    field.set_zone(2);
    assert!(!next_launch_shielded(&mut field));
    // THIN HULL takes it, as it takes every shield.
    let mut field = Field::new(4);
    field.take_fracture(Fracture::ThinHull);
    field.set_help(HELP_MAX);
    assert!(!field.ship.shield);
    assert!(!next_launch_shielded(&mut field));
}

#[test]
fn game_speed_slows_the_enemy_world_and_not_the_ship() {
    let slow = Assist {
        speed: 70,
        shield: false,
    };
    assert_eq!(Assist::OFF.rate(), 1.0);
    assert!((slow.rate() - 0.7).abs() < 1e-6);
    let mut full = Field::new(8);
    let mut field = Field::new(8);
    field.set_assist(slow);
    assert!(field.assisted());
    assert!((field.world_rate() - 0.7).abs() < 1e-6);
    // With CADET the two multiply.
    let mut cadet = Field::new(8);
    cadet.set_pace(Pace::Cadet);
    cadet.set_assist(slow);
    assert!((cadet.world_rate() - CADET_RATE * 0.7).abs() < 1e-6);
    let right = Held {
        right: true,
        ..NOTHING
    };
    for _ in 0..300 {
        full.step(right);
        field.step(right);
    }
    // The wave clock runs at 70 %; the ship keeps its full speed.
    assert_eq!(full.clock, 300);
    assert_eq!(field.clock, clock_at_rate(0.7, 300));
    assert_eq!(field.ship.x, full.ship.x);
    // The guns' emplacements still meet the slower turrets.
    for rate in [0.7_f32, 0.8, 0.9] {
        for clock in [0, 1, 59, 600, 1_799] {
            let s = steps_to_rate(rate, clock);
            assert!(clock_at_rate(rate, s) >= clock);
            assert!(s == 0 || clock_at_rate(rate, s - 1) < clock);
        }
    }
}

#[test]
fn extra_shield_comes_once_a_zone_even_under_thin_hull() {
    let assist = Assist {
        speed: 100,
        shield: true,
    };
    let mut field = Field::new(6);
    field.take_fracture(Fracture::ThinHull);
    field.set_assist(assist);
    assert!(field.assisted());
    assert!(field.ship.shield, "zone 1's, at once");
    field.ship.shield = false;
    field.start_stage(2);
    assert!(!field.ship.shield, "one a zone");
    field.start_stage(zone_stage(2, 1));
    assert!(field.ship.shield, "zone 2's, THIN HULL or not");
    // Without it, nothing.
    let mut field = Field::new(6);
    field.start_stage(zone_stage(2, 1));
    assert!(!field.ship.shield);
}

#[test]
fn a_cadet_boss_fight_is_three_fifths_as_long() {
    for (zone, leg, normal) in [
        (1, ZONE_LEGS, ARMOR_MIN_EARLY),
        (2, ZONE_LEGS, ARMOR_MIN_EARLY),
        (3, ZONE_LEGS, ARMOR_MIN_STEPS),
        (1, 1, WARDEN_ARMOR_STEPS),
        (4, 2, WARDEN_ARMOR_STEPS),
    ] {
        let full = boss_fight(zone, leg);
        assert_eq!(full.boss.unwrap().armor_steps, normal);
        let cadet = cadet_boss_fight(zone, leg);
        assert_eq!(
            cadet.boss.unwrap().armor_steps,
            normal * CADET_ARMOR.0 / CADET_ARMOR.1,
            "zone {zone} leg {leg}"
        );
    }
    // 30 s -> 18 s, the early 26 s -> 15.6 s, a warden's 10 s -> 6 s.
    assert_eq!(ARMOR_MIN_STEPS * CADET_ARMOR.0 / CADET_ARMOR.1, 1_080);
    assert_eq!(ARMOR_MIN_EARLY * CADET_ARMOR.0 / CADET_ARMOR.1, 936);
    assert_eq!(WARDEN_ARMOR_STEPS * CADET_ARMOR.0 / CADET_ARMOR.1, 360);
    // Under the same strong fire (a two-hundredth of its hit points a
    // step) a CADET zone boss falls well before a NORMAL one, still
    // through all three phases.
    let fight = |mut field: Field| {
        let hp = field.boss.unwrap().max_hp;
        let (mut steps, mut phases) = (0, Vec::new());
        while field.boss.is_some() && steps < 4_000 {
            field.bullets.clear();
            strike(&mut field, (hp / 200).max(1));
            field.step(NOTHING);
            phases.extend(field.take_phases().into_iter().map(|p| p.phase));
            steps += 1;
        }
        (steps, phases)
    };
    let (normal, _) = fight(boss_fight(3, ZONE_LEGS));
    let (cadet, phases) = fight(cadet_boss_fight(3, ZONE_LEGS));
    assert_eq!(phases, [1, 2, 3]);
    // (Measured 522 against 982 steps: the floor's tenth lets some
    // through either way.)
    assert!(
        (normal * 40..=normal * 70).contains(&(cadet * 100)),
        "CADET {cadet}, NORMAL {normal}"
    );
}

/// [`boss_fight`] in CADET.
fn cadet_boss_fight(zone: u32, leg: u32) -> Field {
    let mut field = Field::new(7);
    field.set_pace(Pace::Cadet);
    field.set_zone(zone);
    field.stage = zone_stage(zone, leg);
    field.node = if leg == ZONE_LEGS {
        Node::Boss
    } else {
        Node::Normal
    };
    field.leg = Leg::Boss;
    field.script.clear();
    field.enemies.clear();
    field.pending.clear();
    field.ship.invulnerable = u32::MAX;
    field.start_boss();
    field.boss.as_mut().unwrap().y = BOSS_Y;
    field.take_sounds();
    field
}

/// A field run to gate `gate` of seed 23 with some gear on, waiting
/// there.
fn geared_gate(gate: u32) -> Field {
    let mut field = Field::new(23);
    field.items = vec![Item::FusionCell, Item::CoolantLoop];
    field.claimed = Item::FusionCell.bit() | Item::CoolantLoop.bit();
    field.restat();
    field.start_stage(zone_stage(gate, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    field.score = 4_321_987_654;
    field.scrap = 17;
    field.ship.family = Family::Ray;
    field.ship.level = 1;
    field.combat = 9_000;
    field.leave_stage();
    field.take_sounds();
    field
}

#[test]
fn a_run_save_reads_back_as_written() {
    let mut field = geared_gate(5);
    field.take_fracture(Fracture::Crowded);
    field.take_fracture(Fracture::Crowded);
    field.take_fracture(Fracture::SecondWind);
    field.set_assist(Assist {
        speed: 80,
        shield: true,
    });
    let save = field.gate_save().expect("a gate save");
    assert_eq!((save.gate, save.flight), (5, false));
    assert_eq!(save.score, 4_321_987_654, "64-bit");
    let text = save.to_text();
    assert!(
        text.starts_with(&format!("v={RUN_SAVE_VERSION};")),
        "{text}"
    );
    assert!(text.contains("fr=C2H0W1T0;"), "{text}");
    assert_eq!(RunSave::parse(&text), Some(save.clone()));
    // Unknown keys (the game's splits) are ignored.
    let more = format!("{text}splits=1,2,3;");
    assert_eq!(RunSave::parse(&more), Some(save.clone()));
    // In flight, with the card the dive took.
    assert!(field.pick_boon(0));
    assert!(field.dive_with(Some(0)));
    let flight = field.flight_save().expect("a flight save");
    assert!(flight.flight && flight.card.is_some() && flight.boon.is_some());
    assert_eq!(RunSave::parse(&flight.to_text()), Some(flight));
}

#[test]
fn a_bad_save_line_never_flies() {
    let save = geared_gate(3).gate_save().unwrap();
    let text = save.to_text();
    let swap = |from: &str, to: &str| {
        assert!(text.contains(from), "{from}");
        text.replace(from, to)
    };
    for bad in [
        swap("v=2;", "v=1;"),
        swap("v=2;", ""),
        swap("lives=", "ships="),
        swap(&format!("lives={};", save.lives), "lives=0;"),
        swap(&format!("lives={};", save.lives), "lives=9;"),
        swap(&format!("lives={};", save.lives), "lives=two;"),
        swap("gun=R;", "gun=X;"),
        swap("fr=C0H0W0T0;", "fr=C4H0W0T0;"),
        swap("fr=C0H0W0T0;", "fr=C0H0;"),
        swap("assist=100.0;", "assist=55.0;"),
        swap("items=", "items=999."),
        swap("flight=0;", "flight=1;"),
        swap("mode=n;", "mode=q;"),
        text[..text.len() / 2].to_string(),
    ] {
        assert_eq!(RunSave::parse(&bad), None, "{bad}");
    }
}

/// Fly `field` on until the next zone's leg A starts.
fn to_next_zone(field: &mut Field) {
    for _ in 0..1_000 {
        if field.step(NOTHING) == Event::ZoneStart {
            return;
        }
    }
    panic!("no next zone");
}

#[test]
fn a_resumed_gate_flies_the_same_next_zone() {
    // G18: save, reload, continue gives the same next zone (map, pods,
    // bosses) as not reloading.
    for gate in [1, 3, FRACTURE_GATE, 6] {
        let mut field = geared_gate(gate);
        field.take_fracture(Fracture::HeavySky);
        let save = field.gate_save().unwrap();
        let text = save.to_text();
        let mut resumed = Field::resume(&RunSave::parse(&text).unwrap());
        assert_eq!(resumed.leg, Leg::Gate);
        assert_eq!(resumed.gate, field.gate, "gate {gate}");
        assert_eq!(resumed.fracture_cards(), field.fracture_cards());
        assert_eq!(resumed.take_sounds(), [], "no arrival again");
        for f in [&mut field, &mut resumed] {
            assert!(f.pick_boon(0));
            let card = (!f.fracture_cards().is_empty()).then_some(0);
            assert!(f.dive_with(card));
            to_next_zone(f);
        }
        assert_eq!(resumed.zone(), gate + 1);
        assert_eq!(resumed.map, field.map, "gate {gate}");
        assert_eq!(resumed.script, field.script);
        assert_eq!(resumed.boss_offer, field.boss_offer);
        assert_eq!(resumed.boss_kind(), field.boss_kind());
        assert_eq!(resumed.next_zone_boss(), field.next_zone_boss());
        assert_eq!(resumed.multiplier_milli(), field.multiplier_milli());
        assert_eq!(resumed.difficulty(), field.difficulty());
        assert_eq!(
            (resumed.score, resumed.lives, resumed.bombs, resumed.scrap),
            (field.score, field.lives, field.bombs, field.scrap)
        );
        assert_eq!(resumed.items, field.items);
        assert_eq!(resumed.fractures, field.fractures);
        assert_eq!(resumed.ship.family, field.ship.family);
    }
}

#[test]
fn a_flight_resume_costs_a_ship_or_waits_at_the_gate() {
    let mut field = geared_gate(FRACTURE_GATE);
    assert!(field.pick_boon(0));
    let cards = field.fracture_cards();
    assert!(field.dive_with(Some(1)));
    let save = field.flight_save().unwrap();
    assert_eq!(save.card, Some(cards[1]));
    // With ships to spare: the next zone, a ship less.
    let mut resumed = Field::resume(&save);
    assert_eq!(resumed.lives, field.lives - 1);
    assert_eq!(resumed.fractures, field.fractures);
    to_next_zone(&mut resumed);
    to_next_zone(&mut field);
    assert_eq!(resumed.zone(), FRACTURE_GATE + 1);
    assert_eq!(resumed.map, field.map);
    assert_eq!(resumed.script, field.script);
    // With one ship left: back at the gate, the boon used, the card
    // back on offer, no ship taken.
    let last = RunSave { lives: 1, ..save };
    let mut gate = Field::resume(&last);
    assert_eq!((gate.leg, gate.lives), (Leg::Gate, 1));
    assert_eq!(gate.fractures.taken(), 0);
    assert_eq!(gate.fracture_cards(), cards);
    assert!(gate.gate.as_ref().unwrap().open(), "the boon is used");
    assert!(!gate.pick_boon(0));
    assert!(gate.dive_with(Some(1)));
}

#[test]
fn a_save_keeps_the_run_kind_and_only_choosing_gates_save() {
    // A SEEDED run comes back SEEDED, its help with it.
    let code = SeedCode::from_seed(23);
    let mut field = Field::seeded(code, Setup::default());
    field.set_help(2);
    field.start_stage(zone_stage(2, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    field.leave_stage();
    let save = field.gate_save().unwrap();
    assert!(save.seeded && save.help == 2);
    let resumed = Field::resume(&save);
    assert!(resumed.is_seeded() && resumed.helped());
    assert_eq!(resumed.code(), field.code());
    // A gate that banks itself (CADET, DAILY at FIRST LIGHT) saves
    // nothing, nor does a banked run.
    let cadet = at_gate(Pace::Cadet, FIRST_LIGHT);
    assert_eq!(cadet.gate_save(), None);
    let mut banked = gate_open(2);
    assert!(banked.bank());
    assert_eq!(banked.gate_save(), None);
    // Away from a gate there is nothing to save.
    assert_eq!(Field::new(3).gate_save(), None);
    assert_eq!(gate_open(2).flight_save(), None, "not yet dived");
}

// Phase 4: the boss challenge beacon, champion tints and the wardens'
// own hit boxes.

#[test]
fn a_beacon_stands_on_leg_c_from_zone_three_in_a_fights_place() {
    let (mut zones, mut beacons) = (0, 0);
    for seed in 1..=200 {
        for zone in 1..=12 {
            let map = Map::new(seed, zone);
            let found: Vec<(usize, usize)> = (0..ZONE_LEGS as usize)
                .flat_map(|leg| (0..LANES).map(move |lane| (leg, lane)))
                .filter(|&(leg, lane)| map.nodes[leg][lane] == Some(Node::Beacon))
                .collect();
            assert!(found.len() <= 1, "seed {seed} zone {zone}: {found:?}");
            if zone < route::BEACON_FROM {
                assert!(found.is_empty(), "seed {seed} zone {zone}");
                continue;
            }
            zones += 1;
            let Some(&(leg, lane)) = found.first() else {
                assert_eq!(map.beacon(), None);
                continue;
            };
            beacons += 1;
            assert_eq!(
                (leg, map.beacon()),
                (2, Some(lane)),
                "seed {seed} zone {zone}"
            );
            // Opt-in: every leg B node leading to it leads elsewhere too.
            for (b, _) in map.next(1, MIDDLE) {
                let next = map.next(2, b);
                if next.iter().any(|&(c, _)| c == lane) {
                    assert!(next.len() >= 2, "seed {seed} zone {zone}: forced");
                }
            }
            // Every path still holds a fight at B or C.
            for (b, c) in map.paths() {
                let fights =
                    |leg: usize, lane: usize| map.nodes[leg][lane].is_some_and(Node::fights);
                assert!(fights(1, b) || fights(2, c), "seed {seed} zone {zone}");
            }
        }
    }
    // About three zones in ten from zone 3 offer it: those whose leg C
    // holds a fight every way can pass by.
    let share = beacons as f32 / zones as f32;
    assert!((0.25..=0.4).contains(&share), "{beacons} of {zones}");
}

#[test]
fn locks_never_move_the_beacon() {
    for seed in 1..=60 {
        for zone in route::BEACON_FROM..=10 {
            let locked = Map::with(
                seed,
                zone,
                Unlocks {
                    shop: false,
                    derelict: false,
                },
            );
            assert_eq!(locked.beacon(), Map::new(seed, zone).beacon());
        }
    }
}

#[test]
fn the_dive_card_knows_the_next_zones_beacon_and_tint() {
    let mut field = Field::new(41);
    let mut seen = [false; 2];
    for zone in 1..=12 {
        field.set_zone(zone);
        let next = Map::new(41, zone + 1).beacon();
        assert_eq!(
            field.next_zone_beacon(),
            next.map(|_| Tint::of(41, zone + 1)),
            "zone {zone}"
        );
        seen[usize::from(next.is_some())] = true;
        // The lane map reads this zone's the same way, lit or not.
        let here = field.map.beacon().map(|_| Tint::of(41, zone));
        assert_eq!(field.zone_beacon(), here, "zone {zone}");
        assert_eq!(field.champion_tint(), None, "unlit");
        field.light_beacon();
        assert_eq!(field.champion_tint(), Some(Tint::of(41, zone)));
        field.beacon = false;
    }
    assert_eq!(seen, [true, true], "some zones offer it, some do not");
    // Every tint comes up, from the seed alone.
    let tints: std::collections::HashSet<Tint> = (1..=40).map(|zone| Tint::of(41, zone)).collect();
    assert_eq!(tints.len(), Tint::ALL.len());
    for tint in Tint::ALL {
        assert!(
            tint.name().len() <= 5 && tint.about().len() <= 20,
            "{tint:?}"
        );
    }
}

/// Zone `zone`'s run (seed 7) starting its leg C on the beacon.
fn beacon_flown(zone: u32) -> Field {
    let mut field = Field::new(7);
    field.set_zone(zone);
    field.next_node = Some(Node::Beacon);
    field.start_stage(zone_stage(zone, 3));
    assert_eq!(field.node, Node::Beacon);
    field
}

#[test]
fn flying_the_beacon_crowns_the_zone_boss_until_the_gate() {
    let mut field = beacon_flown(4);
    assert!(field.beacon_lit());
    // Leg C ends with a plain warden.
    field.leg = Leg::Boss;
    field.start_boss();
    let warden = field.boss.unwrap();
    assert!(warden.warden.is_some() && warden.champion.is_none());
    // Leg D's zone boss is the champion, in the zone's tint.
    field.boss = None;
    field.start_stage(zone_stage(4, ZONE_LEGS));
    assert!(field.beacon_lit());
    field.leg = Leg::Boss;
    field.start_boss();
    assert!(field.champion_tint().is_some(), "known before it spawns");
    assert_eq!(field.boss.unwrap().champion, field.champion_tint());
    // The gate puts it out.
    field.boss = None;
    field.leave_stage();
    assert_eq!(field.leg, Leg::Gate);
    assert!(!field.beacon_lit());
    assert_eq!(field.champion_tint(), None);
    // Unflown, the zone boss is plain.
    let plain = boss_fight(4, ZONE_LEGS);
    assert!(!plain.beacon_lit());
    assert_eq!(plain.boss.unwrap().champion, None);
}

/// [`boss_fight`]'s zone boss of zone `zone`, crowned `tint` (the
/// beacon lit).
fn champion_fight(zone: u32, tint: Tint) -> Field {
    let mut field = boss_fight(zone, ZONE_LEGS);
    field.light_beacon();
    field.boss.as_mut().unwrap().crown(tint);
    field
}

/// The gap the zone boss of `field` sets after its next volley, its
/// attack made `attack`.
fn next_gap(mut field: Field, attack: Attack) -> u32 {
    let boss = field.boss.as_mut().unwrap();
    boss.attack = attack;
    boss.volley_timer = 1;
    boss.attack_left = ATTACK_STEPS;
    field.step(NOTHING);
    field.boss.unwrap().volley_timer
}

#[test]
fn ember_fires_a_level_harder_and_quick_a_fifth_sooner() {
    let fifth = |gap: u32| gap * QUICK_GAP.0 / QUICK_GAP.1;
    for zone in [3, 5, 8] {
        let d = boss_fight(zone, ZONE_LEGS).difficulty();
        assert_eq!(
            next_gap(boss_fight(zone, ZONE_LEGS), Attack::Fan),
            fan_gap(d)
        );
        let hotter = (d + EMBER_DANGER).min(DANGER_MAX);
        let ember = champion_fight(zone, Tint::Ember);
        assert_eq!(next_gap(ember, Attack::Fan), fan_gap(hotter), "zone {zone}");
        let quick = |attack| next_gap(champion_fight(zone, Tint::Quick), attack);
        assert_eq!(quick(Attack::Fan), fifth(fan_gap(d)).max(FAN_GAP_FLOOR));
        assert_eq!(
            quick(Attack::Stream),
            fifth(stream_gap(d)).max(STREAM_GAP_FLOOR)
        );
        assert_eq!(quick(Attack::Ring), fifth(RING_GAP));
        assert_eq!(quick(Attack::Sweep), fifth(SWEEP_GAP));
    }
    // A QUICK sweep still ends before the next starts, and no gap goes
    // under its table's floor.
    assert!(SWEEP_SHOTS * SWEEP_SPACING < fifth(SWEEP_GAP));
    let quick = champion_fight(3, Tint::Quick).boss.unwrap();
    for d in 0..=DANGER_MAX {
        assert!(quick.gap(fan_gap(d), FAN_GAP_FLOOR) >= FAN_GAP_FLOOR);
        assert!(quick.gap(stream_gap(d), STREAM_GAP_FLOOR) >= STREAM_GAP_FLOOR);
    }
}

#[test]
fn gilt_has_half_again_the_hull_and_the_time_to_spend_it() {
    let plain = boss_fight(3, ZONE_LEGS).boss.unwrap();
    let gilt = champion_fight(3, Tint::Gilt).boss.unwrap();
    let half_again = |n: u32| n * GILT_HP.0 / GILT_HP.1;
    assert_eq!(gilt.max_hp, half_again(plain.max_hp));
    assert_eq!(
        (gilt.hp, gilt.armor_steps),
        (gilt.max_hp, half_again(plain.armor_steps))
    );
    assert_eq!(gilt.phase_left(), Some(half_again(PHASE_STEPS)));
    assert_eq!(gilt.overload_at(), half_again(FINAL_OVERLOAD));
    // Its three phases end before its overload guard, as a plain one's.
    assert!(3 * half_again(PHASE_STEPS) + 2 * PHASE_BREAK_STEPS < gilt.overload_at());
    // EMBER and QUICK keep the hull.
    for tint in [Tint::Ember, Tint::Quick] {
        let boss = champion_fight(3, tint).boss.unwrap();
        assert_eq!(
            (boss.max_hp, boss.armor_steps),
            (plain.max_hp, plain.armor_steps)
        );
        assert_eq!(boss.overload_at(), FINAL_OVERLOAD);
    }
    // Under the same strong fire a GILT boss lasts about half again as
    // long, through all three phases.
    let fight = |mut field: Field| {
        let hp = plain.max_hp;
        let (mut steps, mut phases) = (0, Vec::new());
        while field.boss.is_some() && steps < 6_000 {
            field.bullets.clear();
            strike(&mut field, (hp / 200).max(1));
            field.step(NOTHING);
            phases.extend(field.take_phases().into_iter().map(|p| p.phase));
            steps += 1;
        }
        (steps, phases)
    };
    let (normal, _) = fight(boss_fight(3, ZONE_LEGS));
    let (longer, phases) = fight(champion_fight(3, Tint::Gilt));
    assert_eq!(phases, [1, 2, 3]);
    assert!(
        (normal * 130..=normal * 170).contains(&(longer * 100)),
        "GILT {longer}, plain {normal}"
    );
}

/// Down the zone boss of `field` phase by phase with no hit taken.
fn down_clean(field: &mut Field) {
    field.boss.as_mut().unwrap().armor_steps = 0;
    let max = field.boss.unwrap().max_hp;
    for _ in 0..PHASES {
        while field.boss.is_some_and(|b| b.breaking > 0) {
            field.step(NOTHING);
        }
        strike(field, max);
    }
    assert!(field.boss.is_none() && field.cleared());
}

#[test]
fn a_champion_pays_a_pod_more_and_twice_the_scrap_and_no_hit() {
    let scrap = |field: &Field| {
        field
            .drops
            .iter()
            .filter(|d| d.item == Pickup::Scrap)
            .count() as u32
    };
    for tint in Tint::ALL {
        let mut field = champion_fight(6, tint);
        field.boss_offer = None;
        down_clean(&mut field);
        // Round seventeen: the whole fight's NO-HIT, twice over.
        let paid = field.deep(NO_HIT_POINTS * u64::from(CHAMPION_PAY));
        let tally = field.tally.unwrap();
        assert_eq!(tally.no_hit, paid, "{tint:?}");
        assert_eq!(scrap(&field), BOSS_SCRAP * CHAMPION_PAY, "{tint:?}");
        // Four pods inside the field, the first two of quality 2 or more.
        let pods: Vec<Item> = field.pedestals.iter().map(|p| p.item).collect();
        assert_eq!(pods.len(), (ZONE_BOSS_PODS + CHAMPION_PODS) as usize);
        for pod in &pods[..=CHAMPION_PODS as usize] {
            assert!(pod.info().quality >= 2 || pod.is_service(), "{pods:?}");
        }
        let half = items::PEDESTAL_SIZE / 2.0;
        for pod in &field.pedestals {
            assert!(pod.x - half >= 0.0 && pod.x + half <= WIDTH, "{}", pod.x);
        }
    }
    // A plain zone boss: three pods and its scrap, as before.
    let mut field = boss_fight(6, ZONE_LEGS);
    down_clean(&mut field);
    assert_eq!(scrap(&field), BOSS_SCRAP);
    assert_eq!(field.pedestals.len(), ZONE_BOSS_PODS as usize);
}

#[test]
fn the_beacon_run_draws_its_extra_pod_as_leg_d_starts() {
    let mut lit = beacon_flown(5);
    lit.start_stage(zone_stage(5, ZONE_LEGS));
    let mut plain = Field::new(7);
    plain.set_zone(5);
    plain.start_stage(zone_stage(5, ZONE_LEGS));
    let count = |f: &Field| f.boss_offer.as_ref().map(|(_, pods)| pods.len());
    assert_eq!(count(&lit), Some((ZONE_BOSS_PODS + CHAMPION_PODS) as usize));
    assert_eq!(count(&plain), Some(ZONE_BOSS_PODS as usize));
}

#[test]
fn a_warden_is_hit_on_its_own_hull() {
    for zone in 1..=6 {
        for leg in 1..ZONE_LEGS {
            let boss = boss_fight(zone, leg).boss.unwrap();
            let warden = boss.warden.unwrap();
            assert_eq!(boss.size(), warden.size(), "zone {zone} leg {leg}");
            let rect = boss.rect();
            assert_eq!((rect.w, rect.h), warden.size());
            // It fires from its own hull's foot and comes in from just
            // above the field.
            assert_eq!(boss.muzzle().1, boss.y + warden.size().1 / 2.0);
            let fresh = Boss::warden(4, boss.kind, zone, (warden, Attack::Fan));
            assert_eq!(fresh.y, -warden.size().1);
        }
    }
    // The plan's hulls (2.6): SKIFF 40 x 20, PICKET 32 x 28.
    assert_eq!(Warden::Skiff.size(), (40.0, 20.0));
    assert_eq!(Warden::Picket.size(), (32.0, 28.0));
    // A zone boss keeps its kind's.
    let boss = boss_fight(3, ZONE_LEGS).boss.unwrap();
    assert_eq!(boss.size(), boss.kind.size());
}

#[test]
fn the_beacon_needs_no_save_field_it_is_out_at_every_gate() {
    // Saves are made only at a gate or in flight from it, and the
    // beacon goes out at the gate, so a resumed run is as unlit as the
    // one that saved, and `RUN_SAVE_VERSION` stays.
    let mut field = beacon_flown(4);
    field.start_stage(zone_stage(4, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    assert!(field.beacon_lit());
    field.leave_stage();
    assert_eq!(field.leg, Leg::Gate);
    assert!(!field.beacon_lit());
    let save = field.gate_save().unwrap();
    let resumed = Field::resume(&RunSave::parse(&save.to_text()).unwrap());
    assert!(!resumed.beacon_lit());
    assert_eq!(resumed.gate_save(), Some(save));
    assert_eq!(RUN_SAVE_VERSION, 2, "only rules round 11 moved it");
}

// Phase 5: late variety (2.7).

/// An empty field in zone `zone` (its leg B, a fight), nothing scripted.
fn late_field(zone: u32) -> Field {
    let mut field = empty();
    field.stage = zone_stage(zone, 2);
    field.script.clear();
    field
}

#[test]
fn a_stacker_dives_glows_and_fires_one_stack_on_one_line() {
    let mut field = late_field(4);
    field.ship.x = 150.0;
    field.spawn(Wave::Stackers { x: 60.0, count: 1 }, None);
    let mut glowing = 0;
    let mut fired = false;
    for _ in 0..400 {
        let stacker = field
            .enemies
            .iter()
            .find(|e| e.kind == Kind::Stacker)
            .copied();
        if let Some(stacker) = stacker
            && let Some(lead) = stacker.stack_left()
        {
            assert!(stacker.stack_lead());
            assert!(lead <= STACK_LEAD);
            assert_eq!(stacker.y, STACK_Y, "it holds at its height");
            glowing += 1;
        }
        field.ship.invulnerable = 10;
        field.step(NOTHING);
        if !fired && !field.bullets.is_empty() {
            fired = true;
            // Three bullets on the one line to the ship, at the stack's
            // speeds.
            let mut speeds: Vec<f32> = field.bullets.iter().map(|b| b.vx.hypot(b.vy)).collect();
            speeds.sort_by(f32::total_cmp);
            assert_eq!(speeds.len(), 3);
            for (speed, want) in speeds.iter().zip(STACK_SPEEDS) {
                assert!((speed - want).abs() < 1e-3, "{speeds:?}");
            }
            let headings: Vec<f32> = field.bullets.iter().map(|b| b.vx.atan2(b.vy)).collect();
            assert!(headings.iter().all(|h| (h - headings[0]).abs() < 1e-4));
            let (sx, sy) = field.ship.pos();
            let want = (sx - 60.0).atan2(sy - STACK_Y);
            assert!((headings[0] - want).abs() < 0.05, "aimed at the ship");
        }
    }
    assert!(fired, "it fired");
    assert_eq!(glowing, STACK_LEAD, "the nose glows for the whole lead");
    // It climbed away.
    assert!(field.enemies.iter().all(|e| e.kind != Kind::Stacker));
}

#[test]
fn the_late_kinds_never_fire_near_the_ship_nor_late() {
    // Both hold far above anywhere the ship can be.
    const { assert!(PLAYER_TOP - STACK_Y >= SAFE_FIRE_DISTANCE) };
    const { assert!(PLAYER_TOP - (WALL_Y + 20.0) >= SAFE_FIRE_DISTANCE) };
    // A stack due under a bomb is lost, never fired late.
    let mut field = late_field(4);
    field.spawn(Wave::Stackers { x: 120.0, count: 1 }, None);
    let mut lost = false;
    for _ in 0..400 {
        let glowing = field.enemies.iter().any(|e| e.stack_lead());
        field.bomb_steps = if glowing { 5 } else { 0 };
        lost |= glowing;
        field.step(NOTHING);
        assert!(field.bullets.is_empty());
    }
    assert!(lost && field.enemies.is_empty());
}

#[test]
fn every_wall_leaves_one_gap_and_blocks_the_rest() {
    // Two bullets this far apart (centre to centre) or more let a MICRO
    // HULL through.
    let need = 2.0 * (items::HIT_MIN + BULLET_R);
    for gap in [WALL_EDGE, 77.0, WIDTH / 2.0, 181.5, WIDTH - WALL_EDGE] {
        let mut xs = wall_xs(gap);
        assert!(xs.len() <= 30, "{}", xs.len());
        xs.sort_by(f32::total_cmp);
        let open: Vec<f32> = xs
            .windows(2)
            .map(|w| w[1] - w[0])
            .filter(|&d| d >= need)
            .collect();
        assert_eq!(open.len(), 1, "gap {gap}: one opening");
        let clear = open[0] - 2.0 * BULLET_R;
        assert!(clear >= 24.0 && (clear - WALL_GAP).abs() < 1e-3, "{clear}");
        // Nothing passes at the sides either: the ship's furthest place
        // each way is in a bullet's reach.
        let reach = items::HIT_MIN + BULLET_R;
        assert!(xs.iter().any(|x| (x - SHIP_LEFT).abs() < reach));
        assert!(xs.iter().any(|x| (x - SHIP_RIGHT).abs() < reach));
    }
}

/// A waller crossing an empty zone 6 field, the ship steered to `park`
/// (or to each marked gap when `None`): the walls' gaps as they drop,
/// the marks seen as they were fixed, and the hits.
fn waller_run(park: Option<f32>, left: bool) -> (Vec<f32>, Vec<f32>, u32) {
    let mut field = late_field(6);
    field.ship.y = 250.0;
    field.spawn(Wave::Waller { left, y: WALL_Y }, None);
    let (mut gaps, mut marks) = (Vec::new(), Vec::new());
    let mut target = WIDTH / 2.0;
    for _ in 0..900 {
        if let Some(&(gap, steps)) = field.wall_marks().first() {
            if steps == WALL_LEAD {
                marks.push(gap);
            }
            target = gap;
        }
        let before = field.bullets.len();
        field.lives = 3;
        let x = park.unwrap_or(target);
        field.step(Held {
            target: Some((x, 250.0)),
            ..NOTHING
        });
        if field.bullets.len() > before + 10 {
            let mut xs: Vec<f32> = field.bullets.iter().map(|b| b.x).collect();
            xs.sort_by(f32::total_cmp);
            let wide = xs
                .windows(2)
                .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
                .unwrap();
            gaps.push((wide[0] + wide[1]) / 2.0);
        }
        if field.enemies.is_empty() && field.bullets.is_empty() {
            break;
        }
    }
    (gaps, marks, field.hits)
}

#[test]
fn a_wallers_walls_come_marked_and_a_safe_path_runs_through_each_gap() {
    for left in [true, false] {
        let (gaps, marks, hits) = waller_run(None, left);
        assert!(gaps.len() >= 2, "{left}: {gaps:?}");
        assert_eq!(hits, 0, "{left}: following the marks is safe");
        // Each wall was marked `WALL_LEAD` steps ahead, at its gap.
        assert_eq!(marks.len(), gaps.len());
        for (mark, wall) in marks.iter().zip(&gaps) {
            assert!((mark - wall).abs() < 1e-3, "{mark} {wall}");
        }
        for gap in &gaps {
            assert!((WALL_EDGE..=WIDTH - WALL_EDGE).contains(gap));
        }
        for w in gaps.windows(2) {
            assert!((w[1] - w[0]).abs() <= WALL_SHIFT + 1e-3, "{gaps:?}");
        }
        // Sitting still well off the first gap is hit.
        let far = if gaps[0] < WIDTH / 2.0 { 220.0 } else { 20.0 };
        let (_, _, hits) = waller_run(Some(far), left);
        assert!(hits > 0, "{left}: a wall is a wall");
    }
}

#[test]
fn a_wall_waits_while_the_field_is_too_full_to_read() {
    let mut field = late_field(6);
    field.spawn(
        Wave::Waller {
            left: true,
            y: WALL_Y,
        },
        None,
    );
    let mut waited = 0;
    for _ in 0..600 {
        field.ship.invulnerable = 10;
        while field.bullets.len() < BULLETS_READABLE - 10 {
            // Still, where the ship never goes.
            field.bullets.push(bullet_at(2.0, 300.0));
        }
        field.step(NOTHING);
        assert!(field.bullets.len() <= BULLETS_READABLE);
        waited += field.wall_marks().iter().filter(|m| m.1 == 1).count();
    }
    assert!(waited > 100, "the wall held its mark: {waited}");
}

#[test]
fn the_late_kinds_are_taught_alone_then_join_from_their_zones() {
    for seed in 1..=30 {
        for zone in 1..=9 {
            for leg in 1..=3 {
                let stage = zone_stage(zone, leg);
                let d = difficulty(stage);
                let budget = stages::budget(d);
                let plan = stages::plan_leg(d, &mut plan_rng(seed, stage), zone, leg, budget);
                let names: Vec<&str> = plan.iter().map(|p| p.block.name).collect();
                for (from, block) in &stages::LATE_BLOCKS {
                    if zone < *from {
                        assert!(!names.contains(&block.name), "{zone}: {}", block.name);
                    }
                }
                match (zone, leg) {
                    (stages::STACKER_ZONE, 1) => assert_eq!(names[0], "stackers"),
                    (stages::WALLER_ZONE, 1) => assert_eq!(names[0], "waller"),
                    _ => {}
                }
                if zone < stages::STACKER_ZONE {
                    // Before the late kinds, plans are as they were.
                    let old = stages::plan_budget(d, &mut plan_rng(seed, stage), zone, budget);
                    assert_eq!(plan, old);
                }
            }
        }
    }
    // Taught alone: nothing else comes in within the teach block's span.
    let mut field = Field::new(3);
    field.start_stage(zone_stage(stages::STACKER_ZONE, 1));
    assert!(matches!(field.script[0].wave, Wave::Stackers { .. }));
    let first = field.script[0].at;
    let next = field.script.iter().find(|c| c.at > first).unwrap();
    assert!(next.at >= first + stages::LATE_BLOCKS[0].1.span);
    // The twist's stackers are led by an elite.
    let placed = stages::Placed {
        at: stages::FIRST_CUE,
        block: &stages::LATE_BLOCKS[2].1,
        mirror: false,
        shift: 0.0,
    };
    assert!(
        placed
            .cues()
            .any(|c| matches!(c.wave, Wave::Stackers { .. }) && c.elite == Some(Elite::Armoured))
    );
}

/// Fly every late block, both ways round, on the field `make` gives,
/// with the autopilot (no fire, so every gun keeps firing): no hits, and
/// never more bullets than `BULLETS_READABLE`.
fn dodge_late_blocks(make: impl Fn() -> Field) {
    for (_, block) in &stages::LATE_BLOCKS {
        for mirror in [false, true] {
            let mut field = make();
            let placed = stages::Placed {
                at: stages::FIRST_CUE,
                block,
                mirror,
                shift: 0.0,
            };
            field.script = placed.cues().collect();
            field.script.sort_by_key(|c| c.at);
            let (mut hits, mut most) = (0, 0);
            for _ in 0..(stages::FIRST_CUE + block.span + 500) / REPLAN {
                hits += dodge(&mut field, REPLAN);
                most = most.max(field.bullets.len());
            }
            let d = field.difficulty();
            assert_eq!(hits, 0, "{} {mirror} at {d}", block.name);
            assert!(most <= BULLETS_READABLE, "{}: {most}", block.name);
            assert!(most >= 3, "{}: it fired ({most})", block.name);
        }
    }
}

#[test]
fn every_late_block_can_be_dodged_at_danger_zero() {
    dodge_late_blocks(|| {
        let mut field = Field::new(1);
        field.start_stage(1);
        field.script.clear();
        assert_eq!(field.difficulty(), 0);
        field
    });
}

#[test]
fn every_late_block_can_be_dodged_at_danger_max() {
    for seed in [1, 2] {
        dodge_late_blocks(|| {
            let mut field = lap_two_at_max(seed);
            field.script.clear();
            field
        });
    }
}

#[test]
fn from_zone_eight_a_sweep_not_wiped_regroups_once() {
    for (zone, comes_back) in [(REGROUP_ZONE - 1, false), (REGROUP_ZONE, true)] {
        let mut field = late_field(zone);
        field.spawn(
            Wave::Sweep {
                left: true,
                y: 50.0,
                count: 3,
            },
            None,
        );
        let count = field.enemies.len() + field.pending.len();
        let (mut back, mut steps) = (0, 0);
        while !(field.enemies.is_empty() && field.pending.is_empty()) && steps < 2_000 {
            field.ship.invulnerable = 10;
            field.step(NOTHING);
            steps += 1;
            let regrouped = field.enemies.iter().filter(|e| e.regrouped);
            back = back.max(regrouped.clone().count());
            for e in regrouped {
                assert!(e.y <= REGROUP_Y + SWEEP_DIP + 1.0, "at the top");
            }
        }
        assert!(steps < 2_000, "zone {zone}: they leave in the end");
        assert_eq!(back > 0, comes_back, "zone {zone}");
        if comes_back {
            assert_eq!(back, count, "the whole wave re-forms");
        }
    }
}

#[test]
fn a_synergy_forms_from_its_pair_and_the_card_says_so() {
    use synergy::forms;
    assert_eq!(
        forms(Family::Ray, &[], Item::NeedleRounds),
        Some(Synergy::Skewer)
    );
    assert_eq!(forms(Family::Fan, &[], Item::NeedleRounds), None);
    assert_eq!(
        forms(Family::Fan, &[Item::ShatterShells], Item::ArcEmitter),
        Some(Synergy::ForkStorm)
    );
    assert_eq!(
        forms(Family::Fan, &[Item::ThermiteTips], Item::ArcEmitter),
        Some(Synergy::Wildfire)
    );
    // Already formed: nothing new.
    assert_eq!(
        forms(Family::Ray, &[Item::NeedleRounds], Item::FusionCell),
        None
    );
    for synergy in Synergy::ALL {
        let (a, b) = synergy.pair();
        let gun = match (a, b) {
            (Half::Gun(g), _) | (_, Half::Gun(g)) => g,
            _ => Family::Fan,
        };
        let items: Vec<Item> = [a, b]
            .into_iter()
            .filter_map(|h| match h {
                Half::Item(i) => Some(i),
                Half::Gun(_) => None,
            })
            .collect();
        let last = *items.last().unwrap();
        let held = &items[..items.len() - 1];
        assert_eq!(forms(gun, held, last), Some(synergy), "{synergy:?}");
        // Taking it sounds once, queues the banner and holds.
        let mut field = Field::new(4);
        field.ship.family = gun;
        for &item in held {
            field.take_item(item);
        }
        field.take_sounds();
        assert!(field.take_synergies().is_empty(), "{synergy:?}");
        field.take_item(last);
        let sounds = field.take_sounds();
        assert!(sounds.contains(&Sound::Synergy));
        assert!(!sounds.contains(&Sound::Item), "in place of the item's");
        assert_eq!(field.take_synergies(), [synergy]);
        assert!(field.has(synergy) && field.synergies().contains(&synergy));
        field.take_item(Item::Overclock);
        assert!(!field.take_sounds().contains(&Sound::Synergy), "once");
    }
}

#[test]
fn a_gun_pod_can_form_a_synergy_too() {
    let mut field = empty();
    field.take_item(Item::NeedleRounds);
    field.take_sounds();
    field.drops.push(Drop {
        item: Pickup::Gun(Family::Ray),
        x: field.ship.x,
        y: field.ship.y,
    });
    field.step(NOTHING);
    assert_eq!(field.ship.family, Family::Ray);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Synergy));
    assert!(!sounds.contains(&Sound::PowerUp), "in place of the pod's");
    assert_eq!(field.take_synergies(), [Synergy::Skewer]);
}

#[test]
fn skewer_bolts_pierce_two_more() {
    let pierce = |items: &[Item]| {
        let mut field = empty();
        field.ship.family = Family::Ray;
        for &item in items {
            field.take_item(item);
        }
        field.step(FIRE);
        field.shots.iter().map(|s| s.mods.pierce).max().unwrap()
    };
    assert_eq!(
        pierce(&[Item::NeedleRounds]),
        pierce(&[]) + 1 + synergy::SKEWER_PIERCE
    );
}

#[test]
fn halo_fans_the_wing_shots() {
    let wings = |gun: Family| {
        let mut field = empty();
        field.ship.family = gun;
        field.take_item(Item::WingPods);
        field.step(FIRE);
        let mut vx: Vec<f32> = field
            .shots
            .iter()
            .filter(|s| s.from.is_none())
            .map(|s| s.vx)
            .collect();
        vx.sort_by(f32::total_cmp);
        vx
    };
    assert!(wings(Family::Ray).iter().all(|&v| v == 0.0));
    let fanned = wings(Family::Fan);
    assert_eq!(fanned.len(), 2);
    assert!(fanned[0] < -0.5 && fanned[1] > 0.5, "{fanned:?}");
}

#[test]
fn pack_darts_take_the_boss_with_small_fliers_near() {
    let heading = |items: &[Item]| {
        let mut field = boss_field(3, BossKind::Lancer, 6);
        let boss = field.boss.as_mut().unwrap();
        boss.y = BOSS_Y;
        field.ship.family = Family::Hound;
        field.ship.level = 1;
        for &item in items {
            field.take_item(item);
        }
        // A small flier off to the right, further than the boss.
        // (The boss sways back to about x 120 at y 52, some 80 px off.)
        field.enemies.push(tagged(Kind::Dart, 5, 205.0, 150.0));
        field.ship.x = 120.0;
        field.ship.y = PLAYER_TOP;
        field.ship.invulnerable = 10;
        field.step(FIRE);
        field.step(NOTHING);
        field.step(NOTHING);
        let darts: Vec<&Shot> = field.shots.iter().filter(|s| s.seeking()).collect();
        assert!(!darts.is_empty());
        darts.iter().map(|s| s.vx).sum::<f32>() / darts.len() as f32
    };
    // No PACK (the chip's partner is the gun): the darts go for the dart.
    let plain = heading(&[Item::FusionCell]);
    let pack = heading(&[Item::SeekerChip]);
    assert!(
        pack < plain,
        "PACK turns towards the boss: {pack} vs {plain}"
    );
}

/// Shoot the gunship at `(100, 100)` with an arcing shot, two more
/// gunships near it: the hit points left on those two, and whether they
/// burn.
fn arc_hit(items: &[Item]) -> Vec<(u32, bool)> {
    let mut field = empty();
    for &item in items {
        field.take_item(item);
    }
    field.enemies.push(tagged(Kind::Gunship, 1, 100.0, 100.0));
    field.enemies.push(tagged(Kind::Gunship, 2, 130.0, 100.0));
    field.enemies.push(tagged(Kind::Gunship, 3, 70.0, 104.0));
    let mut shot = Shot::fired(&field.stats, (100.0, 120.0), 0.0);
    shot.mods.split = 0;
    field.shots.push(shot);
    run(&mut field, NOTHING, 5);
    let mut hit: Vec<(u32, bool)> = field
        .enemies
        .iter()
        .filter(|e| e.id != 1)
        .map(|e| (e.hp, e.burn > 0))
        .collect();
    hit.sort();
    hit
}

#[test]
fn fork_storm_forks_the_arc_and_wildfire_burns_it() {
    let full = Kind::Gunship.hp();
    let hurt = |hit: &[(u32, bool)]| hit.iter().filter(|(hp, _)| *hp < full).count();
    let burning = |hit: &[(u32, bool)]| hit.iter().filter(|(_, burn)| *burn).count();
    let plain = arc_hit(&[Item::ArcEmitter]);
    assert_eq!((hurt(&plain), burning(&plain)), (1, 0));
    let forked = arc_hit(&[Item::ArcEmitter, Item::ShatterShells]);
    assert_eq!(hurt(&forked), 2);
    let fire = arc_hit(&[Item::ArcEmitter, Item::ThermiteTips]);
    assert_eq!(burning(&fire), 1);
}

#[test]
fn backlash_doubles_the_plating_pulse() {
    let cleared = |items: &[Item]| {
        let mut field = empty();
        for &item in items {
            field.take_item(item);
        }
        // A shield takes the hit, so no lost ship clears the bullets.
        field.ship.shield = true;
        let (x, y) = field.ship.pos();
        // A bullet on the ship, and one 100 px off.
        field.bullets.push(bullet_at(x, y));
        field.bullets.push(bullet_at(x, y - 100.0));
        field.step(NOTHING);
        (field.bullets.len(), field.pulse_radius())
    };
    assert_eq!(cleared(&[Item::ReactivePlating]), (1, PULSE_RADIUS));
    assert_eq!(
        cleared(&[Item::ReactivePlating, Item::PhaseShunt]),
        (0, PULSE_RADIUS * synergy::BACKLASH_REACH)
    );
}

#[test]
fn synergies_resume_in_order_and_silently() {
    // Held synergies come from the gun and the items, which the save
    // already keeps, and their order from `gunat`, which an older save
    // lacks and reads as 0: the version stays.
    assert_eq!(RUN_SAVE_VERSION, 2, "only rules round 11 moved it");
    let mut field = geared_gate(5);
    field.take_item(Item::NeedleRounds);
    field.take_item(Item::ShatterShells);
    field.take_item(Item::ArcEmitter);
    field.take_sounds();
    field.take_synergies();
    let held = field.synergies();
    assert_eq!(held, [Synergy::Skewer, Synergy::ForkStorm]);
    let text = field.gate_save().unwrap().to_text();
    let mut resumed = Field::resume(&RunSave::parse(&text).unwrap());
    assert_eq!(resumed.synergies(), held);
    assert!(resumed.take_synergies().is_empty(), "no banner again");
    assert!(!resumed.take_sounds().contains(&Sound::Synergy));
}

#[test]
fn a_synergy_sounds_in_place_of_its_pickup() {
    // An item that forms one: SYNERGY, not ITEM. One that forms none (or
    // a boon, which never changes the gun or the items): its own sound.
    let mut field = Field::new(6);
    field.ship.family = Family::Ray;
    field.take_sounds();
    field.take_item(Item::FusionCell);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Item) && !sounds.contains(&Sound::Synergy));
    field.take_item(Item::NeedleRounds);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Synergy) && !sounds.contains(&Sound::Item));
    let mut field = at_gate(Pace::Full, 3);
    field.take_sounds();
    assert!(field.pick_boon(0));
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::Boon) && !sounds.contains(&Sound::Synergy));
}

#[test]
fn synergies_list_oldest_first() {
    // FORK STORM forms first, then SKEWER: not `Synergy::ALL`'s order.
    let mut field = empty();
    field.ship.family = Family::Ray;
    for item in [Item::ShatterShells, Item::ArcEmitter, Item::NeedleRounds] {
        field.take_item(item);
    }
    assert_eq!(field.synergies(), [Synergy::ForkStorm, Synergy::Skewer]);
    // A gun half counts from its swap: NEEDLE first, RAY last.
    let mut field = empty();
    for item in [Item::NeedleRounds, Item::ShatterShells, Item::ArcEmitter] {
        field.take_item(item);
    }
    assert_eq!(field.synergies(), [Synergy::ForkStorm]);
    field.drops.push(Drop {
        item: Pickup::Gun(Family::Ray),
        x: field.ship.x,
        y: field.ship.y,
    });
    field.step(NOTHING);
    assert_eq!(field.synergies(), [Synergy::ForkStorm, Synergy::Skewer]);
    // The order survives a save, and a save without `gunat` still reads.
    let mut field = geared_gate(5);
    field.ship.family = Family::Fan;
    for item in [Item::NeedleRounds, Item::ShatterShells, Item::ArcEmitter] {
        field.take_item(item);
    }
    // The RAY swapped in after them (as a gun pod does).
    field.ship.family = Family::Ray;
    field.gun_at = field.items.len();
    let order = field.synergies();
    assert_eq!(order, [Synergy::ForkStorm, Synergy::Skewer]);
    let text = field.gate_save().unwrap().to_text();
    assert!(text.contains("gunat=5;"), "{text}");
    let resumed = Field::resume(&RunSave::parse(&text).unwrap());
    assert_eq!(resumed.synergies(), order);
    let old = text.replace("gunat=5;", "");
    let resumed = Field::resume(&RunSave::parse(&old).unwrap());
    assert_eq!(resumed.synergies(), [Synergy::Skewer, Synergy::ForkStorm]);
}
