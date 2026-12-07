//! Round eleven of the interface (`plans/claude/ui/skyfire-round11.md`):
//! the call clear of LAUNCH, a shut LAUNCH on a locked heat, big print
//! where it fits, news that waits for a jump, the later wall's call, the
//! lap's news at its moment, a shut bay's caption and the launch.

use super::hub::early;
use super::*;

/// What `game` draws on `layout`, as logged.
fn logged(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

/// `rect` grown by `by` on every side.
fn grown(rect: Rect, by: i32) -> Rect {
    Rect::new(rect.x - by, rect.y - by, rect.w + 2 * by, rect.h + 2 * by)
}

/// Whether two rects share a pixel.
fn meet(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

// F1: the call clears LAUNCH and its focus ring.

#[test]
fn the_call_clears_launch_and_its_ring() {
    for layout in [landscape(), portrait()] {
        let first = Game::new(false, 1, 0);
        let mut nudged = early();
        press(&mut nudged, &layout, FINGER, center(layout.hangar.door));
        assert!(nudged.nudged());
        for (name, game) in [("first", first), ("nudged", nudged)] {
            assert_eq!(game.hub.focus, Focus::Launch);
            let log = logged(&game, &layout);
            let call = log
                .said
                .iter()
                .find(|s| s.text.starts_with("TAP "))
                .unwrap_or_else(|| panic!("{name}: a call"));
            let text = grown(call.rect, 1);
            let ring = grown(layout.hangar.launch, 4);
            assert!(
                !meet(text, ring),
                "{name} {:?}: {text:?} meets {ring:?}",
                layout.size
            );
            let canvas = Rect::new(0, 0, layout.size.0, layout.size.1);
            assert!(meet(canvas, text) && text.y + text.h <= canvas.h, "{name}");
        }
    }
}
