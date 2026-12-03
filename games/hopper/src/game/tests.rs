//! Screen and input tests for hopper.

use super::*;
use crate::palette;
use hopper_core::{GOAL_ROW, Hopper, START_LIVES, START_ROW, START_X};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{RED, SOUND_MIN};

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play on level 1, with nothing on the road and its start
/// sound taken.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    for lane in &mut game.field.lanes {
        if !lane.kind.floats() {
            lane.offsets.clear();
        }
    }
    game.take_sounds();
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
    center(button.rect)
}

/// Step until the hopper may hop again (and the hop asked for is done).
fn rest(game: &mut Game) {
    for _ in 0..=HOP_STEPS {
        game.step();
    }
}

/// Where the hopper is, in cells from the start.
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
        game.step();
        assert_eq!(game.field.hopper, Hopper::start(), "starting is not a hop");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        tap(&mut game, &layout, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        game.step();
        assert_eq!(game.field.hopper, Hopper::start());
    }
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
        // A short drag is a tap at its start, which is above the hopper.
        press(&mut game, &layout, THUMB, start);
        let pos = (start.0 + 5, start.1);
        game.handle(Event::Move { id: THUMB, pos }, &layout);
        game.handle(Event::Release { id: THUMB }, &layout);
        rest(&mut game);
        assert_eq!(moved(&game), (0, -1));
    }
}

#[test]
fn a_tap_hops_towards_the_side_of_the_hopper_it_lands_on() {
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
            press(
                &mut game,
                &layout,
                PointerId::MouseLeft,
                button(&layout, action),
            );
            rest(&mut game);
            game.handle(
                Event::Release {
                    id: PointerId::MouseLeft,
                },
                &layout,
            );
            rest(&mut game);
            assert_eq!(moved(&game), cells, "{action}: one hop, none on release");
        }
        // The right mouse button does nothing.
        press(
            &mut game,
            &layout,
            PointerId::MouseRight,
            button(&layout, "up"),
        );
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
        press(&mut game, &layout, FINGER, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        rest(&mut game);
        assert_eq!(moved(&game), (0, 0));
        press(&mut game, &layout, FINGER, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Paused);
        // A tap on the field goes on too.
        tap(&mut game, &layout, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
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

/// Put the hopper on the last river row under slot `slot`, a still log
/// under it.
fn under_slot(game: &mut Game, slot: usize) {
    let lane = game.field.lanes.iter_mut().find(|l| l.row == 1).unwrap();
    lane.speed = 0.0;
    lane.offsets = vec![0.0];
    lane.shift = goal_x(slot) - 30.0 + lane.len;
    game.field.hopper.row = 1;
    game.field.hopper.x = goal_x(slot);
    game.field.cooldown = 0;
}

#[test]
fn a_goal_and_a_full_bank_show_banners_and_sounds() {
    let mut game = playing();
    under_slot(&mut game, 0);
    key(&mut game, Key::Up);
    game.step();
    let text = game.banner.as_ref().unwrap().0.clone();
    assert!(text.starts_with("HOME +"), "{text}");
    assert_eq!(game.take_sounds(), ["goal"]);
    game.field.slots = [true, true, true, true, false];
    under_slot(&mut game, 4);
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.field.level, 2);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("LEVEL 2"));
    assert_eq!(game.take_sounds(), ["level"]);
}

#[test]
fn deaths_splash_or_squash_and_the_last_ends_the_game() {
    let mut game = playing();
    // Hop into the hedge.
    under_slot(&mut game, 0);
    game.field.hopper.x += 15.0;
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.field.hopper.row, GOAL_ROW);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("BONK!"));
    assert_eq!(game.take_sounds(), ["squash"]);
    for _ in 0..DEATH_STEPS {
        game.step();
    }
    assert_eq!(game.field.lives, START_LIVES - 1);
    // Into the water from the safe strip, with the river emptied.
    for lane in &mut game.field.lanes {
        lane.offsets.clear();
    }
    game.field.hopper.row = hopper_core::SAFE_ROW;
    game.field.lives = 1;
    game.field.score = 900;
    key(&mut game, Key::Up);
    game.step();
    assert_eq!(game.take_sounds(), ["hop", "splash"]);
    let mut outcome = Outcome::Continue;
    for _ in 0..DEATH_STEPS {
        outcome = game.step();
    }
    assert_eq!(outcome, Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    let score = 900 + hopper_core::ROW_POINTS; // the hop into the river was a new row
    assert_eq!((game.best, game.new_best), (score, true));
    assert_eq!(game.take_sounds(), ["over"]);
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.field.lives = 1;
    game.field.time_left = 1;
    let seed = game.field.seed;
    for _ in 0..=DEATH_STEPS {
        game.step();
    }
    assert_eq!(game.phase, Phase::Over);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step();
    }
    key(&mut game, Key::Up);
    assert_eq!(game.phase, Phase::Playing);
    let field = &game.field;
    assert_eq!((field.score, field.lives, field.level), (0, START_LIVES, 1));
    assert_ne!(field.seed, seed, "new lanes");
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    sandbox_ui::widgets::contains(rect, (x, y))
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(frame);
        rects.push(layout.timer);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        for action in ["up", "down", "left", "right", "pause"] {
            assert!(actions.contains(&action), "no {action} button");
        }
        let sound = layout.buttons.iter().find(|b| b.action == SOUND).unwrap();
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
        // Thumb-sized hop buttons.
        for button in &layout.buttons {
            if button.action != "pause" && button.action != SOUND {
                assert!(button.rect.w >= 80 && button.rect.h >= 68, "{button:?}");
            }
        }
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
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        for _ in 0..200 {
            game.step();
        }
        game.draw(&mut canvas, &layout);
        let (x, y) = game.hopper_pos(&layout);
        assert_eq!(canvas.get(x, y), Some(palette::HOPPER[1]), "the hopper");
        // Mid-hop, a goal filled, low on time, the sound off.
        game.field.slots[2] = true;
        game.field.time_left = 100;
        key(&mut game, Key::Up);
        game.step();
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        // Every frame of a splash and of a splat, then the end.
        for (cause, row) in [(Cause::Drowned, 3), (Cause::Hit, 9)] {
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
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.field.score = 123_456;
        game.field.lives = 1;
        game.field.time_left = 1;
        for _ in 0..=DEATH_STEPS {
            game.step();
        }
        assert_eq!(game.phase, Phase::Over);
        game.draw(&mut canvas, &layout);
        assert!(game.new_best);
    }
}

#[test]
fn lanes_draw_only_inside_the_field_frame() {
    let layout = landscape();
    let field = layout.field_rect();
    let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
    let mut game = playing();
    game.field.lanes.clear();
    let mut blank = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut blank, &layout);
    let mut game = playing();
    for step in 0..240 {
        game.step();
        if step % 10 != 0 {
            continue;
        }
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
fn the_timer_bar_shrinks_and_turns_red() {
    let layout = landscape();
    let mut game = playing();
    let bar = layout.timer;
    let count = |canvas: &Canvas, color: Rgb| {
        (bar.x..bar.x + bar.w)
            .filter(|&x| canvas.get(x, bar.y + bar.h / 2) == Some(color))
            .count()
    };
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let full = count(&canvas, GREEN);
    assert_eq!(full as i32, bar.w - 4);
    game.field.time_left = CROSSING_STEPS / 5;
    game.draw(&mut canvas, &layout);
    assert_eq!(count(&canvas, GREEN), 0);
    let red = count(&canvas, RED);
    assert!(red > 0 && red < full / 4, "{red}");
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Hop,
        Sound::Splash,
        Sound::Squash,
        Sound::Goal,
        Sound::LevelClear,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "pause", "resume", "over"]) {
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
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
        game.step();
        assert_eq!(game.field.hopper, hopper, "no hop");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("hopper") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 1_234);
        shot(&game, "ready");
        key(&mut game, Key::Start);
        for _ in 0..150 {
            game.step();
        }
        game.field.slots[1] = true;
        game.field.slots[3] = true;
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        key(&mut game, Key::Up);
        game.step();
        shot(&game, "hop");
        // On the middle bank, between road and river.
        game.field.hopper.row = hopper_core::SAFE_ROW;
        game.field.time_left = 300;
        rest(&mut game);
        shot(&game, "bank");
        for (cause, row) in [(Cause::Drowned, 3), (Cause::Hit, 9)] {
            game.field.hopper.row = row;
            game.field.state = State::Dead {
                cause,
                left: DEATH_STEPS - 12,
            };
            game.banner = Some((death_text(cause).to_string(), game.steps + 30));
            shot(&game, &format!("death-{cause:?}").to_lowercase());
        }
        game.field.state = State::Alive;
        game.field.hopper.row = hopper_core::SAFE_ROW;
        game.banner = None;
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.score = 4_321;
        game.field.lives = 1;
        game.field.time_left = 1;
        for _ in 0..=DEATH_STEPS + 1 {
            game.step();
        }
        shot(&game, "over");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
            assert_eq!(Sprite::new(frame).size(), size, "{name}: frames differ");
        }
    }
    let mut palettes = vec![
        palette::HOPPER,
        palette::EYES,
        palette::HEDGE,
        palette::SLOT,
        palette::WATER,
        palette::LOG,
        palette::LILY,
        palette::FLOWER,
        palette::BANK,
        palette::ROAD,
        palette::MARKING,
        palette::GLASS,
        palette::SPLASH,
        palette::SPLAT,
        palette::PLATE,
        palette::PLATE_LOST,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
        [
            palette::LOGO.outline,
            palette::LOGO.shadow,
            palette::LOGO.rows[3],
        ],
    ];
    palettes.extend(palette::CARS);
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
}

#[test]
fn sprites_match_their_hit_boxes_and_cells() {
    use crate::sprites::{CAR, HOP_SIDE, HOP_UP, LILY, LOG_BARK, TRUCK};
    use hopper_core::{HIT_HALF, LANES};
    // The hit box and cell, as in the rules.
    assert_eq!((HIT_HALF, CELL), (6.0, 20.0));
    for frame in HOP_UP.iter().chain(&HOP_SIDE) {
        assert_eq!(Sprite::new(frame).size(), (12, 12));
    }
    // Vehicles as long as their lane says, logs as tall as each other.
    let length = |kind: Kind| LANES.iter().find(|l| l.kind == kind).unwrap().len as i32;
    assert_eq!(Sprite::new(&CAR).size().0, length(Kind::Car));
    assert_eq!(Sprite::new(&TRUCK).size().0, length(Kind::Truck));
    assert!(Sprite::new(&CAR).size().1 <= CELL as i32);
    assert_eq!(Sprite::new(&LOG_BARK).size().1, 14);
    assert!(Sprite::new(&LILY[0]).size().0 < CELL as i32);
}

#[test]
fn the_hopper_turns_to_face_its_hops() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let (x, y) = game.hopper_pos(&layout);
    // Its eyes sit at the front: the top facing up, the bottom facing down.
    let white = palette::EYES[1];
    let eyes = |canvas: &Canvas, top: bool| {
        let row = if top { y - 6 } else { y + 5 };
        (x - 6..x + 6).any(|x| canvas.get(x, row) == Some(white))
    };
    game.draw(&mut canvas, &layout);
    assert!(eyes(&canvas, true) && !eyes(&canvas, false));
    game.field.hopper.facing = Dir::Down;
    game.draw(&mut canvas, &layout);
    assert!(eyes(&canvas, false) && !eyes(&canvas, true));
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "CROSS THE ROAD AND RIVER",
        "TAP OR PRESS ENTER",
        "FILL ALL FIVE HOMES",
        "MIND THE TRAFFIC",
        "RIDE LOGS AND PADS",
        "BEST 1234",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "SCORE 1234",
        "NEW BEST!",
        "TAP TO PLAY",
        "SOUND OFF",
        "GO ON",
        "HOME +340",
        "LEVEL 12",
    ];
    for layout in [landscape(), portrait()] {
        for line in layout.help {
            assert!(drawable(line), "{line:?}");
        }
    }
    let causes = [
        Cause::Hit,
        Cause::Drowned,
        Cause::Swept,
        Cause::Blocked,
        Cause::TimeUp,
    ];
    for text in texts.into_iter().chain(causes.map(death_text)) {
        assert!(drawable(text), "{text:?}");
    }
}
