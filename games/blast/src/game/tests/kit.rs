//! Blast under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()`, the screenshot set's hard
//! pixels, colours and text, the touch targets, the flash rate of a
//! storm of catches, colour-blind pairs, the effects, the music sheet,
//! the juice, the demo, the pause switch, the tap guard and the
//! `screenshots` and `evidence` writers.

use super::*;
use crate::{palette, sounds, sprites};
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues::{self, Cue};
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::{BLACK as KEY, DUSK, SPACE, contrast};
use sandbox_ui::pixel::registry::{
    ART_MARGIN, check_budgets, check_colors, check_draws_inside, check_frames, check_layers,
    check_master, check_sizes,
};
use sandbox_ui::pixel::{Layers, Look, cvd, shots::Shots};
use sandbox_ui::widgets::{
    check_decision_text, check_game_over, check_mute, check_prompts, check_text,
};
use sandbox_ui::{InputKind, Rgb};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of decisions: start, restart, choices and going on.
const DECISIONS: [&str; 6] = ["START", "AGAIN", "GO ON", "PLAYER", "PLAYERS", "MODE"];

/// One screen of the set: its name, canvas (text recorded), layout, the
/// mode whose HUD it shows and the input whose words it shows.
pub(super) struct Screen {
    pub name: String,
    pub canvas: Canvas,
    pub layout: Layout,
    pub mode: Mode,
    pub input: InputKind,
}

fn draw(game: &Game, layout: &Layout) -> Canvas {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    canvas.record_text(true);
    game.draw(&mut canvas, layout);
    canvas
}

/// A level in full swing: every kind about, lanterns down, a cross of
/// flames burning two foes in a chain (points and the chain rising),
/// pickups, the exit and a crumbling block.
fn busy_moment(input: InputKind, layout: &Layout) -> Game {
    let mut game = playing(Mode::Solo);
    game.input = input;
    game.steps = 300;
    busy(&mut game);
    game.blast
        .enemies
        .push(Enemy::new(Kind::Slime, (6, 5), Dir::Up));
    game.banner = None;
    game.step(layout);
    game.step(layout);
    game
}

/// A versus round late on: both miners, a lantern down, the squeeze
/// under way, a thumb on player 1's stick.
fn versus_round(input: InputKind, layout: &Layout) -> Game {
    let mut versus = Game::new(true, 5, 0);
    versus.input = input;
    down(&mut versus, Key::Two);
    run(&mut versus, layout, 130);
    // A thumb on player 1's half of the grid, clear of the HUD.
    let s0 = if layout.portrait {
        (68, 300)
    } else {
        (150, 170)
    };
    assert_eq!(layout.owner(s0), 0);
    press(&mut versus, layout, THUMB[1], s0);
    slide(&mut versus, layout, THUMB[1], (s0.0 + 18, s0.1 - 8));
    versus.blast.wins = [1, 2];
    versus.blast.players[0].pos = centre((5, 5));
    versus.blast.time_left = SQUEEZE_STEPS + 1;
    versus.blast.bombs.push(Bomb {
        cell: (11, 11),
        owner: 1,
        fuse: 330,
        range: 3,
    });
    run(&mut versus, layout, 300);
    assert_eq!(versus.phase, Phase::Playing);
    versus
}

/// Every screen the screenshots show, in both layouts, for keys and for
/// touch: ready, the demo, playing, a busy moment, a burst, a banner,
/// paused, muted, game over, a versus round and the match's end.
pub(super) fn screenshot_set() -> Vec<Screen> {
    let mut set = Vec::new();
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
            let mut add = |screen: &str, game: &Game| {
                set.push(Screen {
                    name: format!("{name}-{word}-{screen}"),
                    canvas: draw(game, &layout),
                    layout: layout.clone(),
                    mode: game.mode(),
                    input,
                });
            };
            let mut game = Game::new(false, 1, 1_234);
            game.input = input;
            run(&mut game, &layout, 20);
            add("ready", &game);
            run(&mut game, &layout, ATTRACT_IDLE + 400);
            assert!(game.demo());
            add("demo", &game);
            let mut game = Game::new(false, 1, 1_234);
            game.input = input;
            down(&mut game, Key::One);
            // Walk out and drop a lantern, then hide round the corner.
            let walk = |game: &mut Game, key: Key, steps: u32| {
                down(game, key);
                run(game, &layout, steps);
                up(game, key);
            };
            walk(&mut game, Key::Right, 16);
            down(&mut game, Key::Space);
            walk(&mut game, Key::Left, 16);
            walk(&mut game, Key::Down, 16);
            run(&mut game, &layout, FUSE_STEPS - 60);
            add("playing", &game);
            while game.blast.flames.len() < 3 {
                game.step(&layout);
            }
            run(&mut game, &layout, 4);
            add("burst", &game);
            let mut game = busy_moment(input, &layout);
            add("busy", &game);
            game.show("HURRY UP!".to_string(), true);
            run(&mut game, &layout, 30);
            add("banner", &game);
            game.banner = None;
            down(&mut game, Key::P);
            add("paused", &game);
            down(&mut game, Key::P);
            down(&mut game, Key::M);
            add("muted", &game);
            down(&mut game, Key::M);
            lose_last_life(&mut game, 4_321);
            run(&mut game, &layout, RESTART_STEPS as u32);
            add("over", &game);
            let mut versus = versus_round(input, &layout);
            add("versus", &versus);
            versus.blast.stage = Stage::MatchOver { winner: 1 };
            versus.phase = Phase::Over;
            versus.over_step = 0;
            add("match", &versus);
        }
    }
    set
}

/// The screens, saved when `RUSTGAME_SHOTS` names a folder (see the
/// `rustgame-pixel-art` skill).
#[test]
fn screenshots() {
    let Some(shots) = Shots::from_env("blast") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of catches: a slime on the miner every step for
/// two seconds, the miner stood up again at once, the flash gated.
fn catch_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing(Mode::Solo);
    (0..120)
        .map(|_| {
            game.blast.lives = 3;
            let at = game.blast.players[0].pos;
            game.blast.players[0].life = Life::Alive;
            game.blast.players[0].safe = 0;
            game.blast.enemies.clear();
            let mut slime = Enemy::new(Kind::Slime, (1, 1), Dir::Up);
            slime.pos = at;
            game.blast.enemies.push(slime);
            game.step(layout);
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
    for name in ["p1_down", "p2_side", "slime", "bat", "wisp", "lantern"] {
        assert!(sprites::hit_box(name).is_some(), "{name}");
        assert!(art.iter().any(|a| a.name == name), "{name}");
    }
}

/// The black shape of an actor's frame, as a set of pixels.
fn silhouette(frame: &[sandbox_ui::pixel::SpriteLayer]) -> Vec<(i32, i32)> {
    let art = Layers::new(frame);
    let (w, h) = art.size();
    let mut canvas = Canvas::new(w, h);
    art.draw(&mut canvas, (0, 0), Look::PLAIN, Rect::new(0, 0, w, h));
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.get(x, y) != Some(KEY))
        .collect()
}

#[test]
fn the_two_miners_differ_by_shape_as_well_as_colour() {
    for dir in Dir::ALL {
        let (one, _) = sprites::miner_frames(0, dir);
        let (two, _) = sprites::miner_frames(1, dir);
        for k in 0..one.len() {
            let (a, b) = (silhouette(one[k]), silhouette(two[k]));
            let differ = a.iter().filter(|p| !b.contains(p)).count()
                + b.iter().filter(|p| !a.contains(p)).count();
            assert!(differ >= 8, "{dir:?} frame {k}: {differ} px apart");
        }
    }
    // And in colour, for colour-blind players too: sky against sand.
    let pairs = [("p1", palette::P1[1], "p2", palette::P2[1])];
    assert!(cvd::check_pairs(&pairs).is_empty());
}

/// Value over hue: in a greyscale picture each miner's overalls part
/// from every hazard and from the ground by 1.5:1 at least (the
/// coordinator's rule until the kit has a check; `cvd::check_pairs`
/// would also pass a pair on hue alone).
#[test]
fn miners_part_from_hazards_in_grey() {
    let grounds = [("seam", KEY), ("gravel", SPACE), ("pebble", DUSK)];
    let mut misses = Vec::new();
    for (miner, colour) in [("p1", palette::P1[1]), ("p2", palette::P2[1])] {
        for (name, other) in palette::HAZARDS.into_iter().chain(grounds) {
            let ratio = contrast(cvd::grey(colour), cvd::grey(other));
            if ratio < 1.5 {
                misses.push(format!("{miner} on {name}: {ratio:.2}"));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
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
fn threats_stand_out_on_every_ground() {
    let threats = [
        ("slime", palette::SLIME),
        ("bat", palette::BAT),
        ("lantern", palette::GLOW),
        ("flame", palette::FLAME),
    ];
    let mut misses = check_stand_out(&threats, &palette::FLOOR_GROUNDS, KEY);
    // Wisps drift through sandstone too.
    let wisp = [("wisp", palette::WISP)];
    misses.extend(check_stand_out(&wisp, &palette::GROUNDS, KEY));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn friend_foe_and_pickups_stay_apart_for_colour_blind_players() {
    let mut pairs: Vec<(&str, Rgb, &str, Rgb)> = Vec::new();
    for (miner, colour) in [("p1", palette::P1[1]), ("p2", palette::P2[1])] {
        for (name, colors) in [
            ("slime", palette::SLIME),
            ("bat", palette::BAT),
            ("wisp", palette::WISP),
        ] {
            pairs.push((miner, colour, name, colors[1]));
        }
        pairs.push((miner, colour, "floor", DUSK));
    }
    pairs.push(("pickup", palette::TABLET[1], "flame", palette::FLAME[1]));
    pairs.push(("lantern", palette::GLOW[1], "floor", DUSK));
    pairs.push(("flame", palette::FLAME[2], "floor", SPACE));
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
fn the_controls_are_thumb_sized_and_the_buttons_reachable() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        for mode in [Mode::Solo, Mode::Versus] {
            let hud = layout.hud(mode);
            let play: Vec<(&str, Rect)> = hud
                .bombs
                .iter()
                .map(|&r| ("bomb", r))
                .chain(hud.pads.iter().map(|&r| ("pad", r)))
                .collect();
            misses.extend(check_targets(&play, layout.size, TARGET_CSS));
            let small = [
                (hud.pause.action, hud.pause.rect),
                (hud.sound.action, hud.sound.rect),
            ];
            misses.extend(check_targets(&small, layout.size, TARGET_FLOOR_CSS));
            misses.extend(check_mute(&small, layout.size));
        }
        // The title's choices, and the pause box's buttons (apart screens).
        let [solo, versus] = layout.options();
        let title = [("1 player", solo), ("2 players", versus)];
        misses.extend(check_targets(&title, layout.size, TARGET_CSS));
        let pause = [
            ("menu", layout.menu_button()),
            ("motion", layout.motion_button()),
        ];
        misses.extend(check_targets(&pause, layout.size, TARGET_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_storm_of_catches_flashes_under_three_a_second() {
    let layout = landscape();
    let field = layout.field_rect();
    let lums: Vec<f32> = catch_storm(&layout)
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
fn a_caught_miner_stops_shakes_and_flashes_the_grid() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    let mut slime = Enemy::new(Kind::Slime, (1, 1), Dir::Up);
    slime.pos = game.blast.players[0].pos;
    game.blast.enemies.push(slime);
    game.step(&layout);
    assert_eq!(game.blast.players[0].life, Life::Dying(0));
    assert_eq!(game.stop.left, CAUGHT_STOP);
    assert_eq!(game.shake.reach(), CAUGHT_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    // The grid holds still while stopped.
    let before = game.blast.players.clone();
    game.step(&layout);
    assert_eq!(game.blast.players, before);
    // Reduced motion: no jolt.
    let mut a = Canvas::new(layout.size.0, layout.size.1);
    game.motion = Motion::REDUCED;
    game.draw(&mut a, &layout);
    game.shake = Shake::default();
    let mut b = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut b, &layout);
    assert_eq!(a, b);
    // The HUD never shakes, even with full motion.
    game.motion = Motion::default();
    game.shake.kick(CAUGHT_SHAKE);
    let mut c = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut c, &layout);
    let field = layout.field_rect();
    for y in 0..layout.size.1 {
        for x in 0..layout.size.0 {
            let on = x >= field.x && x < field.x + field.w && y >= field.y && y < field.y + field.h;
            if !on {
                assert_eq!(b.get(x, y), c.get(x, y), "({x}, {y})");
            }
        }
    }
}

#[test]
fn foes_burnt_together_pop_their_points_and_the_chain() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    for cell in [(5, 5), (7, 5)] {
        game.blast
            .enemies
            .push(Enemy::new(Kind::Bat, cell, Dir::Up));
    }
    game.blast.bombs.push(Bomb {
        cell: (6, 5),
        owner: 0,
        fuse: 1,
        range: 2,
    });
    game.step(&layout);
    let texts: Vec<&str> = game.popups().map(|p| p.text.as_str()).collect();
    let points = Kind::Bat.points().to_string();
    assert_eq!(
        texts.iter().filter(|t| **t == points).count(),
        2,
        "{texts:?}"
    );
    assert!(texts.contains(&"CHAIN X2"), "{texts:?}");
    assert!(game.take_sounds().contains(&"chain"));
    assert_eq!(game.shake.reach(), CHAIN_SHAKE.0);
    // One foe alone is no chain: no shake.
    let mut game = playing(Mode::Solo);
    game.blast
        .enemies
        .push(Enemy::new(Kind::Bat, (5, 5), Dir::Up));
    game.blast.bombs.push(Bomb {
        cell: (6, 5),
        owner: 0,
        fuse: 1,
        range: 2,
    });
    game.step(&layout);
    assert_eq!(game.shake.reach(), 0);
    assert_eq!(game.chain.0, 1);
}

#[test]
fn a_power_up_names_itself_over_the_miner() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    let at = game.blast.players[0].cell();
    game.blast.pickups.push(Pickup {
        cell: at,
        power: Power::Range,
    });
    game.step(&layout);
    let texts: Vec<&str> = game.popups().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["FLAME UP"]);
}

#[test]
fn the_music_follows_the_screen() {
    let layout = landscape();
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    down(&mut game, Key::One);
    assert_eq!(game.cue(), Cue::Stage(1));
    assert_eq!(game.take_jingles(), [Jingle::Start]);
    game.blast.level = 5;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.blast.time_left = blast_core::HURRY_STEPS;
    assert_eq!(game.cue(), Cue::Hurry);
    lose_last_life(&mut game, 0);
    assert_eq!(game.cue(), Cue::Silent);
    assert_eq!(game.take_jingles(), [Jingle::Over]);
    // Versus hurries with the squeeze.
    let mut game = playing(Mode::Versus);
    assert_eq!(game.cue(), Cue::Stage(1));
    game.blast.time_left = SQUEEZE_STEPS;
    assert_eq!(game.cue(), Cue::Hurry);
    // Clearing a level plays the clear jingle in place of its effect.
    let mut game = playing(Mode::Solo);
    game.take_jingles();
    let exit = game.blast.players[0].cell();
    game.blast.exit = Some(exit);
    game.step(&layout);
    assert_eq!(game.take_jingles(), [Jingle::Clear]);
    assert!(!game.take_sounds().contains(&"clear"));
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing(Mode::Solo);
    game.take_jingles();
    lose_last_life(&mut game, 900);
    let asked = game.take_jingles();
    assert_eq!(asked, [Jingle::Over, Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, true), [Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, false), [Jingle::Over]);
}

#[test]
fn idle_on_the_title_the_game_plays_itself_until_a_key() {
    let layout = landscape();
    let mut game = Game::new(false, 1, 700);
    run(&mut game, &layout, ATTRACT_IDLE - 1);
    assert_eq!(game.phase, Phase::Ready);
    run(&mut game, &layout, 1);
    assert!(game.demo());
    assert_eq!((game.phase, game.mode()), (Phase::Playing, Mode::Solo));
    let start = game.blast.players[0].pos;
    run(&mut game, &layout, 200);
    assert_ne!(game.blast.players[0].pos, start, "the autopilot walks");
    assert!(game.take_sounds().is_empty(), "the demo is silent");
    assert_eq!(game.cue(), Cue::Title);
    game.blast.score = 9_999;
    // Any key ends it and is swallowed: it starts nothing.
    down(&mut game, Key::One);
    assert_eq!(game.phase, Phase::Ready);
    assert!(!game.demo());
    assert_eq!(game.best, 700, "a demo never sets a best");
    down(&mut game, Key::One);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_pause_box_switches_reduced_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(Mode::Solo);
        down(&mut game, Key::P);
        run(&mut game, &layout, 20);
        let at = center(layout.motion_button());
        assert_eq!(press(&mut game, &layout, THUMB[0], at), Outcome::SaveMotion);
        assert_eq!(game.motion, Motion::REDUCED);
        assert_eq!(game.phase, Phase::Paused, "the switch does not resume");
        assert_eq!(down(&mut game, Key::R), Outcome::SaveMotion);
        assert_eq!(game.motion, Motion::default());
        // Outside the pause box the key does nothing.
        down(&mut game, Key::P);
        assert_eq!(down(&mut game, Key::R), Outcome::Continue);
        assert_eq!(game.motion, Motion::default());
    }
}

#[test]
fn a_tap_just_after_the_game_ends_does_not_restart_it() {
    let layout = portrait();
    let mut game = playing(Mode::Solo);
    lose_last_life(&mut game, 10);
    for _ in 0..RESTART_STEPS {
        game.step(&layout);
    }
    press(&mut game, &layout, THUMB[0], (100, 100));
    assert_eq!(game.phase, Phase::Playing, "the guard is long over");
    // Pausing guards the next tap for a moment.
    let mut game = playing(Mode::Solo);
    down(&mut game, Key::P);
    press(&mut game, &layout, THUMB[0], (100, 200));
    assert_eq!(game.phase, Phase::Paused, "guarded");
    run(&mut game, &layout, 16);
    press(&mut game, &layout, THUMB[0], (100, 200));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("blast") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for shot in screenshot_set() {
        evidence.input(shot.input);
        let hud = shot.layout.hud(shot.mode);
        let mut buttons = vec![hud.pause.rect, hud.sound.rect];
        buttons.extend(&hud.bombs);
        let frame = Frame {
            field: shot.layout.field_rect(),
            buttons: &buttons,
        };
        evidence.screen(&shot.name, &shot.canvas, &frame);
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    let layout = landscape();
    evidence.strip_canvases("catches", &catch_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let songs = crate::songs::songs();
    evidence.music(&cues::tracks(&songs), &cue_names(&songs), MUSIC_BUDGET);
    evidence.finish();
}
