//! Screen and input tests for Swarm.

use super::*;
use crate::sprites::BOMB;
use swarm_core::{BOMB_H, BOMB_W, CANNON_W, FLYER_H, FLYER_W, Flyer, MARGIN, Missile, START_LIVES};

const FINGER: PointerId = PointerId::Touch(1);
const NOTHING: Held = Held {
    left: false,
    right: false,
    fire: false,
};

fn game() -> Game {
    Game::new(false, 1, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game on the field, its first wave holding still.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// Drop a bomb on the cannon and step until it lands.
fn bomb_cannon(game: &mut Game) -> Outcome {
    game.field.bombs.push(Missile {
        x: game.field.cannon().middle(),
        y: CANNON_Y - 4.0,
    });
    for _ in 0..10 {
        let outcome = game.step(NOTHING);
        if game.field.respawn > 0 || game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the bomb missed");
}

#[test]
fn any_start_key_or_tap_begins_a_game() {
    let mut game = game();
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.take_sounds().contains(&"wave"));
    let mut game = Game::new(true, 1, 0);
    let layout = portrait();
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not fire or hold anything.
    assert_eq!(game.held(NOTHING), NOTHING);
}

#[test]
fn held_keys_move_and_fire() {
    let mut game = playing();
    let x = game.field.cannon_x;
    game.step(Held {
        right: true,
        fire: true,
        ..NOTHING
    });
    assert!(game.field.cannon_x > x);
    assert_eq!(game.field.shots.len(), 1);
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn a_fire_key_tap_between_steps_still_shoots() {
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Fire);
    game.step(NOTHING);
    assert_eq!(game.field.shots.len(), 1);
    // One press, one shot, however long after.
    for _ in 0..40 {
        game.step(NOTHING);
    }
    let shots = game.take_sounds().iter().filter(|&&s| s == "shot").count();
    assert_eq!(shots, 1);
}

#[test]
fn thumb_buttons_move_and_fire_together() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "left"));
        press(
            &mut game,
            &layout,
            PointerId::Touch(2),
            button(&layout, "fire"),
        );
        let held = game.held(NOTHING);
        assert!(held.left && held.fire && !held.right);
        let x = game.field.cannon_x;
        for _ in 0..5 {
            game.step(NOTHING);
        }
        assert!(game.field.cannon_x < x);
        assert!(!game.field.shots.is_empty());
        // Lifting the moving thumb keeps the other one firing.
        game.handle(Event::Release { id: FINGER }, &layout);
        let held = game.held(NOTHING);
        assert!(!held.left && held.fire);
        press(&mut game, &layout, FINGER, button(&layout, "right"));
        assert!(game.held(NOTHING).right);
    }
}

#[test]
fn a_stray_finger_does_nothing_and_a_click_fires() {
    let layout = landscape();
    let mut game = playing();
    let field = center(layout.field_rect());
    press(&mut game, &layout, FINGER, field);
    assert_eq!(game.held(NOTHING), NOTHING);
    press(&mut game, &layout, PointerId::MouseLeft, field);
    assert!(game.held(NOTHING).fire);
}

#[test]
fn pause_by_key_or_button_freezes_the_field() {
    let layout = portrait();
    let mut game = playing();
    game.field.hold = 0;
    key(&mut game, Key::Pause);
    let origin = game.field.origin;
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.origin, origin);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_ne!(game.field.origin, origin);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.field.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.field.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_hit_shows_a_banner_and_the_last_one_ends_the_game() {
    let mut game = playing();
    bomb_cannon(&mut game);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some("CANNON HIT")
    );
    assert!(game.take_sounds().contains(&"boom"));
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(bomb_cannon(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"over") && !sounds.contains(&"boom"),
        "{sounds:?}"
    );
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 499;
    assert_eq!(bomb_cannon(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_landing_ends_the_game() {
    let mut game = playing();
    game.field.origin.1 = CANNON_Y;
    assert_eq!(game.step(NOTHING), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
}

#[test]
fn a_cleared_wave_announces_the_next() {
    let mut game = playing();
    for c in &mut game.field.creatures {
        c.alive = c.column == 4 && c.row == 4;
    }
    game.field.shelters.clear();
    let target = game.field.creature_rect(&game.field.creatures[4 * 9 + 4]);
    game.field.cannon_x = target.middle() - CANNON_W / 2.0;
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    assert_eq!(game.field.wave, 1);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("WAVE 2"));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 70;
    bomb_cannon(&mut game);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.field.score, game.field.lives), (0, START_LIVES));
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        for action in ["left", "right", "fire", "pause"] {
            assert!(actions.contains(&action), "no {action} button");
        }
        // Thumb buttons big enough to find without looking.
        for button in layout.buttons.iter().filter(|b| b.action != "pause") {
            assert!(button.rect.w >= 64 && button.rect.h >= 100, "{button:?}");
        }
    }
    // Upright, the thumb buttons sit under the field.
    let layout = portrait();
    let field = layout.field_rect();
    for button in layout.buttons.iter().filter(|b| b.action != "pause") {
        assert!(button.rect.y > field.y + field.h);
    }
}

#[test]
fn sprites_match_their_hit_boxes() {
    let size = |rows: &[&str]| {
        assert!(rows.iter().all(|r| r.len() == rows[0].len()));
        (rows[0].len() as f32 * PX, rows.len() as f32 * PX)
    };
    for kind in [Kind::Moth, Kind::Beetle, Kind::Blob] {
        let (frames, _) = creature_look(kind);
        for rows in frames {
            assert_eq!(size(rows), (CREATURE_W, CREATURE_H));
        }
        assert_ne!(frames[0], frames[1], "two frames");
    }
    assert_eq!(size(&CANNON), (CANNON_W, CANNON_H));
    assert_eq!(size(&FLYER), (FLYER_W, FLYER_H));
    assert_eq!(size(&BURST), (CREATURE_W, CREATURE_H));
    for rows in &BOMB {
        assert_eq!(size(rows), (BOMB_W, BOMB_H));
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 1, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Shots, bombs, a flyer, bursts and a crumbled shelter.
        game.field.hold = 0;
        game.field.shots.push(Missile { x: 100.0, y: 200.0 });
        game.field.bombs.push(Missile { x: 200.0, y: 250.0 });
        game.field.flyer = Some(Flyer {
            x: MARGIN,
            dir: 1.0,
            points: 300,
            age: 0,
        });
        game.field.shelters[1].cells[100..140].fill(false);
        game.field.creatures[3].alive = false;
        game.field.pops.push(swarm_core::Pop {
            x: 2.0,
            y: 28.0,
            steps: 5,
            points: Some(300),
        });
        game.field.pops.push(swarm_core::Pop {
            x: 160.0,
            y: 100.0,
            steps: 5,
            points: None,
        });
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas((game.field.cannon_x, CANNON_Y));
        assert_eq!(canvas.get(x + 8, y), Some(CANNON_COLOR), "cannon top");
        let (x, y) = layout.to_canvas((100.0, 200.0));
        assert_eq!(canvas.get(x, y), Some(WHITE), "shot");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        bomb_cannon(&mut game);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.extra_given = true; // or the score would bring a cannon
        bomb_cannon(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::March(0),
        Sound::March(1),
        Sound::March(2),
        Sound::March(3),
        Sound::Shot,
        Sound::Hit,
        Sound::CannonHit,
        Sound::Flyer,
        Sound::FlyerHit,
        Sound::ExtraLife,
        Sound::Wave,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["over", "chime"]) {
        assert!(names.contains(name), "no sound called {name}");
    }
    for (i, (name, samples)) in sounds.iter().enumerate() {
        assert!(!names[i + 1..].contains(name), "{name} twice");
        assert!(samples.iter().all(|s| s.abs() <= 1.0), "{name} clips");
        assert!(samples.iter().any(|s| s.abs() > 0.1), "{name} is silent");
        assert!(
            samples.len() < sfx::SAMPLE_RATE as usize,
            "{name} is too long"
        );
    }
    // The four march notes differ, and the flyer's warble fits in the
    // steps between its repeats.
    let march: Vec<&Vec<f32>> = (0..4).map(|n| &sounds[n].1).collect();
    assert!(march.windows(2).all(|w| w[0] != w[1]));
    let flyer = &sounds[names.iter().position(|&n| n == "flyer").unwrap()].1;
    let every = swarm_core::FLYER_SOUND_EVERY as f32 / 60.0;
    assert!(flyer.len() as f32 / sfx::SAMPLE_RATE as f32 <= every);
}

#[test]
fn the_march_beat_sounds_and_speeds_up() {
    let mut game = playing();
    game.field.hold = 0;
    game.take_sounds();
    let beats = |game: &mut Game| {
        (0..120)
            .map(|_| {
                game.field.bombs.clear(); // no hits to freeze the march
                game.step(NOTHING);
                game.take_sounds()
                    .iter()
                    .filter(|s| s.starts_with("march"))
                    .count()
            })
            .sum::<usize>()
    };
    let full = beats(&mut game);
    assert!(full >= 4, "{full} beats in 2 s");
    for c in game.field.creatures.iter_mut().skip(3) {
        c.alive = false;
    }
    assert!(beats(&mut game) > 4 * full);
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["chime"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}
