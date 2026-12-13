//! Arena under the collection kit (`plans/claude/collection-kit.md`):
//! the art checks over `sprites::art()`, the screenshot set's hard
//! pixels, colours and text, the touch targets, the flash rate of a
//! storm of hits, colour-blind pairs, the reserved danger hues, the
//! effects, the music sheet, the juice, and the `evidence` and
//! `screenshots` writers.

use super::*;
use crate::{sounds, sprites};
use arena_core::Bullet;
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::MUSIC_BUDGET;
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, check_colour_budget, check_hard,
    check_stand_out, colours, flashes, mean_luminance, off_master, worst_second,
};
use sandbox_ui::pixel::palette::{BLACK as KEY, DUSK, SPACE};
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
const DECISIONS: [&str; 5] = ["START", "AGAIN", "GO ON", "SCORE", "BEST"];

/// One screen of the set: its name, canvas (text recorded), layout and
/// the input whose words it shows.
pub(super) struct Screen {
    pub name: String,
    pub canvas: Canvas,
    pub layout: Layout,
    pub input: InputKind,
}

fn draw(game: &Game, layout: &Layout) -> Canvas {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    canvas.record_text(true);
    game.draw(&mut canvas, layout);
    canvas
}

/// A wave in full swing: every kind about, turrets' shots in the air,
/// pickups down, the robot firing right through a line of slimes so
/// blasts go off and points rise.
fn busy(input: InputKind, layout: &Layout) -> Game {
    let mut game = playing();
    game.input = input;
    game.arena.wave = 5;
    game.arena.streak = 14;
    let robot = Vec2::new(70.0, 128.0);
    game.arena.player.pos = robot;
    let kinds = [
        (Kind::Wanderer, Vec2::new(60.0, 40.0)),
        (Kind::Splitter, Vec2::new(150.0, 36.0)),
        (Kind::Shooter, Vec2::new(280.0, 50.0)),
        (Kind::Bit, Vec2::new(200.0, 210.0)),
        (Kind::Brute, Vec2::new(280.0, 200.0)),
        (Kind::Chaser, Vec2::new(40.0, 210.0)),
    ];
    for (i, (kind, pos)) in kinds.into_iter().enumerate() {
        let mut e = enemy(kind, pos);
        e.age = i as u32 * 7;
        if kind == Kind::Brute {
            e.hp = 5;
        }
        game.arena.enemies.push(e);
    }
    for x in [110.0, 130.0, 150.0] {
        game.arena
            .enemies
            .push(enemy(Kind::Chaser, Vec2::new(x, 128.0)));
    }
    for (i, power) in [Power::Rapid, Power::Life].into_iter().enumerate() {
        game.arena.pickups.push(Pickup {
            pos: Vec2::new(200.0 + 40.0 * i as f32, 110.0),
            power,
            life: 300,
        });
    }
    game.arena.player.rapid = 400;
    let keys = Keys {
        aim_right: true,
        ..NO_KEYS
    };
    for _ in 0..16 {
        game.step(keys, layout);
        // Keep the turrets' shots coming at the robot.
        game.arena.player.invulnerable = 0;
        game.arena.shots.retain(|s| (s.pos - robot).length() > 20.0);
    }
    for (x, y) in [(200.0, 70.0), (230.0, 90.0), (180.0, 160.0)] {
        game.arena.shots.push(Bullet {
            pos: Vec2::new(x, y),
            vel: Vec2::new(-1.0, 0.5),
        });
    }
    game
}

/// Every screen the screenshots show, in both layouts, for keys and for
/// touch: ready, playing (busy), a banner, paused, muted and game over
/// (once the restart line shows).
pub(super) fn screenshot_set() -> Vec<Screen> {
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
            let mut game = Game::new(false, 1, 1_234);
            game.input = input;
            for _ in 0..20 {
                game.step(NO_KEYS, &layout);
            }
            add("ready", &game);
            let mut game = busy(input, &layout);
            add("playing", &game);
            game.banner = Some(("WAVE 6".to_string(), game.steps + BANNER_STEPS - 20));
            add("banner", &game);
            game.banner = None;
            key(&mut game, Key::Pause);
            add("paused", &game);
            key(&mut game, Key::Pause);
            game.sound_on = false;
            add("muted", &game);
            game.sound_on = true;
            lose_last_life(&mut game, 4_321);
            for _ in 0..RESTART_STEPS {
                game.step(NO_KEYS, &layout);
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
    let Some(shots) = Shots::from_env("arena") else {
        return;
    };
    for shot in screenshot_set() {
        shots.save(&shot.name, &shot.canvas);
    }
}

/// The frames of a storm of hits: a slime on the robot every step for
/// two seconds, its lives topped up, the screen flash gated.
fn hit_storm(layout: &Layout) -> Vec<Canvas> {
    let mut game = playing();
    (0..120)
        .map(|_| {
            game.arena.lives = 5;
            game.arena.player.invulnerable = 0;
            let at = game.arena.player.pos;
            game.arena.enemies.push(enemy(Kind::Chaser, at));
            game.step(NO_KEYS, layout);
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
    // Every actor with a hit circle in the rules has art over it.
    for name in [
        "robot_front",
        "slime",
        "drone",
        "blob",
        "bit",
        "turret",
        "brute",
        "bolt",
        "bullet_pellet",
        "pickup_life",
    ] {
        assert!(sprites::hit_box(name).is_some(), "{name}");
        assert!(art.iter().any(|a| a.name == name), "{name}");
    }
}

#[test]
fn only_turret_shots_wear_the_danger_hues() {
    let art = sprites::art();
    let misses = check_reserved(&art, &palette::DANGER, |a| a.name.starts_with("bullet"));
    assert!(misses.is_empty(), "{misses:#?}");
    let named = palette::named();
    let worn: Vec<_> = named
        .iter()
        .filter(|(name, c)| *name != "PELLET" && palette::DANGER.contains(c))
        .collect();
    assert!(worn.is_empty(), "{worn:?}");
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
        ("drone", palette::DRONE),
        ("blob", palette::BLOB),
        ("turret", palette::TURRET),
        ("brute", palette::BRUTE),
    ];
    let mut misses = check_stand_out(&threats, &palette::GROUNDS, KEY);
    let shots = [("pellet", palette::PELLET)];
    misses.extend(check_stand_out(&shots, &palette::SHOT_GROUNDS, KEY));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn friend_foe_and_pickups_stay_apart_for_colour_blind_players() {
    let robot = palette::ROBOT[2];
    let mut pairs = Vec::new();
    for (name, colors) in [
        ("slime", palette::SLIME),
        ("drone", palette::DRONE),
        ("blob", palette::BLOB),
        ("turret", palette::TURRET),
        ("brute", palette::BRUTE),
    ] {
        pairs.push(("robot", robot, name, colors[1]));
    }
    // A turret's shot reads as its white core in an orchid rim.
    pairs.push(("pickup", palette::PICKUP[1], "pellet", palette::PELLET[2]));
    pairs.push(("pellet", palette::PELLET[2], "floor", DUSK));
    pairs.push(("bolt", palette::BOLT[1], "floor", SPACE));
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
fn the_pads_are_thumb_sized_and_the_buttons_reachable() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let pads: Vec<(&str, Rect)> = layout.pads.to_vec();
        misses.extend(check_targets(&pads, layout.size, TARGET_CSS));
        let mut all: Vec<(&str, Rect)> =
            layout.buttons.iter().map(|b| (b.action, b.rect)).collect();
        all.push(("motion", Game::new(false, 1, 0).motion_button(&layout)));
        misses.extend(check_targets(&all, layout.size, TARGET_FLOOR_CSS));
        misses.extend(check_mute(&all, layout.size));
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
fn a_hit_stops_shakes_and_flashes_the_floor() {
    let layout = landscape();
    let mut game = playing();
    let at = game.arena.player.pos;
    game.arena.enemies.push(enemy(Kind::Chaser, at));
    game.step(NO_KEYS, &layout);
    assert_eq!(game.arena.lives, arena_core::START_LIVES - 1);
    assert_eq!(game.stop.left, HIT_STOP);
    assert_eq!(game.shake.reach(), HIT_SHAKE.0);
    assert!(game.flash.age(game.steps).is_some());
    assert_eq!(game.booms.last().map(|b| b.kind), Some(None));
    // The floor holds still while stopped.
    let sparks = game.arena.sparks.clone();
    game.step(NO_KEYS, &layout);
    assert_eq!(game.arena.sparks, sparks);
    // Reduced motion: no jolt, only the flash's border.
    let mut a = Canvas::new(layout.size.0, layout.size.1);
    game.motion = Motion::REDUCED;
    game.draw(&mut a, &layout);
    game.shake = Shake::default();
    let mut b = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut b, &layout);
    assert_eq!(a, b);
}

#[test]
fn a_kill_blasts_and_pops_its_points_at_the_multiplier() {
    let layout = landscape();
    let mut game = playing();
    game.arena.streak = 2 * arena_core::MULTIPLIER_KILLS;
    let robot = game.arena.player.pos;
    game.arena
        .enemies
        .push(enemy(Kind::Chaser, robot + Vec2::new(40.0, 0.0)));
    let keys = Keys {
        aim_right: true,
        ..NO_KEYS
    };
    for _ in 0..20 {
        game.step(keys, &layout);
    }
    assert!(game.arena.enemies.is_empty());
    let texts: Vec<&str> = game.popups().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["300"], "x3 a slime");
    assert_eq!(
        game.booms.iter().map(|b| b.kind).collect::<Vec<_>>(),
        [Some(Kind::Chaser)]
    );
}

#[test]
fn a_rising_multiplier_pops_up_and_chimes() {
    let layout = landscape();
    let mut game = playing();
    game.arena.streak = arena_core::MULTIPLIER_KILLS - 1;
    let robot = game.arena.player.pos;
    game.arena
        .enemies
        .push(enemy(Kind::Wanderer, robot + Vec2::new(30.0, 0.0)));
    let keys = Keys {
        aim_right: true,
        ..NO_KEYS
    };
    let mut sounds = Vec::new();
    for _ in 0..20 {
        game.step(keys, &layout);
        sounds.extend(game.take_sounds());
    }
    assert_eq!(game.arena.multiplier(), 2);
    assert!(sounds.contains(&"multi"), "{sounds:?}");
    let texts: Vec<&str> = game.popups().map(|p| p.text.as_str()).collect();
    assert!(texts.contains(&"X2"), "{texts:?}");
}

#[test]
fn a_struck_brute_throws_sparks_and_cracks() {
    let layout = landscape();
    let mut game = playing();
    let robot = game.arena.player.pos;
    let mut brute = enemy(Kind::Brute, robot + Vec2::new(50.0, 0.0));
    brute.reload = 0;
    game.arena.enemies.push(brute);
    let keys = Keys {
        aim_right: true,
        ..NO_KEYS
    };
    let mut dinged = false;
    for _ in 0..40 {
        game.step(keys, &layout);
        game.arena.player.invulnerable = 100;
        dinged |= !game.dings.is_empty();
    }
    assert!(dinged);
    let brute = game.arena.enemies.iter().find(|e| e.kind == Kind::Brute);
    let hp = brute.map_or(0, |b| b.hp);
    assert!(hp < arena_core::BRUTE_HP, "{hp}");
    assert_eq!(sprites::brute_frame(arena_core::BRUTE_HP, 12), 0);
    assert_eq!(sprites::brute_frame(6, 12), 1);
    assert_eq!(sprites::brute_frame(2, 12), 2);
}

#[test]
fn the_music_follows_the_screen() {
    let mut game = game();
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Start);
    assert_eq!(game.cue(), Cue::Stage(1));
    assert_eq!(game.take_jingles(), [Jingle::Start]);
    game.arena.wave = 7;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.arena.streak = arena_core::MULTIPLIER_KILLS * (HURRY_MULTIPLIER - 1);
    assert_eq!(game.cue(), Cue::Hurry);
    game.arena.streak = 0;
    assert_eq!(game.cue(), Cue::Stage(3));
    game.arena
        .enemies
        .push(enemy(Kind::Brute, Vec2::new(30.0, 30.0)));
    assert_eq!(game.cue(), Cue::Hurry, "a brute on the floor");
    game.arena.enemies.clear();
    lose_last_life(&mut game, 0);
    assert_eq!(game.cue(), Cue::Silent);
    assert_eq!(game.take_jingles(), [Jingle::Over]);
}

#[test]
fn a_new_best_plays_its_jingle_in_place_of_the_game_over_one() {
    let mut game = playing();
    game.take_jingles();
    lose_last_life(&mut game, 900);
    let asked = game.take_jingles();
    assert_eq!(asked, [Jingle::Over, Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, true), [Jingle::Best]);
    assert_eq!(jingles_to_play(&asked, false), [Jingle::Over]);
}

#[test]
fn clearing_a_wave_plays_the_clear_jingle() {
    let layout = landscape();
    let mut game = playing();
    game.take_jingles();
    game.arena.wave = 1;
    game.arena.between = 0;
    game.arena.pending.clear();
    let robot = game.arena.player.pos;
    game.arena
        .enemies
        .push(enemy(Kind::Wanderer, robot + Vec2::new(30.0, 0.0)));
    let keys = Keys {
        aim_right: true,
        ..NO_KEYS
    };
    for _ in 0..20 {
        game.step(keys, &layout);
    }
    assert!(game.arena.enemies.is_empty());
    assert_eq!(game.take_jingles(), [Jingle::Clear]);
}

#[test]
fn the_pause_box_switches_reduced_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        key(&mut game, Key::Pause);
        for _ in 0..20 {
            game.step(NO_KEYS, &layout);
        }
        let at = center(game.motion_button(&layout));
        let outcome = game.handle(
            Event::Press {
                id: LEFT_THUMB,
                pos: at,
            },
            &layout,
        );
        assert_eq!(outcome, Outcome::SaveMotion);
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
fn the_robot_reads_apart_from_every_hazard_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_tap_just_after_the_game_ends_does_not_restart_it() {
    let layout = portrait();
    let mut game = playing();
    lose_last_life(&mut game, 10);
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS, &layout);
    }
    press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
    assert_eq!(game.phase, Phase::Playing, "the guard is long over");
    // Starting guards the next tap for a moment.
    let mut game = Game::new(true, 1, 0);
    press(&mut game, &layout, LEFT_THUMB, pad(&layout, 0));
    key(&mut game, Key::Pause);
    press(&mut game, &layout, RIGHT_THUMB, pad(&layout, 1));
    assert_eq!(game.phase, Phase::Paused, "guarded");
}

#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("arena") else {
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
    evidence.strip_canvases("hits", &hit_storm(&layout), layout.field_rect());
    evidence.effects(&sounds::sounds(), &[]);
    let songs = crate::songs::songs();
    evidence.music(&cues::tracks(&songs), &cue_names(&songs), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
