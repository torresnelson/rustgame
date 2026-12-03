//! Screen and input tests for the arena.

use super::*;
use crate::palette;
use arena_core::{Bullet, Spark, Warning};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::SOUND_MIN;

const LEFT_THUMB: PointerId = PointerId::Touch(1);
const RIGHT_THUMB: PointerId = PointerId::Touch(2);
const NO_KEYS: Keys = Keys {
    up: false,
    down: false,
    left: false,
    right: false,
    aim_up: false,
    aim_down: false,
    aim_left: false,
    aim_right: false,
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play, its first wave held back.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.arena.between = 1_000_000;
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

fn pad(layout: &Layout, i: usize) -> (i32, i32) {
    center(layout.pads[i].1)
}

fn enemy(kind: Kind, pos: Vec2) -> Enemy {
    Enemy {
        kind,
        pos,
        vel: Vec2::ZERO,
        hp: kind.hp(),
        flash: 0,
        reload: 50,
        turn: 100,
        side: 1.0,
        age: 3,
    }
}

/// Lose the last life to a slime on the robot.
fn lose_last_life(game: &mut Game, score: u32) -> Outcome {
    game.arena.lives = 1;
    game.arena.score = score;
    game.arena.player.invulnerable = 0;
    let at = game.arena.player.pos;
    game.arena.enemies.push(enemy(Kind::Chaser, at));
    let outcome = game.step(NO_KEYS, &landscape());
    assert_eq!(game.phase, Phase::Over);
    outcome
}

#[test]
fn enter_space_p_or_a_tap_starts_with_the_start_sound() {
    for start in [Key::Start, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        // The tap that starts holds no stick.
        slide(&mut game, &layout, LEFT_THUMB, (0, 0));
        assert_eq!(game.input(NO_KEYS, &layout), Input::default());
    }
}

#[test]
fn two_thumbs_walk_and_fire_at_once_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let (lx, ly) = pad(&layout, 0);
        let (rx, ry) = pad(&layout, 1);
        let throw = STICK_RADIUS as i32;
        press(&mut game, &layout, LEFT_THUMB, (lx, ly));
        press(&mut game, &layout, RIGHT_THUMB, (rx, ry));
        slide(&mut game, &layout, LEFT_THUMB, (lx + throw, ly));
        slide(&mut game, &layout, RIGHT_THUMB, (rx, ry - throw));
        let input = game.input(NO_KEYS, &layout);
        assert_eq!(input.mv, Vec2::new(1.0, 0.0));
        assert_eq!(input.aim, Some(Vec2::new(0.0, -1.0)));
        let start = game.arena.player.pos;
        game.step(NO_KEYS, &layout);
        assert!(game.arena.player.pos.x > start.x);
        assert_eq!(game.arena.bullets.len(), 1);
        assert!(game.arena.bullets[0].vel.y < 0.0);
        // Lift the left thumb: the right one still fires.
        game.handle(Event::Release { id: LEFT_THUMB }, &layout);
        let input = game.input(NO_KEYS, &layout);
        assert_eq!(input.mv, Vec2::ZERO);
        assert!(input.aim.is_some());
    }
}

#[test]
fn a_thumb_sliding_across_the_middle_keeps_its_stick() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let split = layout.split_x() as i32;
        press(
            &mut game,
            &layout,
            LEFT_THUMB,
            (split - 20, pad(&layout, 0).1),
        );
        slide(
            &mut game,
            &layout,
            LEFT_THUMB,
            (split + 60, pad(&layout, 0).1),
        );
        let input = game.input(NO_KEYS, &layout);
        assert_eq!(input.mv, Vec2::new(1.0, 0.0), "still walking");
        assert_eq!(input.aim, None, "not aiming");
    }
}

#[test]
fn the_mouse_held_aims_at_the_cursor_and_fires() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let robot = layout.to_canvas(game.arena.player.pos);
        let target = (robot.0 + 60, robot.1);
        press(&mut game, &layout, PointerId::MouseLeft, target);
        let aim = game.input(NO_KEYS, &layout).aim.unwrap().normalized();
        assert!(aim.x > 0.99, "{aim:?}");
        slide(
            &mut game,
            &layout,
            PointerId::MouseLeft,
            (robot.0, robot.1 + 60),
        );
        let aim = game.input(NO_KEYS, &layout).aim.unwrap().normalized();
        assert!(aim.y > 0.99, "{aim:?}");
        game.step(NO_KEYS, &layout);
        assert_eq!(game.arena.bullets.len(), 1);
        game.handle(
            Event::Release {
                id: PointerId::MouseLeft,
            },
            &layout,
        );
        assert_eq!(game.input(NO_KEYS, &layout).aim, None);
    }
}

#[test]
fn held_keys_take_over_from_the_thumbs() {
    let layout = landscape();
    let mut game = playing();
    let (rx, ry) = pad(&layout, 1);
    press(&mut game, &layout, RIGHT_THUMB, (rx, ry));
    slide(&mut game, &layout, RIGHT_THUMB, (rx - 40, ry));
    let keys = Keys {
        aim_up: true,
        down: true,
        ..NO_KEYS
    };
    let input = game.input(keys, &layout);
    assert_eq!(input.aim, Some(Vec2::new(0.0, -1.0)));
    assert_eq!(input.mv, Vec2::new(0.0, 1.0));
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        assert!(game.touches.is_empty(), "pausing lets go of every thumb");
        let player = game.arena.player;
        game.step(
            Keys {
                up: true,
                ..NO_KEYS
            },
            &layout,
        );
        assert_eq!(game.arena.player, player, "frozen");
        press(&mut game, &layout, LEFT_THUMB, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        press(&mut game, &layout, LEFT_THUMB, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Paused);
        game.handle(Event::Key(Key::Start), &layout);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
    }
}

#[test]
fn a_tap_while_paused_goes_on() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    press(&mut game, &layout, LEFT_THUMB, pad(&layout, 1));
    assert_eq!(game.phase, Phase::Playing);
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
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.arena.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));

    let mut game = playing();
    game.arena.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn a_new_best_is_saved_and_a_low_score_keeps_the_old_one() {
    let mut game = playing();
    assert_eq!(lose_last_life(&mut game, 900), Outcome::Save);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"over") && !sounds.contains(&"player_hit"));

    let mut game = playing();
    assert_eq!(lose_last_life(&mut game, 100), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
    let mut game = playing();
    assert_eq!(lose_last_life(&mut game, 500), Outcome::Continue, "equal");
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let layout = landscape();
    let mut game = playing();
    lose_last_life(&mut game, 70);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS, &layout);
    }
    game.take_sounds();
    press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["start"]);
    assert_eq!(game.arena.score, 0);
    assert_eq!(game.arena.lives, arena_core::START_LIVES);
    assert_eq!(game.arena.wave, 0);
}

#[test]
fn waves_and_pickups_show_banners_with_their_sounds() {
    let layout = landscape();
    let mut game = playing();
    game.arena.between = 1;
    game.take_sounds();
    game.step(NO_KEYS, &layout);
    let banner = |game: &Game| game.banner.as_ref().map(|(text, _)| text.clone());
    assert_eq!(banner(&game).as_deref(), Some("WAVE 1"));
    assert!(game.take_sounds().contains(&"wave"));

    let pos = game.arena.player.pos;
    game.arena.pickups.push(Pickup {
        pos,
        power: Power::Triple,
        life: 50,
    });
    game.step(NO_KEYS, &layout);
    assert_eq!(banner(&game).as_deref(), Some("TRIPLE SHOT"));
    assert!(game.take_sounds().contains(&"pickup"));

    game.arena.pending.clear();
    game.arena.warnings.clear();
    game.arena.enemies.clear();
    game.step(NO_KEYS, &layout);
    assert_eq!(banner(&game).as_deref(), Some("WAVE CLEAR"));
    assert!(game.take_sounds().contains(&"clear"));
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
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, LEFT_THUMB, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it holds no stick.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, LEFT_THUMB, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.touches.is_empty());
        game.handle(Event::Release { id: LEFT_THUMB }, &layout);
        press(&mut game, &layout, LEFT_THUMB, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Shot,
        Sound::Hit,
        Sound::Death,
        Sound::Split,
        Sound::EnemyShot,
        Sound::Pickup,
        Sound::Life,
        Sound::PlayerHit,
        Sound::Wave,
        Sound::Clear,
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
    // The shot plays up to 15 times a second: it must be short.
    let shot = &sounds.iter().find(|(name, _)| *name == "shot").unwrap().1;
    assert!(shot.len() < sfx::SAMPLE_RATE as usize / 15);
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
        rects.extend(layout.pads.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
        if !layout.help.is_empty() {
            let width = layout
                .help
                .iter()
                .map(|line| pixelfont::text_size(line, 1).0)
                .max()
                .unwrap();
            let (x, y) = layout.help_pos;
            rects.push(Rect::new(x, y, width, layout.help.len() as i32 * 12));
        }
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let pause = layout.buttons.iter().find(|b| b.action == "pause");
        assert!(pause.unwrap().rect.h >= 44);
        let sound = layout.buttons.iter().find(|b| b.action == SOUND);
        let sound = sound.unwrap().rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        let mut names: Vec<&str> = layout.stat_boxes.iter().map(|&(n, _)| n).collect();
        names.sort_unstable();
        for name in ["LIVES", "MULTI", "SCORE", "WAVE"] {
            assert!(names.contains(&name), "{name}");
        }
    }
}

#[test]
fn the_thumb_pads_sit_in_their_halves_with_room_for_a_stick() {
    for layout in [landscape(), portrait()] {
        let split = layout.split_x() as i32;
        let [(move_name, move_pad), (aim_name, aim_pad)] = layout.pads;
        assert_eq!((move_name, aim_name), ("MOVE", "AIM"));
        assert!(move_pad.x + move_pad.w <= split);
        assert!(aim_pad.x >= split);
        let reach = 2 * STICK_RADIUS as i32;
        for pad in [move_pad, aim_pad] {
            assert!(pad.w >= reach && pad.h >= reach, "{pad:?}");
        }
    }
    // Upright, the thumbs go under the arena.
    let layout = portrait();
    let bottom = layout.frame().y + layout.frame().h;
    assert!(layout.pads.iter().all(|&(_, pad)| pad.y >= bottom));
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        // Every kind near the walls and corners, hit and not, warnings at
        // every gate, pickups, bullets, shots, sparks, sticks and a banner.
        let arena = &mut game.arena;
        let corners = [
            Vec2::new(6.0, 6.0),
            Vec2::new(FLOOR_W - 5.0, 5.0),
            Vec2::new(11.0, FLOOR_H - 11.0),
            Vec2::new(FLOOR_W - 8.0, FLOOR_H - 8.0),
            Vec2::new(150.0, 40.0),
            Vec2::new(40.0, 128.0),
        ];
        let kinds = [
            Kind::Chaser,
            Kind::Wanderer,
            Kind::Splitter,
            Kind::Bit,
            Kind::Shooter,
            Kind::Brute,
        ];
        for (i, (kind, pos)) in kinds.into_iter().zip(corners).enumerate() {
            let mut enemy = enemy(kind, pos);
            enemy.flash = (i % 2) as u32 * 3;
            enemy.age = i as u32 * 7;
            arena.enemies.push(enemy);
        }
        for (i, gate) in Gate::ALL.into_iter().enumerate() {
            arena.warnings.push(Warning {
                gate,
                kind: kinds[i],
                timer: 1 + i as u32 * 5,
            });
        }
        for (i, power) in [Power::Rapid, Power::Triple, Power::Life]
            .into_iter()
            .enumerate()
        {
            arena.pickups.push(Pickup {
                pos: Vec2::new(30.0 + 40.0 * i as f32, 220.0),
                power,
                life: 200,
            });
        }
        arena.bullets.push(Bullet {
            pos: Vec2::new(0.5, 0.5),
            vel: Vec2::new(5.0, 0.0),
        });
        arena.shots.push(Bullet {
            pos: Vec2::new(FLOOR_W - 1.0, FLOOR_H - 1.0),
            vel: Vec2::new(1.0, 0.0),
        });
        for life in [20, 10, 2] {
            arena.sparks.push(Spark {
                pos: Vec2::new(FLOOR_W - 0.5, 50.0),
                vel: Vec2::ZERO,
                life,
            });
        }
        arena.player.rapid = 300;
        arena.player.triple = 50;
        game.banner = Some(("WAVE 9".to_string(), game.steps + 10));
        press(&mut game, &layout, LEFT_THUMB, (2, layout.size.1 - 2));
        press(&mut game, &layout, RIGHT_THUMB, (layout.size.0 - 2, 2));
        slide(&mut game, &layout, LEFT_THUMB, (-50, layout.size.1 + 50));
        game.sound_on = false;
        game.draw(&mut canvas, &layout);
        // The robot on every edge.
        for pos in corners {
            game.arena.player.pos = pos;
            game.draw(&mut canvas, &layout);
        }
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        lose_last_life(&mut game, 123_456);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn a_warning_flashes_its_gate() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let gate = gate_rect(&layout, Gate::Left);
    let (x, y) = center(gate);
    game.draw(&mut canvas, &layout);
    assert_eq!(canvas.get(x, y), Some(BLACK), "an open gate is dark");
    let colours: Vec<Option<Rgb>> = (1..=20)
        .map(|timer| {
            game.arena.warnings = vec![Warning {
                gate: Gate::Left,
                kind: Kind::Chaser,
                timer,
            }];
            game.draw(&mut canvas, &layout);
            canvas.get(x, y)
        })
        .collect();
    assert!(colours.contains(&Some(RED)) && colours.contains(&Some(GOLD)));
}

#[test]
fn the_robot_blinks_while_it_cannot_be_hit() {
    let layout = landscape();
    let mut game = playing();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let (x, y) = layout.to_canvas(game.arena.player.pos);
    let visible: Vec<bool> = (0..24)
        .map(|steps| {
            game.arena.player.invulnerable = steps;
            game.draw(&mut canvas, &layout);
            canvas.get(x, y + 1) == Some(palette::ROBOT[1])
        })
        .collect();
    assert!(visible[0], "drawn when not blinking");
    assert!(visible.contains(&false));
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("arena") else {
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
            game.step(NO_KEYS, &layout);
        }
        shot(&game, "banner");
        // Walk and fire round the floor for a while.
        for i in 0..400u32 {
            let keys = Keys {
                up: (i / 60) % 4 == 0,
                down: (i / 60) % 4 == 2,
                left: (i / 60) % 4 == 3,
                right: (i / 60) % 4 == 1,
                aim_up: (i / 25) % 4 == 0,
                aim_right: (i / 25) % 4 == 1,
                aim_down: (i / 25) % 4 == 2,
                aim_left: (i / 25) % 4 == 3,
            };
            game.step(keys, &layout);
            if game.phase != Phase::Playing {
                break;
            }
        }
        shot(&game, "playing");
        let mut muted = playing();
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        // Every kind, warnings at the gates, pickups and shots.
        let mut busy = playing();
        busy.steps = 1_000;
        let arena = &mut busy.arena;
        let kinds = [
            Kind::Chaser,
            Kind::Wanderer,
            Kind::Splitter,
            Kind::Bit,
            Kind::Shooter,
            Kind::Brute,
        ];
        for (i, kind) in kinds.into_iter().enumerate() {
            let mut enemy = enemy(kind, Vec2::new(40.0 + 50.0 * i as f32, 40.0));
            enemy.age = i as u32 * 7;
            enemy.flash = if i == 2 { 3 } else { 0 };
            arena.enemies.push(enemy);
        }
        for (i, gate) in Gate::ALL.into_iter().enumerate() {
            arena.warnings.push(Warning {
                gate,
                kind: kinds[i],
                timer: 12 + i as u32 * 5,
            });
        }
        for (i, power) in [Power::Rapid, Power::Triple, Power::Life]
            .into_iter()
            .enumerate()
        {
            arena.pickups.push(Pickup {
                pos: Vec2::new(130.0 + 30.0 * i as f32, 200.0),
                power,
                life: 300,
            });
        }
        for i in 0..4 {
            arena.bullets.push(Bullet {
                pos: Vec2::new(180.0 + 10.0 * i as f32, 128.0),
                vel: Vec2::new(5.0, 0.0),
            });
        }
        arena.shots.push(Bullet {
            pos: Vec2::new(200.0, 100.0),
            vel: Vec2::new(-1.0, 0.0),
        });
        for k in 0..8u32 {
            let angle = k as f32 * 0.8;
            arena.sparks.push(Spark {
                pos: Vec2::new(120.0 + 6.0 * angle.cos(), 150.0 + 6.0 * angle.sin()),
                vel: Vec2::ZERO,
                life: 4 + k * 2,
            });
        }
        arena.player.rapid = 300;
        arena.player.facing = Vec2::new(1.0, 0.0);
        shot(&busy, "busy");
        key(&mut busy, Key::Pause);
        shot(&busy, "paused");
        key(&mut busy, Key::Pause);
        lose_last_life(&mut busy, 4_321);
        shot(&busy, "over");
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
        palette::FLOOR,
        palette::BRICK,
        palette::CAP,
        palette::GATE,
        palette::GLOW,
        palette::ROBOT,
        palette::VISOR,
        palette::GUN,
        palette::MUZZLE,
        palette::BOLT,
        palette::SLIME,
        palette::DRONE,
        palette::BLOB,
        palette::TURRET,
        palette::BRUTE,
        palette::CORE,
        palette::EYES,
        palette::PELLET,
        palette::RAPID,
        palette::TRIPLE,
        palette::LIFE,
        palette::PLATE,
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
}

#[test]
fn sprites_match_their_hit_circles() {
    use crate::sprites::{ROBOT_BACK, ROBOT_FRONT, ROBOT_SIDE};
    use arena_core::PICKUP_RADIUS;
    let diameter = |radius: f32| (2.0 * radius) as i32;
    // The circles, as in the rules.
    let radii = [
        (Kind::Chaser, 6.0),
        (Kind::Wanderer, 5.0),
        (Kind::Splitter, 8.0),
        (Kind::Bit, 4.0),
        (Kind::Shooter, 6.0),
        (Kind::Brute, 11.0),
    ];
    for (kind, radius) in radii {
        assert_eq!(kind.radius(), radius);
        for frame in draw::enemy_art(kind).0 {
            let size = Sprite::new(frame).size();
            assert_eq!(size, (diameter(radius), diameter(radius)), "{kind:?}");
        }
    }
    assert_eq!(PLAYER_RADIUS, 5.0);
    for frame in ROBOT_FRONT.iter().chain(&ROBOT_BACK).chain(&ROBOT_SIDE) {
        let size = Sprite::new(frame).size();
        assert_eq!(size, (diameter(PLAYER_RADIUS), diameter(PLAYER_RADIUS)));
    }
    assert_eq!(PICKUP_RADIUS, 6.0);
    for power in [Power::Rapid, Power::Triple, Power::Life] {
        let size = Sprite::new(draw::pickup_art(power).0).size();
        assert_eq!(size, (diameter(PICKUP_RADIUS), diameter(PICKUP_RADIUS)));
    }
}

#[test]
fn nothing_on_the_floor_draws_over_the_walls() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.arena.player.pos = Vec2::new(150.0, 128.0);
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Every kind pressed into the corners and edges, shots and
        // pickups at the walls, the robot firing at an edge.
        let spots = [
            Vec2::new(1.0, 1.0),
            Vec2::new(FLOOR_W - 1.0, 1.0),
            Vec2::new(1.0, FLOOR_H - 1.0),
            Vec2::new(FLOOR_W - 1.0, FLOOR_H - 1.0),
            Vec2::new(FLOOR_W / 2.0 + 30.0, 1.0),
            Vec2::new(1.0, FLOOR_H / 2.0 + 30.0),
        ];
        let kinds = [
            Kind::Chaser,
            Kind::Wanderer,
            Kind::Splitter,
            Kind::Bit,
            Kind::Shooter,
            Kind::Brute,
        ];
        for (kind, pos) in kinds.into_iter().zip(spots) {
            game.arena.enemies.push(enemy(kind, pos));
            game.arena.pickups.push(Pickup {
                pos,
                power: Power::Life,
                life: 300,
            });
            game.arena.shots.push(Bullet {
                pos,
                vel: Vec2::ZERO,
            });
            game.arena.bullets.push(Bullet {
                pos,
                vel: Vec2::ZERO,
            });
        }
        game.arena.player.pos = Vec2::new(FLOOR_W - 2.0, FLOOR_H / 2.0 + 40.0);
        game.arena.player.facing = Vec2::new(1.0, 0.0);
        game.arena.player.cooldown = arena_core::FIRE_COOLDOWN;
        game.banner = Some(("WAVE 2".to_string(), game.steps + 50));
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let field = layout.field_rect();
        let frame = layout.frame();
        for y in frame.y - 4..frame.y + frame.h + 4 {
            for x in frame.x - 4..frame.x + frame.w + 4 {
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
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "MOVE ONE WAY, FIRE ANOTHER",
        "TAP OR PRESS ENTER",
        "SLIMES AND BLOBS CHASE",
        "TURRETS SHOOT BACK",
        "R: RAPID FIRE",
        "3: TRIPLE SHOT",
        "BEST 1234",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "SCORE 1234",
        "NEW BEST!",
        "TAP TO PLAY",
        "RAPID",
        "TRIPLE",
        "SOUND OFF",
        "MOVE",
        "AIM",
        "X8",
        "RAPID FIRE",
        "TRIPLE SHOT",
        "EXTRA LIFE",
        "WAVE 12",
        "WAVE CLEAR",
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
