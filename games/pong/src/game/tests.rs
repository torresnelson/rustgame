//! Screen and input tests for the pong port.

use super::*;
use pong_core::{PLAYER_HEIGHT, PLAYER_WIDTH};

fn game() -> Game {
    Game::new(false, 1)
}

fn step(game: &mut Game, events: &[Event]) -> Outcome {
    game.step(events, &Held::default())
}

fn key(key: Key) -> Event {
    Event::Key(key)
}

fn center(r: Rect) -> (i32, i32) {
    (r.x + r.w / 2, r.y + r.h / 2)
}

fn playing(one_player: bool) -> Game {
    let mut game = game();
    let start = if one_player { Key::One } else { Key::Two };
    step(&mut game, &[key(start)]);
    assert_eq!(game.state, State::Playing);
    game
}

#[test]
fn the_menu_chooses_with_keys_and_starts() {
    let mut game = game();
    step(&mut game, &[key(Key::Down)]);
    assert_eq!(game.menu_option, MenuOption::TwoPlayers);
    assert_eq!(game.state, State::Menu);
    step(&mut game, &[key(Key::W)]);
    assert_eq!(game.menu_option, MenuOption::OnePlayer);
    step(&mut game, &[key(Key::S), key(Key::Enter)]);
    assert_eq!(game.state, State::Playing);
    assert!(!game.one_player);
}

#[test]
fn number_keys_start_an_option_directly() {
    assert!(playing(true).one_player);
    assert!(!playing(false).one_player);
}

#[test]
fn hover_selects_and_a_click_or_tap_starts() {
    let two = center(menu_option_rect(MenuOption::TwoPlayers));
    let mut game = game();
    step(&mut game, &[Event::Hover(two)]);
    assert_eq!(
        (game.state, game.menu_option),
        (State::Menu, MenuOption::TwoPlayers)
    );
    step(&mut game, &[Event::Click(two)]);
    assert_eq!(game.state, State::Playing);
    assert!(!game.one_player);

    let mut game = self::game();
    step(&mut game, &[Event::Tap(two)]);
    assert_eq!(game.state, State::Playing);
    assert!(game.touch_seen);
    // A click outside the options does nothing.
    let mut game = self::game();
    step(&mut game, &[Event::Click((10, 10))]);
    assert_eq!(game.state, State::Menu);
}

#[test]
fn menu_options_do_not_overlap() {
    let (one, two) = (
        menu_option_rect(MenuOption::OnePlayer),
        menu_option_rect(MenuOption::TwoPlayers),
    );
    assert!(one.y + one.h <= two.y);
    assert!(two.y + two.h <= HEIGHT);
}

#[test]
fn space_or_the_pause_button_pauses_and_a_tap_continues() {
    let mut game = playing(true);
    step(&mut game, &[key(Key::Space)]);
    assert_eq!(game.state, State::Paused);
    step(&mut game, &[key(Key::Space)]);
    assert_eq!(game.state, State::Playing);

    let pause = center(rect(PAUSE_BUTTON));
    step(&mut game, &[Event::Tap((700, 300))]);
    assert_eq!(game.state, State::Playing);
    step(&mut game, &[Event::Tap(pause)]);
    assert_eq!(game.state, State::Paused);
    let ball = game.ball;
    step(&mut game, &[]);
    assert_eq!(game.ball, ball, "the ball stays still while paused");
    step(&mut game, &[Event::Tap((700, 300))]);
    assert_eq!(game.state, State::Playing);
}

#[test]
fn m_while_paused_goes_back_to_the_menu_and_resets_the_scores() {
    let mut game = playing(true);
    game.player1.score = 4;
    game.player2.match_score = 1;
    step(&mut game, &[key(Key::Space)]);
    step(&mut game, &[key(Key::M)]);
    assert_eq!(game.state, State::Menu);
    assert_eq!((game.player1.score, game.player2.match_score), (0, 0));
}

fn paddle_moves(one_player: bool, held: Held) -> (f32, f32) {
    let mut game = playing(one_player);
    let (y1, y2) = (game.player1.bar.y, game.player2.bar.y);
    game.step(&[], &held);
    (game.player1.bar.y - y1, game.player2.bar.y - y2)
}

#[test]
fn keys_move_the_paddles() {
    let w = Held {
        w: true,
        ..Held::default()
    };
    assert_eq!(paddle_moves(false, w).0, -PADDLE_SPEED);
    let s = Held {
        s: true,
        ..Held::default()
    };
    assert_eq!(paddle_moves(false, s).0, PADDLE_SPEED);
    // With two players the arrows are player 2's.
    let up = Held {
        up: true,
        ..Held::default()
    };
    assert_eq!(paddle_moves(false, up.clone()), (0.0, -PADDLE_SPEED));
    // Alone, they move player 1.
    assert_eq!(paddle_moves(true, up).0, -PADDLE_SPEED);
}

/// A finger in field pixels: where it landed and where it is now.
type Touch = ((i32, i32), (i32, i32));

fn fingers(fingers: &[Touch]) -> Held {
    let at = |(x, y): (i32, i32)| Vec2::new(x as f32, y as f32);
    Held {
        touches: fingers
            .iter()
            .map(|&(start, now)| Finger {
                start: at(start),
                at: at(now),
            })
            .collect(),
        ..Held::default()
    }
}

#[test]
fn alone_a_finger_anywhere_steers_player_one() {
    for x in [5, WIDTH / 2, WIDTH - 5] {
        let up = fingers(&[((x, 100), (x, 100))]);
        assert_eq!(paddle_moves(true, up).0, -PADDLE_SPEED, "at x {x}");
        let down = fingers(&[((x, HEIGHT - 5), (x, HEIGHT - 5))]);
        assert_eq!(paddle_moves(true, down).0, PADDLE_SPEED, "at x {x}");
    }
    // A finger at the paddle's own height holds it still.
    let centre = (Player::left().bar.y + PLAYER_HEIGHT / 2.0) as i32;
    let still = fingers(&[((300, centre), (300, centre))]);
    assert_eq!(paddle_moves(true, still).0, 0.0);
    // A finger that pressed the pause button does not steer.
    let pause = center(rect(PAUSE_BUTTON));
    assert_eq!(paddle_moves(true, fingers(&[(pause, (50, 400))])).0, 0.0);
}

#[test]
fn two_players_steer_their_own_paddles_at_once_by_touch() {
    let both = fingers(&[((100, 300), (100, 20)), ((700, 300), (700, 430))]);
    assert_eq!(paddle_moves(false, both), (-PADDLE_SPEED, PADDLE_SPEED));
    // Player two lifts their finger: player one keeps steering.
    let one = fingers(&[((100, 300), (100, 20))]);
    assert_eq!(paddle_moves(false, one), (-PADDLE_SPEED, 0.0));
    // Player one's finger slides over the net: still player one's.
    let crossed = fingers(&[((100, 300), (600, 430))]);
    assert_eq!(paddle_moves(false, crossed), (PADDLE_SPEED, 0.0));
}

#[test]
fn a_whole_game_is_played_by_touch_alone() {
    let mut game = game();
    let tap = |game: &mut Game, pos| step(game, &[Event::Tap(pos)]);
    tap(&mut game, center(menu_option_rect(MenuOption::TwoPlayers)));
    assert_eq!((game.state, game.one_player), (State::Playing, false));
    tap(&mut game, center(rect(PAUSE_BUTTON)));
    assert_eq!(game.state, State::Paused);
    tap(&mut game, (100, 100));
    assert_eq!(game.state, State::Playing);
    tap(&mut game, center(rect(PAUSE_BUTTON)));
    tap(&mut game, center(MENU_BUTTON));
    assert_eq!(game.state, State::Menu);
    tap(&mut game, center(menu_option_rect(MenuOption::OnePlayer)));
    assert_eq!((game.state, game.one_player), (State::Playing, true));
    game.player1.match_score = TOTAL_MATCHES - 1;
    game.player1.score = 10;
    step(&mut game, &[]);
    assert_eq!(game.state, State::GameOver);
    tap(&mut game, (400, 200));
    assert_eq!(game.state, State::Menu);
}

#[test]
fn the_menu_button_shows_on_the_pause_screen_once_touched() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let mut game = playing(true);
    game.state = State::Paused;
    game.draw(&mut canvas);
    assert_eq!(canvas.get(MENU_BUTTON.x, MENU_BUTTON.y), Some(BLACK));
    game.touch_seen = true;
    game.draw(&mut canvas);
    assert_eq!(canvas.get(MENU_BUTTON.x, MENU_BUTTON.y), Some(FADE_60));
    // Without a touch screen the spot is not a button.
    let mut game = playing(true);
    step(&mut game, &[key(Key::Space)]);
    step(&mut game, &[Event::Click(center(MENU_BUTTON))]);
    assert_eq!(game.state, State::Paused);
}

#[test]
fn portrait_turns_the_field_with_player_one_at_the_bottom() {
    let mut field = Canvas::new(WIDTH, HEIGHT);
    let mut screen = Canvas::new(PORTRAIT.0, PORTRAIT.1);
    let game = playing(false);
    game.draw(&mut field);
    turn_into(&field, &mut screen);
    // Every screen pixel shows the field pixel `portrait_to_field` names.
    for sy in (0..PORTRAIT.1).step_by(7) {
        for sx in (0..PORTRAIT.0).step_by(7) {
            let (fx, fy) = portrait_to_field((sx, sy));
            assert_eq!(screen.get(sx, sy), field.get(fx, fy), "({sx}, {sy})");
        }
    }
    // Player 1 (white, field left) at the bottom, player 2 (blue) at the top.
    let (left, right) = (rect(game.player1.bar), rect(game.player2.bar));
    let bottom = PORTRAIT.1 - 1 - (left.x + 1);
    assert!(bottom > PORTRAIT.1 - PLAYER_WIDTH as i32);
    assert_eq!(screen.get(left.y + 1, bottom), Some(WHITE));
    assert_eq!(
        screen.get(right.y + 1, PORTRAIT.1 - 1 - (right.x + 1)),
        Some(BLUE)
    );
    // The bottom half of the phone is player 1's, the top player 2's, and a
    // finger sliding right moves the paddle down the field (right on screen).
    let (bottom_left, bottom_right) = (portrait_to_field((50, 780)), portrait_to_field((400, 780)));
    assert!(bottom_left.0 < WIDTH / 2 && bottom_right.0 < WIDTH / 2);
    assert!(bottom_right.1 > bottom_left.1);
    assert!(portrait_to_field((200, 10)).0 >= WIDTH / 2);
}

#[test]
fn the_computer_plays_player_two_when_alone() {
    let mut game = playing(true);
    game.ball = Ball::new(Vec2::new(700.0, 40.0), Vec2::new(5.0, 0.0));
    let before = game.player2.bar.y;
    step(&mut game, &[]);
    assert!(game.player2.bar.y < before, "it moves towards the ball");
}

#[test]
fn ten_points_end_a_match_and_three_matches_the_game() {
    let mut game = playing(true);
    game.player1.score = 10;
    step(&mut game, &[]);
    assert_eq!(game.state, State::MatchOver);
    assert_eq!(game.player1.match_score, 1);
    step(&mut game, &[key(Key::Space)]);
    assert_eq!(game.state, State::Playing);

    game.player1.match_score = TOTAL_MATCHES - 1;
    game.player1.score = 10;
    step(&mut game, &[]);
    assert_eq!(game.state, State::GameOver);
    // Enter asks for a rematch.
    step(&mut game, &[key(Key::Enter)]);
    assert_eq!(game.state, State::Playing);
    assert_eq!(game.player1.match_score, 0);

    game.state = State::GameOver;
    step(&mut game, &[Event::Tap((400, 200))]);
    assert_eq!(game.state, State::Menu);
}

#[test]
fn escape_quits_on_the_desktop_only() {
    assert_eq!(step(&mut game(), &[key(Key::Escape)]), Outcome::Quit);
    let mut web = Game::new(true, 1);
    assert_eq!(step(&mut web, &[key(Key::Escape)]), Outcome::Continue);
}

/// Every screen, in every mode, at both blink phases. `label` and
/// `centered` assert that each text is drawable and on screen.
#[test]
fn every_screen_draws_its_texts_on_screen() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    for web in [false, true] {
        for touch_seen in [false, true] {
            for one_player in [false, true] {
                for state in [
                    State::Menu,
                    State::Playing,
                    State::Paused,
                    State::MatchOver,
                    State::GameOver,
                ] {
                    for winner_is_one in [false, true] {
                        for frames in [0, 30] {
                            let mut game = Game::new(web, 1);
                            game.state = state;
                            game.touch_seen = touch_seen;
                            game.one_player = one_player;
                            game.frames = frames;
                            game.player1.score = 10;
                            game.player2.score = 10;
                            game.computer.level = MAX_LEVEL;
                            let winner = if winner_is_one {
                                &mut game.player1
                            } else {
                                &mut game.player2
                            };
                            winner.match_score = TOTAL_MATCHES;
                            game.draw(&mut canvas);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_field_shows_paddles_ball_and_line() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let mut game = playing(true);
    game.ball = Ball::new(Vec2::new(200.0, 300.0), Vec2::new(1.0, 0.0));
    game.draw(&mut canvas);
    assert_eq!(canvas.get(200, 300), Some(RED));
    assert_eq!(canvas.get(WIDTH / 2, HEIGHT - 1), Some(WHITE));
    let (left, right) = (rect(game.player1.bar), rect(game.player2.bar));
    assert_eq!(canvas.get(left.x + 1, left.y + 1), Some(WHITE));
    assert_eq!(canvas.get(right.x + 1, right.y + 1), Some(BLUE));
    // No pause button until the screen is touched.
    let pause = rect(PAUSE_BUTTON);
    assert_eq!(canvas.get(pause.x, pause.y), Some(BLACK));
    game.touch_seen = true;
    game.draw(&mut canvas);
    assert_eq!(canvas.get(pause.x, pause.y), Some(FADE_30));
}

#[test]
fn escape_pauses_a_rally_in_the_browser() {
    let mut web = Game::new(true, 1);
    step(&mut web, &[key(Key::One)]);
    assert_eq!(step(&mut web, &[key(Key::Escape)]), Outcome::Continue);
    assert_eq!(web.state, State::Paused);
    // On the other screens it does nothing.
    web.state = State::Menu;
    step(&mut web, &[key(Key::Escape)]);
    assert_eq!(web.state, State::Menu);
}

#[test]
fn a_game_started_from_the_menu_begins_with_a_fresh_serve() {
    let mut game = playing(true);
    let held = Held {
        w: true,
        ..Held::default()
    };
    for _ in 0..20 {
        game.step(&[], &held);
    }
    step(&mut game, &[key(Key::Space)]);
    step(&mut game, &[key(Key::M)]);
    assert_eq!(game.state, State::Menu);
    step(&mut game, &[key(Key::Two)]);
    assert_eq!(game.ball, Ball::serve(), "the old rally does not go on");
    assert_eq!(game.player1.bar, Player::left().bar);
    assert_eq!(game.player2.bar, Player::right().bar);
}
