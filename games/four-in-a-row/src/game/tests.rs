//! Screen, input and sound tests for Four in a Row.

use super::*;
use sandbox_ui::widgets::center;

const FINGER: PointerId = PointerId::Touch(1);

fn game() -> Game {
    Game::new(false, 3, [Record::default(); 3])
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id: FINGER, pos }, layout)
}

/// The middle of `column` on the board.
fn column_pos(layout: &Layout, column: usize) -> (i32, i32) {
    let (x, y) = disc_center(layout, column, 2.0);
    (x as i32, y as i32)
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    center(
        layout
            .buttons
            .iter()
            .find(|b| b.action == action)
            .unwrap()
            .rect,
    )
}

/// Steps until no disc is falling and the computer is not about to move;
/// returns the outcomes on the way.
fn settle(game: &mut Game) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for _ in 0..1000 {
        outcomes.push(game.step());
        if game.falling.is_none() && !game.computer_turn() {
            break;
        }
    }
    outcomes
}

/// A game in `mode` (from the menu, by number key).
fn playing(number: Key) -> Game {
    let mut game = game();
    key(&mut game, number);
    assert_eq!(game.screen, Screen::Play);
    game.take_sounds();
    game
}

#[test]
fn the_menu_picks_a_mode_by_key_hover_or_tap() {
    let layout = portrait();
    let mut game = game();
    key(&mut game, Key::Down);
    key(&mut game, Key::Down);
    assert_eq!(game.screen, Screen::Menu { selected: 2 });
    key(&mut game, Key::Up);
    key(&mut game, Key::Up);
    key(&mut game, Key::Up);
    assert_eq!(game.screen, Screen::Menu { selected: 3 }, "wraps around");
    key(&mut game, Key::Enter);
    assert_eq!((game.screen, game.mode), (Screen::Play, Mode::TwoPlayers));
    assert_eq!(game.take_sounds(), ["select"]);

    let mut game = self::game();
    let pos = center(layout.menu_buttons[2]);
    game.handle(Event::Hover(pos), &layout);
    assert_eq!(game.screen, Screen::Menu { selected: 2 });
    tap(&mut game, &layout, pos);
    assert_eq!(game.mode, Mode::Computer(Difficulty::Hard));

    let game = playing(Key::Two);
    assert_eq!(game.mode, Mode::Computer(Difficulty::Medium));
    assert_eq!(game.board.turn(), HUMAN, "the human starts the first game");
}

#[test]
fn the_cursor_moves_with_keys_and_the_mouse_and_drops() {
    let layout = landscape();
    let mut game = playing(Key::Four);
    assert_eq!(game.cursor, 3);
    for _ in 0..5 {
        key(&mut game, Key::Left);
    }
    assert_eq!(game.cursor, 0, "stops at the edge");
    key(&mut game, Key::Right);
    key(&mut game, Key::Enter);
    assert_eq!(game.board.get((1, 0)), Some(Player::One));
    // No drop while the disc is falling.
    key(&mut game, Key::Down);
    assert_eq!(game.board.moves(), &[1]);
    settle(&mut game);
    key(&mut game, Key::Down);
    assert_eq!(game.board.get((1, 1)), Some(Player::Two));
    settle(&mut game);

    game.handle(Event::Hover(column_pos(&layout, 6)), &layout);
    assert_eq!(game.cursor, 6);
    let click = Event::Press {
        id: PointerId::MouseLeft,
        pos: column_pos(&layout, 5),
    };
    game.handle(click, &layout);
    assert_eq!(game.board.get((5, 0)), Some(Player::One));
    // A right click does nothing.
    settle(&mut game);
    let right = Event::Press {
        id: PointerId::MouseRight,
        pos: column_pos(&layout, 4),
    };
    game.handle(right, &layout);
    assert_eq!(game.board.moves().len(), 3);
}

#[test]
fn a_tap_anywhere_in_a_column_drops_there_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(Key::Four);
        let board = layout.board;
        let cell = cell_size(&layout);
        // The cursor row above the board, and the bottom cell.
        tap(&mut game, &layout, (board.x + 2, board.y - cell + 2));
        settle(&mut game);
        let bottom = (board.x + board.w - 2, board.y + board.h - 2);
        tap(&mut game, &layout, bottom);
        settle(&mut game);
        assert_eq!(game.board.moves(), &[0, COLUMNS - 1]);
        // Outside the board: nothing.
        tap(&mut game, &layout, (board.x - 6, board.y + 10));
        assert_eq!(column_at(&layout, (board.x - 1, board.y)), None);
        assert_eq!(column_at(&layout, (board.x, board.y - cell - 1)), None);
        assert_eq!(column_at(&layout, (board.x, board.y + board.h)), None);
        assert_eq!(game.board.moves().len(), 2);
    }
}

#[test]
fn a_disc_falls_then_lands_with_a_knock() {
    let mut game = playing(Key::Four);
    key(&mut game, Key::Enter);
    let falling = game.falling.expect("a falling disc");
    assert_eq!((falling.cell, falling.player), ((3, 0), Player::One));
    assert_eq!(falling.y, -1.0);
    let (mut steps, mut sounds) = (0, Vec::new());
    while game.falling.is_some() {
        assert!(sounds.is_empty(), "no knock before it lands");
        game.step();
        steps += 1;
        sounds.extend(game.take_sounds());
    }
    // From the cursor row to the bottom: 6 rows in about a quarter second.
    assert!((10..=20).contains(&steps), "{steps} steps");
    assert_eq!(sounds, ["drop"]);
}

#[test]
fn the_computer_answers_after_a_pause() {
    let mut game = playing(Key::One);
    key(&mut game, Key::Enter);
    // The human's disc lands in under 20 steps, then the computer waits
    // before its own, and the human cannot drop meanwhile.
    for _ in 0..30 {
        game.step();
    }
    assert!(game.falling.is_none() && game.computer_turn());
    key(&mut game, Key::Enter);
    assert_eq!(game.board.moves().len(), 1, "no instant reply");
    settle(&mut game);
    assert_eq!(game.board.moves().len(), 2);
    assert!(game.human_turn());
}

#[test]
fn the_computer_starts_every_other_game() {
    let mut game = playing(Key::Two);
    assert_eq!(game.board.turn(), HUMAN);
    key(&mut game, Key::New);
    assert_eq!(game.board.turn(), Player::Two);
    assert!(game.computer_turn());
    key(&mut game, Key::Enter);
    assert!(game.board.moves().is_empty(), "not the human's turn");
    settle(&mut game);
    assert_eq!(game.board.moves().len(), 1);
    key(&mut game, Key::New);
    assert_eq!(game.board.turn(), HUMAN);
}

/// Play `columns` in a two player game, each disc landing.
fn two_player(columns: &[usize]) -> Game {
    let mut game = playing(Key::Four);
    for &column in columns {
        game.cursor = column;
        key(&mut game, Key::Enter);
        settle(&mut game);
    }
    game
}

#[test]
fn undo_takes_back_discs_for_two_players_only() {
    let layout = portrait();
    let mut game = two_player(&[0, 1, 0, 1, 0, 1, 0]);
    assert_eq!(game.board.status(), Status::Won(Player::One));
    game.take_sounds();
    key(&mut game, Key::Undo);
    assert_eq!(game.board.status(), Status::Playing);
    assert_eq!(game.board.turn(), Player::One);
    tap(&mut game, &layout, button(&layout, "undo"));
    assert_eq!(game.board.moves(), &[0, 1, 0, 1, 0]);
    assert_eq!(game.take_sounds(), ["select", "select"]);

    let mut game = playing(Key::One);
    key(&mut game, Key::Enter);
    settle(&mut game);
    assert_eq!(game.board.moves().len(), 2);
    key(&mut game, Key::Undo);
    assert_eq!(game.board.moves().len(), 2, "no undo against the computer");
    // Its button is not there either: a tap there does nothing.
    tap(&mut game, &layout, button(&layout, "undo"));
    assert_eq!(game.board.moves().len(), 2);
}

#[test]
fn a_win_sounds_flashes_and_the_next_drop_deals_a_new_board() {
    let mut game = two_player(&[0, 1, 0, 1, 0, 1]);
    game.take_sounds();
    game.cursor = 0;
    key(&mut game, Key::Enter);
    settle(&mut game);
    assert_eq!(game.take_sounds(), ["drop", "win"]);
    assert_eq!(game.board.winning().len(), 4);
    assert_eq!(game.status_text().1, "RED WINS!");
    key(&mut game, Key::Enter);
    assert!(game.board.moves().is_empty());
    assert_eq!(
        game.board.turn(),
        Player::Two,
        "the first player alternates"
    );
    assert_eq!(game.status_text().1, "YELLOW TURN");
}

/// A one player game where the human is about to win at column 3 on the
/// bottom row, against `difficulty`.
fn about_to_win(number: Key) -> Game {
    let mut game = playing(number);
    // Lay the position directly: the human's three, the computer's three
    // stacked out of the way, the human to move.
    let mut board = Board::new(HUMAN);
    for column in [0, 6, 1, 6, 2] {
        board.drop(column).unwrap();
    }
    board.drop(5).unwrap();
    game.board = board;
    assert!(game.human_turn());
    game
}

#[test]
fn winning_and_losing_against_the_computer_save_the_record() {
    let mut game = about_to_win(Key::Three);
    game.cursor = 3;
    assert_eq!(key(&mut game, Key::Enter), Outcome::Save);
    settle(&mut game);
    assert_eq!(game.take_sounds(), ["drop", "win"]);
    assert_eq!(game.status_text().1, "YOU WIN!");
    let won = Record {
        wins: 1,
        losses: 0,
        draws: 0,
    };
    assert_eq!(game.records, [Record::default(), Record::default(), won]);
    assert_eq!(
        four_core::parse_records::<3>(Some(&game.record_text())),
        game.records
    );

    // Now the human plays elsewhere and the computer wins in column 6.
    let mut game = about_to_win(Key::Two);
    let mut board = Board::new(Player::Two);
    for column in [6, 0, 6, 1, 6, 4] {
        board.drop(column).unwrap();
    }
    game.board = board;
    let outcomes = settle(&mut game);
    assert!(outcomes.contains(&Outcome::Save), "{outcomes:?}");
    settle(&mut game);
    assert_eq!(game.board.status(), Status::Won(Player::Two));
    assert_eq!(game.take_sounds(), ["drop", "lose"]);
    assert_eq!(game.status_text().1, "YOU LOSE");
    assert_eq!(game.records[1].losses, 1);
}

#[test]
fn a_draw_is_counted_and_sounds() {
    let mut game = playing(Key::One);
    let mut board = Board::new(HUMAN);
    // The drawn fill from the core tests, all but the last disc.
    let drawn = [
        0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 2, 3, 2, 3, 3, 2, 3, 2, 2, 3, 2, 3, 4, 5, 4, 5, 5, 4,
        5, 4, 4, 5, 4, 5, 6, 6, 6, 6, 6,
    ];
    for column in drawn {
        board.drop(column).unwrap();
    }
    game.board = board;
    assert_eq!(game.board.turn(), Player::Two);
    settle(&mut game);
    settle(&mut game);
    assert_eq!(game.board.status(), Status::Draw);
    assert_eq!(game.take_sounds(), ["drop", "draw"]);
    assert_eq!(game.records[0].draws, 1);
    assert_eq!(game.status_text().1, "DRAW");
}

#[test]
fn new_menu_and_escape_buttons_and_keys() {
    let layout = landscape();
    let mut game = two_player(&[3, 3]);
    tap(&mut game, &layout, button(&layout, "new"));
    assert!(game.board.moves().is_empty());
    tap(&mut game, &layout, button(&layout, "menu"));
    assert_eq!(game.screen, Screen::Menu { selected: 3 });
    key(&mut game, Key::Two);
    key(&mut game, Key::Menu);
    assert_eq!(game.screen, Screen::Menu { selected: 1 });
    key(&mut game, Key::Two);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit, "desktop quits");
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);

    let mut web = Game::new(true, 3, [Record::default(); 3]);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    key(&mut web, Key::One);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.screen, Screen::Menu { selected: 0 }, "browser: menu");
}

#[test]
fn s_and_the_sound_button_mute_and_unmute() {
    let layout = portrait();
    let mut game = game();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["select"], "a blip when turned on");
    key(&mut game, Key::One);
    tap(&mut game, &layout, button(&layout, "sound"));
    assert!(!game.sound_on);
}

/// The board with its cursor row and frame: everything the board draws.
fn board_area(layout: &Layout) -> Rect {
    let (board, cell) = (layout.board, cell_size(layout));
    Rect::new(
        board.x - FRAME,
        board.y - cell,
        board.w + 2 * FRAME,
        board.h + cell + FRAME,
    )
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
        assert_eq!(layout.board.w % COLUMNS as i32, 0);
        assert_eq!(
            layout.board.w / COLUMNS as i32,
            layout.board.h / ROWS as i32
        );
        assert!(cell_size(&layout) >= 40, "big enough to tap");
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend([layout.status_box, layout.record_box, board_area(&layout)]);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        for (i, a) in layout.menu_buttons.iter().enumerate() {
            assert!(inside(*a, layout.size));
            for b in &layout.menu_buttons[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
    }
    // Portrait puts the board above the buttons.
    let portrait = portrait();
    let board = board_area(&portrait);
    assert!(
        portrait
            .buttons
            .iter()
            .all(|b| b.rect.y >= board.y + board.h)
    );
}

#[test]
fn every_screen_draws_in_both_layouts() {
    let records = [
        Record {
            wins: 999,
            losses: 999,
            draws: 999,
        },
        Record::default(),
        Record {
            wins: 12,
            losses: 3,
            draws: 1,
        },
    ];
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        for web in [false, true] {
            let mut game = Game::new(web, 3, records);
            game.draw(&mut canvas, &layout);
            for number in [Key::One, Key::Two, Key::Three, Key::Four] {
                key(&mut game, number);
                game.draw(&mut canvas, &layout);
                key(&mut game, Key::Enter);
                game.step();
                game.draw(&mut canvas, &layout); // falling
                settle(&mut game);
                game.draw(&mut canvas, &layout);
                key(&mut game, Key::Sound);
                game.draw(&mut canvas, &layout); // muted
                key(&mut game, Key::Sound);
                key(&mut game, Key::Menu);
            }
            // Every result, with the winning line flashing on and off.
            let mut game = about_to_win(Key::Three);
            game.web = web;
            game.cursor = 3;
            key(&mut game, Key::Enter);
            for _ in 0..40 {
                game.step();
                game.draw(&mut canvas, &layout);
            }
            for columns in [&[0, 1, 0, 1, 0, 1, 0][..], &[0, 1, 0, 1, 0, 2, 3, 1, 4, 1]] {
                let game = two_player(columns);
                game.draw(&mut canvas, &layout);
            }
            let game = game_with_draw();
            game.draw(&mut canvas, &layout);
        }
    }
}

/// A finished two player game that was drawn.
fn game_with_draw() -> Game {
    let drawn = [
        0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 2, 3, 2, 3, 3, 2, 3, 2, 2, 3, 2, 3, 4, 5, 4, 5, 5, 4,
        5, 4, 4, 5, 4, 5, 6, 6, 6, 6, 6, 6,
    ];
    let game = two_player(&drawn);
    assert_eq!(game.board.status(), Status::Draw);
    game
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    for name in ["drop", "win", "lose", "draw", "select"] {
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
fn every_sprite_has_three_colours_and_clear() {
    for (name, rows) in crate::sprites::ALL {
        let sprite = sandbox_ui::pixel::Sprite::new(rows);
        assert_eq!(sprite.check(), Ok(()), "{name}");
        assert_eq!(sprite.letters(), b"abc", "{name}: three colours");
    }
    // The disc fits its hole, and both are square.
    let disc = sandbox_ui::pixel::Sprite::new(&crate::sprites::DISC).size();
    let hole = sandbox_ui::pixel::Sprite::new(&crate::sprites::FACE).size();
    assert_eq!((disc.0, hole.0), (disc.1, hole.1));
    assert_eq!(disc.0 + 2, hole.0);
    for layout in [landscape(), portrait()] {
        assert!(hole.0 * crate::sprites::ART_SCALE <= cell_size(&layout));
    }
}

#[test]
fn every_colour_is_from_the_master_palette() {
    use sandbox_ui::pixel::palette::is_master;
    for palette in crate::palette::ALL {
        assert!(palette.iter().all(|&c| is_master(c)), "{palette:?}");
    }
    for color in [RED, YELLOW] {
        assert!(is_master(color));
    }
    let logo = crate::palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn every_text_is_in_the_font() {
    use sandbox_ui::pixel::text::drawable;
    let mut texts = vec![
        "FOUR IN A ROW",
        "LINE UP FOUR TO WIN",
        "TAP TO PLAY",
        "1-4 OR CLICK TO PLAY",
        "TAP FOR THE NEXT GAME",
        "ENTER: NEXT GAME",
        "RED WINS!",
        "YELLOW WINS",
        "YOU WIN!",
        "YOU LOSE",
        "THINKING",
    ];
    texts.extend(landscape().help);
    for text in texts {
        assert!(drawable(text), "{text}");
    }
}

/// The board, its frame and the board's shadow on the table.
fn board_and_shadow(layout: &Layout) -> Rect {
    let area = board_area(layout);
    Rect::new(area.x, area.y, area.w + 4, area.h + 4)
}

#[test]
fn nothing_on_the_board_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let empty = playing(Key::Four);
        // Discs in every edge column up to the top row, one landing.
        let mut full = two_player(&[0, 6, 0, 6, 6, 0, 6, 0, 0, 6, 0, 6, 3, 3, 3]);
        full.cursor = 6;
        key(&mut full, Key::Enter);
        settle(&mut full);
        full.step();
        let (a, b) = (draw(&empty), draw(&full));
        // The boxes' texts differ, titles cut into their top edges.
        let titled = |r: Rect| Rect::new(r.x, r.y - 4, r.w, r.h + 4);
        let skip = [
            board_and_shadow(&layout),
            titled(layout.status_box),
            titled(layout.record_box),
        ];
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if skip.iter().any(|&r| contains(r, (x, y))) {
                    continue;
                }
                assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
            }
        }
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("four-in-a-row") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let records = [
            Record {
                wins: 4,
                losses: 2,
                draws: 1,
            },
            Record::default(),
            Record::default(),
        ];
        let mut game = Game::new(false, 1, records);
        shot(&game, "ready");
        key(&mut game, Key::One);
        for column in [3, 2, 4] {
            game.cursor = column;
            key(&mut game, Key::Enter);
            settle(&mut game);
        }
        game.cursor = 4;
        shot(&game, "playing");
        key(&mut game, Key::Enter);
        for _ in 0..4 {
            game.step();
        }
        shot(&game, "falling");
        let mut game = two_player(&[0, 1, 0, 1, 0, 1, 0]);
        shot(&game, "won");
        for _ in 0..FLASH_STEPS {
            game.step();
        }
        shot(&game, "won-flash");
        key(&mut game, Key::Sound);
        shot(&game, "two-players-muted");
        let mut game = about_to_win(Key::Two);
        let mut board = Board::new(Player::Two);
        for column in [6, 0, 6, 1, 6, 4] {
            board.drop(column).unwrap();
        }
        game.board = board;
        settle(&mut game);
        settle(&mut game);
        shot(&game, "lost-banner-opening");
        for _ in 0..10 {
            game.step();
        }
        shot(&game, "lost");
        shot(&game_with_draw(), "draw");
    }
}
