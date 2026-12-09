//! Round sixteen's rules (`plans/claude/skyfire-round16.md`): fractures,
//! the long boss, wardens, help, assist, the gate save and late
//! variety.

use super::*;

#[test]
fn fracture_names_and_lines_fit_their_cards() {
    for fracture in Fracture::ALL {
        assert!(fracture.name().len() <= 11, "{fracture:?}");
        for rank in 1..=fracture.max_rank() {
            assert!(fracture.about(rank).len() <= 20, "{fracture:?} {rank}");
        }
        assert_eq!(Fracture::ALL[fracture.index()], fracture);
    }
    assert_eq!(Fracture::ThinHull.max_rank(), 1);
    assert_eq!(Fractures::default().taken(), 0);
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
