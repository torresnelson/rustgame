//! Round sixteen's rules as the game runs them (`plans/claude/skyfire-round16.md`):
//! fractures at the gate, help and assist, the gate save and resume.

use super::*;

#[test]
fn a_fresh_pilot_has_no_run_to_resume_and_full_help() {
    let mut game = Game::new(false, 1, 0);
    assert_eq!(game.resume_offer(), None);
    game.drop_save();
    game.resume_run();
    assert_eq!(game.resume_offer(), None);
    assert_eq!(game.help_level(), skyfire_core::HELP_START);
    // A veteran flies bare.
    assert_eq!(veteran(game).help_level(), 0);
}

#[test]
fn the_assist_picked_flies_with_the_run() {
    let game = playing();
    assert_eq!(game.assist, Assist::OFF);
    assert!(!game.field.assisted());
    let mut game = self::game();
    let slow = Assist {
        speed: skyfire_core::ASSIST_SPEEDS[1],
        shield: true,
    };
    game.set_assist(slow);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.field.assisted());
}

fn stored(saves: &[(String, String)], key: &str) -> Option<String> {
    saves.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

#[test]
fn rules_round_10_starts_new_bests_and_keeps_round_9s_readable() {
    assert_eq!(RULES, 10);
    assert_eq!(STORAGE_KEY, "skyfire.best.r10");
    assert_eq!(SPLITS_KEY, "skyfire.splits.r10");
    assert_eq!(CADET_BEST_KEY, "skyfire.best.cadet.r10");
    assert_eq!(CADET_SPLITS_KEY, "skyfire.splits.cadet.r10");
    let store = [
        ("skyfire.best.r9", "64000"),
        ("skyfire.best.r9.h2", "5600"),
        ("skyfire.best.cadet.r9", "777"),
        ("skyfire.best.r10", "42"),
        ("skyfire.best.r10.h2", "43"),
    ];
    let load = |key: &str| {
        store
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    };
    let mut game = veteran(Game::new(false, 1, 0));
    game.progress.heat = 3;
    let progress = game.progress.to_text();
    game.load(|key| {
        if key == PROGRESS_KEY {
            Some(progress.clone())
        } else {
            load(key)
        }
    });
    assert_eq!((game.best, game.r9_best()), (42, Some(64_000)));
    game.pick_mode(false, 2);
    assert_eq!((game.best, game.r9_best()), (43, Some(5_600)));
    game.pick_mode(true, 0);
    assert_eq!(game.r9_best(), Some(777));
    // No best or split is ever written under the round 9 keys.
    let saves = game.saves();
    let old = |k: &str| k.starts_with("skyfire.best.") || k.starts_with("skyfire.splits.");
    assert!(
        saves.iter().all(|(k, _)| !old(k) || k.contains(".r10")),
        "{saves:?}"
    );
}

#[test]
fn progress_moves_to_rules_round_10_with_help_and_depth() {
    // A new pilot starts with full help, no depth.
    let fresh = Progress::parse("");
    assert_eq!((fresh.help, fresh.depth), (skyfire_core::HELP_START, 0));
    // A rookie keeps full help; its depth is its furthest NORMAL leg.
    let rookie = Progress::parse("runs=2;normal=2;rules=9");
    assert_eq!((rookie.help, rookie.depth), (skyfire_core::HELP_START, 2));
    // A pilot past the old rookie runs (`ROOKIE_GRADUATE`) flies bare.
    let old = Progress::parse("runs=40;sector=31;normal=27;rules=9");
    assert_eq!((old.help, old.depth), (0, 27));
    assert_eq!(progress::depth_text(old.depth), "7-3");
    // Written and read back as they are.
    let new = Progress {
        help: 2,
        depth: 30,
        ..old
    };
    assert_eq!(Progress::parse(&new.to_text()), new);
    let capped = Progress::parse("normal=1;help=9");
    assert_eq!(capped.help, skyfire_core::HELP_MAX);
}

#[test]
fn depth_reads_as_zone_and_leg() {
    for (depth, text) in [
        (1, "1-1"),
        (4, "1-4"),
        (5, "2-1"),
        (27, "7-3"),
        (64, "16-4"),
    ] {
        assert_eq!(progress::depth_text(depth), text);
        assert_eq!(progress::parse_depth(text), Some(depth));
    }
    for bad in ["", "7", "0-1", "3-5", "3-0", "x-2"] {
        assert_eq!(progress::parse_depth(bad), None, "{bad}");
    }
}

#[test]
fn a_normal_run_records_its_depth() {
    let mut game = playing();
    game.field.set_zone(3);
    game.field.start_stage(game.field.stage + 2);
    game.reach();
    let depth = game.field.run_sector();
    assert_eq!(game.progress.depth, depth);
    let saves = game.saves();
    assert_eq!(stored(&saves, DEPTH_KEY), Some(progress::depth_text(depth)));
    // Read back, the key never lowers the progress's.
    let mut back = Game::new(false, 1, 0);
    let text = progress::depth_text(depth);
    back.load(|k| (k == DEPTH_KEY).then(|| text.clone()));
    assert_eq!(back.progress.depth, depth);
}

#[test]
fn a_heat_run_launches_with_its_fractures() {
    let mut game = game();
    game.progress.heat = 2;
    game.pick_mode(false, 2);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.fractures.taken(), 2);
    assert_eq!(
        game.field.fractures.rank(skyfire_core::Fracture::ThinHull),
        0
    );
    assert_eq!(game.field.multiplier_label(), "X2.25");
}

/// Fly `game`'s run on to run leg `stage`, then end it (END RUN).
fn end_run_at(game: &mut Game, stage: u32) {
    while game.field.stage < stage {
        game.field.leg = Leg::Clear(1);
        game.stop = 0;
        game.step(NOTHING);
    }
    key(game, Key::Pause);
    key(game, Key::End);
    key(game, Key::End);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
}

/// A new pilot (full help) on the ready screen.
fn new_pilot() -> Game {
    let mut game = Game::new(false, 1, 0);
    game.load(|_| None);
    game
}

#[test]
fn help_grows_after_an_early_end_and_tapers_after_leg_d() {
    let mut game = new_pilot();
    assert_eq!(game.help_level(), skyfire_core::HELP_START);
    key(&mut game, Key::Start);
    assert!(game.rookie_run && game.field.helped() && game.field.ship.shield);
    // An early end in zone 1 keeps it full.
    end_run_at(&mut game, 2);
    assert_eq!(game.progress.help, skyfire_core::HELP_MAX);
    assert!(!game.rookie_days_over());
    // Each run that reaches zone 1's leg D takes one away.
    for left in (0..skyfire_core::HELP_MAX).rev() {
        key(&mut game, Key::Start);
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.field.helped());
        end_run_at(&mut game, skyfire_core::HELP_TAPER_LEG);
        assert_eq!(game.progress.help, left);
        // The run's own help stays as it launched.
        assert_eq!(game.field.help_ships(), left + 1);
        assert_eq!(game.rookie_days_over(), left == 0, "{left}");
    }
    // Bare now: no help, no shield; an early end brings one back.
    key(&mut game, Key::Start);
    assert!(!game.field.helped() && !game.field.ship.shield);
    end_run_at(&mut game, 1);
    assert_eq!(game.progress.help, 1);
    // Kept in the progress.
    let text = game.progress.to_text();
    assert_eq!(Progress::parse(&text).help, 1);
}

#[test]
fn cadet_and_assisted_runs_leave_the_help_alone() {
    let mut game = new_pilot();
    game.progress.help = 1;
    game.pick_mode(true, 0);
    assert_eq!(game.help_level(), 0, "CADET shields every ship");
    key(&mut game, Key::Start);
    end_run_at(&mut game, skyfire_core::HELP_TAPER_LEG);
    assert_eq!(game.progress.help, 1);
    let mut game = new_pilot();
    game.progress.help = 1;
    game.set_assist(Assist {
        speed: 80,
        shield: false,
    });
    key(&mut game, Key::Start);
    assert!(game.field.assisted());
    end_run_at(&mut game, skyfire_core::HELP_TAPER_LEG);
    assert_eq!(game.progress.help, 1);
}

#[test]
fn an_assisted_run_keeps_its_own_best_and_no_medals_or_ladder() {
    let mut game = game();
    let normal = game.best;
    game.set_assist(Assist {
        speed: 90,
        shield: true,
    });
    assert_eq!(game.best, 0, "its own best");
    key(&mut game, Key::Start);
    assert!(game.field.assisted());
    let (depth, normal_reach, medals) = (
        game.progress.depth,
        game.progress.normal,
        game.progress.medals,
    );
    game.field.score = 7_000_000_000;
    game.field.chain.best = 99;
    game.step(NOTHING);
    end_run_at(&mut game, 6);
    let score = game.field.score;
    assert!(score >= 7_000_000_000);
    assert_eq!(game.best, score);
    assert_eq!(game.progress.medals, medals, "no medals");
    assert_eq!(
        (game.progress.depth, game.progress.normal),
        (depth, normal_reach),
        "no ladder lights"
    );
    let saves = game.saves();
    assert_eq!(stored(&saves, ASSIST_BEST_KEY), Some(score.to_string()));
    assert_eq!(game.assist_best(), score);
    // Off again: the NORMAL best is as it was.
    game.set_assist(Assist::OFF);
    key(&mut game, Key::Start);
    assert_eq!(game.old_best, normal);
}

#[test]
fn bests_past_u32_max_are_kept_and_read_back() {
    let mut game = playing();
    game.field.score = 12_345_678_901;
    game.step(NOTHING);
    end_run_at(&mut game, 2);
    let score = game.field.score;
    assert!(score > u64::from(u32::MAX));
    let saves = game.saves();
    assert_eq!(stored(&saves, STORAGE_KEY), Some(score.to_string()));
    let mut back = Game::new(false, 1, 0);
    back.load(|k| stored(&saves, k));
    assert_eq!(back.best, score);
    assert_eq!(back.best_splits, game.best_splits);
    assert!(back.best_splits.iter().any(|&s| s > u64::from(u32::MAX)));
}

/// A game waiting at gate `gate` (the zone boss down), its gate save
/// kept.
pub(super) fn gate_kept(gate: u32) -> Game {
    gate_kept_from(playing(), gate)
}

/// `game`, in play, flown on to gate `gate` as [`gate_kept`].
pub(super) fn gate_kept_from(mut game: Game, gate: u32) -> Game {
    game.field.stage = skyfire_core::zone_stage(gate, skyfire_core::ZONE_LEGS);
    game.field.node = Node::Boss;
    game.field.leg = Leg::Salvage;
    game.field.pedestals.clear();
    game.field.score = 3_000_000;
    for _ in 0..2_000 {
        if game.field.leg == Leg::Gate {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.field.leg, Leg::Gate);
    assert_eq!(game.step(NOTHING), Outcome::Save, "the gate is kept");
    game
}

#[test]
fn a_gate_saves_the_run_and_the_title_resumes_it() {
    let mut game = gate_kept(3);
    let text = stored(&game.saves(), RUN_KEY).unwrap();
    assert!(
        text.starts_with("v=1;") && text.contains("gate=3;"),
        "{text}"
    );
    assert!(text.contains("splits="), "{text}");
    // A closed tab: the next load offers zone 4, for free.
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| text.clone()));
    assert_eq!(back.resume_offer(), Some((4, false)));
    back.resume_run();
    assert_eq!(back.phase, Phase::Playing);
    assert_eq!(back.field.leg, Leg::Gate);
    assert_eq!(back.field.score, game.field.score);
    assert_eq!(back.field.gate, game.field.gate);
    assert_eq!(back.resume_offer(), None, "in play");
    // DIVE marks it in flight: resuming then costs a ship.
    dive_on(&mut game);
    let flight = stored(&game.saves(), RUN_KEY).unwrap();
    assert!(flight.contains("flight=1;"), "{flight}");
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| flight.clone()));
    let lives = game.field.lives;
    assert_eq!(back.resume_offer(), Some((4, lives > 1)));
    back.resume_run();
    jump(&mut back);
    assert_eq!(back.field.zone(), 4);
    assert_eq!(back.field.lives, lives - 1);
    assert_eq!(back.field.map, game.field.map);
}

#[test]
fn the_save_goes_when_the_run_ends_or_is_dropped() {
    // A lost run deletes it.
    let mut game = gate_kept(2);
    assert!(!stored(&game.saves(), RUN_KEY).unwrap().is_empty());
    dive_on(&mut game);
    key(&mut game, Key::Pause);
    key(&mut game, Key::End);
    key(&mut game, Key::End);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(stored(&game.saves(), RUN_KEY).as_deref(), Some(""));
    // DROP SAVED RUN.
    let game = gate_kept(3);
    let text = stored(&game.saves(), RUN_KEY).unwrap();
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| text.clone()));
    assert!(back.resume_offer().is_some());
    back.drop_save();
    assert_eq!(back.resume_offer(), None);
    assert_eq!(stored(&back.saves(), RUN_KEY).as_deref(), Some(""));
    // LAUNCH with a run saved resumes it (a new run needs it dropped
    // first); a DAILY launch drops it.
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| text.clone()));
    key(&mut back, Key::Start);
    assert_eq!((back.phase, back.field.leg), (Phase::Playing, Leg::Gate));
    assert_eq!(back.field.zone(), 3);
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| text.clone()));
    back.fly_daily();
    assert!(back.daily_run);
    assert_eq!(stored(&back.saves(), RUN_KEY).as_deref(), Some(""));
}

#[test]
fn a_save_of_another_version_is_dropped_with_a_notice() {
    let mut game = Game::new(false, 9, 0);
    game.load(|k| (k == RUN_KEY).then(|| "v=0;seed=4;gate=3;".to_string()));
    assert_eq!(game.resume_offer(), None);
    assert!(game.dropped_save);
    let mut game = Game::new(false, 9, 0);
    game.load(|_| None);
    assert!(!game.dropped_save);
}

#[test]
fn a_seeded_run_saves_and_resumes_as_seeded() {
    let mut game = game();
    let code = SeedCode::from_seed(0x1234);
    game.launch_seeded(code);
    game.field.leg = Leg::Boss;
    game.banners.live = None;
    game.field.stage = skyfire_core::zone_stage(2, skyfire_core::ZONE_LEGS);
    game.field.node = Node::Boss;
    game.field.leg = Leg::Salvage;
    game.field.pedestals.clear();
    for _ in 0..2_000 {
        if game.field.leg == Leg::Gate {
            break;
        }
        game.step(NOTHING);
    }
    game.step(NOTHING);
    let text = stored(&game.saves(), RUN_KEY).unwrap();
    assert!(text.contains("code=1;"), "{text}");
    let mut back = Game::new(false, 9, 0);
    back.load(|k| (k == RUN_KEY).then(|| text.clone()));
    back.resume_run();
    assert_eq!(back.seeded, Some(code));
    assert!(back.field.is_seeded());
    assert_eq!(back.best, 0, "a SEEDED run records nothing");
}
