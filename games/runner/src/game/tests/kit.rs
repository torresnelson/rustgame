//! The collection kit's checks on Runner (`plans/claude/collection-kit.md`,
//! section 3.2, and the pixel craft principles), and the `evidence` test
//! `evidence.sh runner` runs.

use super::*;
use crate::{palette, songs, sounds, sprites};
use runner_core::{FLYER_H, FLYER_W, GEM_SIZE};
use sandbox_ui::juice::{self, Motion};
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::{self as music_kit, MUSIC_BUDGET};
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::registry::{self, ART_MARGIN};
use sandbox_ui::pixel::{cvd, measure};
use sandbox_ui::widgets;
use sandbox_ui::widgets::{check_decision_text, check_game_over, check_mute, check_prompts};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of Runner's decision lines: start, restart, go on, and the
/// game over panel's score and best (the HUD's `SCORE` and `BEST` are
/// `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 5] = ["START", "AGAIN", "ON", "SCORE", "BEST"];

/// The core's hit boxes the art sits on.
fn hit_box(name: &str) -> Option<(i32, i32)> {
    let robot = RUNNER_W as i32;
    match name {
        "robot" => Some((robot, STAND_H as i32)),
        "robot-duck" => Some((robot, runner_core::DUCK_H as i32)),
        "flyer" => Some((FLYER_W as i32, FLYER_H as i32)),
        "gem" => Some((GEM_SIZE as i32, GEM_SIZE as i32)),
        _ => None,
    }
}

#[test]
fn the_art_keeps_its_budgets_sizes_and_colours() {
    let art = sprites::art();
    let mut misses = registry::check_layers(&art);
    misses.extend(registry::check_budgets(&art));
    misses.extend(registry::check_frames(&art));
    misses.extend(registry::check_master(&art));
    misses.extend(registry::check_draws_inside(&art));
    misses.extend(registry::check_sizes(&art, hit_box, ART_MARGIN));
    let mut colors = vec![("logo outline", palette::LOGO.outline)];
    for (name, set) in [
        ("sky", &palette::SKY_BANDS[..]),
        ("far range", &palette::FAR_RANGE),
        ("middle range", &palette::MID_RANGE),
        ("hills", &palette::HILL),
        ("plate", &palette::PLATE),
        ("flash", &palette::FLASH),
        ("gem sparks", &palette::GEM_SPARKS),
        ("knock", &palette::KNOCK.flash),
        ("knock", &palette::KNOCK.hot),
        ("knock", &palette::KNOCK.cool),
        ("knock", &palette::KNOCK.smoke),
        ("knock", &palette::KNOCK.debris),
        ("knock", &palette::KNOCK.debris_cool),
        ("logo", &palette::LOGO.rows),
    ] {
        colors.extend(set.iter().map(|&c| (name, c)));
    }
    misses.extend(registry::check_colors(&colors));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_stones_and_flyers_stand_out_on_every_ground() {
    let threats = [("stone", palette::STONE), ("flyer", palette::FLYER)];
    let mut misses = measure::check_stand_out(&threats, &palette::GROUNDS, BLACK);
    // Under every colour blindness the robot keeps off the hazards and
    // the gem off the stone.
    let robot = palette::ROBOT[1];
    misses.extend(cvd::check_pairs(&[
        ("robot", robot, "flyer", palette::FLYER[1]),
        ("robot", robot, "stone", palette::STONE[1]),
        ("gem", palette::GEM[1], "stone", palette::STONE[1]),
        ("gem", palette::GEM[1], "flyer", palette::FLYER[1]),
    ]));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The robot reads apart from every hazard and ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1): `check_pairs` can pass a pair on
/// hue alone, which a greyscale screen, a dim phone or a player who
/// reads by value does not see.
#[test]
fn the_robot_reads_apart_from_every_hazard_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_screen_is_hard_edged_master_one_grid_and_in_budget() {
    let mut misses = Vec::new();
    let mut fields = Vec::new();
    for shot in screenshot_set(InputKind::Keys) {
        let tag = |m: String| format!("{}: {m}", shot.name);
        misses.extend(measure::check_hard(&shot.canvas).into_iter().map(tag));
        misses.extend(
            measure::check_one_grid(&shot.canvas, 1)
                .into_iter()
                .map(tag),
        );
        let whole = Rect::new(0, 0, shot.layout.size.0, shot.layout.size.1);
        if let Some((c, at)) = measure::off_master(&shot.canvas, whole).first() {
            misses.push(tag(format!("{c:?} at {at:?} is not a master colour")));
        }
        fields.push((
            shot.name.clone(),
            measure::colours(&shot.canvas, shot.layout.field_rect()),
        ));
    }
    let fields: Vec<(&str, _)> = fields
        .iter()
        .map(|(n, s)| (n.as_str(), s.clone()))
        .collect();
    misses.extend(measure::check_colour_budget(
        &fields,
        measure::FIELD_COLOURS,
        measure::FIELD_SHARE,
        measure::FIELD_MAX,
    ));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn text_and_prompts_read_on_a_phone_for_every_input() {
    let mut misses = Vec::new();
    for input in [InputKind::Keys, InputKind::Touch, InputKind::Mouse] {
        for shot in screenshot_set(input) {
            let said = shot.canvas.said();
            let name = &shot.name;
            let tag = |m: String| format!("{input:?} {name}: {m}");
            misses.extend(
                widgets::check_text(said, &shot.canvas, CAP_FLOOR_CSS)
                    .into_iter()
                    .map(tag),
            );
            misses.extend(check_decision_text(said, &DECISIONS).into_iter().map(tag));
            misses.extend(check_prompts(said, input).into_iter().map(tag));
            if name.ends_with("-over") {
                misses.extend(check_game_over(said).into_iter().map(tag));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn buttons_take_a_thumb_on_a_phone() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let buttons: Vec<(&str, Rect)> =
            layout.buttons.iter().map(|b| (b.action, b.rect)).collect();
        misses.extend(check_mute(&buttons, layout.size));
        let play: Vec<_> = (buttons.iter().copied())
            .filter(|b| b.0 == "jump" || b.0 == "duck")
            .collect();
        misses.extend(check_targets(&play, layout.size, TARGET_CSS));
        let pause: Vec<_> = buttons.iter().copied().filter(|b| b.0 == "pause").collect();
        misses.extend(check_targets(&pause, layout.size, TARGET_FLOOR_CSS));
        let motion = [("motion", layout.pause_box().1)];
        misses.extend(check_targets(&motion, layout.size, TARGET_FLOOR_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The HUD holds still under a crash's shake: only the field moves.
#[test]
fn the_hud_holds_still_under_a_shake() {
    for layout in [landscape(), portrait()] {
        let mut still = scene(InputKind::Touch);
        key(&mut still, Key::Sound);
        let mut shaken = scene(InputKind::Touch);
        key(&mut shaken, Key::Sound);
        shaken.shake.kick(CRASH_SHAKE);
        assert_ne!(shaken.shake.offset(shaken.steps, Motion::default()), (0, 0));
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let area = layout.field_rect();
        let sound_off = super::super::draw::sound_off_plate(area);
        let misses = juice::check_still(
            &draw(&still),
            &draw(&shaken),
            area,
            &[("SOUND OFF", sound_off)],
        );
        assert!(misses.is_empty(), "{misses:#?}");
    }
}

/// A crash into a stone, the biggest event, frame by frame (crashing
/// again and again, every 15 steps), in either motion setting.
fn knock_frames(motion: Motion) -> Vec<Canvas> {
    let layout = landscape();
    let mut frames = Vec::new();
    let mut game = playing();
    game.motion = motion;
    for step in 0..120 {
        if step % 15 == 0 {
            game.run.state = State::Running;
            clear(&mut game);
            let at = game.run.runner.x + 14.0;
            game.run.course.obstacles.push(Obstacle {
                kind: Kind::Block,
                x: at,
                w: BLOCKS[0].0,
                h: BLOCKS[0].1,
            });
        }
        game.step(NOTHING);
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        frames.push(canvas);
    }
    frames
}

#[test]
fn crashes_flash_at_most_three_times_a_second() {
    let field = landscape().field_rect();
    for motion in [Motion::default(), Motion::REDUCED] {
        let lums: Vec<f32> = (knock_frames(motion).iter())
            .map(|c| measure::mean_luminance(c, field))
            .collect();
        let worst = measure::worst_second(&measure::flashes(&lums));
        assert!(
            worst <= measure::FLASH_LIMIT,
            "{motion:?}: {worst} a second"
        );
    }
}

#[test]
fn every_effect_is_played_and_in_range_and_the_music_holds() {
    let sounds = sounds::sounds();
    let played = [
        "jump", "land", "duck", "gem", "tick", "hit", "fall", "best", "start", "pause", "resume",
        "over",
    ];
    let mut misses = sfx::measure::check_played(&sounds, &played);
    misses.extend(sfx::measure::check_effects(&sounds, &[]));
    let tracks = cues::tracks(&songs::songs());
    let names = Game::cue_names();
    misses.extend(music_kit::check_sheet(&tracks, &names));
    // The hit leads the music by 1 dB and the jump by 0, in full and on
    // a phone's speaker.
    let leads = [("hit", 1.0), ("jump", 0.0)];
    misses.extend(music_kit::check_mix(&tracks, &sounds, &leads, &leads));
    misses.extend(music_kit::check_loops(&tracks));
    misses.extend(music_kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Runner's evidence: every screen in both layouts for keys and touch,
/// the art sheet, the crash's flash strip, the run cycle, the effects,
/// the music and the grey pairs. Writes only when `RUSTGAME_SHOTS`
/// names a folder (`evidence.sh runner`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("runner") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        evidence.input(input);
        for shot in screenshot_set(input) {
            let buttons: Vec<Rect> = shot.layout.buttons.iter().map(|b| b.rect).collect();
            let frame = Frame {
                field: shot.layout.field_rect(),
                buttons: &buttons,
            };
            evidence.screen(&format!("{word}-{}", shot.name), &shot.canvas, &frame);
        }
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    let field = landscape().field_rect();
    evidence.strip_canvases("knock", &knock_frames(Motion::default()), field);
    evidence.strip_canvases("run", &run_frames(), field);
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&songs::songs());
    evidence.music(&tracks, &Game::cue_names(), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}

/// A jump over a stone from the run-up to the landing, every 3 steps.
fn run_frames() -> Vec<Canvas> {
    let layout = landscape();
    let mut game = playing();
    let x = game.run.runner.x + 60.0;
    game.run.course.obstacles.push(Obstacle {
        kind: Kind::Block,
        x,
        w: BLOCKS[0].0,
        h: BLOCKS[0].1,
    });
    let mut frames = Vec::new();
    for step in 0..72 {
        if step == 6 {
            key(&mut game, Key::Jump);
        }
        game.step(if step < 20 { HOLD } else { NOTHING });
        if step % 3 == 0 {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            frames.push(canvas);
        }
    }
    frames
}
