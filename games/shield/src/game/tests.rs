//! Screen and input tests for shield.

use super::*;
use crate::palette;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use shield_core::{
    BATTERY_AMMO, BATTERY_HEIGHT, BATTERY_X, BOMBER_RADIUS, BONUS_CITY_POINTS, BREAK_STEPS,
    Battery, Blast, BlastKind, Bolt, CITY_HALF, CITY_X, GROUND_DEPTH, Kind, SATELLITE_RADIUS,
    TALLY_STEPS, TARGET_HEIGHT, Threat,
};

const STILL: Steer = Steer {
    left: false,
    right: false,
    up: false,
    down: false,
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { pos }, layout)
}

/// A game started in `layout` with nothing in the sky or still to come.
fn playing_in(layout: &Layout) -> Game {
    let mut game = game();
    game.handle(Event::Key(Key::Start), layout);
    assert_eq!(game.phase, Phase::Playing);
    game.field.plan.clear();
    game.field.threats.clear();
    game
}

fn playing() -> Game {
    playing_in(&landscape())
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A warhead just above the city or battery at `x`.
fn falling_on(field: &Field, id: u32, x: f32) -> Threat {
    let target = Vec2::new(x, field.ground_y() - TARGET_HEIGHT);
    let start = Vec2::new(x, target.y - 30.0);
    Threat {
        id,
        kind: Kind::Warhead,
        start,
        prev: start,
        pos: start,
        vel: Vec2::new(0.0, 2.0),
        target,
        split_y: 0.0,
        children: 0,
        timer: 0,
    }
}

/// Lose the last city with `score` and step until the game is over.
fn lose_last_city(game: &mut Game, score: u32) -> Outcome {
    game.field.score = score;
    game.field.cities = [false, false, true, false, false, false];
    game.field.plan.clear();
    game.field.threats = vec![falling_on(&game.field, 99, CITY_X[2])];
    for _ in 0..200 {
        let outcome = game.step(STILL);
        if game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the game never ended");
}

#[test]
fn enter_space_p_or_a_tap_begins_a_game() {
    for start in [Key::Start, Key::Fire, Key::Pause, Key::FireFrom(1)] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"]);
        assert!(game.field.bolts.is_empty(), "the start does not fire");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        tap(&mut game, &layout, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.field.bolts.is_empty());
        assert_eq!(game.field.height, layout.sky(), "the layout's sky");
    }
    assert!(portrait().sky() > landscape().sky(), "a taller sky upright");
}

#[test]
fn a_tap_fires_at_that_point_from_the_nearest_battery() {
    for layout in [landscape(), portrait()] {
        let mut game = playing_in(&layout);
        game.take_sounds();
        let field = layout.field_rect();
        tap(&mut game, &layout, (field.x + 20, field.y + 100));
        let shot = game.field.bolts[0];
        assert_eq!(shot.battery, 0);
        assert_eq!(shot.target, Vec2::new(20.5, 100.5));
        assert_eq!(game.crosshair, shot.target);
        tap(&mut game, &layout, (field.x + 300, field.y + 30));
        assert_eq!(game.field.bolts[1].battery, 2);
        assert_eq!(game.take_sounds(), ["launch", "launch"]);
        // Down among the cities the aim is raised; off the field nothing.
        tap(&mut game, &layout, (field.x + 160, field.y + field.h - 8));
        assert_eq!(game.field.bolts[2].target.y, game.field.max_aim_y());
        tap(&mut game, &layout, (field.x - 30, field.y + 50));
        assert_eq!(game.field.bolts.len(), 3);
    }
}

#[test]
fn every_finger_tapping_in_one_frame_fires() {
    let layout = portrait();
    let mut game = playing_in(&layout);
    let field = layout.field_rect();
    for x in [10, 160, 310] {
        tap(&mut game, &layout, (field.x + x, field.y + 60));
    }
    let batteries: Vec<usize> = game.field.bolts.iter().map(|b| b.battery).collect();
    assert_eq!(batteries, [0, 1, 2]);
}

#[test]
fn keys_fire_from_the_chosen_battery_at_the_crosshair() {
    let mut game = playing();
    game.crosshair = Vec2::new(30.0, 40.0);
    key(&mut game, Key::FireFrom(2));
    key(&mut game, Key::FireFrom(1));
    key(&mut game, Key::Fire);
    let batteries: Vec<usize> = game.field.bolts.iter().map(|b| b.battery).collect();
    assert_eq!(batteries, [2, 1, 0]);
    assert!(game.field.bolts.iter().all(|b| b.target == game.crosshair));
}

#[test]
fn an_empty_battery_clicks() {
    let mut game = playing();
    game.field.batteries[0].ammo = 0;
    game.take_sounds();
    key(&mut game, Key::FireFrom(0));
    assert_eq!(game.take_sounds(), ["empty"]);
    assert!(game.field.bolts.is_empty());
}

#[test]
fn keys_and_the_mouse_move_the_crosshair() {
    let layout = landscape();
    let mut game = playing();
    let start = game.crosshair;
    for _ in 0..10 {
        game.step(Steer {
            right: true,
            up: true,
            ..STILL
        });
    }
    let moved = game.crosshair - start;
    assert_eq!(
        moved,
        Vec2::new(10.0 * CROSSHAIR_SPEED, -10.0 * CROSSHAIR_SPEED)
    );
    for _ in 0..200 {
        game.step(Steer {
            down: true,
            ..STILL
        });
    }
    assert_eq!(game.crosshair.y, game.field.max_aim_y(), "over the cities");
    let field = layout.field_rect();
    let pos = (field.x + 50, field.y + 60);
    game.handle(Event::Hover { pos }, &layout);
    assert_eq!(game.crosshair, Vec2::new(50.5, 60.5));
    assert!(game.field.bolts.is_empty(), "hovering does not fire");
}

#[test]
fn pointers_map_to_the_field_and_back_in_both_skies() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        for sky in [landscape().sky(), portrait().sky()] {
            // The ground lines up whatever the sky.
            let ground = Vec2::new(0.0, sky - GROUND_DEPTH);
            let y = field.y + field.h - GROUND_DEPTH as i32;
            assert_eq!(layout.to_canvas(ground, sky), (field.x, y));
            for (px, py) in [(0, 0), (17, 33), (319, 200), (160, field.h - 1)] {
                let pos = (field.x + px, field.y + py);
                let point = layout.to_field(pos, sky).unwrap();
                assert_eq!(layout.to_canvas(point, sky), pos, "{pos:?} in {sky}");
            }
            let frame = layout.frame();
            assert!(layout.to_field((frame.x - 1, field.y + 10), sky).is_none());
            assert!(layout.to_field((field.x, frame.y + frame.h), sky).is_none());
            assert!(
                layout.to_field((frame.x, frame.y), sky).is_some(),
                "the frame"
            );
        }
        assert_eq!(layout.drop(layout.sky()), 0);
    }
    // A taller sky shown in the shorter field loses its top.
    assert_eq!(landscape().drop(portrait().sky()), -96);
    let point = landscape().to_field((140, 12), portrait().sky()).unwrap();
    assert_eq!(point, Vec2::new(0.5, 96.5));
}

#[test]
fn a_game_turned_mid_play_keeps_its_field_and_aims_where_it_shows() {
    let (tall, wide) = (portrait(), landscape());
    let mut game = playing_in(&tall);
    let height = game.field.height;
    let field = wide.field_rect();
    let pos = (field.x + 100, field.y + 50);
    tap(&mut game, &wide, pos);
    assert_eq!(game.field.height, height, "the same game");
    let shot = game.field.bolts[0];
    assert_eq!(wide.to_canvas(shot.target, height), pos);
}

#[test]
fn pause_by_key_or_button_freezes_the_field_with_sounds() {
    let layout = portrait();
    let mut game = playing_in(&layout);
    game.field.threats = vec![falling_on(&game.field, 1, 100.0)];
    game.take_sounds();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let threats = game.field.threats.clone();
    game.step(STILL);
    assert_eq!(game.field.threats, threats);
    tap(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    game.step(STILL);
    assert_ne!(game.field.threats, threats);
    tap(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Paused);
    // A tap anywhere goes on, and does not fire.
    tap(&mut game, &layout, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.field.bolts.is_empty());
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Start);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Paused, "esc does not go on");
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

#[test]
fn a_new_best_is_saved_and_a_low_score_keeps_the_old_one() {
    let mut game = playing();
    assert_eq!(lose_last_city(&mut game, 900), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"over") && sounds.contains(&"city_lost"));

    let mut game = playing();
    assert_eq!(lose_last_city(&mut game, 100), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
    let mut game = playing();
    assert_eq!(
        lose_last_city(&mut game, 500),
        Outcome::Continue,
        "equal is not beaten"
    );
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    lose_last_city(&mut game, 70);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(STILL);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.score, 0);
    assert_eq!(game.field.cities_left(), 6);
    assert_eq!(game.field.wave, 1);
}

#[test]
fn a_cleared_wave_counts_its_bonus_and_shows_the_next() {
    let mut game = playing();
    game.take_sounds();
    let mut sounds = Vec::new();
    while game.field.wave == 1 {
        game.step(STILL);
        sounds.extend(game.take_sounds());
    }
    let items = (3 * BATTERY_AMMO + 6) as usize;
    assert_eq!(sounds.iter().filter(|&&s| s == "count").count(), items);
    assert_eq!(game.field.score, 3 * BATTERY_AMMO * 5 + 600);
    assert!(sounds.contains(&"wave"));
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("WAVE 2")
    );
    assert!(game.steps as u32 >= (items as u32 + 1) * TALLY_STEPS + BREAK_STEPS);
}

#[test]
fn a_bonus_city_shows_a_banner_and_chimes() {
    let mut game = playing();
    game.field.cities[3] = false;
    game.field.add_score(BONUS_CITY_POINTS);
    game.take_sounds();
    let mut sounds = Vec::new();
    let mut shown = false;
    while game.field.wave == 1 {
        game.step(STILL);
        sounds.extend(game.take_sounds());
        shown |= game.banner.as_ref().is_some_and(|(t, _)| t == "BONUS CITY");
    }
    assert!(shown);
    assert!(game.field.cities[3]);
    assert!(sounds.contains(&"bonus_city"));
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
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
        let width = layout
            .help
            .iter()
            .map(|line| pixelfont::text_size(line, 1).0)
            .max()
            .unwrap();
        let (x, y) = layout.help_pos;
        rects.push(Rect::new(x, y, width, layout.help.len() as i32 * 12));
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let pause = layout.buttons.iter().find(|b| b.action == "pause").unwrap();
        assert!(pause.rect.w >= 44 && pause.rect.h >= 44, "thumb sized");
        assert_eq!(layout.field_size.0, shield_core::WIDTH as i32);
    }
    assert!(portrait().size.1 > portrait().size.0);
    assert!(landscape().size.0 > landscape().size.1);
}

/// A game in play with something of everything: every kind of threat
/// (at the edges too), bolts, blasts of every kind, a lost city and
/// battery.
fn busy(layout: &Layout) -> Game {
    let mut game = playing_in(layout);
    let mut field = Field::new(5, game.field.height);
    field.start_wave(9);
    game.field.threats = field.plan.iter().map(|s| s.threat).collect();
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        let threat = &mut game.field.threats[i];
        threat.kind = kind;
        threat.pos = Vec2::new(30.0 + i as f32 * 60.0, 60.0 + i as f32 * 20.0);
    }
    game.field.threats[5].pos = Vec2::new(-4.0, 50.0);
    game.field.threats[6].pos = Vec2::new(WIDTH + 2.0, game.field.height);
    let from = game.field.launch_point(1);
    game.field.bolts.push(Bolt {
        battery: 1,
        from,
        pos: Vec2::new(150.0, 100.0),
        target: Vec2::new(120.0, 40.0),
    });
    for (i, kind) in [BlastKind::Shield, BlastKind::Spark, BlastKind::Impact]
        .into_iter()
        .enumerate()
    {
        let y = if kind == BlastKind::Impact {
            game.field.ground_y()
        } else {
            150.0
        };
        let mut blast = Blast::new(Vec2::new(60.0 + i as f32 * 100.0, y), kind);
        blast.age = 5 + i as u32 * 8;
        game.field.blasts.push(blast);
    }
    game.field.cities[2] = false;
    game.field.batteries[0] = Battery::LOST;
    game.field.batteries[2].ammo = 4;
    game
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        let mut game = busy(&layout);
        game.crosshair = Vec2::new(0.0, 0.0);
        game.banner = Some(("WAVE 9".to_string(), game.steps + 10));
        game.sound_on = false;
        for _ in 0..3 {
            game.step(STILL);
            game.draw(&mut canvas, &layout);
        }
        // The other layout's field, as when the phone turns.
        let other = if layout == landscape() {
            portrait()
        } else {
            landscape()
        };
        game.draw(&mut Canvas::new(other.size.0, other.size.1), &other);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.field.stage = Stage::Tally;
        game.draw(&mut canvas, &layout);
        let mut game = playing_in(&layout);
        lose_last_city(&mut game, 123_456);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn cities_glow_and_fall_to_rubble_and_pips_count_bolts() {
    for layout in [landscape(), portrait()] {
        let mut game = playing_in(&layout);
        let sky = game.field.height;
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let ground = game.field.ground_y();
        let (x, y) = layout.to_canvas(Vec2::new(CITY_X[0] - 6.0, ground - 4.0), sky);
        let lit = canvas.get(x, y).unwrap();
        assert!(palette::CITY.contains(&lit), "{lit:?}");
        game.field.cities[0] = false;
        game.draw(&mut canvas, &layout);
        assert_ne!(canvas.get(x, y), Some(lit));
        // The pips under a battery show the bolts left.
        let pips = |canvas: &Canvas| {
            let (x, y) = layout.to_canvas(Vec2::new(BATTERY_X[1], ground), sky);
            (0..BATTERY_AMMO as i32)
                .filter(|i| {
                    let at = (x - 10 + i % 5 * 4 + 1, y + 5 + i / 5 * 6);
                    canvas.get(at.0, at.1) == Some(palette::AMMO[2])
                })
                .count()
        };
        assert_eq!(pips(&canvas), BATTERY_AMMO as usize);
        game.field.batteries[1].ammo = 3;
        game.draw(&mut canvas, &layout);
        assert_eq!(pips(&canvas), 3);
    }
}

#[test]
fn nothing_is_drawn_outside_the_field() {
    for (layout, other) in [(portrait(), landscape()), (landscape(), portrait())] {
        let mut game = playing_in(&other);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let before = canvas.clone();
        for pos in [Vec2::new(2.0, 2.0), Vec2::new(WIDTH - 2.0, 2.0)] {
            let mut blast = Blast::new(pos, BlastKind::Shield);
            blast.age = 20;
            game.field.blasts.push(blast);
        }
        let mut edge = falling_on(&game.field, 1, 0.0);
        edge.kind = Kind::Bomber;
        edge.pos = Vec2::new(-2.0, 3.0);
        game.field.threats.push(edge);
        game.draw(&mut canvas, &layout);
        let field = layout.field_rect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let inside =
                    x >= field.x && y >= field.y && x < field.x + field.w && y < field.y + field.h;
                if !inside {
                    assert_eq!(canvas.get(x, y), before.get(x, y), "({x}, {y})");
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
        Sound::Launch,
        Sound::Burst,
        Sound::Destroyed,
        Sound::CityLost,
        Sound::BatteryLost,
        Sound::Wave,
        Sound::Count,
        Sound::BonusCity,
        Sound::Empty,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "over", "pause", "resume"]) {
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
fn losing_a_city_or_battery_sounds() {
    let mut game = playing();
    game.field.threats = vec![
        falling_on(&game.field, 1, CITY_X[0]),
        falling_on(&game.field, 2, BATTERY_X[2]),
    ];
    game.take_sounds();
    let mut sounds = Vec::new();
    for _ in 0..30 {
        game.step(STILL);
        sounds.extend(game.take_sounds());
    }
    assert!(
        sounds.contains(&"city_lost") && sounds.contains(&"battery_lost"),
        "{sounds:?}"
    );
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
    assert_eq!(game.take_sounds(), ["resume"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Play `game` a while in `layout`, tapping ahead of the first threat now
/// and then.
fn play_a_while(game: &mut Game, layout: &Layout, steps: u32) {
    for i in 0..steps {
        game.step(STILL);
        if i % 45 == 25
            && let Some(threat) = game.field.threats.first().copied()
        {
            let ahead = threat.pos + threat.vel * 20.0;
            let at = layout.to_canvas(ahead, game.field.height);
            tap(game, layout, at);
        }
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("shield") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 3, 12_345);
        for _ in 0..30 {
            game.step(STILL);
        }
        shot(&game, "ready");
        game.handle(Event::Key(Key::Start), &layout);
        // A later wave, so every kind of threat comes; fire now and then.
        game.field.start_wave(8);
        game.field.cities[4] = false;
        game.field.batteries[2].ammo = 4;
        play_a_while(&mut game, &layout, 400);
        game.crosshair = Vec2::new(200.0, 120.0);
        shot(&game, "playing");
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.stage = Stage::Tally;
        game.field.bonus = 1_250;
        game.banner = Some(("WAVE 9".to_string(), game.steps + BANNER_STEPS - 20));
        shot(&game, "tally");
        let mut game = busy(&layout);
        game.crosshair = Vec2::new(250.0, 90.0);
        game.banner = None;
        shot(&game, "everything");
        let mut game = playing_in(&layout);
        lose_last_city(&mut game, 123_456);
        for _ in 0..RESTART_STEPS {
            game.step(STILL);
        }
        shot(&game, "over");
    }
}

/// Every screen the screenshots show, for the colour checks.
fn every_screen(layout: &Layout) -> Vec<Canvas> {
    let mut canvases = Vec::new();
    let mut shoot = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, layout);
        canvases.push(canvas);
    };
    let mut game = Game::new(false, 3, 12_345);
    shoot(&game);
    game.handle(Event::Key(Key::Start), layout);
    game.field.start_wave(8);
    play_a_while(&mut game, layout, 300);
    game.sound_on = false;
    shoot(&game);
    key(&mut game, Key::Pause);
    shoot(&game);
    key(&mut game, Key::Pause);
    game.field.stage = Stage::Tally;
    game.banner = Some(("BONUS CITY".to_string(), game.steps + 30));
    shoot(&game);
    shoot(&busy(layout));
    let mut game = playing_in(layout);
    lose_last_city(&mut game, 123_456);
    for _ in 0..RESTART_STEPS {
        game.step(STILL);
    }
    shoot(&game);
    canvases
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
            assert_eq!(Sprite::new(frame).size(), size, "{name}: frames differ");
        }
    }
    let mut palettes = vec![
        palette::CITY,
        palette::WINDOW,
        palette::BATTERY,
        palette::LENS,
        palette::AMMO,
        palette::RUBBLE,
        palette::MOON,
        palette::GROUND,
        palette::BOLT,
        palette::SHIELD,
        palette::SPARK,
        palette::PLATE_WAVE,
        palette::PLATE_CITY,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
    ];
    palettes.extend(Kind::ALL.map(palette::threat));
    palettes.extend(Kind::ALL.map(palette::head));
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    let loose = [
        palette::GLOW,
        palette::MESA,
        palette::MESA_RIM,
        palette::SMOKE[0],
        palette::SMOKE[1],
    ];
    for color in loose.into_iter().chain(palette::SKY_BANDS) {
        assert!(is_master(color), "{color:?} is not in the palette");
    }
    // Each kind of threat has its own colours, and none are the shield's.
    for (i, a) in Kind::ALL.iter().enumerate() {
        assert_ne!(palette::threat(*a), palette::SHIELD);
        for b in &Kind::ALL[i + 1..] {
            assert_ne!(palette::threat(*a), palette::threat(*b));
        }
    }
}

#[test]
fn sprites_match_their_hit_shapes() {
    let size = |rows: &[&str]| Sprite::new(rows).size();
    // A city is as wide as the ground it covers; a battery's barrel tip is
    // the launch point.
    let city = (2.0 * CITY_HALF) as i32;
    assert_eq!(size(&crate::sprites::CITY).0, city);
    assert_eq!(size(&crate::sprites::CITY_RUBBLE).0, city);
    assert_eq!(size(&crate::sprites::BATTERY).1, BATTERY_HEIGHT as i32);
    // Crossers are as wide as their hit circles.
    let bomber = (2.0 * BOMBER_RADIUS) as i32;
    assert_eq!(size(&crate::sprites::BOMBER[0]).0, bomber);
    let satellite = (2.0 * SATELLITE_RADIUS) as i32;
    assert_eq!(size(&crate::sprites::SATELLITE[0]).0, satellite);
    // A shield fills exactly the circle that destroys things.
    let layout = landscape();
    let mut game = playing();
    let mut blast = Blast::new(Vec2::new(160.0, 100.0), BlastKind::Shield);
    blast.age = shield_core::SHIELD.grow + 1;
    game.field.blasts.push(blast);
    game.banner = None;
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(blast.pos, game.field.height);
    let r = blast.radius() as i32;
    let lit = |dx: i32, dy: i32| {
        canvas
            .get(x + dx, y + dy)
            .is_some_and(|c| palette::SHIELD.contains(&c))
    };
    assert!(lit(r - 1, 0) && lit(-r, 0) && lit(0, r - 1) && lit(0, -r));
    assert!(!lit(r + 2, 0) && !lit(0, -(r + 2)));
}

#[test]
fn every_screen_uses_only_master_colours() {
    for layout in [landscape(), portrait()] {
        for canvas in every_screen(&layout) {
            for y in 0..layout.size.1 {
                for x in 0..layout.size.0 {
                    let color = canvas.get(x, y).unwrap();
                    assert!(is_master(color), "{color:?} at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_text_has_its_letters_in_the_font() {
    let mut texts = vec![
        "GUARD THE CANYON CITIES",
        "TAP OR PRESS SPACE",
        "WARHEAD 25",
        "SPLITTER 50",
        "FAST 75",
        "BOMBER 150",
        "SATELLITE 250",
        "SOUND OFF",
        "BONUS CITY",
        "BONUS 99999",
        "X6",
        "GAME OVER",
        "NEW BEST!",
        "TAP TO PLAY",
        "TAP TO GO ON",
        "PAUSED",
    ];
    for layout in [landscape(), portrait()] {
        texts.extend(layout.help);
        texts.extend(layout.stat_boxes.iter().map(|(name, _)| *name));
        texts.extend(layout.buttons.iter().map(|b| b.label));
    }
    for text in texts {
        assert!(sandbox_ui::pixel::text::drawable(text), "{text:?}");
    }
}
