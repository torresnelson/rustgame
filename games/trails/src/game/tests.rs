//! Screen, input and touch tests for trails.

use super::*;
use crate::fingers::{HOLD_STEPS, screen_way};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND_MIN, center};
use trails_core::{Direction, Round};

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);

fn game() -> Game {
    Game::new(false, 4, 3)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn steps(game: &mut Game, count: u64) -> Vec<Outcome> {
    (0..count).map(|_| game.step(Held::default())).collect()
}

/// A match under way in mode `menu`, the riders moving.
fn playing(menu: usize) -> Game {
    let mut game = game();
    game.pick(menu);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    steps(&mut game, READY_STEPS);
    game.take_sounds();
    game
}

/// A round where player `loser` is boxed into a corner and crashes on
/// its next move while the other has open space.
fn doomed(loser: usize) -> Round {
    let corner = ((0, 0), Direction::Up);
    let open = ((20, 15), Direction::Down);
    let mut round = if loser == 0 {
        Round::with_riders([corner, open])
    } else {
        Round::with_riders([open, corner])
    };
    round.lay(loser, (1, 0));
    round
}

/// Steps until the round ends, then until the next round or match over.
fn finish_round(game: &mut Game) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for _ in 0..1_000 {
        outcomes.push(game.step(Held::default()));
        if game.ended.is_some() {
            break;
        }
    }
    assert!(game.ended.is_some(), "the round never ended");
    outcomes.extend(steps(game, AFTER_STEPS));
    outcomes
}

#[test]
fn enter_space_or_p_starts_the_picked_mode_with_the_start_sound() {
    for start in [Key::Start, Key::Space, Key::Pause] {
        let mut game = game();
        key(&mut game, Key::Down);
        key(&mut game, Key::S);
        assert_eq!(
            game.duel.computer,
            Some(Level::Hard),
            "the HUD shows the pick"
        );
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.duel.computer, Some(Level::Hard));
        assert_eq!(game.take_sounds(), ["start"]);
    }
    let mut game = game();
    key(&mut game, Key::Up);
    key(&mut game, Key::Start);
    assert!(game.two_players(), "up from the top wraps to 2 PLAYERS");
}

#[test]
fn a_tap_on_a_mode_starts_it() {
    for layout in [landscape(), portrait()] {
        let mut game = game();
        let rect = layout.mode_rect(3);
        let pos = (rect.x + 5, rect.y + 5);
        game.handle(Event::Press { id: FINGER, pos }, &layout);
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.two_players());
        // A tap elsewhere on the ready screen does nothing.
        let mut game = Game::new(false, 1, 0);
        let pos = (layout.board.x + 2, layout.board.y + 2);
        game.handle(Event::Press { id: FINGER, pos }, &layout);
        assert_eq!(game.phase, Phase::Ready);
    }
}

#[test]
fn the_riders_wait_for_go_then_move() {
    let mut game = game();
    key(&mut game, Key::Start);
    let head = game.duel.round.riders[0].head;
    steps(&mut game, READY_STEPS - 1);
    assert_eq!(game.duel.round.ticks, 0);
    steps(&mut game, 20);
    assert_ne!(game.duel.round.riders[0].head, head);
}

#[test]
fn keys_steer_one_rider_alone_and_each_their_own_with_two() {
    let mut game = playing(0);
    key(&mut game, Key::W);
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Up);
    let mut game = playing(0);
    key(&mut game, Key::Down);
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Down);
    let mut two = playing(3);
    key(&mut two, Key::S);
    key(&mut two, Key::Up);
    assert_eq!(two.duel.round.riders[0].next_heading(), Direction::Down);
    assert_eq!(two.duel.round.riders[1].next_heading(), Direction::Up);
}

#[test]
fn boost_keys_follow_the_mode() {
    let alone = playing(0);
    let space = Held {
        space: true,
        ..Held::default()
    };
    assert_eq!(alone.boosts(space), [true, false]);
    let two = playing(3);
    let left = Held {
        left_shift: true,
        ..Held::default()
    };
    let enter = Held {
        enter: true,
        ..Held::default()
    };
    let right = Held {
        right_shift: true,
        ..Held::default()
    };
    assert_eq!(two.boosts(left), [true, false]);
    assert_eq!(two.boosts(enter), [false, true]);
    assert_eq!(two.boosts(right), [false, true]);
    assert_eq!(two.boosts(space), [false, false]);
}

#[test]
fn pause_and_resume_with_their_sounds() {
    let mut game = playing(0);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let ticks = game.duel.round.ticks;
    steps(&mut game, 30);
    assert_eq!(game.duel.round.ticks, ticks, "the clock stops");
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    // The pause buttons too, in both layouts, and a tap goes on.
    for layout in [landscape(), portrait()] {
        for button in layout.buttons.iter().filter(|b| b.action == "pause") {
            let mut game = playing(3);
            let rect = button.rect;
            let pos = (rect.x + rect.w / 2, rect.y + rect.h / 2);
            game.handle(Event::Press { id: FINGER, pos }, &layout);
            assert_eq!(game.phase, Phase::Paused);
            game.handle(
                Event::Press {
                    id: THUMB,
                    pos: (200, 200),
                },
                &layout,
            );
            assert_eq!(game.phase, Phase::Playing);
        }
    }
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    let mut game = playing(0);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, 4, 0);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.phase, Phase::Ready);
    key(&mut web, Key::Start);
    key(&mut web, Key::Escape);
    assert_eq!(web.phase, Phase::Paused);
    assert_eq!(web.take_sounds(), ["start", "pause"]);
    key(&mut web, Key::Escape);
    assert_eq!(web.phase, Phase::Ready, "from the pause, back to the menu");
}

#[test]
fn the_menu_button_goes_back_to_the_ready_screen() {
    let layout = portrait();
    let mut game = playing(2);
    key(&mut game, Key::Pause);
    let menu = layout.menu_rect();
    let pos = (menu.x + 4, menu.y + 4);
    game.handle(Event::Press { id: FINGER, pos }, &layout);
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(game.menu, 2, "the mode stays picked");
}

#[test]
fn rounds_score_and_sound_and_the_next_one_follows() {
    let mut game = playing(3);
    game.duel.round = doomed(1);
    finish_round(&mut game);
    assert_eq!(game.duel.scores, [1, 0]);
    assert_eq!(game.duel.round_number, 2);
    assert!(game.ended.is_none());
    assert_eq!(game.go_step, game.steps + READY_STEPS);
    let sounds = game.take_sounds();
    assert!(sounds.starts_with(&["crash"]), "{sounds:?}");
    assert!(sounds.contains(&"round"));
}

#[test]
fn a_draw_plays_its_own_tune() {
    let mut game = playing(3);
    game.duel.round =
        Round::with_riders([((10, 10), Direction::Right), ((11, 10), Direction::Left)]);
    finish_round(&mut game);
    assert_eq!(game.duel.scores, [0, 0]);
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"draw"), "{sounds:?}");
}

#[test]
fn the_computers_turns_are_silent() {
    let mut game = playing(2);
    for _ in 0..2_000 {
        game.step(Held::default());
        if game.ended.is_some() {
            break;
        }
    }
    assert!(!game.take_sounds().contains(&"turn"));
}

#[test]
fn a_streak_of_rounds_won_is_the_best_and_is_saved_at_the_match_end() {
    let mut game = playing(0);
    let mut outcomes = Vec::new();
    for round in 0..trails_core::WIN_ROUNDS {
        game.duel.round = doomed(1);
        outcomes.extend(finish_round(&mut game));
        assert_eq!(game.streak, round + 1);
    }
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(game.best, 5);
    assert!(game.new_best);
    assert_eq!(outcomes.iter().filter(|&&o| o == Outcome::Save).count(), 1);
    assert!(game.take_sounds().contains(&"match"));
    // A lost round ends the streak.
    let mut game = playing(0);
    game.duel.round = doomed(1);
    finish_round(&mut game);
    game.duel.round = doomed(0);
    finish_round(&mut game);
    assert_eq!(game.streak, 0);
    assert_eq!(game.best, 3, "one round won is no new best over 3");
    assert!(!game.new_best);
}

#[test]
fn quitting_mid_match_keeps_a_new_best() {
    let mut game = Game::new(false, 4, 0);
    key(&mut game, Key::Start);
    steps(&mut game, READY_STEPS);
    game.duel.round = doomed(1);
    finish_round(&mut game);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.new_best && game.best == 1);
    // `main` saves `best` on this quit because `new_best` is set.
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
}

#[test]
fn two_players_set_no_best() {
    let mut game = playing(3);
    game.duel.round = doomed(1);
    finish_round(&mut game);
    assert_eq!((game.streak, game.best), (0, 3));
}

#[test]
fn losing_a_match_to_the_computer_plays_the_sad_tune() {
    let mut game = playing(0);
    game.duel.scores = [0, 4];
    game.duel.round = doomed(0);
    finish_round(&mut game);
    assert_eq!(game.phase, Phase::Over);
    assert!(game.take_sounds().contains(&"over"));
}

#[test]
fn the_match_over_screen_waits_before_a_rematch() {
    let mut game = playing(3);
    game.duel.scores = [4, 0];
    game.duel.round = doomed(1);
    finish_round(&mut game);
    assert_eq!(game.phase, Phase::Over);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over);
    steps(&mut game, RESTART_STEPS);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.duel.scores, [0, 0]);
    assert!(game.two_players(), "a rematch keeps the mode");
}

#[test]
fn the_sound_key_mutes_and_unmutes_with_a_blip() {
    let mut game = game();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["resume"]);
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let at = center(sound.unwrap().rect);
        // On the ready screen the tap mutes without starting a match.
        let mut game = game();
        game.handle(
            Event::Press {
                id: FINGER,
                pos: at,
            },
            &layout,
        );
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play, with two players, it steers and boosts no rider.
        let mut game = playing(3);
        game.handle(
            Event::Press {
                id: FINGER,
                pos: at,
            },
            &layout,
        );
        assert!(!game.sound_on);
        assert_eq!(game.fingers, Fingers::default());
        game.handle(Event::Release { id: FINGER }, &layout);
        game.handle(
            Event::Press {
                id: FINGER,
                pos: at,
            },
            &layout,
        );
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["resume"], "the same blip as the key");
        assert_eq!(game.phase, Phase::Playing);
        // Paused, it does not go on.
        key(&mut game, Key::Pause);
        game.handle(
            Event::Press {
                id: FINGER,
                pos: at,
            },
            &layout,
        );
        assert_eq!(game.phase, Phase::Paused);
    }
}

// Touch: pure mapping first, then fingers in play.

#[test]
fn screen_ways_map_to_the_turned_board_in_portrait() {
    use touch::Swipe;
    let swipes = [Swipe::Up, Swipe::Down, Swipe::Left, Swipe::Right];
    let board = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    for (screen, way) in swipes.into_iter().zip(board) {
        assert_eq!(board_way(screen, false), way);
    }
    // Player one starts at the bottom heading right on the board: up on
    // the screen.
    assert_eq!(board_way(Swipe::Up, true), Direction::Right);
    assert_eq!(board_way(Swipe::Down, true), Direction::Left);
    assert_eq!(board_way(Swipe::Left, true), Direction::Up);
    assert_eq!(board_way(Swipe::Right, true), Direction::Down);
    for portrait in [false, true] {
        for way in board {
            assert_eq!(board_way(screen_way(way, portrait), portrait), way);
        }
    }
}

#[test]
fn each_finger_belongs_to_the_half_it_landed_in() {
    let wide = landscape().size;
    let tall = portrait().size;
    assert_eq!(owner((10, 10), wide, false, true), 0);
    assert_eq!(owner((wide.0 - 10, 10), wide, false, true), 1);
    assert_eq!(owner((10, tall.1 - 10), tall, true, true), 0);
    assert_eq!(owner((tall.0 - 10, 10), tall, true, true), 1);
    // Alone, every finger is player one's.
    assert_eq!(owner((wide.0 - 10, 10), wide, false, false), 0);
    assert_eq!(owner((10, 10), tall, true, false), 0);
}

#[test]
fn a_swipe_turns_towards_it_and_a_reverse_is_ignored() {
    let layout = landscape();
    let mut game = playing(0);
    game.handle(
        Event::Press {
            id: FINGER,
            pos: (300, 200),
        },
        &layout,
    );
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (300, 170),
        },
        &layout,
    );
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Up);
    // Straight down from up is a reverse: ignored.
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (300, 220),
        },
        &layout,
    );
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Up);
    // Left from there re-arms at the last swipe.
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (270, 220),
        },
        &layout,
    );
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Left);
    // In portrait, a swipe up the screen is right on the board, which is
    // where player one already goes: a swipe left (board up) turns.
    let layout = portrait();
    let mut game = playing(0);
    game.handle(
        Event::Press {
            id: FINGER,
            pos: (180, 400),
        },
        &layout,
    );
    game.handle(
        Event::Move {
            id: FINGER,
            pos: (150, 400),
        },
        &layout,
    );
    assert_eq!(game.duel.round.riders[0].next_heading(), Direction::Up);
}

#[test]
fn two_fingers_steer_two_riders_at_once() {
    use touch::Swipe;
    for layout in [landscape(), portrait()] {
        let mut game = playing(3);
        let middle = (layout.size.0 / 2, layout.size.1 / 2);
        // Player one's finger lands in its half, player two's just inside
        // the other half; both are down together.
        let (one, two) = if layout.portrait {
            ((100, middle.1 + 100), (200, middle.1 - 10))
        } else {
            ((100, 200), (middle.0 + 10, 200))
        };
        game.handle(
            Event::Press {
                id: FINGER,
                pos: one,
            },
            &layout,
        );
        game.handle(
            Event::Press {
                id: THUMB,
                pos: two,
            },
            &layout,
        );
        // Board up and down for the two riders (they head right and left).
        let (up, down) = if layout.portrait {
            (Swipe::Left, Swipe::Right)
        } else {
            (Swipe::Up, Swipe::Down)
        };
        let moved = |(x, y): (i32, i32), way: Swipe| match way {
            Swipe::Up => (x, y - 40),
            Swipe::Down => (x, y + 40),
            Swipe::Left => (x - 40, y),
            Swipe::Right => (x + 40, y),
        };
        game.handle(
            Event::Move {
                id: FINGER,
                pos: moved(one, up),
            },
            &layout,
        );
        let two_down = moved(two, down);
        game.handle(
            Event::Move {
                id: THUMB,
                pos: two_down,
            },
            &layout,
        );
        let riders = &game.duel.round.riders;
        assert_eq!(riders[0].next_heading(), Direction::Up, "{layout:?}");
        assert_eq!(riders[1].next_heading(), Direction::Down, "{layout:?}");
        // Player two's finger slides on into player one's half and still
        // steers player two: board left, down the screen in portrait.
        let left = if layout.portrait {
            Swipe::Down
        } else {
            Swipe::Left
        };
        let across = moved(moved(moved(two_down, left), left), left);
        game.handle(
            Event::Move {
                id: THUMB,
                pos: across,
            },
            &layout,
        );
        assert_eq!(
            owner(across, layout.size, layout.portrait, true),
            0,
            "{layout:?}"
        );
        let riders = &game.duel.round.riders;
        assert_eq!(riders[1].next_heading(), Direction::Left, "{layout:?}");
        assert_eq!(riders[0].next_heading(), Direction::Up, "{layout:?}");
    }
}

#[test]
fn a_finger_held_still_boosts_its_own_rider() {
    let layout = landscape();
    let mut game = playing(3);
    game.handle(
        Event::Press {
            id: THUMB,
            pos: (400, 200),
        },
        &layout,
    );
    assert_eq!(game.boosts(Held::default()), [false, false]);
    steps(&mut game, HOLD_STEPS);
    assert_eq!(game.boosts(Held::default()), [false, true]);
    // A swipe starts the wait again; letting go stops it.
    game.handle(
        Event::Move {
            id: THUMB,
            pos: (400, 160),
        },
        &layout,
    );
    assert_eq!(game.boosts(Held::default()), [false, false]);
    steps(&mut game, HOLD_STEPS);
    assert_eq!(game.boosts(Held::default()), [false, true]);
    game.handle(Event::Release { id: THUMB }, &layout);
    assert_eq!(game.boosts(Held::default()), [false, false]);
}

#[test]
fn the_right_mouse_button_does_nothing() {
    let mut game = game();
    let rect = landscape().mode_rect(0);
    let pos = (rect.x + 4, rect.y + 4);
    game.handle(
        Event::Press {
            id: PointerId::MouseRight,
            pos,
        },
        &landscape(),
    );
    assert_eq!(game.phase, Phase::Ready);
}

// Layouts, drawing, art and sound.

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn frame_of(layout: &Layout) -> Rect {
    let b = layout.board;
    Rect::new(b.x - 4, b.y - 4, b.w + 8, b.h + 8)
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let frame = frame_of(&layout);
        assert!(inside(frame, layout.size));
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        match layout.strips {
            None => {
                rects.extend(layout.scores);
                rects.extend(layout.meters);
            }
            Some(strips) => {
                for strip in strips {
                    assert!(inside(strip, layout.size));
                    assert!(!overlaps(strip, frame));
                    let local = Rect::new(0, 0, strip.w, strip.h);
                    let parts = [layout.scores[1], layout.meters[0], STRIP_PAUSE];
                    for part in parts.into_iter().chain([layout.scores[0], STRIP_SOUND]) {
                        assert!(inside(part, (local.w, local.h)));
                    }
                    for piece in [STRIP_PAUSE, STRIP_SOUND] {
                        assert!(!overlaps(layout.scores[0], piece));
                        assert!(!overlaps(layout.meters[0], piece));
                    }
                    assert!(!overlaps(layout.scores[1], STRIP_PAUSE));
                    assert!(!overlaps(STRIP_SOUND, STRIP_PAUSE));
                }
                // A half turn leaves the pause button where it was.
                let p = STRIP_PAUSE;
                assert_eq!((360 - p.x - p.w, STRIP_H - p.y - p.h), (p.x, p.y));
            }
        }
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            assert!(!overlaps(*a, frame), "{a:?} covers the board");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        for i in 0..MODES.len() {
            let rect = layout.mode_rect(i);
            assert!(inside(rect, layout.size) && overlaps(rect, layout.board));
            if i > 0 {
                assert!(!overlaps(rect, layout.mode_rect(i - 1)));
            }
        }
        let menu = layout.menu_rect();
        assert!(menu.y + menu.h <= layout.board.y + layout.board.h);
        let sound: Vec<Rect> = (layout.buttons.iter())
            .filter(|b| b.action == SOUND)
            .map(|b| b.rect)
            .collect();
        assert_eq!(sound.len(), 1, "one sound button");
        assert!(sound[0].w >= SOUND_MIN && sound[0].h >= SOUND_MIN);
    }
    // The board is the grid, turned in portrait.
    assert_eq!(landscape().board.w, COLUMNS * landscape().cell);
    assert_eq!(portrait().board.h, COLUMNS * portrait().cell);
}

/// Every screen of one game: ready, countdown, play with boosts, the
/// round result, pause and match over, in both modes.
fn every_screen(mut each: impl FnMut(&Game, &str)) {
    for menu in [0, 3] {
        let mut game = Game::new(false, 9, 2);
        game.pick(menu);
        each(&game, "ready");
        key(&mut game, Key::Start);
        steps(&mut game, 10);
        each(&game, "round");
        steps(&mut game, READY_STEPS - GO_STEPS_FOR_TESTS);
        each(&game, "go");
        steps(&mut game, 40);
        // Player one turns up and boosts; player two turns down later.
        key(&mut game, Key::W);
        let boost = Held {
            space: true,
            left_shift: true,
            right_shift: true,
            enter: false,
        };
        for _ in 0..30 {
            game.step(boost);
        }
        key(&mut game, Key::Down);
        each(&game, "playing");
        key(&mut game, Key::Sound);
        each(&game, "muted");
        key(&mut game, Key::Sound);
        key(&mut game, Key::Pause);
        each(&game, "paused");
        key(&mut game, Key::Pause);
        // The deciding round: it plays on to a crash.
        game.duel.scores = [4, 4];
        for _ in 0..3_000 {
            game.step(Held::default());
            if game.ended.is_some() {
                break;
            }
        }
        assert!(game.ended.is_some());
        steps(&mut game, 6);
        each(&game, "crash");
        steps(&mut game, 30);
        each(&game, "result");
        steps(&mut game, AFTER_STEPS);
        each(&game, "over");
    }
}

const GO_STEPS_FOR_TESTS: u64 = 15;

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        every_screen(|game, _| game.draw(&mut canvas, &layout));
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("trails") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut count = 0;
        every_screen(|game, screen| {
            let mode = if game.two_players() { "2p" } else { "1p" };
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{mode}-{screen}"), &canvas);
            count += 1;
        });
        // A long round: both riders spiral out, turning left on longer
        // and longer legs.
        let mut game = playing(3);
        let mut leg = [24u64, 24];
        let mut next = [24u64, 24];
        for tick in 0..2_000u64 {
            for player in [0, 1] {
                if tick == next[player] {
                    let way = game.duel.round.riders[player].heading.left();
                    game.duel.turn(player, way);
                    leg[player] += 12;
                    next[player] = tick + leg[player];
                }
            }
            game.step(Held::default());
            if game.ended.is_some() {
                break;
            }
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        shots.save(&format!("{name}-2p-long"), &canvas);
        assert!(count > 0);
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
    assert!(crate::palette::COLOURS.iter().all(|&c| is_master(c)));
    let logo = crate::palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn bikes_face_their_way_and_fit_round_a_cell() {
    use crate::sprites::{BIKE_RIGHT, BIKE_UP};
    let (w, h) = Sprite::new(&BIKE_RIGHT).size();
    assert_eq!(Sprite::new(&BIKE_UP).size(), (h, w), "the same bike turned");
    // A bike is a little longer than a cell and narrower than one.
    let cell = landscape().cell;
    assert!(w <= cell + 4 && h < cell);
    for way in Direction::ALL {
        let art = draw::bike_art(way);
        let (bw, bh) = Sprite::new(art.body).size();
        let (fw, fh) = Sprite::new(art.flames[0]).size();
        // The flame sits behind the bike, the canopy on it.
        let flame = (
            art.flame_at.0 + fw / 2 - bw / 2,
            art.flame_at.1 + fh / 2 - bh / 2,
        );
        let (dx, dy) = way.delta();
        assert!(flame.0 * dx + flame.1 * dy < 0, "{way:?}");
        let (cx, cy) = art.canopy_at;
        assert!(cx >= 0 && cy >= 0 && cx < bw && cy < bh, "{way:?}");
    }
}

/// Riders at the edges heading out, boosting, then crashing: nothing may
/// show outside the board's frame.
#[test]
fn nothing_on_the_board_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let edgy = |crash: bool| {
            let mut game = playing(3);
            game.duel.round = Round::with_riders([
                ((COLUMNS - 1, 0), Direction::Right),
                ((0, ROWS - 1), Direction::Down),
            ]);
            for rider in &mut game.duel.round.riders {
                rider.progress = 900;
                rider.boosting = true;
            }
            if crash {
                game.duel.step([false, false]);
                game.ended = Some((game.duel.round.status, game.steps - 4));
            }
            game
        };
        let mut plain = playing(3);
        plain.duel.round =
            Round::with_riders([((20, 15), Direction::Right), ((20, 17), Direction::Left)]);
        let base = draw(&plain);
        let frame = frame_of(&layout);
        for game in [edgy(false), edgy(true)] {
            let shown = draw(&game);
            for y in 0..layout.size.1 {
                for x in 0..layout.size.0 {
                    let outside = x < frame.x
                        || y < frame.y
                        || x >= frame.x + frame.w
                        || y >= frame.y + frame.h;
                    // The HUD shows the boost (side meters in landscape,
                    // the strips in portrait); leave it out.
                    let hud = match layout.strips {
                        None => layout.meters.iter().any(|m| inside_point(*m, (x, y))),
                        Some(strips) => strips.iter().any(|s| inside_point(*s, (x, y))),
                    };
                    if outside && !hud {
                        assert_eq!(shown.get(x, y), base.get(x, y), "({x}, {y})");
                    }
                }
            }
        }
    }
}

fn inside_point(r: Rect, (x, y): (i32, i32)) -> bool {
    r.x <= x && x < r.x + r.w && r.y <= y && y < r.y + r.h
}

#[test]
fn the_board_turns_in_portrait_with_player_one_at_the_bottom() {
    let layout = portrait();
    let mut game = playing(3);
    game.duel.round = Round::with_riders([((0, 0), Direction::Right), ((39, 29), Direction::Left)]);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    // Board cell (0, 0) shows bottom left, (39, 29) top right.
    let b = layout.board;
    let near = |x: i32, y: i32, colors: crate::palette::Palette| {
        (-6..6).any(|dy| {
            (-6..6).any(|dx| colors.contains(&canvas.get(x + dx, y + dy).unwrap_or((0, 0, 0))))
        })
    };
    assert!(near(b.x + 5, b.y + b.h - 5, crate::palette::BIKE[0]));
    assert!(near(b.x + b.w - 5, b.y + 5, crate::palette::BIKE[1]));
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names = [
        sound_name(Sound::Turn(0)),
        sound_name(Sound::Boost(1)),
        sound_name(Sound::Crash),
        "round",
        "draw",
        "match",
        "over",
        "start",
        "pause",
        "resume",
    ];
    for name in names {
        let (_, samples) = sounds
            .iter()
            .find(|(known, _)| *known == name)
            .unwrap_or_else(|| panic!("no sound called {name}"));
        assert!(samples.iter().any(|s| s.abs() > 0.05), "{name} is silent");
    }
    assert_eq!(sounds.len(), names.len());
}

#[test]
fn every_text_is_in_the_font() {
    for text in [
        "TRAILS",
        "A DUEL OF LIGHT",
        "TAP A MODE OR PRESS ENTER",
        "TURN: ARROWS, WASD, SWIPE",
        "BOOST: SHIFT, SPACE, HOLD",
        "FIRST TO 5 ROUNDS WINS",
        "SWIPE: TURN",
        "HOLD: BOOST",
        "CPU: MEDIUM",
        "AMBER SCORES",
        "YOU SCORE",
        "STREAK 12",
        "ROUND 9",
        "GO!",
        "DRAW",
        "YOU WIN!",
        "CPU WINS",
        "BLUE WINS!",
        "NEW BEST!",
        "BEST STREAK 3",
        "TAP: REMATCH",
        "PAUSED",
        "TAP TO GO ON",
        "1P MEDIUM",
        "2 PLAYERS",
        "5 - 3",
    ] {
        assert!(drawable(text), "{text}");
    }
}
