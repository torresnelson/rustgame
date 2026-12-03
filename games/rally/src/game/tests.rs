//! Screen, touch and input tests for rally.

use super::*;
use crate::palette;
use crate::sprites::{CAN, CAR, OIL, RACER, TRUCK};
use rally_core::{
    CAN_H, CAN_W, CAR_H, CAR_W, CAR_Y, CRASH_STEPS, Item, ItemKind, Kind, LANE_U, OIL_H, OIL_W,
    STAGE_LENGTH, TRUCK_H, TRUCK_W, Traffic,
};
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND, SOUND_MIN, center};

const FINGER: PointerId = PointerId::Touch(1);
const THUMB: PointerId = PointerId::Touch(2);
const NOTHING: Controls = Controls {
    left: false,
    right: false,
    gas: false,
    brake: false,
};
const GAS: Controls = Controls {
    gas: true,
    ..NOTHING
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn step(game: &mut Game, keys: Controls) -> Outcome {
    game.step(keys, &landscape())
}

fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn slide(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A truck on the car until the game is over: that step's outcome.
fn crash_out(game: &mut Game) -> Outcome {
    game.race.lives = 1;
    for _ in 0..CRASH_STEPS + 200 {
        if game.race.state == rally_core::State::Running {
            let lane = game.race.traffic.len() % 4;
            let mut truck = traffic(Kind::Truck, game.race.distance, lane);
            truck.lane = lane;
            game.race.traffic.push(truck);
            game.race.car.x = truck.x(&game.race.road);
            game.race.car.invulnerable = 0;
        }
        let outcome = step(game, NOTHING);
        if game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("no game over");
}

/// A car of `kind` cruising at `s` in `lane`.
fn traffic(kind: Kind, s: f32, lane: usize) -> Traffic {
    Traffic {
        kind,
        s,
        lane,
        to: lane,
        change: rally_core::Change::Cruise(1_000),
        passed: false,
    }
}

#[test]
fn the_gas_or_enter_starts_with_the_start_sound_and_stage_banner() {
    for start in [Key::Start, Key::Gas] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.banner.as_ref().unwrap().0, "STAGE 1");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, FINGER, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        // The tap that starts holds nothing.
        assert_eq!(game.controls(NOTHING, &layout), NOTHING);
    }
}

#[test]
fn p_on_the_ready_screen_starts_with_the_start_sound() {
    let mut game = game();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
    let layout = portrait();
    let mut game = Game::new(true, 1, 0);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
}

#[test]
fn pause_and_resume_freeze_the_race_with_their_sounds() {
    let layout = portrait();
    let mut game = playing();
    for _ in 0..30 {
        step(&mut game, GAS);
    }
    game.take_sounds();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let distance = game.race.distance;
    step(&mut game, GAS);
    assert_eq!(game.race.distance, distance);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    step(&mut game, GAS);
    assert!(game.race.distance > distance);
    // A tap anywhere goes on too, and pausing lets go of every finger.
    press(&mut game, &layout, THUMB, button(&layout, "brake"));
    key(&mut game, Key::Pause);
    assert!(game.fingers.is_empty());
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.controls(NOTHING, &layout), NOTHING);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.race.bonus = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));
    let mut game = playing();
    game.race.bonus = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_last_crash_ends_the_game_and_saves_a_new_best() {
    let mut game = playing();
    game.race.bonus = 900;
    assert_eq!(crash_out(&mut game), Outcome::Save);
    assert_eq!((game.best, game.new_best), (900, true));
    assert!(!game.ran_dry());
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"crash") && sounds.contains(&"over"));
    let mut game = playing();
    assert_eq!(crash_out(&mut game), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_before_a_new_race() {
    let mut game = playing();
    let seed = game.race.seed;
    crash_out(&mut game);
    key(&mut game, Key::Gas);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        step(&mut game, NOTHING);
    }
    key(&mut game, Key::Gas);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.race.score(), 0);
    assert_ne!(game.race.seed, seed, "a new road");
}

#[test]
fn running_dry_ends_the_game_out_of_fuel() {
    let mut game = playing();
    for _ in 0..40 {
        step(&mut game, GAS);
    }
    game.race.fuel = 0.001;
    let mut banner = None;
    for _ in 0..2_000 {
        let seg = game.race.road.at(game.race.distance);
        game.race.car.x = seg.lane_x(if seg.island > 0.0 { -0.5 } else { 0.0 });
        game.race.car.invulnerable = 10;
        game.race.items.clear();
        step(&mut game, GAS);
        if banner.is_none() {
            banner = game.banner.clone();
        }
        if game.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(banner.unwrap().0, "OUT OF FUEL");
    assert!(game.ran_dry());
}

#[test]
fn checkpoints_and_stages_show_banners() {
    let mut game = playing();
    game.race.car.speed = 6.0;
    game.race.distance = STAGE_LENGTH - 2.0;
    game.race.road.extend_to(STAGE_LENGTH + 2_000.0);
    let seg = game.race.road.at(game.race.distance);
    game.race.car.x = seg.lane_x(if seg.island > 0.0 { -0.5 } else { 0.0 });
    game.race.car.invulnerable = 1_000;
    game.race.traffic.clear();
    game.take_sounds();
    step(&mut game, GAS);
    let (text, line, _) = game.banner.clone().unwrap();
    assert_eq!(
        (text.as_str(), line.as_str()),
        ("CHECKPOINT", "+3000 CLEAN!")
    );
    assert!(game.take_sounds().contains(&"checkpoint"));
}

#[test]
fn passing_the_best_plays_a_sting_once() {
    let mut game = Game::new(false, 11, 30);
    key(&mut game, Key::Start);
    game.take_sounds();
    game.race.bonus = 31;
    step(&mut game, NOTHING);
    assert!(game.take_sounds().contains(&"best"));
    assert_eq!(game.banner.as_ref().unwrap().0, "NEW BEST");
    game.race.bonus = 60;
    step(&mut game, NOTHING);
    assert!(!game.take_sounds().contains(&"best"));
}

fn finger(id: u64, start: (i32, i32), pos: (i32, i32)) -> Finger {
    Finger {
        id: PointerId::Touch(id),
        start,
        pos,
    }
}

#[test]
fn zones_and_steering_columns_map_as_drawn() {
    for layout in [landscape(), portrait()] {
        assert_eq!(zone_at(&layout, button(&layout, "pause")), Zone::Pause);
        assert_eq!(zone_at(&layout, button(&layout, SOUND)), Zone::Sound);
        for b in layout.buttons.iter().filter(|b| b.action == "brake") {
            assert_eq!(zone_at(&layout, center(b.rect)), Zone::Brake);
        }
        assert_eq!(zone_at(&layout, center(layout.field_rect())), Zone::Drive);
        let middle = layout.field.0 + layout.field_w / 2;
        assert_eq!(steer_at(&layout, middle), 0);
        assert_eq!(steer_at(&layout, layout.field.0 + 4), -1);
        assert_eq!(steer_at(&layout, layout.field.0 + layout.field_w - 4), 1);
        assert_eq!(steer_at(&layout, 0), -1);
        assert_eq!(steer_at(&layout, layout.size.0 - 1), 1);
        // The straight band is centred on the field and thumb wide.
        assert_eq!(layout.steer.0 + layout.steer.1, 2 * middle);
        assert!(layout.steer.1 - layout.steer.0 >= 40);
    }
}

#[test]
fn touch_controls_follow_each_finger_by_where_it_landed() {
    let layout = portrait();
    let field = layout.field_rect();
    let (mx, my) = center(field);
    let brake = button(&layout, "brake");
    let none = touch_controls(&layout, &[]);
    assert_eq!(none, Controls::default());
    // One finger in the middle: gas, straight.
    let one = touch_controls(&layout, &[finger(1, (mx, my), (mx, my))]);
    assert_eq!(one, GAS);
    // Slid left: steers left; a finger landing on the right steers right.
    let left = touch_controls(&layout, &[finger(1, (mx, my), (field.x + 10, my))]);
    assert!(left.gas && left.left && !left.right);
    let right = touch_controls(
        &layout,
        &[finger(1, (field.x + 230, my), (field.x + 230, my))],
    );
    assert!(right.gas && right.right && !right.left);
    // Left and right together cancel out.
    let both = touch_controls(
        &layout,
        &[
            finger(1, (field.x + 4, my), (field.x + 4, my)),
            finger(2, (field.x + 236, my), (field.x + 236, my)),
        ],
    );
    assert!(both.gas && !both.left && !both.right);
    // A second finger on BRAKE brakes, and keeps braking wherever it
    // slides, without steering.
    let braking = touch_controls(
        &layout,
        &[
            finger(1, (mx, my), (mx, my)),
            finger(2, brake, (field.x + 4, my)),
        ],
    );
    assert!(braking.brake && braking.gas && !braking.left);
    // A drive finger slid onto BRAKE still drives.
    let slid = touch_controls(&layout, &[finger(1, (mx, my), brake)]);
    assert!(slid.gas && !slid.brake);
    // Only a brake finger: brakes, no gas.
    let only = touch_controls(&layout, &[finger(2, brake, brake)]);
    assert!(only.brake && !only.gas);
    // A finger on pause holds nothing.
    let pause = button(&layout, "pause");
    assert_eq!(touch_controls(&layout, &[finger(3, pause, pause)]), none);
}

#[test]
fn fingers_drive_the_car_through_the_game() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let (mx, my) = center(layout.field_rect());
        press(&mut game, &layout, FINGER, (mx, my));
        for _ in 0..30 {
            game.step(NOTHING, &layout);
        }
        assert!(game.race.car.speed > 1.0, "a finger down accelerates");
        let x = game.race.car.x;
        slide(&mut game, &layout, FINGER, (layout.field.0 + 2, my));
        for _ in 0..10 {
            game.step(NOTHING, &layout);
        }
        assert!(game.race.car.x < x - 3.0, "slid left, it steers left");
        let speed = game.race.car.speed;
        press(&mut game, &layout, THUMB, button(&layout, "brake"));
        for _ in 0..5 {
            game.step(NOTHING, &layout);
        }
        assert!(game.race.car.speed < speed, "a second finger brakes");
        assert!(game.held.brake);
        game.handle(Event::Release { id: THUMB }, &layout);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert!(game.fingers.is_empty());
        // The right mouse button does nothing.
        press(&mut game, &layout, PointerId::MouseRight, (mx, my));
        assert!(game.fingers.is_empty());
    }
}

#[test]
fn keys_and_fingers_add_up() {
    let layout = portrait();
    let mut game = playing();
    let field = layout.field_rect();
    press(&mut game, &layout, FINGER, (field.x + 4, field.y + 100));
    let keys = Controls {
        right: true,
        ..NOTHING
    };
    let held = game.controls(keys, &layout);
    assert!(held.gas && !held.left && !held.right, "they cancel");
    let held = game.controls(GAS, &layout);
    assert!(held.left && held.gas);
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
        rects.extend(layout.gauges.iter().map(|&(_, r)| r));
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert!(layout.field_w >= FIELD_W as i32);
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        // BRAKE is at the bottom, thumb sized.
        for b in layout.buttons.iter().filter(|b| b.action == "brake") {
            assert!(b.rect.y + b.rect.h >= layout.size.1 - 8, "{b:?}");
            assert!(b.rect.w >= 100 && b.rect.h >= 56, "{b:?}");
        }
    }
    // Sideways the field is wider: more verge each side.
    assert!(landscape().field_w > portrait().field_w);
}

/// Whether the car's scarlet shows near the car's place on screen.
fn car_shows(canvas: &Canvas, game: &Game, layout: &Layout) -> bool {
    let x = layout.origin_x() + game.race.car.x.round() as i32;
    let y = layout.field.1 + CAR_Y as i32;
    (y - 8..y + 8).any(|y| (x - 6..x + 6).any(|x| canvas.get(x, y) == Some(palette::CAR[1])))
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        assert!(car_shows(&canvas, &game, &layout), "parked on the start");
        key(&mut game, Key::Start);
        for i in 0..600 {
            let seg = game.race.road.at(game.race.distance);
            game.race.car.x = seg.lane_x(if seg.island > 0.0 { -0.5 } else { 0.0 });
            game.race.car.invulnerable = 2;
            game.step(GAS, &layout);
            if i % 50 == 0 {
                game.draw(&mut canvas, &layout);
            }
        }
        game.draw(&mut canvas, &layout);
        // Every theme, a banner, the sound off, oil and a can.
        for stage in [2, 3] {
            game.race.distance = STAGE_LENGTH * (stage - 1) as f32 + 300.0;
            game.race.stage = stage;
            game.race.road.extend_to(game.race.distance + 1_000.0);
            game.race.car.x = game.race.road.at(game.race.distance).lane_x(-0.5);
            game.show("STAGE 3", "NIGHT RUN");
            key(&mut game, Key::Sound);
            game.draw(&mut canvas, &layout);
            assert!(car_shows(&canvas, &game, &layout), "stage {stage}");
        }
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        // Every frame of a crash, then the end.
        crash_out(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let mut game = playing();
        game.race.distance = 200.0;
        let empty_traffic = game.race.traffic.clone();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Cars at the top and bottom edges, pickups at the sides.
        let d = game.race.distance;
        for (kind, s, lane) in [
            (Kind::Truck, d + CAR_Y + 4.0, 0),
            (Kind::Car, d - 62.0, 3),
            (Kind::Racer, d - 70.0, 1),
        ] {
            game.race.traffic.push(traffic(kind, s, lane));
        }
        game.race.items.push(Item {
            kind: ItemKind::Fuel,
            s: d + CAR_Y - 2.0,
            u: -1.0,
            used: false,
        });
        game.race.items.push(Item {
            kind: ItemKind::Oil,
            s: d - 63.0,
            u: 1.0,
            used: false,
        });
        game.show("CHECKPOINT", "+3000 CLEAN!");
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        assert_ne!(game.race.traffic, empty_traffic);
        for y in field.y - 7..field.y + field.h + 7 {
            for x in field.x - 7..field.x + field.w + 7 {
                let inside =
                    field.x <= x && x < field.x + field.w && field.y <= y && y < field.y + field.h;
                if !inside {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Engine(0),
        Sound::Engine(1),
        Sound::Engine(2),
        Sound::Engine(3),
        Sound::Gear,
        Sound::Skid,
        Sound::Crash,
        Sound::Fuel,
        Sound::LowFuel,
        Sound::Overtake,
        Sound::Checkpoint,
        Sound::Stage,
        Sound::ExtraLife,
        Sound::Dry,
    ];
    let played = table.map(sound_name);
    for name in played
        .iter()
        .chain(&["start", "pause", "resume", "best", "over"])
    {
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
        // On the ready screen the tap mutes without starting a race.
        let mut ready = game();
        press(&mut ready, &layout, FINGER, button(&layout, SOUND));
        assert!(!ready.sound_on);
        assert_eq!(ready.phase, Phase::Ready);
        // In play it neither drives nor steers.
        let mut play = playing();
        play.take_sounds();
        press(&mut play, &layout, FINGER, button(&layout, SOUND));
        assert!(!play.sound_on);
        assert!(play.fingers.is_empty());
        assert_eq!(touch_controls(&layout, &play.fingers), NOTHING);
        play.handle(Event::Release { id: FINGER }, &layout);
        press(&mut play, &layout, FINGER, button(&layout, SOUND));
        assert!(play.sound_on);
        assert_eq!(play.take_sounds(), ["fuel"], "the same chime as the key");
        assert_eq!(play.phase, Phase::Playing);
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
    assert_eq!(game.take_sounds(), ["fuel"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in all_sprites() {
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
        }
    }
    let mut palettes = vec![
        palette::CAR,
        palette::GLASS,
        palette::SEDAN,
        palette::TRUCK,
        palette::CHANGER,
        palette::RACER,
        palette::SHADOW_CAR,
        palette::BLINKER,
        palette::WARNING,
        palette::CAN,
        palette::OIL,
        palette::DUST,
        palette::HAZARD,
        palette::LIFE,
        [palette::TAIL, palette::CHEQUER[0], palette::CHEQUER[1]],
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
        [
            palette::LOGO.outline,
            palette::LOGO.shadow,
            palette::LOGO.rows[3],
        ],
    ];
    for scenery in [
        palette::COUNTRY,
        palette::DESERT,
        palette::NIGHT_DARK,
        palette::NIGHT_LIT,
    ] {
        palettes.extend([
            [scenery.asphalt, scenery.line, scenery.rumble[0]],
            [scenery.rumble[1], scenery.verge[0], scenery.verge[1]],
            [scenery.wild[0], scenery.wild[1], scenery.hedge],
            scenery.rail,
            scenery.water,
            scenery.plant,
            scenery.rock,
            scenery.plate,
        ]);
    }
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
}

#[test]
fn sprites_match_their_hit_boxes() {
    let size = |rows: &[&str]| {
        let (w, h) = Sprite::new(rows).size();
        (w as f32, h as f32)
    };
    assert_eq!(size(&CAR), (CAR_W, CAR_H));
    assert_eq!(size(&RACER), Kind::Racer.size());
    assert_eq!(size(&TRUCK), (TRUCK_W, TRUCK_H));
    assert_eq!(size(&CAN), (CAN_W, CAN_H));
    assert_eq!(size(&OIL), (OIL_W, OIL_H));
    assert_eq!(Kind::Changer.size(), (CAR_W, CAR_H));
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "RALLY",
        "COUNTRY ROAD RACER",
        "TAP OR PRESS SPACE",
        "FUEL: FILLS THE TANK",
        "OIL: MAKES YOU SKID",
        "BLINKING: CHANGES LANE",
        "RACERS COME FROM BEHIND",
        "BEST 1234",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "OUT OF FUEL",
        "FIND A CAN!",
        "STAGE 12",
        "SCORE 1234",
        "NEW BEST!",
        "NEW BEST",
        "TAP TO PLAY",
        "CHECKPOINT",
        "+3000 CLEAN!",
        "CRASH",
        "EXTRA CAR",
        "SOUND OFF",
        "180 KM/H",
        "100 L",
        "X9",
        "GO ON",
    ];
    for theme in [Theme::Country, Theme::Desert, Theme::Night] {
        assert!(drawable(theme.name()));
    }
    for layout in [landscape(), portrait()] {
        for line in layout.help {
            assert!(drawable(line), "{line:?}");
        }
    }
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("rally") else {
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
        // Drive a while on an autopilot that keeps to the road.
        let drive = |game: &mut Game, steps: u32| {
            for _ in 0..steps {
                let seg = game.race.road.at(game.race.distance + 20.0);
                let u = if seg.island > 0.0 { -0.5 } else { 0.25 };
                let target = seg.lane_x(u);
                let keys = Controls {
                    left: game.race.car.x > target + 3.0,
                    right: game.race.car.x < target - 3.0,
                    gas: game.race.car.speed < 4.5,
                    brake: false,
                };
                game.race.car.invulnerable = game.race.car.invulnerable.max(1);
                game.step(keys, &layout);
            }
        };
        drive(&mut game, 90);
        shot(&game, "start");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        drive(&mut game, 900);
        shot(&game, "country");
        // A staged scene: traffic of every kind, a blinker, a can, oil
        // and a racer warned at the bottom.
        let d = game.race.distance;
        game.race.traffic.clear();
        game.race.traffic.push(traffic(Kind::Truck, d + 70.0, 0));
        let mut changer = traffic(Kind::Changer, d + 140.0, 2);
        changer.to = 3;
        changer.change = rally_core::Change::Blink(20);
        game.race.traffic.push(changer);
        game.race.traffic.push(traffic(Kind::Car, d + 200.0, 1));
        game.race.traffic.push(traffic(Kind::Racer, d - 150.0, 3));
        game.race.items.push(Item {
            kind: ItemKind::Fuel,
            s: d + 110.0,
            u: LANE_U[1],
            used: false,
        });
        game.race.items.push(Item {
            kind: ItemKind::Oil,
            s: d + 40.0,
            u: LANE_U[3],
            used: false,
        });
        game.banner = None;
        shot(&game, "traffic");
        game.show("CHECKPOINT", "+3000 CLEAN!");
        game.steps += 20;
        shot(&game, "banner");
        // Off the road, shaking.
        let seg = game.race.road.at(game.race.distance);
        game.race.car.x = seg.centre - seg.half - 5.0;
        game.race.car.offroad = true;
        shot(&game, "offroad");
        // Desert and night.
        for (stage, screen) in [(2, "desert"), (3, "night")] {
            let mut game = Game::new(false, 5, 1_234);
            key(&mut game, Key::Start);
            game.race.distance = STAGE_LENGTH * (stage - 1) as f32 - 600.0;
            game.race.stage = stage - 1;
            game.race.road.extend_to(game.race.distance + 1_000.0);
            game.race.car.x = game.race.road.at(game.race.distance).lane_x(0.25);
            game.race.car.speed = 4.0;
            drive(&mut game, 400);
            shot(&game, screen);
        }
        // A bridge and an island, found on the road ahead.
        for (screen, wanted) in [("bridge", 0), ("island", 1)] {
            let mut game = Game::new(false, 2, 1_234);
            key(&mut game, Key::Start);
            game.race.road.extend_to(3.0 * STAGE_LENGTH);
            let found = game.race.road.segments().find(|(_, seg)| {
                if wanted == 0 {
                    seg.bridge
                } else {
                    seg.island >= rally_core::ISLAND_HALF
                }
            });
            let (s, _) = found.expect("one ahead");
            game.race.distance = s - 60.0;
            let seg = game.race.road.at(game.race.distance);
            game.race.car.x = seg.lane_x(-0.5);
            game.race.car.speed = 4.0;
            game.race.stage = rally_core::stage_at(game.race.distance);
            game.banner = None;
            shot(&game, screen);
        }
        let mut paused = game;
        key(&mut paused, Key::Pause);
        shot(&paused, "paused");
        let mut crash = playing();
        drive(&mut crash, 60);
        crash.race.lives = 2;
        let mut truck = traffic(Kind::Truck, crash.race.distance + 4.0, 1);
        truck.lane = 1;
        crash.race.car.x = truck.x(&crash.race.road);
        crash.race.car.invulnerable = 0;
        crash.race.traffic.push(truck);
        for _ in 0..12 {
            crash.step(NOTHING, &layout);
        }
        shot(&crash, "crash");
        crash_out(&mut crash);
        shot(&crash, "over");
    }
}
