use touch::phone::CAP_FLOOR_CSS;

use super::*;
use crate::canvas::BLACK;
use crate::pixel::palette::{DIM, GREY, SPACE, WHITE};
use crate::pixel::text::outlined;
use crate::widgets::{centered, label};

fn screen(size: (i32, i32)) -> Canvas {
    let mut canvas = Canvas::new(size.0, size.1);
    canvas.fill_rect(Rect::new(0, 0, size.0, size.1), SPACE);
    canvas.record_text(true);
    canvas
}

fn line(text: &str, scale: i32, rect: Rect) -> Said {
    Said {
        text: text.to_owned(),
        scale,
        color: WHITE,
        rect,
        shadow: None,
        outline: None,
        label: false,
    }
}

#[test]
fn holds_word_matches_whole_words_only() {
    assert!(holds_word("TAP TO START", "START"));
    assert!(!holds_word("RESTART", "START"));
    assert!(holds_word("SPACE: FIRE", "SPACE"));
    assert!(!holds_word("SPACESHIP", "SPACE"));
    assert!(holds_word("TAP TO PLAY AGAIN", "PLAY AGAIN"));
    assert!(holds_word("BEST", "BEST") && !holds_word("BESTS", "BEST"));
}

#[test]
fn check_text_passes_a_clean_screen() {
    let mut canvas = screen((256, 504));
    centered(&mut canvas, "TAP TO START", (128, 200), WHITE, 2);
    label(&mut canvas, "BEST 1200", (8, 8), GREY, 1);
    // The same line drawn twice (a redraw) is one line.
    label(&mut canvas, "BEST 1200", (8, 8), GREY, 1);
    let said = canvas.said().to_vec();
    assert_eq!(said.len(), 3);
    assert!(check_text(&said, &canvas, CAP_FLOOR_CSS).is_empty());
}

#[test]
fn check_text_flags_overlap_scale_three_off_canvas_and_low_contrast() {
    let mut canvas = screen((256, 504));
    centered(&mut canvas, "SCORE", (128, 100), WHITE, 2);
    centered(&mut canvas, "BEST", (130, 104), WHITE, 2);
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("overlaps \"BEST\""),
        "{misses:#?}"
    );

    let mut canvas = screen((256, 504));
    centered(&mut canvas, "BIG", (128, 100), WHITE, 3);
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("scale 3"),
        "{misses:#?}"
    );

    let mut canvas = screen((256, 504));
    canvas.say(line("EDGE", 1, Rect::new(240, 10, 23, 7)));
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("leaves"),
        "{misses:#?}"
    );

    // DIM on GREY is about 1.0:1; GREY on SPACE passes.
    let mut canvas = screen((256, 504));
    canvas.fill_rect(Rect::new(0, 0, 100, 20), GREY);
    label(&mut canvas, "HINT", (4, 4), DIM, 1);
    label(&mut canvas, "OK", (4, 40), GREY, 1);
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.len() == 1 && misses[0].starts_with("\"HINT\"") && misses[0].contains("contrast"),
        "{misses:#?}"
    );
}

#[test]
fn check_text_measures_the_worst_pixel_behind_a_line() {
    // White text half over a white-ish bar: the bar is the background.
    let mut canvas = screen((256, 504));
    canvas.fill_rect(Rect::new(0, 0, 256, 4), (240, 240, 240));
    label(&mut canvas, "SCORE", (4, 0), WHITE, 1);
    let said = canvas.said()[0].clone();
    let ratio = text_contrast(&canvas, &said).unwrap();
    assert!(ratio < 1.2, "{ratio}");
    // An outline is the background wherever the line sits.
    let mut canvas = screen((256, 504));
    canvas.fill_rect(Rect::new(0, 0, 256, 40), WHITE);
    let area = Rect::new(0, 0, 256, 504);
    outlined(&mut canvas, "SCORE", (60, 20), WHITE, BLACK, 1, area);
    let said = canvas.said()[0].clone();
    assert_eq!(said.outline, Some(BLACK));
    assert!(text_contrast(&canvas, &said).unwrap() > 20.0);
    // A shadow does not count as background.
    let mut canvas = screen((256, 504));
    crate::widgets::title(&mut canvas, "GO", (60, 60), WHITE, 2);
    let said = canvas.said()[0].clone();
    assert!(said.shadow.is_some());
    assert!(text_contrast(&canvas, &said).unwrap() > 15.0);
    assert_eq!(
        text_contrast(&canvas, &line("  ", 1, Rect::new(0, 0, 11, 7))),
        None
    );
}

#[test]
fn check_text_holds_the_phone_floor_and_the_font() {
    // Scale 1 on a 376 px wide portrait canvas: shown at a whole 3
    // device px on the 3x phone, so 7.0 CSS px capitals.
    let mut canvas = screen((376, 640));
    label(&mut canvas, "LIVES 3", (8, 8), WHITE, 1);
    label(&mut canvas, "SCORE 10", (8, 30), WHITE, 2);
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("capitals 7.0 CSS px"),
        "{misses:#?}"
    );
    let mut canvas = screen((256, 504));
    canvas.say(line("go", 1, Rect::new(10, 10, 11, 7)));
    let misses = check_text(canvas.said(), &canvas, CAP_FLOOR_CSS);
    assert!(
        misses.iter().any(|m| m.contains("font lacks")),
        "{misses:#?}"
    );
}

#[test]
fn check_decision_text_wants_scale_two() {
    let said = [
        line("TAP TO START", 1, Rect::new(0, 0, 71, 7)),
        line("RESTART LEVEL 3", 1, Rect::new(0, 10, 89, 7)),
        line("SCORE 100", 2, Rect::new(0, 20, 106, 14)),
        line("HELP", 1, Rect::new(0, 40, 23, 7)),
    ];
    let misses = check_decision_text(&said, &["START", "SCORE"]);
    assert_eq!(misses.len(), 1, "{misses:#?}");
    assert!(misses[0].starts_with("\"TAP TO START\""));
    assert!(check_decision_text(&said, &["HELLO"]).is_empty());
    // A HUD label names a value; it is no decision line.
    let hud = Said {
        label: true,
        ..line("SCORE", 1, Rect::new(0, 60, 29, 7))
    };
    assert!(check_decision_text(&[hud], &["SCORE"]).is_empty());
}

#[test]
fn hud_label_marks_its_line_and_nothing_else() {
    let mut canvas = screen((256, 504));
    label(&mut canvas, "TAP TO START", (8, 8), WHITE, 2);
    crate::widgets::hud_label(&mut canvas, "SCORE", (8, 40), WHITE, 1);
    let marks: Vec<bool> = canvas.said().iter().map(|s| s.label).collect();
    assert_eq!(marks, [false, true]);
    // With the record off it draws the same and records nothing.
    let mut quiet = Canvas::new(256, 504);
    quiet.fill_rect(Rect::new(0, 0, 256, 504), SPACE);
    label(&mut quiet, "TAP TO START", (8, 8), WHITE, 2);
    crate::widgets::hud_label(&mut quiet, "SCORE", (8, 40), WHITE, 1);
    assert_eq!(quiet, canvas);
    assert!(quiet.said().is_empty());
}

#[test]
fn check_prompts_wants_touch_words_on_touch() {
    let said = |text: &str| [line(text, 2, Rect::new(0, 0, 10, 14))];
    let touch = InputKind::Touch;
    assert!(check_prompts(&said("TAP TO START"), touch).is_empty());
    let misses = check_prompts(&said("PRESS ENTER"), touch);
    assert!(
        misses.len() == 1 && misses[0].contains("\"PRESS\""),
        "{misses:?}"
    );
    for text in [
        "TAP OR PRESS SPACE",
        "SPACE: FIRE",
        "CLICK TO GO ON",
        "ARROWS: MOVE",
    ] {
        assert_eq!(check_prompts(&said(text), touch).len(), 1, "{text}");
    }
    // A keyboard needs a key named; a mouse may read either.
    let keys = InputKind::Keys;
    assert_eq!(check_prompts(&said("TAP TO START"), keys).len(), 1);
    assert!(check_prompts(&said("TAP OR PRESS SPACE"), keys).is_empty());
    assert!(check_prompts(&said("PRESS SPACE"), keys).is_empty());
    assert!(check_prompts(&said("TAP TO START"), InputKind::Mouse).is_empty());
}

#[test]
fn check_game_over_finds_score_best_and_restart() {
    let at = |text: &str| line(text, 2, Rect::new(0, 0, 10, 14));
    let full = [
        at("GAME OVER"),
        at("SCORE 1200"),
        at("BEST 5000"),
        at("TAP TO PLAY AGAIN"),
    ];
    assert!(check_game_over(&full).is_empty());
    let misses = check_game_over(&[at("GAME OVER"), at("NEW BEST")]);
    assert_eq!(misses.len(), 3, "{misses:#?}");
    assert!(misses[0].contains("score") && misses[1].contains("best"));
    assert!(misses[2].contains("restart"));
    assert!(check_game_over(&[at("SCORE 3"), at("BEST 3"), at("RETRY")]).is_empty());
}

#[test]
fn check_mute_wants_a_sound_button_a_thumb_can_hit() {
    let size = (256, 504);
    let pause = ("pause", Rect::new(200, 4, 48, 40));
    let sound = (SOUND, Rect::new(150, 4, 40, 40));
    assert!(check_mute(&[pause, sound], size).is_empty());
    let misses = check_mute(&[pause], size);
    assert!(misses.len() == 1 && misses[0].contains("no \"sound\""));
    // 12 px on a 1.52 CSS px canvas: 18 CSS px, under 24.
    let tiny = (SOUND, Rect::new(150, 4, 12, 12));
    let misses = check_mute(&[pause, tiny], size);
    assert!(
        misses.len() == 1 && misses[0].contains("18.3 CSS px"),
        "{misses:?}"
    );
}
