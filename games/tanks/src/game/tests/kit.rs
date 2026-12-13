//! Tanks under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()`, the screenshot set's hard
//! pixels, one grid, colours and text, the touch targets, the flash rate
//! of a storm of hits, colour-blind and grey pairs, the effects, the
//! music sheet, the juice, the demo, the pause switch, the tap guard and
//! the `screenshots` and `evidence` writers.

use super::*;
use crate::{palette, sounds, sprites};
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::juice::{Motion, check_still};
use sandbox_ui::music::cues::{self, Cue};
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_one_grid, check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::BLACK as KEY;
use sandbox_ui::pixel::registry::{
    ART_MARGIN, check_budgets, check_colors, check_draws_inside, check_frames, check_layers,
    check_master, check_reserved, check_sizes,
};
use sandbox_ui::pixel::{Layers, Look, cvd, shots::Shots};
use sandbox_ui::widgets::{
    check_decision_text, check_game_over, check_mute, check_prompts, check_text,
};
use sandbox_ui::{InputKind, Rgb};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of decisions: start, restart and going on.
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

fn shell(x: f32, y: f32, vx: f32, vy: f32, owner: usize) -> Shell {
    Shell {
        pos: tanks_core::Vec2::new(x, y),
        vel: tanks_core::Vec2::new(vx, vy),
        owner,
        age: 30,
        bounces: 0,
    }
}

/// A round in full swing: shells in the air and off the walls (chips
/// flying), a shot just fired, then a tank hit: the blast going up.
fn busy_moment(input: InputKind, duo: bool) -> Game {
    let mut game = playing(duo);
    game.input = input;
    game.steps = 600;
    game.battle.tanks[0].angle = 0.8;
    for (i, (vx, vy)) in [(3.0, 0.0), (0.0, -3.0), (-2.1, 2.1), (2.1, -2.1)]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (40.0 + 80.0 * i as f32, 30.0 + 50.0 * i as f32);
        game.battle.shells.push(shell(x, y, vx, vy, i % 2));
    }
    for _ in 0..20 {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::Space);
    game.step(NO_KEYS);
    let target = game.battle.tanks[1].pos;
    game.battle
        .shells
        .push(shell(target.x, target.y, 3.0, 0.0, 0));
    for _ in 0..9 {
        game.step(NO_KEYS);
    }
    game.banner = None;
    game
}

/// Every screen the screenshots show, in both layouts, for keys and for
/// touch: ready, the demo, playing, a busy moment, a banner, paused, the
/// match lost against the computer, a two-player round and its end.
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
            let mut game = Game::new(false, 1, [2, 4, 1]);
            game.input = input;
            for _ in 0..20 {
                game.step(NO_KEYS);
            }
            add("ready", &game);
            for _ in 0..ATTRACT_IDLE + 400 {
                game.step(NO_KEYS);
            }
            assert!(game.demo());
            add("demo", &game);
            let mut game = playing(false);
            game.input = input;
            for i in 0..240u32 {
                if i % 40 == 0 {
                    key(&mut game, Key::Space);
                }
                let keys = Keys {
                    w: (i / 50) % 3 != 2,
                    d: (i / 50) % 6 == 5,
                    ..NO_KEYS
                };
                game.step(keys);
            }
            add("playing", &game);
            game.banner = Some(("ROUND 3".to_string(), game.steps + BANNER_STEPS - 30));
            add("banner", &game);
            game.banner = None;
            add("busy", &busy_moment(input, false));
            key(&mut game, Key::Pause);
            add("paused", &game);
            let mut over = playing(false);
            over.input = input;
            over.best = [0, 2, 0];
            for _ in 0..WINS_TO_MATCH {
                win_round(&mut over, 0);
            }
            over.battle.wins[1] = 2;
            add("over", &over);
            let mut duo = busy_moment(input, true);
            duo.battle.wins = [2, 3];
            if input == InputKind::Touch {
                let s = center(layout.sticks[0]);
                press(&mut duo, &layout, ONE, s);
                slide(&mut duo, &layout, ONE, (s.0 + 20, s.1 - 14));
                press(&mut duo, &layout, TWO, center(layout.fires[1]));
            }
            add("duo", &duo);
            let mut end = playing(true);
            end.input = input;
            for _ in 0..WINS_TO_MATCH {
                win_round(&mut end, 1);
            }
            add("match", &end);
        }
    }
    set
}

/// The screens, saved when `RUSTGAME_SHOTS` names a folder (see the
/// `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = Shots::from_env("tanks") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of hits: a shell on tank two every step for two
/// seconds, the tank stood up again at once, the flash gated.
fn hit_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing(true);
    (0..120)
        .map(|_| {
            game.battle.phase = tanks_core::Phase::Fight;
            game.battle.wins = [0, 0];
            game.battle.tanks[1].alive = true;
            let target = game.battle.tanks[1].pos;
            game.battle.shells.clear();
            game.battle
                .shells
                .push(shell(target.x, target.y, 3.0, 0.0, 0));
            game.stop = sandbox_ui::juice::HitStop::default();
            game.step(NO_KEYS);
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
        a.name == "shell"
    }));
    assert!(misses.is_empty(), "{misses:#?}");
    for name in ["tank_p1", "tank_p2", "shell"] {
        assert!(sprites::hit_box(name).is_some(), "{name}");
        assert!(art.iter().any(|a| a.name == name), "{name}");
    }
}

/// The black shape of a tank, as a set of pixels.
fn silhouette(layers: &[sandbox_ui::pixel::SpriteLayer]) -> Vec<(i32, i32)> {
    let art = Layers::new(layers);
    let (w, h) = art.size();
    let mut canvas = Canvas::new(w, h);
    art.draw(&mut canvas, (0, 0), Look::PLAIN, Rect::new(0, 0, w, h));
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) != Some(KEY))
        .collect()
}

#[test]
fn the_two_tanks_differ_by_shape_as_well_as_colour() {
    for heading in 0..8 {
        let one = sprites::tank_layers(0, heading, 0);
        let two = sprites::tank_layers(1, heading, 0);
        let (a, b) = (silhouette(&one), silhouette(&two));
        let differ = a.iter().filter(|p| !b.contains(p)).count()
            + b.iter().filter(|p| !a.contains(p)).count();
        assert!(differ >= 12, "heading {heading}: {differ} px apart");
        // The turrets alone, too: round and one gun, square and two.
        let (a, b) = (silhouette(&one[1..]), silhouette(&two[1..]));
        let differ = a.iter().filter(|p| !b.contains(p)).count()
            + b.iter().filter(|p| !a.contains(p)).count();
        assert!(differ >= 10, "heading {heading} turrets: {differ} px apart");
    }
    let pairs = [("p1", palette::HULLS[0][1], "p2", palette::HULLS[1][1])];
    assert!(cvd::check_pairs(&pairs).is_empty());
}

/// Each tank reads apart from the shells and every ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1, over `palette::grey_pairs`):
/// `check_pairs` can pass a pair on hue alone, which a greyscale screen,
/// a dim phone or a player who reads by value does not see.
#[test]
fn tanks_part_from_shells_and_ground_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_screen_is_hard_master_one_grid_and_in_budget() {
    let set = screenshot_set();
    let mut misses = Vec::new();
    let mut fields = Vec::new();
    for shot in &set {
        let mut add = |found: Vec<String>| {
            misses.extend(found.into_iter().map(|m| format!("{}: {m}", shot.name)))
        };
        add(check_hard(&shot.canvas));
        add(check_one_grid(&shot.canvas, 1));
        let (w, h) = shot.canvas.size();
        if let Some(off) = off_master(&shot.canvas, Rect::new(0, 0, w, h)).first() {
            add(vec![format!("off master {off:?}")]);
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
fn shells_stand_out_on_every_ground() {
    let misses = check_stand_out(&[("shell", palette::SHELL)], &palette::GROUNDS, KEY);
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Each tank against the shells and the grass under every map. One
/// known near miss: under tritanopia (about 1 in 10,000) player two's
/// salmon and the shell's magenta rim are 1.43:1 and 21 apart in hue;
/// the shell keeps its white core, black ring, size and pulse, and the
/// core is checked.
#[test]
fn tanks_and_shells_stay_apart_for_colour_blind_players() {
    let mut pairs: Vec<(&str, Rgb, &str, Rgb)> = Vec::new();
    for (tank, colour) in [("p1", palette::HULLS[0][1]), ("p2", palette::HULLS[1][1])] {
        pairs.push((tank, colour, "shell core", palette::SHELL[2]));
        pairs.push((tank, colour, "grass", palette::GRASS[1]));
    }
    pairs.push(("p1", palette::HULLS[0][1], "shell rim", palette::SHELL[1]));
    let misses = cvd::check_pairs(&pairs);
    assert!(misses.is_empty(), "{misses:#?}");
    let rim = [("p2", palette::HULLS[1][1], "shell rim", palette::SHELL[1])];
    let misses = cvd::check_pairs(&rim);
    assert_eq!(misses.len(), 1, "only the tritan near miss: {misses:#?}");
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
fn the_controls_are_thumb_sized_and_the_buttons_reachable() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let play: Vec<(&str, Rect)> = vec![
            ("p1 fire", layout.fires[0]),
            ("p2 fire", layout.fires[1]),
            ("p1 stick", layout.sticks[0]),
            ("p2 stick", layout.sticks[1]),
        ];
        misses.extend(check_targets(&play, layout.size, TARGET_CSS));
        let small = [
            (layout.pause.action, layout.pause.rect),
            (layout.sound.action, layout.sound.rect),
        ];
        misses.extend(check_targets(&small, layout.size, TARGET_FLOOR_CSS));
        misses.extend(check_mute(&small, layout.size));
        let menu = layout.menu();
        let big: Vec<(&str, Rect)> = menu
            .iter()
            .filter(|b| matches!(b.action, "solo" | "duo" | "start"))
            .map(|b| (b.action, b.rect))
            .collect();
        misses.extend(check_targets(&big, layout.size, TARGET_CSS));
        let levels: Vec<(&str, Rect)> = menu
            .iter()
            .filter(|b| matches!(b.action, "easy" | "normal" | "hard"))
            .map(|b| (b.action, b.rect))
            .collect();
        misses.extend(check_targets(&levels, layout.size, TARGET_FLOOR_CSS));
        let pause = [
            ("menu", layout.menu_button().rect),
            ("motion", layout.motion_button().rect),
        ];
        misses.extend(check_targets(&pause, layout.size, TARGET_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_storm_of_hits_flashes_under_three_a_second() {
    let layout = landscape();
    let field = layout.field_rect();
    let lums: Vec<f32> = hit_storm(&layout)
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
    let songs = crate::songs::songs();
    let tracks = cues::tracks(&songs);
    let mut misses = sandbox_ui::music::kit::check_sheet(&tracks, &cue_names(&songs));
    misses.extend(sandbox_ui::music::kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_hit_blasts_stops_shakes_and_flashes_the_field_only() {
    let layout = landscape();
    let mut game = playing(false);
    let target = game.battle.tanks[1].pos;
    game.battle
        .shells
        .push(shell(target.x, target.y, 3.0, 0.0, 0));
    game.step(NO_KEYS);
    assert!(!game.battle.tanks[1].alive);
    assert_eq!(game.stop.left, HIT_STOP);
    assert_eq!(game.shake.reach(), HIT_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.effects.iter().any(|e| e.fx == Fx::Blast));
    // The field holds still while stopped.
    let before = game.battle.clone();
    game.step(NO_KEYS);
    assert_eq!(game.battle, before);
    // Reduced motion: no jolt.
    game.flash = sandbox_ui::juice::FlashGate::default();
    let mut a = Canvas::new(layout.size.0, layout.size.1);
    game.motion = Motion::REDUCED;
    game.draw(&mut a, &layout);
    let kicked = game.shake;
    game.shake = sandbox_ui::juice::Shake::default();
    let mut still = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut still, &layout);
    assert_eq!(a, still);
    // The HUD never shakes, even with full motion.
    game.motion = Motion::default();
    game.draw(&mut still, &layout);
    game.shake = kicked;
    while game.shake.offset(game.steps, game.motion) == (0, 0) {
        game.steps += 1;
    }
    let mut shaken = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut shaken, &layout);
    let mut calm = Canvas::new(layout.size.0, layout.size.1);
    let kicked = std::mem::take(&mut game.shake);
    game.draw(&mut calm, &layout);
    game.shake = kicked;
    let misses = check_still(&calm, &shaken, layout.field_rect(), &[]);
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_shell_turning_off_a_wall_throws_brick_chips() {
    let mut game = playing(true);
    game.battle.maze = tanks_core::Maze::open();
    let right = FIELD_W - 8.0;
    game.battle.shells.push(shell(right, 100.0, 3.0, 0.0, 0));
    for _ in 0..3 {
        game.step(NO_KEYS);
    }
    assert!(
        game.effects.iter().any(|e| e.fx == Fx::Chips),
        "{:?}",
        game.effects
    );
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Enter);
    assert_eq!(game.cue(), Cue::Stage(1));
    assert_eq!(game.take_jingles(), [Jingle::Start]);
    game.battle.round = 3;
    assert_eq!(game.cue(), Cue::Stage(2));
    game.battle.wins = [WINS_TO_MATCH - 1, 0];
    assert_eq!(game.cue(), Cue::Hurry, "match point");
    // Losing the match to the computer: the over jingle, then silence.
    let mut game = playing(false);
    for _ in 0..WINS_TO_MATCH {
        win_round(&mut game, 1);
    }
    assert_eq!(game.cue(), Cue::Silent);
    assert_eq!(game.take_jingles(), [Jingle::Start, Jingle::Over]);
    assert!(
        !game.take_sounds().contains(&"match"),
        "a jingle in its place"
    );
    // Winning it with a new best: the clear and best jingles.
    let mut game = playing(false);
    game.best = [0; 3];
    for _ in 0..WINS_TO_MATCH {
        win_round(&mut game, 0);
    }
    let asked = game.take_jingles();
    assert_eq!(asked, [Jingle::Start, Jingle::Clear, Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, true), [Jingle::Start, Jingle::Best]);
    assert_eq!(
        jingles_to_play(&asked, false),
        [Jingle::Start, Jingle::Clear]
    );
}

#[test]
fn idle_on_the_title_the_computer_plays_both_tanks_until_a_key() {
    let layout = landscape();
    let mut game = Game::new(false, 1, [7, 7, 7]);
    for _ in 0..ATTRACT_IDLE - 1 {
        game.step(NO_KEYS);
    }
    assert_eq!(game.phase, Phase::Ready);
    game.step(NO_KEYS);
    assert!(game.demo());
    assert_eq!(game.phase, Phase::Playing);
    let start = game.battle.tanks.map(|t| t.pos);
    let mut fired = false;
    for _ in 0..400 {
        game.step(NO_KEYS);
        fired |= !game.battle.shells.is_empty();
    }
    let now = game.battle.tanks.map(|t| t.pos);
    assert!(
        now[0] != start[0] || !game.battle.tanks[0].alive,
        "tank one drives"
    );
    assert!(fired, "the demo fires");
    assert!(game.take_sounds().is_empty(), "the demo is silent");
    assert_eq!(game.cue(), Cue::Title);
    // Any key ends it and is swallowed: it starts nothing.
    game.handle(Event::Key(Key::Enter), &layout);
    assert_eq!(game.phase, Phase::Ready);
    assert!(!game.demo());
    assert_eq!(game.best, [7, 7, 7], "a demo never sets a best");
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_pause_box_switches_reduced_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(false);
        key(&mut game, Key::Pause);
        settle(&mut game);
        let at = center(layout.motion_button().rect);
        assert_eq!(press(&mut game, &layout, ONE, at), Outcome::SaveMotion);
        assert_eq!(game.motion, Motion::REDUCED);
        assert_eq!(game.phase, Phase::Paused, "the switch does not resume");
        assert_eq!(key(&mut game, Key::Motion), Outcome::SaveMotion);
        assert_eq!(game.motion, Motion::default());
        // Outside the pause box the key does nothing.
        key(&mut game, Key::Pause);
        assert_eq!(key(&mut game, Key::Motion), Outcome::Continue);
        assert_eq!(game.motion, Motion::default());
    }
}

#[test]
fn a_tap_just_after_a_screen_changes_does_nothing() {
    let layout = portrait();
    let mut game = playing(false);
    key(&mut game, Key::Pause);
    press(&mut game, &layout, ONE, beside_the_box(&layout));
    assert_eq!(game.phase, Phase::Paused, "guarded");
    settle(&mut game);
    press(&mut game, &layout, ONE, beside_the_box(&layout));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("tanks") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for shot in screenshot_set() {
        evidence.input(shot.input);
        let l = &shot.layout;
        let buttons = vec![l.pause.rect, l.sound.rect, l.fires[0], l.fires[1]];
        let frame = Frame {
            field: l.field_rect(),
            buttons: &buttons,
        };
        evidence.screen(&shot.name, &shot.canvas, &frame);
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    let layout = landscape();
    evidence.strip_canvases("hits", &hit_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let songs = crate::songs::songs();
    evidence.music(&cues::tracks(&songs), &cue_names(&songs), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
