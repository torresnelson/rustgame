//! The hangar hub (`plans/claude/skyfire-hangar.md`,
//! `plans/claude/ui/skyfire-hangar.md`): the save's new fields, the
//! unlock ladder and goals, DAILY, the wall's layout, taps and keys,
//! the light-up, the panels and the game over plates.

use super::*;

// The save (design: rules touched).

#[test]
fn a_save_keeps_what_the_hangar_has_shown_and_the_nearest_medal() {
    let progress = Progress {
        runs: 4,
        seen: Some(0b1011),
        near: 2,
        mark: 41,
        ..Progress::default()
    };
    let text = progress.to_text();
    assert!(text.ends_with(";seen=11;near=2;mark=41"), "{text}");
    assert_eq!(Progress::parse(&text), progress);
    // A save from before the hangar has no `seen`: it reads `None`, so
    // the hangar can tell a veteran from a pilot who has seen nothing.
    let old = Progress::parse("runs=12;wins=1;sector=9;heat=1;medals=37");
    assert_eq!((old.seen, old.near, old.mark), (None, 0, 0));
    assert_eq!(Progress::parse("seen=0").seen, Some(0));
    assert_eq!(Progress::parse("seen=x").seen, None);
}

#[test]
fn an_old_save_loads_unchanged_with_its_earned_bays_seen() {
    let text = "runs=12;wins=1;sector=9;heat=1;medals=37;pick=1;cadet=0;normal=9;rules=8";
    let mut game = Game::new(false, 1, 0);
    game.load(|key| (key == PROGRESS_KEY).then(|| text.to_string()));
    let old = Progress::parse(text);
    // Every field as it was; only `seen` is filled in.
    assert_eq!(
        Progress {
            seen: None,
            ..game.progress
        },
        old
    );
    assert!(crate::game::hangar::unseen(&game.progress).is_empty());
    // A new pilot's save starts with nothing seen.
    let mut new = Game::new(false, 1, 0);
    new.load(|_| None);
    assert_eq!(new.progress.seen, Some(0));
}

#[test]
fn a_game_over_keeps_the_medal_the_run_came_nearest_to() {
    let mut game = playing();
    game.field.chain.best = 41;
    game.progress.medals = medal("CHAIN 25");
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    let index = MEDALS.iter().position(|m| m.name == "CHAIN 60").unwrap();
    assert_eq!(
        (game.progress.near, game.progress.mark),
        (index as u32 + 1, 41)
    );
    // Every medal earned: none to pin.
    let mut game = playing();
    game.progress.medals = (1 << MEDALS.len()) - 1;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!((game.progress.near, game.progress.mark), (0, 0));
}
