//! Screen and input tests for crates.

use super::*;

const FINGER: PointerId = PointerId::Touch(1);

fn game() -> Game {
    Game::new(false, None)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn press(game: &mut Game, pos: (i32, i32), layout: &Layout) -> Outcome {
    game.handle(Event::Press { id: FINGER, pos }, layout)
}

fn drag(game: &mut Game, pos: (i32, i32), layout: &Layout) -> Outcome {
    game.handle(Event::Move { id: FINGER, pos }, layout)
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let found = layout.buttons.iter().chain(&layout.dpad);
    center(found.clone().find(|b| b.action == action).unwrap().rect)
}

/// Solve the first level ("FIRST PUSH": three steps right).
fn solve_first(game: &mut Game) -> Outcome {
    key(game, Key::Right);
    key(game, Key::Right);
    key(game, Key::Right)
}

#[test]
fn a_new_game_starts_on_the_first_level_not_solved() {
    assert_eq!(game().index, 0);
    let game = Game::new(false, Some("3 12 0 40"));
    assert_eq!(game.index, 2);
    assert_eq!(game.bests[..4], [3, 12, 0, 40]);
    let all = vec!["9"; game.levels.len()].join(" ");
    let done = Game::new(false, Some(&all));
    assert_eq!(
        done.index,
        done.levels.len() - 1,
        "all solved: the last one"
    );
}

#[test]
fn keys_move_undo_and_restart() {
    let mut game = game();
    key(&mut game, Key::Right);
    key(&mut game, Key::Right);
    assert_eq!((game.puzzle.moves, game.puzzle.pushes), (2, 1));
    key(&mut game, Key::Undo);
    key(&mut game, Key::Undo);
    let start = Puzzle::new(game.levels[0].clone());
    assert_eq!(game.puzzle.worker, start.worker);
    assert_eq!(game.puzzle.crates(), start.crates());
    assert_eq!((game.puzzle.moves, game.puzzle.pushes), (0, 0));
    key(&mut game, Key::Right);
    key(&mut game, Key::Restart);
    assert_eq!(game.puzzle.moves, 0);
    assert_eq!(game.puzzle.worker, start.worker);
}

#[test]
fn solving_saves_only_fewer_moves_and_goes_on_to_the_next_level() {
    let mut game = game();
    assert_eq!(solve_first(&mut game), Outcome::Save);
    assert!(game.new_best);
    assert_eq!(game.bests[0], 3);
    assert!(game.unlocked(1));
    assert!(!game.unlocked(2));
    key(&mut game, Key::Right);
    assert_eq!(game.puzzle.moves, 3, "no moves once solved");
    key(&mut game, Key::Next);
    assert_eq!(game.index, 1);

    // The same level again in more moves keeps the old best.
    let mut game = Game::new(false, Some("3"));
    key(&mut game, Key::Right);
    key(&mut game, Key::Left);
    assert_eq!(solve_first(&mut game), Outcome::Continue);
    assert!(!game.new_best);
    assert_eq!(game.bests[0], 3);
    key(&mut game, Key::Enter);
    assert_eq!(game.index, 1);
}

#[test]
fn next_skips_only_to_unlocked_levels() {
    let mut game = game();
    key(&mut game, Key::Next);
    assert_eq!(game.index, 0, "level 2 is locked");
    let mut game = Game::new(false, Some("3 12"));
    assert_eq!(game.index, 2);
    key(&mut game, Key::Next);
    assert_eq!(game.index, 2, "level 4 is locked");
}

#[test]
fn undo_after_solving_takes_the_last_move_back() {
    let mut game = game();
    solve_first(&mut game);
    key(&mut game, Key::Undo);
    assert!(!game.puzzle.solved());
    assert_eq!(game.puzzle.moves, 2);
    assert_eq!(game.bests[0], 3, "the record stays");
}

#[test]
fn a_tap_after_solving_goes_to_the_next_level() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        solve_first(&mut game);
        press(&mut game, center(layout.board_area), &layout);
        assert_eq!(game.index, 1);
        assert!(!game.puzzle.solved());
    }
}

#[test]
fn swipes_move_and_keep_walking_while_dragged() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        let start = center(layout.board_area);
        press(&mut game, start, &layout);
        drag(&mut game, (start.0 + 10, start.1 + 3), &layout);
        assert_eq!(game.puzzle.moves, 0, "too short");
        drag(&mut game, (start.0 + SWIPE_DISTANCE, start.1), &layout);
        assert_eq!(game.puzzle.moves, 1);
        drag(&mut game, (start.0 + SWIPE_DISTANCE + 5, start.1), &layout);
        assert_eq!(
            game.puzzle.moves, 1,
            "the next step needs another swipe length"
        );
        drag(&mut game, (start.0 + 2 * SWIPE_DISTANCE, start.1), &layout);
        assert_eq!(game.puzzle.moves, 2);
        assert_eq!(game.puzzle.pushes, 1);
        game.handle(Event::Release { id: FINGER }, &layout);
        drag(&mut game, (start.0 + 9 * SWIPE_DISTANCE, start.1), &layout);
        assert_eq!(game.puzzle.moves, 2, "released");
    }
}

#[test]
fn a_held_dpad_button_steps_then_repeats() {
    let layout = portrait();
    // Level 2 ("AROUND") has room to walk up.
    let mut game = Game::new(false, Some("3"));
    assert_eq!(game.index, 1);
    game.update(1000);
    press(&mut game, button(&layout, "up"), &layout);
    assert_eq!(game.puzzle.moves, 1, "one step on the press");
    game.update(1000 + REPEAT_DELAY_MS - 1);
    assert_eq!(game.puzzle.moves, 1);
    game.update(1000 + REPEAT_DELAY_MS + REPEAT_MS);
    assert_eq!(
        game.puzzle.moves, 2,
        "then repeats; up is a wall after one more"
    );
    press(&mut game, button(&layout, "right"), &layout);
    game.update(1000 + 2 * REPEAT_DELAY_MS + 2 * REPEAT_MS);
    assert_eq!(game.puzzle.worker, (4, 1), "walked right while held");
    game.handle(Event::Release { id: FINGER }, &layout);
    let moves = game.puzzle.moves;
    game.update(10_000);
    assert_eq!(game.puzzle.moves, moves, "released");
    assert!(landscape().dpad.is_empty(), "no d-pad held sideways");
}

#[test]
fn buttons_undo_restart_and_open_the_levels() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        key(&mut game, Key::Right);
        key(&mut game, Key::Right);
        press(&mut game, button(&layout, "undo"), &layout);
        assert_eq!(game.puzzle.moves, 1);
        press(&mut game, button(&layout, "restart"), &layout);
        assert_eq!(game.puzzle.moves, 0);
        press(&mut game, button(&layout, "levels"), &layout);
        assert_eq!(game.screen, Screen::Levels { selected: 0 });
    }
}

#[test]
fn escape_quits_on_the_desktop_and_opens_the_levels_in_the_browser() {
    assert_eq!(key(&mut game(), Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, None);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.screen, Screen::Levels { selected: 0 });
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.screen, Screen::Play, "and back");
    let mut desktop = game();
    key(&mut desktop, Key::Levels);
    assert_eq!(key(&mut desktop, Key::Escape), Outcome::Quit);
}

#[test]
fn the_level_select_picks_only_unlocked_levels() {
    let layout = landscape();
    let mut game = Game::new(false, Some("3 12"));
    key(&mut game, Key::Levels);
    assert_eq!(game.screen, Screen::Levels { selected: 2 });
    key(&mut game, Key::Right);
    key(&mut game, Key::Enter);
    assert_eq!(
        game.screen,
        Screen::Levels { selected: 3 },
        "level 4 is locked"
    );
    key(&mut game, Key::Up);
    assert_eq!(game.screen, Screen::Levels { selected: 3 }, "top row");
    key(&mut game, Key::Down);
    assert_eq!(game.screen, Screen::Levels { selected: 8 });
    let count = game.levels.len();
    press(&mut game, center(level_rect(&layout, count, 1)), &layout);
    assert_eq!((game.screen, game.index), (Screen::Play, 1));
    key(&mut game, Key::Levels);
    key(&mut game, Key::Left);
    key(&mut game, Key::Enter);
    assert_eq!((game.screen, game.index), (Screen::Play, 0));
}

#[test]
fn picking_the_level_in_play_goes_on_where_it_was() {
    let mut game = game();
    key(&mut game, Key::Right);
    key(&mut game, Key::Levels);
    key(&mut game, Key::Enter);
    assert_eq!(game.screen, Screen::Play);
    assert_eq!(game.puzzle.moves, 1);
}

#[test]
fn the_last_level_solved_goes_to_the_level_select() {
    let mut game = game();
    let last = game.levels.len() - 1;
    game.bests[last - 1] = 1;
    key(&mut game, Key::Levels);
    game.screen = Screen::Levels { selected: last };
    key(&mut game, Key::Enter);
    assert_eq!(game.index, last);
    // Put every crate on a goal by hand.
    let mut level = game.levels[last].clone();
    level.crates = level.goals();
    game.puzzle = Puzzle::new(level);
    assert!(game.puzzle.solved());
    key(&mut game, Key::Next);
    assert_eq!(game.screen, Screen::Levels { selected: last });
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Step,
        Sound::Push,
        Sound::OnGoal,
        Sound::Bump,
        Sound::Undo,
        Sound::Solved,
    ];
    for name in table.map(sound_name) {
        assert!(names.contains(&name), "no sound called {name}");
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
fn moves_make_their_sounds() {
    let mut game = game();
    key(&mut game, Key::Up);
    key(&mut game, Key::Right);
    key(&mut game, Key::Right);
    key(&mut game, Key::Undo);
    key(&mut game, Key::Right);
    key(&mut game, Key::Right);
    assert_eq!(
        game.take_sounds(),
        ["bump", "step", "push", "undo", "push", "solved"]
    );
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = game();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["goal"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    let levels = crates_core::levels();
    for layout in [landscape(), portrait()] {
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.dpad.iter().map(|b| b.rect));
        rects.extend(layout.stat_boxes);
        rects.push(layout.board_area);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let boxes: Vec<Rect> = (0..levels.len())
            .map(|i| level_rect(&layout, levels.len(), i))
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            assert!(a.w >= 60 && a.h >= 50, "level boxes big enough to tap");
            for b in &boxes[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        for level in &levels {
            let (cell, _) = board_geometry(&layout, level);
            assert!(cell >= 32, "{} has {cell} px cells", level.name);
        }
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for web in [false, true] {
        for layout in [landscape(), portrait()] {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let mut game = Game::new(web, Some("3 12 0 0"));
            for index in 0..game.levels.len() {
                game.bests[index] = 999;
                game.start(index);
                game.draw(&mut canvas, &layout);
                assert_ne!(canvas.get(1, 1), None);
            }
            // Solved, with a new best and without, on the first and last.
            let mut game = Game::new(web, None);
            solve_first(&mut game);
            game.draw(&mut canvas, &layout);
            game.new_best = false;
            game.draw(&mut canvas, &layout);
            let last = game.levels.len() - 1;
            let mut level = game.levels[last].clone();
            level.crates = level.goals();
            game.index = last;
            game.puzzle = Puzzle::new(level);
            game.draw(&mut canvas, &layout);
            // The level select, locked and solved boxes, every selection.
            for selected in 0..game.levels.len() {
                game.screen = Screen::Levels { selected };
                game.draw(&mut canvas, &layout);
            }
            game.sound_on = false;
            game.draw(&mut canvas, &layout);
        }
    }
}

#[test]
fn the_worker_and_crates_are_drawn_where_they_are() {
    let layout = landscape();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let game = game();
    game.draw(&mut canvas, &layout);
    let level = &game.puzzle.level;
    let crate_cell = cell_rect(&layout, level, level.crates[0]);
    let (x, y) = center(crate_cell);
    assert_eq!(canvas.get(crate_cell.x + 2, y), Some(WOOD_EDGE));
    assert_ne!(canvas.get(x, y), Some(FLOOR));
    let wall = cell_rect(&layout, level, (0, 1));
    assert!(matches!(
        canvas.get(wall.x + 2, wall.y + 2),
        Some(BRICK | MORTAR)
    ));
}
