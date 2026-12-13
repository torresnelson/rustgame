//! Swarm under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()` (with the drops' reserved hues),
//! the screenshot set's hard pixels, colours and text, the touch targets,
//! the flash rate of a storm of stings, colour-blind pairs, the effects,
//! the juice, the attract demo, and the `evidence` and `screenshots`
//! writers.

use super::*;
use crate::{sounds, sprites};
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
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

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

/// A game in its third wave with the swarm half down: hedges chewed,
/// drops falling, jets rising, the queen crossing over a squash and
/// her points rising where she fell.
fn busy(input: InputKind) -> Game {
    let mut game = Game::new(false, 7, 12_345);
    game.input = input;
    key(&mut game, Key::Start);
    game.banner = None;
    game.field.wave = 2;
    game.field.hold = 0;
    game.field.origin.1 += 60.0;
    for (i, c) in game.field.creatures.iter_mut().enumerate() {
        c.alive = !(i * 7).is_multiple_of(5);
    }
    // Bites out of the hedges: round holes, bigger on the right.
    for (h, hedge) in game.field.hedges.iter_mut().enumerate() {
        let h = h as i32;
        let bites: [(i32, i32, i32); 3] = [(4 + 3 * h, 0, 2 + h), (15 - h, 9, 2), (8, 15, 1 + h)];
        for (i, cell) in hedge.cells.iter_mut().enumerate() {
            let (c, r) = ((i % HEDGE_COLUMNS) as i32, (i / HEDGE_COLUMNS) as i32);
            if bites
                .iter()
                .any(|&(bc, br, reach)| (c - bc).pow(2) + (r - br).pow(2) <= reach * reach)
            {
                *cell = false;
            }
        }
    }
    game.field.queen = Some(Queen {
        x: 70.0,
        dir: 1.0,
        points: 150,
        age: 30,
    });
    game.field.sprayer_x = 130.0;
    game.field.bombs = vec![
        Missile { x: 60.0, y: 240.0 },
        Missile { x: 210.0, y: 300.0 },
        Missile { x: 150.0, y: 330.0 },
    ];
    game.field.shots = vec![Missile { x: 139.0, y: 250.0 }];
    // A bug squashed a moment ago, and the queen downed further back.
    let squash = game.field.creatures.iter().position(|c| c.alive).unwrap();
    let rect = game.field.creature_rect(&game.field.creatures[squash]);
    game.field.creatures[squash].alive = false;
    game.booms.push(Boom {
        what: What::Bug(game.field.creatures[squash].kind),
        at: (rect.middle(), rect.y + rect.h / 2.0),
        step: game.steps.saturating_sub(4),
    });
    game.booms.push(Boom {
        what: What::Queen,
        at: (250.0, 28.0),
        step: game.steps.saturating_sub(2),
    });
    let popup = Popup::new("300", (250, 36), palette::QUEEN_POINTS, game.steps);
    game.popups.push(popup.scaled(2));
    game.step(NOTHING);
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
            for _ in 0..ATTRACT_IDLE + 400 {
                game.step(NOTHING);
            }
            add("demo", &game);
            let mut game = busy(input);
            add("playing", &game);
            game.banner = Some(("WAVE 3".to_string(), game.steps + BANNER_STEPS - 20));
            add("banner", &game);
            game.banner = None;
            key(&mut game, Key::Pause);
            add("paused", &game);
            key(&mut game, Key::Pause);
            game.sound_on = false;
            add("muted", &game);
            game.sound_on = true;
            game.field.lives = 1;
            game.field.extra_given = true;
            game.field.score = 12_340;
            bomb_sprayer(&mut game);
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
    let Some(shots) = Shots::from_env("swarm") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of stings: a drop on the sprayer every few
/// steps for two seconds, the screen flash gated.
fn sting_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing();
    (0..120)
        .map(|_| {
            game.field.lives = 9;
            game.field.respawn = 0;
            let sprayer = game.field.sprayer();
            game.field.bombs.push(Missile {
                x: sprayer.middle(),
                y: SPRAYER_Y - 2.0,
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
        "sprayer",
        "wasp",
        "beetle",
        "mite",
        "queen",
        "shot",
        "bullet_drop",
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
fn the_swarm_and_its_drops_stand_out_on_every_ground() {
    let threats = [
        ("wasp", palette::WASP),
        ("beetle", palette::BEETLE),
        ("mite", palette::MITE),
        ("queen", palette::QUEEN_WINGS),
        ("drop", palette::DROP),
    ];
    let misses = check_stand_out(&threats, &palette::GROUNDS, BLACK);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn friend_and_foe_stay_apart_for_colour_blind_players() {
    let sprayer = palette::SPRAYER[1];
    let drop = palette::DROP[1];
    let mut pairs = vec![
        ("sprayer", sprayer, "drop", drop),
        ("jet", palette::SHOT[1], "drop", drop),
        ("drop", drop, "hedge", palette::LEAVES[1]),
        ("drop", drop, "sky", palette::SKY_BANDS[2]),
    ];
    for (name, colors) in [
        ("wasp", palette::WASP),
        ("beetle", palette::BEETLE),
        ("mite", palette::MITE),
    ] {
        pairs.push(("sprayer", sprayer, name, colors[1]));
    }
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
        misses.extend(check_targets(&all, layout.size, TARGET_FLOOR_CSS));
        misses.extend(check_mute(&all, layout.size));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_storm_of_stings_flashes_under_three_a_second() {
    let layout = landscape();
    let field = layout.field_rect();
    let lums: Vec<f32> = sting_storm(&layout)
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
fn a_sting_stops_shakes_and_flashes_the_field() {
    let layout = landscape();
    let mut game = playing();
    bomb_sprayer(&mut game);
    assert_eq!(game.stop.left, STING_STOP);
    assert_eq!(game.shake.reach(), STING_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.booms.iter().any(|b| b.what == What::Sprayer));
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

#[test]
fn a_squashed_bug_flashes_white_then_bursts() {
    let layout = landscape();
    let mut game = playing();
    for c in &mut game.field.creatures {
        c.alive = c.column == 4 && c.row == 4;
    }
    game.field.hedges.clear();
    let target = game.field.creature_rect(&game.field.creatures[4 * 9 + 4]);
    game.field.sprayer_x = target.middle() - SPRAYER_W / 2.0;
    game.field.creatures[0].alive = true;
    let mut squashed = None;
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        squashed = game
            .booms
            .iter()
            .find(|b| b.what == What::Bug(Kind::Mite))
            .copied();
        if squashed.is_some() {
            break;
        }
    }
    let boom = squashed.expect("a mite squashed");
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(boom.at);
    let whites = (-6..6)
        .flat_map(|dy| (-6..6).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| canvas.get(x + dx, y + dy) == Some(WHITE))
        .count();
    assert!(whites > 20, "the hit flash: {whites} white px");
}

#[test]
fn the_queen_pops_her_points_and_stops_the_field_a_moment() {
    let mut game = playing();
    game.field.hold = u32::MAX;
    game.field.hedges.clear();
    for c in &mut game.field.creatures {
        c.alive = false;
    }
    game.field.creatures[0].alive = true;
    game.field.queen = Some(Queen {
        x: 140.0,
        dir: 1.0,
        points: 300,
        age: 0,
    });
    game.field.sprayer_x = 144.0;
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        if game.field.queen.is_none() {
            break;
        }
    }
    assert!(game.field.queen.is_none());
    let texts: Vec<&str> = game
        .popups
        .live(game.steps)
        .map(|p| p.text.as_str())
        .collect();
    assert_eq!(texts, ["300"]);
    assert!(game.booms.iter().any(|b| b.what == What::Queen));
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.field.hold = u32::MAX;
    for c in game.field.creatures.iter_mut().skip(HURRY_BUGS) {
        c.alive = false;
    }
    assert_eq!(game.cue(), Cue::Hurry, "at once");
    game.step(NOTHING);
    // More bugs wanted (a test's hand, not the rules): the hurry holds,
    // then lets go.
    for c in &mut game.field.creatures {
        c.alive = true;
    }
    game.step(NOTHING);
    assert_eq!(game.cue(), Cue::Hurry, "held");
    for _ in 0..HURRY_HOLD {
        game.step(NOTHING);
    }
    game.field.wave = 4;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.field.lives = 1;
    bomb_sprayer(&mut game);
    assert_eq!(game.cue(), Cue::Silent);
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing();
    game.take_jingles();
    game.field.lives = 1;
    game.field.score = 900;
    bomb_sprayer(&mut game);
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
    for c in &mut game.field.creatures {
        c.alive = c.column == 4 && c.row == 4;
    }
    game.field.hedges.clear();
    let target = game.field.creature_rect(&game.field.creatures[4 * 9 + 4]);
    game.field.sprayer_x = target.middle() - SPRAYER_W / 2.0;
    for _ in 0..60 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    assert_eq!(game.field.wave, 1);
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
    for _ in 0..400 {
        game.step(NOTHING);
    }
    assert!(game.field.score > 0, "the autopilot squashes bugs");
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

#[test]
fn a_thumb_slides_from_one_arrow_to_the_other() {
    let layout = portrait();
    let mut game = playing();
    press(&mut game, &layout, FINGER, button(&layout, "left"));
    assert!(game.held(NOTHING).left);
    let to = button(&layout, "right");
    game.handle(
        Event::Move {
            id: FINGER,
            pos: to,
        },
        &layout,
    );
    let held = game.held(NOTHING);
    assert!(held.right && !held.left);
}

/// The player reads apart from every hazard and ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1): `check_pairs` can pass a pair on
/// hue alone, which a greyscale screen, a dim phone or a player who
/// reads by value does not see.
#[test]
fn the_sprayer_reads_apart_from_every_hazard_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_tap_ending_the_game_does_not_restart_it() {
    let layout = portrait();
    let mut game = playing();
    game.field.lives = 1;
    bomb_sprayer(&mut game);
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Over, "guarded and too soon");
    game.handle(Event::Release { id: FINGER }, &layout);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    press(&mut game, &layout, FINGER, button(&layout, "fire"));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("swarm") else {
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
    evidence.strip_canvases("sting", &sting_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&crate::songs::songs());
    evidence.music(&tracks, &cue_names(&crate::songs::songs()), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
