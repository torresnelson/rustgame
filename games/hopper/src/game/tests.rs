//! Screen and input tests for hopper.

use super::*;
use crate::palette;
use hopper_core::{
    Ground, HOP_STEPS, Hopper, LIFT_ROW, NESTS, PLATFORM_ROW, ROW_POINTS, START_LIVES, START_ROW,
    START_X, ground,
};
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets;

mod kit;

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// Quiet the yard: no carts or engines, and every canal lane one still
/// barge or raft across the start column, so hops straight up are safe.
fn calm(field: &mut Field) {
    for lane in &mut field.lanes {
        match ground(lane.row) {
            Ground::Canal => {
                lane.speed = 0.0;
                lane.offsets = vec![0.0];
                lane.shift = START_X - lane.len / 2.0 + lane.len;
            }
            _ => lane.offsets.clear(),
        }
    }
}

/// A game in play on level 1 in a calm yard, its start sounds taken.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    calm(&mut game.field);
    game.take_sounds();
    game.take_jingles();
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    press(game, layout, FINGER, pos);
    game.handle(Event::Release { id: FINGER }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    widgets::center(button.rect)
}

fn run(game: &mut Game, steps: u64) -> Outcome {
    let mut outcome = Outcome::Continue;
    for _ in 0..steps {
        let out = game.step();
        if out != Outcome::Continue {
            outcome = out;
        }
    }
    outcome
}

/// Step until the frog may hop again (and the hop asked for is done).
fn rest(game: &mut Game) {
    run(game, u64::from(HOP_STEPS) + 1);
}

/// Where the frog is, in cells from the start.
fn moved(game: &Game) -> (i32, i32) {
    let hopper = game.field.hopper;
    let dx = ((hopper.x - START_X) / CELL).round() as i32;
    (dx, hopper.row - START_ROW)
}

#[test]
fn enter_p_a_hop_or_a_tap_starts_with_the_start_sound() {
    for start in [Key::Start, Key::Pause, Key::Up] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.take_jingles(), [Jingle::Start]);
        game.step();
        assert_eq!(game.field.hopper, Hopper::start(), "starting is not a hop");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        run(&mut game, 20);
        let field = layout.field_rect();
        tap(&mut game, &layout, (field.x + 20, field.y + 20));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        game.step();
        assert_eq!(game.field.hopper, Hopper::start());
    }
}

fn center(rect: Rect) -> (i32, i32) {
    widgets::center(rect)
}

#[test]
fn keys_hop_one_cell_each_way() {
    let mut game = playing();
    for (way, cells) in [
        (Key::Up, (0, -1)),
        (Key::Left, (-1, -1)),
        (Key::Right, (0, -1)),
        (Key::Down, (0, 0)),
    ] {
        key(&mut game, way);
        rest(&mut game);
        assert_eq!(moved(&game), cells, "{way:?}");
    }
    assert!(game.take_sounds().contains(&"hop"));
}

#[test]
fn swipes_hop_once_each_whichever_way_they_go() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let start = center(layout.field_rect());
        press(&mut game, &layout, FINGER, start);
        let far = (start.0, start.1 - SWIPE_DISTANCE);
        game.handle(
            Event::Move {
                id: FINGER,
                pos: far,
            },
            &layout,
        );
        let further = (start.0, start.1 - 3 * SWIPE_DISTANCE);
        game.handle(
            Event::Move {
                id: FINGER,
                pos: further,
            },
            &layout,
        );
        game.handle(Event::Release { id: FINGER }, &layout);
        rest(&mut game);
        assert_eq!(moved(&game), (0, -1), "one hop for one swipe");
        for (dx, dy, cells) in [(-30, 4, (-1, -1)), (30, -2, (0, -1)), (0, 40, (0, 0))] {
            press(&mut game, &layout, FINGER, start);
            let pos = (start.0 + dx, start.1 + dy);
            game.handle(Event::Move { id: FINGER, pos }, &layout);
            game.handle(Event::Release { id: FINGER }, &layout);
            rest(&mut game);
            assert_eq!(moved(&game), cells, "swipe ({dx}, {dy})");
        }
        // A short drag is a tap at its start, which is above the frog.
        press(&mut game, &layout, THUMB, start);
        let pos = (start.0 + 5, start.1);
        game.handle(Event::Move { id: THUMB, pos }, &layout);
        game.handle(Event::Release { id: THUMB }, &layout);
        rest(&mut game);
        assert_eq!(moved(&game), (0, -1));
    }
}

#[test]
fn a_tap_hops_towards_the_side_of_the_frog_it_lands_on() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let at = |game: &Game, dx: i32, dy: i32| {
            let (x, y) = game.hopper_pos(&layout);
            (x + dx, y + dy)
        };
        for (dx, dy, cells) in [
            (3, -60, (0, -1)),
            (-50, -10, (-1, -1)),
            (80, 20, (0, -1)),
            (-10, 40, (0, 0)),
        ] {
            let pos = at(&game, dx, dy);
            tap(&mut game, &layout, pos);
            rest(&mut game);
            assert_eq!(moved(&game), cells, "tap ({dx}, {dy})");
        }
    }
}

#[test]
fn the_hop_buttons_hop_on_press_and_the_mouse_works_them_too() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        for (action, cells) in [
            ("up", (0, -1)),
            ("left", (-1, -1)),
            ("right", (0, -1)),
            ("down", (0, 0)),
        ] {
            let pos = button(&layout, action);
            press(&mut game, &layout, PointerId::MouseLeft, pos);
            rest(&mut game);
            let release = Event::Release {
                id: PointerId::MouseLeft,
            };
            game.handle(release, &layout);
            rest(&mut game);
            assert_eq!(moved(&game), cells, "{action}: one hop, none on release");
        }
        // The right mouse button does nothing.
        let pos = button(&layout, "up");
        press(&mut game, &layout, PointerId::MouseRight, pos);
        rest(&mut game);
        assert_eq!(moved(&game), (0, 0));
    }
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        let lanes = game.field.lanes.clone();
        game.step();
        assert_eq!(game.field.lanes, lanes, "frozen");
        // Hops wait for the game to go on.
        key(&mut game, Key::Up);
        run(&mut game, 20);
        press(&mut game, &layout, FINGER, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        rest(&mut game);
        assert_eq!(moved(&game), (0, 0));
        press(&mut game, &layout, FINGER, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Paused);
        // A tap on the field goes on too, once the guard has passed.
        run(&mut game, 20);
        let field = layout.field_rect();
        tap(&mut game, &layout, (field.x + 20, field.y + 20));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
    }
}

#[test]
fn the_pause_box_switches_motion_and_ends_the_game() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        let (_, motion, end) = layout.pause_box();
        run(&mut game, 20);
        press(&mut game, &layout, FINGER, center(motion));
        assert!(game.motion.reduced);
        assert_eq!(key(&mut game, Key::Motion), Outcome::SaveMotion);
        assert!(!game.motion.reduced);
        game.field.score = 900;
        game.handle(
            Event::Press {
                id: FINGER,
                pos: center(end),
            },
            &layout,
        );
        assert_eq!(game.phase, Phase::Over);
        assert_eq!(game.best, 900);
    }
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Ready, "nothing to pause yet");
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert!(game.take_sounds().contains(&"pause"));
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.field.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.field.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

/// Put the frog on still crates in the top canal row under lift `lift`,
/// the lifts parked.
fn under_lift(game: &mut Game, lift: usize) {
    let field = &mut game.field;
    field.lifts.speed = 0.0;
    let x = field.lift_x(lift);
    let lane = field.lanes.iter_mut().find(|l| l.row == 1).unwrap();
    lane.speed = 0.0;
    lane.offsets = vec![0.0];
    lane.shift = x - 30.0 + lane.len;
    field.hopper.row = 1;
    field.hopper.x = x.clamp(10.0, FIELD_W - 10.0);
    field.cooldown = 0;
}

/// The middle lift, whole on the field.
fn lift_on_field(game: &Game) -> usize {
    (0..NESTS)
        .find(|&i| (20.0..FIELD_W - 20.0).contains(&game.field.lift_x(i)))
        .unwrap()
}

#[test]
fn a_nest_pops_its_points_and_a_full_set_shows_the_level() {
    let mut game = playing();
    let lift = lift_on_field(&game);
    under_lift(&mut game, lift);
    key(&mut game, Key::Up);
    game.step();
    assert!(game.field.nests[lift]);
    assert_eq!(game.take_sounds(), ["nest"]);
    let popup = game.popups.live(game.steps).next().expect("a pop-up");
    assert!(popup.text.as_str().starts_with('+'), "{popup:?}");
    assert!(game.nested.is_some());
    // The last nest: the level's banner and the clear jingle.
    game.field.nests = [true; NESTS];
    let lift = lift_on_field(&game);
    game.field.nests[lift] = false;
    calm(&mut game.field);
    under_lift(&mut game, lift);
    run(&mut game, 10);
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.field.level, 2);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("LEVEL 2"));
    assert!(game.take_jingles().contains(&Jingle::Clear));
}

#[test]
fn losses_splash_or_clang_and_the_last_ends_the_game() {
    let mut game = playing();
    // Hop into the lift row away from a nest.
    let lift = lift_on_field(&game);
    under_lift(&mut game, lift);
    game.field.hopper.x += 15.0;
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.field.hopper.row, LIFT_ROW);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("MISSED!"));
    assert_eq!(game.take_sounds(), ["clang"]);
    run(&mut game, u64::from(DEATH_STEPS));
    assert_eq!(game.field.lives, START_LIVES - 1);
    // Into the canal from the signal platform, with the canal emptied.
    for lane in &mut game.field.lanes {
        lane.offsets.clear();
    }
    game.field.hopper.row = PLATFORM_ROW;
    game.field.lives = 1;
    game.field.score = 900;
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.take_sounds(), ["hop", "splash"]);
    let outcome = run(&mut game, u64::from(DEATH_STEPS));
    assert_eq!(outcome, Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    let score = 900 + ROW_POINTS; // the hop into the canal was a new row
    assert_eq!((game.best, game.new_best), (score, true));
    assert_eq!(game.take_sounds(), ["over"]);
    assert_eq!(game.take_jingles(), [Jingle::Over, Jingle::Best]);
}

#[test]
fn a_cart_hit_stops_shakes_and_flashes_the_yard() {
    let mut game = playing();
    let lane = game.field.lanes.iter_mut().find(|l| l.row == 11).unwrap();
    lane.speed = 0.0;
    lane.offsets = vec![0.0];
    lane.shift = START_X - 10.0 + lane.len;
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.take_sounds(), ["hop", "clang"]);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("CLANG!"));
    assert!(game.shake.reach() > 0);
    assert!(game.flash.age(game.steps).is_some());
    // The hit-stop holds the yard.
    let lanes = game.field.lifts.clone();
    game.step();
    assert_eq!(game.field.lifts, lanes);
}

#[test]
fn the_hurry_whistles_once_and_the_music_follows_the_screens() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    calm(&mut game.field);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.field.time_left = HURRY_STEPS + 1;
    run(&mut game, 1);
    assert!(!game.take_sounds().contains(&"hurry"));
    run(&mut game, 2);
    assert_eq!(game.take_sounds(), ["hurry"]);
    assert_eq!(game.cue(), Cue::Hurry);
    run(&mut game, 30);
    assert!(game.take_sounds().is_empty(), "once a crossing");
    key(&mut game, Key::Pause);
    assert_eq!(game.cue(), Cue::Hurry, "paused, the cue holds");
    key(&mut game, Key::Pause);
    game.field.level = 3;
    game.field.time_left = CROSSING_STEPS;
    assert_eq!(game.cue(), Cue::Stage(2));
    game.field.lives = 1;
    game.field.time_left = 1;
    run(&mut game, u64::from(DEATH_STEPS) + 2);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(game.cue(), Cue::Silent);
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.time_left = 1;
    let seed = game.field.seed;
    run(&mut game, u64::from(DEATH_STEPS) + 1);
    assert_eq!(game.phase, Phase::Over);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    run(&mut game, RESTART_STEPS);
    key(&mut game, Key::Up);
    assert_eq!(game.phase, Phase::Playing);
    let field = &game.field;
    assert_eq!((field.score, field.lives, field.level), (0, START_LIVES, 1));
    assert_ne!(field.seed, seed, "a new yard");
}

#[test]
fn a_demo_starts_when_idle_plays_silently_and_any_key_ends_it() {
    let mut game = game();
    run(&mut game, u64::from(ATTRACT_IDLE) + 1);
    assert!(game.demo());
    let start = game.field.hopper;
    run(&mut game, 400);
    assert!(game.take_sounds().is_empty(), "the demo is silent");
    assert_ne!(game.field.hopper, start, "the frog plays");
    assert_eq!(game.best, 500, "never touches the best");
    key(&mut game, Key::Up);
    assert!(!game.demo());
    assert_eq!(game.phase, Phase::Ready, "the key is swallowed");
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
        rects.push(layout.timer);
        for (i, a) in rects.iter().enumerate() {
            assert!(touch::phone::on_canvas(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!touch::phone::overlap(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        for action in ["up", "down", "left", "right", "pause", SOUND] {
            assert!(actions.contains(&action), "no {action} button");
        }
        // The field fills most of the canvas's height or width.
        let field = layout.frame();
        let share = (field.w * field.h) as f32 / (layout.size.0 * layout.size.1) as f32;
        assert!(share > 0.45, "{share}");
    }
    // Upright, the hop buttons sit under the field, up above down.
    let layout = portrait();
    let field = layout.field_rect();
    for action in ["up", "down", "left", "right"] {
        assert!(button(&layout, action).1 > field.y + field.h, "{action}");
    }
    assert!(button(&layout, "up").1 < button(&layout, "left").1);
    assert!(button(&layout, "down").1 > button(&layout, "left").1);
}

#[test]
fn the_gauge_runs_down_and_turns_red() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let bar = layout.timer;
        let count = |canvas: &Canvas, color: sandbox_ui::Rgb| {
            (bar.x..bar.x + bar.w)
                .flat_map(|x| (bar.y..bar.y + bar.h).map(move |y| (x, y)))
                .filter(|&(x, y)| canvas.get(x, y) == Some(color))
                .count()
        };
        use sandbox_ui::pixel::palette::{LEAF, RED};
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let full = count(&canvas, LEAF);
        assert!(full > 0);
        game.field.time_left = CROSSING_STEPS / 5;
        game.draw(&mut canvas, &layout);
        assert_eq!(count(&canvas, LEAF), 0);
        let red = count(&canvas, RED);
        assert!(red > 0 && red < full / 4, "{red} of {full}");
    }
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it does not hop.
        let mut game = playing();
        let hopper = game.field.hopper;
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.take_sounds().is_empty(), "no hop sound");
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["chime"]);
        game.step();
        assert_eq!(game.field.hopper, hopper, "no hop");
        assert_eq!(game.phase, Phase::Playing);
    }
}

/// One screen of the set the kit's checks and the evidence walk.
pub struct Shot {
    pub name: String,
    pub layout: Layout,
    pub canvas: Canvas,
}

/// Every screen in both layouts, drawn for `input` with the text
/// recorded: the title, play, a busy yard, a hop, each loss, a nest
/// filled with its pop-up, a level banner, the hurry, pause, game over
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
        let mut game = Game::new(false, 1, 1_234);
        shot(&mut game, "ready");
        key(&mut game, Key::Start);
        run(&mut game, 150);
        game.field.nests[1] = true;
        shot(&mut game, "playing");
        // Mid-hop on a barge, a nest just filled with its points rising.
        game.field.hopper = Hopper {
            x: game.field.lift_x(1),
            row: 5,
            facing: Dir::Left,
        };
        let lane = game.field.lanes.iter_mut().find(|l| l.row == 5).unwrap();
        lane.shift = game.field.hopper.x - 30.0 + lane.len;
        let x = game.field.lift_x(2).round() as i32;
        game.nest(x, 340, None);
        game.field.cooldown = HOP_STEPS;
        run(&mut game, 4);
        shot(&mut game, "busy");
        game.field.time_left = HURRY_STEPS - 60;
        game.field.cooldown = 0;
        shot(&mut game, "hurry");
        for (cause, row, age) in [
            (Cause::Hit, 9, 8),
            (Cause::Sank, 3, 12),
            (Cause::Missed, LIFT_ROW, 6),
            (Cause::WoundDown, PLATFORM_ROW, 20),
        ] {
            let mut lost = Game::new(false, 1, 1_234);
            key(&mut lost, Key::Start);
            run(&mut lost, 90);
            lost.field.hopper.row = row;
            lost.field.state = State::Dead {
                cause,
                left: DEATH_STEPS - age,
            };
            lost.banner = Some((death_text(cause).to_string(), lost.steps + 40));
            if cause == Cause::Hit {
                lost.shake.kick(HIT_SHAKE);
            }
            shot(&mut lost, &format!("lost-{cause:?}").to_lowercase());
        }
        let mut level = Game::new(false, 2, 1_234);
        key(&mut level, Key::Start);
        run(&mut level, 60);
        level.field.level = 2;
        level.banner = Some(("LEVEL 2".to_string(), level.steps + 60));
        shot(&mut level, "level");
        key(&mut game, Key::Pause);
        shot(&mut game, "paused");
        key(&mut game, Key::Pause);
        game.field.score = 4_321;
        game.field.lives = 1;
        game.field.time_left = 1;
        run(&mut game, u64::from(DEATH_STEPS) + RESTART_STEPS + 2);
        shot(&mut game, "over");
        let mut demo = Game::new(false, 4, 3);
        run(&mut demo, u64::from(ATTRACT_IDLE) + 300);
        shot(&mut demo, "demo");
    }
    shots
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("hopper") else {
        return;
    };
    for shot in screenshot_set(InputKind::Touch) {
        shots.save(&shot.name, &shot.canvas);
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        run(&mut game, 200);
        game.draw(&mut canvas, &layout);
        if game.field.state == State::Alive {
            let (x, y) = game.hopper_pos(&layout);
            let frog = (y - 8..y + 8)
                .flat_map(|y| (x - 8..x + 8).map(move |x| (x, y)))
                .any(|(x, y)| canvas.get(x, y) == Some(palette::SHELL[1]));
            assert!(frog, "the frog");
        }
        // Every frame of each loss, then the end.
        for (cause, row) in [
            (Cause::Sank, 3),
            (Cause::Hit, 9),
            (Cause::Missed, 0),
            (Cause::WoundDown, 7),
            (Cause::Swept, 2),
        ] {
            game.field.hopper.row = row;
            game.field.state = State::Dead {
                cause,
                left: DEATH_STEPS,
            };
            game.field.lives = 2;
            for _ in 0..DEATH_STEPS {
                game.draw(&mut canvas, &layout);
                game.step();
            }
        }
        game.field.score = 123_456;
        game.field.lives = 1;
        game.field.time_left = 1;
        run(&mut game, u64::from(DEATH_STEPS) + 1);
        assert_eq!(game.phase, Phase::Over);
        game.draw(&mut canvas, &layout);
        assert!(game.new_best);
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    let layout = landscape();
    let frame = layout.frame();
    let mut game = playing();
    game.field.lanes.clear();
    let mut blank = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut blank, &layout);
    let mut game = Game::new(false, 5, 0);
    key(&mut game, Key::Start);
    for step in 0..240 {
        game.step();
        game.shake.kick(HIT_SHAKE);
        if step % 10 != 0 {
            continue;
        }
        game.field.hopper.x = if step % 20 == 0 { 2.0 } else { FIELD_W - 2.0 };
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let mut boxes = layout.stat_boxes.iter().map(|&(_, r)| r);
                let changing = contains(frame, (x, y))
                    || contains(layout.timer, (x, y))
                    || boxes.any(|r| contains(r, (x, y)));
                if !changing {
                    assert_eq!(canvas.get(x, y), blank.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn the_frog_turns_to_face_its_hops() {
    use crate::sprites::FROG_TRIM;
    // The eyes sit at the front: the top rows facing up, the bottom
    // facing down, the left facing left.
    let white_rows = |pose: usize| -> Vec<usize> {
        (FROG_TRIM[pose].iter().enumerate())
            .filter(|(_, row)| row.contains('c'))
            .map(|(y, _)| y)
            .collect()
    };
    assert!(white_rows(0).iter().all(|&y| y < 5));
    assert!(white_rows(2).iter().all(|&y| y > 10));
    let left_cols: Vec<usize> = (FROG_TRIM[4].iter())
        .filter_map(|row| row.find('c'))
        .collect();
    assert!(left_cols.iter().all(|&x| x < 5), "{left_cols:?}");
    assert_eq!(
        draw::pose(Dir::Right, false).1,
        sandbox_ui::pixel::Look::FLIP_X
    );
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "HOP TO THE NESTS",
        "A FILL TURNS LIFTS",
        "CARTS KNOCK YOU",
        "RIDE THE CRATES",
        "CROSS THE STEAM YARD",
        "SOUND OFF",
        "LEVEL 12",
        "END GAME",
        "PAUSED",
    ];
    let causes = [
        Cause::Hit,
        Cause::Sank,
        Cause::Swept,
        Cause::Missed,
        Cause::WoundDown,
    ];
    for text in texts.into_iter().chain(causes.map(death_text)) {
        assert!(drawable(text), "{text:?}");
    }
}
