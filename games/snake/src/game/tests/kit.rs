//! The collection kit's checks on Snake (`plans/claude/collection-kit.md`,
//! section 3.2), and the `evidence` test `evidence.sh snake` runs.

use super::*;
use crate::{palette, songs, sounds, sprites};
use sandbox_ui::Canvas;
use sandbox_ui::Rgb;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues;
use sandbox_ui::music::kit::{self as music_kit, MUSIC_BUDGET};
use sandbox_ui::pixel::evidence::{Evidence, Frame};
use sandbox_ui::pixel::registry::{self, ART_MARGIN};
use sandbox_ui::pixel::{cvd, measure};
use sandbox_ui::widgets::{check_decision_text, check_game_over, check_mute, check_prompts};
use touch::phone::{CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, check_targets};

/// The words of Snake's decision lines: start, restart, go on, turn, and
/// the game over panel's score and best (the HUD's `SCORE` and `BEST`
/// are `hud_label`s, which the check passes at scale 1).
const DECISIONS: [&str; 7] = ["START", "AGAIN", "ON", "TURN", "END", "SCORE", "BEST"];

/// The cell is the snake's hit box: the head fills it (the body pieces
/// and the fruits sit inside it, smaller).
fn hit_box(name: &str) -> Option<(i32, i32)> {
    let cell = landscape().cell;
    name.starts_with("head").then_some((cell, cell))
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

#[test]
fn the_snake_and_the_fruits_stand_out_on_the_garden() {
    // The snake's scales are mostly their light step (`c`): that is the
    // body the player sees, so it goes in the body's place.
    let body_first = |[shade, mid, body]: palette::Palette| [shade, body, mid];
    let body = palette::SCALES[2];
    let things = [
        ("snake", body_first(palette::SCALES)),
        ("snake light", palette::LIGHT),
        ("snake band", body_first(palette::BAND_SCALES)),
        ("apple", palette::APPLE),
        ("pear", palette::PEAR),
        ("plum", palette::PLUM),
    ];
    let mut misses = measure::check_stand_out(&things, &palette::GROUNDS, BLACK);
    // Under every colour blindness the snake keeps off the garden and
    // off each fruit.
    let mut pairs: Vec<_> = (palette::GROUNDS.iter())
        .flat_map(|&g| {
            [
                ("snake", body, "garden", g),
                ("apple", palette::APPLE[1], "garden", g),
                ("pear", palette::PEAR[1], "garden", g),
                ("plum", palette::PLUM[1], "garden", g),
            ]
        })
        .collect();
    for (name, fruit) in [
        ("apple", palette::APPLE[1]),
        ("pear", palette::PEAR[1]),
        ("plum", palette::PLUM[1]),
    ] {
        pairs.push(("snake", body, name, fruit));
    }
    misses.extend(cvd::check_pairs(&pairs));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Value over hue: in greyscale the snake's body and its markings stay
/// 1.5:1 off every garden tone and off the walls that kill it (the board
/// frame's white and blue), its lit band off the garden, and the fruits
/// off the garden. `cvd::check_pairs` would let a pair pass on hue
/// alone. (The lit band is a 2 px stripe along the body's top, never
/// the shape that meets a wall.)
#[test]
fn the_snake_reads_in_greyscale() {
    use sandbox_ui::pixel::palette::{BLUE, WHITE, contrast};
    let snake = [
        ("snake", palette::SCALES[2]),
        ("band", palette::BAND_SCALES[2]),
    ];
    let walls = [("wall", WHITE), ("wall lining", BLUE)];
    let grounds = palette::GROUNDS.map(|g| ("garden", g));
    let fruits = [
        ("apple", palette::APPLE[1]),
        ("pear", palette::PEAR[1]),
        ("plum", palette::PLUM[1]),
    ];
    let mut misses = Vec::new();
    let mut apart = |(a, x): (&str, Rgb), (b, y): (&str, Rgb)| {
        let ratio = contrast(cvd::grey(x), cvd::grey(y));
        if ratio < 1.5 {
            misses.push(format!("{a} {x:?} on {b} {y:?}: {ratio:.2}:1 in grey"));
        }
    };
    for &s in &snake {
        for &other in grounds.iter().chain(&walls) {
            apart(s, other);
        }
    }
    for &g in &grounds {
        apart(("lit band", palette::LIGHT[1]), g);
    }
    for &f in &fruits {
        for &g in &grounds {
            apart(f, g);
        }
    }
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
            measure::colours(&shot.canvas, shot.layout.board_rect()),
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
        let (_, motion, end) = layout.pause_box();
        misses.extend(check_targets(&[("end", end)], layout.size, TARGET_CSS));
        let motion = [("motion", motion)];
        misses.extend(check_targets(&motion, layout.size, TARGET_FLOOR_CSS));
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The crash, the biggest event, frame by frame (crashing again and
/// again, every 12 steps), in either motion setting.
fn crash_frames(motion: Motion) -> Vec<Canvas> {
    let layout = landscape();
    let mut game = playing();
    game.motion = motion;
    let mut frames = Vec::new();
    for step in 0..120 {
        if step % 12 == 0 {
            game.snake = snake_core::Snake::new(&mut fastrand::Rng::with_seed(step));
            game.snake.body = [(19, 5), (18, 5), (17, 5)].into();
            game.snake.food = None;
            game.crash = None;
            game.stop = Default::default();
            game.phase = Phase::Playing;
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
    let board = landscape().board_rect();
    for motion in [Motion::default(), Motion::REDUCED] {
        let lums: Vec<f32> = (crash_frames(motion).iter())
            .map(|c| measure::mean_luminance(c, board))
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
        "turn", "eat", "crash", "best", "start", "pause", "resume", "over",
    ];
    let mut misses = sfx::measure::check_played(&sounds, &played);
    misses.extend(sfx::measure::check_effects(&sounds, &[]));
    let tracks = cues::tracks(&songs::songs());
    let names = Game::cue_names();
    misses.extend(music_kit::check_sheet(&tracks, &names));
    misses.extend(music_kit::check_loops(&tracks));
    misses.extend(music_kit::check_memory(&tracks, MUSIC_BUDGET));
    assert!(misses.is_empty(), "{misses:#?}");
}

/// Snake's evidence: every screen in both layouts for keys and touch,
/// the art sheet, the crash's flash strip, the effects and the music.
/// Writes only when `RUSTGAME_SHOTS` names a folder (`evidence.sh snake`).
#[test]
fn evidence() {
    let Some(mut evidence) = Evidence::from_env("snake") else {
        return;
    };
    evidence.decision_words(&DECISIONS);
    for (input, word) in [(InputKind::Keys, "keys"), (InputKind::Touch, "touch")] {
        evidence.input(input);
        for shot in screenshot_set(input) {
            let buttons: Vec<Rect> = shot.layout.buttons.iter().map(|b| b.rect).collect();
            let frame = Frame {
                field: shot.layout.board_rect(),
                buttons: &buttons,
            };
            evidence.screen(&format!("{word}-{}", shot.name), &shot.canvas, &frame);
        }
    }
    evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
    evidence.strip_canvases(
        "crash",
        &crash_frames(Motion::default()),
        landscape().board_rect(),
    );
    evidence.effects(&sounds::sounds(), &[]);
    let tracks = cues::tracks(&songs::songs());
    evidence.music(&tracks, &Game::cue_names(), MUSIC_BUDGET);
    evidence.finish();
}
