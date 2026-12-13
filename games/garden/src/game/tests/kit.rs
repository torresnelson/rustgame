//! Garden under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()`, the screenshot set's hard
//! pixels, colours and text, the touch targets, the flash rate of a run
//! of losses, colour-blind pairs, the effects, the music, the juice, the
//! attract demo, and the `evidence` and `screenshots` writers.

use super::*;
use crate::{sounds, sprites};
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::juice::Shake;
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::{BLACK, WHITE, contrast};
use sandbox_ui::pixel::registry::{
    ART_MARGIN, check_budgets, check_colors, check_draws_inside, check_frames, check_layers,
    check_master, check_sizes,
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

/// A game in its second wave (verdigris pots), at its busiest: the
/// cogchain cut up, every pest out, pots damaged and blighted, a jet
/// rising, a link flashing, a pest bursting with its points, a pot
/// breaking.
fn busy_with(input: InputKind) -> Game {
    let mut game = Game::new(false, 7, 12_345);
    game.input = input;
    key(&mut game, Key::Start);
    game.field.wave = 1;
    busy(&mut game);
    game.banner = None;
    let step = game.steps;
    for (what, at, age) in [
        (What::Link, (180.0, 130.0), 1),
        (What::Pest, (60.0, 220.0), 6),
        (What::Pot, (250.0, 60.0), 4),
    ] {
        game.booms.push(Boom {
            what,
            at,
            step: step - age,
        });
    }
    let popup = Popup::new("1000", (60, 214), palette::POINTS, step - 6);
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
            for _ in 0..ATTRACT_IDLE + 400 {
                game.step(NOTHING);
            }
            add("demo", &game);
            let mut game = busy_with(input);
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
            game.field.score = 12_340;
            game.field.next_extra = u32::MAX;
            hit_bot(&mut game);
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
    let Some(shots) = Shots::from_env("garden") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a run of losses: the bot lost again and again for two
/// seconds (a cogchain laid on it every step), the screen flash gated.
fn loss_run(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing();
    (0..120)
        .map(|_| {
            game.field.lives = 9;
            game.field.respawn = 0;
            lay_on_bot(&mut game);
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
    for name in [
        "bot", "jet", "head", "link", "springer", "sower", "crab", "pot",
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
fn the_pests_stand_out_on_every_ground() {
    let threats = [
        ("link", palette::COG),
        ("head", palette::HEAD),
        ("springer", palette::SPRINGER),
        ("sower", palette::SOWER),
        ("crab", palette::CRAB),
    ];
    let misses = check_stand_out(&threats, &palette::GROUNDS, BLACK);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn friend_foe_and_blight_stay_apart_for_colour_blind_players() {
    let bot = palette::TANK[1];
    // The wilted leaves are drawn mostly in their mid tone.
    let mut pairs = vec![("blight", palette::BLIGHT[1], "wilt", palette::WILT[1])];
    for (name, colors) in [
        ("link", palette::COG),
        ("head", palette::HEAD),
        ("springer", palette::SPRINGER),
        ("sower", palette::SOWER),
        ("crab", palette::CRAB),
    ] {
        pairs.push(("bot", bot, name, colors[1]));
    }
    for glaze in palette::GLAZES {
        pairs.push(("blight", palette::BLIGHT[1], "glaze", glaze[1]));
    }
    let misses = cvd::check_pairs(&pairs);
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The pixel principles' value rule (until the kit checks it): the bot's
/// body stands 1.5:1 off every pest's body and every ground tone in a
/// greyscale picture, so value, not hue, tells friend from foe.
#[test]
fn the_bot_and_the_pests_part_in_greyscale() {
    let grey_contrast = |a, b| contrast(cvd::grey(a), cvd::grey(b));
    let mut misses = Vec::new();
    for body in [palette::TANK[1], palette::CHASSIS[1]] {
        let pests = [
            palette::COG,
            palette::HEAD,
            palette::SPRINGER,
            palette::SOWER,
            palette::CRAB,
        ]
        .map(|p| p[1]);
        for other in pests.into_iter().chain(palette::GROUNDS) {
            let ratio = grey_contrast(body, other);
            if ratio < 1.5 {
                misses.push(format!("{body:?} on {other:?}: {ratio:.2}"));
            }
        }
    }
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
fn the_field_is_the_thumb_pad_and_the_rest_is_reachable() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        // Play is a drag anywhere on the field.
        misses.extend(check_targets(
            &[("field", layout.field_rect())],
            layout.size,
            TARGET_CSS,
        ));
        let mut all: Vec<(&str, Rect)> =
            layout.buttons.iter().map(|b| (b.action, b.rect)).collect();
        all.push(("motion", Game::new(false, 1, 0).motion_button(&layout)));
        misses.extend(check_targets(&all, layout.size, TARGET_FLOOR_CSS));
        misses.extend(check_mute(&all, layout.size));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_run_of_losses_flashes_under_three_a_second() {
    let layout = landscape();
    let field = layout.field_rect();
    let lums: Vec<f32> = loss_run(&layout)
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
fn losing_the_bot_stops_shakes_and_flashes_the_field() {
    let layout = landscape();
    let mut game = playing();
    hit_bot(&mut game);
    assert_eq!(game.stop.left, BOT_STOP);
    assert_eq!(game.shake.reach(), BOT_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.booms.iter().any(|b| b.what == What::Bot));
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

/// A one-link cogchain on the row above the bot, over its middle, and
/// the bot shooting up into it.
fn link_above_bot(game: &mut Game) -> (i32, i32) {
    let (x, y) = game.field.shooter_rect().center();
    let cell = ((x / CELL) as i32, (y / CELL) as i32 - 3);
    let mut crawler = Crawler::entering(1, true, 0, cell.1);
    crawler.segments[0].cell = cell;
    crawler.segments[0].prev = cell;
    game.field.crawlers = vec![crawler, Crawler::entering(1, true, 20, 0)];
    game.field.pots = Default::default();
    cell
}

#[test]
fn a_shot_link_flashes_white_then_bursts_and_leaves_a_pot() {
    let layout = landscape();
    let mut game = playing();
    let cell = link_above_bot(&mut game);
    let mut flashed = None;
    for _ in 0..20 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        flashed = game.booms.iter().find(|b| b.what == What::Link).copied();
        if flashed.is_some() {
            break;
        }
    }
    let boom = flashed.expect("a link shot");
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = layout.to_canvas(boom.at);
    let whites = (-6..6)
        .flat_map(|dy| (-6..6).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| canvas.get(x + dx, y + dy) == Some(WHITE))
        .count();
    assert!(whites > 20, "the hit flash: {whites} white px");
    assert!(game.field.pots.get(cell).is_some(), "a pot grows there");
}

#[test]
fn a_shot_pest_pops_its_points_and_stops_the_field_a_moment() {
    let mut game = playing();
    park(&mut game);
    game.field.pots = Default::default();
    let (x, y) = game.field.shooter;
    game.field.dropper = Some(Dropper {
        x: x + (SHOOTER_W - DROPPER_W) / 2.0,
        y: y - 80.0,
        row: 0,
    });
    for _ in 0..20 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
        if game.field.dropper.is_none() {
            break;
        }
    }
    assert!(game.field.dropper.is_none());
    let texts: Vec<&str> = game
        .popups
        .live(game.steps)
        .map(|p| p.text.as_str())
        .collect();
    assert_eq!(texts, ["200"]);
    assert!(game.booms.iter().any(|b| b.what == What::Pest));
}

#[test]
fn breaking_a_pot_bursts_it_into_clay() {
    let mut game = playing();
    park(&mut game);
    game.field.pots = Default::default();
    let (x, y) = game.field.shooter_rect().center();
    let cell = ((x / CELL) as i32, (y / CELL) as i32 - 4);
    game.field.pots.set(
        cell,
        Some(Pot {
            hp: 1,
            blighted: false,
        }),
    );
    for _ in 0..20 {
        game.step(Held {
            fire: true,
            ..NOTHING
        });
    }
    assert!(game.field.pots.get(cell).is_none());
    assert!(game.booms.iter().any(|b| b.what == What::Pot));
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.field.crawlers = vec![Crawler::entering(2, true, 20, 0)];
    game.step(NOTHING);
    assert_eq!(game.cue(), Cue::Hurry, "the last links");
    // More links (a test's hand, not the rules): the hurry holds, then
    // lets go.
    game.field.crawlers = vec![Crawler::entering(12, true, 20, 0)];
    game.step(NOTHING);
    assert_eq!(game.cue(), Cue::Hurry, "held");
    for _ in 0..HURRY_HOLD {
        game.step(NOTHING);
    }
    game.field.wave = 4;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.field.lives = 1;
    hit_bot(&mut game);
    assert_eq!(game.cue(), Cue::Silent);
    assert!(game.take_jingles().contains(&Jingle::Over));
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing();
    game.take_jingles();
    game.field.lives = 1;
    game.field.score = 900;
    hit_bot(&mut game);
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
    for _ in 0..600 {
        game.step(NOTHING);
    }
    assert!(game.field.score > 0, "the autopilot scores");
    assert!(
        game.take_sounds().is_empty() && game.take_jingles().is_empty(),
        "a quiet demo"
    );
    // A tap ends it and is swallowed: back on the title, no game.
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert!(!game.demo());
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!(game.best, 500, "a demo never sets the best");
    // The swallowed tap guards the next one for a moment.
    game.handle(Event::Release { id: FINGER }, &layout);
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Ready, "guarded");
    for _ in 0..20 {
        game.step(NOTHING);
    }
    press(&mut game, &layout, SECOND, center(layout.field_rect()));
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
    hit_bot(&mut game);
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Over, "guarded and too soon");
    game.handle(Event::Release { id: FINGER }, &layout);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    press(&mut game, &layout, FINGER, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("garden") else {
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
    evidence.strip_canvases("loss", &loss_run(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&crate::songs::songs());
    evidence.music(&tracks, &cue_names(&crate::songs::songs()), MUSIC_BUDGET);
    evidence.finish();
}
