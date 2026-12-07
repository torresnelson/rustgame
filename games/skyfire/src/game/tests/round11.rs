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

// F3: a locked heat's LAUNCH is shut.

type Rgb = sandbox_ui::Rgb;

/// The pixels of `rect` on `game` drawn on `layout`.
fn pixels(game: &Game, layout: &Layout, rect: Rect) -> Vec<Rgb> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    (rect.y..rect.y + rect.h)
        .flat_map(|y| (rect.x..rect.x + rect.w).map(move |x| (x, y)))
        .filter_map(|(x, y)| canvas.get(x, y))
        .collect()
}

/// A pilot a few runs in, the chip turned to the locked HEAT 1.
fn locked() -> Game {
    let mut game = early();
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert!(game.hub.locked);
    game
}

#[test]
fn a_locked_heat_draws_launch_shut() {
    use sandbox_ui::pixel::palette as master;
    // The shut word reads as text, its edge as an object (WCAG).
    assert!(master::contrast(master::DIM, master::BLACK) >= 4.5);
    assert!(master::contrast(master::GREY, master::BLACK) >= 3.0);
    for layout in [landscape(), portrait()] {
        let wall = &layout.hangar;
        let open = early();
        let shut = locked();
        let plate = wall.launch;
        let inside = grown(plate, -3);
        let flame = Rect::new(wall.fighter.0 - 16, wall.fighter.1 + 16, 32, 9);
        let lit = |game: &Game, rect: Rect, colours: &[Rgb]| {
            pixels(game, &layout, rect)
                .iter()
                .filter(|c| colours.contains(c))
                .count()
        };
        // Open: a white word and a burning flame.
        assert!(lit(&open, inside, &[master::WHITE]) > 50);
        assert!(lit(&open, flame, &palette::FLAME) > 0);
        // Locked: a dim word, a grey edge, the flame out, no call.
        assert_eq!(lit(&shut, inside, &[master::WHITE]), 0, "{:?}", layout.size);
        assert!(lit(&shut, inside, &[master::DIM]) > 50);
        let edge = Rect::new(plate.x, plate.y + plate.h / 2, 1, 1);
        assert_eq!(pixels(&shut, &layout, edge), [master::GREY]);
        assert_eq!(lit(&shut, flame, &palette::FLAME), 0, "flame out");
        let log = logged(&shut, &layout);
        assert!(!log.said.iter().any(|s| s.text.starts_with("TAP ")));
        // A launch on it still nudges.
        let mut tried = locked();
        key(&mut tried, Key::Fire);
        assert_eq!(tried.phase, Phase::Ready);
        assert!(tried.nudged());
    }
}
