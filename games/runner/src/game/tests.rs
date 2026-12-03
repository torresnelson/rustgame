//! Screen and input tests for runner.

use super::*;
use crate::palette;
use runner_core::{BLOCKS, DOWN_STEPS, Obstacle};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
const NOTHING: Controls = Controls {
    jump: false,
    duck: false,
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A run in play with nothing in the way.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    clear(&mut game);
    game
}

/// Nothing in the way for the next 2000 px.
fn clear(game: &mut Game) {
    let course = &mut game.run.course;
    course.extend_to(game.run.runner.x + 2000.0);
    course.obstacles.clear();
    course.gems.clear();
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A block just ahead, then steps until the game is over: that step's
/// outcome.
fn crash(game: &mut Game) -> Outcome {
    let x = game.run.runner.x + 20.0;
    game.run.course.obstacles.push(Obstacle {
        kind: Kind::Block,
        x,
        w: BLOCKS[0].0,
        h: BLOCKS[0].1,
    });
    for _ in 0..DOWN_STEPS + 30 {
        let outcome = game.step(NOTHING);
        if game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("no game over");
}

/// Steps until back on the ground: the highest the feet got.
fn apex(game: &mut Game, keys: Controls) -> f32 {
    let mut top: f32 = 0.0;
    for _ in 0..80 {
        game.step(keys);
        top = top.max(GROUND_Y - game.run.runner.y);
        if game.run.runner.on_ground && top > 0.0 {
            break;
        }
    }
    top
}

#[test]
fn any_start_key_or_tap_begins_a_game_with_the_start_sound() {
    for start in [Key::Start, Key::Jump] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        // The key that starts does not jump.
        game.step(NOTHING);
        assert!(game.run.runner.on_ground);
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, FINGER, button(&layout, "jump"));
        assert_eq!(game.phase, Phase::Playing);
        // Nor does the tap, and it holds nothing.
        assert_eq!(game.controls(NOTHING), NOTHING);
        game.step(NOTHING);
        assert!(game.run.runner.on_ground);
    }
}

#[test]
fn p_on_the_ready_screen_starts_with_the_start_sound() {
    let mut game = game();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
    let layout = portrait();
    let mut game = Game::new(true, 1, 0);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
}

#[test]
fn pause_and_resume_freeze_the_run_with_their_sounds() {
    let layout = portrait();
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let x = game.run.runner.x;
    game.step(NOTHING);
    assert_eq!(game.run.runner.x, x);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    game.step(NOTHING);
    assert!(game.run.runner.x > x);
    // A tap anywhere goes on too.
    key(&mut game, Key::Pause);
    press(&mut game, &layout, THUMB, button(&layout, "jump"));
    assert_eq!(game.phase, Phase::Playing);
    // Pausing lets go of every held press.
    press(&mut game, &layout, FINGER, button(&layout, "duck"));
    key(&mut game, Key::Pause);
    key(&mut game, Key::Pause);
    assert_eq!(game.controls(NOTHING), NOTHING);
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
    // Esc again stays paused.
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.run.gems = 90;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.run.gems = 10;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_held_jump_key_jumps_higher_than_a_tapped_one() {
    let mut game = playing();
    key(&mut game, Key::Jump);
    let tap = apex(&mut game, NOTHING);
    key(&mut game, Key::Jump);
    let held = apex(
        &mut game,
        Controls {
            jump: true,
            duck: false,
        },
    );
    assert!(tap > 20.0 && held > 2.0 * tap, "{tap} {held}");
    assert!(game.take_sounds().contains(&"jump"));
}

#[test]
fn a_tap_jumps_and_a_longer_press_jumps_higher() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        // A quick tap on the field.
        press(&mut game, &layout, FINGER, center(layout.field_rect()));
        game.handle(Event::Release { id: FINGER }, &layout);
        let tap = apex(&mut game, NOTHING);
        // A press held on JUMP.
        press(&mut game, &layout, FINGER, button(&layout, "jump"));
        assert!(game.controls(NOTHING).jump);
        let held = apex(&mut game, NOTHING);
        assert!(tap > 20.0 && held > 2.0 * tap, "{tap} {held}");
    }
}

#[test]
fn duck_by_button_key_or_swipe_down_and_swipe_up_to_jump() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "duck"));
        game.step(NOTHING);
        assert!(game.run.runner.ducking);
        assert!(game.run.runner.on_ground, "a duck does not jump");
        // Swipe up from DUCK: a jump.
        let (x, y) = button(&layout, "duck");
        game.handle(
            Event::Move {
                id: FINGER,
                pos: (x, y - SWIPE_DISTANCE),
            },
            &layout,
        );
        game.step(NOTHING);
        assert!(!game.run.runner.ducking);
        assert!(!game.run.runner.on_ground, "jumped");
        game.handle(Event::Release { id: FINGER }, &layout);
        apex(&mut game, NOTHING);

        // A press on the field that swipes down ducks.
        let (x, y) = center(layout.field_rect());
        press(&mut game, &layout, THUMB, (x, y));
        game.handle(
            Event::Move {
                id: THUMB,
                pos: (x, y + 5),
            },
            &layout,
        );
        assert!(game.controls(NOTHING).jump, "a small move is not a swipe");
        game.handle(
            Event::Move {
                id: THUMB,
                pos: (x, y + SWIPE_DISTANCE),
            },
            &layout,
        );
        let held = game.controls(NOTHING);
        assert!(held.duck && !held.jump);
        game.handle(Event::Release { id: THUMB }, &layout);
        assert_eq!(game.controls(NOTHING), NOTHING);
    }
    let mut game = playing();
    game.step(Controls {
        jump: false,
        duck: true,
    });
    assert!(game.run.runner.ducking);
    assert!(game.take_sounds().contains(&"duck"));
}

#[test]
fn a_crash_ends_the_game_and_saves_a_new_best() {
    let mut game = playing();
    game.run.gems = 90;
    game.take_sounds();
    assert_eq!(crash(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"hit") && sounds.contains(&"over"));
}

#[test]
fn a_low_score_keeps_the_best_and_saves_nothing() {
    let mut game = playing();
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    let seed = game.run.seed;
    crash(&mut game);
    key(&mut game, Key::Jump);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Jump);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.run.score(), game.run.gems), (0, 0));
    assert_eq!(game.run.state, State::Running);
    assert_ne!(game.run.seed, seed, "a new course");
}

#[test]
fn passing_the_best_plays_a_sting_once_and_distances_show() {
    let mut game = Game::new(false, 11, 30);
    key(&mut game, Key::Start);
    clear(&mut game);
    game.take_sounds();
    game.run.gems = 3;
    game.step(NOTHING);
    assert!(game.take_sounds().is_empty(), "level with the best");
    game.run.gems = 4;
    game.step(NOTHING);
    assert_eq!(game.take_sounds(), ["best"]);
    assert_eq!(game.banner.as_ref().unwrap().0, "NEW BEST");
    game.run.gems = 9;
    game.step(NOTHING);
    assert!(game.take_sounds().is_empty());
    // Every 500 m a banner.
    game.run.runner.x = 500.0 * 12.0 - 1.0;
    game.step(NOTHING);
    assert_eq!(game.banner.as_ref().unwrap().0, "500 M");
    assert!(game.take_sounds().contains(&"tick"));
    // No sting when there is no best yet.
    let mut game = Game::new(false, 11, 0);
    key(&mut game, Key::Start);
    clear(&mut game);
    game.take_sounds();
    game.run.gems = 4;
    game.step(NOTHING);
    assert!(game.take_sounds().is_empty());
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
        rects.extend(layout.readouts.iter().map(|&(_, r)| r));
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        for action in ["jump", "duck", "pause", SOUND] {
            assert!(actions.contains(&action), "no {action} button");
        }
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        // Thumb-sized controls.
        for button in &layout.buttons {
            if !["pause", SOUND].contains(&button.action) {
                assert!(button.rect.w >= 60 && button.rect.h >= 120, "{button:?}");
            }
        }
    }
    // Upright, JUMP sits over DUCK under the field: duck is the lower part.
    let layout = portrait();
    let field = layout.field_rect();
    let rect = |action: &str| {
        layout
            .buttons
            .iter()
            .find(|b| b.action == action)
            .unwrap()
            .rect
    };
    assert!(rect("jump").y > field.y + field.h);
    assert!(rect("duck").y > rect("jump").y + rect("jump").h);
}

/// Whether the robot's silver shows in the 12 px wide band `rows` tall
/// from `(x, y)`.
fn robot_in(canvas: &Canvas, (x, y): (i32, i32), rows: i32) -> bool {
    (y..y + rows).any(|y| (x..x + 12).any(|x| canvas.get(x, y) == Some(palette::ROBOT[1])))
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        // Run a while into the real course, jumping now and then.
        for i in 0..400 {
            if i % 40 == 0 {
                key(&mut game, Key::Jump);
            }
            game.step(NOTHING);
            if game.run.state != State::Running {
                break;
            }
        }
        game.draw(&mut canvas, &layout);
        // Standing, with every kind at the edges and the sound off.
        let mut game = Game::new(false, 3, 99_999);
        key(&mut game, Key::Start);
        let left = game.run.view_left();
        let kinds = [
            (Kind::Block, 14.0, 30.0),
            (Kind::Gap, 40.0, 0.0),
            (Kind::Flyer, 16.0, 9.0),
        ];
        for (i, (kind, w, h)) in kinds.into_iter().enumerate() {
            let x = [left - 6.0, left + FIELD_W - 6.0, left + 200.0][i];
            game.run.course.obstacles.push(Obstacle { kind, x, w, h });
        }
        game.run.course.gems.push(runner_core::Gem {
            x: left + 2.0,
            y: 100.0,
        });
        key(&mut game, Key::Sound);
        game.banner = Some(("NEW BEST".to_string(), u64::MAX));
        game.draw(&mut canvas, &layout);
        let field = layout.field_rect();
        let (x, feet) = (field.x + 56, field.y + GROUND_Y as i32);
        assert!(robot_in(&canvas, (x, feet - 18), 8), "robot head");
        assert!(robot_in(&canvas, (x, feet - 10), 10), "robot body");
        // Nothing spills out of the field.
        assert_eq!(canvas.get(field.x - 5, field.y + 100), Some(BLACK));
        // Ducking, then paused.
        game.step(Controls {
            jump: false,
            duck: true,
        });
        game.draw(&mut canvas, &layout);
        assert!(!robot_in(&canvas, (x, feet - 18), 8), "head down");
        assert!(robot_in(&canvas, (x, feet - 10), 10), "ducking");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        // Every frame of a crash and of a fall, then the end.
        game.run.course.obstacles.clear();
        crash(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
        let mut game = Game::new(false, 3, 0);
        key(&mut game, Key::Start);
        clear(&mut game);
        let x = game.run.runner.x + 10.0;
        game.run.course.obstacles.push(Obstacle {
            kind: Kind::Gap,
            x,
            w: 60.0,
            h: 0.0,
        });
        for _ in 0..DOWN_STEPS + 30 {
            game.step(NOTHING);
            game.draw(&mut canvas, &layout);
        }
        assert_eq!(game.phase, Phase::Over);
        assert!(game.new_best);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Jump,
        Sound::Land,
        Sound::Duck,
        Sound::Gem,
        Sound::Tick,
        Sound::Hit,
        Sound::Fall,
    ];
    let played = table.map(sound_name);
    for name in played
        .iter()
        .chain(&["start", "pause", "resume", "best", "over"])
    {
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
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a run.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it neither jumps nor holds a control.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.presses.is_empty());
        assert!(game.take_sounds().is_empty(), "no jump sound");
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["gem"], "the same chime as the key");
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
    assert_eq!(game.take_sounds(), ["gem"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("runner") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 1_234);
        shot(&game, "ready");
        key(&mut game, Key::Start);
        for _ in 0..300 {
            game.step(NOTHING);
            if game.run.state != State::Running {
                break;
            }
        }
        shot(&game, "playing");
        let mut muted = playing();
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        // A staged scene: a block, a gap, a flyer and gems ahead.
        let mut scene = playing();
        let x = scene.run.runner.x;
        for (kind, dx, w, h) in [
            (Kind::Block, 70.0, 16.0, 22.0),
            (Kind::Gap, 140.0, 40.0, 0.0),
            (Kind::Flyer, 230.0, 16.0, 9.0),
        ] {
            scene.run.course.obstacles.push(Obstacle {
                kind,
                x: x + dx,
                w,
                h,
            });
        }
        for i in 0..4 {
            scene.run.course.gems.push(runner_core::Gem {
                x: x + 30.0 + 10.0 * i as f32,
                y: 120.0,
            });
        }
        scene.step(NOTHING);
        shot(&scene, "scene");
        key(&mut scene, Key::Jump);
        for _ in 0..10 {
            scene.step(Controls {
                jump: true,
                duck: false,
            });
        }
        shot(&scene, "jump");
        for _ in 0..30 {
            scene.step(NOTHING);
        }
        scene.step(Controls {
            jump: false,
            duck: true,
        });
        shot(&scene, "duck");
        scene.banner = Some(("500 M".to_string(), scene.steps + 30));
        shot(&scene, "banner");
        key(&mut scene, Key::Pause);
        shot(&scene, "paused");
        let mut hit = playing();
        let x = hit.run.runner.x + 20.0;
        hit.run.course.obstacles.push(Obstacle {
            kind: Kind::Block,
            x,
            w: BLOCKS[0].0,
            h: BLOCKS[0].1,
        });
        for _ in 0..12 {
            hit.step(NOTHING);
        }
        shot(&hit, "hit");
        crash(&mut hit);
        shot(&hit, "over");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
            assert_eq!(Sprite::new(frame).size(), size, "{name}: frames differ");
        }
    }
    let palettes = [
        palette::CLOUD,
        palette::MOUNTAIN,
        palette::HILL,
        palette::GRASS,
        palette::SOIL,
        palette::ROBOT,
        palette::EYE,
        palette::STONE,
        palette::FLYER,
        palette::GEM,
        palette::SPARKLE,
        palette::PLATE,
        palette::SKY_BANDS,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
        [
            palette::LOGO.outline,
            palette::LOGO.shadow,
            palette::LOGO.rows[3],
        ],
    ];
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
}

#[test]
fn sprites_match_their_hit_boxes() {
    use crate::sprites::{DUCK, FLYER, GEM, JUMP, RUN};
    use runner_core::{DUCK_H, FLYER_H, FLYER_W, GEM_SIZE, RUNNER_W, STAND_H};
    let size = |rows: &[&str]| {
        let (w, h) = Sprite::new(rows).size();
        (w as f32, h as f32)
    };
    for frame in RUN.iter().chain(&JUMP) {
        assert_eq!(size(frame), (RUNNER_W, STAND_H));
    }
    for frame in &DUCK {
        assert_eq!(size(frame), (RUNNER_W, DUCK_H));
    }
    for frame in &FLYER {
        assert_eq!(size(frame), (FLYER_W, FLYER_H));
    }
    assert_eq!(size(&GEM), (GEM_SIZE, GEM_SIZE));
    // The boxes, as in the rules.
    assert_eq!((RUNNER_W, STAND_H, DUCK_H), (12.0, 18.0, 10.0));
    assert_eq!((FLYER_W, FLYER_H, GEM_SIZE), (16.0, 9.0, 8.0));
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let mut game = playing();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Every kind across both edges, a gem at the top corner.
        let left = game.run.view_left();
        for (kind, x, w, h) in [
            (Kind::Block, left - 6.0, 14.0, 30.0),
            (Kind::Block, left + FIELD_W - 6.0, 26.0, 14.0),
            (Kind::Gap, left - 20.0, 40.0, 0.0),
            (Kind::Flyer, left + FIELD_W - 8.0, 16.0, 9.0),
        ] {
            game.run.course.obstacles.push(Obstacle { kind, x, w, h });
        }
        game.run.course.gems.push(runner_core::Gem {
            x: left + 1.0,
            y: 2.0,
        });
        game.banner = Some(("500 M".to_string(), game.steps + 50));
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        for y in field.y - 7..field.y + field.h + 7 {
            for x in field.x - 7..field.x + field.w + 7 {
                let inside =
                    field.x <= x && x < field.x + field.w && field.y <= y && y < field.y + field.h;
                if !inside {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "RUN, JUMP, DUCK, GRAB GEMS",
        "TAP OR PRESS SPACE",
        "JUMP BLOCKS AND GAPS",
        "DUCK UNDER FLYERS",
        "GEMS: 10 POINTS",
        "BEST 1234",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "DIST 1234 M",
        "SCORE 1234",
        "NEW BEST!",
        "NEW BEST",
        "TAP TO PLAY",
        "500 M",
        "SOUND OFF",
        "12M/S",
        "GO ON",
    ];
    for layout in [landscape(), portrait()] {
        for line in layout.help {
            assert!(drawable(line), "{line:?}");
        }
    }
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
