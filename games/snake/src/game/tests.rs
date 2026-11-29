//! Screen and input tests for snake.

use super::*;
use crate::palette;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::{RED, is_master};
use sandbox_ui::pixel::text::drawable;

const FINGER: PointerId = PointerId::Touch(1);

fn game() -> Game {
    Game::new(false, 4, 3)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let rect = layout
        .buttons
        .iter()
        .find(|b| b.action == action)
        .unwrap()
        .rect;
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

fn press(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id: FINGER, pos }, layout)
}

/// A game that is playing, with the clock started at 0.
fn playing() -> Game {
    let mut game = game();
    game.update(0);
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    game
}

#[test]
fn enter_or_a_tap_starts() {
    let layout = landscape();
    let mut game = game();
    press(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(playing().phase, Phase::Playing);
}

#[test]
fn a_turn_on_the_ready_screen_starts_that_way() {
    let mut game = game();
    key(&mut game, Key::Up);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.snake.next_heading(), Direction::Up);
}

#[test]
fn the_snake_steps_with_the_clock() {
    let mut game = playing();
    let head = game.snake.head();
    // 16 ms frames: the first step is due after the 10th.
    for frame in 1..10 {
        game.update(frame * 16);
    }
    assert_eq!(game.snake.head(), head);
    game.update(160);
    assert_eq!(game.snake.head(), (head.0 + 1, head.1));
}

#[test]
fn a_long_stall_catches_up_only_a_little() {
    let mut game = playing();
    let head = game.snake.head();
    game.update(60_000);
    assert_eq!(game.snake.head(), head, "a 100 ms cap is less than a step");
}

#[test]
fn swipes_turn_and_rearm_while_held() {
    let layout = landscape();
    let mut game = playing();
    press(&mut game, &layout, (100, 100));
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (100, 70),
        },
        &layout,
    );
    assert_eq!(game.snake.next_heading(), Direction::Up);
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (70, 70),
        },
        &layout,
    );
    assert_eq!(game.snake.next_heading(), Direction::Left);
    game.handle(Event::Release { id: FINGER }, &layout);
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (70, 200),
        },
        &layout,
    );
    assert_eq!(game.snake.next_heading(), Direction::Left);
}

#[test]
fn thumb_buttons_turn_in_portrait() {
    let layout = portrait();
    let mut game = playing();
    press(&mut game, &layout, button(&layout, "down"));
    assert_eq!(game.snake.next_heading(), Direction::Down);
    press(&mut game, &layout, button(&layout, "left"));
    assert_eq!(game.snake.next_heading(), Direction::Left);
}

#[test]
fn pause_stops_the_clock_and_a_tap_goes_on() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Space);
    assert_eq!(game.phase, Phase::Paused);
    let head = game.snake.head();
    game.update(50);
    game.update(100);
    assert_eq!(game.snake.head(), head);
    press(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    key(&mut game, Key::Pause);
    press(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Playing);
}

fn crash(game: &mut Game) -> Outcome {
    let mut now = 0;
    loop {
        now += 50;
        let outcome = game.update(now);
        if game.phase == Phase::Over {
            return outcome;
        }
        assert!(now < 10_000, "never crashed");
    }
}

#[test]
fn crashing_ends_and_saves_a_new_best() {
    let mut game = playing();
    game.snake.score = 5;
    game.snake.food = None;
    assert_eq!(crash(&mut game), Outcome::Save);
    assert_eq!(game.best, 5);
    assert!(game.new_best);

    let mut game = playing();
    game.snake.food = None;
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.best, 3);
    assert!(!game.new_best);
}

#[test]
fn the_game_over_screen_waits_before_a_restart() {
    let mut game = playing();
    game.snake.food = None;
    crash(&mut game);
    let ended = game.over_ms;
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Over);
    game.update(ended + RESTART_DELAY_MS);
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.snake.score, 0);
    assert_eq!(game.snake.status, Status::Running);
}

#[test]
fn escape_ends_a_game_then_quits_on_the_desktop_only() {
    let mut game = playing();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, 4, 0);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
}

#[test]
fn the_end_button_ends_the_game() {
    let layout = landscape();
    let mut game = playing();
    press(&mut game, &layout, button(&layout, "end"));
    assert_eq!(game.phase, Phase::Over);
}

#[test]
fn the_right_mouse_button_does_nothing() {
    let mut game = game();
    game.handle(
        Event::Press {
            id: PointerId::MouseRight,
            pos: (100, 100),
        },
        &landscape(),
    );
    assert_eq!(game.phase, Phase::Ready);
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
        let board = layout.board_rect();
        let frame = Rect::new(board.x - 4, board.y - 4, board.w + 8, board.h + 8);
        assert!(inside(frame, layout.size));
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            assert!(!overlaps(*a, frame), "{a:?} covers the board");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = game();
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Enter);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.snake.score = 99;
        game.snake.food = None;
        crash(&mut game);
        game.draw(&mut canvas, &layout);
        game.snake.status = Status::Won;
        game.draw(&mut canvas, &layout);
        // The food is drawn red on the board once the game starts.
        let mut game = Game::new(false, 4, 0);
        key(&mut game, Key::Enter);
        game.draw(&mut canvas, &layout);
        let food = layout.cell_rect(game.snake.food.unwrap());
        assert_eq!(
            canvas.get(food.x + food.w / 2, food.y + food.h / 2),
            Some(RED)
        );
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("snake") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        shot(&game(), "ready");
        let mut game = playing();
        game.update(600);
        shot(&game, "playing");
        // A long snake winding round, a fruit just eaten.
        let mut long = playing();
        long.snake.body = [
            (6, 4),
            (5, 4),
            (4, 4),
            (3, 4),
            (3, 5),
            (3, 6),
            (3, 7),
            (4, 7),
            (5, 7),
            (6, 7),
            (7, 7),
            (7, 8),
            (7, 9),
            (7, 10),
            (6, 10),
            (5, 10),
            (4, 10),
            (3, 10),
            (3, 11),
        ]
        .into();
        long.moves = 7;
        long.snake.food = Some((12, 6));
        long.eaten = Some(((6, 4), 0));
        long.now_ms = 120;
        shot(&long, "long");
        long.snake.heading = Direction::Down;
        long.snake.body = long.snake.body.iter().map(|&(x, y)| (y, x)).collect();
        long.now_ms = 1_000;
        shot(&long, "long-down");
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.snake.score = 12;
        crash(&mut game);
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
fn sprites_fit_their_cells() {
    use crate::sprites::{BODY, FRUIT, HEAD_RIGHT, HEAD_UP, TAIL};
    // The board is unchanged: 20 x 20 cells of 16 or 17 pixels.
    assert_eq!((COLUMNS, ROWS), (20, 20));
    assert_eq!((landscape().cell, portrait().cell), (16, 17));
    for rows in [&HEAD_RIGHT[..], &HEAD_UP[..]] {
        assert_eq!(Sprite::new(rows).size(), (16, 16));
    }
    for rows in [&BODY[..], &TAIL[..], &FRUIT[..]] {
        let (w, h) = Sprite::new(rows).size();
        assert!(w < 16 && h < 16);
    }
}

/// A snake along the board's right edge, heading out of it with its
/// tongue out, the fruit in a corner, a sparkle on it: nothing may show
/// outside the board.
#[test]
fn nothing_on_the_board_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let board = layout.board_rect();
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut edgy = playing();
        edgy.snake.body = [(19, 0), (19, 1), (19, 2), (18, 2)].into();
        edgy.snake.heading = Direction::Up;
        edgy.snake.food = Some((0, 19));
        edgy.eaten = Some(((0, 0), 0));
        edgy.now_ms = 0;
        let mut plain = playing();
        plain.snake.food = None;
        plain.snake.body = [(10, 10)].into();
        plain.now_ms = 0;
        let (a, b) = (draw(&edgy), draw(&plain));
        let frame = Rect::new(board.x - 4, board.y - 4, board.w + 8, board.h + 8);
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
fn the_head_faces_its_way_and_crashes_red() {
    for way in [
        Direction::Right,
        Direction::Left,
        Direction::Up,
        Direction::Down,
    ] {
        // Both eyes sit on the side of the head it faces.
        let art = draw::head_art(way);
        let (dx, dy) = way.delta();
        for (x, y) in art.eye_at {
            let (ex, ey) = (x + 2 - 8, y + 2 - 8);
            assert!(ex * dx + ey * dy > 0, "{way:?}");
        }
    }
    let layout = landscape();
    let mut game = playing();
    // Out from under the GAME OVER box.
    game.snake.body = [(2, 2), (1, 2)].into();
    game.snake.status = Status::Dead;
    game.phase = Phase::Over;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let head = layout.cell_rect(game.snake.head());
    let red = (0..16)
        .any(|y| (0..16).any(|x| canvas.get(head.x + x, head.y + y) == Some(palette::HURT[1])));
    assert!(red);
}

#[test]
fn every_text_is_in_the_font() {
    for text in [
        "SNAKE",
        "EAT, GROW, DON'T BITE",
        "TAP OR PRESS ENTER",
        "EAT TO GROW AND SCORE",
        "TURN: ARROWS OR SWIPE",
        "DON'T HIT WALLS OR TAIL",
        "YOU WIN!",
        "GAME OVER",
        "NEW BEST!",
    ] {
        assert!(drawable(text), "{text}");
    }
}
