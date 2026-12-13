//! The collection kit's checks on Bricks (`plans/claude/collection-kit.md`,
//! section 3.2), and the `evidence` test `evidence.sh bricks` runs.

use super::*;
use crate::{palette, songs, sounds, sprites};
use sandbox_ui::juice::{Motion, check_still};
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::{self as music_kit, MUSIC_BUDGET};
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::registry::{self, ART_MARGIN};
use sandbox_ui::pixel::{cvd, measure};
use sandbox_ui::widgets::{check_decision_text, check_game_over, check_mute, check_prompts};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of Bricks' decision lines: start, restart, go on, launch,
/// end, and the game over panel's score and best (the HUD's are
/// `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 8] = [
    "START", "AGAIN", "ON", "LAUNCH", "END", "SCORE", "BEST", "SPACE",
];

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
    colors.extend(palette::LOGO.rows.iter().map(|&c| ("logo", c)));
    colors.extend(palette::GROUNDS.iter().map(|&c| ("grounds", c)));
    colors.push(("points", palette::POINTS));
    for set in palette::all() {
        colors.extend(set.iter().map(|&c| ("sub-palette", c)));
    }
    misses.extend(registry::check_colors(&colors));
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_ball_and_the_sled_stand_out_on_the_wall() {
    let things = [("ball", palette::BALL), ("sled", palette::HULL)];
    let mut misses = measure::check_stand_out(&things, &palette::GROUNDS, BLACK);
    // Under every colour blindness the ball keeps off the sled and
    // every enamel.
    let ball = palette::BALL[2];
    let mut pairs = vec![("ball", ball, "sled", palette::HULL[1])];
    pairs.extend(palette::ROWS.iter().map(|r| ("ball", ball, "tile", r[1])));
    misses.extend(cvd::check_pairs(&pairs));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The sled and the ball read apart from the wall, the tiles and each
/// other in plain grey (`cvd::check_grey_pairs`, 1.5:1, over
/// `palette::grey_pairs`).
#[test]
fn the_ball_and_the_sled_read_in_greyscale() {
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
        let play: Vec<_> = buttons.iter().copied().filter(|b| b.0 != SOUND).collect();
        misses.extend(check_targets(&play, layout.size, TARGET_CSS));
        misses.extend(check_targets(
            &layout
                .drag_strip
                .map(|r| ("drag", r))
                .into_iter()
                .collect::<Vec<_>>(),
            layout.size,
            TARGET_CSS,
        ));
        let (_, motion, end) = layout.pause_box();
        misses.extend(check_targets(&[("end", end)], layout.size, TARGET_CSS));
        let motion = [("motion", motion)];
        misses.extend(check_targets(&motion, layout.size, TARGET_FLOOR_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The HUD, the frame and the side panel hold still while a lost ball
/// shakes the field.
#[test]
fn the_hud_holds_still_under_a_shake() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut game = playing();
        game.shake.kick(LOST_SHAKE);
        game.steps = (1..60)
            .find(|&s| game.shake.offset(s, Motion::default()) != (0, 0))
            .unwrap();
        let shaken = draw(&game);
        game.shake = Default::default();
        let misses = check_still(&draw(&game), &shaken, layout.field_rect(), &[]);
        assert!(misses.is_empty(), "{misses:#?}");
    }
}

/// Lost balls, the biggest event, frame by frame (one every 12 steps),
/// then a wall cleared again and again: the flashes stay gated.
fn loss_frames(motion: Motion) -> Vec<Canvas> {
    let layout = landscape();
    let mut game = playing();
    game.motion = motion;
    let mut frames = Vec::new();
    for step in 0..120 {
        if step % 12 == 0 {
            if step % 24 == 0 {
                let mut next = one_tile_left();
                next.steps = game.steps;
                next.flash = game.flash;
                next.motion = motion;
                game = next;
            } else {
                game.field.lives = START_LIVES;
                game.field.paddle_x = 0.0;
                game.field.stuck = false;
                game.field.ball = Ball {
                    x: 300.0,
                    y: FIELD_H - 4.0,
                    vx: 0.0,
                    vy: 6.0,
                };
                game.stop = Default::default();
            }
        }
        game.step(Held::default());
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        frames.push(canvas);
    }
    frames
}

#[test]
fn flashes_stay_under_three_a_second() {
    let field = landscape().field_rect();
    for motion in [Motion::default(), Motion::REDUCED] {
        let lums: Vec<f32> = (loss_frames(motion).iter())
            .map(|c| measure::mean_luminance(c, field))
            .collect();
        let worst = measure::worst_second(&measure::flashes(&lums));
        assert!(
            worst <= measure::FLASH_LIMIT,
            "{motion:?}: {worst} a second"
        );
    }
}

const PLAYED: [&str; 13] = [
    "wall", "paddle", "brick", "break", "iron", "launch", "lose", "clear", "best", "start",
    "pause", "resume", "over",
];

#[test]
fn every_effect_is_played_and_in_range_and_the_music_holds() {
    let sounds = sounds::sounds();
    let mut misses = sfx::measure::check_played(&sounds, &PLAYED);
    misses.extend(sfx::measure::check_effects(&sounds, &[]));
    let tracks = cues::tracks(&songs::songs());
    let names = Game::cue_names();
    misses.extend(music_kit::check_sheet(&tracks, &names));
    misses.extend(music_kit::check_loops(&tracks));
    misses.extend(music_kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Bricks' evidence: every screen in both layouts for keys and touch,
/// the art sheet, the loss and clear flash strip, the effects, the
/// music and the grey pairs. Writes only when `RUSTGAME_SHOTS` names a
/// folder (`evidence.sh bricks`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("bricks") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        evidence.input(input);
        for shot in screenshot_set(input) {
            let mut buttons: Vec<Rect> = shot.layout.buttons.iter().map(|b| b.rect).collect();
            buttons.extend(shot.layout.drag_strip);
            let frame = Frame {
                field: shot.layout.field_rect(),
                buttons: &buttons,
            };
            evidence.screen(&format!("{word}-{}", shot.name), &shot.canvas, &frame);
        }
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    evidence.strip_canvases(
        "loss",
        &loss_frames(Motion::default()),
        landscape().field_rect(),
    );
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&songs::songs());
    evidence.music(&tracks, &Game::cue_names(), MUSIC_BUDGET);
    evidence.grey_pairs(&palette::grey_pairs());
    evidence.finish();
}
