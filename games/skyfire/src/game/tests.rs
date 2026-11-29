//! Screen and input tests for Skyfire.

use super::*;
use skyfire_core::{
    BOSS_H, BOSS_W, Bullet, Drop, Leg, MAX_LEVEL, Pop, RESPAWN_STEPS, SHIP_H, SHIP_SPEED, SHIP_W,
    START_BOMBS, START_LIVES, Wave,
};

const FINGER: PointerId = PointerId::Touch(1);
const NOTHING: Held = Held {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
    target: None,
};

fn game() -> Game {
    Game::new(false, 1, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play with nothing on the field yet (the script is held back).
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.field.leg = Leg::Boss;
    game.take_sounds();
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn drag_to(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// Put a still bullet on the ship and step once.
fn shoot_ship(game: &mut Game) -> Outcome {
    let ship = game.field.ship;
    game.field.bullets.push(Bullet {
        x: ship.x,
        y: ship.y,
        vx: 0.0,
        vy: 0.0,
    });
    game.step(NOTHING)
}

#[test]
fn any_start_key_or_tap_begins_a_game_with_the_start_sound() {
    for start in [Key::Start, Key::Fire, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("STAGE 1"));
    }
    let mut game = Game::new(true, 1, 0);
    let layout = portrait();
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not fly or fire.
    assert_eq!(game.held(NOTHING), NOTHING);
    // Bombs and moves do not start a game.
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Bomb);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn held_keys_move_and_fire() {
    let mut game = playing();
    let x = game.field.ship.x;
    game.step(Held {
        left: true,
        fire: true,
        ..NOTHING
    });
    assert_eq!(game.field.ship.x, x - SHIP_SPEED);
    assert_eq!(game.field.shots.len(), 1);
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn a_drag_flies_the_ship_by_the_fingers_motion_and_fires() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let start = game.field.ship.pos();
        // Down well below the ship, so the finger does not cover it.
        let finger = layout.to_canvas((start.0, start.1 + 30.0));
        press(&mut game, &layout, FINGER, finger);
        let held = game.held(NOTHING);
        assert!(held.fire, "fires while touching");
        assert_eq!(held.target, Some(start), "a press alone does not move it");
        drag_to(&mut game, &layout, FINGER, (finger.0 + 30, finger.1 - 20));
        for _ in 0..30 {
            game.step(NOTHING);
        }
        assert_eq!(game.field.ship.pos(), (start.0 + 30.0, start.1 - 20.0));
        assert!(!game.field.shots.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn a_finger_past_the_edge_turns_the_ship_back_at_once() {
    let layout = portrait();
    let mut game = playing();
    let finger = layout.to_canvas((120.0, 300.0));
    press(&mut game, &layout, FINGER, finger);
    // Far past the left wall, then back right by 20.
    drag_to(&mut game, &layout, FINGER, (finger.0 - 300, finger.1));
    drag_to(&mut game, &layout, FINGER, (finger.0 - 280, finger.1));
    for _ in 0..60 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.ship.x, SHIP_LEFT + 20.0);
}

#[test]
fn the_next_ship_is_flown_from_where_it_comes_in() {
    let layout = portrait();
    let mut game = playing();
    game.field.bombs = 0;
    let finger = layout.to_canvas((60.0, 300.0));
    press(&mut game, &layout, FINGER, finger);
    drag_to(&mut game, &layout, FINGER, (finger.0 - 40, finger.1));
    for _ in 0..30 {
        game.step(NOTHING);
    }
    shoot_ship(&mut game);
    for _ in 0..RESPAWN_STEPS + 5 {
        game.step(NOTHING);
    }
    assert_eq!(
        game.field.ship.pos(),
        SHIP_START,
        "not pulled to the finger"
    );
}

#[test]
fn the_bomb_key_and_button_drop_bombs() {
    let layout = portrait();
    let mut game = playing();
    game.field.bullets.push(Bullet {
        x: 20.0,
        y: 20.0,
        vx: 0.0,
        vy: 0.0,
    });
    key(&mut game, Key::Bomb);
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 1);
    assert!(game.field.bullets.is_empty());
    assert!(game.take_sounds().contains(&"bomb"));
    press(&mut game, &layout, FINGER, button(&layout, "bomb"));
    assert_eq!(game.held(NOTHING), NOTHING, "the button does not fly");
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 2);
    // Not while paused.
    key(&mut game, Key::Pause);
    key(&mut game, Key::Bomb);
    key(&mut game, Key::Pause);
    game.step(NOTHING);
    assert_eq!(game.field.bombs, START_BOMBS - 2);
}

#[test]
fn pause_by_key_or_button_freezes_the_field_with_sounds() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let scroll = game.field.scroll;
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.scroll, scroll);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    game.step(NOTHING);
    assert!(game.field.scroll > scroll);
    // A tap on the field goes on from a pause too.
    key(&mut game, Key::Pause);
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert!(game.take_sounds().contains(&"pause"));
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
fn a_lost_ship_shows_a_banner_and_the_last_one_ends_the_game() {
    let mut game = playing();
    game.field.ship.level = MAX_LEVEL;
    shoot_ship(&mut game);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.field.ship.level, MAX_LEVEL - 1);
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some("SHIP DOWN")
    );
    assert!(game.take_sounds().contains(&"playerhit"));
    for _ in 0..RESPAWN_STEPS + skyfire_core::INVULNERABLE_STEPS {
        game.step(NOTHING);
    }
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(shoot_ship(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"over") && !sounds.contains(&"playerhit"),
        "{sounds:?}"
    );
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 499;
    assert_eq!(shoot_ship(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    shoot_ship(&mut game);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.field.score, game.field.lives), (0, START_LIVES));
    assert_eq!(game.field.stage, 1);
}

#[test]
fn the_boss_is_announced_and_its_fall_clears_the_stage() {
    let mut game = playing();
    game.field.leg = Leg::Waves;
    game.field.clock = skyfire_core::STAGE_STEPS;
    game.field.next_cue = usize::MAX;
    game.step(NOTHING);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("WARNING"));
    assert!(game.take_sounds().contains(&"warning"));
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = 1;
    game.field.ship.x = boss.x;
    game.field.ship.invulnerable = 1000;
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        if game.field.boss.is_none() {
            break;
        }
    }
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some("STAGE CLEAR")
    );
    assert!(game.take_sounds().contains(&"bossdown"));
    for _ in 0..skyfire_core::CLEAR_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.field.stage, 2);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("STAGE 2"));
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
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
        assert_eq!(actions, ["pause", "bomb"]);
        // A bomb button big enough to find without looking.
        let bomb = layout.buttons[1].rect;
        assert!(bomb.w >= 120 && bomb.h >= 56, "{bomb:?}");
        // The help lines stay on the canvas, clear of the boxes.
        let (x, y) = layout.help_pos;
        for (i, line) in layout.help.iter().enumerate() {
            let (w, h) = pixelfont::text_size(line, 1);
            let rect = Rect::new(x, y + i as i32 * 14, w, h);
            assert!(inside(rect, layout.size), "{line}");
            assert!(rects.iter().all(|r| !overlaps(rect, *r)), "{line}");
        }
    }
    // Upright, BOMB sits under the field.
    let layout = portrait();
    let field = layout.field_rect();
    assert!(layout.buttons[1].rect.y > field.y + field.h);
}

#[test]
fn sprites_match_their_hit_boxes() {
    let size = |rows: &[&str]| {
        assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{rows:?}");
        (rows[0].len() as f32 * PX, rows.len() as f32 * PX)
    };
    assert_eq!(size(&SHIP), (SHIP_W, SHIP_H));
    assert_eq!(size(&DART), Kind::Dart.size());
    assert_eq!(size(&SWEEPER), Kind::Sweeper.size());
    assert_eq!(size(&GUNSHIP), Kind::Gunship.size());
    assert_eq!(size(&TURRET), Kind::Turret.size());
    let (w, h) = size(&BOSS_HALF);
    assert_eq!((2.0 * w, h), (BOSS_W, BOSS_H));
    assert_eq!(size(&BURST), (16.0, 16.0));
}

/// A field with a bit of everything on it.
fn busy(game: &mut Game) {
    let field = &mut game.field;
    for wave in [
        Wave::Vee { x: 120.0, arm: 2 },
        Wave::Gunship { x: 60.0 },
        Wave::Turrets(&[200.0]),
        Wave::Sweep {
            left: true,
            y: 60.0,
            count: 2,
        },
    ] {
        field.spawn(wave, Some(Item::Shield));
    }
    for _ in 0..40 {
        field.step(NOTHING);
    }
    for (i, item) in [Item::Spread, Item::Shield, Item::Bomb]
        .into_iter()
        .enumerate()
    {
        field.drops.push(Drop {
            item,
            x: 40.0 + 40.0 * i as f32,
            y: 160.0,
        });
    }
    field.pops.push(Pop {
        x: 30.0,
        y: 30.0,
        steps: 5,
        big: true,
    });
    field.ship.shield = true;
    field.ship.level = 2;
    field.start_boss();
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 1, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        busy(&mut game);
        key(&mut game, Key::Bomb);
        game.step(NOTHING);
        // After the bomb, which clears every bullet.
        game.field.bullets.push(Bullet {
            x: 100.0,
            y: 200.0,
            vx: 0.0,
            vy: 1.0,
        });
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas((100.0, 201.0));
        assert_eq!(canvas.get(x, y), Some(BULLET_COLOR), "a bullet");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        // Every stage's ground, the warning banner and the boss bar.
        for stage in 1..=4 {
            game.field.leg = Leg::Clear(1);
            game.step(NOTHING);
            assert_eq!(game.field.stage, stage + 1);
            for _ in 0..30 {
                game.step(NOTHING);
            }
            game.draw(&mut canvas, &layout);
        }
        game.show("WARNING".to_string());
        game.draw(&mut canvas, &layout);
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.ship.invulnerable = 0;
        game.field.ship.shield = false;
        game.field.bomb_steps = 0;
        shoot_ship(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn the_ship_draws_at_its_place_and_blinks_after_a_hit() {
    let layout = portrait();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let mut game = playing();
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(game.field.ship.pos());
    // The nose (an accent cell) and a wing (a body cell).
    assert_eq!(canvas.get(x, y - 7), Some(SHIP_ACCENT));
    assert_eq!(canvas.get(x - 7, y + 1), Some(SHIP_COLOR));
    game.field.ship.invulnerable = 100;
    let mut seen = Vec::new();
    for _ in 0..8 {
        game.step(NOTHING);
        game.draw(&mut canvas, &layout);
        seen.push(canvas.get(x - 7, y + 1) == Some(SHIP_COLOR));
    }
    assert!(seen.contains(&true) && seen.contains(&false), "{seen:?}");
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Enemies half in at every edge, a boss coming in at the top.
        game.field.spawn(Wave::Gunship { x: 4.0 }, None);
        game.field.spawn(Wave::Gunship { x: FIELD_W - 4.0 }, None);
        game.field.start_boss();
        game.field.pops.push(Pop {
            x: 2.0,
            y: FIELD_H - 2.0,
            steps: 5,
            big: true,
        });
        game.field.bullets.push(Bullet {
            x: 0.5,
            y: FIELD_H - 0.5,
            vx: 0.0,
            vy: 0.0,
        });
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let area = layout.field_rect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let on_field = contains(area, (x, y));
                if !on_field {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Shot,
        Sound::Hit,
        Sound::Explosion,
        Sound::PowerUp,
        Sound::ShieldHit,
        Sound::Bomb,
        Sound::BossWarning,
        Sound::BossDown,
        Sound::PlayerHit,
        Sound::ExtraLife,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["over", "start", "pause", "resume"]) {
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
    // The shot plays ten times a second: it is over before the next.
    let shot = &sounds[names.iter().position(|&n| n == "shot").unwrap()].1;
    let gap = skyfire_core::FIRE_COOLDOWN as f32 / 60.0;
    assert!(shot.len() as f32 / (sfx::SAMPLE_RATE as f32) < gap);
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_item_has_its_own_letter_and_colour() {
    let looks = [Item::Spread, Item::Shield, Item::Bomb].map(item_look);
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert!(a.0 != b.0 && a.1 != b.1);
        }
    }
}
