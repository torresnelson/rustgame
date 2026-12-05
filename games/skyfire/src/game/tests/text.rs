//! The text on every screen (skyfire round four, finding 2): what the
//! player reads to decide or to learn a result is big, readable on its
//! ground and inside its box. Every line comes from `draw::log`.

use super::*;
use crate::game::draw::Size;
use crate::game::draw::log::{self, Log, Said};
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
    let mut play = playing();
    busy(&mut play);
    play.banner = None;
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
    music.banner = None;
    music.music_level = 0;
    add("music-off", music);
    let mut boss = playing();
    boss.banner = None;
    boss.field.start_boss();
    add("boss", boss);
    for text in [
        "SECTOR 2".to_string(),
        "WARNING".to_string(),
        Item::SeekerChip.info().name.to_string(),
    ] {
        let mut banner = playing();
        if text == "SECTOR 2" {
            banner.field.stage = 2;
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
    salvage.banner = None;
    salvage.steps -= salvage.steps % 60;
    add("salvage", salvage);
    let mut shop = docked(Node::Shop);
    shop.field.scrap = 0;
    shop.banner = None;
    shop.steps -= shop.steps % 60;
    add("shop", shop);
    let mut repair = docked(Node::Repair);
    repair.banner = None;
    repair.steps -= repair.steps % 60;
    add("dock", repair);
    let mut paused = playing();
    paused.banner = None;
    for item in Item::ALL {
        paused.field.take_item(item);
    }
    paused.field.score = 2_400_000;
    key(&mut paused, Key::Pause);
    add("paused", paused);
    let mut over = over_with(8, 1_234_567, 987_654);
    over.field.heat = 3;
    over.field.lap = 2;
    over.field.chain.best = 9_999;
    over.progress.heat = 3;
    over.heat = 3;
    over.run_medals = 0b1111_1111;
    over.heat_before = 1;
    for _ in 0..RESTART_STEPS {
        over.step(NOTHING);
    }
    over.steps -= over.steps % 30;
    add("over", over);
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
        // The bonuses, the chain and the pace, name and value, at scale 2.
        assert_eq!(rows.len(), 10, "{rows:#?}");
        assert!(rows.iter().all(|l| l.size == Size::Scale(2)), "{rows:#?}");
    }
}

#[test]
fn the_route_is_big() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let mut route = screen("route");
        route.banner = None;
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
