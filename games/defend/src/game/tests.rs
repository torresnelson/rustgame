//! Screen and input tests for defend.

use super::*;
use crate::palette;
use defend_core::{
    BREAK_STEPS, DOME_RADIUS, Interceptor, MAX_AIM_Y, RESTORE_POINTS, TALLY_STEPS, TARGET_HEIGHT,
    TOWER_AMMO, Tower,
};
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::SOUND_MIN;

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

/// A game in play with nothing in the sky or still to come.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.field.plan.clear();
    game.field.threats.clear();
    game
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A warhead just above the dome or tower at `x`.
fn falling_on(x: f32) -> Threat {
    let start = Vec2::new(x, 190.0);
    Threat {
        id: 99,
        kind: Kind::Warhead,
        start,
        pos: start,
        vel: Vec2::new(0.0, 2.0),
        target: Vec2::new(x, GROUND_Y - TARGET_HEIGHT),
        split_y: 0.0,
        children: 0,
        timer: 0,
    }
}

/// Lose the last dome with `score` and step until the game is over.
fn lose_last_dome(game: &mut Game, score: u32) -> Outcome {
    game.field.score = score;
    game.field.domes = [false, false, true, false, false, false];
    game.field.plan.clear();
    game.field.threats = vec![falling_on(DOME_X[2])];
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
        assert!(
            game.field.interceptors.is_empty(),
            "the start does not fire"
        );
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        tap(&mut game, &layout, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.field.interceptors.is_empty());
    }
}

#[test]
fn a_tap_fires_at_that_point_from_the_nearest_tower() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.take_sounds();
        let field = layout.field_rect();
        tap(&mut game, &layout, (field.x + 20, field.y + 100));
        let shot = game.field.interceptors[0];
        assert_eq!(shot.tower, 0);
        assert_eq!(shot.target, Vec2::new(20.5, 100.5));
        assert_eq!(game.crosshair, shot.target);
        tap(&mut game, &layout, (field.x + 300, field.y + 30));
        assert_eq!(game.field.interceptors[1].tower, 2);
        assert_eq!(game.take_sounds(), ["launch", "launch"]);
        // Below the domes' tops the aim is raised; off the field nothing.
        tap(&mut game, &layout, (field.x + 160, field.y + 235));
        assert_eq!(game.field.interceptors[2].target.y, MAX_AIM_Y);
        tap(&mut game, &layout, (field.x - 30, field.y + 50));
        assert_eq!(game.field.interceptors.len(), 3);
    }
}

#[test]
fn keys_fire_from_the_chosen_tower_at_the_crosshair() {
    let mut game = playing();
    game.crosshair = Vec2::new(30.0, 40.0);
    key(&mut game, Key::FireFrom(2));
    key(&mut game, Key::FireFrom(1));
    key(&mut game, Key::Fire);
    let towers: Vec<usize> = game.field.interceptors.iter().map(|s| s.tower).collect();
    assert_eq!(towers, [2, 1, 0]);
    assert!(
        game.field
            .interceptors
            .iter()
            .all(|s| s.target == game.crosshair)
    );
}

#[test]
fn an_empty_tower_clicks() {
    let mut game = playing();
    game.field.towers[0].ammo = 0;
    game.take_sounds();
    key(&mut game, Key::FireFrom(0));
    assert_eq!(game.take_sounds(), ["empty"]);
    assert!(game.field.interceptors.is_empty());
}

#[test]
fn arrows_and_the_mouse_move_the_crosshair() {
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
    assert_eq!(game.crosshair.y, MAX_AIM_Y, "kept above the domes");
    let field = layout.field_rect();
    game.handle(
        Event::Hover {
            pos: (field.x + 50, field.y + 60),
        },
        &layout,
    );
    assert_eq!(game.crosshair, Vec2::new(50.5, 60.5));
    assert!(game.field.interceptors.is_empty(), "hovering does not fire");
}

#[test]
fn pause_by_key_or_button_freezes_the_field_with_sounds() {
    let layout = portrait();
    let mut game = playing();
    game.field.threats = vec![falling_on(100.0)];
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
    assert!(game.field.interceptors.is_empty());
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
    assert_eq!(lose_last_dome(&mut game, 900), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    assert!(game.take_sounds().contains(&"over"));

    let mut game = playing();
    assert_eq!(lose_last_dome(&mut game, 100), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
    let mut game = playing();
    assert_eq!(
        lose_last_dome(&mut game, 500),
        Outcome::Continue,
        "equal is not beaten"
    );
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    lose_last_dome(&mut game, 70);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(STILL);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.score, 0);
    assert_eq!(game.field.domes_left(), 6);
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
    let items = (3 * TOWER_AMMO + 6) as usize;
    assert_eq!(sounds.iter().filter(|&&s| s == "count").count(), items);
    assert_eq!(game.field.score, 3 * TOWER_AMMO * 5 + 600);
    assert!(sounds.contains(&"wave"));
    assert_eq!(
        game.banner.as_ref().map(|(text, _)| text.as_str()),
        Some("WAVE 2")
    );
    assert!(game.steps as u32 >= (items as u32 + 1) * TALLY_STEPS + BREAK_STEPS);
}

#[test]
fn a_restored_dome_shows_a_banner() {
    let mut game = playing();
    game.field.domes[3] = false;
    game.field.score = RESTORE_POINTS - 1;
    game.take_sounds();
    let mut sounds = Vec::new();
    while game.field.wave == 1 {
        game.step(STILL);
        sounds.extend(game.take_sounds());
        if game
            .banner
            .as_ref()
            .is_some_and(|(t, _)| t == "DOME RESTORED")
        {
            break;
        }
    }
    assert!(game.field.domes[3]);
    assert!(sounds.contains(&"restore"));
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
        let sound = layout.buttons.iter().find(|b| b.action == SOUND).unwrap();
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
        // The whole field shows, at its own aspect.
        let field = layout.field_rect();
        assert_eq!((field.w, field.h), (320, 240));
    }
    assert!(portrait().size.1 > portrait().size.0);
    assert!(landscape().size.0 > landscape().size.1);
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Every kind of threat, at the edges too, shots, blasts of every
        // kind, lost domes and towers, a banner.
        let mut field = Field::new(5);
        field.start_wave(9);
        game.field.threats = field.plan.iter().map(|s| s.threat).collect();
        game.field.threats[0].pos = Vec2::new(-4.0, 50.0);
        game.field.threats[1].pos = Vec2::new(FIELD_W + 2.0, FIELD_H);
        game.field.interceptors.push(Interceptor {
            tower: 1,
            from: launch_point(1),
            pos: Vec2::new(150.0, 100.0),
            target: Vec2::new(0.0, 0.0),
        });
        for (i, kind) in [BlastKind::Burst, BlastKind::Chain, BlastKind::Impact]
            .into_iter()
            .enumerate()
        {
            let mut blast = Blast::new(Vec2::new(i as f32 * 150.0, 220.0), kind);
            blast.age = 5 + i as u32 * 10;
            game.field.blasts.push(blast);
        }
        game.field.domes[2] = false;
        game.field.towers[0] = Tower {
            standing: false,
            ammo: 0,
        };
        game.crosshair = Vec2::new(0.0, 0.0);
        game.banner = Some(("WAVE 9".to_string(), game.steps + 10));
        game.sound_on = false;
        for _ in 0..3 {
            game.step(STILL);
            game.draw(&mut canvas, &layout);
        }
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.field.stage = Stage::Tally;
        game.draw(&mut canvas, &layout);
        let mut game = playing();
        lose_last_dome(&mut game, 123_456);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn domes_glow_and_fall_to_rubble() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(Vec2::new(DOME_X[0] + 4.0, GROUND_Y - 3.0));
    let lit = canvas.get(x, y).unwrap();
    assert!(palette::DOME.contains(&lit), "{lit:?}");
    game.field.domes[0] = false;
    game.draw(&mut canvas, &layout);
    assert_ne!(canvas.get(x, y), Some(lit));
    // The ammo pips under a tower show what is left.
    let pips = |canvas: &Canvas| {
        let (x, y) = layout.to_canvas(Vec2::new(TOWER_X[1], GROUND_Y));
        (0..TOWER_AMMO as i32)
            .filter(|i| canvas.get(x - 8 + i % 5 * 4, y + 3 + i / 5 * 6) == Some(palette::AMMO[2]))
            .count()
    };
    assert_eq!(pips(&canvas), TOWER_AMMO as usize);
    game.field.towers[1].ammo = 3;
    game.draw(&mut canvas, &layout);
    assert_eq!(pips(&canvas), 3);
}

#[test]
fn nothing_is_drawn_outside_the_field() {
    let layout = portrait();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let before = canvas.clone();
    let mut blast = Blast::new(Vec2::new(2.0, 2.0), BlastKind::Burst);
    blast.age = 20;
    game.field.blasts.push(blast);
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

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Launch,
        Sound::Burst,
        Sound::Destroyed,
        Sound::Chain,
        Sound::DomeLost,
        Sound::TowerLost,
        Sound::Wave,
        Sound::Count,
        Sound::Restore,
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
fn losing_a_dome_or_tower_sounds() {
    let mut game = playing();
    game.field.threats = vec![falling_on(DOME_X[0]), falling_on(TOWER_X[2])];
    let mut threat = game.field.threats[1];
    threat.id = 100;
    game.field.threats[1] = threat;
    game.take_sounds();
    let mut sounds = Vec::new();
    for _ in 0..30 {
        game.step(STILL);
        sounds.extend(game.take_sounds());
    }
    assert!(
        sounds.contains(&"dome_lost") && sounds.contains(&"tower_lost"),
        "{sounds:?}"
    );
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it fires nothing.
        let mut game = playing();
        game.take_sounds();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["resume"], "the same chime as the key");
        assert!(game.field.interceptors.is_empty());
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
    assert_eq!(game.take_sounds(), ["resume"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("defend") else {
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
        key(&mut game, Key::Start);
        // A later wave, so every kind of threat comes; fire now and then.
        game.field.start_wave(6);
        game.field.domes[4] = false;
        game.field.towers[2].ammo = 4;
        for i in 0..420u32 {
            game.step(STILL);
            if i % 50 == 25 {
                let target = game.field.threats.first().map(|t| t.pos);
                if let Some(pos) = target {
                    let at = layout.to_canvas(Vec2::new(pos.x, pos.y + 12.0));
                    tap(&mut game, &layout, at);
                }
            }
        }
        game.crosshair = Vec2::new(200.0, 120.0);
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.field.stage = Stage::Tally;
        game.field.bonus = 1_250;
        game.banner = Some(("WAVE 7".to_string(), game.steps + BANNER_STEPS - 20));
        shot(&game, "tally");
        let mut game = playing();
        lose_last_dome(&mut game, 123_456);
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
    key(&mut game, Key::Start);
    game.field.start_wave(6);
    game.field.domes[4] = false;
    game.field.towers[0] = Tower {
        standing: false,
        ammo: 0,
    };
    for i in 0..300u32 {
        game.step(STILL);
        if i % 50 == 25 {
            let target = game.field.threats.first().map(|t| t.pos);
            if let Some(pos) = target {
                let at = layout.to_canvas(Vec2::new(pos.x, pos.y + 12.0));
                tap(&mut game, layout, at);
            }
        }
    }
    for (i, kind) in [BlastKind::Burst, BlastKind::Chain, BlastKind::Impact]
        .into_iter()
        .enumerate()
    {
        let mut blast = Blast::new(Vec2::new(60.0 + i as f32 * 100.0, 150.0), kind);
        blast.age = 4 + i as u32 * 8;
        game.field.blasts.push(blast);
    }
    game.sound_on = false;
    shoot(&game);
    key(&mut game, Key::Pause);
    shoot(&game);
    key(&mut game, Key::Pause);
    game.field.stage = Stage::Tally;
    game.banner = Some(("DOME RESTORED".to_string(), game.steps + 30));
    shoot(&game);
    let mut game = playing();
    lose_last_dome(&mut game, 123_456);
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
        palette::DOME,
        palette::WINDOW,
        palette::TOWER,
        palette::AMMO,
        palette::RUBBLE,
        palette::MOON,
        palette::PLANET,
        palette::TRAIL,
        palette::BURST,
        palette::CHAIN,
        palette::PLATE_WAVE,
        palette::PLATE_RESTORE,
        palette::LOGO.rows[..3].try_into().unwrap(),
        palette::LOGO.rows[4..].try_into().unwrap(),
    ];
    let kinds = [Kind::Warhead, Kind::Splitter, Kind::Streak, Kind::Drone];
    palettes.extend(kinds.map(palette::threat));
    palettes.extend(kinds.map(palette::head));
    for colors in palettes {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    let loose = [palette::RIDGE, palette::SMOKE[0], palette::SMOKE[1]];
    for color in loose.into_iter().chain(palette::GLOW) {
        assert!(is_master(color), "{color:?} is not in the palette");
    }
    // Each kind of threat has its own colours.
    for (i, a) in kinds.iter().enumerate() {
        for b in &kinds[i + 1..] {
            assert_ne!(palette::threat(*a), palette::threat(*b));
        }
    }
}

#[test]
fn sprites_match_their_hit_shapes() {
    let size = |rows: &[&str]| Sprite::new(rows).size();
    // A dome is its radius wide each way and tall; a tower its height.
    let dome = (2.0 * DOME_RADIUS) as i32;
    assert_eq!(size(&crate::sprites::DOME), (dome, DOME_RADIUS as i32));
    assert_eq!(
        size(&crate::sprites::DOME_RUBBLE),
        (dome, DOME_RADIUS as i32)
    );
    assert_eq!(
        size(&crate::sprites::TOWER).1,
        defend_core::TOWER_HEIGHT as i32
    );
    // A drone is as wide as its hit circle.
    let drone = (2.0 * defend_core::DRONE_RADIUS) as i32;
    assert_eq!(size(&crate::sprites::DRONE[0]).0, drone);
    // A burst fills exactly the circle that destroys things.
    let layout = landscape();
    let mut game = playing();
    let mut blast = Blast::new(Vec2::new(160.0, 100.0), BlastKind::Burst);
    blast.age = defend_core::BURST.grow + 1;
    game.field.blasts.push(blast);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(blast.pos);
    let r = blast.radius() as i32;
    let lit = |dx: i32, dy: i32| {
        canvas
            .get(x + dx, y + dy)
            .is_some_and(|c| palette::BURST.contains(&c))
    };
    assert!(lit(0, 0) && lit(r - 3, 0) && lit(-(r - 3), 0) && lit(0, r - 3));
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
        "KEEP THE MOON DOMES SAFE",
        "TAP OR PRESS SPACE",
        "METEOR 25",
        "SPLITTER 50",
        "STREAK 75",
        "DRONE 150",
        "SOUND OFF",
        "DOME RESTORED",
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
