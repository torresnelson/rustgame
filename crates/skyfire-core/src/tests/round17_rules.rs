//! Round seventeen's rules (`plans/claude/skyfire-round17.md`): the
//! build at the boss, escapes' share, the SURGE. Phase 0 pins the seams
//! that do not wait on the rules.

use super::*;

/// Leg D of zone `zone` of seed 7 at its zone boss, at its height, the
/// ship out of reach of bullets and the sounds taken.
fn zone_boss_fight(zone: u32) -> Field {
    let mut field = Field::new(7);
    field.set_zone(zone);
    field.stage = zone_stage(zone, ZONE_LEGS);
    field.node = Node::Boss;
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

#[test]
fn the_cap_yields_past_the_free_ranks_down_to_its_floor() {
    for base in [ARMOR_MIN_EARLY, ARMOR_MIN_STEPS] {
        for rank in 0..=ARMOR_RANK_FREE {
            assert_eq!(armour_steps_for(base, rank), base, "rank {rank}");
        }
        assert_eq!(
            armour_steps_for(base, ARMOR_RANK_FREE + 1),
            base - ARMOR_RANK_STEP
        );
        assert_eq!(armour_steps_for(base, u32::MAX), ARMOR_FLOOR_STEPS);
    }
    // Zone 3 on: 30 s falls to the 12 s floor at rank 33.
    assert_eq!(armour_steps_for(ARMOR_MIN_STEPS, 33), ARMOR_FLOOR_STEPS);
    assert_eq!(
        armour_steps_for(ARMOR_MIN_STEPS, 32),
        ARMOR_FLOOR_STEPS + 40
    );
}

#[test]
fn the_build_rank_is_the_power_and_twice_the_synergies() {
    let mut field = Field::new(5);
    assert_eq!(field.build_rank(), field.power());
    field.ship.level = 1;
    assert_eq!(
        field.build_rank(),
        field.power() + RANK_SYNERGY * field.synergies().len() as u32
    );
}

#[test]
fn a_zone_boss_knows_its_cap_and_its_par() {
    for zone in 1..=6 {
        let boss = zone_boss_fight(zone).boss.unwrap();
        let base = if zone <= ARMOR_EARLY_UNTIL {
            ARMOR_MIN_EARLY
        } else {
            ARMOR_MIN_STEPS
        };
        assert_eq!(boss.par_steps(), base, "zone {zone}");
        assert_eq!(boss.armour_steps(), base, "zone {zone}");
    }
    let mut gilt = Boss::zone_boss(3, BossKind::Core, 4);
    gilt.crown(Tint::Gilt);
    assert_eq!(gilt.par_steps(), ARMOR_MIN_STEPS * GILT_HP.0 / GILT_HP.1);
    let warden = Boss::warden(3, BossKind::Core, 4, warden_of(7, 2, 4));
    assert_eq!(warden.par_steps(), 0);
    assert_eq!(Boss::new(3, BossKind::Core).armour_steps(), 0);
}

#[test]
fn the_no_hit_lamp_goes_out_at_a_bomb_for_the_whole_fight() {
    let mut field = zone_boss_fight(4);
    field.boss.as_mut().unwrap().armor_steps = 0;
    assert!(field.boss.unwrap().no_hit_lit());
    field.bombs = 1;
    assert!(field.bomb());
    assert!(!field.boss.unwrap().no_hit_lit());
    // A new phase does not light it again.
    let max = field.boss.unwrap().max_hp;
    let from = field.sounds.len();
    field.hurt_boss(max / 2, None, from);
    while field.boss.is_some_and(|b| b.breaking > 0) {
        field.step(NOTHING);
    }
    assert!(field.boss.is_some_and(|b| b.phase > 1 && !b.no_hit_lit()));
}

#[test]
fn a_fallen_boss_reports_its_end_once() {
    let mut field = zone_boss_fight(3);
    field.boss.as_mut().unwrap().hp = 1;
    field.boss.as_mut().unwrap().phase = PHASES;
    let from = field.sounds.len();
    assert_eq!(field.hurt_boss(10, None, from), Event::StageClear);
    let ends = field.take_boss_ends();
    assert_eq!(ends.len(), 1);
    let end = ends[0];
    assert!(end.fell && !end.escaped);
    assert_eq!(end.share_tenths, 10);
    assert_eq!(end.scrap, BOSS_SCRAP);
    assert!(end.points >= BOSS_POINTS);
    assert!(field.take_boss_ends().is_empty());
}

#[test]
fn a_timed_out_phase_sheds_hit_points_the_pilot_did_not_deal() {
    let mut field = zone_boss_fight(3);
    let boss = field.boss.as_mut().unwrap();
    boss.sway = PHASE_STEPS;
    let (hp, line) = (boss.hp, boss.phase_line());
    field.step(NOTHING);
    let boss = field.boss.unwrap();
    assert_eq!((boss.phase, boss.hp), (2, line));
    assert!(boss.shed > 0);
    assert_eq!(boss.hp + boss.shed, hp);
}

#[test]
fn an_escaped_boss_reports_its_end() {
    let mut field = zone_boss_fight(3);
    let boss = field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp / 4;
    boss.phase = PHASES;
    boss.sway = PHASE_STEPS - 5;
    for _ in 0..400 {
        field.step(NOTHING);
        if field.boss.is_none() {
            break;
        }
    }
    let ends = field.take_boss_ends();
    assert_eq!(ends.len(), 1);
    assert!(ends[0].escaped && !ends[0].fell);
}

#[test]
fn surges_come_on_every_fight_leg_from_zone_four() {
    // Phase 2 kept every leg over teach, test, twist (G9, G18).
    assert_eq!(SURGE_ZONE, 4);
    for zone in 1..SURGE_ZONE {
        assert_eq!(surge_legs(zone), [false; 3], "zone {zone}");
    }
    for zone in SURGE_ZONE..=20 {
        assert_eq!(surge_legs(zone), [true; 3], "zone {zone}");
    }
}

// Phase 1: the build at the boss.

/// The boss of leg `leg` of zone `zone` of run `seed` at its height,
/// the ship holding `passives` copies of a passive item, at `pace`,
/// the beacon lit or not; the ship out of reach and the sounds taken.
fn arrive(seed: u64, zone: u32, leg: u32, passives: usize, pace: Pace, beacon: bool) -> Field {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    field.set_zone(zone);
    field.stage = zone_stage(zone, leg);
    field.node = if leg == ZONE_LEGS {
        Node::Boss
    } else {
        Node::Normal
    };
    let passive = Item::ALL
        .into_iter()
        .find(|i| i.info().slot == Slot::Passive)
        .unwrap();
    field.items.extend(std::iter::repeat_n(passive, passives));
    if beacon {
        field.light_beacon();
    }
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

/// The zone's cap before the build.
fn base_cap(zone: u32) -> u32 {
    if zone <= ARMOR_EARLY_UNTIL {
        ARMOR_MIN_EARLY
    } else {
        ARMOR_MIN_STEPS
    }
}

/// Hit the boss in play for `amount` at its centre.
fn strike(field: &mut Field, amount: u32) -> Event {
    let boss = field.boss.unwrap();
    let from = field.sounds.len();
    field.hurt_boss(amount, Some((boss.x, boss.y)), from)
}

/// Down the zone boss of `field` phase by phase (from the one in
/// play), its cap off.
fn down(field: &mut Field) {
    field.boss.as_mut().unwrap().armor_steps = 0;
    let max = field.boss.unwrap().max_hp;
    while field.boss.is_some() {
        while field.boss.is_some_and(|b| b.breaking > 0) {
            field.step(NOTHING);
        }
        strike(field, max);
    }
    assert!(field.boss.is_none() && field.cleared());
}

/// Step until the boss is gone (or `steps`), saying whether it escaped.
fn until_gone(field: &mut Field, steps: u32) -> bool {
    let mut escaped = false;
    for _ in 0..steps {
        escaped |= field.step(NOTHING) == Event::BossEscaped;
        if field.boss.is_none() {
            break;
        }
    }
    escaped
}

#[test]
fn a_plain_zone_boss_cap_yields_to_the_rank_it_meets() {
    for zone in [1, 2, 3, 6, 10] {
        for passives in [0, 4, 12, 40] {
            let field = arrive(7, zone, ZONE_LEGS, passives, Pace::Full, false);
            let boss = field.boss.unwrap();
            let rank = field.build_rank();
            assert_eq!(
                boss.armour_steps(),
                armour_steps_for(base_cap(zone), rank),
                "zone {zone} rank {rank}"
            );
            assert_eq!(
                boss.par_steps(),
                base_cap(zone),
                "the par ignores the build"
            );
        }
    }
    // A full build meets the floor; a bare one the zone's whole cap.
    let full = arrive(7, 6, ZONE_LEGS, 40, Pace::Full, false);
    assert_eq!(full.boss.unwrap().armour_steps(), ARMOR_FLOOR_STEPS);
    let bare = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, false);
    assert_eq!(bare.boss.unwrap().armour_steps(), ARMOR_MIN_STEPS);
    // Wardens keep their own cap whatever the build.
    let warden = arrive(7, 6, 2, 40, Pace::Full, false);
    assert_eq!(warden.boss.unwrap().armour_steps(), WARDEN_ARMOR_STEPS);
}

#[test]
fn the_rank_is_read_once_as_the_boss_arrives() {
    let mut field = arrive(7, 6, ZONE_LEGS, 6, Pace::Full, false);
    let cap = field.boss.unwrap().armour_steps();
    field.items.extend(std::iter::repeat_n(field.items[0], 20));
    field.step(NOTHING);
    assert_eq!(field.boss.unwrap().armour_steps(), cap);
}

#[test]
fn cadet_scales_the_cap_floor_and_all_and_the_par() {
    let scale = |n: u32| n * CADET_ARMOR.0 / CADET_ARMOR.1;
    for zone in [1, 3, 8] {
        for passives in [0, 12, 40] {
            let field = arrive(7, zone, ZONE_LEGS, passives, Pace::Cadet, false);
            let boss = field.boss.unwrap();
            let normal = armour_steps_for(base_cap(zone), field.build_rank());
            assert_eq!(boss.armour_steps(), scale(normal), "zone {zone}");
            assert_eq!(boss.par_steps(), scale(base_cap(zone)), "zone {zone}");
        }
    }
    // G2: a CADET boss's floor is at least 6 s.
    let floor = arrive(7, 8, ZONE_LEGS, 40, Pace::Cadet, false);
    assert_eq!(floor.boss.unwrap().armour_steps(), scale(ARMOR_FLOOR_STEPS));
    assert!(scale(ARMOR_FLOOR_STEPS) >= 6 * 60);
}

#[test]
fn champions_keep_the_zones_full_cap_whatever_the_build() {
    let mut seen = Vec::new();
    for seed in 0..60 {
        for zone in [3, 6] {
            let field = arrive(seed, zone, ZONE_LEGS, 40, Pace::Full, true);
            let boss = field.boss.unwrap();
            let tint = boss.champion.expect("a champion");
            let full = if tint == Tint::Gilt {
                ARMOR_MIN_STEPS * GILT_HP.0 / GILT_HP.1
            } else {
                ARMOR_MIN_STEPS
            };
            assert_eq!(boss.armour_steps(), full, "{tint:?}");
            assert_eq!(boss.par_steps(), full, "{tint:?}");
            if !seen.contains(&tint) {
                seen.push(tint);
            }
        }
    }
    assert_eq!(seen.len(), Tint::ALL.len(), "{seen:?}");
}

#[test]
fn the_time_bonus_pays_each_whole_second_under_par() {
    assert_eq!(time_bonus_for(1_800, 1_800), 0);
    assert_eq!(time_bonus_for(1_800, 2_500), 0);
    assert_eq!(time_bonus_for(1_800, 1_741), 0);
    assert_eq!(time_bonus_for(1_800, 1_740), BOSS_TIME_POINTS);
    // At the floor: 18 s under a 30 s par pays 4 500.
    assert_eq!(time_bonus_for(1_800, ARMOR_FLOOR_STEPS), 4_500);
    for (under, sway_back) in [(10, 30), (0, 0)] {
        let mut field = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, false);
        let boss = field.boss.as_mut().unwrap();
        boss.phase = PHASES;
        boss.hp = 1;
        boss.armor_steps = 0;
        boss.sway = boss.par_steps() - under * 60 - sway_back;
        let score = field.score;
        assert_eq!(strike(&mut field, 10), Event::StageClear);
        let tally = field.tally.unwrap();
        let pay = field.deep(u64::from(under) * BOSS_TIME_POINTS);
        assert_eq!(tally.time_bonus, pay, "{under} s under");
        assert_eq!(field.take_boss_ends()[0].time_bonus, pay);
        assert_eq!(field.score, score + tally.boss + tally.bonus());
        assert!(!field.take_sounds().contains(&Sound::TimeBonus));
    }
    // A warden has no par.
    let mut warden = arrive(7, 6, 2, 0, Pace::Full, false);
    warden.boss.as_mut().unwrap().armor_steps = 0;
    let max = warden.boss.unwrap().max_hp;
    strike(&mut warden, max);
    assert_eq!(warden.tally.unwrap().time_bonus, 0);
}

#[test]
fn no_hit_is_one_prize_for_the_whole_zone_boss_fight() {
    let mut field = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, false);
    let score = field.score;
    down(&mut field);
    let ends = field.take_phases();
    assert_eq!(ends.len(), PHASES as usize);
    assert!(ends.iter().all(|e| e.no_hit && e.bonus == 0), "{ends:?}");
    let tally = field.tally.unwrap();
    assert_eq!(tally.no_hit, field.deep(NO_HIT_POINTS));
    assert_eq!(field.take_boss_ends()[0].no_hit_bonus, tally.no_hit);
    assert_eq!(field.score, score + tally.boss + tally.bonus());
    let sounds = field.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::NoHit).count(), 1);
    assert!(!sounds.contains(&Sound::NoHitLost));
    // A champion's is twice.
    let mut champion = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, true);
    down(&mut champion);
    let paid = champion.deep(NO_HIT_POINTS * u64::from(CHAMPION_PAY));
    assert_eq!(champion.tally.unwrap().no_hit, paid);
}

#[test]
fn one_hit_puts_the_lamp_out_for_the_fight_with_one_sound() {
    let lost = |f: &mut Field| {
        f.take_sounds()
            .iter()
            .filter(|&&s| s == Sound::NoHitLost)
            .count()
    };
    for bomb in [false, true] {
        let mut field = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, false);
        field.boss.as_mut().unwrap().armor_steps = 0;
        let max = field.boss.unwrap().max_hp;
        // The first phase is clean ...
        strike(&mut field, max);
        while field.boss.is_some_and(|b| b.breaking > 0) {
            field.step(NOTHING);
        }
        assert!(field.boss.unwrap().no_hit_lit());
        assert_eq!(lost(&mut field), 0);
        // ... then a hit (a shield's) or a bomb in the second, and
        // another hit.
        field.ship.shield = true;
        if bomb {
            field.bombs = 1;
            assert!(field.bomb());
        } else {
            let from = field.sounds.len();
            field.hit_ship(from);
        }
        let from = field.sounds.len();
        field.hit_ship(from);
        assert!(!field.boss.is_some_and(|b| b.no_hit_lit()));
        assert_eq!(lost(&mut field), 1, "bomb {bomb}");
        if field.boss.is_some() {
            down(&mut field);
        }
        assert!(!field.take_sounds().contains(&Sound::NoHit), "bomb {bomb}");
        assert_eq!(field.tally.unwrap().no_hit, 0, "bomb {bomb}");
    }
    // A warden's lamp makes no sound: its NO-HIT is its one phase's.
    let mut warden = arrive(7, 6, 2, 0, Pace::Full, false);
    warden.ship.shield = true;
    let from = warden.sounds.len();
    warden.hit_ship(from);
    assert_eq!(lost(&mut warden), 0);
}

#[test]
fn a_warden_keeps_its_no_hit_in_the_tally() {
    let mut field = arrive(7, 3, 1, 0, Pace::Full, false);
    field.boss.as_mut().unwrap().armor_steps = 0;
    let max = field.boss.unwrap().max_hp;
    strike(&mut field, max);
    let ends = field.take_phases();
    assert_eq!(ends[0].bonus, field.deep(WARDEN_NO_HIT));
    assert_eq!(field.tally.unwrap().no_hit, ends[0].bonus);
    assert_eq!(field.take_boss_ends()[0].no_hit_bonus, ends[0].bonus);
}

#[test]
fn an_escape_pays_the_share_the_pilot_destroyed_shed_left_out() {
    let mut field = arrive(7, 6, ZONE_LEGS, 0, Pace::Full, false);
    let boss = field.boss.as_mut().unwrap();
    let max = boss.max_hp;
    // A quarter left, a third of it shed by timed-out phases: the
    // pilot destroyed 3/4 - 1/3 = 5/12, which is 4 tenths.
    boss.hp = max / 4;
    boss.shed = max / 3;
    boss.phase = PHASES;
    boss.sway = PHASE_STEPS - 5;
    assert_eq!(escape_share(boss), 4);
    let (score, scrap) = (field.score, field.scrap);
    assert!(until_gone(&mut field, 400));
    let points = field.deep(boss_points(field.base()) * 4 / 10);
    let drops = BOSS_SCRAP * 4 / 10;
    let end = field.take_boss_ends()[0];
    assert!(end.escaped && !end.fell);
    assert_eq!(
        (end.share_tenths, end.points, end.scrap),
        (4, points, drops)
    );
    assert_eq!((end.time_bonus, end.no_hit_bonus), (0, 0));
    assert_eq!(field.score, score + points);
    assert_eq!(field.scrap, scrap + drops * field.stats.scrap_per_drop);
    let tally = field.tally.unwrap();
    assert_eq!(
        (tally.escaped, tally.boss, tally.bonus()),
        (Some(4), points, 0)
    );
    assert!(field.pedestals.is_empty(), "no pod for a zone boss");
    assert_eq!(field.leg, Leg::Gate);
}

#[test]
fn hit_points_shed_by_timed_out_phases_are_not_the_pilots() {
    let mut field = arrive(7, 3, ZONE_LEGS, 0, Pace::Full, false);
    // Every phase runs out its clock untouched: nothing destroyed.
    let steps = (PHASE_STEPS + PHASE_BREAK_STEPS) * u32::from(PHASES) + 400;
    assert!(until_gone(&mut field, steps));
    let end = field.take_boss_ends()[0];
    assert_eq!((end.share_tenths, end.points, end.scrap), (0, 0, 0));
    assert_eq!(field.tally.unwrap().escaped, Some(0));
    // Damage dealt counts in full: half of a whole boss is 5 tenths.
    let mut boss = Boss::zone_boss(3, BossKind::Core, 3);
    boss.hp = boss.max_hp / 2;
    assert_eq!(escape_share(&boss), 5);
    boss.hp = 0;
    assert_eq!(escape_share(&boss), 10);
}

#[test]
fn an_escaped_warden_pays_its_share_and_keeps_its_one_pod() {
    let mut field = arrive(7, 3, 2, 0, Pace::Full, false);
    let boss = field.boss.as_mut().unwrap();
    boss.hp = boss.max_hp * 3 / 10;
    boss.sway = WARDEN_TIMEOUT;
    let score = field.score;
    assert!(until_gone(&mut field, 400));
    let end = field.take_boss_ends()[0];
    assert_eq!(end.share_tenths, 7);
    assert_eq!(end.points, field.deep(boss_points(field.base()) * 7 / 10));
    assert_eq!(field.score, score + end.points);
    assert_eq!(field.pedestals.len(), 1, "its one pod");
    assert_eq!(field.leg, Leg::Salvage);
}

// Phase 2: the busier middle.

/// Leg `leg` (1 to 3) of zone `zone` of seed 7, a plain fight, its
/// waves started and `combat` steps of combat flown; the ship out of
/// reach and the sounds taken.
fn fight_leg(zone: u32, leg: u32, combat: u32) -> Field {
    let mut field = Field::new(7);
    field.set_zone(zone);
    field.node = Node::Normal;
    field.next_node = Some(Node::Normal);
    field.start_stage(zone_stage(zone, leg));
    assert_eq!(field.leg, Leg::Waves);
    field.ship.invulnerable = u32::MAX;
    field.sector_combat = combat;
    field.take_sounds();
    field
}

/// [`fight_leg`] with its surge's window just open (zone 5 on: with
/// rings).
fn surging(zone: u32, leg: u32) -> Field {
    let mut field = fight_leg(zone, leg, SURGE_START - SURGE_WARN);
    field.step(NOTHING);
    field.surge_run.now.as_mut().expect("a surge").warn = 0;
    field.sector_combat = SURGE_START;
    field.take_sounds();
    field
}

#[test]
fn every_surge_sheds_rings() {
    assert!((1..SURGE_ZONE).all(|z| !surge_rings(z)));
    assert!((SURGE_ZONE..30).all(surge_rings));
}

#[test]
fn a_surge_comes_on_the_legs_its_zone_names_and_no_other() {
    for zone in 1..=8 {
        for leg in 1..ZONE_LEGS {
            let mut field = fight_leg(zone, leg, SURGE_START - SURGE_WARN - 1);
            assert!(field.surge().is_none());
            field.step(NOTHING);
            let due = surge_legs(zone)[leg as usize - 1];
            assert_eq!(field.surge().is_some(), due, "zone {zone} leg {leg}");
            let siren = field.take_sounds().contains(&Sound::Surge);
            assert_eq!(siren, due, "zone {zone} leg {leg}");
        }
    }
    // Never on leg D, nor on a dock.
    let mut boss_leg = fight_leg(8, 1, 0);
    boss_leg.stage = zone_stage(8, ZONE_LEGS);
    boss_leg.node = Node::Boss;
    assert!(!boss_leg.surges_here());
    let mut dock = fight_leg(8, 2, 0);
    dock.node = Node::Shop;
    assert!(!dock.surges_here());
}

#[test]
fn the_surge_warns_then_runs_its_window_on_combat_steps() {
    let mut field = fight_leg(6, 1, SURGE_START - SURGE_WARN - 1);
    field.step(NOTHING);
    assert_eq!(field.sector_combat, SURGE_START - SURGE_WARN);
    let surge = field.surge().unwrap();
    assert_eq!((surge.warn, surge.left), (SURGE_WARN, surge::SURGE_STEPS));
    while field.sector_combat < SURGE_START {
        assert!(field.surge().unwrap().warn > 0);
        assert_eq!(field.surge_extra(), 0, "no extra fliers in the warning");
        field.step(NOTHING);
    }
    assert_eq!(field.surge().unwrap().warn, 0, "open at SURGE_START");
    assert_eq!(field.surge_extra(), SURGE_EXTRA);
    // A ship away stops combat, and the surge's clock with it.
    let left = field.surge().unwrap().left;
    field.ship.respawn = 30;
    field.step(NOTHING);
    assert_eq!(field.surge().unwrap().left, left);
    field.ship.respawn = 0;
    while field.sector_combat < SURGE_START + surge::SURGE_STEPS - 1 {
        assert_eq!(field.leg, Leg::Waves);
        field.step(NOTHING);
    }
    assert!(field.surge().is_some());
    field.step(NOTHING);
    assert!(field.surge().is_none(), "closed after SURGE_STEPS");
    assert_eq!(field.take_surge_ends().len(), 1);
    // One a leg: it does not come again.
    for _ in 0..120 {
        field.step(NOTHING);
    }
    assert!(field.surge().is_none());
}

#[test]
fn a_surge_wave_flies_more_fliers() {
    let count = |field: &mut Field| {
        field.enemies.clear();
        field.pending.clear();
        field.spawn(Wave::Column { x: 120.0, count: 3 }, None);
        field.enemies.len() + field.pending.len()
    };
    let plain = count(&mut fight_leg(6, 1, 0));
    let surged = count(&mut surging(6, 1));
    assert_eq!(surged, plain + SURGE_EXTRA as usize);
}

#[test]
fn an_elite_sheds_a_ring_in_a_surge() {
    let ring = |field: &mut Field| {
        field.bullets.clear();
        field.second_wind((120.0, 60.0));
        field.bullets.len()
    };
    assert_eq!(ring(&mut fight_leg(6, 1, 0)), 0, "no ring out of a surge");
    assert_eq!(ring(&mut surging(6, 1)), SURGE_RING as usize);
    assert_eq!(ring(&mut surging(SURGE_ZONE, 2)), SURGE_RING as usize);
    // Not within `SAFE_FIRE_DISTANCE` of the ship.
    let mut near = surging(6, 1);
    let ship = near.ship.pos();
    near.bullets.clear();
    near.second_wind(ship);
    assert!(near.bullets.is_empty());
    // SECOND WIND's larger ring wins.
    let mut wind = surging(6, 1);
    for _ in 0..3 {
        wind.take_fracture(Fracture::SecondWind);
    }
    assert!(wind.wind_ring() > SURGE_RING);
    let wide = wind.wind_ring() as usize;
    assert_eq!(ring(&mut wind), wide);
}

/// A dart at the top of the field, as a kill would hand it over.
fn dart() -> Enemy {
    Enemy::new(Kind::Dart, (120.0, 40.0), Path::Line { vx: 0.0, vy: 1.0 })
}

#[test]
fn the_pot_is_paid_at_once_as_the_window_closes() {
    let mut field = surging(6, 1);
    for _ in 0..5 {
        field.surge_kill(&dart());
    }
    let pot = field.deep(SURGE_POINTS) * 5;
    assert_eq!(field.surge().unwrap().pot, pot);
    assert_eq!(field.surge().unwrap().kills, 5);
    // A minion adds nothing.
    let mut minion = dart();
    minion.minion = true;
    field.surge_kill(&minion);
    assert_eq!(field.surge().unwrap().kills, 5);
    field.surge_run.now.as_mut().unwrap().left = 1;
    let score = field.score;
    field.enemies.clear();
    field.step(NOTHING);
    assert!(field.surge().is_none());
    assert_eq!(field.take_surge_ends(), [SurgeEnd { pot, lost: false }]);
    assert!(field.score >= score + pot);
    let sounds = field.take_sounds();
    assert_eq!(sounds.iter().filter(|&&s| s == Sound::SurgeEnd).count(), 1);
    assert!(field.take_surge_ends().is_empty(), "drained once");
}

#[test]
fn a_real_kill_in_the_window_fills_the_pot() {
    let mut field = surging(6, 1);
    field.enemies.clear();
    field.pending.clear();
    field.enemies.push(dart());
    let from = field.sounds.len();
    assert!(field.damage(0, 1_000, from));
    assert_eq!(field.surge().unwrap().kills, 1);
    assert_eq!(field.surge().unwrap().pot, field.deep(SURGE_POINTS));
}

#[test]
fn a_ship_lost_in_the_window_loses_the_pot() {
    let mut field = surging(6, 1);
    for _ in 0..4 {
        field.surge_kill(&dart());
    }
    field.ship.invulnerable = 0;
    field.ship.shield = false;
    let from = field.sounds.len();
    assert_eq!(field.hit_ship(from), Event::ShipLost);
    assert_eq!(field.surge().unwrap().pot, 0);
    // Kills after it fill nothing.
    field.surge_kill(&dart());
    assert_eq!(field.surge().unwrap().pot, 0);
    field.take_sounds();
    // The next ship in at once, so the step is a combat step.
    field.ship.respawn = 0;
    field.ship.invulnerable = u32::MAX;
    let score = field.score;
    field.surge_run.now.as_mut().unwrap().left = 1;
    field.enemies.clear();
    field.step(NOTHING);
    assert_eq!(field.take_surge_ends(), [SurgeEnd { pot: 0, lost: true }]);
    assert!(!field.take_sounds().contains(&Sound::SurgeEnd));
    assert_eq!(field.score, score);
    // A shield's hit costs no ship: the pot stays.
    let mut shielded = surging(6, 1);
    shielded.surge_kill(&dart());
    shielded.ship.invulnerable = 0;
    shielded.ship.shield = true;
    let from = shielded.sounds.len();
    shielded.hit_ship(from);
    assert_eq!(shielded.surge().unwrap().pot, shielded.deep(SURGE_POINTS));
}

#[test]
fn the_surge_closes_and_pays_when_its_leg_waves_end() {
    let mut field = surging(6, 2);
    field.surge_kill(&dart());
    let pot = field.surge().unwrap().pot;
    // The waves run out: the warning starts, and the surge closes with
    // it, before any boss.
    field.enemies.clear();
    field.pending.clear();
    field.next_cue = field.script.len();
    field.clock = field.stage_steps();
    field.wave_steps = field.stage_steps();
    let mut steps = 0;
    while field.leg == Leg::Waves {
        field.step(NOTHING);
        steps += 1;
        assert!(steps < 10, "the warning comes");
    }
    assert!(matches!(field.leg, Leg::Warning(_)));
    assert!(field.surge().is_none());
    assert_eq!(field.take_surge_ends(), [SurgeEnd { pot, lost: false }]);
}

#[test]
fn a_surge_never_spans_a_gate() {
    // An invulnerable pilot flies zones 5 and 6 (leg A always fights,
    // with a surge) from their start to the gate: every surge stays in
    // its leg's waves, on a leg its zone names.
    for zone in [SURGE_ZONE + 1, SURGE_ZONE + 2] {
        let mut field = Field::new(3);
        field.set_zone(zone);
        field.start_stage(zone_stage(zone, 1));
        field.ship.invulnerable = u32::MAX;
        let fire = Held {
            fire: true,
            ..NOTHING
        };
        let mut ends = 0;
        let mut steps = 0;
        while field.leg != Leg::Gate {
            if matches!(field.leg, Leg::Route(_)) {
                field.choose(0);
            }
            let leg = field.zone_leg();
            field.step(fire);
            assert!(
                field.surge().is_none() || field.leg == Leg::Waves,
                "zone {zone}: a surge in {:?}",
                field.leg
            );
            let ended = field.take_surge_ends().len();
            assert!(ended == 0 || surge_legs(zone)[leg as usize - 1]);
            ends += ended;
            steps += 1;
            assert!(steps < 12 * 3600, "zone {zone} reaches its gate");
        }
        assert!(field.surge().is_none());
        assert!(ends > 0, "zone {zone} had a surge");
    }
    // A gate is never in a surge: it opens only in a leg's waves.
    let mut field = fight_leg(6, 1, 5_000);
    field.leg = Leg::Gate;
    field.step(NOTHING);
    assert!(field.surge().is_none());
}

#[test]
fn fractures_are_offered_from_gate_three() {
    assert_eq!(FRACTURE_GATE, 3);
    let none = Fractures::default();
    for seed in 0..20 {
        assert!(Fracture::offer(seed, 2, &none).is_empty(), "FIRST LIGHT");
        assert_eq!(Fracture::offer(seed, 3, &none).len(), 2, "seed {seed}");
    }
    // At gate 3 a dive takes a card: zone 4 is the first fractured.
    let mut field = Field::new(23);
    field.start_stage(zone_stage(3, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    field.leave_stage();
    assert_eq!(field.leg, Leg::Gate);
    assert!(field.pick_boon(0));
    assert_eq!(field.fracture_cards().len(), 2);
    assert!(!field.dive_clean_open());
    assert!(field.dive_with(Some(0)));
    assert_eq!(field.fractures.taken(), 1);
}

#[test]
fn a_run_save_of_version_one_is_dropped() {
    assert_eq!(RUN_SAVE_VERSION, 2);
    let mut field = Field::new(23);
    field.start_stage(zone_stage(3, ZONE_LEGS));
    field.enemies.clear();
    field.pending.clear();
    field.leave_stage();
    let text = field.gate_save().expect("a gate save").to_text();
    assert!(text.starts_with("v=2;"), "{text}");
    assert!(RunSave::parse(&text).is_some());
    let old = text.replacen("v=2;", "v=1;", 1);
    assert_eq!(RunSave::parse(&old), None);
}
