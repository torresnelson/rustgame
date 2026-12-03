//! Screen and input tests for pinball.

use super::*;
use draw::pixel;
use pinball_core::Ball;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);
const NOTHING: Held = Held {
    left: false,
    right: false,
    plunger: false,
};

fn game() -> Game {
    Game::new(false, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game on the table, the ball on the plunger.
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

/// Drop the ball into the drain, its ball save used up, and step until it
/// is gone.
fn drain(game: &mut Game) -> Outcome {
    game.field.save = 0;
    drop_ball(game);
    for _ in 0..30 {
        let outcome = game.step(NOTHING);
        if game.field.ball_ready() || game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the ball never drained");
}

/// Put the ball just over the drain, falling.
fn drop_ball(game: &mut Game) {
    game.field.in_lane = false;
    game.field.ball = Ball {
        pos: Vec2::new(138.0, 470.0),
        vel: Vec2::new(0.0, 4.0),
    };
}

#[test]
fn a_ball_drained_early_is_saved_with_a_banner() {
    let mut game = playing();
    drop_ball(&mut game);
    for _ in 0..30 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.balls, START_BALLS);
    assert!(game.field.ball_ready());
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some("BALL SAVED")
    );
    assert!(game.take_sounds().contains(&"saved"));
}

#[test]
fn any_start_key_or_tap_begins_a_game() {
    let mut game = game();
    key(&mut game, Key::Plunger);
    assert_eq!(game.phase, Phase::Playing);
    let mut game = Game::new(true, 0);
    let layout = portrait();
    press(&mut game, &layout, FINGER, (150, 300));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not hold a flipper.
    assert_eq!(game.held(NOTHING), NOTHING);
}

#[test]
fn flipper_keys_shift_the_lit_lanes() {
    let mut game = playing();
    game.field.lanes = [true, false, false];
    key(&mut game, Key::Right);
    assert_eq!(game.field.lanes, [false, true, false]);
    key(&mut game, Key::Left);
    assert_eq!(game.field.lanes, [true, false, false]);
}

#[test]
fn held_keys_raise_the_flippers() {
    let mut game = playing();
    let rest = game.field.flippers[0].angle;
    for _ in 0..4 {
        game.step(Held {
            left: true,
            ..NOTHING
        });
    }
    assert!(game.field.flippers[0].angle < rest);
    assert_eq!(game.field.flippers[1].angle, game.field.flippers[1].rest);
}

#[test]
fn each_half_of_the_screen_holds_its_flipper() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let (w, h) = layout.size;
        press(&mut game, &layout, FINGER, (w - 10, h / 2));
        assert!(game.held(NOTHING).right && !game.held(NOTHING).left);
        press(&mut game, &layout, PointerId::Touch(2), (10, h / 2));
        assert!(game.held(NOTHING).left && game.held(NOTHING).right);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.held(NOTHING).left && !game.held(NOTHING).right);
    }
}

#[test]
fn mouse_buttons_are_the_flippers_wherever_they_click() {
    let layout = landscape();
    let mut game = playing();
    press(&mut game, &layout, PointerId::MouseRight, (30, 200));
    assert!(game.held(NOTHING).right);
    press(&mut game, &layout, PointerId::MouseLeft, (600, 200));
    assert!(game.held(NOTHING).left);
}

#[test]
fn holding_launch_pulls_the_plunger_and_letting_go_shoots() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "launch"));
        for _ in 0..60 {
            game.step(NOTHING);
        }
        assert_eq!(game.field.plunger, 1.0);
        game.handle(Event::Release { id: FINGER }, &layout);
        for _ in 0..200 {
            game.step(NOTHING);
            if !game.field.in_lane {
                break;
            }
        }
        assert!(!game.field.in_lane, "the ball never entered the table");
    }
}

#[test]
fn pause_by_key_or_button_freezes_the_ball() {
    let layout = portrait();
    let mut game = playing();
    game.field.in_lane = false;
    game.field.ball.pos = Vec2::new(138.0, 100.0);
    key(&mut game, Key::Pause);
    let ball = game.field.ball;
    game.step(NOTHING);
    assert_eq!(game.field.ball, ball);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    game.step(NOTHING);
    assert_ne!(game.field.ball, ball);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 0);
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn every_way_to_pause_and_go_on_blips_once() {
    let layout = portrait();
    let pause_button = button(&layout, "pause");
    // (how to pause, how to go on), as a browser game.
    let ways: [(Event, Event); 5] = [
        (Event::Key(Key::Pause), Event::Key(Key::Pause)),
        (
            Event::Press {
                id: FINGER,
                pos: pause_button,
            },
            Event::Press {
                id: FINGER,
                pos: pause_button,
            },
        ),
        (
            Event::Key(Key::Escape),
            Event::Press {
                id: FINGER,
                pos: (150, 300),
            },
        ),
        (Event::Key(Key::Escape), Event::Key(Key::Start)),
        (Event::Key(Key::Pause), Event::Key(Key::Plunger)),
    ];
    for (i, (stop, go)) in ways.into_iter().enumerate() {
        let mut game = Game::new(true, 0);
        key(&mut game, Key::Start);
        game.take_sounds();
        game.handle(stop, &layout);
        assert_eq!(game.phase, Phase::Paused, "way {i}");
        assert_eq!(game.take_sounds(), ["pause"], "way {i}");
        game.handle(Event::Key(Key::Escape), &layout);
        assert!(game.take_sounds().is_empty(), "way {i}: esc again is quiet");
        game.handle(go, &layout);
        assert_eq!(game.phase, Phase::Playing, "way {i}");
        assert_eq!(game.take_sounds(), ["resume"], "way {i}");
    }
}

#[test]
fn p_or_the_pause_button_on_the_ready_screen_starts_with_its_sound() {
    let layout = landscape();
    let mut by_key = game();
    key(&mut by_key, Key::Pause);
    assert_eq!(by_key.phase, Phase::Playing);
    assert_eq!(by_key.take_sounds(), ["start"]);
    let mut by_button = game();
    press(&mut by_button, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(by_button.phase, Phase::Playing);
    assert_eq!(by_button.take_sounds(), ["start"]);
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
fn a_banner_waits_out_a_pause() {
    let mut game = playing();
    drain(&mut game);
    let (_, until) = game.banner.clone().unwrap();
    key(&mut game, Key::Pause);
    for _ in 0..2 * BANNER_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Pause);
    assert!(game.steps < until, "the banner is still up");
}

#[test]
fn lighting_every_lane_shows_the_bonus_banner() {
    let mut game = playing();
    drop_ball(&mut game);
    game.field.save = 0;
    game.field.lanes = [true, true, false];
    game.field.ball = Ball {
        pos: Vec2::new(LANES[2], 20.0),
        vel: Vec2::new(0.0, 2.0),
    };
    for _ in 0..40 {
        game.step(NOTHING);
        if game.banner.is_some() {
            break;
        }
    }
    assert_eq!(game.field.multiplier, 2);
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("BONUS X2")
    );
    assert!(game.take_sounds().contains(&"bonus"));
}

#[test]
fn knocking_down_the_last_target_shows_its_banner() {
    let mut game = playing();
    drop_ball(&mut game);
    game.field.save = 0;
    game.field.targets_down = [true, true, false];
    let (top, bottom) = TARGETS[2];
    game.field.ball = Ball {
        pos: Vec2::new(30.0, (top + bottom) / 2.0),
        vel: Vec2::new(-5.0, 0.0),
    };
    for _ in 0..20 {
        game.step(NOTHING);
        if game.banner.is_some() {
            break;
        }
    }
    assert_eq!(game.field.targets_down, [false; 3]);
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("TARGETS!")
    );
    assert!(game.take_sounds().contains(&"targets"));
}

#[test]
fn a_drain_shows_the_next_ball_and_the_last_one_ends_the_game() {
    let mut game = playing();
    drain(&mut game);
    assert_eq!(game.ball_number(), 2);
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("BALL 2")
    );
    drain(&mut game);
    game.field.score = 900;
    assert_eq!(drain(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(game.best, 900);
    assert!(game.new_best);
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.balls = 1;
    assert_eq!(drain(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.balls = 1;
    game.field.score = 70;
    drain(&mut game);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.field.score, game.field.balls), (0, START_BALLS));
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
        let table = layout.table_rect();
        let frame = Rect::new(table.x - 4, table.y - 4, table.w + 8, table.h + 8);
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
        assert!(actions.contains(&"launch") && actions.contains(&"pause"));
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // A ball in play, a lit lane, a flashing bumper and slingshot.
        game.field.in_lane = false;
        game.field.ball.pos = Vec2::new(150.0, 300.0);
        game.field.lanes = [true, false, true];
        game.field.bumper_flash = [3, 0, 0];
        game.field.sling_flash = [0, 3];
        game.field.shuttle_flash = 3;
        game.field.targets_down = [false, true, false];
        game.field.multiplier = 5;
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas(game.field.ball.pos);
        assert_eq!(
            canvas.get(x as i32 - 2, y as i32 - 2),
            Some(WHITE),
            "ball glint"
        );
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.field.score = 123_456;
        game.field.balls = 1;
        drain(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Flipper,
        Sound::Launch,
        Sound::Bumper,
        Sound::Sling,
        Sound::Lane,
        Sound::Bonus,
        Sound::Shuttle,
        Sound::Target,
        Sound::Targets,
        Sound::Knock,
        Sound::Drain,
        Sound::Saved,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "over", "pause", "resume"]) {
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
fn starting_flipping_and_losing_make_their_sounds() {
    let mut game = playing();
    assert_eq!(game.take_sounds(), ["start"]);
    for _ in 0..3 {
        game.step(Held {
            left: true,
            ..NOTHING
        });
    }
    assert_eq!(game.take_sounds(), ["flipper"], "once, not while held");

    game.field.balls = 1;
    drain(&mut game);
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"over") && !sounds.contains(&"drain"),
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
        // In play it works no flipper and shifts no lanes.
        let mut game = playing();
        game.take_sounds();
        let lanes = game.field.lanes;
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.presses.is_empty());
        assert_eq!(game.held(NOTHING), NOTHING);
        assert_eq!(game.field.lanes, lanes);
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["lane"], "the same chime as the key");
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
    assert_eq!(game.take_sounds(), ["lane"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("pinball") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 48_250);
        shot(&game, "ready");
        key(&mut game, Key::Start);
        shot(&game, "launch");
        // A ball in play among lit lanes, a flashing bumper and slingshot.
        game.field.in_lane = false;
        game.field.ball = Ball {
            pos: Vec2::new(150.0, 280.0),
            vel: Vec2::new(1.5, -2.0),
        };
        game.field.lanes = [true, false, true];
        game.field.targets_down = [false, true, false];
        game.field.multiplier = 2;
        game.field.score = 12_340;
        let held = Held {
            left: true,
            right: false,
            plunger: false,
        };
        for _ in 0..4 {
            game.step(held);
        }
        game.field.bumper_flash = [4, 0, 0];
        game.field.sling_flash = [0, 4];
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        game.banner = Some(("BONUS X3".to_string(), game.steps + 60));
        shot(&game, "banner");
        game.banner = None;
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.balls = 1;
        drain(&mut game);
        shot(&game, "over");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for rows in frames {
            let sprite = Sprite::new(rows);
            assert_eq!(sprite.check(), Ok(()), "{name}");
            assert_eq!(sprite.size(), size, "{name}: frames differ in size");
        }
    }
}

#[test]
fn every_colour_is_in_the_master_palette() {
    for colors in crate::palette::ALL {
        assert!(colors.iter().all(|&c| is_master(c)), "{colors:?}");
    }
    let logo = crate::palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn sprites_match_their_hit_boxes() {
    use crate::sprites::TARGET as TARGET_ART;
    // The table's pieces are unchanged.
    assert_eq!(
        (BALL_RADIUS, BUMPER_RADIUS, SHUTTLE_RADIUS, FLIPPER_RADIUS),
        (5.0, 14.0, 10.0, 4.0)
    );
    assert_eq!(WALLS.len(), 13);
    for &(top, bottom) in &TARGETS {
        assert_eq!(Sprite::new(&TARGET_ART).size().1, (bottom - top) as i32);
    }
    // A bumper is drawn out to its radius and no further.
    let layout = landscape();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let game = playing();
    game.draw(&mut canvas, &layout);
    let (x, y) = pixel(layout.to_canvas(BUMPERS[0].into()));
    let skirt = |x: i32, y: i32| crate::palette::SKIRT.contains(&canvas.get(x, y).unwrap());
    assert!(skirt(x - 13, y) && skirt(x, y - 13));
    assert!(!skirt(x - 16, y) && !skirt(x, y - 16));
}

/// A ball against the left wall, flippers up, every bumper and sling
/// lit: nothing may show outside the table and its frame.
#[test]
fn nothing_on_the_table_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut edgy = playing();
        edgy.field.in_lane = false;
        edgy.field.ball.pos = Vec2::new(BALL_RADIUS, 200.0);
        edgy.field.bumper_flash = [1; 3];
        edgy.field.sling_flash = [8; 2];
        edgy.field.shuttle_flash = 3;
        edgy.field.lanes = [true; 3];
        edgy.field.targets_down = [true; 3];
        let mut plain = playing();
        plain.field.in_lane = false;
        plain.field.ball.pos = Vec2::new(150.0, 250.0);
        let (a, b) = (draw(&edgy), draw(&plain));
        let table = layout.table_rect();
        let frame = Rect::new(table.x - 4, table.y - 4, table.w + 8, table.h + 8);
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let outside =
                    x < frame.x || y < frame.y || x >= frame.x + frame.w || y >= frame.y + frame.h;
                if outside {
                    assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn inserts_light_with_the_lanes_targets_and_multiplier() {
    let layout = landscape();
    let lit = |game: &Game, at: Vec2, colors: crate::palette::Palette| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (x, y) = pixel(layout.to_canvas(at));
        (-6..6).any(|dy| (-6..6).any(|dx| colors.contains(&canvas.get(x + dx, y + dy).unwrap())))
    };
    let mut game = playing();
    let lamp = Vec2::new(LANES[1], 78.0);
    assert!(!lit(&game, lamp, crate::palette::LAMP_LIT));
    game.field.lanes[1] = true;
    assert!(lit(&game, lamp, crate::palette::LAMP_LIT));
    let five = Vec2::new(177.0, 300.0);
    assert!(!lit(&game, five, crate::palette::MULTIPLIER_LIT));
    game.field.multiplier = 5;
    assert!(lit(&game, five, crate::palette::MULTIPLIER_LIT));
}

#[test]
fn every_text_is_in_the_font() {
    for text in [
        "PINBALL",
        "FLIP, SHOOT, LIGHT THE LANES",
        "TAP OR PRESS SPACE",
        "BUMPERS: 100",
        "3 LANES: BONUS X+1",
        "3 TARGETS: 2000",
        "SHUTTLE: 250",
        "HOLD LAUNCH",
        "SAVE",
        "2X",
        "5X",
        "BALL SAVED",
        "TARGETS!",
        "GO ON",
    ] {
        assert!(drawable(text), "{text}");
    }
}
