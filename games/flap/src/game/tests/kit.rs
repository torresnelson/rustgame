//! The collection kit's checks on Flap (`plans/claude/collection-kit.md`,
//! section 3.2), and the `evidence` test `evidence.sh flap` runs.

use super::*;
use crate::{palette, songs, sounds, sprites};
use flap_core::FLYER_RADIUS;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::{self as music_kit, MUSIC_BUDGET};
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::registry::{self, ART_MARGIN};
use sandbox_ui::pixel::{cvd, measure};
use sandbox_ui::widgets::{check_decision_text, check_game_over, check_mute, check_prompts};
use sandbox_ui::{Canvas, InputKind};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of Flap's decision lines: start, restart, go on, flap, and
/// the game over panel's score and best (the HUD's `SCORE` and `BEST`
/// are `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 6] = ["START", "AGAIN", "ON", "FLAP", "SCORE", "BEST"];

/// The core's hit boxes the art sits on: the bat's circle, a column's
/// width (its tile is two courses tall).
fn hit_box(name: &str) -> Option<(i32, i32)> {
    let bat = 2 * FLYER_RADIUS as i32;
    match name {
        "bat" => Some((bat, bat)),
        "column" => Some((COLUMN_WIDTH as i32, 16)),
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
        ("moon", &palette::MOON),
        ("far hills", &palette::FAR_HILLS),
        ("near hills", &palette::NEAR_HILLS),
        ("plate", &palette::PLATE),
        ("flash", &palette::FLASH),
        ("knock", &palette::KNOCK.hot),
        ("knock", &palette::KNOCK.cool),
        ("knock", &palette::KNOCK.flash),
        ("knock", &palette::KNOCK.smoke),
        ("knock", &palette::KNOCK.debris_cool),
        ("logo", &palette::LOGO.rows),
    ] {
        colors.extend(set.iter().map(|&c| (name, c)));
    }
    misses.extend(registry::check_colors(&colors));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_bat_and_the_stone_stand_out_on_the_dusk() {
    let threats = [
        ("bat", palette::BAT),
        ("stone", palette::STONE),
        ("capital", palette::SLAB),
    ];
    let mut misses = measure::check_stand_out(&threats, &palette::GROUNDS, BLACK);
    // Under every colour blindness the bat and the stone keep off the sky.
    let pairs: Vec<_> = (palette::GROUNDS.iter())
        .flat_map(|&g| {
            [
                ("bat", palette::BAT[1], "sky", g),
                ("stone", palette::STONE[1], "sky", g),
            ]
        })
        .collect();
    misses.extend(cvd::check_pairs(&pairs));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn every_screen_is_hard_edged_master_and_in_budget() {
    let mut misses = Vec::new();
    let mut fields = Vec::new();
    for shot in screenshot_set(InputKind::Keys) {
        misses.extend(measure::check_hard(&shot.canvas));
        let off = measure::off_master(
            &shot.canvas,
            Rect::new(0, 0, shot.layout.size.0, shot.layout.size.1),
        );
        if let Some((c, at)) = off.first() {
            misses.push(format!(
                "{}: {c:?} at {at:?} is not a master colour",
                shot.name
            ));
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
        let pause: Vec<_> = buttons.iter().copied().filter(|b| b.0 == "pause").collect();
        misses.extend(check_targets(&pause, layout.size, TARGET_CSS));
        let motion = [("motion", layout.pause_box().1)];
        misses.extend(check_targets(&motion, layout.size, TARGET_FLOOR_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The crash, the biggest event, frame by frame (crashing again and
/// again, every 12 steps), in either motion setting.
fn crash_frames(motion: Motion) -> Vec<Canvas> {
    let layout = landscape();
    let mut game = flying();
    game.motion = motion;
    let mut frames = Vec::new();
    for step in 0..120 {
        if step % 12 == 0 {
            game.run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
            game.run.state = State::Flying;
            game.run.flap();
        }
        game.step();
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
        let lums: Vec<f32> = (crash_frames(motion).iter())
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
        "flap", "point", "hit", "best", "start", "pause", "resume", "over",
    ];
    let mut misses = sfx::measure::check_played(&sounds, &played);
    misses.extend(sfx::measure::check_effects(&sounds, &[]));
    let tracks = cues::tracks(&songs::songs());
    let names = Game::cue_names();
    misses.extend(music_kit::check_sheet(&tracks, &names));
    // The hit leads the music by 1 dB and the flap by 0, in full and on a
    // phone's speaker.
    let leads = [("hit", 1.0), ("flap", 0.0)];
    misses.extend(music_kit::check_mix(&tracks, &sounds, &leads, &leads));
    misses.extend(music_kit::check_loops(&tracks));
    misses.extend(music_kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The player reads apart from every hazard and ground in plain grey
/// (`cvd::check_grey_pairs`, 1.5:1): `check_pairs` can pass a pair on
/// hue alone, which a greyscale screen, a dim phone or a player who
/// reads by value does not see.
#[test]
fn the_bat_reads_apart_from_every_hazard_in_grey() {
    let misses = cvd::check_grey_pairs(&palette::grey_pairs());
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Flap's evidence: every screen in both layouts for keys and touch,
/// the art sheet, the crash's flash strip, the effects and the music.
/// Writes only when `RUSTGAME_SHOTS` names a folder (`evidence.sh flap`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("flap") else {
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
        "crash",
        &crash_frames(Motion::default()),
        landscape().field_rect(),
    );
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&songs::songs());
    evidence.music(&tracks, &Game::cue_names(), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
