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
