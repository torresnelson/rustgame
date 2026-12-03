//! Screen and input tests for Burrow.

use super::*;
use crate::palette;
use burrow_core::thumbs::STICK_RADIUS;
use burrow_core::{
    Boulder, CHARGE_STEPS, DEATH_STEPS, Enemy, Fall, Mover, PUFF_STEPS, Puff, PuffKind, Shot, State,
};
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::widgets::{SOUND_MIN, center};

const LEFT_THUMB: PointerId = PointerId::Touch(1);
const RIGHT_THUMB: PointerId = PointerId::Touch(2);
const NO_KEYS: Keys = Keys {
    up: false,
    down: false,
    left: false,
    right: false,
    fire: false,
};

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game in play, its enemies held back.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    game.world.spawn_timer = 1_000_000;
    game.take_sounds();
    game
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
}

fn slide(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

fn pad(layout: &Layout, i: usize) -> (i32, i32) {
    center(layout.pads[i].1)
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

fn beetle(pos: (i32, i32), digging: u32) -> Enemy {
    Enemy {
        mover: Mover::at(pos),
        digging,
        until_dig: 1_000_000,
        age: 3,
    }
}

/// Lose the last life to a beetle on the mole and wait for game over.
fn lose_last_life(game: &mut Game, score: u32) -> Outcome {
    game.world.lives = 1;
    game.world.score = score;
    let at = game.world.player.mover.cell;
    game.world.enemies.push(beetle(at, 0));
    let mut outcome = Outcome::Continue;
    for _ in 0..DEATH_STEPS + 2 {
        let now = game.step(NO_KEYS);
        if now != Outcome::Continue {
            outcome = now;
        }
    }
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
        assert!(game.banner.is_some(), "LEVEL 1");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        // The tap that starts holds no stick.
        slide(&mut game, &layout, LEFT_THUMB, (0, 0));
        assert_eq!(game.input(NO_KEYS), Input::default());
    }
}

#[test]
fn a_thumb_steers_while_another_fires_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let (lx, ly) = pad(&layout, 0);
        let (rx, ry) = pad(&layout, 1);
        press(&mut game, &layout, LEFT_THUMB, (lx, ly));
        press(&mut game, &layout, RIGHT_THUMB, (rx, ry));
        assert_eq!(game.input(NO_KEYS).dir, None, "a landing thumb is still");
        slide(&mut game, &layout, LEFT_THUMB, (lx - 20, ly + 3));
        let input = game.input(NO_KEYS);
        assert_eq!(input.dir, Some(Dir::Left));
        assert!(input.fire);
        // The fire thumb slides into the left half: still fire only.
        slide(&mut game, &layout, RIGHT_THUMB, (10, ry));
        let input = game.input(NO_KEYS);
        assert_eq!((input.dir, input.fire), (Some(Dir::Left), true));
        game.step(NO_KEYS);
        assert!(game.world.shot.is_some(), "fired");
        game.handle(Event::Release { id: RIGHT_THUMB }, &layout);
        assert!(!game.input(NO_KEYS).fire);
        game.handle(Event::Release { id: LEFT_THUMB }, &layout);
        assert_eq!(game.input(NO_KEYS), Input::default());
    }
}

#[test]
fn a_stick_thumb_sliding_over_the_middle_keeps_steering() {
    let layout = landscape();
    let mut game = playing();
    let split = layout.split_x();
    press(&mut game, &layout, LEFT_THUMB, (split - 10, 150));
    slide(&mut game, &layout, LEFT_THUMB, (split + 60, 150));
    let input = game.input(NO_KEYS);
    assert_eq!(input.dir, Some(Dir::Right));
    assert!(!input.fire);
}

#[test]
fn the_newest_direction_key_wins() {
    let mut game = playing();
    let right = Keys {
        right: true,
        ..NO_KEYS
    };
    assert_eq!(game.input(right).dir, Some(Dir::Right));
    let both = Keys { up: true, ..right };
    assert_eq!(game.input(both).dir, Some(Dir::Up), "up is newer");
    assert_eq!(game.input(both).dir, Some(Dir::Up));
    assert_eq!(game.input(right).dir, Some(Dir::Right), "up let go");
    assert_eq!(game.input(NO_KEYS).dir, None);
    let fire = Keys {
        fire: true,
        ..NO_KEYS
    };
    assert!(game.input(fire).fire);
}

#[test]
fn keys_dig_and_fire() {
    let mut game = playing();
    let start = game.world.player.mover.cell;
    let down = Keys {
        down: true,
        ..NO_KEYS
    };
    for _ in 0..30 {
        game.step(down);
    }
    assert!(game.world.player.mover.cell.1 > start.1);
    assert!(game.take_sounds().contains(&"dig"));
    let fire = Keys {
        fire: true,
        ..NO_KEYS
    };
    game.world.player.charge = CHARGE_STEPS;
    game.step(fire);
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let before = game.world.player.mover;
    let left = Keys {
        left: true,
        ..NO_KEYS
    };
    for _ in 0..20 {
        game.step(left);
    }
    assert_eq!(game.world.player.mover, before, "nothing moves");
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    press(&mut game, &layout, LEFT_THUMB, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Paused);
    press(&mut game, &layout, LEFT_THUMB, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["pause", "resume"]);
    // A tap anywhere while paused goes on.
    key(&mut game, Key::Pause);
    press(&mut game, &layout, RIGHT_THUMB, (100, 600));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    let mut desktop = playing();
    assert_eq!(key(&mut desktop, Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, 1, 0);
    key(&mut web, Key::Start);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.world.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert!(game.new_best);
    assert_eq!(game.best, 900);
    let mut game = playing();
    game.world.score = 100;
    key(&mut game, Key::Escape);
    assert!(!game.new_best);
    assert_eq!(game.best, 500);
}

#[test]
fn a_new_best_is_saved_and_a_low_score_keeps_the_old_one() {
    let mut game = playing();
    assert_eq!(lose_last_life(&mut game, 1_200), Outcome::Save);
    assert_eq!(game.best, 1_200);
    assert!(game.new_best);
    assert!(game.take_sounds().contains(&"over"));
    let mut game = playing();
    assert_eq!(lose_last_life(&mut game, 100), Outcome::Continue);
    assert_eq!(game.best, 500);
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let mut game = playing();
    lose_last_life(&mut game, 10);
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.world.score, 0);
    assert_eq!(game.world.lives, burrow_core::LIVES);
}

#[test]
fn a_cleared_level_shows_banners_and_the_next_level() {
    let mut game = playing();
    for cell in &mut game.world.cells {
        cell.crystal = false;
    }
    let next = game.world.player.mover.cell;
    let right = (next.0 + 1, next.1);
    game.world.cells[(right.1 * COLS + right.0) as usize].crystal = true;
    let go = Keys {
        right: true,
        ..NO_KEYS
    };
    for _ in 0..12 {
        game.step(go);
    }
    assert_eq!(game.banner.as_ref().unwrap().0, "LEVEL CLEAR");
    assert!(game.take_sounds().contains(&"clear"));
    for _ in 0..burrow_core::CLEAR_STEPS {
        game.step(NO_KEYS);
    }
    assert_eq!(game.world.level, 2);
    assert_eq!(game.banner.as_ref().unwrap().0, "LEVEL 2");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, RIGHT_THUMB, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it holds no stick and fires nothing.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, RIGHT_THUMB, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.thumbs.stick().is_none() && !game.thumbs.fire());
        game.handle(Event::Release { id: RIGHT_THUMB }, &layout);
        press(&mut game, &layout, RIGHT_THUMB, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["crystal"], "the same chime as the key");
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
    assert_eq!(game.take_sounds(), ["crystal"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Dig,
        Sound::Crystal,
        Sound::Streak,
        Sound::Wobble,
        Sound::Fall,
        Sound::Land,
        Sound::Gold,
        Sound::Push,
        Sound::Shot,
        Sound::EnemyDown,
        Sound::Digger,
        Sound::PlayerDown,
        Sound::Clear,
        Sound::ExtraLife,
        Sound::GameOver,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "pause", "resume"]) {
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
    // Digging plays all the time: short and soft.
    let dig = &sounds.iter().find(|(name, _)| *name == "dig").unwrap().1;
    assert!(dig.len() < sfx::SAMPLE_RATE as usize / 15);
    assert!(dig.iter().all(|s| s.abs() <= 0.2));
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
            assert!(a.y >= 3, "room for a box title: {a:?}");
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
        assert_eq!(
            names,
            ["BEST", "CHARGE", "CRYSTALS", "LEVEL", "LIVES", "SCORE"]
        );
        // The logo sits over the frame.
        let (w, h) = pixelfont::text_size("BURROW", 2);
        let (cx, top) = layout.logo_pos;
        assert!(top + h + 2 < layout.frame().y);
        assert!(cx - w / 2 >= 0 && cx + w / 2 <= layout.size.0);
    }
}

#[test]
fn the_thumb_pads_sit_in_their_halves_with_room_for_a_stick() {
    for layout in [landscape(), portrait()] {
        let split = layout.split_x();
        let [(move_name, move_pad), (fire_name, fire_pad)] = layout.pads;
        assert_eq!((move_name, fire_name), ("MOVE", "FIRE"));
        assert!(move_pad.x + move_pad.w <= split);
        assert!(fire_pad.x >= split);
        let reach = 2 * STICK_RADIUS;
        for pad in [move_pad, fire_pad] {
            assert!(pad.w >= reach && pad.h >= reach, "{pad:?}");
        }
    }
    let layout = portrait();
    let bottom = layout.frame().y + layout.frame().h;
    assert!(layout.pads.iter().all(|&(_, pad)| pad.y >= bottom));
}

/// A busy field: every kind of thing, some at the edges.
fn busy(game: &mut Game) {
    let world = &mut game.world;
    world.enemies = vec![
        beetle((0, 0), 0),
        beetle((COLS - 1, ROWS - 1), 100),
        beetle((5, 3), 0),
        beetle((8, 3), 50),
    ];
    world.enemies[2].mover.dir = Some(Dir::Left);
    world.enemies[2].mover.progress = 5;
    world.enemies[2].mover.total = 14;
    world.boulders.push(Boulder {
        mover: Mover::at((COLS - 1, 0)),
        fall: Fall::Wobbling(10),
    });
    world.boulders.push(Boulder {
        mover: Mover::at((0, ROWS - 1)),
        fall: Fall::Resting,
    });
    world.cells[(2 * COLS + 2) as usize].gold = true;
    world.shot = Some(Shot {
        pos: (CELL / 2 + 2, 7 * CELL + 8),
        dir: Dir::Left,
        cell: (0, 7),
    });
    for (i, kind) in [
        PuffKind::Enemy,
        PuffKind::Player,
        PuffKind::Rubble,
        PuffKind::Points,
    ]
    .into_iter()
    .enumerate()
    {
        world.puffs.push(Puff {
            center: (60 + 60 * i as i32, 140),
            age: 4 + i as u32 * 3,
            kind,
            points: if i == 1 { 0 } else { 500 },
        });
    }
    world.player.charge = 70;
    world.spawn_timer = 20;
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        busy(&mut game);
        press(&mut game, &layout, LEFT_THUMB, (2, layout.size.1 - 2));
        slide(&mut game, &layout, LEFT_THUMB, (-50, layout.size.1 + 50));
        press(&mut game, &layout, RIGHT_THUMB, (layout.size.0 - 2, 2));
        game.sound_on = false;
        game.world.lives = 30;
        game.draw(&mut canvas, &layout);
        // The mole every way at the corners.
        for (cell, facing) in [
            ((0, 0), Dir::Up),
            ((COLS - 1, 0), Dir::Left),
            ((0, ROWS - 1), Dir::Down),
            ((COLS - 1, ROWS - 1), Dir::Right),
        ] {
            game.world.player.mover = Mover::at(cell);
            game.world.player.facing = facing;
            game.draw(&mut canvas, &layout);
        }
        game.world.state = State::Dying(10);
        game.draw(&mut canvas, &layout);
        game.world.state = State::Play;
        game.world.player.charge = CHARGE_STEPS;
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.world.enemies.clear();
        lose_last_life(&mut game, 123_456);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banner = None;
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        busy(&mut game);
        for p in &mut game.world.puffs {
            p.center = (2, 2);
            p.age = PUFF_STEPS / 3;
        }
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.world.player.charge = 0;
        game.draw(&mut full, &layout);
        let field = layout.field_rect();
        let (w, h) = layout.size;
        for y in 0..h {
            for x in 0..w {
                let on_field =
                    x >= field.x && x < field.x + field.w && y >= field.y && y < field.y + field.h;
                let charge = layout
                    .stat_boxes
                    .iter()
                    .any(|&(name, r)| name == "CHARGE" && overlaps(r, Rect::new(x, y, 1, 1)));
                let fire = overlaps(layout.pads[1].1, Rect::new(x, y, 1, 1));
                if !on_field && !charge && !fire {
                    assert_eq!(empty.get(x, y), full.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn the_charge_box_fills_as_the_lamp_charges() {
    let layout = landscape();
    let mut game = playing();
    let rect = layout
        .stat_boxes
        .iter()
        .find(|b| b.0 == "CHARGE")
        .unwrap()
        .1;
    let lit = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        (rect.x..rect.x + rect.w)
            .filter(|&x| canvas.get(x, rect.y + 20) == Some(sandbox_ui::pixel::palette::SKY))
            .count()
    };
    game.world.player.charge = 0;
    let empty = lit(&game);
    game.world.player.charge = CHARGE_STEPS / 2;
    let half = lit(&game);
    assert!(half > empty + 20, "{empty} {half}");
}

#[test]
fn a_wobbling_boulder_shakes() {
    let layout = landscape();
    let mut game = playing();
    game.world.boulders = vec![Boulder {
        mover: Mover::at((3, 1)),
        fall: Fall::Wobbling(20),
    }];
    let frames: Vec<Canvas> = (0..12)
        .map(|_| {
            game.steps += 1;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        })
        .collect();
    assert!(frames.windows(2).any(|w| w[0] != w[1]));
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("burrow") else {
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
        for _ in 0..30 {
            game.step(NO_KEYS);
        }
        shot(&game, "banner");
        // Dig about for a while, firing now and then.
        let ways = [
            Keys {
                down: true,
                ..NO_KEYS
            },
            Keys {
                left: true,
                ..NO_KEYS
            },
            Keys {
                up: true,
                ..NO_KEYS
            },
            Keys {
                right: true,
                ..NO_KEYS
            },
        ];
        for i in 0..700u32 {
            let mut keys = ways[(i / 50) as usize % 4];
            keys.fire = i % 90 == 0;
            game.step(keys);
            if game.phase != Phase::Playing {
                break;
            }
        }
        shot(&game, "playing");
        let mut muted = playing();
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        let mut busy_game = playing();
        busy_game.steps = 1_000;
        busy(&mut busy_game);
        busy_game.world.player.mover = Mover::at((10, 3));
        busy_game.world.player.facing = Dir::Right;
        shot(&busy_game, "busy");
        key(&mut busy_game, Key::Pause);
        shot(&busy_game, "paused");
        key(&mut busy_game, Key::Pause);
        busy_game.world.enemies.clear();
        lose_last_life(&mut busy_game, 4_321);
        shot(&busy_game, "over");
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
    for palette in palette::all() {
        assert!(palette.iter().all(|&c| is_master(c)), "{palette:?}");
    }
    let logo = palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn actors_fill_one_cell() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        let actor = matches!(
            name,
            "BEETLE" | "BOULDER" | "DIRT" | "DEN" | "GOLD" | "EYE" | "PINCERS"
        ) || name.starts_with("SIDE")
            || name.starts_with("FRONT");
        if actor {
            assert_eq!(size, (CELL, CELL), "{name}");
        }
    }
}

#[test]
fn every_text_drawn_uses_the_font() {
    use sandbox_ui::pixel::text::drawable;
    for layout in [landscape(), portrait()] {
        for line in layout.help {
            assert!(drawable(line), "{line}");
        }
        for (name, _) in &layout.stat_boxes {
            assert!(drawable(name));
        }
    }
    for text in [
        "DIG DEEP, GRAB EVERY CRYSTAL",
        "COLLECT EVERY CRYSTAL",
        "DROP BOULDERS ON BEETLES",
        "DIGGERS TUNNEL STRAIGHT AT YOU",
        "A LONG FALL LEAVES GOLD",
        "LEVEL CLEAR",
        "EXTRA LIFE",
        "READY",
    ] {
        assert!(drawable(text), "{text}");
    }
}
