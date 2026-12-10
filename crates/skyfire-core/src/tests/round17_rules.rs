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
fn surges_teach_test_then_twist() {
    for zone in 1..SURGE_ZONE {
        assert_eq!(surge_legs(zone), [false; 3], "zone {zone}");
    }
    assert_eq!(surge_legs(SURGE_ZONE), [false, true, false]);
    assert_eq!(surge_legs(SURGE_ZONE + 1), [true, false, true]);
    for zone in SURGE_ZONE + 2..=20 {
        assert_eq!(surge_legs(zone), [true; 3], "zone {zone}");
    }
}
