//! Screen and input tests for rocks.

use super::*;
use crate::palette;
use rocks_core::{RESPAWN_STEPS, SHIP_NOSE, Shot, Spark, WAVE_DELAY};
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
const NOTHING: Held = Held {
    left: false,
    right: false,
    thrust: false,
    fire: false,
};
const CONTROLS: [&str; 4] = ["left", "right", "thrust", "fire"];

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play with no rocks near the ship.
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

fn middle() -> Vec2 {
    Vec2::new(FIELD_W / 2.0, FIELD_H / 2.0)
}

/// A still rock of `size` at `pos`.
fn rock_at(pos: Vec2, size: Size) -> Rock {
    Rock {
        pos,
        vel: Vec2::default(),
        size,
        angle: 0.3,
        spin: 0.0,
        seed: 9,
    }
}

/// Lose the last ship to a small rock and step until the game is over.
/// The rock breaks too, so the final score is `score` plus its 100.
fn lose_last_ship(game: &mut Game, score: u32) -> Outcome {
    game.field.lives = 1;
    game.field.score = score;
    let ship = game.field.ship.as_mut().unwrap();
    ship.shield = 0;
    ship.pos = middle();
    game.field.rocks = vec![
        rock_at(middle(), Size::Small),
        rock_at(Vec2::new(20.0, 20.0), Size::Large),
    ];
    for _ in 0..=RESPAWN_STEPS {
        let outcome = game.step(NOTHING);
        if game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the game never ended");
}

#[test]
fn enter_space_or_a_tap_begins_a_game() {
    let mut game = game();
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, FINGER, button(&layout, "fire"));
        assert_eq!(game.phase, Phase::Playing);
        // The tap that starts does not hold a control.
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn held_buttons_work_together_with_several_fingers() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "thrust"));
        press(&mut game, &layout, THUMB, button(&layout, "fire"));
        let held = game.held(NOTHING);
        assert!(held.thrust && held.fire && !held.left && !held.right);
        press(
            &mut game,
            &layout,
            PointerId::Touch(3),
            button(&layout, "left"),
        );
        assert!(game.held(NOTHING).left);
        game.handle(Event::Release { id: FINGER }, &layout);
        let held = game.held(NOTHING);
        assert!(!held.thrust && held.fire && held.left);
        // Keys add to the fingers.
        assert!(
            game.held(Held {
                right: true,
                ..NOTHING
            })
            .right
        );
    }
}

#[test]
fn a_thumb_sliding_between_buttons_works_the_new_one() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "left"));
        let right = button(&layout, "right");
        game.handle(
            Event::Move {
                id: FINGER,
                pos: right,
            },
            &layout,
        );
        let held = game.held(NOTHING);
        assert!(held.right && !held.left);
        // Off every button: it keeps turning right.
        let (w, h) = layout.size;
        game.handle(
            Event::Move {
                id: FINGER,
                pos: (w + 50, h + 50),
            },
            &layout,
        );
        assert!(game.held(NOTHING).right);
    }
}

#[test]
fn a_touch_or_click_on_the_field_fires() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let field = layout.field_rect();
        press(&mut game, &layout, PointerId::MouseLeft, center(field));
        assert!(game.held(NOTHING).fire);
        game.step(NOTHING);
        assert_eq!(game.field.shots.len(), 1);
    }
}

#[test]
fn held_controls_fly_the_ship() {
    let mut game = playing();
    let start = *game.field.ship.as_ref().unwrap();
    for _ in 0..20 {
        game.step(Held {
            right: true,
            thrust: true,
            ..NOTHING
        });
    }
    let ship = game.field.ship.unwrap();
    assert!(ship.angle > start.angle);
    assert!(ship.vel.length() > 0.5);
}

#[test]
fn pause_by_key_or_button_freezes_the_field() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    let rocks = game.field.rocks.clone();
    game.step(NOTHING);
    assert_eq!(game.field.rocks, rocks);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    game.step(NOTHING);
    assert_ne!(game.field.rocks, rocks);
}

#[test]
fn pausing_lets_go_of_every_button() {
    let layout = landscape();
    let mut game = playing();
    press(&mut game, &layout, FINGER, button(&layout, "thrust"));
    key(&mut game, Key::Pause);
    key(&mut game, Key::Pause);
    assert_eq!(game.held(NOTHING), NOTHING);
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
fn a_cleared_field_shows_the_next_wave() {
    let mut game = playing();
    game.field.rocks.clear();
    game.take_sounds();
    for _ in 0..WAVE_DELAY {
        game.step(NOTHING);
    }
    assert_eq!(game.field.wave, 2);
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("WAVE 2")
    );
    assert!(game.take_sounds().contains(&"wave"));
}

#[test]
fn an_extra_ship_shows_a_banner() {
    let mut game = playing();
    game.field.score = rocks_core::EXTRA_LIFE_POINTS - 1;
    game.field.rocks = vec![rock_at(Vec2::new(40.0, 40.0), Size::Small)];
    game.field.shots.push(Shot {
        pos: Vec2::new(30.0, 40.0),
        vel: Vec2::new(4.0, 0.0),
        life: 10,
    });
    game.step(NOTHING);
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("EXTRA SHIP")
    );
    assert!(game.take_sounds().contains(&"life"));
}

#[test]
fn a_new_best_is_saved_and_a_low_score_keeps_the_old_one() {
    let mut game = playing();
    assert_eq!(lose_last_ship(&mut game, 900), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (1000, true));

    let mut game = playing();
    assert_eq!(lose_last_ship(&mut game, 100), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
    // Equal (400 + 100) is not beaten.
    let mut game = playing();
    assert_eq!(lose_last_ship(&mut game, 400), Outcome::Continue);
    assert_eq!(game.best, 500);
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    lose_last_ship(&mut game, 70);
    let old_rocks = game.field.rocks.clone();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.score, 0);
    assert_eq!(game.field.lives, rocks_core::START_LIVES);
    assert_eq!(game.field.wave, 1);
    assert_ne!(game.field.rocks, old_rocks, "a fresh field");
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
        if !layout.help.is_empty() {
            let width = layout
                .help
                .iter()
                .map(|line| pixelfont::text_size(line, 1).0)
                .max()
                .unwrap();
            let (x, y) = layout.help_pos;
            rects.push(Rect::new(x, y, width, layout.help.len() as i32 * 12));
        }
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        assert!(actions.contains(&"pause"));
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        for action in CONTROLS {
            let button = layout.buttons.iter().find(|b| b.action == action);
            let rect = button.expect(action).rect;
            assert!(rect.w >= 60 && rect.h >= 60, "{action} is thumb sized");
        }
    }
}

#[test]
fn the_controls_sit_under_two_thumbs() {
    for layout in [landscape(), portrait()] {
        let x = |action| button(&layout, action).0;
        let half = layout.size.0 / 2;
        assert!(x("left") < half && x("right") < half, "turning on the left");
        assert!(
            x("thrust") > half && x("fire") > half,
            "the rest on the right"
        );
    }
    // Upright, every control is under the field.
    let layout = portrait();
    let bottom = layout.frame().y + layout.frame().h;
    for action in CONTROLS {
        let rect = layout
            .buttons
            .iter()
            .find(|b| b.action == action)
            .unwrap()
            .rect;
        assert!(rect.y >= bottom, "{action}");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Rocks across the edges and corners, shots, sparks, a thrusting
        // ship, a banner and every button held.
        game.field.rocks = vec![
            rock_at(Vec2::new(2.0, 100.0), Size::Large),
            rock_at(Vec2::new(FIELD_W - 3.0, FIELD_H - 2.0), Size::Medium),
            rock_at(Vec2::new(100.0, 1.0), Size::Small),
        ];
        game.field.shots.push(Shot {
            pos: Vec2::new(0.5, 0.5),
            vel: Vec2::new(1.0, 1.0),
            life: 5,
        });
        for life in [25, 15, 5] {
            game.field.sparks.push(Spark {
                pos: Vec2::new(FIELD_W - 0.5, 50.0),
                vel: Vec2::default(),
                life,
            });
        }
        let ship = game.field.ship.as_mut().unwrap();
        ship.shield = 0;
        ship.thrusting = true;
        ship.angle = 1.0;
        game.banner = Some(("WAVE 9".to_string(), game.steps + 10));
        for (i, action) in CONTROLS.iter().enumerate() {
            let id = PointerId::Touch(10 + i as u64);
            press(&mut game, &layout, id, button(&layout, action));
        }
        game.sound_on = false;
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        lose_last_ship(&mut game, 123_456);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn rocks_are_filled_sprites_that_wrap_inside_the_field() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = playing();
        game.field.ship = None;
        // Half over the left edge.
        let rock = rock_at(Vec2::new(4.0, 100.0), Size::Large);
        game.field.rocks = vec![rock];
        game.draw(&mut canvas, &layout);
        let field = layout.field_rect();
        let shades = palette::rock(Size::Large);
        let is_rock = |x, y| canvas.get(x, y).is_some_and(|c| shades.contains(&c));
        // Filled, not an outline: the middle is the rock's own colours.
        let (x, y) = layout.to_canvas(rock.pos);
        assert!(is_rock(x + 1, y + 1));
        // The part past the left edge shows on the right.
        assert!(is_rock(field.x + field.w - 4, y + 1));
        // Nothing spills onto the frame.
        for dy in -20..20 {
            assert!(!is_rock(field.x - 1, y + dy));
            assert!(!is_rock(field.x + field.w, y + dy));
        }
    }
}

#[test]
fn the_ship_is_drawn_pointing_its_way_and_blinks_while_shielded() {
    let layout = landscape();
    let mut game = playing();
    game.field.rocks.clear();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let is_ship = |canvas: &Canvas, (x, y): (i32, i32)| {
        canvas.get(x, y).is_some_and(|c| palette::SHIP.contains(&c))
    };
    for angle in [0.0, 1.0, 2.5, 4.0] {
        let ship = game.field.ship.as_mut().unwrap();
        ship.shield = 0;
        ship.angle = angle;
        let ship = *ship;
        game.draw(&mut canvas, &layout);
        let nose = layout.to_canvas(ship.pos + ship.heading() * (SHIP_NOSE - 3.0));
        let tail = layout.to_canvas(ship.pos - ship.heading() * (SHIP_NOSE - 3.0));
        assert!(is_ship(&canvas, nose), "{angle}");
        assert!(!is_ship(&canvas, tail), "a dart, not a disc: {angle}");
    }
    let ship = game.field.ship.unwrap();
    let nose = layout.to_canvas(ship.pos + ship.heading() * (SHIP_NOSE - 3.0));
    let visible: Vec<bool> = (0..24)
        .map(|shield| {
            game.field.ship.as_mut().unwrap().shield = shield;
            game.draw(&mut canvas, &layout);
            is_ship(&canvas, nose)
        })
        .collect();
    assert!(visible.contains(&true) && visible.contains(&false));
}

#[test]
fn copies_cover_the_edges_a_sprite_reaches() {
    assert_eq!(copies(Vec2::new(100.0, 100.0), 10.0).len(), 1);
    assert_eq!(copies(Vec2::new(5.0, 100.0), 10.0).len(), 2);
    let corner = copies(Vec2::new(5.0, FIELD_H - 5.0), 10.0);
    assert_eq!(corner.len(), 4);
    assert!(corner.contains(&Vec2::new(5.0 + FIELD_W, -5.0)));
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Fire,
        Sound::Break(Size::Large),
        Sound::Break(Size::Medium),
        Sound::Break(Size::Small),
        Sound::Thrust,
        Sound::Explode,
        Sound::ExtraLife,
        Sound::Wave,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "over"]) {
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
}

#[test]
fn firing_thrusting_and_losing_make_their_sounds() {
    let mut game = playing();
    game.field.rocks = vec![rock_at(Vec2::new(30.0, 30.0), Size::Large)];
    assert_eq!(game.take_sounds(), ["start"]);
    game.step(Held {
        fire: true,
        thrust: true,
        ..NOTHING
    });
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"fire") && sounds.contains(&"thrust"),
        "{sounds:?}"
    );
    lose_last_ship(&mut game, 0);
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"explode") && sounds.contains(&"over"),
        "{sounds:?}"
    );
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it neither fires nor holds a control.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.presses.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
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
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("rocks") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 7, 12_345);
        for _ in 0..30 {
            game.step(NOTHING);
        }
        shot(&game, "ready");
        key(&mut game, Key::Start);
        // Turn and fire until a rock breaks, then thrust a little.
        for _ in 0..600 {
            if game.field.score > 0 {
                break;
            }
            let fire = Held {
                left: true,
                fire: true,
                ..NOTHING
            };
            game.step(fire);
        }
        for _ in 0..5 {
            let thrust = Held {
                thrust: true,
                ..NOTHING
            };
            game.step(thrust);
        }
        if let Some(ship) = game.field.ship.as_mut() {
            ship.shield = 0;
        }
        shot(&game, "playing");
        let mut muted = playing();
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        game.banner = Some(("WAVE 2".to_string(), game.steps + BANNER_STEPS - 20));
        shot(&game, "banner");
        game.banner = None;
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.ship = Some(Ship::new());
        lose_last_ship(&mut game, 12_340);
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
    let mut game = Game::new(false, 7, 12_345);
    shoot(&game);
    key(&mut game, Key::Start);
    for _ in 0..200 {
        let held = Held {
            left: true,
            fire: true,
            thrust: true,
            ..NOTHING
        };
        game.step(held);
    }
    shoot(&game);
    game.banner = Some(("EXTRA SHIP".to_string(), game.steps + BANNER_STEPS - 20));
    game.sound_on = false;
    shoot(&game);
    key(&mut game, Key::Pause);
    shoot(&game);
    key(&mut game, Key::Pause);
    game.field.ship = Some(Ship::new());
    lose_last_ship(&mut game, 12_340);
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
    // Every palette is three colours of the master palette.
    let mut palettes = vec![
        palette::SHIP,
        palette::FLAME,
        palette::SHOT,
        palette::SHIELD,
        palette::PLANET,
        palette::DUST.hot,
        palette::DUST.cool,
        palette::PLATE_WAVE,
        palette::PLATE_LIFE,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
    ];
    palettes.extend(Size::ALL.map(palette::rock));
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    // Each size of rock has its own colours.
    assert_ne!(palette::rock(Size::Large), palette::rock(Size::Medium));
    assert_ne!(palette::rock(Size::Medium), palette::rock(Size::Small));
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
fn the_art_matches_the_hit_shapes() {
    // The ship sprite turns about the ship's place, its nose at the nose
    // of the rules.
    let ship = Sprite::new(&crate::sprites::SHIP);
    assert_eq!(ship.size(), (16, 20));
    let layout = landscape();
    let mut game = playing();
    game.field.rocks.clear();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let ship = game.field.ship.as_mut().unwrap();
    ship.shield = 0;
    let ship = *ship;
    game.draw(&mut canvas, &layout);
    let lit = |canvas: &Canvas, point: Vec2| {
        let (x, y) = layout.to_canvas(point);
        canvas.get(x, y).is_some_and(|c| palette::SHIP.contains(&c))
    };
    assert!(lit(&canvas, ship.pos));
    assert!(lit(&canvas, ship.pos + ship.heading() * (SHIP_NOSE - 0.5)));
    assert!(!lit(&canvas, ship.pos + ship.heading() * (SHIP_NOSE + 1.5)));
    // A rock fills its outline and nothing past it.
    for size in Size::ALL {
        let mut game = playing();
        game.field.ship = None;
        game.field.rocks.clear();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        let rock = rock_at(middle(), size);
        game.field.rocks = vec![rock];
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let reach = rock.radius() + CELL as f32 * 1.5;
        let (cx, cy) = layout.to_canvas(rock.pos);
        let mut filled = 0;
        for dy in -30..30 {
            for dx in -30..30 {
                let (x, y) = (cx + dx, cy + dy);
                let on = canvas.get(x, y) != empty.get(x, y);
                let from = Vec2::new(dx as f32 + 0.5, dy as f32 + 0.5);
                if on {
                    filled += 1;
                    assert!(from.length() <= reach, "{size:?} at {dx}, {dy}");
                }
            }
        }
        let area = std::f32::consts::PI * rock.radius() * rock.radius();
        assert!(filled as f32 > area * 0.4, "{size:?}: {filled}");
    }
}

#[test]
fn a_broken_rock_and_a_lost_ship_go_up_in_blasts() {
    let layout = landscape();
    let mut game = playing();
    // A small rock straight ahead of the ship.
    let ahead = middle() + Vec2::new(0.0, -40.0);
    let mut far = rock_at(Vec2::new(30.0, 30.0), Size::Large);
    far.seed = 10;
    game.field.rocks = vec![rock_at(ahead, Size::Small), far];
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..20 {
        if !game.booms.is_empty() {
            break;
        }
        game.step(fire);
    }
    game.step(NOTHING);
    assert_eq!(game.booms.len(), 1);
    assert_eq!(game.booms[0].kind, Some(Size::Small));
    assert_eq!(game.booms[0].pos, ahead);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(ahead);
    let dusty = (-8..8)
        .flat_map(|dy| (-8..8).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| {
            canvas
                .get(x + dx, y + dy)
                .is_some_and(|c| palette::DUST.hot.contains(&c))
        })
        .count();
    assert!(dusty > 10, "{dusty}");
    // Losing the ship: a fire blast where it was.
    let ship = game.field.ship.as_mut().unwrap();
    ship.shield = 0;
    let at = ship.pos;
    game.field.rocks.push(rock_at(at, Size::Small));
    game.step(NOTHING);
    assert!(game.field.ship.is_none());
    assert!(game.booms.iter().any(|b| b.kind.is_none() && b.pos == at));
    // Old blasts are cleared away.
    key(&mut game, Key::Start);
    for _ in 0..3 * BOOM_STEPS {
        game.step(NOTHING);
    }
    assert!(
        game.booms
            .iter()
            .all(|b| game.steps - b.step < 2 * BOOM_STEPS as u64)
    );
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.field.rocks.clear();
        game.field.ship = None;
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Rocks, blasts, sparks, shots and the ship at every edge.
        game.field.rocks = vec![
            rock_at(Vec2::new(1.0, 1.0), Size::Large),
            rock_at(Vec2::new(FIELD_W - 2.0, FIELD_H / 2.0), Size::Medium),
            rock_at(Vec2::new(FIELD_W / 2.0, FIELD_H - 1.0), Size::Small),
        ];
        let mut ship = Ship::new();
        ship.pos = Vec2::new(FIELD_W - 1.0, 2.0);
        ship.thrusting = true;
        ship.angle = 2.0;
        game.field.ship = Some(ship);
        for (pos, kind) in [
            (Vec2::new(0.0, FIELD_H - 1.0), None),
            (Vec2::new(FIELD_W - 1.0, 100.0), Some(Size::Large)),
        ] {
            let step = game.steps;
            game.booms.push(Boom {
                pos,
                step,
                kind,
                seed: 3,
            });
        }
        game.field.sparks.push(Spark {
            pos: Vec2::new(FIELD_W - 0.5, FIELD_H - 0.5),
            vel: Vec2::default(),
            life: 25,
        });
        game.field.shots.push(Shot {
            pos: Vec2::new(0.2, 0.2),
            vel: Vec2::default(),
            life: 5,
        });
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
        "BREAK UP THE BELT",
        "TAP OR PRESS SPACE",
        "EXTRA SHIP EVERY 10000",
        "SOUND OFF",
        "EXTRA SHIP",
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
