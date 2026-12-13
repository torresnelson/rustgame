//! Rocks under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()`, the screenshot set's hard
//! pixels, colours and text, the touch targets, the flash rate of a
//! loss storm, colour-blind pairs, the effects, the juice, the attract
//! demo, and the `evidence` and `screenshots` writers.

use super::*;
use crate::{sounds, sprites};
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::{BLACK, DEEP_VIOLET, SPACE};
use sandbox_ui::pixel::registry::{
    ART_MARGIN, check_budgets, check_colors, check_draws_inside, check_frames, check_layers,
    check_master, check_sizes,
};
use sandbox_ui::pixel::{cvd, shots::Shots};
use sandbox_ui::widgets::{
    check_decision_text, check_game_over, check_mute, check_prompts, check_text,
};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of decisions: start, restart, going on from a pause, and
/// the game over panel's score and best (the HUD's `SCORE` and `BEST`
/// are `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 5] = ["START", "AGAIN", "GO ON", "SCORE", "BEST"];

/// One screen of the set: its name, canvas (text recorded), layout and
/// the input whose words it shows.
struct Screen {
    name: String,
    canvas: Canvas,
    layout: Layout,
    input: InputKind,
}

fn draw(game: &Game, layout: &Layout) -> Canvas {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    canvas.record_text(true);
    game.draw(&mut canvas, layout);
    canvas
}

/// A game mid-wave with every size of rock about, blasts going off and
/// points rising.
fn busy(input: InputKind) -> Game {
    let mut game = Game::new(false, 7, 12_345);
    game.input = input;
    key(&mut game, Key::Start);
    game.field.rocks = vec![
        rock_at(Vec2::new(60.0, 60.0), Size::Large),
        rock_at(Vec2::new(300.0, 80.0), Size::Large),
        rock_at(Vec2::new(250.0, 220.0), Size::Medium),
        rock_at(Vec2::new(90.0, 230.0), Size::Medium),
        rock_at(Vec2::new(180.0, 100.0), Size::Small),
        rock_at(Vec2::new(150.0, 200.0), Size::Small),
    ];
    for (i, rock) in game.field.rocks.iter_mut().enumerate() {
        rock.seed = 30 + i as u32;
        rock.angle = i as f32 * 0.9;
    }
    // Shots into the small rock and a medium one.
    let ship = game.field.ship.as_mut().unwrap();
    ship.shield = 0;
    ship.angle = 0.3;
    ship.thrusting = true;
    for (from, to) in [
        ((180.0, 130.0), (180.0, 100.0)),
        ((250.0, 250.0), (250.0, 220.0)),
    ] {
        let (from, to) = (Vec2::new(from.0, from.1), Vec2::new(to.0, to.1));
        game.field.shots.push(Shot {
            pos: from,
            vel: (to - from) * 0.25,
            life: 20,
        });
    }
    for _ in 0..8 {
        game.step(Held {
            thrust: true,
            ..NOTHING
        });
    }
    game
}

/// Every screen the screenshots show, in both layouts, for keys and for
/// touch: ready, the demo, playing (busy), a banner, paused, muted and
/// game over (once the restart line shows).
fn screenshot_set() -> Vec<Screen> {
    let mut set = Vec::new();
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
            let mut add = |screen: &str, game: &Game| {
                set.push(Screen {
                    name: format!("{name}-{word}-{screen}"),
                    canvas: draw(game, &layout),
                    layout: layout.clone(),
                    input,
                });
            };
            let mut game = Game::new(false, 7, 12_345);
            game.input = input;
            for _ in 0..30 {
                game.step(NOTHING);
            }
            add("ready", &game);
            for _ in 0..ATTRACT_IDLE + 240 {
                game.step(NOTHING);
            }
            add("demo", &game);
            let mut game = busy(input);
            add("playing", &game);
            game.banner = Some(("WAVE 2".to_string(), game.steps + BANNER_STEPS - 20));
            add("banner", &game);
            game.banner = None;
            key(&mut game, Key::Pause);
            add("paused", &game);
            key(&mut game, Key::Pause);
            game.sound_on = false;
            add("muted", &game);
            game.sound_on = true;
            game.field.ship = Some(Ship::new());
            lose_last_ship(&mut game, 12_340);
            for _ in 0..RESTART_STEPS {
                game.step(NOTHING);
            }
            add("over", &game);
        }
    }
    set
}

/// The screens, saved when `RUSTGAME_SHOTS` names a folder (see the
/// `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = Shots::from_env("rocks") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of losses: a ship lost every few steps for two
/// seconds, the screen flash gated.
fn loss_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing();
    game.field.lives = 9;
    (0..120)
        .map(|_| {
            game.field.lives = game.field.lives.max(2);
            if let Some(ship) = game.field.ship.as_mut() {
                ship.shield = 0;
                let at = ship.pos;
                game.field.rocks.push(rock_at(at, Size::Small));
            } else {
                game.field.ship = Some(Ship::new());
                game.field.ship.as_mut().unwrap().shield = 0;
            }
            game.step(NOTHING);
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, layout);
            canvas
        })
        .collect()
}

#[test]
fn the_art_keeps_the_kit_budgets() {
    let art = sprites::art();
    let mut misses = check_layers(&art);
    misses.extend(check_budgets(&art));
    misses.extend(check_frames(&art));
    misses.extend(check_master(&art));
    misses.extend(check_draws_inside(&art));
    misses.extend(check_sizes(&art, sprites::hit_box, ART_MARGIN));
    misses.extend(check_colors(&palette::named()));
    assert!(misses.is_empty(), "{misses:#?}");
    // Every actor with a hit box has one, and the rocks and ship do.
    for name in ["ship", "shot", "rock_large", "rock_medium", "rock_small"] {
        assert!(sprites::hit_box(name).is_some(), "{name}");
    }
}

#[test]
fn every_screen_is_hard_master_and_in_budget() {
    let set = screenshot_set();
    let mut misses = Vec::new();
    let mut fields = Vec::new();
    for shot in &set {
        misses.extend(
            check_hard(&shot.canvas)
                .into_iter()
                .map(|m| format!("{}: {m}", shot.name)),
        );
        let (w, h) = shot.canvas.size();
        if let Some(off) = off_master(&shot.canvas, Rect::new(0, 0, w, h)).first() {
            misses.push(format!("{}: off master {off:?}", shot.name));
        }
        fields.push((
            shot.name.as_str(),
            colours(&shot.canvas, shot.layout.field_rect()),
        ));
    }
    misses.extend(check_colour_budget(
        &fields,
        FIELD_COLOURS,
        FIELD_SHARE,
        FIELD_MAX,
    ));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn rocks_stand_out_on_every_ground() {
    let threats: Vec<(&str, palette::Palette)> = Size::ALL
        .into_iter()
        .map(|size| (sprites::rock_name(size), palette::rock(size)))
        .collect();
    let misses = check_stand_out(&threats, &palette::GROUNDS, BLACK);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_ship_and_the_rocks_stay_apart_for_colour_blind_players() {
    let ship = palette::SHIP[1];
    let mut pairs = Vec::new();
    for size in Size::ALL {
        pairs.push((
            "ship",
            ship,
            sprites::rock_name(size),
            palette::rock(size)[1],
        ));
    }
    pairs.push(("shot", palette::SHOT[2], "space", SPACE));
    pairs.push(("shot", palette::SHOT[2], "nebula", DEEP_VIOLET));
    let misses = cvd::check_pairs(&pairs);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_screen_reads_on_a_phone_in_the_words_of_its_input() {
    let mut misses = Vec::new();
    for shot in screenshot_set() {
        let said = shot.canvas.said();
        let name = &shot.name;
        let mut add =
            |found: Vec<String>| misses.extend(found.into_iter().map(|m| format!("{name}: {m}")));
        add(check_text(said, &shot.canvas, CAP_FLOOR_CSS));
        add(check_decision_text(said, &DECISIONS));
        add(check_prompts(said, shot.input));
        if name.ends_with("-over") {
            add(check_game_over(said));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_controls_are_thumb_sized_and_the_rest_reachable() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let play: Vec<(&str, Rect)> = layout
            .buttons
            .iter()
            .filter(|b| CONTROLS.contains(&b.action))
            .map(|b| (b.action, b.rect))
            .collect();
        misses.extend(check_targets(&play, layout.size, TARGET_CSS));
        let mut all: Vec<(&str, Rect)> =
            layout.buttons.iter().map(|b| (b.action, b.rect)).collect();
        all.push(("motion", Game::new(false, 1, 0).motion_button(&layout)));
        misses.extend(check_targets(
            &all[..all.len() - 1],
            layout.size,
            TARGET_FLOOR_CSS,
        ));
        misses.extend(check_targets(
            &all[all.len() - 1..],
            layout.size,
            TARGET_FLOOR_CSS,
        ));
        misses.extend(check_mute(&all, layout.size));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_storm_of_losses_flashes_under_three_a_second() {
    let layout = landscape();
    let field = layout.field_rect();
    let lums: Vec<f32> = loss_storm(&layout)
        .iter()
        .map(|c| mean_luminance(c, field))
        .collect();
    let worst = worst_second(&flashes(&lums));
    assert!(worst <= FLASH_LIMIT, "{worst} flashes in a second");
}

#[test]
fn every_effect_is_clean_and_in_range() {
    let misses = sfx::measure::check_effects(&sounds::sounds(), &[]);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_music_sheet_is_complete() {
    let tracks = cues::tracks(&crate::songs::songs());
    let names = cue_names(&crate::songs::songs());
    let mut misses = sandbox_ui::music::kit::check_sheet(&tracks, &names);
    misses.extend(sandbox_ui::music::kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn losing_the_ship_stops_shakes_and_flashes_the_field() {
    let layout = landscape();
    let mut game = playing();
    game.field.lives = 3;
    let ship = game.field.ship.as_mut().unwrap();
    ship.shield = 0;
    let at = ship.pos;
    game.field.rocks = vec![rock_at(at, Size::Small)];
    game.step(NOTHING);
    assert!(game.field.ship.is_none());
    assert_eq!(game.stop.left, LOSS_STOP);
    assert_eq!(game.shake.reach(), LOSS_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    // The field holds still while stopped.
    let sparks = game.field.sparks.clone();
    game.step(NOTHING);
    assert_eq!(game.field.sparks, sparks);
    // Reduced motion: no jolt.
    let mut a = Canvas::new(layout.size.0, layout.size.1);
    game.motion = Motion::REDUCED;
    game.draw(&mut a, &layout);
    game.shake = Shake::default();
    let mut b = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut b, &layout);
    let field = layout.field_rect();
    for y in field.y + 4..field.y + field.h - 4 {
        for x in field.x + 4..field.x + field.w - 4 {
            if a.get(x, y) != b.get(x, y) {
                // The reduced flash border is the only difference.
                assert!(x < field.x + 2 || y < field.y + 2, "({x}, {y})");
            }
        }
    }
}

#[test]
fn a_broken_rock_pops_its_points() {
    let mut game = playing();
    let ahead = middle() + Vec2::new(0.0, -40.0);
    let mut far = rock_at(Vec2::new(20.0, 20.0), Size::Large);
    far.seed = 10;
    game.field.rocks = vec![rock_at(ahead, Size::Medium), far];
    for _ in 0..30 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    let texts: Vec<&str> = game
        .popups
        .live(game.steps)
        .map(|p| p.text.as_str())
        .collect();
    assert!(texts.contains(&"50"), "{texts:?}");
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.field.rocks.truncate(2);
    assert_eq!(game.cue(), Cue::Hurry);
    game.field.rocks.clear();
    game.field.wave = 5;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.field.rocks.clear();
    for _ in 0..2 {
        game.step(NOTHING);
    }
    lose_last_ship(&mut game, 0);
    assert_eq!(game.cue(), Cue::Silent);
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing();
    game.take_jingles();
    lose_last_ship(&mut game, 900);
    let asked = game.take_jingles();
    assert_eq!(asked, [Jingle::Over, Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, true), [Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, false), [Jingle::Over]);
    assert_eq!(jingles_to_play(&[Jingle::Clear], true), [Jingle::Clear]);
}

#[test]
fn clearing_a_wave_plays_the_clear_jingle() {
    let mut game = playing();
    game.take_jingles();
    game.field.rocks = vec![rock_at(middle() + Vec2::new(0.0, -40.0), Size::Small)];
    for _ in 0..30 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    assert!(game.field.rocks.is_empty());
    assert_eq!(game.take_jingles(), [Jingle::Clear]);
}

#[test]
fn the_title_plays_a_demo_when_left_alone_and_any_input_ends_it() {
    let layout = portrait();
    let mut game = game();
    for _ in 0..ATTRACT_IDLE - 1 {
        game.step(NOTHING);
    }
    assert!(!game.demo());
    game.step(NOTHING);
    assert!(game.demo(), "a demo at exactly the idle mark");
    for _ in 0..300 {
        game.step(NOTHING);
    }
    assert!(game.field.score > 0 || !game.booms.is_empty() || !game.field.shots.is_empty());
    assert!(
        game.take_sounds().is_empty() && game.take_jingles().is_empty(),
        "a quiet demo"
    );
    // A tap ends it and is swallowed: back on the title, no game.
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert!(!game.demo());
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(game.best, 500, "a demo never sets the best");
    // The swallowed tap guards the next one for a moment.
    game.handle(Event::Release { id: FINGER }, &layout);
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Ready, "guarded");
    for _ in 0..20 {
        game.step(NOTHING);
    }
    press(&mut game, &layout, THUMB, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_same_demo_draws_the_same_frames() {
    let layout = landscape();
    let run = || {
        let mut game = game();
        for _ in 0..ATTRACT_IDLE + 120 {
            game.step(NOTHING);
        }
        draw(&game, &layout)
    };
    assert_eq!(run(), run());
}

#[test]
fn the_pause_box_switches_reduced_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        let at = center(game.motion_button(&layout));
        for _ in 0..20 {
            game.step(NOTHING);
        }
        game.handle(
            Event::Press {
                id: FINGER,
                pos: at,
            },
            &layout,
        );
        assert_eq!(game.motion, Motion::REDUCED);
        assert_eq!(game.phase, Phase::Paused, "the switch does not resume");
        assert_eq!(key(&mut game, Key::Motion), Outcome::SaveMotion);
        assert_eq!(game.motion, Motion::default());
        // Outside the pause box the key does nothing.
        key(&mut game, Key::Pause);
        assert_eq!(key(&mut game, Key::Motion), Outcome::Continue);
    }
}

/// The player reads apart from every hazard and ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1): `check_pairs` can pass a pair on
/// hue alone, which a greyscale screen, a dim phone or a player who
/// reads by value does not see.
#[test]
fn the_ship_reads_apart_from_every_hazard_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_tap_ending_the_game_does_not_restart_it() {
    let layout = portrait();
    let mut game = playing();
    lose_last_ship(&mut game, 10);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("rocks") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for shot in screenshot_set() {
        evidence.input(shot.input);
        let buttons: Vec<Rect> = shot.layout.buttons.iter().map(|b| b.rect).collect();
        let frame = Frame {
            field: shot.layout.field_rect(),
            buttons: &buttons,
        };
        evidence.screen(&shot.name, &shot.canvas, &frame);
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    let layout = landscape();
    evidence.strip_canvases("loss", &loss_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&crate::songs::songs());
    evidence.music(&tracks, &cue_names(&crate::songs::songs()), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
