//! Round seventeen's rules in the game
//! (`plans/claude/skyfire-round17.md`): the tally's time bonus, NO-HIT
//! and escape lines, the surge's pot, the rules round 11 keys. Track A
//! fills it in.

use super::*;

/// [`playing`] with the leg's boss (zone 1 leg A: a warden) at its
/// height, the ship out of reach of bullets.
fn at_the_boss() -> Game {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    game
}

#[test]
fn an_escape_shows_its_share_in_the_tally_and_earns_nothing() {
    let mut game = at_the_boss();
    let facts = game.facts;
    let boss = game.field.boss.as_mut().unwrap();
    // The pilot destroyed 6 tenths of it.
    boss.hp = boss.max_hp * 4 / 10;
    boss.sway = skyfire_core::WARDEN_TIMEOUT;
    let score = game.field.score;
    for _ in 0..400 {
        game.step(NOTHING);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert_eq!(game.banner(), Some("ESCAPED"));
    let (tally, _, _) = game.tally.expect("an escape's tally");
    assert_eq!(tally.escaped, Some(6));
    assert_eq!(tally.bonus(), 0);
    assert_eq!(game.field.score, score + tally.boss);
    assert!(tally.boss > 0);
    assert!(game.tally_age().is_some(), "shown in the salvage");
    let ends: Vec<_> = game.boss_ends.iter().map(|(end, _)| *end).collect();
    assert_eq!(ends.len(), 1);
    assert!(ends[0].escaped && ends[0].share_tenths == 6);
    assert_eq!(ends[0].points, tally.boss);
    // No medal and no fastest boss for a boss that got away.
    assert!(game.tally_medals.is_empty());
    assert_eq!(game.facts.fastest_boss, facts.fastest_boss);
}

#[test]
fn a_fall_reports_its_no_hit_and_its_end() {
    let mut game = at_the_boss();
    game.field.boss.as_mut().unwrap().hp = 1;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..600 {
        game.step(fire);
        if game.field.boss.is_none() {
            break;
        }
    }
    assert!(game.field.cleared(), "it fell");
    let (tally, _, _) = game.tally.expect("a fall's tally");
    assert_eq!(tally.escaped, None);
    // A warden's NO-HIT (no hit taken) is the tally's `no_hit`, as a
    // zone boss's whole fight is.
    assert!(tally.no_hit >= skyfire_core::WARDEN_NO_HIT);
    let (end, _) = game.boss_ends[0];
    assert!(end.fell && end.no_hit_bonus == tally.no_hit);
}

/// [`playing`] at zone `zone`'s zone boss, in its last phase with a
/// quarter of it left, about to escape; the ship out of reach.
fn zone_boss_escaping(zone: u32) -> Game {
    let mut game = playing();
    game.field.ship.invulnerable = u32::MAX;
    game.field.set_zone(zone);
    game.field.stage = skyfire_core::zone_stage(zone, skyfire_core::ZONE_LEGS);
    game.field.node = skyfire_core::Node::Boss;
    game.field.leg = Leg::Boss;
    game.field.script.clear();
    game.field.enemies.clear();
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = boss.max_hp / 4;
    boss.phase = skyfire_core::PHASES;
    boss.sway = skyfire_core::PHASE_STEPS - 5;
    game
}

/// Step until the boss is gone (or 400 steps).
fn until_gone(game: &mut Game) {
    for _ in 0..400 {
        game.step(NOTHING);
        if game.field.boss.is_none() {
            break;
        }
    }
}

#[test]
fn a_zone_boss_escape_shows_no_tally_at_the_gate() {
    let mut game = zone_boss_escaping(3);
    until_gone(&mut game);
    assert_eq!(game.field.leg, Leg::Gate);
    let (tally, _, _) = game.tally.expect("the escape's tally is kept");
    assert!(tally.escaped.is_some());
    // The gate's panel says the share: the tally does not show there.
    assert_eq!(game.tally_age(), None);
}

#[test]
fn a_zone_boss_escape_leaves_no_escaped_banner_for_the_next_zone() {
    let mut game = zone_boss_escaping(3);
    until_gone(&mut game);
    assert_eq!(game.field.leg, Leg::Gate);
    assert_ne!(game.banner(), Some("ESCAPED"));
    assert!(!game.waiting().contains(&"ESCAPED"), "{:?}", game.waiting());
    assert!(!game.held_banners.iter().any(|t| t == "ESCAPED"));
    // A warden's escape (to its salvage) still says it.
    let mut warden = playing();
    warden.field.ship.invulnerable = u32::MAX;
    warden.field.start_boss();
    let boss = warden.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.sway = skyfire_core::WARDEN_TIMEOUT;
    until_gone(&mut warden);
    assert_eq!(warden.banner(), Some("ESCAPED"));
}

// Rules round 11.

#[test]
fn rules_round_11_keeps_its_records_under_r11_keys() {
    assert_eq!(RULES, 11);
    for (key, want) in [
        (STORAGE_KEY, "skyfire.best.r11"),
        (SPLITS_KEY, "skyfire.splits.r11"),
        (CADET_BEST_KEY, "skyfire.best.cadet.r11"),
        (CADET_SPLITS_KEY, "skyfire.splits.cadet.r11"),
        (ASSIST_BEST_KEY, "skyfire.best.assist.r11"),
        (ASSIST_SPLITS_KEY, "skyfire.splits.assist.r11"),
        (RUN_KEY, "skyfire.run.r11"),
        (DEPTH_KEY, "skyfire.depth.r11"),
    ] {
        assert_eq!(key, want);
    }
    assert_eq!(heat_key(STORAGE_KEY, 2), "skyfire.best.r11.h2");
    assert_eq!(skyfire_core::RUN_SAVE_VERSION, 2);
}

#[test]
fn round_10_bests_stay_readable_and_are_never_written() {
    let store = [
        ("skyfire.best.r10", "64000"),
        ("skyfire.best.r10.h2", "5600"),
        ("skyfire.best.cadet.r10", "777"),
        ("skyfire.best.r11", "42"),
    ];
    let mut pilot = veteran(Game::new(false, 1, 0));
    pilot.progress.heat = 3;
    let progress = pilot.progress.to_text();
    let mut game = Game::new(false, 1, 0);
    game.load(|key| {
        if key == PROGRESS_KEY {
            return Some(progress.clone());
        }
        store
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    });
    assert_eq!((game.best, game.r10_best()), (42, Some(64_000)));
    game.pick_mode(false, 2);
    assert_eq!((game.best, game.r10_best()), (0, Some(5_600)));
    game.pick_mode(true, 0);
    assert_eq!(game.r10_best(), Some(777));
    // No best or split is ever written under the round 10 keys.
    let saves = game.saves();
    let records = |k: &str| k.starts_with("skyfire.best.") || k.starts_with("skyfire.splits.");
    assert!(
        saves.iter().all(|(k, _)| !records(k) || k.contains(".r11")),
        "{saves:?}"
    );
}

#[test]
fn a_round_10_run_save_is_dropped_with_the_notice_and_cleared() {
    // A real gate save of today, written back as round 10 wrote it.
    let game = super::round16_rules::gate_kept(3);
    let text = game
        .saves()
        .into_iter()
        .find(|(k, _)| k == RUN_KEY)
        .map(|(_, v)| v)
        .unwrap();
    assert!(text.starts_with("v=2;"), "{text}");
    let old = text.replacen("v=2;", "v=1;", 1);
    let mut back = Game::new(false, 1, 0);
    back.load(|k| (k == R10_RUN_KEY).then(|| old.clone()));
    assert!(back.dropped_save, "the notice shows");
    assert_eq!(back.resume_offer(), None);
    // The next saves clear the old key, so the notice shows once.
    let saves = back.saves();
    assert!(saves.contains(&(R10_RUN_KEY.to_string(), String::new())));
    // A round 11 save under the new key resumes, and wins over an old
    // one.
    let mut both = Game::new(false, 1, 0);
    both.load(|k| match k {
        RUN_KEY => Some(text.clone()),
        R10_RUN_KEY => Some(old.clone()),
        _ => None,
    });
    assert!(!both.dropped_save && both.resume_offer().is_some());
    // No old save: nothing to clear.
    let fresh = Game::new(false, 1, 0);
    assert!(!fresh.saves().iter().any(|(k, _)| k == R10_RUN_KEY));
}
