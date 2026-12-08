//! Round thirteen of the interface (`plans/claude/ui/skyfire-round13.md`):
//! the banner probe counting what the player sees, the echo guard on a
//! tap pair, an item's news shown on its gear first, and the hot core
//! keyed and lit only while a kill would draw revenge.

use super::qa::{Cover, Read, crossers, watch};
use super::*;

// F1: the banner probe counts a banner only while its words show.

/// A game in a fight with `text` just come up on the banner, nothing
/// on the field.
fn fresh_banner(text: &str) -> Game {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.banners.waiting.clear();
    game.steps += BANNER_STEPS;
    put_banner(&mut game, text, 0);
    game
}

/// Watch `game` for `steps` steps of the clock (the field held still),
/// then the banner's read.
fn watched(game: &mut Game, steps: u64) -> Option<Read> {
    let mut current = None;
    let mut reads = Vec::new();
    for _ in 0..steps {
        game.steps += 1;
        watch(&mut current, &mut reads, game);
    }
    current.map(|c| c.1).filter(|r| r.up > 0)
}

#[test]
fn the_probe_counts_a_banner_only_while_its_words_show() {
    use crate::game::banners::{GROW, READ_STEPS, READ_STEPS_TWO};
    // A plate that opens as the boss falls (the leg already past the
    // fight) is no fight banner.
    let mut game = fresh_banner("SECTOR CLEAR");
    game.field.leg = Leg::Salvage;
    assert!(watched(&mut game, 30).is_none());
    // Its opening is not counted: the words are not up yet.
    let mut game = fresh_banner("EXTRA SHIP");
    assert!(watched(&mut game, GROW - 1).is_none());
    // A one-line banner clear for a one-line read has been read...
    let mut game = fresh_banner("EXTRA SHIP");
    let read = watched(&mut game, GROW + READ_STEPS).unwrap();
    assert_eq!(read.up, READ_STEPS + 1);
    assert!(!read.unread());
    // ...a two-line one needs its longer read.
    let mut game = fresh_banner("DILATOR");
    let read = watched(&mut game, GROW + READ_STEPS).unwrap();
    assert!(read.unread());
    let mut game = fresh_banner("DILATOR");
    assert!(!watched(&mut game, GROW + READ_STEPS_TWO).unwrap().unread());
    // Each is filed by what it tells.
    assert_eq!(super::qa::banner_class("DILATOR"), "item");
    assert_eq!(super::qa::banner_class("EXTRA SHIP"), "record");
    assert_eq!(super::qa::banner_class("SECTOR CLEAR"), "place");
}

#[test]
fn the_probe_tells_the_ship_from_what_hides_the_words() {
    let mut game = fresh_banner("DILATOR");
    game.steps += crate::game::banners::GROW;
    let [title, _] = game.banner_words("DILATOR", None);
    game.field.ship.x = (title.x + title.w / 2) as f32;
    game.field.ship.y = (title.y + title.h / 2) as f32;
    assert_eq!(
        crossers(&game),
        Cover {
            ship: true,
            ..Cover::default()
        }
    );
    // The pilot's own ship does not stop a read.
    let read = watched(&mut game, 100).unwrap();
    assert!(!read.unread(), "{read:?}");
}

// D1 A: the second tap of a pair never acts on the screen the first
// opened.

/// `game` lost its last ship, its game over taking taps.
fn over_from(mut game: Game) -> Game {
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
    game.take_sounds();
    game
}

/// A finger's tap: down and up at `pos`.
fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    press(game, layout, FINGER, pos);
    game.handle(Event::Release { id: FINGER }, layout);
}

/// A tap at `pos`, `gap` steps, a tap at `pos` again, a step.
fn tapped_twice(mut game: Game, layout: &Layout, pos: (i32, i32), gap: u64) -> Game {
    tap(&mut game, layout, pos);
    for _ in 0..gap {
        game.step(NOTHING);
    }
    game.take_sounds();
    tap(&mut game, layout, pos);
    game.step(NOTHING);
    game
}

/// A screen change made by a tap, for the echo tests: a name, a maker
/// of the game before, where the tap lands.
type Pair = (&'static str, Box<dyn Fn() -> Game>, (i32, i32));

/// The game over with something lit the hangar has not shown.
fn news() -> Game {
    let mut game = over_from(super::hub::early());
    game.progress.sector = 5;
    game.progress.normal = 5;
    assert!(game.new_inside());
    game
}

/// The game over with nothing new.
fn plain() -> Game {
    use crate::game::hangar as rules;
    let mut game = over_from(super::hub::early());
    rules::see(&mut game.progress, &rules::Part::LADDER);
    game
}

fn tap_pairs(layout: &Layout) -> Vec<Pair> {
    use super::hub::{early, opened, veteran_pilot};
    use crate::game::hangar::Station;
    let (hangar, again) = news().over_plates(layout).unwrap();
    let launch = layout.hangar.launch;
    let lay = layout.clone();
    let paused = move || {
        let mut game = playing();
        tap(&mut game, &lay, button(&lay, "pause"));
        game.steps += ECHO_STEPS;
        game
    };
    vec![
        ("hangar, news", Box::new(news), center(hangar)),
        ("hangar", Box::new(plain), center(hangar)),
        ("fly again", Box::new(plain), center(again)),
        (
            "launch",
            Box::new(early),
            (launch.x + launch.w - 30, launch.y + launch.h / 2),
        ),
        (
            "first launch",
            Box::new(|| Game::new(false, 1, 0)),
            center(again),
        ),
        (
            "back",
            Box::new(|| opened(early(), Station::Medals)),
            center(layout.hangar.panel.back),
        ),
        (
            "fly today",
            Box::new(|| opened(veteran_pilot(), Station::Daily)),
            center(layout.hangar.panel.action),
        ),
        ("pause", Box::new(playing), button(layout, "pause")),
        (
            "end run",
            Box::new(paused),
            center(Game::end_chip(layout.field_rect())),
        ),
    ]
}

#[test]
fn a_double_tap_never_acts_on_the_next_screen() {
    for layout in [landscape(), portrait()] {
        for gap in [2, 15, ECHO_STEPS - 2] {
            for (name, make, pos) in tap_pairs(&layout) {
                let mut once = make();
                tap(&mut once, &layout, pos);
                once.step(NOTHING);
                let bombs = once.field.bombs;
                let twice = tapped_twice(make(), &layout, pos, gap);
                let at = format!("{name}, gap {gap}, {:?}", layout.size);
                assert_eq!(twice.phase, once.phase, "{at}");
                assert_eq!(
                    twice.hub.open.map(|o| o.station),
                    once.hub.open.map(|o| o.station),
                    "{at}"
                );
                assert_eq!(twice.field.bombs, bombs, "{at}: no bomb");
                assert_eq!(twice.end_armed(), once.end_armed(), "{at}");
                assert!(twice.sounds.is_empty(), "{at}: {:?}", twice.sounds);
                if name == "hangar, news" {
                    assert!(twice.lighting().is_some(), "{at}: the light-up plays on");
                }
            }
        }
    }
}

#[test]
fn a_tap_after_the_echo_or_elsewhere_acts() {
    for layout in [landscape(), portrait()] {
        // After `ECHO_STEPS`, the same spot acts as it always has.
        for (name, make, pos) in tap_pairs(&layout) {
            let twice = tapped_twice(make(), &layout, pos, ECHO_STEPS);
            let at = format!("{name}, {:?}", layout.size);
            match name {
                "fly again" | "fly today" => {
                    assert_eq!(twice.field.bombs, START_BOMBS - 1, "{at}")
                }
                "pause" => assert_eq!(twice.phase, Phase::Playing, "{at}"),
                "end run" => assert_eq!(twice.phase, Phase::Over, "{at}"),
                _ => {}
            }
        }
        // Inside the window, a tap away from the first acts at once: a
        // bay after HANGAR opens.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(1);
        let mut game = make();
        tap(&mut game, &layout, pos);
        game.step(NOTHING);
        let medals = layout.hangar.bays[0];
        tap(&mut game, &layout, center(medals));
        assert!(game.hub.open.is_some(), "{:?}", layout.size);
        // In play an echo still flies the ship: a drag starts.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(2);
        let mut game = make();
        tap(&mut game, &layout, pos);
        game.step(NOTHING);
        press(&mut game, &layout, FINGER, pos);
        assert_eq!(game.drags.len(), 1, "{:?}", layout.size);
        assert_eq!(game.field.bombs, START_BOMBS);
        // Keys are never echoes: Fire on the wall right after HANGAR
        // launches.
        let (_, make, pos) = tap_pairs(&layout).swap_remove(1);
        let mut game = make();
        tap(&mut game, &layout, pos);
        key(&mut game, Key::Fire);
        assert_eq!(game.phase, Phase::Playing);
    }
}
