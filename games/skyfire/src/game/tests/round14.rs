//! Round fourteen's rules in the game (`plans/claude/skyfire-runs-design.md`,
//! direction A): SEEDED runs save nothing, rules round 9's keys, the
//! rules round 8 bests kept readable and the last typed code.

use super::*;
use skyfire_core::SeedCode;

/// What a store holds after `saves`.
fn stored(saves: &[(String, String)], key: &str) -> Option<String> {
    saves.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

#[test]
fn every_run_has_a_seed_code() {
    let game = Game::new(false, u64::MAX, 0);
    let code = game.run_code();
    assert_eq!(code.seed(), skyfire_core::run_seed(u64::MAX));
    assert_eq!(SeedCode::parse(&code.text()), Ok(code));
}

#[test]
fn a_seeded_run_saves_nothing() {
    let mut game = game();
    game.progress.runs = 4;
    game.progress.medals = 0b1;
    let before = game.progress;
    let best = game.best;
    let code = SeedCode::from_seed(4_242);
    game.launch_seeded(code);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.seeded_run());
    assert_eq!(game.run_code(), code);
    assert!(game.field.is_seeded());
    // Mid-run and over, the store gets the progress as it launched and
    // the code, and no best of any mode.
    game.field.score = 900_000;
    game.field.leg = Leg::Boss;
    game.step(NOTHING);
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    let saves = game.saves();
    assert_eq!(stored(&saves, PROGRESS_KEY), Some(before.to_text()));
    assert_eq!(stored(&saves, SEED_KEY), Some(code.text()));
    assert!(stored(&saves, STORAGE_KEY).is_none(), "{saves:?}");
    assert!(stored(&saves, hangar::DAILY_KEY).is_none());
    // FLY AGAIN flies the same code, still saving nothing.
    while game.phase != Phase::Playing {
        key(&mut game, Key::Fire);
        game.step(NOTHING);
    }
    assert_eq!((game.seeded, game.run_code()), (Some(code), code));
    assert_eq!(stored(&game.saves(), PROGRESS_KEY), Some(before.to_text()));
    // Put away, the run leaves the progress and the best as they were.
    game.put_run_away();
    assert!(!game.seeded_run() && game.seeded.is_none());
    assert_eq!((game.progress, game.best), (before, best));
    assert!(!game.new_field().is_seeded());
}

#[test]
fn rules_round_9_starts_new_bests_and_keeps_the_round_8_ones_readable() {
    // Rules rounds 10 and 11 (rounds sixteen and seventeen) moved the
    // bests on again: `round16_rules.rs` and `round17_rules.rs` pin
    // their keys. DAILY's record moved with round 11's.
    assert_eq!(hangar::DAILY_KEY, "skyfire.daily.r11");
    let store = [
        ("skyfire.best.r8", "123400"),
        ("skyfire.best.r8.h1", "5600"),
        ("skyfire.best.cadet.r8", "777"),
        (STORAGE_KEY, "42"),
        (SEED_KEY, "not a code"),
    ];
    let load = |key: &str| {
        store
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    };
    let mut game = Game::new(false, 1, 0);
    game.load(load);
    assert_eq!((game.best, game.r8_best()), (42, Some(123_400)));
    game.pick_mode(true, 0);
    assert_eq!(game.r8_best(), Some(777));
    // A bad code in the store is dropped; a good one comes back.
    assert_eq!(game.typed_code, None);
    let code = SeedCode::from_seed(99);
    let mut game = Game::new(false, 1, 0);
    game.load(|key| (key == SEED_KEY).then(|| code.spaced()));
    assert_eq!((game.typed_code, game.r8_best()), (Some(code), None));
}
