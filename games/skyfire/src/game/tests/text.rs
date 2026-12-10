//! The text on every screen (skyfire round four, finding 2): what the
//! player reads to decide or to learn a result is big, readable on its
//! ground and inside its box. Every line comes from `draw::log`.

use super::*;
use crate::game::draw::log::{self, Log, Said};
use crate::game::draw::{SUMMARY_CHARS, SUMMARY_LINES, SUMMARY_PAGE_STEPS, Size, Small};
use sandbox_ui::pixel::palette::{BLACK, contrast};

/// Text on black (WCAG 1.4.3).
const TEXT: f32 = 4.5;

/// What `game` says on `layout`.
fn said(game: &Game, layout: &Layout) -> Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    log::record(|| game.draw(&mut canvas, layout))
}

/// Every screen with something to read, by name: the title (both legend
/// pages, a heat open), play (a top chain, the danger flashing, sound
/// and music off), a boss, the banners, the tally, the route, a salvage,
/// a shop short of scrap, a dock's exit, the pause box with a full
/// cargo, and the game over screen.
pub(super) fn screens() -> Vec<(String, Game)> {
    let mut all = Vec::new();
    let mut add = |name: &str, game: Game| all.push((name.to_string(), game));
    let mut ready = game_on_ready();
    ready.progress.heat = 2;
    ready.progress.medals = 0b101;
    add("ready", ready);
    let mut legend = game_on_ready();
    legend.steps = draw::LEGEND_PAGE_STEPS;
    add("ready-legend", legend);
    for (name, game) in hub::hangar_screens() {
        add(&name, game);
    }
    let mut play = playing();
    busy(&mut play);
    play.banners.live = None;
    play.field.chain.links = 1_057;
    play.field.chain.gauge = 60;
    play.field.score = 9_876_543;
    play.danger_flash = DANGER_FLASH - DANGER_WHITE - 2;
    play.field.lives = 9;
    play.sound_on = false;
    for item in Item::ALL.into_iter().take(7) {
        play.field.take_item(item);
    }
    add("playing", play);
    let mut music = playing();
    music.banners.live = None;
    music.music_level = 0;
    add("music-off", music);
    let mut boss = playing();
    boss.banners.live = None;
    boss.field.start_boss();
    add("boss", boss);
    for text in [
        "ZONE 1-B".to_string(),
        "WARNING".to_string(),
        Item::SeekerChip.info().name.to_string(),
    ] {
        let mut banner = playing();
        // Each while it is true (round ten: a stale banner is dropped).
        if text == "ZONE 1-B" {
            banner.field.stage = 2;
        }
        if text == "WARNING" {
            banner.field.leg = Leg::Warning(100);
        }
        if text != "ZONE 1-B" && text != "WARNING" {
            banner.field.take_item(Item::SeekerChip);
        }
        banner.show(text.clone());
        banner.steps += BANNER_GROW_STEPS;
        add(&format!("banner {text}"), banner);
    }
    let mut tally = cleared();
    tally.tally = tally.tally.map(|(t, step, _)| (t, step, Some(-123_456)));
    for _ in 0..TALLY_STEPS + HITSTOP_MAX as u64 {
        tally.step(NOTHING);
    }
    add("tally", tally);
    add("route", on_route());
    let mut salvage = playing();
    salvage.field.leg = Leg::Clear(1);
    salvage.step(NOTHING);
    salvage.field.leg = Leg::Salvage;
    salvage.field.pedestals = vec![
        Pedestal::new(Item::Lance, 80.0, PEDESTAL_Y_TEST, 0),
        Pedestal::new(Item::Decoy, 160.0, PEDESTAL_Y_TEST, 0),
    ];
    salvage.banners.live = None;
    salvage.steps -= salvage.steps % 60;
    add("salvage", salvage);
    let mut shop = docked(Node::Shop);
    shop.field.scrap = 0;
    shop.banners.live = None;
    shop.steps -= shop.steps % 60;
    add("shop", shop);
    let mut repair = docked(Node::Repair);
    repair.banners.live = None;
    repair.steps -= repair.steps % 60;
    add("dock", repair);
    let mut paused = playing();
    paused.banners.live = None;
    for item in Item::ALL {
        paused.field.take_item(item);
    }
    paused.field.score = 2_400_000;
    key(&mut paused, Key::Pause);
    add("paused", paused);
    let mut over = over_with(8, 1_234_567, 987_654);
    over.field.heat = 3;
    over.field.set_zone(3);
    over.field.chain.best = 9_999;
    over.progress.heat = 3;
    over.heat = 3;
    over.run_medals = 0b1111_1111;
    over.heat_before = 1;
    for _ in 0..RESTART_STEPS {
        over.step(NOTHING);
    }
    over.steps -= over.steps % 30;
    let mut medals = over_with(3, 412_300, 498_650);
    medals.run_medals = 0b1001;
    medals.field.chain.best = 41;
    medals.steps = medals.over_step + SUMMARY_PAGE_STEPS + RESTART_STEPS;
    medals.steps -= medals.steps % 30;
    add("over-medals", medals);
    add("over", over);
    // Round eight's: the guns, the plate, the pause's gun, NEW RULES.
    for (name, game) in super::round8::screens() {
        add(name, game);
    }
    for (name, game) in super::round15_ui::screens() {
        add(&name, game);
    }
    for (name, game) in round14_ui::screens() {
        add(&name, game);
    }
    all
}

/// A pod's height on the field in the tests.
const PEDESTAL_Y_TEST: f32 = skyfire_core::items::PEDESTAL_Y;

/// Steps for a banner's band to open.
const BANNER_GROW_STEPS: u64 = 10;

/// Whether `inner` lies inside `outer`.
fn within(outer: Rect, inner: Rect) -> bool {
    inside_rect(outer, inner)
}

#[test]
fn text_colours_read_on_black() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        for (name, game) in screens() {
            let log = said(&game, &layout);
            for line in &log.said {
                // Text on a box (black inside) and not over the field.
                let on_box = log.boxes.iter().any(|&b| within(b, line.rect));
                if line.outlined || !on_box {
                    continue;
                }
                let read = contrast(line.color, BLACK);
                if read < TEXT {
                    misses.push(format!(
                        "{name}: {:?} {:?} {read:.2}",
                        line.text, line.color
                    ));
                }
            }
        }
    }
    misses.dedup();
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The screen named `name` of [`screens`].
fn screen(name: &str) -> Game {
    screens()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no screen {name}"))
        .1
}

#[test]
fn the_tally_is_big() {
    let game = screen("tally");
    for layout in [landscape(), portrait()] {
        let rect = Game::tally_rect(layout.field_rect(), game.tally_rows().len());
        let log = said(&game, &layout);
        // (The salvage's TAKE ONE waits under the box.)
        let rows: Vec<&Said> = log
            .said
            .iter()
            .filter(|l| within(rect, l.rect) && !l.text.starts_with("TAKE"))
            .collect();
        // The bonuses, the chain, the pace and (round ten) the medals the
        // clear won, name and value, at scale 2.
        assert_eq!(rows.len(), 2 * game.tally_rows().len(), "{rows:#?}");
        assert!(rows.iter().all(|l| l.size == Size::Scale(2)), "{rows:#?}");
    }
}

#[test]
fn the_route_is_big() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let mut route = screen("route");
        route.banners.live = None;
        let log = said(&route, &layout);
        let small: Vec<&Said> = log
            .said
            .iter()
            .filter(|l| within(field, l.rect) && l.size == Size::Scale(1))
            .collect();
        assert!(small.is_empty(), "{small:#?}");
        // Every line inside the field, on a card or the run box.
        for line in &log.said {
            if within(field, line.rect) {
                assert!(
                    log.boxes.iter().any(|&b| within(b, line.rect))
                        || line.text == "CHOOSE A ROUTE",
                    "{line:?}"
                );
            }
        }
    }
}

#[test]
fn route_hints_fit_a_card() {
    use crate::game::draw::{NODES, node_hint};
    for node in NODES {
        assert!(node_hint(node).len() <= 8, "{node:?}");
    }
    for lap in 1..=3 {
        for kind in BossKind::ALL {
            let text = format!("FINAL {}", kind.label(lap));
            let width = pixelfont::text_size(&text, 2).0;
            assert!(width <= FIELD_W as i32 - 32 - 8, "{text}");
        }
    }
}

#[test]
fn the_game_over_is_big() {
    for name in ["over", "over-medals"] {
        let game = screen(name);
        for layout in [landscape(), portrait()] {
            let rect = game.summary_rect(layout.field_rect());
            let log = said(&game, &layout);
            let inside: Vec<&Said> = log.said.iter().filter(|l| within(rect, l.rect)).collect();
            assert!(inside.len() >= 5, "{name}: {inside:#?}");
            for line in inside {
                let ok = line.size.scale() >= 2 || line.size == Size::Small(Small::New);
                assert!(ok, "{name}: {line:?}");
            }
            // GAME OVER and the score are the biggest of all.
            if name == "over" {
                let big: Vec<&str> = log
                    .said
                    .iter()
                    .filter(|l| l.size == Size::Scale(3))
                    .map(|l| l.text.as_str())
                    .collect();
                assert_eq!(big, ["GAME OVER", "1234567"]);
            }
        }
    }
}

#[test]
fn the_game_over_pages_hold_seven_lines() {
    let mut most = [0; 2];
    for (_, game) in screens().into_iter().filter(|(n, _)| n.starts_with("over")) {
        for (page, most) in most.iter_mut().enumerate() {
            let big = if page == 0 {
                game.summary_big().len()
            } else {
                0
            };
            let lines = big + game.summary_page(page).len();
            *most = (*most).max(lines);
            assert!(lines <= SUMMARY_LINES, "page {page}: {lines}");
            for (text, _) in game.summary_page(page) {
                assert!(text.len() <= SUMMARY_CHARS, "{text}");
            }
        }
    }
    // Both pages hold something worth a page.
    assert!(most.iter().all(|&n| n >= 5), "{most:?}");
    // The page turns every four seconds.
    let mut game = screen("over");
    let first = game.summary_page_shown();
    game.steps += SUMMARY_PAGE_STEPS;
    assert_ne!(game.summary_page_shown(), first);
}

#[test]
fn every_tip_fits() {
    // Each tip in its turn: bombs held, a short chain, no QUICK kill,
    // then the nearest medal.
    let mut game = over_with(2, 1_000, 5_000);
    let mut tips = Vec::new();
    game.field.bombs = 1;
    tips.push(game.summary_tip());
    game.field.bombs = 0;
    game.field.chain.best = 3;
    tips.push(game.summary_tip());
    game.field.chain.best = 30;
    game.facts.quick = false;
    tips.push(game.summary_tip());
    game.facts.quick = true;
    tips.push(game.summary_tip());
    game.progress.medals = u32::MAX;
    tips.push(game.summary_tip());
    assert_eq!(
        tips[..3],
        ["BOMBS CLEAR SHOTS", "KEEP KILLING: X2", "FLY HIGH: X3"]
    );
    let all: Vec<String> = tips
        .into_iter()
        .chain(MEDALS.iter().map(|m| m.hint.to_string()))
        .collect();
    for tip in all {
        assert!(tip.len() <= 17, "{tip}");
        assert!(sandbox_ui::pixel::text::drawable(&tip), "{tip}");
    }
}

#[test]
fn every_medal_hint_fits() {
    for medal in &MEDALS {
        assert!(medal.hint.len() <= 16, "{}", medal.hint);
    }
}

#[test]
fn the_title_is_big_and_outlined() {
    for name in ["ready", "ready-legend"] {
        let game = screen(name);
        for layout in [landscape(), portrait()] {
            // The hangar owns the whole canvas.
            let field = Rect::new(0, 0, layout.size.0, layout.size.1);
            let log = said(&game, &layout);
            let mut on_field = 0;
            // (The foot status line may stay small.)
            let read = log
                .said
                .iter()
                .filter(|l| within(field, l.rect) && matches!(l.size, Size::Scale(_)));
            for line in read {
                on_field += 1;
                assert!(line.size.scale() >= 2, "{name}: {line:?}");
                let on_box = log.boxes.iter().any(|&b| within(b, line.rect));
                assert!(line.outlined || on_box, "{name}: {line:?}");
            }
            assert!(on_field >= 6, "{name}: {on_field}");
        }
    }
}

#[test]
fn decision_text_is_scale_two_on_every_screen() {
    let mut misses = Vec::new();
    let mut lines = 0;
    for layout in [landscape(), portrait()] {
        for (name, game) in screens() {
            for line in said(&game, &layout).said {
                lines += 1;
                // Small only for one of the `Small` reasons.
                if let Size::Scale(scale) = line.size
                    && scale < 2
                {
                    misses.push(format!("{name} {:?}: {:?}", layout.size, line.text));
                }
            }
        }
    }
    assert!(lines > 300, "{lines}");
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn text_over_the_field_is_outlined() {
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        for (name, game) in screens() {
            let log = said(&game, &layout);
            for line in &log.said {
                // On the field, not on a box or a banner's band, and not
                // one of the small status labels.
                let grounded = log
                    .boxes
                    .iter()
                    .chain(&log.bands)
                    .any(|&b| within(b, line.rect));
                let status = matches!(line.size, Size::Small(Small::Status | Small::Label));
                if within(field, line.rect) && !grounded && !status && !line.outlined {
                    misses.push(format!("{name}: {:?}", line.text));
                }
            }
        }
    }
    misses.dedup();
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The lines of a frame `(rect, width)`: top, bottom, left, right.
fn frame_lines((r, w): (Rect, i32)) -> [Rect; 4] {
    [
        Rect::new(r.x, r.y, r.w, w),
        Rect::new(r.x, r.y + r.h - w, r.w, w),
        Rect::new(r.x, r.y, w, r.h),
        Rect::new(r.x + r.w - w, r.y, w, r.h),
    ]
}

#[test]
fn no_frame_crosses_text() {
    // A box's lines or a focus ring through a line of text (round ten
    // critique item 4: LAUNCH's ring through the first call).
    let meet =
        |a: Rect, b: Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        for (name, game) in screens() {
            let log = said(&game, &layout);
            for line in &log.said {
                let by = i32::from(line.outlined);
                let r = line.rect;
                let text = Rect::new(r.x - by, r.y - by, r.w + 2 * by, r.h + 2 * by);
                // Text on a plate cut into a frame (a lintel) breaks it.
                if log.cuts.iter().any(|&cut| within(cut, text)) {
                    continue;
                }
                for &frame in &log.frames {
                    if frame_lines(frame).iter().any(|&l| meet(l, text)) {
                        misses.push(format!(
                            "{name} {:?}: {:?} {frame:?}",
                            layout.size, line.text
                        ));
                    }
                }
            }
        }
    }
    misses.dedup();
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn no_text_leaves_its_box() {
    // Each line lies inside the innermost box holding its centre, or else
    // inside the field, or (the key help) on the canvas; the screens carry
    // a seven-digit score, a four-digit chain and the longest strings.
    let mut misses = Vec::new();
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let canvas = Rect::new(0, 0, layout.size.0, layout.size.1);
        for (name, game) in screens() {
            let log = said(&game, &layout);
            for line in &log.said {
                let (cx, cy) = center(line.rect);
                let holder = log
                    .boxes
                    .iter()
                    .filter(|b| contains(**b, (cx, cy)))
                    .min_by_key(|b| b.w * b.h);
                let ok = match holder {
                    Some(&b) => within(b, line.rect),
                    None => within(field, line.rect) || within(canvas, line.rect),
                };
                if !ok {
                    misses.push(format!("{name} {:?}: {line:?}", layout.size));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn a_banner_on_the_route_covers_no_text() {
    // An item taken just before the map: its banner waits under the
    // map, never over its words.
    use sandbox_ui::pixel::paint::overlaps;
    for layout in [landscape(), portrait()] {
        let mut route = screen("route");
        route.show(Item::Lance.info().name.to_string());
        route.steps += BANNER_GROW_STEPS;
        let log = said(&route, &layout);
        // Round fifteen: the map covers the field, so the banner waits
        // for play instead of crossing the map's words.
        assert!(log.bands.is_empty(), "{:?}", log.bands);
        assert!(
            route
                .held_banners
                .contains(&Item::Lance.info().name.to_string())
        );
        for band in &log.bands {
            for line in log.said.iter().filter(|l| !within(*band, l.rect)) {
                assert!(!overlaps(*band, line.rect), "{line:?} under {band:?}");
            }
        }
    }
}

#[test]
fn every_item_banner_reads_at_scale_two() {
    // Every item's name and flavour fit the banner's band big.
    for layout in [landscape(), portrait()] {
        for item in Item::ALL.into_iter().chain(Item::SERVICES) {
            let mut game = playing();
            // At a calm, where a kept item's plate has both lines
            // (round thirteen, D2 B).
            game.field.leg = Leg::Salvage;
            // Held (round ten: a banner for an item gone is dropped).
            game.field.take_item(item);
            game.show(item.info().name.to_string());
            game.steps += BANNER_GROW_STEPS;
            let log = said(&game, &layout);
            let band = log.bands[0];
            let lines: Vec<&Said> = log.said.iter().filter(|l| within(band, l.rect)).collect();
            assert_eq!(lines.len(), 2, "{item:?}: {lines:#?}");
            assert!(lines.iter().all(|l| l.size == Size::Scale(2)), "{item:?}");
        }
    }
}

#[test]
fn the_meter_reads_past_ten() {
    use sandbox_ui::pixel::palette::MAGENTA;
    // Lap 7: the table's danger plus the six late levels, in magenta
    // past 10, in the strip and the box alike.
    let mut past = 0;
    for stage in 1..=skyfire_core::RUN_STAGES {
        let mut game = playing();
        game.banners.live = None;
        game.field.start_stage(skyfire_core::RUN_STAGES * 6 + stage);
        let shown = game.field.shown_danger();
        assert_eq!(shown, game.field.difficulty() + 6);
        for layout in [landscape(), portrait()] {
            let rect = layout
                .stat_boxes
                .iter()
                .find(|(n, _)| *n == "DANGER")
                .unwrap()
                .1;
            let log = said(&game, &layout);
            let level = log
                .said
                .iter()
                .find(|l| within(rect, l.rect) && l.text != "DANGER")
                .unwrap();
            assert_eq!(level.text, shown.to_string());
            assert_eq!(level.size, Size::Scale(2));
            if shown > 10 {
                assert_eq!(level.color, MAGENTA, "stage {stage}");
                past += 1;
            }
        }
    }
    assert!(past > 0, "some sector reads past 10");
    // Magenta reads on black.
    assert!(contrast(MAGENTA, BLACK) >= TEXT);
    // The route cards say the same number.
    let mut route = screen("route");
    route.banners.live = None;
    route.field.set_zone(5);
    let log = said(&route, &portrait());
    let node = route.field.choices()[0].1;
    let want = route.field.shown_base_for(route.field.stage + 1, node);
    assert_eq!(want, route.field.base_for(route.field.stage + 1, node) + 2);
    assert!(
        log.said.iter().any(|l| l.text == want.to_string()),
        "{want}"
    );
}

#[test]
fn the_sky_still_follows_the_table() {
    let mut game = playing();
    game.banners.live = None;
    game.field.start_stage(skyfire_core::RUN_STAGES * 6 + 1);
    game.step(NOTHING);
    assert!(game.field.shown_danger() > game.field.difficulty());
    assert_eq!(game.sky.to, palette::mood(game.field.difficulty()));
}
