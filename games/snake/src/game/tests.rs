//! Screen and input tests for snake.

use super::*;
use crate::palette;
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets;

mod kit;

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
    widgets::center(rect)
}

fn press(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id: FINGER, pos }, layout)
}

/// Step `n` times, the outcome of the last step.
fn run(game: &mut Game, n: u32) -> Outcome {
    let mut outcome = Outcome::Continue;
    for _ in 0..n {
        outcome = game.step();
    }
    outcome
}

/// A game that is playing.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    game.take_sounds();
    game
}

/// Step until the game over screen: the outcome of the step that opened it.
fn crash(game: &mut Game) -> Outcome {
    for _ in 0..2_000 {
        let outcome = game.step();
        if game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("never crashed");
}

#[test]
fn enter_space_or_a_tap_starts() {
    let layout = landscape();
    let mut game = game();
    press(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
    assert_eq!(game.take_jingles(), [Jingle::Start]);
    let mut game = Game::new(false, 4, 3);
    key(&mut game, Key::Space);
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
fn the_snake_moves_with_the_clock() {
    let mut game = playing();
    let head = game.snake.head();
    // 60 steps a second: the first move (160 ms) is due on the 10th.
    run(&mut game, 9);
    assert_eq!(game.snake.head(), head);
    run(&mut game, 1);
    assert_eq!(game.snake.head(), (head.0 + 1, head.1));
}

#[test]
fn turns_tick_once_and_only_when_taken() {
    let mut game = playing();
    key(&mut game, Key::Up);
    key(&mut game, Key::Up);
    key(&mut game, Key::Down);
    assert_eq!(
        game.take_sounds(),
        ["turn"],
        "a repeat or a reverse is no turn"
    );
}

#[test]
fn swipes_turn_and_rearm_while_held() {
    let layout = landscape();
    let mut game = playing();
    press(&mut game, &layout, (100, 100));
    let moved = |game: &mut Game, pos| game.handle(Event::Move { id: FINGER, pos }, &layout);
    moved(&mut game, (100, 70));
    assert_eq!(game.snake.next_heading(), Direction::Up);
    moved(&mut game, (70, 70));
    assert_eq!(game.snake.next_heading(), Direction::Left);
    game.handle(Event::Release { id: FINGER }, &layout);
    moved(&mut game, (70, 200));
    assert_eq!(game.snake.next_heading(), Direction::Left);
}

#[test]
fn the_thumb_pad_turns_in_portrait() {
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
    run(&mut game, 100);
    assert_eq!(game.snake.head(), head);
    press(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    key(&mut game, Key::Pause);
    press(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["pause", "resume", "pause", "resume"]);
}

#[test]
fn the_pause_box_ends_the_game_and_switches_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        let (_, motion, end) = layout.pause_box();
        assert_eq!(
            press(&mut game, &layout, widgets::center(motion)),
            Outcome::Motion
        );
        assert!(game.motion.reduced);
        press(&mut game, &layout, widgets::center(end));
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn a_meal_crunches_swells_the_body_and_pleases_the_head() {
    let mut game = playing();
    let (x, y) = game.snake.head();
    game.snake.food = Some((x + 1, y));
    run(&mut game, 10);
    assert_eq!(game.snake.score, 1);
    assert_eq!(game.take_sounds(), ["eat"]);
    assert_eq!(game.meals.front(), Some(&game.moves));
    assert!(game.eaten.is_some());
    // The gulp travels one segment a move and leaves at the tail.
    game.snake.food = None;
    run(&mut game, 10);
    assert_eq!(game.moves - game.meals[0], 1);
    run(&mut game, 60);
    assert!(game.meals.is_empty());
}

#[test]
fn every_tenth_meal_cheers_and_a_new_best_stings_once() {
    let mut game = Game::new(false, 4, 3);
    key(&mut game, Key::Enter);
    game.take_jingles();
    game.take_sounds();
    for meal in 1..=10 {
        // A short snake on the left, the fruit just ahead of it.
        game.snake.body = [(2, meal), (1, meal), (0, meal)].into();
        game.snake.heading = Direction::Right;
        game.snake.food = Some((3, meal));
        let score = game.snake.score;
        while game.snake.score == score {
            game.step();
        }
        let sounds = game.take_sounds();
        if meal == 4 {
            assert_eq!(sounds, ["best"], "the first meal past the best (3)");
            assert_eq!(game.banner.map(|b| b.0), Some("NEW BEST"));
        } else {
            assert_eq!(sounds, ["eat"], "meal {meal}");
        }
    }
    assert_eq!(game.take_jingles(), [Jingle::Best, Jingle::Clear]);
}

#[test]
fn a_crash_freezes_shakes_flashes_then_turns_the_snake_to_stone() {
    let mut game = playing();
    game.snake.food = None;
    while game.crash.is_none() {
        game.step();
    }
    assert_eq!(game.take_sounds(), ["crash"]);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.shake.reach() > 0);
    assert_eq!(game.cue(), Cue::Silent);
    // Frozen, then the stone ripple, then the game over box.
    let at = game.steps;
    while game.phase == Phase::Playing {
        game.step();
    }
    assert_eq!(game.steps - at, u64::from(CRASH_STOP) + STONE_STEPS);
    assert_eq!(game.take_sounds(), ["over"]);
    assert_eq!(game.take_jingles(), [Jingle::Start, Jingle::Over]);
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
    let layout = landscape();
    let mut game = playing();
    game.snake.food = None;
    crash(&mut game);
    key(&mut game, Key::Enter);
    press(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Over);
    run(&mut game, RESTART_STEPS as u32);
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.snake.score, 0);
    assert_eq!(game.snake.status, Status::Running);
    assert!(game.crash.is_none());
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
fn m_and_the_speaker_mute_and_unmute() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    press(&mut game, &layout, button(&layout, SOUND));
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["eat"], "a chime when it comes back");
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

#[test]
fn a_demo_starts_when_idle_plays_silently_and_any_key_ends_it() {
    let mut game = game();
    run(&mut game, ATTRACT_IDLE);
    assert!(game.attract.playing());
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.cue(), Cue::Title);
    run(&mut game, 600);
    assert!(game.snake.score > 0, "the autopilot eats");
    assert!(game.take_sounds().is_empty());
    assert_eq!(game.best, 3, "a demo keeps no best");
    key(&mut game, Key::Up);
    assert_eq!(game.phase, Phase::Ready);
    assert!(!game.attract.playing());
    // The key that ended the demo did not start a game.
    assert!(game.take_jingles().is_empty());
}

#[test]
fn the_music_follows_the_screens() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Enter);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.snake.score = 40;
    assert_eq!(game.cue(), Cue::Hurry, "at the fastest the stage hurries");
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
        let frame = layout.frame();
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
        let (rect, motion, end) = layout.pause_box();
        assert!(inside(rect, layout.size) && !overlaps(motion, end));
    }
}

#[test]
fn the_fruit_is_drawn_once_the_game_starts() {
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(false, 4, 0);
        key(&mut game, Key::Enter);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let food = layout.cell_rect(game.snake.food.unwrap());
        let (x, y) = (food.x + food.w / 2, food.y + food.h / 2);
        let red = crate::palette::APPLE[1];
        assert_eq!(canvas.get(x, y), Some(red), "the apple's red");
    }
}

/// A screen of the screenshot set: its name (`<layout>-<screen>`), the
/// layout it is drawn in and the canvas, its text recorded.
pub struct Shot {
    pub name: String,
    pub layout: Layout,
    pub canvas: Canvas,
}

/// A snake winding round the board, head first.
const WINDING: [Cell; 19] = [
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
];

/// Every screen in both layouts for `input`: the title, play, a long
/// snake just after a meal (and turned on its side), the crash's bump
/// and the turn to stone, a new best, pause, game over, a full board
/// and the demo.
pub fn screenshot_set(input: InputKind) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut shot = |game: &mut Game, screen: &str| {
            game.input = input;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            canvas.record_text(true);
            game.draw(&mut canvas, &layout);
            shots.push(Shot {
                name: format!("{name}-{screen}"),
                layout: layout.clone(),
                canvas,
            });
        };
        shot(&mut game(), "ready");
        let mut game = playing();
        run(&mut game, 40);
        shot(&mut game, "playing");
        // A long snake, a fruit just eaten, the gulp a few segments down.
        let mut long = playing();
        long.snake.body = WINDING.into();
        long.moves = 7;
        long.meals = [4, 7].into();
        long.snake.score = 13;
        long.snake.food = Some((9, 4));
        long.steps = 200;
        long.eaten = Some(((6, 4), 0, 196));
        shot(&mut long, "long");
        long.snake.heading = Direction::Down;
        long.snake.body = long.snake.body.iter().map(|&(x, y)| (y, x)).collect();
        long.snake.food = Some((4, 7));
        long.steps = 400;
        shot(&mut long, "long-down");
        // The crash: the bump at the wall, then halfway to stone.
        let mut hit = playing();
        hit.snake.body = WINDING.into();
        hit.snake.body.push_front((6, 3));
        hit.snake.body.pop_back();
        hit.snake.food = None;
        hit.snake.heading = Direction::Up;
        hit.snake.status = Status::Dead;
        hit.crash = Some((hit.steps, Direction::Up));
        hit.shake.kick(CRASH_SHAKE);
        hit.flash.try_flash(hit.steps + 2);
        // The flash's last, quarter-dithered step: the bump shows through.
        hit.steps += 6;
        shot(&mut hit, "crash");
        hit.steps += u64::from(CRASH_STOP) + STONE_STEPS / 2;
        shot(&mut hit, "stone");
        let mut best = playing();
        best.banner = Some(("NEW BEST", best.steps + BANNER_STEPS));
        shot(&mut best, "best");
        key(&mut game, Key::Pause);
        shot(&mut game, "paused");
        key(&mut game, Key::Pause);
        game.snake.score = 12;
        crash(&mut game);
        shot(&mut game, "over");
        game.snake.status = Status::Won;
        shot(&mut game, "won");
        let mut demo = Game::new(false, 4, 3);
        run(&mut demo, ATTRACT_IDLE + 200);
        shot(&mut demo, "demo");
    }
    shots
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("snake") else {
        return;
    };
    for shot in screenshot_set(InputKind::Touch) {
        shots.save(&shot.name, &shot.canvas);
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    let shots = screenshot_set(InputKind::Keys);
    assert_eq!(shots.len(), 2 * 11);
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
    use crate::sprites::snake::{FACE, HEAD};
    use crate::sprites::{FRUITS, PIECES};
    // The board is unchanged: 20 x 20 cells of 16 or 17 pixels.
    assert_eq!((COLUMNS, ROWS), (20, 20));
    assert_eq!((landscape().cell, portrait().cell), (16, 17));
    for rows in HEAD.iter().flatten().chain(FACE.iter().flatten()) {
        assert_eq!(Sprite::new(rows).size(), (16, 16));
    }
    for (name, scales, light) in PIECES {
        let (w, h) = Sprite::new(scales).size();
        assert_eq!((w, h), Sprite::new(light).size(), "{name}");
        assert!(w <= 14 && h <= 14, "{name}");
    }
    for fruit in FRUITS {
        assert_eq!(sandbox_ui::pixel::Layers::new(&fruit).size(), (12, 12));
    }
}

/// The bends: each corner piece joins the two sides its neighbours are
/// on, and the pieces' edges meet the necks' rows exactly.
#[test]
fn the_body_bends_where_it_turns() {
    use crate::sprites::snake::*;
    let body: VecDeque<Cell> = [(5, 5), (5, 6), (6, 6), (6, 7)].into();
    // (5, 6): head above, tail to the right.
    assert_eq!(draw::piece_rows(&body, 1, false).0, &BEND_UR_SCALES[..]);
    // (6, 6): from the left, on down.
    assert_eq!(draw::piece_rows(&body, 2, false).0, &BEND_DL_SCALES[..]);
    assert_eq!(draw::piece_rows(&body, 3, false).0, &TAIL_U_SCALES[..]);
    let straight: VecDeque<Cell> = [(5, 5), (4, 5), (3, 5), (2, 5)].into();
    assert_eq!(draw::piece_rows(&straight, 1, true).0, &FULL_H_SCALES[..]);
    // Every piece's edge column or row is the neck's.
    let neck: Vec<char> = NECK_H_SCALES
        .iter()
        .map(|r| r.chars().next().unwrap())
        .collect();
    for (rows, x) in [
        (&STRAIGHT_H_SCALES, 0),
        (&BEND_RD_SCALES, 13),
        (&BEND_LU_SCALES, 0),
    ] {
        let edge: Vec<char> = rows.iter().map(|r| r.chars().nth(x).unwrap()).collect();
        assert_eq!(edge, neck);
    }
}

/// A snake along the board's right edge, heading out of it with its
/// tongue out and crashing, the fruit in a corner, a meal's juice: nothing
/// may show outside the board, however the board shakes.
#[test]
fn nothing_on_the_board_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut edgy = playing();
        edgy.snake.body = [(19, 0), (19, 1), (19, 2), (18, 2)].into();
        edgy.snake.heading = Direction::Up;
        edgy.snake.food = Some((0, 19));
        edgy.eaten = Some(((0, 0), 1, edgy.steps));
        edgy.crash = Some((edgy.steps, Direction::Up));
        edgy.shake.kick(CRASH_SHAKE);
        let mut plain = playing();
        plain.snake.food = None;
        plain.snake.body = [(10, 10)].into();
        let (a, b) = (draw(&edgy), draw(&plain));
        let frame = layout.frame();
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
    use crate::sprites::snake::FACE;
    for (i, way) in [
        Direction::Right,
        Direction::Left,
        Direction::Up,
        Direction::Down,
    ]
    .into_iter()
    .enumerate()
    {
        // Both pupils sit on the side of the head it faces.
        let (dx, dy) = way.delta();
        for (y, row) in FACE[i][0].iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == 'a' {
                    let (ex, ey) = (2 * x as i32 - 15, 2 * y as i32 - 15);
                    assert!(ex * dx + ey * dy > 0, "{way:?}");
                }
            }
        }
    }
    let layout = landscape();
    let mut game = playing();
    // Out from under the game over box.
    game.snake.body = [(2, 2), (1, 2)].into();
    game.snake.status = Status::Dead;
    game.crash = Some((0, Direction::Right));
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
        "EAT TO GROW",
        "SWIPE TO TURN",
        "MISS WALLS, TAIL",
        "BOARD FULL!",
        "NEW BEST",
        "END GAME",
        "SOUND OFF",
        "ARROWS:",
        "SWIPE TO",
        "TAP: GO",
        "P: PAUSE",
        "M: SOUND",
    ] {
        assert!(drawable(text), "{text}");
    }
}
