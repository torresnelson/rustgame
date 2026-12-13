//! The collection kit's checks on Hopper (`plans/claude/collection-kit.md`,
//! section 3.2), and the `evidence` test `evidence.sh hopper` runs.

use super::*;
use crate::{songs, sounds, sprites};
use sandbox_ui::BLACK;
use sandbox_ui::juice::{Motion, check_still};
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::{self as music_kit, MUSIC_BUDGET};
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::registry::{self, ART_MARGIN};
use sandbox_ui::pixel::{cvd, measure};
use sandbox_ui::widgets::{check_decision_text, check_game_over, check_mute, check_prompts};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of Hopper's decision lines: start, restart, go on, end,
/// and the game over panel's score and best (the HUD's `SCORE` and
/// `BEST` are `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 6] = ["START", "AGAIN", "ON", "END", "SCORE", "BEST"];

#[test]
fn the_art_keeps_its_budgets_sizes_and_colours() {
    let art = sprites::art();
    let mut misses = registry::check_layers(&art);
    misses.extend(registry::check_budgets(&art));
    misses.extend(registry::check_frames(&art));
    misses.extend(registry::check_master(&art));
    misses.extend(registry::check_draws_inside(&art));
    misses.extend(registry::check_sizes(&art, sprites::hit_box, ART_MARGIN));
    let mut colors = vec![("logo outline", palette::LOGO.outline)];
    for (name, set) in [
        ("flash", &palette::FLASH[..]),
        ("grounds", &palette::GROUNDS),
        ("logo", &palette::LOGO.rows),
    ] {
        colors.extend(set.iter().map(|&c| (name, c)));
    }
    for set in palette::ALL {
        colors.extend(set.iter().map(|&c| ("sub-palette", c)));
    }
    misses.extend(registry::check_colors(&colors));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Carts and engines stand 3:1 off every tone of the rail bed they run
/// on by body or black keyline, and the frog off every tone of the yard; under every colour blindness
/// the frog keeps off what knocks it over and what it rides.
#[test]
fn the_frog_and_the_hazards_stand_out_on_the_yard() {
    let frog = [("frog", palette::SHELL)];
    let mut misses = measure::check_stand_out(&frog, &palette::GROUNDS, BLACK);
    let hazards = [("cart", palette::CART), ("engine", palette::ENGINE)];
    misses.extend(measure::check_stand_out(
        &hazards,
        &palette::RAIL_GROUNDS,
        BLACK,
    ));
    let frog = palette::SHELL[1];
    let pairs = [
        ("frog", frog, "cart", palette::CART[1]),
        ("frog", frog, "engine", palette::ENGINE[1]),
        ("frog", frog, "barge", palette::HULL[1]),
        ("frog", frog, "crate", palette::CRATE[1]),
        ("frog", frog, "water", palette::WATER[1]),
        ("frog", frog, "glint", palette::WATER[2]),
    ];
    misses.extend(cvd::check_pairs(&pairs));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The player reads apart from every hazard and ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1, over `palette::grey_pairs`):
/// `check_pairs` can pass a pair on hue alone, which a greyscale screen,
/// a dim phone or a player who reads by value does not see.
#[test]
fn the_frog_reads_in_greyscale() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_screen_is_one_grid_hard_edged_master_and_in_budget() {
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
        let field = measure::colours(&shot.canvas, shot.layout.field_rect());
        fields.push((shot.name.clone(), field));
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
        let pad: Vec<_> = (buttons.iter().copied())
            .filter(|b| hop_dir(b.0).is_some())
            .collect();
        misses.extend(check_targets(&pad, layout.size, TARGET_CSS));
        let pause: Vec<_> = buttons.iter().copied().filter(|b| b.0 == "pause").collect();
        misses.extend(check_targets(&pause, layout.size, TARGET_FLOOR_CSS));
        let (_, motion, end) = layout.pause_box();
        let boxed = [("motion", motion), ("end", end)];
        misses.extend(check_targets(&boxed, layout.size, TARGET_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The HUD, the gauge and the buttons hold still while a hit shakes the
/// yard.
#[test]
fn a_shake_moves_the_yard_and_never_the_hud() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        run(&mut game, 30);
        game.shake.kick(HIT_SHAKE);
        game.steps = (0..20)
            .map(|k| game.steps + k)
            .find(|&s| game.shake.offset(s, Motion::default()) != (0, 0))
            .expect("a shaken step");
        let mut shaken = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut shaken, &layout);
        // The same step unshaken: lamps and steam keep time by the step.
        game.shake = Default::default();
        let mut still = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut still, &layout);
        let misses = check_still(&still, &shaken, layout.field_rect(), &[]);
        assert!(misses.is_empty(), "{misses:#?}");
    }
}

/// Carts hitting the frog again and again (every 20 steps), the biggest
/// event, frame by frame, in either motion setting.
fn hit_frames(motion: Motion) -> Vec<Canvas> {
    let layout = landscape();
    let mut game = playing();
    game.motion = motion;
    game.field.lives = 100;
    let mut frames = Vec::new();
    for step in 0..120 {
        if step % 20 == 0 {
            game.field.state = State::Alive;
            game.field.hopper = Hopper::start();
            let lane = game.field.lanes.iter_mut().find(|l| l.row == 11).unwrap();
            lane.speed = 0.0;
            lane.offsets = vec![0.0];
            lane.shift = START_X - 10.0 + lane.len;
            game.field.hop(Dir::Up);
        }
        game.step();
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        frames.push(canvas);
    }
    frames
}

#[test]
fn hits_flash_at_most_three_times_a_second() {
    let field = landscape().field_rect();
    for motion in [Motion::default(), Motion::REDUCED] {
        let lums: Vec<f32> = (hit_frames(motion).iter())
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
        "hop", "splash", "clang", "nest", "hurry", "start", "chime", "pause", "resume", "over",
    ];
    let mut misses = sfx::measure::check_played(&sounds, &played);
    misses.extend(sfx::measure::check_effects(&sounds, &[]));
    let tracks = cues::tracks(&songs::songs());
    let names = cue_names(&songs::songs());
    misses.extend(music_kit::check_sheet(&tracks, &names));
    misses.extend(music_kit::check_loops(&tracks));
    misses.extend(music_kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Hopper's evidence: every screen in both layouts for keys and touch,
/// the art sheet, the hit's flash strip, the effects, the music and the
/// grey pairs. Writes only when `RUSTGAME_SHOTS` names a folder
/// (`evidence.sh hopper`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("hopper") else {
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
    evidence.strip_canvases(
        "hit",
        &hit_frames(Motion::default()),
        landscape().field_rect(),
    );
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&songs::songs());
    evidence.music(&tracks, &cue_names(&songs::songs()), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
