//! Screen and input tests for Swarm.

use super::*;
use crate::palette;
use crate::sprites::{BOMB, CANNON, FLYER};
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::SOUND_MIN;
use swarm_core::{
    BOMB_H, BOMB_W, CANNON_W, CREATURE_H, CREATURE_W, FLYER_H, FLYER_W, Flyer, MARGIN, Missile,
    START_LIVES,
};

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
        for action in ["left", "right", "fire", "pause", SOUND] {
            assert!(actions.contains(&action), "no {action} button");
        }
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        // Thumb buttons big enough to find without looking.
        let thumbs = || {
            layout
                .buttons
                .iter()
                .filter(|b| !["pause", SOUND].contains(&b.action))
        };
        for button in thumbs() {
            assert!(button.rect.w >= 64 && button.rect.h >= 100, "{button:?}");
        }
    }
    // Upright, the thumb buttons sit under the field.
    let layout = portrait();
    let field = layout.field_rect();
    for button in (layout.buttons.iter()).filter(|b| !["pause", SOUND].contains(&b.action)) {
        assert!(button.rect.y > field.y + field.h);
    }
}

#[test]
fn sprites_match_their_hit_boxes() {
    // One field pixel per letter.
    let size = |rows: &[&str]| {
        assert!(rows.iter().all(|r| r.len() == rows[0].len()));
        (rows[0].len() as f32, rows.len() as f32)
    };
    for kind in [Kind::Moth, Kind::Beetle, Kind::Blob] {
        let (frames, _) = creature_art(kind);
        for rows in frames {
            assert_eq!(size(rows), (CREATURE_W, CREATURE_H));
        }
        assert_ne!(frames[0], frames[1], "two frames");
    }
    assert_eq!(size(&CANNON), (CANNON_W, CANNON_H));
    for rows in &FLYER {
        assert_eq!(size(rows), (FLYER_W, FLYER_H));
    }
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
        assert_eq!(canvas.get(x + 9, y), Some(palette::CANNON[2]), "cannon top");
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
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it neither fires nor holds a control, by finger or click.
        let mut game = playing();
        game.take_sounds();
        press(
            &mut game,
            &layout,
            PointerId::MouseLeft,
            button(&layout, SOUND),
        );
        assert!(!game.sound_on);
        assert!(game.presses.is_empty() && !game.fire_queued);
        game.handle(
            Event::Release {
                id: PointerId::MouseLeft,
            },
            &layout,
        );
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
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("swarm") else {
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
        // March, dodge and fire for a while.
        for i in 0..400 {
            let held = Held {
                left: i % 120 < 50,
                right: i % 120 >= 70,
                fire: true,
            };
            game.step(held);
        }
        game.field.flyer = Some(Flyer {
            x: 60.0,
            dir: 1.0,
            points: 150,
            age: 0,
        });
        game.field.bombs.push(Missile { x: 150.0, y: 200.0 });
        game.field.bombs.push(Missile { x: 230.0, y: 260.0 });
        game.field.shots.push(Missile { x: 120.0, y: 180.0 });
        game.field.pops.push(swarm_core::Pop {
            x: 180.0,
            y: 150.0,
            steps: 10,
            points: None,
        });
        shot(&game, "playing");
        let mut muted = playing();
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.respawn = 0;
        game.field.bombs.clear();
        bomb_cannon(&mut game);
        for _ in 0..6 {
            game.step(NOTHING);
        }
        shot(&game, "hit");
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.extra_given = true;
        bomb_cannon(&mut game);
        shot(&game, "over");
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
    shoot(&game);
    for i in 0..300 {
        let held = Held {
            left: i % 120 < 50,
            right: i % 120 >= 70,
            fire: true,
        };
        game.step(held);
    }
    game.field.flyer = Some(Flyer {
        x: 60.0,
        dir: 1.0,
        points: 150,
        age: 0,
    });
    game.field.bombs.push(Missile { x: 150.0, y: 200.0 });
    game.field.pops.push(swarm_core::Pop {
        x: 180.0,
        y: 150.0,
        steps: 10,
        points: None,
    });
    game.field.pops.push(swarm_core::Pop {
        x: 60.0,
        y: 28.0,
        steps: 10,
        points: Some(150),
    });
    game.sound_on = false;
    shoot(&game);
    key(&mut game, Key::Pause);
    shoot(&game);
    key(&mut game, Key::Pause);
    game.field.respawn = 0;
    game.field.bombs.clear();
    bomb_cannon(&mut game);
    shoot(&game);
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.extra_given = true;
    bomb_cannon(&mut game);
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
        palette::CANNON,
        palette::MOTH,
        palette::BEETLE,
        palette::BLOB,
        palette::FLYER,
        palette::BOMB,
        palette::SHOT,
        palette::BRICK,
        palette::GRASS,
        palette::SOIL,
        palette::SPLAT.hot,
        palette::SPLAT.cool,
        palette::PLATE_WAVE,
        palette::PLATE_LIFE,
        palette::PLATE_HIT,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
    ];
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    for color in palette::HILLS.into_iter().chain(palette::SPLAT.sparks) {
        assert!(is_master(color), "{color:?} is not in the palette");
    }
    // Each kind of creature has its own colours.
    let kinds = [Kind::Moth, Kind::Beetle, Kind::Blob];
    for (i, a) in kinds.iter().enumerate() {
        for b in &kinds[i + 1..] {
            assert_ne!(creature_art(*a).1, creature_art(*b).1);
        }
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
fn shelters_are_bricks_that_crumble() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let shelter = &game.field.shelters[0];
    let cell = |game: &Game, column, row| {
        let shelter = &game.field.shelters[0];
        layout.rect(shelter.cell_rect(column, row))
    };
    // A whole shelter shows bricks and mortar.
    let colors: Vec<Rgb> = (0..SHELTER_ROWS)
        .flat_map(|row| (0..SHELTER_COLUMNS).map(move |column| (column, row)))
        .filter(|&(column, row)| shelter.solid(column, row))
        .flat_map(|(column, row)| {
            let r = cell(&game, column, row);
            [canvas.get(r.x, r.y), canvas.get(r.x + 1, r.y + 1)]
        })
        .flatten()
        .collect();
    for part in palette::BRICK {
        assert!(colors.contains(&part), "{part:?}");
    }
    // A knocked out cell shows the sky, not brick.
    game.field.shelters[0].cells[5 * SHELTER_COLUMNS + 10] = false;
    game.draw(&mut canvas, &layout);
    let r = cell(&game, 10, 5);
    assert!(!palette::BRICK.contains(&canvas.get(r.x, r.y).unwrap()));
    // The cell under it now has a lit top edge.
    let below = cell(&game, 10, 6);
    assert_eq!(canvas.get(below.x, below.y), Some(palette::BRICK[2]));
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // A flyer coming in, bombs, shots and bursts at the edges.
        game.field.flyer = Some(Flyer {
            x: -FLYER_W + 3.0,
            dir: 1.0,
            points: 300,
            age: 0,
        });
        game.field.bombs.push(Missile {
            x: FIELD_W - 2.0,
            y: FIELD_H - 3.0,
        });
        game.field.shots.push(Missile { x: 0.0, y: -5.0 });
        for (x, y) in [(1.0, 1.0), (FIELD_W - 1.0, FIELD_H - 1.0)] {
            game.field.pops.push(swarm_core::Pop {
                x,
                y,
                steps: 8,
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
        "HOLD THE LINE",
        "TAP OR PRESS SPACE",
        "30 POINTS",
        "? BONUS",
        "SOUND OFF",
        "EXTRA LIFE",
        "CANNON HIT",
        "WAVE 99",
        "GAME OVER",
        "NEW BEST!",
        "TAP TO PLAY",
        "TAP TO GO ON",
        "PAUSED",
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
