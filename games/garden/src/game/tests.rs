//! Screen and input tests for Garden.

use super::*;
use crate::palette;
use crate::sprites::{BEETLE, BOT, CRICKET, SEGMENT, SHELL, SNAIL};
use garden_core::{
    CELL, CROSSER_H, CROSSER_W, Crawler, Crosser, DROPPER_H, DROPPER_W, Dropper, JUMPER_H,
    JUMPER_W, Jumper, Mushroom, POP_STEPS, Pop, PopKind, SHOOTER_START, START_LIVES, ZONE_TOP,
};
use sandbox_ui::Canvas;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::sprite::Sprite;
use sandbox_ui::widgets::{SOUND_MIN, center};

const FINGER: PointerId = PointerId::Touch(1);
const SECOND: PointerId = PointerId::Touch(2);
const NOTHING: Held = Held {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
    target: None,
};

fn game() -> Game {
    Game::new(false, 1, 500)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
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

fn drag(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// Park the worm far away so steps do not end the wave or hit the bot.
fn park(game: &mut Game) {
    game.field.crawlers = vec![Crawler::entering(1, true, 20, 0)];
}

/// Lay a worm across the cells either side of the one under the bot's
/// middle (so it still touches the bot after the step's move) and step.
fn hit_bot(game: &mut Game) -> Outcome {
    let (x, y) = game.field.shooter_rect().center();
    let (column, row) = ((x / CELL) as i32, (y / CELL) as i32);
    let mut crawler = Crawler::entering(3, true, 0, row);
    for (i, segment) in crawler.segments.iter_mut().enumerate() {
        let cell = (column + 1 - i as i32, row);
        segment.cell = cell;
        segment.prev = cell;
    }
    game.field.crawlers = vec![crawler];
    // A shot already in the air, so no seed fired this step hits it first.
    game.field.shot = Some((0.0, -5.0));
    game.step(NOTHING)
}

#[test]
fn any_start_key_or_tap_begins_a_game_with_the_start_sound() {
    for start in [Key::Start, Key::Fire, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing, "{start:?}");
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("WAVE 1"));
    }
    let mut game = Game::new(true, 1, 0);
    let layout = portrait();
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
    // The tap that starts does not steer or fire.
    assert_eq!(game.held(NOTHING), NOTHING);
}

#[test]
fn pause_and_resume_sound_and_freeze_the_field() {
    let layout = portrait();
    let mut game = playing();
    game.take_sounds();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let worm = game.field.crawlers.clone();
    for _ in 0..60 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.crawlers, worm);
    press(&mut game, &layout, FINGER, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    // A tap on the field also goes on.
    key(&mut game, Key::Pause);
    game.take_sounds();
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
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
    game.field.score = 900;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));
    let mut game = playing();
    game.field.score = 100;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_last_bot_lost_ends_the_game_and_saves_a_best() {
    let mut game = playing();
    assert_eq!(hit_bot(&mut game), Outcome::Continue);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("BOT DOWN"));
    assert!(game.take_sounds().contains(&"hit"));
    game.field.respawn = 0;
    game.field.lives = 1;
    game.field.score = 900;
    assert_eq!(hit_bot(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(
        sounds.contains(&"over") && !sounds.contains(&"hit"),
        "{sounds:?}"
    );
    // A low score keeps the best, and play again waits a moment.
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Start);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!((game.field.score, game.field.lives), (0, START_LIVES));
    game.field.lives = 1;
    game.field.score = 10;
    assert_eq!(hit_bot(&mut game), Outcome::Continue);
    assert_eq!(game.best, 900);
}

#[test]
fn a_drag_moves_the_bot_by_the_fingers_motion_not_to_the_finger() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        park(&mut game);
        game.field.mushrooms = Default::default();
        let start = game.field.shooter;
        // Down far away, at the top of the field: no jump.
        let at = (layout.field.0 + 20, layout.field.1 + 30);
        press(&mut game, &layout, FINGER, at);
        assert_eq!(game.held(NOTHING).target, Some(start));
        assert!(game.held(NOTHING).fire, "fires while the finger is down");
        drag(&mut game, &layout, FINGER, (at.0 + 30, at.1 - 20));
        assert_eq!(
            game.held(NOTHING).target,
            Some((start.0 + 30.0, start.1 - 20.0))
        );
        for _ in 0..20 {
            game.step(NOTHING);
        }
        assert_eq!(game.field.shooter, (start.0 + 30.0, start.1 - 20.0));
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.held(NOTHING), NOTHING);
    }
}

#[test]
fn a_second_finger_does_not_disturb_the_first() {
    let layout = portrait();
    let mut game = playing();
    park(&mut game);
    game.field.mushrooms = Default::default();
    let start = game.field.shooter;
    press(&mut game, &layout, FINGER, (100, 200));
    drag(&mut game, &layout, FINGER, (110, 200));
    press(&mut game, &layout, SECOND, (250, 400));
    drag(&mut game, &layout, SECOND, (20, 100));
    assert_eq!(game.held(NOTHING).target, Some((start.0 + 10.0, start.1)));
    for _ in 0..10 {
        game.step(NOTHING);
    }
    let there = game.field.shooter;
    assert_eq!(there, (start.0 + 10.0, start.1));
    // The first lifts: the second takes over from where both are.
    game.handle(Event::Release { id: FINGER }, &layout);
    assert_eq!(game.held(NOTHING).target, Some(there));
    drag(&mut game, &layout, SECOND, (15, 100));
    assert_eq!(game.held(NOTHING).target, Some((there.0 - 5.0, there.1)));
    assert!(game.held(NOTHING).fire);
}

#[test]
fn past_an_edge_turning_the_finger_back_moves_at_once() {
    let layout = landscape();
    let mut game = playing();
    let start = game.field.shooter;
    press(&mut game, &layout, FINGER, (300, 300));
    drag(&mut game, &layout, FINGER, (300 - 400, 300));
    assert_eq!(game.held(NOTHING).target.unwrap().0, 0.0);
    drag(&mut game, &layout, FINGER, (300 - 390, 300));
    assert_eq!(game.held(NOTHING).target, Some((10.0, start.1)));
}

#[test]
fn the_mouse_steers_by_hovering_and_its_button_fires() {
    let layout = landscape();
    let mut game = playing();
    park(&mut game);
    game.field.mushrooms = Default::default();
    let to = layout.to_canvas((100.0, 320.0));
    game.handle(Event::Hover(to), &layout);
    let target = (100.0 - SHOOTER_W / 2.0, 320.0 - SHOOTER_H / 2.0);
    assert_eq!(game.held(NOTHING).target, Some(target));
    assert!(!game.held(NOTHING).fire);
    for _ in 0..60 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.shooter, target);
    // Above the patch it goes as high as it may.
    game.handle(Event::Hover(layout.to_canvas((100.0, 10.0))), &layout);
    assert_eq!(game.held(NOTHING).target.unwrap().1, ZONE_TOP);
    press(&mut game, &layout, PointerId::MouseLeft, to);
    assert!(game.held(NOTHING).fire);
    assert!(game.drags.is_empty(), "the mouse does not drag");
    game.handle(
        Event::Release {
            id: PointerId::MouseLeft,
        },
        &layout,
    );
    game.step(NOTHING); // the click's own shot
    assert!(!game.held(NOTHING).fire);
    // A move key takes over from the mouse.
    game.step(Held {
        left: true,
        ..NOTHING
    });
    assert_eq!(game.mouse_target, None);
}

#[test]
fn a_fire_key_tap_between_steps_still_shoots() {
    let mut game = playing();
    park(&mut game);
    game.take_sounds();
    key(&mut game, Key::Fire);
    game.step(NOTHING);
    assert!(game.field.shot.is_some());
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn the_bot_comes_back_at_the_start_and_fingers_steer_it_from_there() {
    let layout = portrait();
    let mut game = playing();
    press(&mut game, &layout, FINGER, (100, 300));
    drag(&mut game, &layout, FINGER, (60, 300));
    hit_bot(&mut game);
    while game.field.respawn > 0 {
        game.step(NOTHING);
    }
    assert_eq!(game.field.shooter, SHOOTER_START);
    assert_eq!(game.held(NOTHING).target, Some(SHOOTER_START));
}

#[test]
fn a_cleared_wave_announces_the_next() {
    let mut game = playing();
    game.field.crawlers.clear();
    game.step(NOTHING);
    assert_eq!(game.field.wave, 1);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("WAVE 2"));
    assert!(game.take_sounds().contains(&"wave"));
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
    assert_eq!(game.take_sounds(), ["chime"]);
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it neither drags the bot nor fires.
        let mut game = playing();
        game.take_sounds();
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.drags.is_empty());
        assert!(!game.fire_queued);
        game.handle(Event::Release { id: FINGER }, &layout);
        press(&mut game, &layout, FINGER, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["chime"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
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
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert_eq!(
            button_at(&layout.buttons, button(&layout, "pause")),
            Some("pause")
        );
        let sound = layout.buttons.iter().find(|b| b.action == SOUND).unwrap();
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
    }
    // Upright is taller than wide, sideways wider than tall.
    assert!(portrait().size.1 > portrait().size.0);
    assert!(landscape().size.0 > landscape().size.1);
}

#[test]
fn sprites_match_their_hit_boxes() {
    let size = |rows: &[&str]| (rows[0].len() as f32, rows.len() as f32);
    assert_eq!(size(&BOT), (SHOOTER_W, SHOOTER_H));
    for rows in &SEGMENT {
        assert_eq!(size(rows), (CELL, CELL));
    }
    for rows in &CRICKET {
        assert_eq!(size(rows), (JUMPER_W, JUMPER_H));
    }
    for rows in &BEETLE {
        assert_eq!(size(rows), (DROPPER_W, DROPPER_H));
    }
    for rows in &SNAIL {
        assert_eq!(size(rows), (CROSSER_W, CROSSER_H));
    }
    assert_eq!(size(&SHELL), (CROSSER_W, CROSSER_H));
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
    for colors in palette::ALL {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
    let blast = palette::LEAVES;
    for color in blast.hot.into_iter().chain(blast.cool).chain(blast.sparks) {
        assert!(is_master(color));
    }
    for color in palette::LOGO.rows.into_iter().chain(palette::TUFT) {
        assert!(is_master(color));
    }
    // Every wave's caps differ from each other and from poison.
    for (i, a) in palette::CAPS.iter().enumerate() {
        assert_ne!(*a, palette::POISON);
        for b in &palette::CAPS[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

/// A game with something of everything on the field.
fn busy(game: &mut Game) {
    for _ in 0..240 {
        game.step(Held {
            fire: true,
            left: game.steps % 100 < 40,
            right: game.steps % 100 >= 60,
            ..NOTHING
        });
    }
    game.field.jumper = Some(Jumper {
        x: 60.0,
        y: 300.0,
        vx: 1.0,
        vy: -1.5,
        cell: (-1, -1),
    });
    game.field.dropper = Some(Dropper {
        x: 200.0,
        y: 150.0,
        row: 12,
    });
    game.field.crosser = Some(Crosser {
        x: 120.0,
        row: 9,
        dir: -1.0,
        column: 10,
        age: 0,
    });
    for (cell, hp, poisoned) in [((3, 9), 1, false), ((7, 9), 2, true), ((15, 14), 3, false)] {
        game.field
            .mushrooms
            .set(cell, Some(Mushroom { hp, poisoned }));
    }
    game.field.shot = Some((150.0, 200.0));
    game.field.pops.push(Pop {
        x: 220.0,
        y: 100.0,
        steps: 10,
        kind: PopKind::Segment,
    });
    game.field.pops.push(Pop {
        x: 80.0,
        y: 260.0,
        steps: 12,
        kind: PopKind::Creature(500),
    });
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 1, 99_999);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Start);
        busy(&mut game);
        game.draw(&mut canvas, &layout);
        let (x, y) = layout.to_canvas(game.field.shooter);
        assert_eq!(canvas.get(x + 4, y), Some(palette::BOT[2]), "bot hat tip");
        let (x, y) = layout.to_canvas((150.0, 200.0));
        assert_eq!(canvas.get(x, y), Some(palette::SEED[2]), "seed tip");
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        hit_bot(&mut game);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Sound);
        game.draw(&mut canvas, &layout);
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.score = 123_456;
        game.field.next_extra = u32::MAX;
        hit_bot(&mut game);
        game.draw(&mut canvas, &layout);
        assert_eq!(game.phase, Phase::Over);
    }
}

#[test]
fn every_screen_uses_only_master_colours() {
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(false, 3, 4_321);
        let mut screens = vec![];
        let mut shoot = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            screens.push(canvas);
        };
        shoot(&game);
        key(&mut game, Key::Start);
        busy(&mut game);
        game.sound_on = false;
        shoot(&game);
        hit_bot(&mut game);
        game.step(NOTHING);
        shoot(&game);
        for canvas in screens {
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
fn toadstools_show_their_damage_and_poison() {
    let layout = landscape();
    let area = layout.field_rect();
    let draw = |mushroom: Mushroom| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let at = (area.x + 24, area.y + 24);
        draw::draw_mushroom(&mut canvas, at, mushroom, palette::caps(0), area);
        canvas
    };
    let stages: Vec<Canvas> = (1..=4)
        .map(|hp| {
            draw(Mushroom {
                hp,
                poisoned: false,
            })
        })
        .collect();
    for (i, a) in stages.iter().enumerate() {
        for b in &stages[i + 1..] {
            assert_ne!(a, b, "each stage looks different");
        }
    }
    assert_ne!(
        draw(Mushroom::WHOLE),
        draw(Mushroom {
            poisoned: true,
            ..Mushroom::WHOLE
        })
    );
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        park(&mut game);
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Creatures coming in at the edges, bursts in the corners.
        game.field.jumper = Some(Jumper {
            x: -JUMPER_W + 3.0,
            y: FIELD_H - JUMPER_H,
            vx: 1.0,
            vy: 1.0,
            cell: (-1, -1),
        });
        game.field.dropper = Some(Dropper {
            x: FIELD_W - 4.0,
            y: -DROPPER_H + 2.0,
            row: -1,
        });
        game.field.crosser = Some(Crosser {
            x: FIELD_W - 3.0,
            row: 4,
            dir: -1.0,
            column: COLUMNS_OFF,
            age: 0,
        });
        game.field.crawlers = vec![Crawler::entering(6, false, 0, 0)];
        game.field.crawlers[0].progress = 0.5;
        for (x, y) in [(1.0, 1.0), (FIELD_W - 1.0, FIELD_H - 1.0)] {
            for kind in [PopKind::Shooter, PopKind::Creature(1000)] {
                game.field.pops.push(Pop {
                    x,
                    y,
                    steps: POP_STEPS / 2,
                    kind,
                });
            }
        }
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let area = layout.field_rect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                if !sandbox_ui::widgets::contains(area, (x, y)) {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

/// A column off the field to the right.
const COLUMNS_OFF: i32 = garden_core::COLUMNS + 1;

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Shot,
        Sound::MushroomHit,
        Sound::MushroomCleared,
        Sound::SegmentHit,
        Sound::Split,
        Sound::Jumper,
        Sound::Dropper,
        Sound::Crosser,
        Sound::Poison,
        Sound::CreatureHit,
        Sound::PlayerHit,
        Sound::Restore,
        Sound::WaveClear,
        Sound::ExtraLife,
    ];
    let played = table.map(sound_name);
    for (i, name) in played.iter().enumerate() {
        assert!(!played[i + 1..].contains(name), "{name} for two sounds");
    }
    for name in played
        .iter()
        .chain(&["start", "over", "pause", "resume", "chime"])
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
    // The often-heard ones are short; the snail's sound fits between its
    // repeats.
    let length = |name: &str| {
        let samples = &sounds[names.iter().position(|&n| n == name).unwrap()].1;
        samples.len() as f32 / sfx::SAMPLE_RATE as f32
    };
    assert!(length("shot") <= 0.06 && length("mushroom") <= 0.06);
    assert!(length("crosser") <= garden_core::CROSSER_SOUND_EVERY as f32 / 60.0);
}

#[test]
fn every_text_has_its_letters_in_the_font() {
    let mut texts = vec![
        "GARDEN",
        "GUARD THE VEGETABLE PATCH",
        "TAP OR PRESS SPACE",
        "WORM: HEAD 100, BODY 10",
        "CRICKET: UP TO 1000",
        "BEETLE 200: PLANTS",
        "SNAIL 1000: POISONS",
        "SOUND OFF",
        "EXTRA LIFE",
        "BOT DOWN",
        "WAVE 99",
        "GAME OVER",
        "NEW BEST!",
        "TAP TO PLAY",
        "TAP TO GO ON",
        "PAUSED",
        "GO ON",
        ">",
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

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("garden") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 12_345);
        for _ in 0..30 {
            game.step(NOTHING);
        }
        shot(&game, "ready");
        key(&mut game, Key::Start);
        for _ in 0..30 {
            game.step(NOTHING);
        }
        shot(&game, "banner");
        busy(&mut game);
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        hit_bot(&mut game);
        for _ in 0..6 {
            game.step(NOTHING);
        }
        shot(&game, "hit");
        // A later wave in its own colours.
        game.field.respawn = 0;
        game.field.wave = 3;
        game.field.crawlers.clear();
        game.step(NOTHING);
        for _ in 0..200 {
            game.step(Held {
                fire: true,
                ..NOTHING
            });
        }
        shot(&game, "wave5");
        game.field.respawn = 0;
        game.field.lives = 1;
        game.field.next_extra = u32::MAX;
        hit_bot(&mut game);
        assert_eq!(game.phase, Phase::Over);
        shot(&game, "over");
    }
}
