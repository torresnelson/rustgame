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
