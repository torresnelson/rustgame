//! Dive under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()` (with the bullets' reserved
//! hues), the screenshot set's hard pixels, colours and text, the touch
//! targets, the flash rate of a storm of lost ships, colour-blind pairs,
//! the effects, the music sheet, the juice, the attract demo, and the
//! `evidence` and `screenshots` writers.

use super::*;
use crate::{sounds, sprites};
use dive_core::{Leg, State};
use sandbox_ui::juice::Shake;
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::BLACK;
use sandbox_ui::pixel::registry::{
    ART_MARGIN, check_budgets, check_colors, check_draws_inside, check_frames, check_layers,
    check_master, check_reserved, check_sizes,
};
use sandbox_ui::pixel::{cvd, shots::Shots};
use sandbox_ui::widgets::{
    check_decision_text, check_game_over, check_mute, check_prompts, check_text,
};
use touch::phone::{CAP_FLOOR_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of decisions: start, restart and going on from a pause.
const DECISIONS: [&str; 3] = ["START", "AGAIN", "GO ON"];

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

/// A game in its third stage, the formation half down: two divers and a
/// beetle's escort swooping, a cracked beetle, bullets falling, shots
/// rising, an insect shot down a moment ago (its white flash), a beetle
/// bursting with its points rising, and the ship banking.
fn busy(input: InputKind) -> Game {
    let mut game = Game::new(false, 7, 12_345);
    game.input = input;
    key(&mut game, Key::Start);
    game.banner = None;
    game.field.stage = 2;
    game.field.lives = 99;
    for _ in 0..900 {
        let held = autopilot(&game.field, game.steps);
        game.step(held);
        if game.field.enemies.iter().all(|e| e.present())
            && game.field.enemies.iter().filter(|e| e.diving()).count() >= 2
        {
            break;
        }
    }
    game.field.lives = 3;
    game.field.respawn = 0;
    game.field.ship_x = 150.0;
    game.bank = (1, game.steps);
    if let Some(beetle) = game
        .field
        .enemies
        .iter_mut()
        .find(|e| e.kind == Kind::Beetle)
    {
        beetle.hits = 1;
    }
    game.field.bullets = vec![
        Bullet {
            x: 70.0,
            y: 230.0,
            dx: 0.4,
            dy: 3.0,
        },
        Bullet {
            x: 210.0,
            y: 290.0,
            dx: -0.4,
            dy: 3.0,
        },
        Bullet {
            x: 160.0,
            y: 330.0,
            dx: 0.0,
            dy: 3.0,
        },
    ];
    game.field.shots = vec![Shot { x: 149.0, y: 250.0 }, Shot { x: 149.0, y: 170.0 }];
    let step = game.steps;
    game.booms.push(Boom {
        what: What::Enemy(Kind::Wasp),
        at: (110.0, 130.0),
        step: step.saturating_sub(1),
    });
    game.booms.push(Boom {
        what: What::Enemy(Kind::Beetle),
        at: (250.0, 110.0),
        step: step.saturating_sub(6),
    });
    let popup = Popup::new("400", (250, 106), palette::POINTS, step.saturating_sub(6));
    game.popups.push(popup.scaled(2));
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
            for _ in 0..ATTRACT_IDLE + 700 {
                game.step(NOTHING);
            }
            add("demo", &game);
            let mut game = busy(input);
            add("playing", &game);
            game.booms.clear();
            game.popups.clear();
            game.banner = Some(("STAGE 3".to_string(), game.steps + BANNER_STEPS - 20));
            add("banner", &game);
            game.banner = None;
            key(&mut game, Key::Pause);
            add("paused", &game);
            key(&mut game, Key::Pause);
            game.sound_on = false;
            add("muted", &game);
            game.sound_on = true;
            game.field.lives = 1;
            game.field.score = 12_340;
            game.field.next_extra = u32::MAX;
            hit_ship(&mut game);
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
    let Some(shots) = Shots::from_env("dive") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of lost ships: a bullet on the ship every few
/// steps for two seconds, the screen flash gated.
fn loss_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing();
    (0..120)
        .map(|_| {
            game.field.lives = 9;
            game.field.respawn = 0;
            game.field.bullets.push(Bullet {
                x: game.field.ship_x - 1.0,
                y: SHIP_Y - 8.0,
                dx: 0.0,
                dy: 3.0,
            });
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
    misses.extend(check_reserved(&art, &palette::DANGER, |a| {
        a.name.starts_with("bullet")
    }));
    assert!(misses.is_empty(), "{misses:#?}");
    for name in [
        "ship",
        "moth",
        "wasp",
        "beetle",
        "beetle_cracked",
        "shot",
        "bullet",
    ] {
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
fn the_swarm_and_its_bullets_stand_out_on_every_ground() {
    let threats = [
        ("moth", palette::MOTH_WINGS),
        ("wasp", palette::WASP),
        ("beetle", palette::BEETLE),
        ("cracks", palette::CRACKS),
        ("bullet", palette::BULLET),
    ];
    let misses = check_stand_out(&threats, &palette::GROUNDS, BLACK);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn friend_and_foe_stay_apart_for_colour_blind_players() {
    let ship = palette::SHIP[1];
    let bullet = palette::BULLET[1];
    let mut pairs = vec![
        ("ship", ship, "bullet", bullet),
        ("shot", palette::SHOT[1], "bullet", bullet),
        ("bullet", bullet, "sky", palette::SKY_BANDS[2]),
        ("bullet", bullet, "cloud", palette::NEBULA[0]),
    ];
    for (name, colors) in [
        ("moth", palette::MOTH_WINGS),
        ("wasp", palette::WASP),
        ("beetle", palette::BEETLE),
    ] {
        // Insect and bullet both kill: they need not part by hue (the
        // bullet is told by its round shape, white core and pulse).
        pairs.push(("ship", ship, name, colors[1]));
    }
    let misses = cvd::check_pairs(&pairs);
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Value over hue: in a greyscale screenshot the ship's steel stays at
/// least this far (contrast ratio) from every hazard's body and from
/// every backdrop tone, whatever their hues.
const GREY_APART: f32 = 1.5;

#[test]
fn the_ship_separates_from_hazards_and_sky_in_grey() {
    use sandbox_ui::pixel::palette::contrast;
    let ship = cvd::grey(palette::SHIP[1]);
    let mut others = vec![
        ("moth", palette::MOTH_WINGS[1]),
        ("wasp", palette::WASP[1]),
        ("beetle", palette::BEETLE[1]),
        ("bullet", palette::BULLET[1]),
    ];
    others.extend(palette::GROUNDS.iter().map(|&c| ("ground", c)));
    let misses: Vec<String> = others
        .iter()
        .map(|&(name, c)| (name, contrast(ship, cvd::grey(c))))
        .filter(|&(_, apart)| apart < GREY_APART)
        .map(|(name, apart)| format!("ship and {name}: {apart:.2}"))
        .collect();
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
fn the_buttons_are_reachable_and_the_steering_thumb_sized() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let mut all: Vec<(&str, Rect)> =
            layout.buttons.iter().map(|b| (b.action, b.rect)).collect();
        all.push(("motion", Game::new(false, 1, 0).motion_button(&layout)));
        misses.extend(check_targets(&all, layout.size, TARGET_FLOOR_CSS));
        misses.extend(check_mute(&all, layout.size));
        // The pad is part of the steering area.
        let play = [("steer", layout.steer)];
        misses.extend(check_targets(&play, layout.size, touch::phone::TARGET_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_storm_of_lost_ships_flashes_under_three_a_second() {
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
fn a_lost_ship_stops_shakes_and_flashes_the_field() {
    let layout = landscape();
    let mut game = playing();
    hit_ship(&mut game);
    assert_eq!(game.stop.left, SHIP_STOP);
    assert_eq!(game.shake.reach(), SHIP_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.booms.iter().any(|b| b.what == What::Ship));
    // The field holds still while stopped.
    let respawn = game.field.respawn;
    game.step(NOTHING);
    assert_eq!(game.field.respawn, respawn);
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
            assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
        }
    }
}

/// A game with one enemy of `kind` left, in its slot over the ship.
fn one_left(kind: Kind) -> Game {
    let mut game = playing();
    for _ in 0..400 {
        game.step(NOTHING);
        if game
            .field
            .enemies
            .iter()
            .all(|e| e.state == State::Formation)
        {
            break;
        }
    }
    let keep = game
        .field
        .enemies
        .iter()
        .position(|e| e.kind == kind)
        .expect("one of the kind");
    let enemy = game.field.enemies.swap_remove(keep);
    game.field.enemies = vec![enemy];
    // Keep it home: no dives while the test shoots.
    game.field.stage = 0;
    game.take_jingles();
    game
}

/// Fire up at the last enemy until `done` says so (at most 2 s).
fn shoot_until(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..120 {
        let x = game
            .field
            .enemies
            .first()
            .map_or(game.field.ship_x, |e| e.pos.0);
        game.step(Held {
            fire: true,
            target: Some(x),
            ..NOTHING
        });
        if done(game) {
            return;
        }
    }
    panic!("never happened");
}

#[test]
fn a_kill_flashes_white_then_bursts() {
    let layout = landscape();
    let mut game = one_left(Kind::Moth);
    let at = game.field.enemies[0].pos;
    shoot_until(&mut game, |g| {
        g.booms.iter().any(|b| b.what == What::Enemy(Kind::Moth))
    });
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(at);
    let whites = (-8..8)
        .flat_map(|dy| (-8..8).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| canvas.get(x + dx, y + dy) == Some(WHITE))
        .count();
    assert!(whites > 30, "the hit flash: {whites} white px");
    for _ in 0..KILL_FLASH {
        game.step(NOTHING);
    }
    let mut later = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut later, &layout);
    assert_ne!(canvas, later, "then a burst");
}

#[test]
fn a_beetle_cracks_then_goes_down_with_its_points_and_a_stop() {
    let mut game = one_left(Kind::Beetle);
    // Diving, so the rules show its points.
    let lead = 0;
    game.field.dive(lead, &[]);
    shoot_until(&mut game, |g| g.booms.iter().any(|b| b.what == What::Crack));
    assert_eq!(game.field.enemies[0].hits, 1);
    assert!(matches!(
        game.field.enemies[0].leg(),
        Some(Leg::Dive { .. })
    ));
    shoot_until(&mut game, |g| g.field.enemies.is_empty());
    assert!(
        game.booms
            .iter()
            .any(|b| b.what == What::Enemy(Kind::Beetle))
    );
    assert_eq!(game.stop.left, BEETLE_STOP);
    let texts: Vec<&str> = game
        .popups
        .live(game.steps)
        .map(|p| p.text.as_str())
        .collect();
    assert_eq!(texts, ["400"]);
}

#[test]
fn the_ship_banks_the_way_it_moves_then_levels() {
    let mut game = playing();
    game.step(Held {
        left: true,
        ..NOTHING
    });
    assert_eq!(game.bank(), -1);
    game.step(Held {
        right: true,
        ..NOTHING
    });
    assert_eq!(game.bank(), 1);
    for _ in 0..=BANK_HOLD {
        game.step(NOTHING);
    }
    assert_eq!(game.bank(), 0);
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.cue(), Cue::Stage(1));
    let mut game = one_left(Kind::Moth);
    game.step(NOTHING);
    assert_eq!(game.cue(), Cue::Hurry);
    game.field.stage = 4;
    game.field.enemies.clear();
    game.hurry.reset(0);
    assert_eq!(game.cue(), Cue::Stage(3));
    game.field.lives = 1;
    hit_ship(&mut game);
    assert_eq!(game.cue(), Cue::Silent);
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing();
    game.take_jingles();
    game.field.lives = 1;
    game.field.score = 900;
    hit_ship(&mut game);
    let asked = game.take_jingles();
    assert_eq!(asked, [Jingle::Over, Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, true), [Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, false), [Jingle::Over]);
    assert_eq!(jingles_to_play(&[Jingle::Clear], true), [Jingle::Clear]);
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
    for _ in 0..900 {
        game.step(NOTHING);
    }
    assert!(game.field.score > 0, "the autopilot shoots insects down");
    assert!(
        game.take_sounds().is_empty() && game.take_jingles().is_empty(),
        "a quiet demo"
    );
    // A tap ends it and is swallowed: back on the title, no game.
    let pad = center(layout.pad.unwrap());
    press(&mut game, &layout, FINGER, pad);
    assert!(!game.demo());
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(game.best, 500, "a demo never sets the best");
    // The swallowed tap guards the next one for a moment.
    game.handle(Event::Release { id: FINGER }, &layout);
    press(&mut game, &layout, FINGER, pad);
    assert_eq!(game.phase, Phase::Ready, "guarded");
    for _ in 0..20 {
        game.step(NOTHING);
    }
    press(&mut game, &layout, THUMB, pad);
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

#[test]
fn a_tap_ending_the_game_does_not_restart_it() {
    let layout = portrait();
    let mut game = playing();
    game.field.lives = 1;
    hit_ship(&mut game);
    let pad = center(layout.pad.unwrap());
    press(&mut game, &layout, FINGER, pad);
    assert_eq!(game.phase, Phase::Over, "guarded and too soon");
    game.handle(Event::Release { id: FINGER }, &layout);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    press(&mut game, &layout, FINGER, pad);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("dive") else {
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
    let grounds = [
        palette::SKY_BANDS[0],
        palette::SKY_BANDS[2],
        palette::NEBULA[0],
        palette::NEBULA[1],
    ];
    evidence.sheet("cast", &sprites::art(), &grounds);
    let layout = landscape();
    evidence.strip_canvases("loss", &loss_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&crate::songs::songs());
    evidence.music(&tracks, &cue_names(&crate::songs::songs()), MUSIC_BUDGET);
    evidence.finish();
}
