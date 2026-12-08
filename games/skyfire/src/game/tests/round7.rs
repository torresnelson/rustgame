//! Round seven's screens: `SHIELD GONE` under the play and as long as the
//! blink, the call to fly again clear of the chip's moat (and a nudge
//! for a tap in it), the pause list's newest items, and the bigger
//! shatter.

use super::*;
use skyfire_core::SHIELD_GRACE;

// SHIELD GONE (R1, R2, R14).

/// A game in play (CADET if `cadet`) whose ship at field `y`, with a
/// still pellet beside it at y 160, has just lost its shield.
fn broken_at(cadet: bool, y: f32) -> Game {
    let mut game = game_on_ready();
    if cadet {
        key(&mut game, Key::Left);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.cadet_run(), cadet);
    game.field.leg = Leg::Boss;
    game.banners.live = None;
    game.field.ship.y = y;
    game.field.ship.shield = true;
    shoot_ship(&mut game);
    assert!(!game.field.ship.shield && game.field.ship.in_play());
    game.field.bullets.push(Bullet {
        x: game.field.ship.x + 24.0,
        y: 160.0,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    game
}

/// How `SHIELD GONE` is said on `layout` now, if it is.
fn shield_gone(game: &Game, layout: &Layout) -> Option<(draw::Size, Rgb, bool)> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    log.said
        .iter()
        .find(|l| l.text == "SHIELD GONE")
        .map(|l| (l.size, l.color, l.outlined))
}

fn frame(game: &Game, layout: &Layout) -> Canvas {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    canvas
}

#[test]
fn shield_gone_never_hides_the_ship_or_a_bullet() {
    for layout in [landscape(), portrait()] {
        for cadet in [true, false] {
            for ship_y in [150.0, 160.0, 200.0] {
                let mut game = broken_at(cadet, ship_y);
                let mut ship_seen = false;
                let mut label_seen = false;
                while shield_gone(&game, &layout).is_some() {
                    // The label alone: the shards thrown off the field.
                    let shatter = game.shatter.expect("broken");
                    game.shatter = Some(Shatter {
                        x: -1_000.0,
                        y: -1_000.0,
                        ..shatter
                    });
                    let labelled = frame(&game, &layout);
                    game.shatter = None;
                    let plain = frame(&game, &layout);
                    // The pixels the ship (shadow and flame included) and
                    // the pellets paint: those that go with them.
                    let bullets = std::mem::take(&mut game.field.bullets);
                    game.field.ship.respawn = 1;
                    let bare = frame(&game, &layout);
                    game.field.ship.respawn = 0;
                    game.field.bullets = bullets;
                    game.shatter = Some(shatter);
                    let (w, h) = layout.size;
                    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                        if plain.get(x, y) == bare.get(x, y) {
                            continue;
                        }
                        let near_ship = {
                            let (sx, sy) = layout.to_canvas(game.field.ship.pos());
                            (x - sx).abs() < 20 && (y - sy).abs() < 24
                        };
                        ship_seen |= near_ship;
                        assert_eq!(
                            labelled.get(x, y),
                            plain.get(x, y),
                            "{cadet} ship y {ship_y} age {}: ({x}, {y})",
                            game.steps - shatter.step
                        );
                    }
                    label_seen |= (0..h)
                        .flat_map(|y| (0..w).map(move |x| (x, y)))
                        .any(|(x, y)| labelled.get(x, y) != plain.get(x, y));
                    game.step(NOTHING);
                }
                assert!(ship_seen && label_seen, "{cadet} {ship_y}");
            }
        }
    }
}

#[test]
fn shield_gone_lasts_the_blink() {
    for layout in [landscape(), portrait()] {
        for cadet in [true, false] {
            let mut game = broken_at(cadet, 160.0);
            assert_eq!(game.field.ship.invulnerable, SHIELD_GRACE);
            // The blink lasts the grace, plus the break's freeze.
            let frozen = game.stop as u64;
            let mut age = 0;
            while game.field.ship.invulnerable > 0 {
                let said = shield_gone(&game, &layout);
                assert_eq!(
                    said,
                    Some((draw::Size::Scale(2), GOLD, true)),
                    "{cadet} age {age}"
                );
                game.step(NOTHING);
                age += 1;
            }
            assert_eq!(age, SHIELD_GRACE as u64 + frozen, "{cadet}");
            assert_eq!(shield_gone(&game, &layout), None, "{cadet}: gone");
            // A new shield takes it down at once.
            let mut back = broken_at(cadet, 160.0);
            back.field.ship.shield = true;
            assert_eq!(shield_gone(&back, &layout), None, "{cadet}");
        }
    }
}

#[test]
fn shield_gone_shows_in_every_mode() {
    let layout = landscape();
    for heat in [0, 1] {
        let mut game = game_on_ready();
        game.progress.heat = 1;
        game.pick_heat(heat);
        key(&mut game, Key::Start);
        assert_eq!(game.field.heat, heat);
        game.field.leg = Leg::Boss;
        game.banners.live = None;
        game.field.ship.shield = true;
        shoot_ship(&mut game);
        assert!(shield_gone(&game, &layout).is_some(), "heat {heat}");
    }
    assert!(shield_gone(&broken_at(true, 200.0), &layout).is_some());
}

#[test]
fn a_ship_lost_after_the_blink_never_says_shield_gone() {
    let layout = landscape();
    let mut game = broken_at(false, 200.0);
    game.field.bullets.clear();
    while game.field.ship.invulnerable > 0 {
        game.step(NOTHING);
    }
    shoot_ship(&mut game);
    assert!(!game.field.ship.in_play(), "lost");
    while game.field.ship.invulnerable == 0 {
        game.step(NOTHING);
    }
    assert!(game.field.ship.in_play(), "the next ship blinks in");
    assert_eq!(shield_gone(&game, &layout), None);
}

// The call to fly again, clear of the chip's moat (R9).

/// The game over screen with the mode chip up on page `page`, at a
/// step its blinking call to fly again shows.
fn over_on_page(page: u64) -> Game {
    let mut game = chip_up(true);
    game.steps += page * draw::SUMMARY_PAGE_STEPS;
    while (game.steps / 30) % 3 == 2 {
        game.step(NOTHING);
    }
    assert_eq!(game.summary_page_shown() as u64, page);
    game
}

/// Where `text` is said on `layout` now, if it is.
fn said_at(game: &Game, layout: &Layout, text: &str) -> Option<Rect> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    log.said.iter().find(|l| l.text == text).map(|l| l.rect)
}

#[test]
fn the_moat_never_covers_the_call_to_fly_again() {
    for layout in [landscape(), portrait()] {
        for page in 0..2 {
            let game = over_on_page(page);
            let words = said_at(&game, &layout, "TAP TO FLY AGAIN").expect("shown");
            let moat = game.heat_moat_at(&layout);
            // No lit pixel of the words inside the moat.
            let canvas = frame(&game, &layout);
            let lit = (moat.y..moat.y + moat.h)
                .flat_map(|y| (moat.x..moat.x + moat.w).map(move |x| (x, y)))
                .filter(|&(x, y)| contains(words, (x, y)))
                .filter(|&(x, y)| canvas.get(x, y) == Some(sandbox_ui::pixel::palette::WHITE))
                .count();
            assert_eq!(lit, 0, "page {page}: {words:?} {moat:?}");
            assert!(!overlaps(words, moat), "page {page}: {words:?} {moat:?}");
            // Inside the box, under the chip.
            let rect = game.summary_rect(layout.field_rect());
            assert!(inside_rect(rect, words), "{words:?} in {rect:?}");
        }
    }
}

#[test]
fn a_tap_on_the_words_flies_again() {
    for layout in [landscape(), portrait()] {
        let game = over_on_page(0);
        let words = said_at(&game, &layout, "TAP TO FLY AGAIN").expect("shown");
        for pos in [
            center(words),
            (words.x, words.y),
            (words.x + words.w - 1, words.y + words.h - 1),
        ] {
            let mut tapped = over_on_page(0);
            press(&mut tapped, &layout, FINGER, pos);
            assert_eq!(tapped.phase, Phase::Playing, "{pos:?} in {words:?}");
            assert_eq!(tapped.field.heat, 0, "NORMAL, as picked");
        }
    }
}

// A tap in the moat nudges (R10).

/// The screen's call to start: on the title, or on the game over box.
fn call(over: bool) -> &'static str {
    if over {
        "TAP TO FLY AGAIN"
    } else {
        "TAP OR PRESS SPACE"
    }
}

/// The colour the call to start is said in now, if it shows.
fn call_color(game: &Game, layout: &Layout, over: bool) -> Option<Rgb> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    log.said
        .iter()
        .find(|l| l.text == call(over))
        .map(|l| l.color)
}

#[test]
fn a_tap_in_the_moat_nudges() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let mut game = chip_up(over);
            game.take_sounds();
            let target = game.heat_target_at(&layout);
            let pos = (target.x - 2, center(target).1);
            assert!(contains(game.heat_moat_at(&layout), pos));
            let (mode, phase) = (game.mode_label(), game.phase);
            press(&mut game, &layout, FINGER, pos);
            game.handle(Event::Release { id: FINGER }, &layout);
            assert_eq!(game.take_sounds(), ["nudge"], "{over}: once");
            // The call lit gold and steady, whatever its blink.
            for step in 0..MOAT_NUDGE_STEPS {
                let color = call_color(&game, &layout, over);
                assert_eq!(color, Some(GOLD), "{over} step {step}");
                game.step(NOTHING);
                assert!(game.take_sounds().is_empty());
            }
            assert_ne!(call_color(&game, &layout, over), Some(GOLD), "{over}");
            assert_eq!((game.mode_label(), game.phase), (mode, phase));
        }
    }
}

// The pause's CARGO list, newest first (R11).

/// A game in play holding `count` items, paused.
fn paused_holding(count: usize) -> Game {
    let mut game = playing();
    for item in Item::ALL {
        if game.field.items.len() == count {
            break;
        }
        game.field.take_item(item);
    }
    assert_eq!(game.field.items.len(), count);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    game
}

#[test]
fn the_pause_lists_the_newest_items() {
    // Three and two rows: each tells what its item does (round
    // thirteen, D2 B).
    for (layout, rows) in [(landscape(), 3), (portrait(), 2)] {
        assert_eq!(draw::build_rows(&layout), rows);
        let game = paused_holding(7);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| game.draw(&mut canvas, &layout));
        let names: Vec<&str> = game.field.items.iter().map(|i| i.info().name).collect();
        let said: Vec<&str> = log
            .said
            .iter()
            .map(|l| l.text.as_str())
            .filter(|t| names.contains(t))
            .collect();
        let newest: Vec<&str> = names.iter().rev().take(rows).copied().collect();
        assert_eq!(said, newest, "{rows} rows");
        assert_eq!(game.cargo_title(rows), format!("CARGO {rows} OF 7"));
        // All named: just CARGO.
        assert_eq!(paused_holding(rows).cargo_title(rows), "CARGO");
        assert_eq!(paused_holding(1).cargo_title(rows), "CARGO");
    }
}

#[test]
fn the_pause_list_clears_the_icon_row() {
    let layout = portrait();
    let area = layout.field_rect();
    assert!(layout.cargo.is_none(), "upright: the icon row shows");
    let cargo = Game::build_rect(area, draw::build_rows(&layout));
    let gap = draw::item_strip_y(area) - (cargo.y + cargo.h);
    assert!(gap >= 12, "{gap} px above the icon row");
    // Drawn with 7 items, the icon row's pixels are those of play.
    let mut game = paused_holding(7);
    let paused = frame(&game, &layout);
    key(&mut game, Key::Pause);
    let play = frame(&game, &layout);
    let row = Rect::new(area.x, draw::item_strip_y(area), area.w, 12);
    for y in row.y..row.y + row.h {
        for x in row.x + 90..row.x + row.w - 60 {
            assert_eq!(paused.get(x, y), play.get(x, y), "({x}, {y})");
        }
    }
}

// The bigger shatter (R13).

#[test]
fn a_shield_break_freezes_briefly() {
    let game = broken_at(false, 200.0);
    assert_eq!(game.stop, HITSTOP_SHIELD);
    assert_eq!(HITSTOP_SHIELD, HITSTOP_ELITE, "an elite kill's freeze");
    assert_eq!(game.shake.px, SHAKE_SHIELD.0);
    assert_eq!(game.shake.left, SHAKE_SHIELD.1);
    assert_eq!(SHAKE_SHIELD, SHAKE_ELITE, "and its shake");
    // With a ship lost in the same step: the larger, within the cap.
    let mut both = playing();
    both.juice(&[Sound::ShieldHit, Sound::PlayerHit]);
    assert_eq!(both.stop, HITSTOP_SHIP.max(HITSTOP_SHIELD));
    assert!(both.stop <= HITSTOP_MAX);
    assert_eq!(both.shake.px, SHAKE_SHIP.0);
    // The field waits out the freeze, then goes on.
    let mut game = broken_at(false, 200.0);
    let blink = game.field.ship.invulnerable;
    for _ in 0..HITSTOP_SHIELD {
        game.step(NOTHING);
        assert_eq!(game.field.ship.invulnerable, blink, "frozen");
    }
    game.step(NOTHING);
    assert_eq!(game.field.ship.invulnerable, blink - 1);
}

/// Round seven's screens for `screenshots` (`shot` draws a game):
/// `SHIELD GONE` over a ship at y 160 with a pellet beside it, in CADET
/// and NORMAL; a nudge on the title and on game over; the pause with
/// seven items.
pub(super) fn round_seven_shots(shot: &dyn Fn(&Game, &str)) {
    shot(&paused_holding(7), "paused-seven-items");
    for (over, screen) in [(false, "nudge-ready"), (true, "nudge-over")] {
        let mut game = chip_up(over);
        // On the blink's dark third, so the steady gold shows.
        while (game.steps / 30) % 3 != 2 {
            game.step(NOTHING);
        }
        let layout = landscape();
        let target = game.heat_target_at(&layout);
        press(&mut game, &layout, FINGER, (target.x - 2, center(target).1));
        shot(&game, screen);
    }
    for (cadet, screen) in [(true, "cadet-shield-gone"), (false, "normal-shield-gone")] {
        let mut game = broken_at(cadet, 160.0);
        // On a frame the ship shows (it blinks 4 steps on, 4 off).
        game.step(NOTHING);
        while (game.steps / 4).is_multiple_of(2) {
            game.step(NOTHING);
        }
        shot(&game, screen);
    }
}
