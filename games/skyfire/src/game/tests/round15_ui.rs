//! Round fifteen's interface (`plans/claude/ui/skyfire-round15.md`):
//! the endless run's lane map, gate and zone HUD, and the critique's
//! small items (WIPE at the wall, one name for the code).

use super::*;

use crate::game::draw::map::{BANK_WORDS, DIVE_WORDS, MAP_HELP, STAKES, Stop, TAKE_ONE};
use crate::game::lanes;
use skyfire_core::ROUTE_WAIT;
use skyfire_core::route::{LANES, MIDDLE, Map, ZONE_LEGS};
use skyfire_core::zone::{Boon, Gate, Rung};

/// What `game` draws on `layout`.
fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

fn says(log: &draw::log::Log, text: &str) -> bool {
    log.said.iter().any(|l| l.text == text)
}

fn within(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// CSS px per canvas px on a phone: 390 / 256 upright, 390 / 336
/// sideways.
fn css(layout: &Layout) -> f32 {
    if layout.size.0 < layout.size.1 {
        390.0 / 256.0
    } else {
        390.0 / 336.0
    }
}

/// A fight `age` steps after a formation was wiped out at field `x`.
fn wiped_at(x: f32, age: u64) -> Game {
    let mut game = playing();
    game.steps = 1_000;
    game.wipe = Some(Wipe {
        award: skyfire_core::Award::Nothing,
        x,
        y: 120.0,
        step: game.steps - age,
    });
    game
}

/// The map of zone `zone` (seed `seed`) up after leg `leg`, in `lane`,
/// open for picks.
pub(super) fn on_map(seed: u64, zone: u32, leg: u32, lane: usize) -> Game {
    let mut game = playing();
    game.field.stage = (zone - 1) * ZONE_LEGS + leg;
    game.field.map = Map::new(seed, zone);
    game.field.lane = lane;
    game.field.leg = Leg::Route(ROUTE_WAIT);
    game.take_sounds();
    game
}

/// The map after leg B, in the leftmost lane B holds.
pub(super) fn on_map_c(seed: u64, zone: u32) -> Game {
    let map = Map::new(seed, zone);
    let lane = (0..LANES).find(|&l| map.node(2, l).is_some()).unwrap();
    on_map(seed, zone, 2, lane)
}

/// At gate `number`, its boon not yet taken.
pub(super) fn at_gate(number: u32) -> Game {
    let mut game = playing();
    game.field.stage = number * ZONE_LEGS;
    game.field.leg = Leg::Gate;
    game.field.gate = Some(Gate {
        number,
        rung: Rung::at(number),
        boons: Boon::offer(7, number, game.field.lives),
        boon: None,
    });
    game.take_sounds();
    game
}

/// A tap in the middle of `rect`.
fn tap(game: &mut Game, layout: &Layout, rect: Rect) {
    let pos = (rect.x + rect.w / 2, rect.y + rect.h / 2);
    let id = PointerId::Touch(1);
    game.handle(Event::Press { id, pos }, layout);
    game.handle(Event::Release { id }, layout);
}

#[test]
fn wipe_reads_whole_by_either_wall() {
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        for x in [0.0, 2.0, FIELD_W - 2.0, FIELD_W] {
            for age in [0, WIPE_POP_STEPS / 2, WIPE_POP_STEPS - 1] {
                let log = drawn(&wiped_at(x, age), &layout);
                let word = log.said.iter().find(|l| l.text == WIPE_WORD).unwrap();
                // The word and its 1 px outline inside the field.
                let rim = Rect::new(word.rect.x - 1, word.rect.y, word.rect.w + 2, word.rect.h);
                assert!(within(area, rim), "x {x} age {age}: {:?}", word.rect);
            }
        }
    }
}

#[test]
fn the_code_has_one_name() {
    // The words a player meets for the feature: CODE, never SEED or
    // SEEDED or RUN CODE (round fourteen critique).
    for text in [
        SEEDED_LINE,
        SEEDED_NO_MEDALS,
        SEEDED_TIP,
        draw::wall::ENTRY_INTRO,
        draw::wall::FLY_CODE,
    ] {
        assert!(!text.contains("SEED"), "{text}");
    }
}

#[test]
fn every_map_node_and_plate_stays_in_the_panel() {
    assert_eq!(lanes::LANE_X.len(), LANES);
    assert_eq!(lanes::LEG_Y.len(), ZONE_LEGS as usize);
    let panel = lanes::panel();
    for leg in 1..=ZONE_LEGS {
        for lane in 0..LANES {
            assert!(within(panel, lanes::plate(leg, lane)), "plate {leg} {lane}");
            assert!(within(panel, lanes::node_box(leg, lane)));
        }
    }
    for leg in 2..ZONE_LEGS {
        // Plates of one leg keep 8 px apart.
        for lane in 1..LANES {
            let (a, b) = (lanes::plate(leg, lane - 1), lanes::plate(leg, lane));
            assert!(b.x - (a.x + a.w) >= 8, "gap at leg {leg}");
        }
        // A choice's plate never covers the legs either side of it.
        for lane in 0..LANES {
            let plate = lanes::plate(leg, lane);
            for other in 0..LANES {
                assert!(!overlap(plate, lanes::node_box(leg - 1, other)));
                assert!(!overlap(plate, lanes::node_box(leg + 1, other)));
            }
        }
    }
    // Leg C's plates stay under the boss's name, the foot under leg A.
    let name_foot = lanes::LEG_Y[3] + 27 + 7;
    for lane in 0..LANES {
        assert!(lanes::plate(3, lane).y > name_foot);
    }
    assert!(lanes::node_box(1, MIDDLE).y + lanes::NODE_BOX < lanes::FOOT_Y[0] - 7);
}

#[test]
fn map_and_gate_targets_are_thumb_sized_on_a_phone() {
    for layout in [portrait(), landscape()] {
        let k = css(&layout);
        let (w, h) = lanes::PLATE;
        assert!(
            w as f32 * k >= 48.0 && h as f32 * k >= 48.0,
            "{w}x{h} at {k}"
        );
        let gap = (lanes::LANE_X[1] - lanes::LANE_X[0] - w) as f32 * k;
        assert!(gap >= 8.0, "{gap}");
        for i in 0..3 {
            assert!(lanes::boon_row(i).h as f32 * k >= 48.0);
        }
        for i in 1..3 {
            let gap = lanes::boon_row(i).y - (lanes::boon_row(i - 1).y + lanes::boon_row(i - 1).h);
            assert!(gap as f32 * k >= 8.0);
        }
        for i in 0..2 {
            let card = lanes::choice_card(i);
            assert!(card.w as f32 * k >= 48.0 && card.h as f32 * k >= 48.0);
        }
        let (a, b) = (lanes::choice_card(0), lanes::choice_card(1));
        assert!((b.x - (a.x + a.w)) as f32 * k >= 8.0);
    }
}

#[test]
fn a_tap_on_each_plate_picks_its_lane_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        for seed in 0..30 {
            for zone in [1, 2, 7] {
                let game = on_map(seed, zone, 1, MIDDLE);
                let choices = game.field.choices();
                assert!(choices.len() >= 2, "seed {seed}");
                for &(lane, node) in &choices {
                    let mut game = on_map(seed, zone, 1, MIDDLE);
                    let plate = lanes::on_canvas(lanes::plate(2, lane), &layout);
                    tap(&mut game, &layout, plate);
                    assert_eq!(game.field.next_node, Some(node), "seed {seed} lane {lane}");
                    assert!(matches!(game.field.leg, Leg::Clear(_)));
                }
                // And after leg B, each linked C plate.
                let game = on_map_c(seed, zone);
                for &(lane, node) in &game.field.choices() {
                    let mut game = on_map_c(seed, zone);
                    let plate = lanes::on_canvas(lanes::plate(3, lane), &layout);
                    tap(&mut game, &layout, plate);
                    assert_eq!(
                        game.field.next_node,
                        Some(node),
                        "seed {seed} C lane {lane}"
                    );
                }
            }
        }
    }
}

#[test]
fn keys_walk_the_choices_left_to_right_and_fire_picks() {
    for seed in 0..40 {
        let mut game = on_map(seed, 1, 1, MIDDLE);
        let choices = game.field.choices();
        // Right to the last; past it nothing moves.
        for _ in 0..5 {
            key(&mut game, Key::Right);
        }
        assert_eq!(game.cursor_lane(), Some(choices.last().unwrap().0));
        key(&mut game, Key::Left);
        assert_eq!(game.route_cursor, choices.len() - 2);
        key(&mut game, Key::Fire);
        assert_eq!(game.field.next_node, Some(choices[choices.len() - 2].1));
    }
}

#[test]
fn the_second_half_of_a_double_tap_picks_nothing_more() {
    for layout in [portrait(), landscape()] {
        let mut game = on_map(3, 1, 1, MIDDLE);
        let lane = game.field.choices()[0].0;
        let plate = lanes::on_canvas(lanes::plate(2, lane), &layout);
        tap(&mut game, &layout, plate);
        let picked = (game.field.next_node, game.field.leg);
        assert!(picked.0.is_some());
        game.steps += 4;
        tap(&mut game, &layout, plate);
        assert_eq!((game.field.next_node, game.field.leg), picked);
    }
}

#[test]
fn the_map_shows_flown_choice_ahead_and_cut_stops() {
    for seed in 0..60 {
        let game = on_map(seed, 2, 1, MIDDLE);
        let stops = game.stops();
        assert_eq!(stops[0][MIDDLE], Some(Stop::Flown));
        // After A every B node is a choice, every C ahead, the boss ahead.
        for (lane, (&b, &c)) in stops[1].iter().zip(&stops[2]).enumerate() {
            if game.field.map.node(2, lane).is_some() {
                assert_eq!(b, Some(Stop::Choice));
            }
            if game.field.map.node(3, lane).is_some() {
                assert_eq!(c, Some(Stop::Ahead));
            }
        }
        assert_eq!(stops[3][MIDDLE], Some(Stop::Ahead));
        // After B, only the linked C nodes are choices; the rest are cut.
        let game = on_map_c(seed, 2);
        let stops = game.stops();
        let linked: Vec<usize> = game.field.choices().iter().map(|c| c.0).collect();
        assert_eq!(stops[1][game.field.lane], Some(Stop::Flown));
        for (lane, &c) in stops[2].iter().enumerate() {
            let want = match game.field.map.node(3, lane) {
                Some(_) if linked.contains(&lane) => Some(Stop::Choice),
                Some(_) => Some(Stop::Cut),
                None => None,
            };
            assert_eq!(c, want, "seed {seed} lane {lane}");
        }
    }
}

#[test]
fn the_map_says_the_gate_the_zone_and_the_cursors_stop() {
    for layout in [portrait(), landscape()] {
        let game = on_map(5, 2, 1, MIDDLE);
        let log = drawn(&game, &layout);
        assert!(says(&log, "GATE 2 FIRST LIGHT"), "{:?}", log.said);
        assert!(says(&log, "ZONE 2"));
        assert!(says(&log, "X1.25"));
        assert!(says(&log, MAP_HELP));
        let (_, node) = game.field.choices()[0];
        assert!(says(&log, node.name()));
        // Every word of the map inside the field.
        for line in &log.said {
            if overlap(layout.field_rect(), line.rect) {
                assert!(within(layout.field_rect(), line.rect), "{line:?}");
            }
        }
        let game = on_map(5, 3, 1, MIDDLE);
        assert!(says(&drawn(&game, &layout), "GATE 3"));
    }
}

#[test]
fn the_gate_takes_a_boon_then_waits_before_bank_or_dive() {
    for layout in [portrait(), landscape()] {
        let mut game = at_gate(2);
        let log = drawn(&game, &layout);
        assert!(says(&log, "GATE 2"));
        assert!(says(&log, "FIRST LIGHT"));
        assert!(says(&log, TAKE_ONE));
        let boons = game.field.gate.as_ref().unwrap().boons.clone();
        assert_eq!(boons.len(), 3);
        for boon in &boons {
            assert!(says(&log, boon.name()) && says(&log, boon.about()));
        }
        // A tap on the second row takes it.
        tap(
            &mut game,
            &layout,
            lanes::on_canvas(lanes::boon_row(1), &layout),
        );
        assert_eq!(game.field.gate.as_ref().unwrap().boon, Some(boons[1]));
        // Its echo on BANK does nothing, nor a tap before the arm time.
        let bank = lanes::on_canvas(lanes::choice_card(0), &layout);
        game.steps += 5;
        tap(&mut game, &layout, bank);
        game.steps += 30;
        tap(&mut game, &layout, bank);
        assert_eq!(game.field.banked, None);
        assert_eq!(game.field.leg, Leg::Gate);
        // The stakes in words; what BANK pays now; where DIVE goes.
        let log = drawn(&game, &layout);
        for line in STAKES {
            assert!(says(&log, line), "{line}");
        }
        assert!(says(&log, &format!("+{}", game.field.bank_bonus())));
        assert!(says(&log, "ZONE 3") && says(&log, "X1.5"));
        // Armed, BANK banks.
        game.steps += GATE_ARM_STEPS;
        tap(&mut game, &layout, bank);
        assert!(game.field.banked.is_some());
    }
}

#[test]
fn fire_mashed_through_the_gate_dives_and_never_banks() {
    let mut game = at_gate(2);
    for _ in 0..200 {
        key(&mut game, Key::Fire);
        game.steps += 1;
        if game.field.leg != Leg::Gate {
            break;
        }
    }
    assert_eq!(game.field.banked, None);
    assert!(
        matches!(game.field.leg, Leg::Clear(_)),
        "{:?}",
        game.field.leg
    );
}

#[test]
fn keys_take_a_boon_and_bank() {
    let mut game = at_gate(3);
    key(&mut game, Key::Down);
    key(&mut game, Key::Down);
    key(&mut game, Key::Fire);
    let gate = game.field.gate.clone().unwrap();
    assert_eq!(gate.boon, Some(gate.boons[2]));
    game.steps += GATE_ARM_STEPS;
    key(&mut game, Key::Left);
    key(&mut game, Key::Fire);
    assert!(game.field.banked.is_some());
}

#[test]
fn gate_words_fit_their_rows_and_cards() {
    for boon in [Boon::ShieldRefit, Boon::Bombs, Boon::Restock, Boon::Ship] {
        let w = lanes::BOON_ROW.2 - 8;
        assert!(pixelfont::text_size(boon.name(), 2).0 <= w, "{boon:?}");
        assert!(pixelfont::text_size(boon.about(), 2).0 <= w, "{boon:?}");
        assert!(pixelfont::text_size(&format!("TOOK {}", boon.name()), 2).0 <= w);
    }
    let inner = lanes::CHOICE_CARDS[0].2 - 8;
    for word in BANK_WORDS.iter().chain(&DIVE_WORDS) {
        assert!(pixelfont::text_size(word, 2).0 <= inner, "{word}");
    }
    for line in STAKES {
        assert!(
            pixelfont::text_size(line, 2).0 <= lanes::PANEL.2 - 8,
            "{line}"
        );
    }
    for gate in 1..30 {
        if let Some(rung) = Rung::at(gate) {
            let text = format!("GATE {gate} {}", rung.label());
            assert!(
                pixelfont::text_size(&text, 2).0 <= lanes::PANEL.2 - 8,
                "{text}"
            );
        }
    }
}

/// A gate with its boon taken, `age` steps ago.
fn gate_chosen(number: u32, age: u64) -> Game {
    let mut game = at_gate(number);
    game.steps = 1_000;
    key(&mut game, Key::Fire);
    game.steps += age;
    game
}

/// A run banked at gate `number`, its game over showing.
pub(super) fn banked(number: u32) -> Game {
    let mut game = gate_chosen(number, GATE_ARM_STEPS);
    key(&mut game, Key::Left);
    key(&mut game, Key::Fire);
    assert!(game.field.banked.is_some());
    game.step(NOTHING);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
    game
}

/// A run lost in zone 3 leg B, after a DIVE.
pub(super) fn lost_deep() -> Game {
    let mut game = playing();
    game.field.stage = 2 * ZONE_LEGS + 2;
    game.field.score = 184_250;
    game.field.lives = 1;
    game.field.leg = Leg::Boss;
    let ship = game.field.ship;
    game.field.bullets.push(skyfire_core::Bullet {
        x: ship.x,
        y: ship.y,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    game.step(NOTHING);
    assert_eq!(game.phase, Phase::Over);
    game.steps += RESTART_STEPS;
    game
}

/// In play in zone 3 leg C (the HUD's ZONE box and multiplier).
fn deep_in_play() -> Game {
    let mut game = playing();
    game.banners.live = None;
    game.field.stage = 2 * ZONE_LEGS + 3;
    game.field.score = 98_765;
    game
}

/// Flown into gate 2 from its zone boss's salvage: the banners and
/// records of the arrival up as they come.
pub(super) fn arrived() -> Game {
    let mut game = playing();
    game.field.stage = 2 * ZONE_LEGS;
    game.field.node = skyfire_core::Node::Boss;
    game.field.leg = Leg::Salvage;
    game.field.pedestals.clear();
    for _ in 0..2_000 {
        if game.field.leg == Leg::Gate {
            break;
        }
        game.step(NOTHING);
    }
    assert_eq!(game.field.leg, Leg::Gate);
    for _ in 0..20 {
        game.step(NOTHING);
    }
    game
}

/// The hangar's SETUP panel open, a few runs in.
fn setup_open() -> Game {
    let mut game = Game::new(false, 1, 0);
    game.progress.runs = 5;
    game.hub.skipped = true;
    game.hub.focus = Focus::Bay(crate::game::hangar::Station::Setup.index());
    key(&mut game, Key::Fire);
    assert!(game.hub.open.is_some(), "SETUP opens");
    game
}

/// Round fifteen's screens, named, for the text checks and the shots.
pub(super) fn screens() -> Vec<(String, Game)> {
    let mut all = Vec::new();
    let mut add = |name: &str, game: Game| all.push((name.to_string(), game));
    add("map-a", on_map(11, 1, 1, MIDDLE));
    add("map-c", on_map_c(11, 2));
    add("map-zone3", on_map(4, 3, 1, MIDDLE));
    let mut fallback = (0..2_000)
        .map(|seed| on_map(seed, 2, 1, MIDDLE))
        .find(|g| g.field.map.fallback);
    if let Some(game) = fallback.take() {
        add("map-fallback", game);
    }
    let mut early = on_map(11, 1, 1, MIDDLE);
    early.field.leg = Leg::Route(2);
    add("map-arming", early);
    add("gate-rung-boon", at_gate(2));
    add("gate-arrived", arrived());
    add("gate-boon", at_gate(3));
    add("gate-arming", gate_chosen(2, 4));
    add("gate-choose", gate_chosen(2, GATE_ARM_STEPS));
    add("gate-choose-plain", gate_chosen(3, GATE_ARM_STEPS));
    add("over-banked", banked(2));
    add("over-banked-plain", banked(3));
    add("over-lost-deep", lost_deep());
    add("zone-hud", deep_in_play());
    add("wipe-wall", wiped_at(FIELD_W - 2.0, 6));
    let mut setup = setup_open();
    setup.toggle_scanlines();
    add("setup-scanlines", setup);
    let mut full = setup_open();
    full.fullscreen = true;
    add("setup-five-rows", full);
    all
}

/// Round fifteen's screenshots.
pub(super) fn round15_shots(shot: &dyn Fn(&Game, &str)) {
    for (name, game) in screens() {
        shot(&game, &name);
    }
}

#[test]
fn setup_turns_scanlines_on_and_the_save_keeps_it() {
    use crate::game::hub::Control;
    let mut game = setup_open();
    // Off by default, in the game and in a save that never had it.
    assert!(!game.scanlines);
    assert!(!game.progress.scanlines);
    let rows = game.setup_rows();
    let row = rows.iter().position(|&c| c == Control::Scanlines).unwrap();
    for layout in [portrait(), landscape()] {
        assert!(says(&drawn(&game, &layout), "SCANLINES"));
        let rect = Game::setup_row_rect(&layout, row, game.setup_rows().len());
        assert!(rect.h as f32 * css(&layout) >= 44.0);
        let content = layout.hangar.panel.content;
        for i in 0..rows.len() {
            let r = Game::setup_row_rect(&layout, i, game.setup_rows().len());
            assert!(within(content, r), "row {i} {r:?}");
        }
    }
    // A tap on the row turns them on, at once and in the save.
    let layout = portrait();
    let n = game.setup_rows().len();
    tap(&mut game, &layout, Game::setup_row_rect(&layout, row, n));
    assert!(game.scanlines);
    let saves = game.saves();
    let mut loaded = Game::new(true, 1, 0);
    loaded.load(|key| saves.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()));
    assert!(loaded.scanlines);
    // A second tap, later, turns them off again.
    game.steps += ECHO_STEPS + 1;
    let n = game.setup_rows().len();
    tap(&mut game, &layout, Game::setup_row_rect(&layout, row, n));
    assert!(!game.scanlines && !game.progress.scanlines);
}

#[test]
fn a_gate_that_banks_itself_offers_no_choice() {
    // CADET (and DAILY at FIRST LIGHT) bank on arrival: no boons, no
    // BANK or DIVE, keys and taps do nothing there.
    for layout in [portrait(), landscape()] {
        let mut game = at_gate(2);
        game.field.bank_at = Some(2);
        assert!(game.at_gate().is_none());
        let log = drawn(&game, &layout);
        assert!(!says(&log, TAKE_ONE) && !says(&log, BANK_WORDS[0]));
        tap(
            &mut game,
            &layout,
            lanes::on_canvas(lanes::boon_row(0), &layout),
        );
        key(&mut game, Key::Fire);
        assert_eq!(game.field.gate.as_ref().unwrap().boon, None);
    }
}
