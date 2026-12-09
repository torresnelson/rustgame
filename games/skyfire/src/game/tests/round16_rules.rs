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
