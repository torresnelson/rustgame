//! Screen and input tests for lander.

use super::*;
use crate::palette;
use lander_core::{FUEL, LANDED_STEPS, START_CRAFT};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::SOUND_MIN;

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
const NOTHING: Controls = Controls {
    left: false,
    right: false,
    thrust: false,
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in flight on level 1.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// Step until the mission changes state (flying, landed, crashed, over),
/// not just its countdown; that step's outcome.
fn until_event(game: &mut Game, limit: u32) -> Outcome {
    let kind = std::mem::discriminant(&game.mission.state);
    for _ in 0..limit {
        let outcome = game.step(NOTHING);
        let changed = std::mem::discriminant(&game.mission.state) != kind;
        if changed || outcome != Outcome::Continue {
            return outcome;
        }
    }
    panic!("nothing happened in {limit} steps");
}

/// Dive into the ground, then wait out the wreck: the outcome of the step
/// after it (a new craft, or the end).
fn crash(game: &mut Game) -> Outcome {
    game.mission.craft.vel = Vec2::new(0.0, 3.0);
    game.mission.craft.angle = 1.0;
    until_event(game, 300);
    assert!(matches!(game.mission.state, State::Crashed(_)));
    until_event(game, CRASH_STEPS + 1)
}

/// Put the craft just over the first pad, slow and upright.
fn over_pad(game: &mut Game) {
    let pad = game.mission.terrain.pads[0];
    let craft = &mut game.mission.craft;
    craft.pos = Vec2::new((pad.x0 + pad.x1) / 2.0, pad.y - 6.5);
    craft.vel = Vec2::new(0.0, 0.2);
    craft.angle = 0.0;
}

#[test]
fn any_start_key_or_tap_begins_a_game() {
    let mut game = game();
    key(&mut game, Key::Thrust);
    assert_eq!(game.phase, Phase::Playing);
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, FINGER, button(&layout, "thrust"));
        assert_eq!(game.phase, Phase::Playing);
        // The tap that starts does not hold the engine.
        assert_eq!(game.controls(NOTHING), NOTHING);
    }
}

#[test]
fn held_buttons_turn_and_fire_together_with_several_fingers() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, FINGER, button(&layout, "left"));
        press(&mut game, &layout, THUMB, button(&layout, "thrust"));
        let held = game.controls(NOTHING);
        assert!(held.left && held.thrust && !held.right);
        game.step(NOTHING);
        assert!(game.mission.craft.angle < 0.0, "turned left");
        assert_eq!(game.mission.fuel, FUEL - 1, "and burned");
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, "right"));
        let held = game.controls(NOTHING);
        assert!(held.right && held.thrust && !held.left);
        game.handle(Event::Release { id: THUMB }, &layout);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.controls(NOTHING), NOTHING);
    }
}

#[test]
fn the_mouse_works_the_same_buttons_and_the_field_does_nothing() {
    let layout = landscape();
    let mut game = playing();
    press(
        &mut game,
        &layout,
        PointerId::MouseLeft,
        button(&layout, "thrust"),
    );
    assert!(game.controls(NOTHING).thrust);
    game.handle(
        Event::Release {
            id: PointerId::MouseLeft,
        },
        &layout,
    );
    let field = center(layout.field_rect());
    press(&mut game, &layout, FINGER, field);
    assert_eq!(game.controls(NOTHING), NOTHING);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn held_keys_fly_the_craft() {
    let mut game = playing();
    let lift = Controls {
        thrust: true,
        right: true,
        ..NOTHING
    };
    for _ in 0..10 {
        game.step(lift);
    }
    assert_eq!(game.mission.fuel, FUEL - 10);
    assert!(game.mission.craft.angle > 0.0);
    assert!(game.mission.craft.vel.y < 0.0, "the engine lifts");
    assert!(game.take_sounds().contains(&"thrust"));
}

#[test]
fn pause_by_key_or_button_freezes_the_craft() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    let craft = game.mission.craft;
    game.step(NOTHING);
    assert_eq!(game.mission.craft, craft);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    game.step(NOTHING);
    assert_ne!(game.mission.craft, craft);
    // Pausing lets go of every held button.
    press(&mut game, &layout, THUMB, button(&layout, "thrust"));
    key(&mut game, Key::Pause);
    key(&mut game, Key::Pause);
    assert_eq!(game.controls(NOTHING), NOTHING);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.mission.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.mission.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_landing_shows_the_points_and_the_next_level() {
    let mut game = playing();
    over_pad(&mut game);
    until_event(&mut game, 10);
    let pad = game.mission.terrain.pads[0];
    let points = 50 * pad.multiplier + FUEL / 2;
    assert_eq!(game.mission.score, points);
    let text = format!("LANDED +{points}");
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some(text.as_str())
    );
    assert!(game.take_sounds().contains(&"landed"));
    for _ in 0..LANDED_STEPS {
        game.step(NOTHING);
    }
    assert_eq!(game.mission.level, 2);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("LEVEL 2"));
    assert!(game.take_sounds().contains(&"level"));
}

#[test]
fn crashes_cost_a_craft_and_the_last_one_ends_the_game() {
    let mut game = playing();
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.mission.lives, START_CRAFT - 1);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.take_sounds().contains(&"crash"));
    crash(&mut game);
    game.mission.score = 900;
    assert_eq!(crash(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    assert!(game.take_sounds().contains(&"over"));
}

#[test]
fn a_low_score_keeps_the_best_and_saves_nothing() {
    let mut game = playing();
    game.mission.lives = 1;
    game.mission.score = 499;
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    game.mission.lives = 1;
    game.mission.score = 70;
    let seed = game.mission.seed;
    crash(&mut game);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    let mission = &game.mission;
    assert_eq!(
        (mission.score, mission.lives, mission.level),
        (0, START_CRAFT, 1)
    );
    assert_ne!(mission.seed, seed, "new ground");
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
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.extend(layout.readouts.iter().map(|&(_, r)| r));
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        for action in ["left", "right", "thrust", "pause", SOUND] {
            assert!(actions.contains(&action), "no {action} button");
        }
        // Thumb-sized controls.
        for button in &layout.buttons {
            if button.action == SOUND {
                let rect = button.rect;
                assert!(rect.w >= SOUND_MIN && rect.h >= SOUND_MIN, "{rect:?}");
            } else if button.action != "pause" {
                assert!(button.rect.w >= 60 && button.rect.h >= 120, "{button:?}");
            }
        }
    }
    // Upright, the controls sit under the field.
    let layout = portrait();
    let field = layout.field_rect();
    for action in ["left", "right", "thrust"] {
        let rect = layout
            .buttons
            .iter()
            .find(|b| b.action == action)
            .unwrap()
            .rect;
        assert!(rect.y > field.y + field.h, "{action}");
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Firing over a pad, low on fuel, with the sound off.
        over_pad(&mut game);
        game.mission.craft.pos.y -= 30.0;
        game.mission.fuel = LOW_FUEL - 1;
        game.step(Controls {
            thrust: true,
            ..NOTHING
        });
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas(game.mission.craft.pos);
        assert_eq!(
            canvas.get(x as i32, y as i32 - 1),
            Some(palette::CABIN[1]),
            "craft body"
        );
        // Out of fuel, then landed.
        game.mission.fuel = 0;
        game.banner = None;
        game.draw(&mut canvas, &layout);
        over_pad(&mut game);
        until_event(&mut game, 10);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        // Every frame of a wreck, then the end.
        for _ in 0..LANDED_STEPS {
            game.step(NOTHING);
        }
        game.mission.lives = 1;
        game.mission.craft.vel = Vec2::new(0.0, 3.0);
        game.mission.craft.angle = 2.0;
        game.mission.score = 123_456;
        until_event(&mut game, 300);
        for _ in 0..CRASH_STEPS {
            game.draw(&mut canvas, &layout);
            game.step(NOTHING);
        }
        assert_eq!(game.phase, Phase::Over);
        game.draw(&mut canvas, &layout);
        assert!(game.new_best);
    }
}

#[test]
fn readouts_turn_green_when_safe_and_red_when_not() {
    let layout = landscape();
    let readout = |name: &str| layout.readouts.iter().find(|r| r.0 == name).unwrap().1;
    let has = |canvas: &Canvas, rect: Rect, color: Rgb| {
        (rect.y..rect.y + rect.h)
            .any(|y| (rect.x..rect.x + rect.w).any(|x| canvas.get(x, y) == Some(color)))
    };
    let mut game = playing();
    over_pad(&mut game);
    game.mission.craft.pos.y -= 30.0;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    for name in ["HSPD", "VSPD", "TILT", "FUEL", "ALT"] {
        assert!(has(&canvas, readout(name), GREEN), "{name} safe");
    }
    game.mission.craft.vel = Vec2::new(1.0, 1.0);
    game.mission.craft.angle = 0.5;
    // Somewhere with no pad below.
    game.mission.craft.pos.x = (10..350)
        .map(|x| x as f32)
        .find(|&x| {
            let pads = &game.mission.terrain.pads;
            pads.iter().all(|pad| x + 8.0 < pad.x0 || x - 8.0 > pad.x1)
        })
        .unwrap();
    assert_eq!(game.mission.pad_below(), None);
    game.draw(&mut canvas, &layout);
    for name in ["HSPD", "VSPD", "TILT", "ALT"] {
        assert!(has(&canvas, readout(name), RED), "{name} unsafe");
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Thrust,
        Sound::Landed,
        Sound::Crash,
        Sound::LowFuel,
        Sound::LevelStart,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["level", "over"]) {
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
fn starting_burning_and_running_low_make_their_sounds() {
    let mut game = playing();
    assert_eq!(game.take_sounds(), ["level"]);
    let burn = Controls {
        thrust: true,
        ..NOTHING
    };
    for _ in 0..16 {
        game.step(burn);
    }
    assert_eq!(game.take_sounds(), ["thrust", "thrust"], "throttled");
    game.mission.fuel = LOW_FUEL;
    game.step(burn);
    assert!(game.take_sounds().contains(&"lowfuel"));
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In flight it holds no control.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.presses.is_empty());
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["level"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["level"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("lander") else {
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
        for _ in 0..20 {
            game.step(NOTHING);
        }
        shot(&game, "banner");
        for _ in 0..60 {
            game.step(Controls {
                thrust: true,
                ..NOTHING
            });
        }
        shot(&game, "playing");
        let mut muted = Game::new(false, 1, 1_234);
        key(&mut muted, Key::Start);
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        // Tilted, burning, over a pad: legs ready.
        over_pad(&mut game);
        game.mission.craft.pos.y -= 30.0;
        game.mission.craft.angle = 0.15;
        game.step(Controls {
            thrust: true,
            ..NOTHING
        });
        shot(&game, "over-pad");
        over_pad(&mut game);
        until_event(&mut game, 10);
        for _ in 0..12 {
            game.step(NOTHING);
        }
        shot(&game, "landed");
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        for _ in 0..LANDED_STEPS {
            game.step(NOTHING);
        }
        game.mission.craft.vel = Vec2::new(0.0, 3.0);
        game.mission.craft.angle = 1.0;
        until_event(&mut game, 300);
        for _ in 0..8 {
            game.step(NOTHING);
        }
        shot(&game, "crash");
        for _ in 0..30 {
            game.step(NOTHING);
        }
        shot(&game, "wreck");
        game.mission.lives = 1;
        game.mission.score = 4_321;
        while game.phase != Phase::Over {
            if game.mission.state == State::Flying {
                game.mission.craft.vel = Vec2::new(0.0, 3.0);
                game.mission.craft.angle = 1.0;
            }
            game.step(NOTHING);
        }
        shot(&game, "over");
    }
}

/// The canvases agree on a band `reach` px wide all round the field
/// (its frame and the gap round it), so nothing drawn on the field
/// spills over its edges.
fn edges_unchanged(a: &Canvas, b: &Canvas, field: Rect, reach: i32) {
    for y in field.y - reach..field.y + field.h + reach {
        for x in field.x - reach..field.x + field.w + reach {
            let inside =
                field.x <= x && x < field.x + field.w && field.y <= y && y < field.y + field.h;
            if !inside {
                assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
            }
        }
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
    let palettes = [
        palette::CABIN,
        palette::WINDOW,
        palette::STAGE,
        palette::LEGS,
        palette::LEGS_READY,
        palette::FLAME,
        palette::DUST,
        palette::EARTH,
        palette::LAND,
        palette::FAR,
        palette::ROCK,
        palette::CRATER,
        palette::PAD,
        palette::BEACON,
        palette::BEACON_LIT,
        palette::PLATE_LEVEL,
        palette::PLATE_LANDED,
        palette::PLATE_CRASH,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
        [
            palette::LOGO.outline,
            palette::LOGO.shadow,
            palette::LOGO.rows[3],
        ],
    ];
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    assert!(palette::PIECES.iter().all(|&c| is_master(c)));
}

#[test]
fn the_craft_sprite_is_the_hull_box_unchanged() {
    use crate::sprites::{CABIN, CRAFT_PIVOT, LEGS, STAGE, WINDOW};
    use lander_core::{FEET, HULL};
    // The hull, as in the rules.
    assert_eq!(
        HULL,
        [
            (0.0, -7.0),
            (5.0, -2.0),
            (6.0, 6.0),
            (-6.0, 6.0),
            (-5.0, -2.0)
        ]
    );
    assert_eq!(FEET, [3, 2]);
    let left = HULL.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let right = HULL.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let top = HULL.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let bottom = HULL.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let size = ((right - left) as i32 + 1, (bottom - top) as i32);
    for rows in [&CABIN, &WINDOW, &STAGE, &LEGS] {
        assert_eq!(Sprite::new(rows).size(), size);
    }
    assert_eq!(CRAFT_PIVOT, (-left + 0.5, -top));
    // The feet are the legs' bottom corners, the nose the top row.
    assert!(LEGS[12].starts_with('c') && LEGS[12].ends_with('b'));
    assert!(CABIN[0].contains('c'));
}

#[test]
fn the_craft_turns_with_its_angle() {
    let layout = landscape();
    let mut game = playing();
    game.mission.craft.pos = Vec2::new(180.5, 60.5);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let (x, y) = layout.to_canvas(game.mission.craft.pos);
    let (x, y) = (x as i32, y as i32);
    // The antenna tip straight above, upright.
    game.draw(&mut canvas, &layout);
    assert_eq!(canvas.get(x, y - 7), Some(palette::CABIN[2]));
    // A quarter turn clockwise puts it to the right.
    game.mission.craft.angle = std::f32::consts::FRAC_PI_2;
    game.draw(&mut canvas, &layout);
    assert_eq!(canvas.get(x + 7, y), Some(palette::CABIN[2]));
    assert_ne!(canvas.get(x, y - 7), Some(palette::CABIN[2]));
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.mission.craft.pos = Vec2::new(150.0, 80.0);
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // The craft half out at the edges, burning, then a wreck at the
        // right edge.
        for (x, y) in [(1.0, 1.0), (FIELD_W - 1.0, 1.0), (2.0, 150.0)] {
            let mut edge = playing();
            edge.mission.craft.pos = Vec2::new(x, y);
            edge.mission.thrusting = true;
            let mut full = Canvas::new(layout.size.0, layout.size.1);
            edge.draw(&mut full, &layout);
            edges_unchanged(&empty, &full, layout.field_rect(), 7);
        }
        let mut wreck = playing();
        wreck.mission.craft.pos = Vec2::new(FIELD_W - 2.0, 260.0);
        wreck.mission.state = State::Crashed(CRASH_STEPS - 10);
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        wreck.draw(&mut full, &layout);
        edges_unchanged(&empty, &full, layout.field_rect(), 7);
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "SET IT DOWN SOFTLY",
        "TAP OR PRESS SPACE",
        "GREEN LEGS: SAFE TO LAND",
        "NARROW PADS PAY MORE",
        "FUEL LEFT IS A BONUS",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "NEW BEST!",
        "TAP TO PLAY",
        "NO FUEL",
        "CRASHED",
        "LANDED +1234",
        "LEVEL 10",
        "SOUND OFF",
        "BEST 1234",
        "X5",
        "GO ON",
    ];
    for layout in [landscape(), portrait()] {
        for line in layout.help {
            assert!(drawable(line), "{line:?}");
        }
    }
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
