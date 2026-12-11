//! Screen and input tests for Swarm.

use super::*;
use crate::palette;
use sandbox_ui::Rgb;
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::pixel::palette::WHITE;
use sandbox_ui::widgets::SOUND_MIN;
use swarm_core::{
    HEDGE_COLUMNS, HEDGE_ROWS, MARGIN, Missile, QUEEN_W, Queen, SPRAYER_W, START_LIVES,
};

mod kit;

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
/// The play controls, held by thumbs.
const CONTROLS: [&str; 3] = ["left", "right", "fire"];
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

/// Drop a bomb on the sprayer and step until it lands.
fn bomb_sprayer(game: &mut Game) -> Outcome {
    game.field.bombs.push(Missile {
        x: game.field.sprayer().middle(),
        y: SPRAYER_Y - 4.0,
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
    assert_eq!(game.take_jingles(), [Jingle::Start]);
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
    let x = game.field.sprayer_x;
    game.step(Held {
        right: true,
        fire: true,
        ..NOTHING
    });
    assert!(game.field.sprayer_x > x);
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
        let x = game.field.sprayer_x;
        for _ in 0..5 {
            game.step(NOTHING);
        }
        assert!(game.field.sprayer_x < x);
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
    bomb_sprayer(&mut game);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("STUNG!"));
    assert!(game.take_sounds().contains(&"boom"));
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(bomb_sprayer(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(!sounds.contains(&"boom"), "{sounds:?}");
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.score = 499;
    assert_eq!(bomb_sprayer(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_landing_ends_the_game() {
    let mut game = playing();
    game.field.origin.1 = SPRAYER_Y;
    assert_eq!(game.step(NOTHING), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
}

#[test]
fn a_cleared_wave_announces_the_next() {
    let mut game = playing();
    for c in &mut game.field.creatures {
        c.alive = c.column == 4 && c.row == 4;
    }
    game.field.hedges.clear();
    let target = game.field.creature_rect(&game.field.creatures[4 * 9 + 4]);
    game.field.sprayer_x = target.middle() - SPRAYER_W / 2.0;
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
    bomb_sprayer(&mut game);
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
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 1, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Shots, bombs, a queen, bursts and a crumbled hedge.
        game.field.hold = 0;
        game.field.shots.push(Missile { x: 100.0, y: 200.0 });
        game.field.bombs.push(Missile { x: 200.0, y: 250.0 });
        game.field.queen = Some(Queen {
            x: MARGIN,
            dir: 1.0,
            points: 300,
            age: 0,
        });
        game.field.hedges[1].cells[100..140].fill(false);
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
        let (x, y) = layout.to_canvas((game.field.sprayer_x, SPRAYER_Y));
        let tank = canvas.get(x + 5, y + 2);
        assert_eq!(tank, Some(palette::SPRAYER[2]), "the tank's lit top");
        let (x, y) = layout.to_canvas((100.0, 200.0));
        assert_eq!(canvas.get(x, y - 1), Some(WHITE), "the jet's head");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        bomb_sprayer(&mut game);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.extra_given = true; // or the score would bring a sprayer
        bomb_sprayer(&mut game);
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
        Sound::Shot,
        Sound::Hit,
        Sound::SprayerHit,
        Sound::Queen,
        Sound::QueenHit,
        Sound::ExtraLife,
        Sound::Wave,
    ];
    let played: Vec<&str> = table.into_iter().filter_map(sound_name).collect();
    for name in played.iter().chain(&["chime"]) {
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
    // The march is the music's: no effect on its beat.
    assert_eq!(sound_name(Sound::March(0)), None);
    // The queen's warble fits in the steps between its repeats.
    let queen = &sounds[names.iter().position(|&n| n == "queen").unwrap()].1;
    let every = swarm_core::QUEEN_SOUND_EVERY as f32 / 60.0;
    assert!(queen.len() as f32 / sfx::SAMPLE_RATE as f32 <= every);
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

#[test]
fn hedges_are_leaves_that_show_twigs_where_chewed() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let hedge = &game.field.hedges[0];
    let cell = |game: &Game, column, row| {
        let hedge = &game.field.hedges[0];
        layout.rect(hedge.cell_rect(column, row))
    };
    // A whole hedge shows every shade of leaf and no twig.
    let colors: Vec<Rgb> = (0..HEDGE_ROWS)
        .flat_map(|row| (0..HEDGE_COLUMNS).map(move |column| (column, row)))
        .filter(|&(column, row)| hedge.solid(column, row))
        .flat_map(|(column, row)| {
            let r = cell(&game, column, row);
            [canvas.get(r.x, r.y), canvas.get(r.x + 1, r.y + 1)]
        })
        .flatten()
        .collect();
    for part in palette::LEAVES {
        assert!(colors.contains(&part), "{part:?}");
    }
    assert!(
        !colors.contains(&palette::TWIGS[1]),
        "twigs on a whole hedge"
    );
    // A chewed cell shows the sky, not leaves ...
    game.field.hedges[0].cells[5 * HEDGE_COLUMNS + 10] = false;
    game.draw(&mut canvas, &layout);
    let r = cell(&game, 10, 5);
    assert!(!palette::LEAVES.contains(&canvas.get(r.x, r.y).unwrap()));
    // ... and the cell under it bare twigs on its chewed top edge.
    let below = cell(&game, 10, 6);
    let edge = [0, 1].map(|dx| canvas.get(below.x + dx, below.y).unwrap());
    assert!(edge.iter().all(|c| palette::TWIGS.contains(c)), "{edge:?}");
    // The hedge's own top edge (nothing grew above it) is sunlit leaf.
    let top = cell(&game, 10, 0);
    assert_eq!(canvas.get(top.x, top.y), Some(palette::LEAVES[2]));
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // A queen coming in, bombs, shots and bursts at the edges.
        game.field.queen = Some(Queen {
            x: -QUEEN_W + 3.0,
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
        "SAVE THE GARDEN",
        "WASP",
        "BEETLE",
        "MITE",
        "QUEEN MOTH",
        "SOUND OFF",
        "EXTRA LIFE",
        "STUNG!",
        "WAVE 99",
        "PAUSED",
        "R MOTION: LESS",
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
