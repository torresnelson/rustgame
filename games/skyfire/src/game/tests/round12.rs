//! Round twelve of the interface (`plans/claude/ui/skyfire-round12.md`):
//! a locked heat's condition told once, the call clear of the canvas
//! foot, a heard light-up skip, Space after a click, a rail tap in a
//! light-up and the hot core on every flier that fires back.

use super::hub::early;
use super::round11::{grown, locked, logged, meet};
use super::*;

// F1: a locked heat says its condition once.

#[test]
fn a_locked_heat_says_its_condition_once() {
    for layout in [landscape(), portrait()] {
        let game = locked();
        let log = logged(&game, &layout);
        let count = |text: &str| log.said.iter().filter(|s| s.text == text).count();
        assert_eq!(count("WIN AT NORMAL"), 1, "{:?}", layout.size);
        assert_eq!(count(LOCKED_LINE), 1, "{:?}", layout.size);
        let line = log.said.iter().find(|s| s.text == LOCKED_LINE).unwrap();
        assert!(line.rect.x >= 0 && line.rect.x + line.rect.w <= layout.size.0);
        // An open mode keeps its best there.
        let open = logged(&early(), &layout);
        assert!(!open.said.iter().any(|s| s.text == LOCKED_LINE));
    }
}

// F2: the call clears the canvas foot.

#[test]
fn the_call_clears_the_canvas_foot() {
    for layout in [landscape(), portrait()] {
        let first = Game::new(false, 1, 0);
        let later = early();
        let mut nudged = early();
        press(&mut nudged, &layout, FINGER, center(layout.hangar.door));
        for (name, game) in [("first", first), ("later", later), ("nudged", nudged)] {
            let log = logged(&game, &layout);
            let call = log.said.iter().find(|s| s.text.starts_with("TAP "));
            let call = call.unwrap_or_else(|| panic!("{name}: a call"));
            // Its outline, with a free row under it.
            let text = grown(call.rect, 1);
            assert!(
                text.y + text.h < layout.size.1,
                "{name} {:?}: {text:?}",
                layout.size
            );
            assert!(!meet(text, grown(layout.hangar.launch, 4)), "{name}");
        }
    }
}

// F3: a skip is heard.

/// A visit lighting three bays, `LIGHT_DELAY + 5` steps in, its sounds
/// taken.
fn mid_light_up() -> Game {
    let mut game = super::hub::three_new();
    for _ in 0..LIGHT_DELAY + 5 {
        game.step(NOTHING);
    }
    assert!(game.lighting().is_some());
    game.take_sounds();
    game
}

#[test]
fn a_skipped_light_up_chimes_once() {
    for layout in [landscape(), portrait()] {
        // A tap that starts nothing: every sign on, one chime.
        let mut game = mid_light_up();
        press(&mut game, &layout, FINGER, center(layout.hangar.door));
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.lighting().is_none());
        assert_eq!(game.take_sounds(), ["lit"], "{:?}", layout.size);
        // A silent key (the focus moves up): the chime.
        let mut game = mid_light_up();
        key(&mut game, Key::Up);
        assert_eq!(game.take_sounds(), ["lit"]);
        // A key that acts with a sound: its sound only.
        let mut game = mid_light_up();
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
        assert!(!game.take_sounds().contains(&"lit"));
        // Nothing more chimes once skipped.
        let mut game = mid_light_up();
        key(&mut game, Key::Up);
        game.take_sounds();
        for _ in 0..LIGHT_MAX_STEPS {
            game.step(NOTHING);
        }
        assert!(!game.take_sounds().contains(&"lit"));
    }
}
