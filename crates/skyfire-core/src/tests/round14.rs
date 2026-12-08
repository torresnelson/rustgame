//! Round fourteen: per-sector loot, pools by lap, seed codes and the wipe
//! award (`plans/claude/skyfire-runs-design.md`, direction A).

use super::*;
use bots::{Bot, RunStats};

// Phase 3: seed codes.

/// 10 000 run seeds spread over the code's bits, both ends included.
fn code_seeds() -> impl Iterator<Item = u64> {
    let spread = (0..9_998u64).map(|i| run_seed(i.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    [0, seed::SEED_MASK].into_iter().chain(spread)
}

#[test]
fn a_code_carries_its_seed_there_and_back() {
    let mut count = 0;
    for seed in code_seeds() {
        let code = SeedCode::from_seed(seed);
        assert_eq!(code.seed(), seed);
        assert_eq!(SeedCode::parse(&code.text()), Ok(code), "{code}");
        assert_eq!(SeedCode::parse(&code.spaced()), Ok(code), "{code}");
        assert_eq!(SeedCode::from_symbols(code.symbols()), Ok(code));
        count += 1;
    }
    assert_eq!(count, 10_000);
    // Only the code's bits are kept.
    assert_eq!(SeedCode::from_seed(u64::MAX).seed(), seed::SEED_MASK);
}

#[test]
fn any_one_symbol_typed_wrong_is_refused() {
    for seed in code_seeds() {
        let symbols = SeedCode::from_seed(seed).symbols();
        for at in 0..seed::CODE_LEN {
            for value in 0..32u8 {
                if value == symbols[at] {
                    continue;
                }
                let mut typo = symbols;
                typo[at] = value;
                assert_eq!(
                    SeedCode::from_symbols(typo),
                    Err(CodeError::Check),
                    "seed {seed} symbol {at}"
                );
            }
        }
    }
}

#[test]
fn a_typed_code_is_read_kindly_but_strictly() {
    let code = SeedCode::from_seed(0x5_1234_5678);
    let text = code.text();
    // Lower case, spaces and dashes are fine.
    let loose = format!(" {}-{} ", text[..4].to_lowercase(), &text[4..]);
    assert_eq!(SeedCode::parse(&loose), Ok(code));
    // Too short or long, or a character the alphabet leaves out.
    assert_eq!(SeedCode::parse(&text[..7]), Err(CodeError::Length(7)));
    assert_eq!(
        SeedCode::parse(&format!("{text}2")),
        Err(CodeError::Length(9))
    );
    for bad in ['0', '1', 'I', 'O', 'o', '!'] {
        let typed = format!("{bad}{}", &text[1..]);
        assert_eq!(
            SeedCode::parse(&typed),
            Err(CodeError::Symbol(0)),
            "{typed}"
        );
    }
    assert_eq!(
        SeedCode::from_symbols([32, 0, 0, 0, 0, 0, 0, 0]),
        Err(CodeError::Symbol(0))
    );
}

#[test]
fn the_alphabet_has_32_symbols_that_read_apart() {
    let mut symbols = seed::ALPHABET.to_vec();
    symbols.sort_unstable();
    symbols.dedup();
    assert_eq!(symbols.len(), 32);
    for c in *b"01IO" {
        assert!(!symbols.contains(&c), "{}", c as char);
    }
    for (value, &c) in seed::ALPHABET.iter().enumerate() {
        assert_eq!(seed::symbol_value(c as char), Some(value as u8));
        assert_eq!(seed::symbol(value as u8), c as char);
    }
}

#[test]
fn a_seeded_run_flies_its_code_with_every_dock_open() {
    let code = SeedCode::parse(&SeedCode::from_seed(77_777).text()).unwrap();
    let locked = Setup {
        unlocks: Unlocks {
            shop: false,
            derelict: false,
        },
        heat: 2,
    };
    let field = Field::seeded(code, locked);
    assert!(field.is_seeded());
    assert!(!Field::new(77_777).is_seeded());
    assert_eq!(field.code(), code);
    assert_eq!((field.unlocks, field.heat), (Unlocks::ALL, 2));
    // The same run as the plain field of its seed with the docks open.
    let plain = Field::with(
        77_777,
        Setup {
            heat: 2,
            ..Setup::default()
        },
    );
    assert_eq!(field.map, plain.map);
    assert_eq!(field.script, plain.script);
    assert_eq!(field.boss_offer, plain.boss_offer);
}

// Phase 1: per-sector loot.

#[test]
fn a_sectors_offers_do_not_depend_on_the_fights() {
    // The greedy and the safe bot fly the same seed and the same route
    // (the left cards) but fight differently: kills, scrap, bosses that
    // fall or get away, items taken. Each sector they both reach holds
    // the same cargo, boss pods and dock pods.
    let mut compared = 0;
    for seed in 1..=6 {
        // Zone 1: the next zone's pools hold what each left, which
        // differs (taken items never come back).
        let greedy = bots::bot_run_to(seed, Bot::Greedy, ZONE_LEGS);
        let safe = bots::bot_run_to(seed, Bot::Safe, ZONE_LEGS);
        let zone_one = |r: &bots::RunStats| -> Vec<_> {
            r.economy
                .sectors
                .iter()
                .filter(|s| s.1 <= ZONE_LEGS)
                .cloned()
                .collect()
        };
        let (a, b) = (&zone_one(&greedy), &zone_one(&safe));
        let both = a.len().min(b.len());
        assert_eq!(a[..both], b[..both], "seed {seed}");
        compared += both;
    }
    assert!(compared >= 12, "{compared} sectors compared");
}

#[test]
fn a_boss_leaves_the_pods_drawn_as_its_sector_started() {
    let mut field = Field::new(9);
    let (_, drawn) = field.boss_offer.clone().expect("drawn at the start");
    assert_eq!(drawn.len(), 2);
    assert!(drawn.iter().all(|i| field.seen & i.bit() != 0));
    // Fighting first changes nothing.
    for i in 0..1500u32 {
        let held = Held {
            left: i % 200 < 100,
            right: i % 200 >= 100,
            ..FIRE
        };
        field.step(held);
    }
    assert!(field.offer_items());
    let newest = field.pedestals.iter().map(|p| p.set).max();
    let left: Vec<Item> = field
        .pedestals
        .iter()
        .filter(|p| Some(p.set) == newest)
        .map(|p| p.item)
        .collect();
    assert_eq!(left, drawn);
}

// Phase 2: pools by lap.

/// Every boss pod offered from here on, the pool drained to the end of
/// the lap.
fn drain_boss_pool(field: &mut Field) -> Vec<Item> {
    field.boss_offer = None;
    let mut offered = Vec::new();
    while field.offer_items() {
        offered.extend(field.pedestals.drain(..).map(|p| p.item));
    }
    offered
}

#[test]
fn an_item_left_comes_back_next_lap_and_one_taken_never() {
    let mut field = Field::new(21);
    let (_, pair) = field.boss_offer.clone().unwrap();
    let (taken, left) = (pair[0], pair[1]);
    field.take_item(taken);
    assert_eq!(field.claimed, taken.bit());
    // The rest of lap 1 never offers either again.
    let lap1 = drain_boss_pool(&mut field);
    assert!(!lap1.contains(&taken) && !lap1.contains(&left), "{lap1:?}");
    // Lap 2: everything left in lap 1 is back, the taken one is not.
    next_zone(&mut field);
    assert_eq!(field.zone(), 2);
    assert_eq!(field.seen & !field.claimed, {
        let (_, drawn) = field.boss_offer.clone().unwrap();
        let cargo = field.cargo.iter().chain(&drawn);
        cargo.fold(0, |set, i| set | i.bit())
    });
    let mut lap2 = field.boss_offer.clone().unwrap().1;
    lap2.extend(field.cargo);
    lap2.extend(drain_boss_pool(&mut field));
    assert!(lap2.contains(&left), "{lap2:?}");
    assert!(!lap2.contains(&taken), "{lap2:?}");
    // No item twice in the lap.
    let mut sorted = lap2.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), lap2.len(), "{lap2:?}");
}

// Phase 4: the wipe award and SALVAGE.

#[test]
fn the_wipe_table_pays_its_shares() {
    let n = 100_000u32;
    let share = |salvage: u32, want: fn(Award) -> bool| {
        let hits = (0..n).filter(|&w| want(wipe_award(77, w, salvage))).count();
        hits as f32 / n as f32
    };
    let near = |got: f32, want: f32| (got - want).abs() < 0.01;
    assert!(near(share(0, |a| a == Award::Nothing), 0.45));
    assert!(near(share(0, |a| a == Award::Scrap(2)), 0.30));
    assert!(near(share(0, |a| a == Award::Scrap(4)), 0.13));
    assert!(near(share(0, |a| a == Award::Charge(2)), 0.07));
    assert!(near(share(0, |a| a == Award::Bomb), 0.04));
    assert!(near(share(0, |a| a == Award::Shield), 0.01));
    // Each point of SALVAGE turns a tenth of the nothing band into scrap.
    for salvage in 1..=3 {
        let nothing = 0.45 * (1.0 - 0.1 * salvage as f32);
        assert!(near(share(salvage, |a| a == Award::Nothing), nothing));
    }
    // SALVAGE stops at 3.
    assert_eq!(
        share(9, |a| a == Award::Nothing),
        share(3, |a| a == Award::Nothing)
    );
}

#[test]
fn salvage_comes_from_three_items_and_stops_at_three() {
    for item in [Item::SalvageRig, Item::WreckScanner, Item::BlackMarket] {
        assert_eq!(Stats::from_items(&[item]).salvage, 1, "{item:?}");
    }
    let all = [Item::SalvageRig, Item::WreckScanner, Item::BlackMarket];
    assert_eq!(Stats::from_items(&all).salvage, 3);
    assert_eq!(
        Stats::from_items(&[Item::SalvageRig; 9]).salvage,
        items::SALVAGE_MAX
    );
    assert_eq!(Item::WreckScanner.info().quality, 2);
    assert!(Item::WreckScanner.info().pools.contains(&Pool::Boss));
    assert!(Item::PASSIVES.contains(&Item::WreckScanner));
}

/// A plain field with one three-dart wave on screen, its wave number.
fn vee() -> (Field, u32) {
    let mut field = Field::new(7);
    field.leg = Leg::Boss;
    field.stage = 1;
    field.spawn(Wave::Vee { x: 120.0, arm: 1 }, None);
    for enemy in &mut field.enemies {
        enemy.y = 100.0;
        enemy.age = 30;
    }
    let wave = field.enemies[0].wave;
    assert!(wave > 0 && field.enemies.iter().all(|e| e.wave == wave));
    (field, wave)
}

#[test]
fn shooting_a_whole_wave_down_rolls_its_award_where_the_last_fell() {
    let (mut field, wave) = vee();
    let size = field.enemies.len();
    assert!(size >= 3);
    let waves = field.waves;
    for left in (0..size).rev() {
        let at = (field.enemies[0].x, field.enemies[0].y);
        field.damage(0, 1_000, 0);
        if left > 0 {
            assert!(field.take_wipes().is_empty(), "{left} left");
        } else {
            let award = wipe_award(7, wave, 0);
            let wipes = field.take_wipes();
            assert_eq!(wipes.len(), 1);
            assert_eq!(
                (wipes[0].x, wipes[0].y, wipes[0].award),
                (at.0, at.1, award)
            );
        }
    }
    assert_eq!((field.waves, field.wipe_count), (waves, 1));
}

#[test]
fn a_wave_one_enemy_got_away_from_pays_nothing() {
    let (mut field, _) = vee();
    // One flies off the bottom.
    field.enemies[0].origin.1 = HEIGHT + 500.0;
    field.step(NOTHING);
    let left = field.enemies.len();
    for _ in 0..left {
        field.damage(0, 1_000, 0);
    }
    assert!(field.take_wipes().is_empty());
    assert_eq!(field.wipe_count, 0);
}

#[test]
fn a_wave_shot_down_slowly_pays_nothing() {
    for (late, wiped) in [(0, 1), (1, 0)] {
        let (mut field, _) = vee();
        let spread = field.formations[0].spread;
        field.formations[0].age = spread + WIPE_STEPS + late;
        while !field.enemies.is_empty() {
            field.damage(0, 1_000, 0);
        }
        assert_eq!(field.wipe_count, wiped, "{late} late");
    }
}

#[test]
fn a_wave_of_one_is_no_wave_to_wipe() {
    let mut field = Field::new(7);
    field.leg = Leg::Boss;
    field.spawn(Wave::Gunship { x: 120.0 }, None);
    assert_eq!(field.enemies[0].wave, 0);
    field.damage(0, 10_000, 0);
    assert!(field.take_wipes().is_empty());
}

#[test]
fn every_award_lands_and_none_is_power() {
    // Scrap comes as drops, charge into the active, a bomb or a shield as
    // a pickup; the gun and the items never change.
    let mut seen = Vec::new();
    for wave in 1..400 {
        let award = wipe_award(7, wave, 0);
        if seen.contains(&award) {
            continue;
        }
        seen.push(award);
        let (mut field, number) = vee();
        field.active = Some(Item::PulseWave);
        field.charge = 0;
        field.formations[0].wave = wave;
        for enemy in &mut field.enemies {
            enemy.wave = wave;
        }
        let _ = number;
        let (level, items, drops) = (field.ship.level, field.items.len(), field.drops.len());
        // Each kill charges one.
        let kills = field.enemies.len() as u32;
        while !field.enemies.is_empty() {
            field.damage(0, 1_000, 0);
        }
        assert_eq!((field.ship.level, field.items.len()), (level, items));
        let new: Vec<Pickup> = field.drops[drops..].iter().map(|d| d.item).collect();
        let scrap = new.iter().filter(|&&p| p == Pickup::Scrap).count() as u32;
        assert!(new.iter().all(|p| !matches!(p, Pickup::Gun(_))), "{new:?}");
        match award {
            Award::Nothing => assert_eq!(field.charge, kills),
            Award::Scrap(n) => assert!(scrap >= n),
            Award::Charge(n) => assert_eq!(field.charge, kills + n),
            Award::Bomb => assert!(new.contains(&Pickup::Bomb)),
            Award::Shield => assert!(new.contains(&Pickup::Shield)),
        }
    }
    assert!(seen.len() >= 5, "{seen:?}");
}

/// The economy (`plans/claude/skyfire-runs-design.md`, phase 0) over
/// seeds 1 to 20 (or 1 to `SKYFIRE_PROBE_SEEDS`), whole runs at full
/// pace, for the greedy and safe bots and the lapsing pilot, each taking
/// the left route card (or the value bot's with
/// `SKYFIRE_PROBE_ROUTE=value`, `bots::value_card`), printed: shop
/// visits (scrap on arrival, the share that buys an item), items offered
/// and offered twice per lap, the pods each boss leaves by lap and the
/// gun pod fallbacks, the lap a boss first leaves fewer than two pods,
/// waves wiped out, scrap gathered and lap 1 runs ending in sectors 1
/// and 2. Run by hand:
/// `cargo test -p skyfire-core --release probe_economy -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_economy() {
    use bots::median;
    let count = std::env::var("SKYFIRE_PROBE_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20u64);
    let route = std::env::var("SKYFIRE_PROBE_ROUTE").unwrap_or_else(|_| "left".into());
    println!("seeds {count}, route {route}");
    let pilots = [
        ("Greedy", Bot::Greedy, bots::LAPSE),
        ("Safe", Bot::Safe, bots::LAPSE),
        ("Lapsing", Bot::Greedy, bots::LAPSING),
    ];
    let all: Vec<Vec<RunStats>> = std::thread::scope(|scope| {
        let handles: Vec<Vec<_>> = pilots
            .iter()
            .map(|&(_, bot, lapse)| {
                (1..=count)
                    .map(|seed| {
                        scope.spawn(move || {
                            bots::bot_run_lapsing(
                                seed,
                                bot,
                                lapse,
                                u32::MAX,
                                bots::RUN_CAP,
                                Pace::Full,
                            )
                        })
                    })
                    .collect()
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.into_iter().map(|h| h.join().unwrap()).collect())
            .collect()
    });
    for ((name, _, _), runs) in pilots.iter().zip(&all) {
        let n = runs.len();
        let shops: Vec<(u32, u32, u32)> = runs
            .iter()
            .flat_map(|r| r.economy.shops.iter().copied())
            .collect();
        for (part, laps) in [("all laps", 1..=u32::MAX), ("lap 1", 1..=1)] {
            let shops: Vec<_> = shops.iter().filter(|s| laps.contains(&s.0)).collect();
            let mut arrival: Vec<u32> = shops.iter().map(|s| s.1).collect();
            let buying = shops.iter().filter(|s| s.2 > 0).count();
            let bought: u32 = shops.iter().map(|s| s.2).sum();
            println!(
                "{name} shops, {part}: visits {}, median scrap on arrival {}, buy 1+ {} ({:.0} %), items bought {bought}",
                shops.len(),
                median(&mut arrival),
                buying,
                100.0 * buying as f32 / shops.len().max(1) as f32
            );
        }
        for lap in 1..=4u32 {
            let i = lap as usize - 1;
            let reached: Vec<&RunStats> = runs.iter().filter(|r| r.laps >= lap).collect();
            if reached.is_empty() {
                continue;
            }
            let offered: u32 = reached.iter().map(|r| r.economy.offered[i]).sum();
            let repeats: u32 = reached.iter().map(|r| r.economy.repeats[i]).sum();
            let bosses: Vec<(u32, u32)> = runs
                .iter()
                .flat_map(|r| r.economy.bosses.iter())
                .filter(|b| b.0 == lap)
                .map(|b| (b.1, b.2))
                .collect();
            let two = bosses.iter().filter(|c| c.0 >= 2).count();
            let falls = bosses.iter().filter(|c| c.0 == 0).count();
            let items2 = bosses.iter().filter(|c| c.1 >= 2).count();
            let topped = bosses.iter().filter(|c| c.1 < c.0).count();
            println!(
                "{name} lap {lap}: runs {}, items offered a run {:.1}, offered twice {repeats}, bosses {}, with 2+ pods {} ({:.0} %), 2+ items {items2}, topped up with refits {topped}, gun pod fallbacks {falls}",
                reached.len(),
                offered as f32 / reached.len() as f32,
                bosses.len(),
                two,
                100.0 * two as f32 / bosses.len().max(1) as f32
            );
        }
        let mut empties = [0u32; 6];
        for r in runs {
            let lap = r.economy.bosses.iter().find(|b| b.2 < 2).map(|b| b.0);
            empties[lap.map_or(0, |l| l.min(5)) as usize] += 1;
        }
        let waves: u32 = runs.iter().map(|r| r.economy.waves).sum();
        let wipes: u32 = runs.iter().map(|r| r.economy.wipes).sum();
        let mut scrap: Vec<u32> = runs.iter().map(|r| r.economy.scrap).collect();
        let within: Vec<String> = [5, 10, 15, 20, WIPE_STEPS]
            .iter()
            .map(|&t| {
                let quick = runs
                    .iter()
                    .flat_map(|r| &r.economy.wipe_steps)
                    .filter(|&&s| s <= t)
                    .count();
                format!("{t}:{:.0}", 100.0 * quick as f32 / waves.max(1) as f32)
            })
            .collect();
        println!(
            "{name} waves wiped within steps of the last coming in, %: {}",
            within.join(" ")
        );
        let early = runs.iter().filter(|r| !r.won && r.sector <= 2).count();
        println!(
            "{name}: first boss under 2 items by lap (never, 1..4, 5+) {empties:?}; waves {waves}, wiped {wipes} ({:.0} %); median scrap a run {}; lap 1 ends in s1-s2 {early}/{n}",
            100.0 * wipes as f32 / waves.max(1) as f32,
            median(&mut scrap)
        );
    }
}
