//! Screen and input tests for Dive.

use super::*;
use crate::palette;
use crate::sprites::{BULLET, SHIP};
use dive_core::{BULLET_H, BULLET_W, Bullet, Pop, SIZE, START_LIVES, Shot};
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);
const NOTHING: Held = Held {
    left: false,
    right: false,
    fire: false,
    target: None,
};

fn game() -> Game {
    Game::new(false, 1, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game on the field, its first stage waiting to come in.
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

/// Drop a bullet on the ship and step until it lands.
fn hit_ship(game: &mut Game) -> Outcome {
    game.field.bullets.push(Bullet {
        x: game.field.ship_x,
        y: SHIP_Y - 10.0,
        dx: 0.0,
        dy: 3.0,
    });
    for _ in 0..10 {
        let outcome = game.step(NOTHING);
        if game.field.respawn > 0 || game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the bullet missed");
}

#[test]
fn any_start_key_or_tap_begins_a_game_with_the_start_sound() {
    for start in [Key::Start, Key::Fire, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"], "{start:?}");
        assert_eq!(game.banner.as_ref().unwrap().0, "STAGE 1");
    }
    let mut game = Game::new(true, 1, 0);
    let layout = portrait();
    press(&mut game, &layout, FINGER, center(layout.pad.unwrap()));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not steer or fire.
    assert_eq!(game.held(NOTHING), NOTHING);
}

#[test]
fn held_keys_move_and_fire() {
    let mut game = playing();
    let x = game.field.ship_x;
    game.step(Held {
        right: true,
        fire: true,
        ..NOTHING
    });
    assert!(game.field.ship_x > x);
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
    for _ in 0..40 {
        game.step(NOTHING);
    }
    let shots = game.take_sounds().iter().filter(|&&s| s == "shot").count();
    assert_eq!(shots, 1, "one press, one shot");
}

#[test]
fn a_finger_low_down_steers_the_ship_and_fires() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let field = layout.field_rect();
        let low = (field.x + 60, field.y + field.h - 20);
        assert!(contains(layout.steer, low));
        press(&mut game, &layout, FINGER, low);
        let held = game.held(NOTHING);
        assert_eq!(held.target, Some(60.0));
        assert!(held.fire);
        for _ in 0..60 {
            game.step(NOTHING);
        }
        assert_eq!(game.field.ship_x, 60.0);
        assert!(game.take_sounds().contains(&"shot"));
        // Dragging moves the target; lifting stops both.
        let right = (field.x + 250, low.1);
        game.handle(
            Event::Drag {
                id: FINGER,
                pos: right,
            },
            &layout,
        );
        assert_eq!(game.held(NOTHING).target, Some(250.0));
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn upright_the_pad_under_the_field_steers() {
    let layout = portrait();
    let mut game = playing();
    let pad = layout.pad.unwrap();
    assert!(pad.y > layout.field_rect().y + layout.field_rect().h);
    press(&mut game, &layout, FINGER, (pad.x + 100, pad.y + 40));
    assert_eq!(
        game.held(NOTHING).target,
        Some((pad.x + 100 - layout.field.0) as f32)
    );
}

#[test]
fn a_touch_high_on_the_field_does_nothing() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let field = layout.field_rect();
        let high = (field.x + 100, field.y + 40);
        assert!(!contains(layout.steer, high));
        press(&mut game, &layout, FINGER, high);
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn the_newest_finger_steers() {
    let layout = portrait();
    let mut game = playing();
    let pad = layout.pad.unwrap();
    press(&mut game, &layout, FINGER, (pad.x + 20, pad.y + 40));
    press(
        &mut game,
        &layout,
        PointerId::Touch(2),
        (pad.x + 300, pad.y + 40),
    );
    assert_eq!(game.held(NOTHING).target, Some(300.0));
    game.handle(
        Event::Release {
            id: PointerId::Touch(2),
        },
        &layout,
    );
    assert_eq!(game.held(NOTHING).target, Some(20.0));
}

#[test]
fn pause_by_key_or_button_freezes_the_field_with_sounds() {
    let layout = portrait();
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let clock = game.field.clock;
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.clock, clock);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    game.step(NOTHING);
    assert_ne!(game.field.clock, clock);
    // Fire (or a tap) also goes on.
    key(&mut game, Key::Pause);
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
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
    hit_ship(&mut game);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.banner.as_ref().unwrap().0, "SHIP HIT");
    assert!(game.take_sounds().contains(&"boom"));
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(hit_ship(&mut game), Outcome::Save);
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
    assert_eq!(hit_ship(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn stages_and_bonus_stages_are_announced() {
    let mut game = playing();
    game.field.enemies.clear();
    game.step(NOTHING);
    assert_eq!(game.banner.as_ref().unwrap().0, "STAGE CLEAR");
    for _ in 0..200 {
        game.step(NOTHING);
    }
    assert_eq!(game.banner.as_ref().unwrap().0, "STAGE 2");
    assert!(game.take_sounds().contains(&"stage"));
    game.field.stage = 2;
    game.field.enemies.clear();
    for _ in 0..200 {
        game.step(NOTHING);
    }
    assert_eq!(game.banner.as_ref().unwrap().0, "BONUS STAGE");
    game.field.enemies.clear();
    game.step(NOTHING);
    assert_eq!(game.banner.as_ref().unwrap().0, "HITS 0");
    assert!(game.take_sounds().contains(&"bonus"));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 70;
    hit_ship(&mut game);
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
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
        rects.extend(layout.pad);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert!(inside(layout.steer, layout.size));
        for button in &layout.buttons {
            assert!(!overlaps(button.rect, layout.steer), "{button:?} steers");
        }
        let sound = layout.buttons.iter().find(|b| b.action == SOUND).unwrap();
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
        // The steering area covers the ship's line across the field.
        let field = layout.field_rect();
        let (_, ship) = layout.to_canvas((0.0, SHIP_Y));
        assert!(contains(layout.steer, (field.x, ship)));
        assert!(contains(layout.steer, (field.x + field.w - 1, ship)));
        assert!(layout.steer.y > field.y + field.h / 3, "steer low down");
    }
    // Upright, the pad sits under the field and is big enough for a thumb.
    let layout = portrait();
    let pad = layout.pad.unwrap();
    assert!(pad.y > layout.frame().y + layout.frame().h);
    assert!(pad.h >= 100 && pad.w >= 300);
    let (x, y) = (pad.x, pad.y);
    assert!(
        contains(layout.steer, (x, y)) && contains(layout.steer, (x + pad.w - 1, y + pad.h - 1))
    );
}

#[test]
fn sprites_match_their_hit_boxes_and_beat_their_wings() {
    // One field pixel per letter.
    let size = |rows: &[&str]| {
        let (w, h) = Sprite::new(rows).size();
        (w as f32, h as f32)
    };
    for kind in [Kind::Moth, Kind::Wasp, Kind::Beetle] {
        let (frames, _) = enemy_art(kind);
        for rows in frames {
            assert_eq!(size(rows), (SIZE, SIZE));
        }
        assert_ne!(frames[0], frames[1], "two frames");
    }
    assert_eq!(size(&SHIP), (SIZE, SIZE));
    // A bullet is as tall as its hit box and drawn a little wider, round.
    for rows in &BULLET {
        let (w, h) = size(rows);
        assert_eq!(h, BULLET_H);
        assert!(w >= BULLET_W);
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
        // Enemies coming in (some above the top), shots, bullets, bursts.
        for _ in 0..240 {
            game.step(NOTHING);
        }
        game.field.shots.push(Shot { x: 100.0, y: 200.0 });
        game.field.bullets.push(Bullet {
            x: 200.0,
            y: 250.0,
            dx: 0.0,
            dy: 3.0,
        });
        game.field.enemies[0].hits = 1;
        game.field.enemies[1].pos = (40.0, -4.0);
        game.field.pops.push(Pop {
            x: 2.0,
            y: 28.0,
            steps: 5,
            points: Some(400),
        });
        game.field.pops.push(Pop {
            x: 160.0,
            y: 100.0,
            steps: 5,
            points: None,
        });
        let steer = (layout.steer.x + 10, layout.steer.y + layout.steer.h - 10);
        press(&mut game, &layout, FINGER, steer);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas((game.field.ship_x, SHIP_Y - 7.0));
        let nose = canvas.get(x, y).unwrap();
        assert!(palette::SHIP.contains(&nose), "ship nose");
        let (x, y) = layout.to_canvas((100.0, 200.0));
        assert_eq!(canvas.get(x, y), Some(WHITE), "shot");
        // Nothing spills over the frame above the field.
        let frame = layout.frame();
        let above = canvas.get(frame.x + 44, frame.y - 1).unwrap();
        assert!(!palette::MOTH.contains(&above));
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        hit_ship(&mut game);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.next_extra = u32::MAX; // or the score would bring a ship
        hit_ship(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
        // A bonus stage in flight draws too.
        let mut game = playing();
        game.field.stage = 2;
        game.field.enemies.clear();
        for _ in 0..400 {
            game.step(NOTHING);
        }
        assert!(game.field.bonus());
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Shot,
        Sound::EnemyHit,
        Sound::CommanderHit,
        Sound::ShipHit,
        Sound::Dive,
        Sound::Stage,
        Sound::Bonus,
        Sound::ExtraLife,
    ];
    let played = table.map(sound_name);
    let ui = ["start", "over", "pause", "resume", "chime"];
    for name in played.iter().chain(&ui) {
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
    // The shot plays most often: keep it short.
    let shot = &sounds[names.iter().position(|&n| n == "shot").unwrap()].1;
    assert!(shot.len() as f32 / (sfx::SAMPLE_RATE as f32) < 0.1);
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it steers nothing.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.steering.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["chime"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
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

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("dive") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 12_345);
        for _ in 0..30 {
            game.step(NOTHING);
        }
        shot(&game, "ready");
        key(&mut game, Key::Start);
        for _ in 0..20 {
            game.step(NOTHING);
        }
        shot(&game, "banner");
        // The stage comes in; then fire and weave under it.
        for i in 0..700 {
            let held = Held {
                left: i % 160 < 60,
                right: i % 160 >= 90,
                fire: i > 380,
                target: None,
            };
            game.step(held);
            if game.field.respawn > 0 || game.phase != Phase::Playing {
                break;
            }
        }
        game.field.bullets.push(Bullet {
            x: game.field.ship_x + 30.0,
            y: 300.0,
            dx: 0.5,
            dy: 3.0,
        });
        game.field.pops.push(Pop {
            x: 150.0,
            y: 160.0,
            steps: 10,
            points: None,
        });
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.respawn = 0;
        hit_ship(&mut game);
        for _ in 0..4 {
            game.step(NOTHING);
        }
        shot(&game, "hit");
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.next_extra = u32::MAX;
        hit_ship(&mut game);
        shot(&game, "over");
        // A bonus stage in flight.
        let mut game = playing();
        game.field.stage = 2;
        game.field.enemies.clear();
        for _ in 0..400 {
            game.step(NOTHING);
        }
        shot(&game, "bonus");
    }
}

/// Every screen the screenshots show, for the colour checks.
fn every_screen(layout: &Layout) -> Vec<Canvas> {
    let mut canvases = Vec::new();
    let mut shoot = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, layout);
        canvases.push(canvas);
    };
    let mut game = Game::new(false, 1, 12_345);
    shoot(&game);
    key(&mut game, Key::Start);
    for i in 0..500 {
        let held = Held {
            left: i % 160 < 60,
            fire: i > 300,
            ..NOTHING
        };
        game.step(held);
        if i == 20 {
            shoot(&game);
        }
    }
    game.field.respawn = 0;
    game.field.enemies[0].hits = 1;
    game.field.bullets.push(Bullet {
        x: 100.0,
        y: 300.0,
        dx: 0.5,
        dy: 3.0,
    });
    for points in [None, Some(400)] {
        game.field.pops.push(Pop {
            x: 150.0,
            y: 160.0,
            steps: 10,
            points,
        });
    }
    game.sound_on = false;
    shoot(&game);
    key(&mut game, Key::Pause);
    shoot(&game);
    key(&mut game, Key::Pause);
    hit_ship(&mut game);
    game.step(NOTHING);
    shoot(&game);
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.next_extra = u32::MAX;
    hit_ship(&mut game);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    shoot(&game);
    canvases
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
            assert_eq!(Sprite::new(frame).size(), size, "{name}: frames differ");
        }
    }
    let palettes = [
        palette::SHIP,
        palette::FLAME,
        palette::MOTH,
        palette::WASP,
        palette::BEETLE,
        palette::HURT,
        palette::BULLET,
        palette::SHOT,
        palette::ION.hot,
        palette::ION.cool,
        palette::PLATE_STAGE,
        palette::PLATE_BONUS,
        palette::PLATE_HIT,
        palette::PLATE_LIFE,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
    ];
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    // Each kind of enemy has its own colours, and a hit commander too.
    let kinds = [Kind::Moth, Kind::Wasp, Kind::Beetle];
    for (i, a) in kinds.iter().enumerate() {
        for b in &kinds[i + 1..] {
            assert_ne!(enemy_art(*a).1, enemy_art(*b).1);
        }
        assert_ne!(enemy_art(*a).1, palette::HURT);
    }
}

#[test]
fn every_screen_uses_only_master_colours() {
    for layout in [landscape(), portrait()] {
        for canvas in every_screen(&layout) {
            for y in 0..layout.size.1 {
                for x in 0..layout.size.0 {
                    let color = canvas.get(x, y).unwrap();
                    assert!(is_master(color), "{color:?} at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.field.enemies.clear();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // A full stage in flight, enemies half off the edges, bullets
        // and blasts at the corners.
        let mut full_game = playing();
        for _ in 0..240 {
            full_game.step(NOTHING);
        }
        game.field.enemies = full_game.field.enemies.clone();
        game.field.enemies[0].pos = (2.0, -4.0);
        game.field.enemies[1].pos = (FIELD_W - 2.0, FIELD_H - 2.0);
        game.field.bullets.push(Bullet {
            x: 0.5,
            y: FIELD_H - 2.0,
            dx: 0.0,
            dy: 3.0,
        });
        for (x, y) in [(1.0, 1.0), (FIELD_W - 1.0, SHIP_Y)] {
            game.field.pops.push(Pop {
                x,
                y,
                steps: 9,
                points: None,
            });
        }
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let area = layout.field_rect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if !sandbox_ui::widgets::contains(area, (x, y)) {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_text_has_its_letters_in_the_font() {
    let mut texts = vec![
        "THEY FORM UP. THEN THEY DIVE.",
        "TAP OR PRESS SPACE",
        "150 - 400 DIVING",
        "BEETLES TAKE TWO HITS",
        "SOUND OFF",
        "SHIP HIT",
        "STAGE CLEAR",
        "PERFECT! +5000",
        "BONUS STAGE",
        "EXTRA SHIP",
        "GAME OVER",
        "NEW BEST!",
        "TAP TO PLAY",
        "TAP TO GO ON",
        "PAUSED",
        "DRAG HERE TO STEER",
        "THE SHIP FIRES WHILE",
    ];
    for layout in [landscape(), portrait()] {
        texts.extend(layout.help);
        texts.extend(layout.stat_boxes.iter().map(|(name, _)| *name));
        texts.extend(layout.buttons.iter().map(|b| b.label));
    }
    for text in texts {
        assert!(sandbox_ui::pixel::text::drawable(text), "{text:?}");
    }
}
