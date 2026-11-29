//! Screen and input tests for flap.

use super::*;
use flap_core::{DOWN_STEPS, FLAP_SPEED, FLYER_RADIUS, START_GAP, START_Y};

fn game() -> Game {
    Game::new(false, 11, 5)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { pos }, layout)
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A game in flight after its first flap.
fn flying() -> Game {
    let mut game = game();
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.run.state, State::Flying);
    game
}

/// Fly into the ground, then wait out the rest on it: the outcome of the
/// step that ends the run.
fn crash(game: &mut Game) -> Outcome {
    game.run.flyer.y = GROUND - FLYER_RADIUS - 1.0;
    game.run.flyer.vy = 3.0;
    game.step();
    assert!(matches!(game.run.state, State::Down(_)));
    for _ in 1..DOWN_STEPS {
        assert_eq!(game.step(), Outcome::Continue);
    }
    game.step()
}

/// A column just behind the bat's centre, its gap on the bat: the next
/// step scores it.
fn column_to_pass(game: &mut Game) {
    game.run.columns.insert(
        0,
        Column {
            x: FLYER_X - COLUMN_WIDTH + 0.5,
            gap_y: game.run.flyer.y,
            gap: START_GAP,
            passed: false,
        },
    );
    game.run.flyer.vy = -1.0;
}

#[test]
fn every_flap_input_starts_the_game_with_a_flap() {
    for layout in [landscape(), portrait()] {
        let corners = [
            (1, 1),
            (layout.size.0 - 2, layout.size.1 - 2),
            center(layout.field_rect()),
        ];
        for pos in corners {
            let mut game = game();
            tap(&mut game, &layout, pos);
            assert_eq!(game.phase, Phase::Playing, "{pos:?}");
            assert_eq!(game.run.flyer.vy, -FLAP_SPEED);
            assert_eq!(game.take_sounds(), ["start", "flap"]);
        }
    }
    let mut game = game();
    key(&mut game, Key::Flap);
    assert_eq!(game.run.state, State::Flying);
}

#[test]
fn the_bat_bobs_on_the_ready_screen() {
    let mut game = game();
    let mut heights = Vec::new();
    for _ in 0..60 {
        assert_eq!(game.step(), Outcome::Continue);
        heights.push(game.run.flyer.y);
    }
    assert_eq!(game.phase, Phase::Ready);
    assert!(heights.iter().any(|&y| y < START_Y - 2.0));
    assert!(heights.iter().any(|&y| y > START_Y + 2.0));
    assert!(game.take_sounds().is_empty());
}

#[test]
fn enter_or_p_on_the_ready_screen_starts_without_a_flap() {
    for start in [Key::Start, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        // The bat keeps bobbing until the first flap.
        for _ in 0..100 {
            game.step();
        }
        assert_eq!(game.run.state, State::Ready);
        assert_eq!(game.phase, Phase::Playing);
        key(&mut game, Key::Flap);
        assert_eq!(game.run.state, State::Flying);
        assert_eq!(game.take_sounds(), ["flap"], "no second start");
    }
    // The pause button does the same.
    let layout = portrait();
    let mut game = game();
    tap(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.run.state, State::Ready);
    assert_eq!(game.take_sounds(), ["start"]);
}

#[test]
fn each_press_is_one_flap() {
    let layout = portrait();
    let mut game = flying();
    game.take_sounds();
    for _ in 0..10 {
        game.step();
    }
    assert!(game.run.flyer.vy > -FLAP_SPEED);
    tap(&mut game, &layout, (20, 300));
    assert_eq!(game.run.flyer.vy, -FLAP_SPEED);
    key(&mut game, Key::Flap);
    assert_eq!(game.take_sounds(), ["flap", "flap"]);
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = flying();
        game.take_sounds();
        key(&mut game, Key::Pause);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        let (run_y, steps) = (game.run.flyer.y, game.steps);
        game.step();
        assert_eq!((game.run.flyer.y, game.steps), (run_y, steps), "frozen");
        tap(&mut game, &layout, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        tap(&mut game, &layout, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Paused);
        // A tap anywhere else, or a flap key, goes on without a flap.
        let vy = game.run.flyer.vy;
        tap(&mut game, &layout, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.run.flyer.vy, vy);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
    }
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut flying(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Flap);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    // Esc does not go on again; it leaves the ready screen alone too.
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Paused);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = flying();
    game.run.score = 9;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (9, true));

    let mut game = flying();
    game.run.score = 3;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (5, false));
}

#[test]
fn passing_a_column_scores_with_a_sound() {
    let mut game = flying();
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.run.score, 1);
    assert_eq!(game.take_sounds(), ["point"]);
}

#[test]
fn beating_the_best_plays_the_sting_once_with_a_banner() {
    let mut game = flying();
    game.run.score = 5;
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.run.score, 6);
    assert_eq!(game.take_sounds(), ["best"]);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("NEW BEST"));
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.take_sounds(), ["point"], "only once a run");
    // No sting without a best to beat.
    let mut game = Game::new(false, 2, 0);
    key(&mut game, Key::Flap);
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.take_sounds(), ["point"]);
}

#[test]
fn a_crash_ends_the_game_and_saves_a_new_best() {
    let mut game = flying();
    game.run.score = 12;
    game.take_sounds();
    assert_eq!(crash(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (12, true));
    assert_eq!(game.take_sounds(), ["hit", "over"]);
}

#[test]
fn a_low_score_keeps_the_best_and_saves_nothing() {
    let mut game = flying();
    game.run.score = 4;
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (5, false));
}

#[test]
fn hitting_a_column_drops_the_bat_before_the_end() {
    let mut game = flying();
    game.run.columns[0] = Column {
        x: FLYER_X - 4.0,
        gap_y: game.run.flyer.y + 80.0,
        gap: START_GAP,
        passed: false,
    };
    game.take_sounds();
    game.step();
    assert_eq!(game.run.state, State::Falling);
    assert_eq!(game.take_sounds(), ["hit"]);
    // Flaps do nothing now.
    key(&mut game, Key::Flap);
    assert!(game.take_sounds().is_empty());
    let mut outcome = Outcome::Continue;
    for _ in 0..200 {
        outcome = game.step();
        if game.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(outcome, Outcome::Continue);
    assert_eq!(game.take_sounds(), ["over"]);
}

#[test]
fn the_game_over_screen_waits_then_goes_back_to_ready() {
    let mut game = flying();
    let seed = game.run.seed;
    game.run.score = 2;
    crash(&mut game);
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step();
    }
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!((game.run.score, game.run.state), (0, State::Ready));
    assert_ne!(game.run.seed, seed, "new columns");
    assert!(!game.new_best);
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = portrait();
    let mut game = flying();
    game.take_sounds();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["point"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let played = [Sound::Flap, Sound::Point, Sound::Hit].map(sound_name);
    let ui = ["start", "pause", "resume", "over", "best"];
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
    // The most frequent sound is the shortest.
    let length = |name: &str| sounds.iter().find(|s| s.0 == name).unwrap().1.len();
    assert!(names.iter().all(|&name| length("flap") <= length(name)));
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
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        assert_eq!(actions, ["pause"], "everything else is the flap button");
        let names: Vec<&str> = layout.stat_boxes.iter().map(|s| s.0).collect();
        assert_eq!(names, ["SCORE", "BEST"]);
    }
    // Upright is taller than wide, and the field fills most of its width.
    let layout = portrait();
    assert!(layout.size.1 > layout.size.0);
    assert!(layout.frame().w * 10 >= layout.size.0 * 9);
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        // The bat is drawn where it is.
        let (x, y) = layout.to_canvas((FLYER_X, game.run.flyer.y));
        assert_eq!(canvas.get(x, y + 1), Some(BAT), "bat body");
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Flap);
        key(&mut game, Key::Sound);
        // Fly a while with columns coming through, wings up and down,
        // drawing every frame (columns enter and leave across the edges).
        for _ in 0..600 {
            if game.run.flyer.y > START_Y {
                key(&mut game, Key::Flap);
            }
            let y = game.run.flyer.y;
            for column in &mut game.run.columns {
                column.gap_y = y;
            }
            game.step();
            game.draw(&mut canvas, &layout);
        }
        assert!(game.run.score > 0);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.banner = Some(("NEW BEST".to_string(), game.steps + 10));
        game.draw(&mut canvas, &layout);
        // Hit near the roof, fall, lie down, game over with a big score.
        game.run.score = 123_456;
        game.run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
        key(&mut game, Key::Flap);
        while game.phase == Phase::Playing {
            game.step();
            game.draw(&mut canvas, &layout);
        }
        assert_eq!(game.phase, Phase::Over);
        assert!(game.new_best);
        game.draw(&mut canvas, &layout);
    }
}
