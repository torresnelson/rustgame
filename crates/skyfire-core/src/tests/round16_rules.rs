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
    assert_eq!(field.deep(1000), 3000);
    assert_eq!(
        field.bank_bonus(),
        zone::bank_bonus(5, field.lives) * 3,
        "the bank bonus grows with the multiplier"
    );
}

#[test]
fn ten_fractures_deep_in_zone_fourteen_stay_under_u32_max() {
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
    let boss = field.deep(boss_points(DANGER_MAX) * CHAIN_MAX_MUL);
    assert!(u64::from(boss) * 100 < u64::from(u32::MAX), "{boss}");
    // And a score at the top saturates rather than wrapping.
    assert_eq!(field.deep(u32::MAX), u32::MAX);
    let mut gate = gate_open(14);
    gate.score = u32::MAX - 10;
    assert!(gate.bank());
    assert_eq!(gate.score, u32::MAX);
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
    let bonus = field.deep(PHASE_BONUS[0]);
    assert_eq!(
        field.take_phases(),
        [PhaseEnd {
            phase: 1,
            timed_out: false,
            no_hit: true,
            bonus,
            x: boss.x,
            y: boss.y,
        }]
    );
    assert_eq!(field.score, score + bonus);
    let sounds = field.take_sounds();
    assert!(sounds.contains(&Sound::PhaseBreak) && sounds.contains(&Sound::NoHit));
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
fn a_zone_boss_out_of_time_in_its_last_phase_escapes_with_nothing() {
    let mut field = boss_fight(3, ZONE_LEGS);
    let boss = field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 4;
    boss.phase = PHASES;
    boss.sway = PHASE_STEPS - 5;
    assert_eq!(field.boss_steps_left(), Some(5));
    let score = field.score;
    assert!(until_gone(&mut field) && field.boss.is_none());
    assert!(field.take_phases()[0].timed_out);
    assert_eq!(field.score, score, "no kill points");
    assert!(field.tally.is_none() && !field.cleared());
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
fn a_clean_zone_boss_pays_no_hit_three_times_and_no_time_bonus() {
    let mut field = boss_fight(6, ZONE_LEGS);
    field.boss.as_mut().unwrap().armor_steps = 0;
    let max = field.boss.unwrap().max_hp;
    let score = field.score;
    let mut paid = 0;
    for phase in 0..PHASES {
        while field.boss.is_some_and(|b| b.breaking > 0) {
            field.step(NOTHING);
        }
        strike(&mut field, max);
        paid += field.deep(PHASE_BONUS[usize::from(phase)]);
    }
    assert!(field.boss.is_none() && field.cleared());
    let tally = field.tally.unwrap();
    assert_eq!((tally.phases_clean, tally.phase_bonus), (PHASES, paid));
    // The time bonus is gone: the bonus is the four rows and no more.
    assert_eq!(
        tally.bonus(),
        tally.no_miss + tally.no_bomb + tally.chain_bonus + tally.phase_bonus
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
    assert_eq!(field.tally.unwrap().phase_bonus, ends[0].bonus);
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
