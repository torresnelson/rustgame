use touch::phone::CAP_FLOOR_CSS;

use super::*;
use crate::canvas::Said;
use crate::pixel::palette::{BLUE, COPPER, CREAM, MAROON, NAVY, SAND, SKY, SPACE};
use crate::pixel::sprite::SpriteLayer;
use crate::widgets::{check_decision_text, check_game_over, check_prompts, check_text};

/// Skyfire's canvases, a wide portrait one (the audit's gap 2) and a
/// big landscape one.
const SIZES: [(i32, i32); 4] = [(256, 504), (504, 256), (376, 640), (800, 450)];

fn recording(size: (i32, i32)) -> Canvas {
    let mut canvas = Canvas::new(size.0, size.1);
    canvas.fill_rect(Rect::new(0, 0, size.0, size.1), SPACE);
    canvas.record_text(true);
    canvas
}

fn texts(said: &[Said]) -> Vec<&str> {
    said.iter().map(|s| s.text.as_str()).collect()
}

fn inside(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

#[test]
fn fit_scale_is_two_where_it_fits() {
    // Skyfire's `mid_scale` is `fit_scale(text, 200)`.
    assert_eq!(fit_scale("CHAMPION", 200), 2);
    assert_eq!(fit_scale("599S", 200), 2);
    let wide = "THE BEACON PAYS DOUBLE";
    assert_eq!(pixelfont::text_size(wide, 2).0, 262);
    assert_eq!(fit_scale(wide, 200), 1);
    assert_eq!(fit_scale(wide, 262), 2);
    assert_eq!(fit_scale(wide, 261), 1);
}

#[test]
fn a_blink_shows_two_thirds_and_changes_under_three_times_a_second() {
    let on = (0..BLINK_STEPS).filter(|&s| blink_on(s)).count() as u64;
    assert_eq!(on * 3, BLINK_STEPS * 2);
    for start in 0..BLINK_STEPS {
        let changes = (start..start + 60)
            .filter(|&s| blink_on(s) != blink_on(s + 1))
            .count();
        assert!(changes <= 3, "{changes} changes in a second from {start}");
    }
}

#[test]
fn stat_box_at_scale_one_is_draw_box_with_its_value() {
    let rect = Rect::new(10, 10, 80, 30);
    let mut kit = Canvas::new(256, 504);
    let value = stat_box(&mut kit, rect, "SCORE", "1200");
    let mut plain = Canvas::new(256, 504);
    draw_box(&mut plain, rect, Some("SCORE"));
    centered(
        &mut plain,
        "1200",
        (value.x + value.w / 2, value.y + 7),
        WHITE,
        2,
    );
    assert_eq!(kit, plain);
    assert!(inside(Rect::new(13, 13, 74, 24), value), "{value:?}");
}

#[test]
fn a_life_box_rows_its_icons_in_the_value_spot_and_counts_when_full() {
    // Rocks, Swarm and Arena each drew their own icon row.
    const ICON: [&str; 3] = [".b.", "bcb", "a.a"];
    let layers = [SpriteLayer::new(&ICON, [NAVY, BLUE, SKY], (0, 0))];
    let icon = Layers::new(&layers);
    for size in SIZES {
        let (w, h) = stat_box_size("LIVES", "3", size);
        let rect = Rect::new(8, 8, w.max(60), h);
        let inner = Rect::new(rect.x + 3, rect.y + 3, rect.w - 6, rect.h - 6);
        let mut canvas = recording(size);
        let value = stat_box(&mut canvas, rect, "LIVES", "3");
        let mut row = recording(size);
        let three = life_box(&mut row, rect, "LIVES", 3, icon);
        assert!(inside(inner, three), "{size:?}: {three:?} in {inner:?}");
        assert_eq!(three.w, 3 * 3 + 2 * LIFE_GAP);
        assert_eq!(texts(row.said()), ["LIVES"]);
        assert!(row.said()[0].label);
        // Centred where the value goes, to a pixel.
        let (vx, vy) = (value.x + value.w / 2, value.y + value.h / 2);
        let (rx, ry) = (three.x + three.w / 2, three.y + three.h / 2);
        assert!((vx - rx).abs() <= 1 && (vy - ry).abs() <= 1, "{size:?}");
        // Too many to fit: one icon and the count at the critical scale.
        let mut full = recording(size);
        let many = life_box(&mut full, rect, "LIVES", 40, icon);
        assert!(inside(inner, many), "{size:?}: {many:?}");
        let said = full.said();
        assert_eq!(texts(said), ["LIVES", "X40"]);
        assert_eq!(said[1].scale, CRITICAL_SCALE);
        let misses = check_text(said, &full, CAP_FLOOR_CSS);
        assert!(misses.is_empty(), "{size:?}: {misses:#?}");
        // None: the box and its label alone.
        let mut none = recording(size);
        assert_eq!(life_box(&mut none, rect, "LIVES", 0, icon).w, 0);
        let mut empty = recording(size);
        stat_box(&mut empty, rect, "LIVES", "");
        assert_eq!(none.pixels(), empty.pixels());
    }
}

#[test]
fn stat_box_labels_are_labels_not_decision_text() {
    // Rocks's gap: SCORE and BEST are decision words on the game over
    // panel, and a landscape HUD draws them at scale 1 in stat boxes.
    let size = (504, 256);
    let mut canvas = recording(size);
    let (w, h) = stat_box_size("SCORE", "1200", size);
    stat_box(&mut canvas, Rect::new(8, 8, w, h), "SCORE", "1200");
    stat_box(&mut canvas, Rect::new(8, 60, w, h), "BEST", "9870");
    let said = canvas.said();
    assert_eq!(said[0].scale, 1, "the label at scale 1 in landscape");
    assert!(said[0].label && !said[1].label, "label marked, value not");
    let decision = check_decision_text(said, &["SCORE", "BEST"]);
    assert!(decision.is_empty(), "{decision:#?}");
    // The same word drawn as plain text at scale 1 still misses.
    label(&mut canvas, "BEST 9870", (200, 8), WHITE, 1);
    let decision = check_decision_text(canvas.said(), &["SCORE", "BEST"]);
    assert_eq!(decision.len(), 1, "{decision:#?}");
}

#[test]
fn stat_box_reads_on_a_phone_in_every_layout() {
    for size in SIZES {
        let mut canvas = recording(size);
        let (w, h) = stat_box_size("LIVES", "3", size);
        let rect = Rect::new(8, 8, w, h);
        let value = stat_box(&mut canvas, rect, "LIVES", "3");
        let said = canvas.said();
        assert_eq!(texts(said), ["LIVES", "3"]);
        assert_eq!(said[1].scale, CRITICAL_SCALE);
        // The value sits inside the blue inner line, under the label.
        let inner = Rect::new(rect.x + 3, rect.y + 3, rect.w - 6, rect.h - 6);
        assert!(inside(inner, value), "{size:?}: {value:?} in {inner:?}");
        assert!(value.y >= said[0].rect.y + said[0].rect.h, "{size:?}");
        let misses = check_text(said, &canvas, CAP_FLOOR_CSS);
        assert!(misses.is_empty(), "{size:?}: {misses:#?}");
    }
    // The wide portrait canvas lifts the label to scale 2.
    let mut canvas = recording((376, 640));
    stat_box(&mut canvas, Rect::new(8, 10, 100, 40), "LIVES", "3");
    assert_eq!(canvas.said()[0].scale, 2);
}

#[test]
fn panel_is_a_box_without_a_title() {
    let rect = Rect::new(4, 6, 60, 30);
    let mut kit = Canvas::new(80, 50);
    panel(&mut kit, rect);
    let mut plain = Canvas::new(80, 50);
    draw_box(&mut plain, rect, None);
    assert_eq!(kit, plain);
    let mut framed = Canvas::new(80, 50);
    framed.fill_rect(Rect::new(0, 0, 80, 50), SPACE);
    frame(&mut framed, rect);
    assert_eq!(framed.get(4, 6), Some(WHITE));
    assert_eq!(framed.get(6, 8), Some(BOX_BLUE));
    assert_eq!(framed.get(10, 15), Some(SPACE), "a frame leaves the inside");
}

#[test]
fn two_bands_meet_in_a_dithered_seam() {
    let mut canvas = Canvas::new(20, 20);
    let area = Rect::new(0, 0, 20, 20);
    two_bands(&mut canvas, Rect::new(2, 2, 16, 10), (NAVY, BLUE), area);
    assert_eq!(canvas.get(5, 3), Some(NAVY));
    assert_eq!(canvas.get(5, 10), Some(BLUE));
    let seam: Vec<_> = (2..18).map(|x| canvas.get(x, 7).unwrap()).collect();
    assert!(
        seam.chunks(2)
            .all(|p| p.contains(&NAVY) && p.contains(&BLUE))
    );
    assert_eq!(canvas.get(1, 7), Some(BLACK), "inside its rect");
    // Clipped to the area.
    let mut clipped = Canvas::new(20, 20);
    two_bands(
        &mut clipped,
        Rect::new(0, 0, 20, 20),
        (NAVY, BLUE),
        Rect::new(0, 0, 10, 20),
    );
    assert_eq!(clipped.get(15, 5), Some(BLACK));
}

#[test]
fn prompts_speak_the_input_in_use() {
    use InputKind::{Keys, Mouse, Touch};
    for line in [
        Prompt::start(Touch),
        Prompt::restart(Touch),
        Prompt::pause(Touch),
    ] {
        assert!(holds_tap(line), "{line}");
    }
    for line in [
        Prompt::start(Keys),
        Prompt::restart(Keys),
        Prompt::pause(Keys),
    ] {
        assert!(!holds_tap(line), "{line}");
        assert!(line.contains("SPACE") || line.contains("PRESS"), "{line}");
    }
    assert!(Prompt::start(Mouse).contains("CLICK"));
    for input in [Touch, Mouse, Keys] {
        for line in [
            Prompt::start(input),
            Prompt::restart(input),
            Prompt::pause(input),
        ] {
            assert!(pixelfont::text_size(line, 2).0 <= 240, "{line}");
            let mut canvas = recording((256, 504));
            centered(&mut canvas, line, (128, 100), WHITE, 2);
            let misses = check_prompts(canvas.said(), input);
            assert!(misses.is_empty(), "{input:?}: {misses:?}");
        }
    }
}

fn holds_tap(line: &str) -> bool {
    crate::widgets::holds_word(line, "TAP")
}

fn over(new_best: bool, step: u64) -> Over<'static> {
    Over {
        score: 12_340,
        best: if new_best { 12_340 } else { 50_000 },
        new_best,
        prompt: Prompt::restart(InputKind::Touch),
        step,
    }
}

#[test]
fn game_over_shows_score_best_and_the_way_back() {
    for size in SIZES {
        for new_best in [false, true] {
            let panel = over(new_best, 0);
            let (w, h) = panel.size();
            let rect = Rect::new((size.0 - w) / 2, (size.1 - h) / 2, w, h);
            let mut canvas = recording(size);
            game_over(&mut canvas, rect, &panel);
            let said = canvas.said();
            assert!(check_game_over(said).is_empty(), "{:?}", texts(said));
            let words = ["SCORE", "BEST", "AGAIN"];
            assert!(check_decision_text(said, &words).is_empty());
            let misses = check_text(said, &canvas, CAP_FLOOR_CSS);
            assert!(misses.is_empty(), "{size:?}: {misses:#?}");
            assert!(said.iter().all(|s| inside(rect, s.rect)));
            assert_eq!(said[0].text, GAME_OVER);
            assert_eq!(said[0].color, GOLD);
            assert_eq!(said.iter().any(|s| s.text == NEW_BEST), new_best);
        }
    }
}

#[test]
fn new_best_blinks_in_place() {
    let panel = |step| {
        let mut canvas = recording((256, 504));
        let over = over(true, step);
        let (w, h) = over.size();
        game_over(&mut canvas, Rect::new(8, 100, w, h), &over);
        canvas
    };
    let (on, off) = (panel(0), panel(BLINK_ON));
    let lines = |c: &Canvas| texts(c.said()).join("|");
    assert_eq!(
        lines(&on),
        "GAME OVER|SCORE 12340|BEST 12340|NEW BEST|TAP TO PLAY AGAIN"
    );
    assert_eq!(
        lines(&off),
        "GAME OVER|SCORE 12340|BEST 12340|TAP TO PLAY AGAIN"
    );
    // The other lines keep their places while it blinks.
    let prompt = |c: &Canvas| c.said().last().unwrap().rect;
    assert_eq!(prompt(&on), prompt(&off));
    assert!(check_game_over(off.said()).is_empty());
}

#[rustfmt::skip]
const SHIP: [&str; 6] = [
    "..cc..",
    ".cbbc.",
    "cbaabc",
    "cbaabc",
    ".b..b.",
    ".a..a.",
];

#[rustfmt::skip]
const COIN: [&str; 4] = [
    ".cc.",
    "cbbc",
    "cbbc",
    ".aa.",
];

const SHIP_LAYERS: [SpriteLayer<'static>; 1] = [SpriteLayer::new(&SHIP, [NAVY, BLUE, SKY], (0, 0))];
const COIN_LAYERS: [SpriteLayer<'static>; 1] =
    [SpriteLayer::new(&COIN, [COPPER, SAND, CREAM], (0, 0))];

const LOOK: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: MAROON,
    shadow: BLACK,
};

fn legend() -> [Legend<'static>; 4] {
    [
        Legend {
            art: Layers::new(&SHIP_LAYERS),
            text: "YOU",
        },
        Legend {
            art: Layers::new(&COIN_LAYERS),
            text: "COIN 50",
        },
        Legend {
            art: Layers::new(&COIN_LAYERS),
            text: "GEM 500",
        },
        Legend {
            art: Layers::new(&SHIP_LAYERS),
            text: "EXTRA SHIP",
        },
    ]
}

fn title<'a>(step: u64, legend: &'a [Legend<'static>]) -> Title<'a> {
    Title {
        logo: "STARHOP",
        look: LOOK,
        tagline: "HOP THE STARS",
        prompt: Prompt::start(InputKind::Touch),
        best: Some(9_870),
        legend,
        step,
    }
}

#[test]
fn a_title_screen_fits_and_reads_in_every_layout() {
    let legend = legend();
    for size in SIZES {
        let area = Rect::new(0, 0, size.0, size.1);
        let mut canvas = recording(size);
        title_screen(&mut canvas, area, &title(0, &legend));
        let said = canvas.said();
        let lines = texts(said);
        assert_eq!(lines[0], "HOP THE STARS", "{size:?}");
        assert!(lines.contains(&"TAP TO START") && lines.contains(&"BEST 9870"));
        assert!(lines.contains(&"YOU"), "{size:?}: {lines:?}");
        let misses = check_text(said, &canvas, CAP_FLOOR_CSS);
        assert!(misses.is_empty(), "{size:?}: {misses:#?}");
        let decision = check_decision_text(said, &["START", "BEST"]);
        assert!(decision.is_empty(), "{size:?}: {decision:#?}");
        assert!(check_prompts(said, InputKind::Touch).is_empty());
        // Top to bottom: tagline, legend, prompt, best, all in the area.
        let at = |text: &str| said.iter().find(|s| s.text == text).unwrap().rect;
        assert!(at("HOP THE STARS").y < at("YOU").y);
        assert!(at("YOU").y < at("TAP TO START").y);
        assert!(at("TAP TO START").y < at("BEST 9870").y);
        assert!(said.iter().all(|s| inside(area, s.rect)));
    }
    // An upright phone shows the whole legend.
    let mut canvas = recording((256, 504));
    title_screen(&mut canvas, Rect::new(0, 0, 256, 504), &title(0, &legend));
    let lines = texts(canvas.said());
    assert!(lines.contains(&"EXTRA SHIP"), "{lines:?}");
}

#[test]
fn a_title_screen_draws_its_logo_inside_and_blinks_its_prompt() {
    let legend = legend();
    for size in SIZES {
        let area = Rect::new(0, 0, size.0, size.1);
        let mut on = recording(size);
        title_screen(&mut on, area, &title(0, &legend));
        let mut off = recording(size);
        title_screen(&mut off, area, &title(BLINK_ON, &legend));
        assert!(texts(on.said()).contains(&"TAP TO START"));
        assert!(!texts(off.said()).contains(&"TAP TO START"));
        // The logo is drawn (its colours show) and the blink moves
        // nothing else.
        let lit = |canvas: &Canvas, color| {
            (0..size.1).any(|y| (0..size.0).any(|x| canvas.get(x, y) == Some(color)))
        };
        assert!(lit(&on, CREAM) && lit(&on, MAROON), "{size:?}");
        let others = |c: &Canvas| {
            c.said()
                .iter()
                .filter(|s| s.text != "TAP TO START")
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(others(&on), others(&off));
    }
}

#[test]
fn a_cramped_title_drops_legend_lines_from_the_end() {
    let legend = legend();
    let size = (320, 160);
    let area = Rect::new(0, 0, size.0, size.1);
    let mut canvas = recording(size);
    title_screen(&mut canvas, area, &title(0, &legend));
    let lines = texts(canvas.said());
    assert!(!lines.contains(&"EXTRA SHIP"), "{lines:?}");
    assert!(lines.contains(&"TAP TO START") && lines.contains(&"BEST 9870"));
    assert!(canvas.said().iter().all(|s| inside(area, s.rect)));
    // Nothing to show in the legend is fine too.
    let mut bare = recording(size);
    title_screen(&mut bare, area, &title(0, &[]));
    assert!(texts(bare.said()).contains(&"TAP TO START"));
}

#[test]
fn a_cramped_title_shrinks_its_logo_before_dropping_a_line() {
    // Flap's gap: in a small card a legend line went while the logo was
    // still at half its widest.
    let legend = legend();
    let two = &legend[..2];
    let mut kept_by_shrinking = false;
    for h in 80..320 {
        let area = Rect::new(0, 0, 300, h);
        let plan = plan_title(&title(0, two), area);
        let width = area.w - 2 * MARGIN;
        let widest = (1..=LOGO_MAX)
            .rev()
            .find(|&s| pixelfont::text_size("STARHOP", s).0 + s / 2 + 3 <= width)
            .unwrap_or(1);
        if plan.legend < two.len() {
            // A line went only because it did not fit beside the
            // smallest logo kept for a legend.
            let heights = title_heights(&title(0, two), width, LOGO_MIN, plan.legend + 1);
            let need = heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * 4;
            assert!(need > h - 2 * MARGIN, "{h} px: a line dropped for the logo");
        }
        kept_by_shrinking |= plan.legend == two.len() && plan.logo_scale * 2 < widest;
    }
    assert!(
        kept_by_shrinking,
        "some height keeps both lines by shrinking"
    );
}

/// A starfield: white points every few px, some under any line of text.
fn starry(size: (i32, i32)) -> Canvas {
    let mut canvas = recording(size);
    for y in (3..size.1).step_by(9) {
        for x in ((y * 7) % 11..size.0).step_by(13) {
            canvas.fill_rect(Rect::new(x, y, 1, 1), WHITE);
        }
    }
    canvas
}

#[test]
fn a_title_card_keeps_the_stars_from_under_its_letters() {
    // Rocks's gap: over a starfield a star behind a letter fails text
    // contrast; the card puts black behind every line.
    let legend = legend();
    for size in SIZES {
        let area = Rect::new(0, 0, size.0, size.1);
        let mut bare = starry(size);
        title_screen(&mut bare, area, &title(0, &legend));
        let misses = check_text(bare.said(), &bare, CAP_FLOOR_CSS);
        assert!(
            misses.iter().any(|m| m.contains("contrast")),
            "{size:?}: the stars should show through: {misses:#?}"
        );
        let mut carded = starry(size);
        let card = title_card(&mut carded, area, &title(0, &legend));
        let misses = check_text(carded.said(), &carded, CAP_FLOOR_CSS);
        assert!(misses.is_empty(), "{size:?}: {misses:#?}");
        assert!(inside(area, card), "{size:?}: {card:?}");
        assert!(carded.said().iter().all(|s| inside(card, s.rect)));
        assert_eq!(carded.get(card.x, card.y), Some(WHITE), "framed");
        assert_eq!(carded.get(card.x + 2, card.y + 2), Some(BOX_BLUE));
        // The backdrop shows round a card narrower than the area, and
        // the card draws the same lines as the bare screen.
        assert!(card.w < area.w, "{size:?}");
        assert_eq!(carded.said(), bare.said(), "{size:?}");
    }
}
