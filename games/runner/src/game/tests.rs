//! Screen and input tests for runner.

use super::*;
use crate::palette;
use runner_core::{BLOCKS, DOWN_STEPS, GROUND_Y, Kind, Obstacle};
use sandbox_ui::attract::{ATTRACT_IDLE, DEMO_SEEDS};
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND_MIN, center};

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
const NOTHING: Controls = Controls {
    jump: false,
    duck: false,
};
const HOLD: Controls = Controls {
    jump: true,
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
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.extend(layout.readouts.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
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
        // The pause box and its switch sit inside the field.
        let (pause, motion) = layout.pause_box();
        assert!(inside_of(pause, layout.field_rect()) && inside_of(motion, pause));
    }
    // Wide, the field takes most of the screen: over 70 % of its width.
    let wide = landscape();
    assert!(
        wide.field_rect().w * 10 > wide.size.0 * 7,
        "{:?}",
        wide.size
    );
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

fn inside_of(a: Rect, b: Rect) -> bool {
    a.x >= b.x && a.y >= b.y && a.x + a.w <= b.x + b.w && a.y + a.h <= b.y + b.h
}

/// Whether the robot's blue plates show in the 12 px wide band `rows`
/// tall from `(x, y)`.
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
        assert!(!robot_in(&canvas, (x, feet - 18), 6), "head down");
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

/// A screen of the set: its name, layout and canvas.
pub(super) struct Shot {
    pub name: String,
    pub layout: Layout,
    pub canvas: Canvas,
}

/// A run with a block, a gap, a flyer and a row of gems ahead.
pub(super) fn scene(input: InputKind) -> Game {
    let mut game = playing();
    game.input = input;
    let x = game.run.runner.x;
    for (kind, dx, w, h) in [
        (Kind::Block, 70.0, 16.0, 22.0),
        (Kind::Gap, 140.0, 40.0, 0.0),
        (Kind::Flyer, 230.0, 16.0, 9.0),
    ] {
        game.run.course.obstacles.push(Obstacle {
            kind,
            x: x + dx,
            w,
            h,
        });
    }
    for i in 0..4 {
        game.run.course.gems.push(runner_core::Gem {
            x: x + 30.0 + 10.0 * i as f32,
            y: 120.0,
        });
    }
    game.step(NOTHING);
    game
}

/// The ready screen left alone until the demo has run a while.
pub(super) fn game_in_demo(input: InputKind) -> Game {
    let mut game = Game::new(false, 1, 1_234);
    game.input = input;
    for _ in 0..ATTRACT_IDLE + 300 {
        game.step(NOTHING);
    }
    assert!(game.attract.playing());
    game
}

/// A run that just ran into a stone, `steps` steps ago.
pub(super) fn knocked(steps: u32) -> Game {
    let mut game = playing();
    let x = game.run.runner.x + 20.0;
    game.run.course.obstacles.push(Obstacle {
        kind: Kind::Block,
        x,
        w: BLOCKS[0].0,
        h: BLOCKS[0].1,
    });
    for _ in 0..40 {
        game.step(NOTHING);
        if game.crash.is_some() {
            break;
        }
    }
    for _ in 0..steps {
        game.step(NOTHING);
    }
    game
}

/// Every screen in both layouts for `input`: ready, the demo, play, a
/// busy scene, a jump, a landing, a duck, a gem picked up, a banner,
/// paused, muted, a knock, a fall and game over. The `screenshots` test
/// saves them; the kit checks them.
pub(super) fn screenshot_set(input: InputKind) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            canvas.record_text(true);
            game.draw(&mut canvas, &layout);
            shots.push(Shot {
                name: format!("{name}-{screen}"),
                layout: layout.clone(),
                canvas,
            });
        };
        let mut game = Game::new(false, 1, 1_234);
        game.input = input;
        shot(&game, "ready");
        shot(&game_in_demo(input), "demo");
        key(&mut game, Key::Start);
        for _ in 0..300 {
            game.step(NOTHING);
            if game.run.state != State::Running {
                break;
            }
        }
        shot(&game, "playing");
        let mut scene = scene(input);
        shot(&scene, "scene");
        key(&mut scene, Key::Jump);
        for _ in 0..10 {
            scene.step(HOLD);
        }
        shot(&scene, "jump");
        while !scene.run.runner.on_ground {
            scene.step(NOTHING);
        }
        scene.step(NOTHING);
        shot(&scene, "land");
        let mut duck = playing();
        duck.input = input;
        let x = duck.run.runner.x + 40.0;
        duck.run.course.obstacles.push(Obstacle {
            kind: Kind::Flyer,
            x,
            w: 16.0,
            h: 9.0,
        });
        for _ in 0..4 {
            duck.step(Controls {
                jump: false,
                duck: true,
            });
        }
        shot(&duck, "duck");
        let mut gem = playing();
        gem.input = input;
        let x = gem.run.runner.x + 16.0;
        gem.run.course.gems.push(runner_core::Gem {
            x,
            y: GROUND_Y - 6.0,
        });
        for _ in 0..6 {
            gem.step(NOTHING);
        }
        shot(&gem, "gem");
        scene.banner = Some(("500 M".to_string(), scene.steps + 30));
        shot(&scene, "banner");
        key(&mut scene, Key::Pause);
        shot(&scene, "paused");
        let mut muted = playing();
        muted.input = input;
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        let mut hit = knocked(6);
        hit.input = input;
        shot(&hit, "hit");
        let mut fall = playing();
        fall.input = input;
        let x = fall.run.runner.x + 10.0;
        fall.run.course.obstacles.push(Obstacle {
            kind: Kind::Gap,
            x,
            w: 60.0,
            h: 0.0,
        });
        for _ in 0..30 {
            fall.step(NOTHING);
        }
        shot(&fall, "fall");
        crash(&mut hit);
        shot(&hit, "over");
    }
    shots
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("runner") else {
        return;
    };
    for shot in screenshot_set(InputKind::Keys) {
        shots.save(&shot.name, &shot.canvas);
    }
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
        game.shake.kick(CRASH_SHAKE);
        game.popups
            .push(Popup::new("+10", (2, 2), GOLD, game.steps));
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
fn left_alone_the_ready_screen_plays_a_silent_demo_that_any_input_ends() {
    let layout = portrait();
    let mut game = Game::new(false, 1, 7);
    for _ in 0..ATTRACT_IDLE - 1 {
        game.step(NOTHING);
    }
    assert!(!game.attract.playing());
    game.step(NOTHING);
    assert!(game.attract.playing());
    assert_eq!(game.run.seed, DEMO_SEEDS[0]);
    assert_eq!(game.cue(), Cue::Title);
    game.take_sounds();
    // The robot runs itself, silently, and keeps no best.
    for _ in 0..900 {
        game.step(NOTHING);
    }
    assert_eq!(game.run.state, State::Running);
    assert!(game.run.metres() > 100);
    assert!(game.take_sounds().is_empty());
    assert!(game.take_jingles().is_empty());
    assert_eq!(game.best, 7);
    // A tap ends it and is swallowed; the next tap a moment later
    // starts nothing either, then one does.
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Ready);
    assert!(!game.attract.playing());
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Ready, "the tap guard");
    for _ in 0..30 {
        game.step(NOTHING);
    }
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn a_crash_freezes_shakes_and_flashes_and_a_fall_jolts() {
    let mut game = knocked(0);
    assert!(game.flash.at.is_some(), "a gated flash");
    assert!(game.shake.reach() > 0);
    let x = game.run.runner.x;
    assert!(game.stop.tick(), "the field freezes");
    assert_eq!(game.run.runner.x, x);
    // A fall: a jolt, no flash.
    let mut game = playing();
    let x = game.run.runner.x + 10.0;
    game.run.course.obstacles.push(Obstacle {
        kind: Kind::Gap,
        x,
        w: 60.0,
        h: 0.0,
    });
    for _ in 0..30 {
        game.step(NOTHING);
    }
    assert!(matches!(game.run.state, State::Down(_, Cause::Fell)));
    assert!(game.flash.at.is_none());
}

#[test]
fn landings_kick_dust_and_gems_pop_their_points() {
    let mut game = playing();
    key(&mut game, Key::Jump);
    while game.landed.is_none() {
        game.step(NOTHING);
    }
    assert_eq!(
        game.dust.last().map(|p| p.step),
        game.landed,
        "a puff on landing"
    );
    let mut game = playing();
    let x = game.run.runner.x + 16.0;
    game.run.course.gems.push(runner_core::Gem {
        x,
        y: GROUND_Y - 6.0,
    });
    for _ in 0..10 {
        game.step(NOTHING);
        if game.run.gems > 0 {
            break;
        }
    }
    assert_eq!(game.run.gems, 1);
    let pops: Vec<_> = game.popups.live(game.steps).collect();
    assert_eq!(pops.len(), 1);
    assert_eq!(pops[0].text.as_str(), "+10");
    assert_eq!(game.sparkles.len(), 1);
}

#[test]
fn the_pause_box_switches_reduced_motion_by_key_or_tap() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        assert_eq!(key(&mut game, Key::Motion), Outcome::Motion);
        assert!(game.motion.reduced);
        let switch = center(layout.pause_box().1);
        let outcome = game.handle(
            Event::Press {
                id: FINGER,
                pos: switch,
            },
            &layout,
        );
        assert_eq!(outcome, Outcome::Motion);
        assert!(!game.motion.reduced);
        assert_eq!(game.phase, Phase::Paused, "the switch does not go on");
    }
}

#[test]
fn the_music_follows_the_run() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.take_jingles(), [Jingle::Start]);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.run.runner.x = 40_000.0;
    assert_eq!(game.cue(), Cue::Hurry);
    clear(&mut game);
    game.run.runner.x = 500.0 * 12.0 - 1.0;
    game.step(NOTHING);
    assert!(game.take_jingles().contains(&Jingle::Clear));
    crash(&mut game);
    assert_eq!(game.cue(), Cue::Silent);
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn the_backdrop_slides_in_whole_pixels_as_one_piece() {
    let layout = landscape();
    let field = layout.field_rect();
    let mut game = playing();
    let mut last: Option<Canvas> = None;
    for _ in 0..40 {
        game.step(NOTHING);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        if let Some(before) = &last {
            // The far range's row of peaks: whatever moved, moved by a
            // whole pixel or none, as one piece (never re-shaped).
            let row = field.y + 80;
            let line = |c: &Canvas| -> Vec<_> {
                (field.x + 8..field.x + field.w - 8)
                    .map(|x| c.get(x, row))
                    .collect()
            };
            let (a, b) = (line(before), line(&canvas));
            let same = a == b;
            let slid = a[1..] == b[..b.len() - 1];
            assert!(same || slid, "the far range re-shaped");
        }
        last = Some(canvas);
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "MIND THE GAPS",
        "JUMP STONES",
        "DUCK FLYERS",
        "GRAB GEMS",
        "PAUSED",
        "NEW BEST",
        "500 M",
        "SOUND OFF",
        "12",
        "+10",
        "DOWN",
        "OR S",
        "SPACE",
        "OR UP",
        "HOLD",
        "CLICK",
        "TAP",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}

mod kit;
