//! Screen and input tests for lights.

use super::*;
use lights_core::{Board, DARK, press};
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);

fn game() -> Game {
    Game::new(false, 8, 0)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id: FINGER, pos }, layout)
}

fn tap_cell(game: &mut Game, layout: &Layout, row: usize, column: usize) -> Outcome {
    tap(game, layout, center(layout.cell_rect(row, column)))
}

/// One press at the centre solves it.
fn one_move() -> Board {
    let mut board = DARK;
    press(&mut board, 2, 2);
    board
}

fn with_board(board: Board) -> Game {
    let mut game = game();
    game.puzzle = Puzzle::with_board(board).expect("solvable");
    game
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

#[test]
fn a_tap_presses_the_cell_under_it_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        let before = game.puzzle.board;
        tap_cell(&mut game, &layout, 0, 4);
        let mut expected = before;
        press(&mut expected, 0, 4);
        assert_eq!(game.puzzle.board, expected);
        assert_eq!(game.puzzle.moves, 1);
    }
}

#[test]
fn a_tap_in_a_gap_presses_the_nearest_cell() {
    let layout = portrait();
    let cell = layout.cell_rect(1, 1);
    // Just right of and below cell (1, 1), inside the gaps.
    assert_eq!(
        layout.cell_at((cell.x + cell.w + 1, cell.y + 5)),
        Some((1, 1))
    );
    assert_eq!(
        layout.cell_at((cell.x + 5, cell.y + cell.h + 1)),
        Some((1, 1))
    );
    // The board's own border goes to the edge cells.
    let board = layout.board;
    assert_eq!(layout.cell_at((board.x, board.y)), Some((0, 0)));
    let corner = (board.x + board.w - 1, board.y + board.h - 1);
    assert_eq!(layout.cell_at(corner), Some((SIZE - 1, SIZE - 1)));
    assert_eq!(layout.cell_at((board.x - 1, board.y)), None);
}

#[test]
fn every_cell_maps_back_to_itself() {
    for layout in [landscape(), portrait()] {
        for row in 0..SIZE {
            for column in 0..SIZE {
                let rect = layout.cell_rect(row, column);
                for pos in [(rect.x, rect.y), (rect.x + rect.w - 1, rect.y + rect.h - 1)] {
                    assert_eq!(layout.cell_at(pos), Some((row, column)), "{pos:?}");
                }
            }
        }
    }
}

#[test]
fn taps_off_the_board_and_right_clicks_do_nothing() {
    let layout = landscape();
    let mut game = game();
    let before = game.puzzle.clone();
    tap(&mut game, &layout, (420, 230));
    let right = PointerId::MouseRight;
    let pos = center(layout.cell_rect(2, 2));
    game.handle(Event::Press { id: right, pos }, &layout);
    assert_eq!(game.puzzle, before);
}

#[test]
fn keys_move_a_cursor_and_press_under_it() {
    let mut game = game();
    assert!(!game.show_cursor);
    key(&mut game, Key::Up);
    assert!(game.show_cursor);
    assert_eq!(game.cursor, (2, 2), "the first key only shows the cursor");
    for _ in 0..4 {
        key(&mut game, Key::Up);
        key(&mut game, Key::Left);
    }
    assert_eq!(game.cursor, (0, 0), "stops at the edge");
    key(&mut game, Key::Right);
    let mut expected = game.puzzle.board;
    press(&mut expected, 0, 1);
    key(&mut game, Key::Press);
    assert_eq!(game.puzzle.board, expected);
    assert_eq!(game.puzzle.moves, 1);
}

#[test]
fn solving_ends_the_puzzle_and_saves_the_first_best() {
    let layout = landscape();
    let mut game = with_board(one_move());
    tap_cell(&mut game, &layout, 4, 4);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(tap_cell(&mut game, &layout, 4, 4), Outcome::Continue);
    assert_eq!(tap_cell(&mut game, &layout, 2, 2), Outcome::Save);
    assert_eq!(game.phase, Phase::Solved);
    assert_eq!(game.best, 3);
    assert!(game.new_best);
}

#[test]
fn only_fewer_moves_beat_the_best() {
    let layout = landscape();
    let mut game = with_board(one_move());
    game.best = 1;
    assert_eq!(
        tap_cell(&mut game, &layout, 2, 2),
        Outcome::Continue,
        "a tie"
    );
    assert_eq!(game.best, 1);
    assert!(!game.new_best);
    let mut game = with_board(one_move());
    game.best = 5;
    assert_eq!(tap_cell(&mut game, &layout, 2, 2), Outcome::Save);
    assert_eq!(game.best, 1);
}

#[test]
fn a_tap_or_enter_after_solving_deals_a_new_grid() {
    let layout = portrait();
    let mut game = with_board(one_move());
    tap_cell(&mut game, &layout, 2, 2);
    tap_cell(&mut game, &layout, 0, 0);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.puzzle.moves, 0, "the tap deals, it does not press");
    assert!(!game.puzzle.solved());
    let mut game = with_board(one_move());
    tap_cell(&mut game, &layout, 2, 2);
    key(&mut game, Key::Press);
    assert_eq!(game.phase, Phase::Playing);
    assert!(!game.puzzle.solved());
}

#[test]
fn reset_restarts_the_same_grid_and_new_deals_another() {
    let layout = portrait();
    let mut game = game();
    let start = game.puzzle.start;
    tap_cell(&mut game, &layout, 1, 3);
    tap(&mut game, &layout, button(&layout, "reset"));
    assert_eq!(game.puzzle.board, start);
    assert_eq!(game.puzzle.moves, 0);
    key(&mut game, Key::New);
    assert_ne!(game.puzzle.start, start);
    let next = game.puzzle.start;
    tap(&mut game, &layout, button(&layout, "new"));
    assert_ne!(game.puzzle.start, next);
    key(&mut game, Key::Reset);
    assert_eq!(game.puzzle.moves, 0);
}

#[test]
fn escape_quits_on_the_desktop_only() {
    assert_eq!(key(&mut game(), Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, 8, 0);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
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
        rects.extend(layout.stat_boxes);
        rects.push(layout.board);
        let (x, y) = layout.sound_pos;
        rects.push(Rect::new(x, y, 9 * 6, 7));
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        let last = layout.cell_rect(SIZE - 1, SIZE - 1);
        assert!(last.x + last.w + GAP <= layout.board.x + layout.board.w);
        assert!(layout.cell() >= 48, "cells big enough for a finger");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = with_board(one_move());
        game.draw(&mut canvas, &layout);
        // A lamp's glass at its centre: gold when lit, dark when not.
        let glass = |row, column| {
            let (x, y) = center(layout.cell_rect(row, column));
            canvas.get(x + 4, y + 4).unwrap()
        };
        assert!(palette::LIT.contains(&glass(2, 2)), "{:?}", glass(2, 2));
        assert!(palette::UNLIT.contains(&glass(0, 0)), "{:?}", glass(0, 0));
        key(&mut game, Key::Down);
        game.draw(&mut canvas, &layout);
        game.puzzle.moves = 9_999_999;
        game.best = 9_999_999;
        game.draw(&mut canvas, &layout);
        game.puzzle.moves = 0;
        tap_cell(&mut game, &layout, 2, 2);
        assert_eq!(game.phase, Phase::Solved);
        game.draw(&mut canvas, &layout);
        game.new_best = false;
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn a_press_clicks_and_the_last_one_chimes_instead() {
    let layout = landscape();
    let mut game = with_board(one_move());
    game.take_sounds();
    tap_cell(&mut game, &layout, 0, 0);
    assert_eq!(game.take_sounds(), ["press"]);
    tap_cell(&mut game, &layout, 0, 0);
    tap_cell(&mut game, &layout, 2, 2);
    assert_eq!(game.take_sounds(), ["press", "solved"]);
    tap_cell(&mut game, &layout, 2, 2);
    assert_eq!(game.take_sounds(), ["deal"], "the tap after deals");
    key(&mut game, Key::Reset);
    key(&mut game, Key::New);
    assert_eq!(game.take_sounds(), ["deal", "deal"]);
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        game.take_sounds();
        let board = game.puzzle.clone();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.take_sounds().is_empty());
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["deal"], "the same chime as the key");
        assert_eq!(game.puzzle, board, "no move, no new grid");
        // Once solved, the tap mutes without dealing.
        let mut game = with_board(one_move());
        tap_cell(&mut game, &layout, 2, 2);
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Solved);
    }
}

#[test]
fn the_sound_key_mutes_and_chimes_when_turned_back_on() {
    let mut game = game();
    game.take_sounds();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    assert!(game.take_sounds().is_empty());
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["deal"]);
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    for name in ["press", "deal", "solved"] {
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

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("lights") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 12);
        shot(&game, "ready");
        tap_cell(&mut game, &layout, 1, 1);
        key(&mut game, Key::Right);
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        let mut game = with_board(one_move());
        tap_cell(&mut game, &layout, 2, 2);
        shot(&game, "solved");
    }
}

#[test]
fn every_sprite_and_palette_is_well_formed() {
    use sandbox_ui::pixel::palette::is_master;
    for (name, frames) in sprites::all() {
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
        }
    }
    for colors in palette::all() {
        assert!(colors.iter().all(|&c| is_master(c)), "{colors:?}");
    }
    let logo = palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn every_text_is_in_the_font() {
    use sandbox_ui::pixel::text::drawable;
    for layout in [landscape(), portrait()] {
        assert!(layout.help.iter().all(|line| drawable(line)));
    }
    for text in [
        "LIGHTS",
        "SWITCH THEM OFF",
        "ALL DARK!",
        "NEW BEST",
        "SOUND OFF",
    ] {
        assert!(drawable(text), "{text}");
    }
}

#[test]
fn nothing_on_the_board_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        with_board(one_move()).draw(&mut empty, &layout);
        // Every lamp lit, the corners just pressed and glowing.
        let mut game = with_board(one_move());
        game.puzzle.board = [[true; SIZE]; SIZE];
        game.pressed = Some(((0, 0), 0));
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if !contains(layout.board, (x, y)) {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn a_press_flares_its_cross_for_a_moment() {
    let layout = landscape();
    let mut game = game();
    game.update(1_000);
    tap_cell(&mut game, &layout, 2, 2);
    assert!(game.just_toggled((2, 2)) && game.just_toggled((1, 2)));
    assert!(!game.just_toggled((1, 1)));
    game.update(1_000 + TOGGLE_MS);
    assert!(!game.just_toggled((2, 2)));
}
