//! Round sixteen's interface (`plans/claude/skyfire-round16.md`): the gate's
//! fracture step, the depth HUD, the DIVE card, phase plates,
//! RESUME, SETUP's assist rows.
//!
//! The cards are the real core's: a test picks the pair on offer by
//! holding every other fracture at its top rank ([`dealt`]), and sets
//! ranks with `Fractures::with`.

use super::round15_ui::at_gate;
use super::*;
use crate::game::draw::boss as boss_art;
use crate::game::draw::map::{
    BACK_WORDS, DIVE_BOSS, DIVE_FRACTURE, DIVE_WORDS, FRACTURE_CALL, GATE_HELP, legs_line,
    legs_to_rung,
};
use crate::game::draw::plate;
use crate::game::draw::{DEPTH_BOX, FRACTURE_MARK};
use crate::game::gate::FRACTURE_STEP;
use crate::game::lanes;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::widgets::{GOLD, WHITE};
use skyfire_core::route::ZONE_LEGS;
use skyfire_core::zone::Rung;
use skyfire_core::{Fracture, Fractures};

/// What `game` draws on `layout`.
pub(super) fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

pub(super) fn said<'a>(log: &'a draw::log::Log, text: &str) -> Option<&'a draw::log::Said> {
    log.said.iter().find(|l| l.text == text)
}

pub(super) fn within(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

pub(super) fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// CSS px per canvas px on a 390 x 844 phone: width-bound upright,
/// height-bound sideways.
fn css(layout: &Layout) -> f32 {
    (390.0 / layout.size.0.min(layout.size.1) as f32)
        .min(844.0 / layout.size.0.max(layout.size.1) as f32)
}

/// A tap in the middle of field rect `rect`.
fn tap_field(game: &mut Game, layout: &Layout, rect: Rect) {
    let rect = lanes::on_canvas(rect, layout);
    let pos = (rect.x + rect.w / 2, rect.y + rect.h / 2);
    let id = PointerId::Touch(1);
    game.handle(Event::Press { id, pos }, layout);
    game.handle(Event::Release { id }, layout);
}

/// At gate `number`, its first boon taken and BANK and DIVE armed.
fn armed_gate(number: u32) -> Game {
    let mut game = at_gate(number);
    key(&mut game, Key::Fire);
    game.steps += GATE_ARM_STEPS;
    assert!(game.gate_armed());
    game
}

/// `held` as the run's fractures.
fn holding(held: &[(Fracture, u8)]) -> Fractures {
    held.iter()
        .fold(Fractures::default(), |all, &(f, rank)| all.with(f, rank))
}

/// From the gate's step `game` is at, DIVE opens the fracture step and
/// it arms.
fn to_fracture_step(mut game: Game) -> Game {
    key(&mut game, Key::Right);
    key(&mut game, Key::Fire);
    assert!(game.fracture_step());
    game.steps += GATE_ARM_STEPS;
    game
}

/// Gate 4 holding `held`, at the fracture step with the cards the core
/// deals, armed.
fn fracture_gate(held: &[(Fracture, u8)]) -> Game {
    let mut game = armed_gate(4);
    game.field.fractures = holding(held);
    to_fracture_step(game)
}

/// Gate 4 at the fracture step, armed, with `cards` on offer (in the
/// order the core deals them): `held` held, and every other fracture at
/// its top rank, so only `cards` are left to deal.
fn dealt(cards: &[Fracture], held: &[(Fracture, u8)]) -> Game {
    let mut game = armed_gate(4);
    let mut all = holding(held);
    for f in Fracture::ALL {
        if !cards.contains(&f) {
            all = all.with(f, f.max_rank());
        }
    }
    game.field.fractures = all;
    let game = to_fracture_step(game);
    let mut offer = game.fracture_offer();
    offer.sort_by_key(|f| f.index());
    let mut want = cards.to_vec();
    want.sort_by_key(|f| f.index());
    assert_eq!(offer, want);
    game
}

/// In play in zone `zone`, leg `leg` (1 is A).
pub(super) fn deep(zone: u32, leg: u32) -> Game {
    let mut game = playing();
    game.field.stage = (zone - 1) * ZONE_LEGS + leg;
    game.field.score = 1_234_567;
    game.field.chain.links = 12;
    game.field.chain.gauge = 50;
    game
}

/// Every set of cards a gate can deal: each pair, and one card alone.
fn deals() -> Vec<Vec<Fracture>> {
    let mut deals = Vec::new();
    for (i, &a) in Fracture::ALL.iter().enumerate() {
        deals.push(vec![a]);
        for &b in &Fracture::ALL[i + 1..] {
            deals.push(vec![a, b]);
        }
    }
    deals
}

#[test]
fn dive_from_gate_four_opens_the_cards_and_back_returns_by_key() {
    let mut game = fracture_gate(&[]);
    assert_eq!(game.field.leg, Leg::Gate);
    let cards = game.fracture_offer();
    assert_eq!(cards.len(), 2, "{cards:?}");
    assert_eq!(game.fracture_row(), 0, "the first card first");
    // Down twice walks to BACK; Fire there returns to BANK and DIVE,
    // the cursor on DIVE and armed again.
    key(&mut game, Key::Down);
    key(&mut game, Key::Down);
    assert_eq!(game.fracture_row(), 2);
    key(&mut game, Key::Fire);
    assert!(!game.fracture_step());
    assert_eq!(game.gate_cursor, 1);
    assert!(!game.gate_armed());
    game.steps += GATE_ARM_STEPS;
    // DIVE again, then Right and Fire take the second card.
    key(&mut game, Key::Fire);
    game.steps += GATE_ARM_STEPS;
    key(&mut game, Key::Right);
    assert_eq!(game.fracture_row(), 1);
    key(&mut game, Key::Left);
    key(&mut game, Key::Up);
    assert_eq!(game.fracture_row(), 2, "Up from the first wraps to BACK");
    key(&mut game, Key::Up);
    key(&mut game, Key::Fire);
    assert_eq!(game.field.fractures.rank(cards[1]), 1, "the second card");
    assert_eq!(game.field.fractures.taken(), 1);
    assert!(matches!(game.field.leg, Leg::Clear(_)), "dived");
    assert_eq!(game.gate_cursor, 0);
}

#[test]
fn a_mashed_fire_never_takes_a_card_before_the_step_arms() {
    let mut game = armed_gate(4);
    key(&mut game, Key::Right);
    for _ in 0..GATE_ARM_STEPS {
        key(&mut game, Key::Fire);
        game.steps += 1;
    }
    assert!(game.fracture_step());
    assert_eq!(game.field.fractures.taken(), 0);
    assert_eq!(game.field.leg, Leg::Gate);
}

#[test]
fn a_tap_takes_a_card_once_armed_and_bank_stays_the_way_out() {
    for layout in [portrait(), landscape()] {
        let mut game = armed_gate(4);
        tap_field(&mut game, &layout, lanes::choice_card(1));
        assert!(game.fracture_step());
        // The DIVE tap's twin lands on a card: nothing yet.
        tap_field(&mut game, &layout, lanes::fracture_card(0));
        assert_eq!(game.field.fractures.taken(), 0);
        game.steps += GATE_ARM_STEPS;
        // BACK, then BANK ends the run as a clear.
        tap_field(&mut game, &layout, lanes::back_row());
        assert!(!game.fracture_step());
        game.steps += GATE_ARM_STEPS;
        tap_field(&mut game, &layout, lanes::choice_card(0));
        assert!(game.field.banked.is_some(), "banked");
        assert_eq!(game.field.fractures.taken(), 0);

        let mut game = fracture_gate(&[]);
        let cards = game.fracture_offer();
        tap_field(&mut game, &layout, lanes::fracture_card(1));
        assert_eq!(game.field.fractures.rank(cards[1]), 1);
        assert_eq!(game.field.fractures.taken(), 1);
        assert!(matches!(game.field.leg, Leg::Clear(_)));
    }
}

#[test]
fn before_gate_four_dive_dives_at_once() {
    // No card is on offer before gate 4: DIVE flies on with no third
    // step, by key and by tap.
    for number in [1, 2, 3] {
        let mut game = armed_gate(number);
        key(&mut game, Key::Right);
        key(&mut game, Key::Fire);
        assert!(matches!(game.field.leg, Leg::Clear(_)), "gate {number}");
        for layout in [portrait(), landscape()] {
            let mut game = armed_gate(number);
            tap_field(&mut game, &layout, lanes::choice_card(1));
            assert!(matches!(game.field.leg, Leg::Clear(_)), "gate {number}");
        }
    }
}

#[test]
fn the_real_core_offers_cards_from_gate_four() {
    for number in 1..=8 {
        let game = armed_gate(number);
        let cards = game.field.fracture_cards();
        assert_eq!(game.fracture_offer(), cards);
        if number < skyfire_core::FRACTURE_GATE {
            assert!(cards.is_empty(), "gate {number}");
        } else {
            assert_eq!(cards.len(), skyfire_core::fracture::FRACTURE_CARDS);
            assert_ne!(cards[0], cards[1], "gate {number}");
        }
    }
    // With every fracture at its top rank DIVE needs no card: no step.
    let mut game = armed_gate(4);
    game.field.fractures = holding(&Fracture::ALL.map(|f| (f, f.max_rank())));
    assert!(game.fracture_offer().is_empty());
    key(&mut game, Key::Right);
    key(&mut game, Key::Fire);
    assert!(!game.fracture_step());
    assert!(matches!(game.field.leg, Leg::Clear(_)));
}

#[test]
fn fracture_cards_and_back_are_thumb_sized_and_apart() {
    for layout in [portrait(), landscape()] {
        let k = css(&layout);
        let panel = lanes::panel();
        let (a, b, back) = (
            lanes::fracture_card(0),
            lanes::fracture_card(1),
            lanes::back_row(),
        );
        for rect in [a, b, back] {
            assert!(within(panel, rect), "{rect:?}");
            assert!(rect.w as f32 * k >= 48.0, "{rect:?} at {k}");
            assert!(rect.h as f32 * k >= 48.0, "{rect:?} at {k}");
        }
        assert!((b.y - (a.y + a.h)) as f32 * k >= 8.0);
        assert!((back.y - (b.y + b.h)) as f32 * k >= 8.0 * 2.0);
    }
}

#[test]
fn the_fracture_step_reads_whole_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let panel = lanes::on_canvas(lanes::panel(), &layout);
        for deal in deals() {
            for held in [
                vec![],
                vec![(Fracture::Crowded, 2), (Fracture::HeavySky, 2)],
            ] {
                let game = dealt(&deal, &held);
                let log = drawn(&game, &layout);
                assert!(said(&log, FRACTURE_CALL).is_some());
                assert!(said(&log, BACK_WORDS).is_some());
                for (i, f) in game.fracture_offer().iter().enumerate() {
                    let card = lanes::on_canvas(lanes::fracture_card(i), &layout);
                    let name = said(&log, f.name()).expect("its name");
                    assert_eq!(name.size, draw::Size::Scale(2), "{}", f.name());
                    assert!(within(card, name.rect), "{deal:?}");
                    let rank = game.fracture_rank_next(*f);
                    let about = said(&log, f.about(rank)).expect("what it does");
                    assert!(within(card, about.rect), "{}", f.about(rank));
                    assert!(!overlap(name.rect, about.rect));
                }
                // Every line on the panel inside it, none over another.
                let lines: Vec<_> = log.said.iter().filter(|l| overlap(l.rect, panel)).collect();
                for (i, a) in lines.iter().enumerate() {
                    assert!(within(panel, a.rect), "{} {:?}", a.text, a.rect);
                    for b in &lines[i + 1..] {
                        assert!(!overlap(a.rect, b.rect), "{} over {}", a.text, b.text);
                    }
                }
            }
        }
    }
}

#[test]
fn a_card_shows_the_rank_it_comes_at() {
    let game = dealt(
        &[Fracture::Crowded, Fracture::ThinHull],
        &[(Fracture::Crowded, 2)],
    );
    assert_eq!(game.fracture_rank_next(Fracture::Crowded), 3);
    assert_eq!(game.fracture_rank_next(Fracture::ThinHull), 1);
    let log = drawn(&game, &portrait());
    assert!(said(&log, "III").is_some());
    assert!(said(&log, "I").is_some());
}

#[test]
fn the_dive_card_names_the_next_zone_and_its_boss() {
    for layout in [portrait(), landscape()] {
        for number in 1..=12 {
            let game = armed_gate(number);
            // From gate 4 a dive takes a card: the card shows the
            // multiplier with it, and the foot says so.
            let fractured = number >= skyfire_core::FRACTURE_GATE;
            let (_, boss) = game.field.next_zone_boss();
            let log = drawn(&game, &layout);
            let card = lanes::on_canvas(lanes::choice_card(1), &layout);
            let foot = if fractured {
                DIVE_FRACTURE
            } else {
                DIVE_WORDS[1]
            };
            for text in [
                DIVE_WORDS[0].to_string(),
                format!("ZONE {}", number + 1),
                game.field.dive_label(fractured),
                DIVE_BOSS.to_string(),
                boss.to_string(),
                foot.to_string(),
            ] {
                let inside = log
                    .said
                    .iter()
                    .any(|l| l.text == text && within(card, l.rect));
                assert!(inside, "gate {number}: {text}");
            }
            if fractured {
                assert!(said(&log, DIVE_WORDS[1]).is_none());
            }
            // The card's lines keep apart.
            let lines: Vec<_> = log.said.iter().filter(|l| within(card, l.rect)).collect();
            for (i, a) in lines.iter().enumerate() {
                for b in &lines[i + 1..] {
                    assert!(!overlap(a.rect, b.rect), "{} over {}", a.text, b.text);
                }
            }
        }
    }
}

#[test]
fn legs_count_down_to_the_next_rung() {
    // At gate 3 the next zone's leg A is four legs from OUTER DARK; at
    // gate 4 (a rung) eight from THE SEAM.
    assert_eq!(legs_to_rung(4, 1), (4, Rung::OuterDark));
    assert_eq!(legs_to_rung(5, 1), (8, Rung::Seam));
    assert_eq!(legs_to_rung(5, 3), (6, Rung::Seam));
    assert_eq!(legs_to_rung(6, 4), (1, Rung::Seam));
    assert_eq!(legs_to_rung(1, 1), (8, Rung::FirstLight));
    assert_eq!(legs_line(1, Rung::OuterDark), "1 LEG TO OUTER DARK");
    assert_eq!(legs_line(8, Rung::Seam), "8 LEGS TO THE SEAM");
}

#[test]
fn the_gate_and_game_over_say_how_far_the_next_rung_is() {
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        for number in 1..=13 {
            let log = drawn(&armed_gate(number), &layout);
            let (legs, rung) = legs_to_rung(number + 1, 1);
            let line = said(&log, &legs_line(legs, rung)).expect("the goal line");
            assert!(within(area, line.rect), "gate {number}");
        }
        for stage in [3, 15, 19, 30] {
            let game = over_with(stage, 812_300, 900_000);
            let (legs, rung) = legs_to_rung(game.field.zone(), game.field.zone_leg());
            let mut text = legs_line(legs, rung);
            if text.len() > draw::SUMMARY_CHARS {
                text = format!("{legs} TO {}", rung.label());
            }
            assert!(
                game.summary_page(0).iter().any(|(l, _)| *l == text),
                "{text}"
            );
            let log = drawn(&game, &layout);
            let line = said(&log, &text).expect("drawn");
            assert!(within(game.summary_rect(area), line.rect));
        }
    }
}

#[test]
fn the_depth_box_shows_zone_and_multiplier_big_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let upright = layout.size.0 < layout.size.1;
        let rect = layout
            .stat_boxes
            .iter()
            .find(|&&(name, _)| name == DEPTH_BOX)
            .unwrap()
            .1;
        for held in [
            vec![],
            vec![(Fracture::ThinHull, 1)],
            vec![
                (Fracture::Crowded, 3),
                (Fracture::HeavySky, 2),
                (Fracture::SecondWind, 1),
                (Fracture::ThinHull, 1),
            ],
        ] {
            let mut game = deep(5, 3);
            game.field.fractures = holding(&held);
            let log = drawn(&game, &layout);
            let mul = log
                .said
                .iter()
                .find(|l| l.text == game.field.multiplier_label() && within(rect, l.rect))
                .expect("multiplier");
            assert_eq!(mul.size, draw::Size::Scale(2));
            if upright {
                let zone = said(&log, "5-C").expect("zone and leg");
                assert_eq!(zone.size, draw::Size::Scale(2));
                assert!(within(rect, zone.rect));
                assert!(!overlap(zone.rect, mul.rect));
            }
            // Every fracture's sigil, at its rank, inside the box and
            // clear of the numbers and of each other.
            assert_eq!(log.marks.len(), held.len());
            for &(f, rank) in &held {
                let &(_, shown, mark) = log
                    .marks
                    .iter()
                    .find(|m| m.0 == f)
                    .unwrap_or_else(|| panic!("{f:?}"));
                assert_eq!(shown, rank, "{f:?}");
                assert!(within(rect, mark), "{f:?} {mark:?}");
                assert!(!overlap(mark, mul.rect), "{f:?}");
                assert!(mark.h <= FRACTURE_MARK);
            }
            for (i, a) in log.marks.iter().enumerate() {
                for b in &log.marks[i + 1..] {
                    assert!(!overlap(a.2, b.2), "{:?} over {:?}", a.0, b.0);
                }
            }
        }
    }
}

#[test]
fn the_depth_layouts_fit_without_overlaps() {
    for layout in [portrait(), landscape()] {
        let canvas = Rect::new(0, 0, layout.size.0, layout.size.1);
        let mut rects: Vec<Rect> = layout.stat_boxes.iter().map(|&(_, r)| r).collect();
        rects.extend(layout.buttons.iter().map(|b| b.rect));
        rects.push(layout.field_rect());
        for (i, &a) in rects.iter().enumerate() {
            assert!(within(canvas, a), "{a:?}");
            for &b in &rects[i + 1..] {
                assert!(!overlap(a, b), "{a:?} {b:?}");
            }
        }
        // Upright, a phone 390 CSS px wide keeps today's scale.
        if layout.size.0 < layout.size.1 {
            assert!(844.0 / layout.size.1 as f32 >= 390.0 / layout.size.0 as f32);
        }
    }
}

#[test]
fn without_a_depth_box_the_score_title_keeps_the_multiplier() {
    for mut layout in [portrait(), landscape()] {
        layout.stat_boxes.retain(|&(name, _)| name != DEPTH_BOX);
        let mut game = deep(5, 3);
        game.field.fractures = holding(&[(Fracture::Crowded, 1)]);
        let log = drawn(&game, &layout);
        assert!(said(&log, &game.field.multiplier_label()).is_some());
    }
}

#[test]
fn the_fracture_step_cursor_survives_a_pause() {
    let mut game = fracture_gate(&[]);
    key(&mut game, Key::Down);
    key(&mut game, Key::Pause);
    key(&mut game, Key::Pause);
    assert!(game.fracture_step());
    assert_eq!(game.gate_cursor, FRACTURE_STEP + 1);
}

/// Round sixteen's screens in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (as `screenshots`).
#[test]
fn round16_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        shot(&deep(1, 1), "play-z1");
        shot(&deep(5, 3), "play-z5");
        shot(&at_gate(4), "gate4-boons");
        shot(&armed_gate(3), "gate3-dive");
        let mut paused = deep(5, 3);
        key(&mut paused, Key::Pause);
        shot(&paused, "paused-z5");
        shot(&over_with(19, 812_300, 900_000), "over-z5");
        let held = [
            (Fracture::Crowded, 2),
            (Fracture::SecondWind, 1),
            (Fracture::ThinHull, 1),
        ];
        let mut dive = armed_gate(4);
        dive.field.fractures = holding(&held);
        shot(&dive, "gate4-dive");
        let mut play = deep(7, 2);
        play.field.fractures = holding(&held);
        shot(&play, "play-z7-fractures");
        shot(&fracture_gate(&held), "gate4-fracture");
        let mut back = fracture_gate(&[]);
        key(&mut back, Key::Down);
        key(&mut back, Key::Down);
        shot(&back, "gate4-fracture-back");
        shot(&dealt(&[Fracture::HeavySky], &held), "gate4-fracture-one");
    }
}

// Phase 2: the long boss's plate, callouts and tally (2.2).

/// A fight in zone `zone`, leg `leg`, its boss at its height.
fn boss_fight(zone: u32, leg: u32) -> Game {
    let mut game = deep(zone, leg);
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = skyfire_core::BOSS_Y;
    boss.sway = 1;
    game
}

/// A zone boss's plate at phase `phase` of three, `left` steps on its
/// clock, set by hand (to draw any attack and clock; the real core's
/// fights are [`into_phase`] and [`run_clock`]).
fn three_phases(phase: u8, attack: &'static str, left: u32, breaking: bool) -> plate::Plate {
    plate::Plate {
        name: "ZONE BOSS",
        hp: (130, 240),
        clock: Some(left),
        warden: false,
        row: plate::Row::Phase {
            phase,
            phases: 3,
            attack,
            breaking,
        },
        champion: None,
    }
}

/// Fire held, nothing else.
const FIRE: Held = Held {
    fire: true,
    ..NOTHING
};

/// Fire at the zone boss of `game` (in play, at its height) with its hit
/// points just over its line until it crosses into phase `phase`: a
/// real phase cleared with no hit.
fn into_phase(game: &mut Game, phase: u8) {
    for _ in 0..600 {
        let boss = game.field.boss.as_mut().expect("a boss");
        if boss.phase >= phase {
            return;
        }
        boss.hp = boss.phase_line() + 1;
        game.field.ship.x = boss.x;
        game.step(FIRE);
    }
    panic!("no phase {phase}");
}

/// Step `game` with no input until its boss's phase clock shows `left`.
fn run_clock(game: &mut Game, left: u32) {
    for _ in 0..2_000 {
        if game.field.boss.unwrap().phase_left() == Some(left) {
            return;
        }
        game.step(NOTHING);
    }
    panic!("the clock never showed {left}");
}

/// Hold fire on `game`'s boss for `steps` steps, its hit points kept
/// mid-phase: a fight with its part flashing.
fn under_fire(game: &mut Game, steps: u32) {
    for _ in 0..steps {
        let boss = game.field.boss.as_mut().expect("a boss");
        let (high, low) = (boss.max_hp - boss.phase_line(), boss.phase_line());
        boss.hp = low + high.min(boss.max_hp / 3) / 2;
        game.field.ship.x = boss.x;
        game.step(FIRE);
    }
}

/// What `plate` draws on `layout`'s field at `step`.
fn plate_drawn(plate: &plate::Plate, layout: &Layout, step: u64) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let area = layout.field_rect();
    draw::log::record(|| plate::draw_plate(&mut canvas, area, plate, step))
}

/// The plate's band on the field: its top to [`plate::PLATE_FOOT`].
fn plate_band(layout: &Layout) -> Rect {
    let area = layout.field_rect();
    Rect::new(area.x, area.y, area.w, plate::PLATE_FOOT + 1)
}

#[test]
fn the_phase_plate_names_phase_attack_and_clock_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let band = plate_band(&layout);
        // Every attack, and the widest clock.
        for attack in ["FAN", "STREAM", "RING", "SWEEP", "DARTS"] {
            let log = plate_drawn(&three_phases(2, attack, 599 * 60, false), &layout, 0);
            let phase = said(&log, plate::PHASE_WORD).expect("PHASE");
            let count = said(&log, "2/3").expect("2/3");
            let call = said(&log, attack).expect("attack");
            let clock = said(&log, "9:59").expect("clock");
            let name = said(&log, "ZONE BOSS").expect("name");
            assert_eq!(count.size, draw::Size::Scale(2));
            assert_eq!(call.size, draw::Size::Scale(2));
            assert_eq!(clock.size, draw::Size::Scale(2));
            let words = [phase, count, call, clock, name];
            for (i, a) in words.iter().enumerate() {
                assert!(within(band, a.rect), "{} {:?}", a.text, a.rect);
                for b in &words[i + 1..] {
                    assert!(!overlap(a.rect, b.rect), "{} over {}", a.text, b.text);
                }
            }
            // The bar ends before the clock.
            let (_, right) = plate::bar_span(&three_phases(2, attack, 60, false), 240);
            assert!(layout.field_rect().x + right + 4 <= clock.rect.x);
            // Glance sizes on a phone: values at least 10 CSS px, the
            // small word at least 8.
            let px = css(&layout);
            assert!(7.0 * 2.0 * px >= 10.0, "{px}");
            assert!(7.0 * px >= 8.0, "{px}");
        }
    }
}

#[test]
fn the_phase_row_turns_gold_through_a_break() {
    let layout = portrait();
    let log = plate_drawn(&three_phases(3, "RING", 900, true), &layout, 0);
    assert_eq!(said(&log, "3/3").unwrap().color, GOLD);
    assert_eq!(said(&log, "RING").unwrap().color, GOLD);
    let log = plate_drawn(&three_phases(3, "RING", 900, false), &layout, 0);
    assert_eq!(said(&log, "3/3").unwrap().color, WHITE);
    assert_eq!(said(&log, "RING").unwrap().color, master::SALMON);
}

#[test]
fn the_clock_reads_in_seconds_and_blinks_red_under_five() {
    assert_eq!(plate::clock_text(900), "0:15");
    assert_eq!(plate::clock_text(1), "0:01");
    assert_eq!(plate::clock_text(3_000), "0:50");
    assert_eq!(plate::clock_text(3_600), "1:00");
    assert_eq!(plate::clock_color(plate::CLOCK_LOW, 0), Some(WHITE));
    // Under five seconds: red, on and off, under three blinks a second.
    let low = plate::CLOCK_LOW - 1;
    let shown: Vec<bool> = (0..60)
        .map(|s| plate::clock_color(low, s).is_some())
        .collect();
    assert!(
        shown
            .iter()
            .all(|_| plate::clock_color(low, 0) == Some(master::SCARLET))
    );
    let onsets = shown.windows(2).filter(|w| !w[0] && w[1]).count();
    assert!(
        (1..=3).contains(&(onsets + usize::from(shown[0]))),
        "{onsets}"
    );
}

#[test]
fn a_zone_boss_plate_comes_from_the_boss() {
    // Leg D: the zone boss, three phases, each with its clock.
    let mut game = boss_fight(3, 4);
    let plate = game.boss_plate().unwrap();
    assert_eq!(plate.name, "ZONE BOSS");
    assert!(!plate.warden);
    let boss = game.field.boss.unwrap();
    assert_eq!(plate.clock, boss.phase_left());
    assert!(plate.clock.is_some());
    let phase = |breaking| plate::Row::Phase {
        phase: boss.phase,
        phases: 3,
        attack: boss.phase_attack().name(),
        breaking,
    };
    assert_eq!(plate.row, phase(false));
    // Into phase 2: its break shows the next attack in gold, no clock.
    into_phase(&mut game, 2);
    let boss = game.field.boss.unwrap();
    assert!(boss.breaking > 0);
    let plate = game.boss_plate().unwrap();
    assert_eq!(plate.clock, None);
    assert_eq!(
        plate.row,
        plate::Row::Phase {
            phase: 2,
            phases: 3,
            attack: boss.phase_attack().name(),
            breaking: true,
        }
    );
    // Its clock starts once the break is over.
    run_clock(&mut game, skyfire_core::PHASE_STEPS);
    let plate = game.boss_plate().unwrap();
    assert!(matches!(
        plate.row,
        plate::Row::Phase {
            phase: 2,
            breaking: false,
            ..
        }
    ));
}

#[test]
fn a_real_clean_phase_pops_no_hit_through_the_update() {
    // One drain of `Field::take_phases` feeds the callouts.
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(3, 4);
        into_phase(&mut game, 2);
        assert_eq!(game.banners.phase_pops.len(), 1);
        let end = game.banners.phase_pops[0].end;
        assert!(end.no_hit && end.bonus > 0, "{end:?}");
        let log = drawn(&game, &layout);
        let word = said(&log, plate::NO_HIT_WORD).expect("NO-HIT");
        assert!(within(layout.field_rect(), word.rect));
        assert!(said(&log, &format!("+{}", end.bonus)).is_some());
    }
    // A banner up at once (the bonus can bring EXTRA SHIP): the callout
    // stands under its band, never across it.
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(3, 4);
        for _ in 0..40 {
            game.step(NOTHING);
        }
        into_phase(&mut game, 2);
        let pop = game.banners.phase_pops.last().expect("the callout");
        let bonus = format!("+{}", pop.end.bonus);
        for text in ["EXTRA SHIP", "ESCAPED"] {
            put_banner(&mut game, text, 30);
            let log = drawn(&game, &layout);
            let band = *log.bands.last().expect("a band");
            for word in [plate::NO_HIT_WORD, bonus.as_str()] {
                let word = said(&log, word).expect("the callout").rect;
                assert!(!overlap(band, word), "{text}: {word:?} {band:?}");
                assert!(within(layout.field_rect(), word));
            }
        }
    }
    // A phase whose clock runs out pops TIME UP.
    let mut game = boss_fight(3, 4);
    run_clock(&mut game, 0);
    game.step(NOTHING);
    let pop = game.banners.phase_pops.last().expect("a callout");
    assert!(pop.end.timed_out && !pop.end.no_hit);
    assert_eq!(game.field.boss.unwrap().phase, 2);
}

#[test]
fn a_warden_has_a_smaller_plate_with_its_escape_clock() {
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(2, 1);
        game.field.boss.as_mut().unwrap().warden = Some(skyfire_core::Warden::Skiff);
        let plate = game.boss_plate().unwrap();
        assert!(plate.warden);
        assert_eq!(plate.name, plate::WARDEN_WORD);
        assert_eq!(plate.row, plate::Row::Empty);
        assert_eq!(plate.clock, game.field.boss_steps_left());
        let log = drawn(&game, &layout);
        let name = said(&log, plate::WARDEN_WORD).expect("WARDEN");
        let band = plate_band(&layout);
        assert!(within(band, name.rect));
        let clock = plate::clock_text(plate.clock.unwrap());
        let clock = said(&log, &clock).expect("clock");
        assert!(within(band, clock.rect));
        assert!(said(&log, plate::PHASE_WORD).is_none());
        // Its bar is clearly shorter than a zone boss's.
        let (l, r) = plate::bar_span(&plate, 240);
        let (zl, zr) = plate::bar_span(&three_phases(1, "FAN", 900, false), 240);
        assert!((r - l) + 40 <= zr - zl, "{} {}", r - l, zr - zl);
        assert!(l + (r - l) + 4 <= clock.rect.x - layout.field_rect().x);
    }
}

#[test]
fn an_escaping_boss_says_escaping_on_its_plate() {
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(4, 4);
        game.field.boss.as_mut().unwrap().leaving = true;
        let plate = game.boss_plate().unwrap();
        assert_eq!(plate.row, plate::Row::Escaping);
        assert_eq!(plate.clock, None);
        let log = drawn(&game, &layout);
        let word = said(&log, plate::ESCAPING_WORD).expect("ESCAPING");
        assert_eq!(word.color, master::SCARLET);
        assert_eq!(word.size, draw::Size::Scale(2));
        assert!(within(plate_band(&layout), word.rect));
    }
}

#[test]
fn the_escaped_banner_says_what_was_lost() {
    // Decision 4: a zone boss that times out leaves nothing; a warden
    // leaves its pod, no points.
    let mut zone_boss = deep(3, 4);
    zone_boss.steps = 1_000;
    zone_boss.field.leg = Leg::Salvage;
    assert_eq!(
        zone_boss.second_line("ESCAPED", None),
        Some(plate::ESCAPED_ZONE_BOSS)
    );
    let mut warden = deep(3, 2);
    warden.field.leg = Leg::Salvage;
    assert_eq!(
        warden.second_line("ESCAPED", None),
        Some(plate::ESCAPED_WARDEN)
    );
    for layout in [portrait(), landscape()] {
        put_banner(&mut zone_boss, "ESCAPED", 30);
        let log = drawn(&zone_boss, &layout);
        let line = said(&log, plate::ESCAPED_ZONE_BOSS).expect("second line");
        assert!(within(layout.field_rect(), line.rect));
        assert_eq!(line.size, draw::Size::Scale(2));
    }
}

/// A phase end at the boss.
fn phase_end(phase: u8, no_hit: bool, timed_out: bool, bonus: u64) -> skyfire_core::PhaseEnd {
    skyfire_core::PhaseEnd {
        phase,
        timed_out,
        no_hit,
        bonus,
        x: 120.0,
        y: skyfire_core::BOSS_Y,
    }
}

#[test]
fn a_clean_phase_pops_no_hit_and_its_bonus_at_the_boss() {
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(3, 4);
        let step = game.steps;
        game.banners
            .phase_ended(&[phase_end(1, true, false, 2_000)], step);
        let log = drawn(&game, &layout);
        let word = said(&log, plate::NO_HIT_WORD).expect("NO-HIT");
        let bonus = said(&log, "+2000").expect("bonus");
        assert_eq!(word.color, GOLD);
        assert_eq!(word.size, draw::Size::Scale(2));
        assert!(word.outlined && bonus.outlined);
        // On the field, under the plate, and clear of each other.
        let field = layout.field_rect();
        let band = plate_band(&layout);
        for w in [word, bonus] {
            assert!(within(field, w.rect), "{:?}", w.rect);
            assert!(!overlap(band, w.rect), "{:?}", w.rect);
        }
        assert!(!overlap(word.rect, bonus.rect));
        // Gone after its time.
        game.steps += plate::PHASE_POP_STEPS;
        let log = drawn(&game, &layout);
        assert!(said(&log, plate::NO_HIT_WORD).is_none());
    }
}

#[test]
fn a_timed_out_phase_pops_time_up_and_a_plain_one_nothing() {
    let layout = portrait();
    let mut game = boss_fight(3, 4);
    let step = game.steps;
    game.banners.phase_ended(
        &[phase_end(1, false, true, 0), phase_end(2, false, false, 0)],
        step,
    );
    assert_eq!(game.banners.phase_pops.len(), 1);
    let log = drawn(&game, &layout);
    let word = said(&log, plate::TIME_UP_WORD).expect("TIME UP");
    assert_eq!(word.color, master::SALMON);
    assert!(said(&log, plate::NO_HIT_WORD).is_none());
    // Old callouts go as new ones come; a restart clears them.
    game.banners.phase_ended(&[], step + plate::PHASE_POP_STEPS);
    assert!(game.banners.phase_pops.is_empty());
    game.banners
        .phase_ended(&[phase_end(1, true, false, 1_000)], step);
    game.banners.clear();
    assert!(game.banners.phase_pops.is_empty());
}

#[test]
fn a_callout_by_the_wall_stays_whole_on_the_field() {
    for layout in [portrait(), landscape()] {
        for x in [0.0, 240.0] {
            let mut game = boss_fight(3, 4);
            let step = game.steps;
            let mut end = phase_end(2, true, false, 3_000);
            end.x = x;
            end.y = 0.0;
            game.banners.phase_ended(&[end], step);
            let log = drawn(&game, &layout);
            let field = layout.field_rect();
            for text in [plate::NO_HIT_WORD, "+3000"] {
                let w = said(&log, text).expect(text);
                assert!(within(field, w.rect), "{text} {:?}", w.rect);
                assert!(!overlap(plate_band(&layout), w.rect), "{text}");
            }
        }
    }
}

#[test]
fn a_warden_warning_is_a_smaller_banner_and_a_boss_warning_is_not() {
    for layout in [portrait(), landscape()] {
        let field = layout.field_rect();
        // Leg B: a warden comes.
        let mut warden = deep(2, 2);
        warden.steps = 1_000;
        warden.field.leg = Leg::Warning(100);
        put_banner(&mut warden, "WARNING", 40);
        assert!(warden.warden_coming());
        let log = drawn(&warden, &layout);
        assert!(said(&log, plate::WARDEN_WORD).is_some());
        assert!(said(&log, "WARNING").is_none());
        let band = *log.bands.last().expect("band");
        assert!(band.w <= plate::WARDEN_BAND_W, "{band:?}");
        assert!(within(field, band));
        // Leg D: the zone boss, the full plate.
        let mut boss = deep(2, 4);
        boss.steps = 1_000;
        boss.field.leg = Leg::Warning(100);
        put_banner(&mut boss, "WARNING", 40);
        assert!(!boss.warden_coming());
        let log = drawn(&boss, &layout);
        assert!(said(&log, "WARNING").is_some());
        let band = *log.bands.last().expect("band");
        assert_eq!(band.w, field.w);
    }
}

#[test]
fn the_tally_shows_no_hit_phases_and_no_time_bonus() {
    for (sector, of) in [(4, 3), (6, 1)] {
        let mut game = deep(2, 4);
        game.steps = 1_000;
        let tally = skyfire_core::Tally {
            sector,
            boss: 5_000,
            no_miss: 1_000,
            phases_clean: 1,
            phase_bonus: 2_000,
            ..Default::default()
        };
        game.tally = Some((tally, game.steps.saturating_sub(TALLY_STEPS), None));
        game.field.leg = Leg::Salvage;
        let rows = game.tally_rows();
        let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        let want = format!("{} 1/{of}", plate::NO_HIT_WORD);
        let row = rows.iter().find(|r| r.0 == want).expect("NO-HIT row");
        assert_eq!(row.1, "2000");
        assert!(!names.iter().any(|n| n.contains("TIME")), "{names:?}");
        for layout in [portrait(), landscape()] {
            let rect = Game::tally_rect(layout.field_rect(), rows.len());
            let log = drawn(&game, &layout);
            let shown = said(&log, &want).expect("drawn");
            assert!(within(rect, shown.rect));
            assert_eq!(shown.size, draw::Size::Scale(2));
        }
    }
}

// Phase 2's fixes from the phase 1 merge.

#[test]
fn the_gate_help_clears_the_panel_frame_in_both_layouts() {
    let held = [(Fracture::Crowded, 2), (Fracture::ThinHull, 1)];
    let mut deep_gate = armed_gate(4);
    deep_gate.field.fractures = holding(&held);
    for layout in [portrait(), landscape()] {
        let panel = lanes::on_canvas(lanes::panel(), &layout);
        // Inside the panel's inner (blue) frame line, with a row spare.
        let inner = Rect::new(panel.x + 4, panel.y + 4, panel.w - 8, panel.h - 8);
        for game in [&at_gate(4), &armed_gate(3), &deep_gate] {
            let log = drawn(game, &layout);
            let help = said(&log, GATE_HELP).expect("help");
            assert!(within(inner, help.rect), "{:?} in {inner:?}", help.rect);
            for line in log.said.iter().filter(|l| l.text != GATE_HELP) {
                if within(panel, line.rect) {
                    assert!(!overlap(help.rect, line.rect), "{}", line.text);
                }
            }
        }
    }
    // The stakes clear the cards and each other.
    let card = lanes::choice_card(0);
    assert!(lanes::STAKES_Y[0] - 7 > card.y + card.h);
    for pair in lanes::STAKES_Y.windows(2) {
        assert!(pair[1] - pair[0] >= 15);
    }
    const {
        assert!(lanes::NEXT_RUNG_Y - 3 > lanes::STAKES_Y[2] + 7);
        assert!(lanes::HELP_Y - 7 > lanes::NEXT_RUNG_Y + 4);
    }
}

#[test]
fn the_sideways_depth_box_spaces_its_multiplier_and_sigils() {
    let layout = landscape();
    let rect = layout
        .stat_boxes
        .iter()
        .find(|&&(name, _)| name == DEPTH_BOX)
        .unwrap()
        .1;
    let (top, foot) = draw::depth_room(rect);
    let held = [
        (Fracture::Crowded, 3),
        (Fracture::HeavySky, 2),
        (Fracture::SecondWind, 1),
        (Fracture::ThinHull, 1),
    ];
    for n in 0..=held.len() {
        let mut game = deep(5, 3);
        game.field.fractures = holding(&held[..n]);
        let log = drawn(&game, &layout);
        let mul = log
            .said
            .iter()
            .find(|l| l.text == game.field.multiplier_label() && within(rect, l.rect))
            .expect("multiplier");
        let above = mul.rect.y - top;
        assert!(above >= 3, "{above}");
        if n == 0 {
            let below = foot - (mul.rect.y + mul.rect.h);
            assert!((above - below).abs() <= 1, "{above} {below}");
            continue;
        }
        for &(_, _, mark) in &log.marks {
            let between = mark.y - (mul.rect.y + mul.rect.h);
            let below = foot - (mark.y + mark.h);
            assert!(between >= 3, "{between}");
            assert!(below >= 3, "{below}");
            assert!((above - below).abs() <= 1, "{above} {below}");
        }
    }
}

#[test]
fn the_upright_hangar_fills_its_canvas() {
    let layout = portrait();
    let hangar = &layout.hangar;
    let (w, h) = layout.size;
    // The rail band runs to the canvas's foot: no empty rows under it.
    assert_eq!(hangar.band.y + hangar.band.h, h);
    assert_eq!(hangar.band.w, w);
    // LAUNCH is at least 44 px tall on the canvas (about 70 CSS px).
    assert!(hangar.launch.h >= 44);
    assert!(within(hangar.band, hangar.launch));
    // The call under it ends above the foot, the bays and the chip
    // stack without touching.
    assert!(hangar.call.1 + 8 < h - 8);
    assert!(hangar.launch.y + hangar.launch.h + 4 <= hangar.call.1 - 8);
    let last = hangar.bays[5];
    assert!(last.y + last.h < hangar.chip.y);
    assert!(hangar.chip.y + hangar.chip.h < hangar.best_at.1 - 7);
    assert!(hangar.best_at.1 + 7 < hangar.band.y);
    // The panels' BACK and its action sit low, in the thumb's reach,
    // under their content.
    let panel = &hangar.panel;
    assert!(panel.back.y + panel.back.h <= h - 8);
    assert!(panel.back.y + panel.back.h >= h - 16);
    assert!(panel.content.y + panel.content.h <= panel.pips_y);
    assert!(panel.pips_y < panel.back.y);
}

/// Round sixteen phase 2's screens in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder.
#[test]
fn round16_phase2_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p2") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        // The real core's fights: a phase 2 under fire (its part
        // flashing), the break into phase 3, a clock under 5 s, NO-HIT
        // and TIME UP.
        let phase2 = || {
            let mut zone = boss_fight(3, 4);
            into_phase(&mut zone, 2);
            run_clock(&mut zone, 760);
            zone.banners.live = None;
            zone
        };
        let mut busy = phase2();
        under_fire(&mut busy, 36);
        shot(&busy, "boss-phase2");
        // A hit the cap left whole, on the flash's beat: its part lights.
        let mut fire = phase2();
        for _ in 0..200 {
            let boss = fire.field.boss.unwrap();
            let beat = fire.steps % boss_art::PART_FLASH_GAP < boss_art::PART_FLASH_STEPS;
            if beat && boss.flash > 0 && boss.armoured >= boss_art::ARMOUR_STEPS {
                break;
            }
            under_fire(&mut fire, 1);
        }
        shot(&fire, "boss-part-flash");
        let mut armour = phase2();
        for _ in 0..600 {
            if armour.field.boss.unwrap().armoured <= 2 {
                break;
            }
            under_fire(&mut armour, 1);
        }
        shot(&armour, "boss-armour");
        let mut break3 = phase2();
        into_phase(&mut break3, 3);
        for _ in 0..20 {
            break3.step(NOTHING);
        }
        shot(&break3, "boss-break3");
        let mut low = boss_fight(3, 4);
        run_clock(&mut low, 200);
        while plate::clock_color(200, low.steps).is_none() {
            low.steps += 1;
        }
        shot(&low, "boss-clock-low");
        let mut pop = boss_fight(3, 4);
        into_phase(&mut pop, 2);
        for _ in 0..20 {
            pop.step(NOTHING);
        }
        shot(&pop, "boss-no-hit");
        let mut up = boss_fight(3, 4);
        run_clock(&mut up, 0);
        for _ in 0..10 {
            up.step(NOTHING);
        }
        shot(&up, "boss-time-up");
        let mut leaving = boss_fight(3, 4);
        leaving.field.boss.as_mut().unwrap().leaving = true;
        shot(&leaving, "boss-escaping");
        let mut escaped = deep(3, 4);
        escaped.steps = 1_000;
        escaped.field.leg = Leg::Salvage;
        put_banner(&mut escaped, "ESCAPED", 30);
        shot(&escaped, "escaped-zone-boss");
        let mut warden = boss_fight(2, 2);
        assert!(warden.field.boss.unwrap().warden.is_some());
        under_fire(&mut warden, 30);
        shot(&warden, "warden");
        let mut warning = deep(2, 2);
        warning.steps = 1_000;
        warning.field.leg = Leg::Warning(100);
        put_banner(&mut warning, "WARNING", 40);
        shot(&warning, "warden-warning");
        let mut tally = deep(3, 4);
        tally.steps = 1_000;
        tally.field.leg = Leg::Salvage;
        let sheet = skyfire_core::Tally {
            sector: 12,
            boss: 5_000,
            no_miss: 1_000,
            no_bomb: 1_000,
            phases_clean: 2,
            phase_bonus: 5_000,
            chain: 40,
            chain_mul: 3,
            chain_bonus: 4_000,
            ..Default::default()
        };
        tally.tally = Some((sheet, tally.steps.saturating_sub(TALLY_STEPS), None));
        shot(&tally, "tally");
        shot(&armed_gate(3), "gate3-dive");
        let held = [
            (Fracture::Crowded, 2),
            (Fracture::SecondWind, 1),
            (Fracture::ThinHull, 1),
        ];
        let mut dive = armed_gate(4);
        dive.field.fractures = holding(&held);
        shot(&dive, "gate4-dive");
        shot(&at_gate(4), "gate4-boons");
        let mut play = deep(7, 2);
        play.field.fractures = holding(&held);
        shot(&play, "play-z7-fractures");
    }
}

// Phase 3: the way back in (2.3, 2.5, 2.8). The hangar's offer is the
// core's own: a run flown to a gate, its save text read back.

use super::hub::{early, opened, pilot, veteran_pilot};
use crate::game::draw::assist::{
    self as assist_ui, ASSIST_PLATE, DROP_ASK, NEW_RUN, RESUME_CALL, RESUME_COST, SETUP_PLATE,
    SHIELD_ROW, SPEED_ROW, SURE,
};
use crate::game::hangar::Station;
use crate::game::hub::{ASSIST_PAGE, Fresh};
use skyfire_core::{ASSIST_SPEEDS, Assist};

/// 48 CSS px, the target size asked for.
const TARGET_CSS: f32 = 48.0;

/// The save text of a run flown to the gate before zone `zone` (`costs`:
/// dived from it, so resuming costs a ship), made once per kind.
fn save_text(zone: u32, costs: bool) -> String {
    use std::sync::Mutex;
    static MADE: Mutex<Vec<((u32, bool), String)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, text)) = made.iter().find(|(k, _)| *k == (zone, costs)) {
        return text.clone();
    }
    let mut run = super::round16_rules::gate_kept(zone - 1);
    if costs {
        dive_on(&mut run);
    }
    let text = run
        .saves()
        .into_iter()
        .find_map(|(k, v)| (k == RUN_KEY).then_some(v))
        .expect("the run saved");
    made.push(((zone, costs), text.clone()));
    text
}

/// `game` with the run of [`save_text`] read back, as a reopened tab
/// finds it.
fn with_save(mut game: Game, zone: u32, costs: bool) -> Game {
    game.read_run_save(Some(save_text(zone, costs)));
    assert_eq!(game.resume_offer(), Some((zone, costs)));
    game
}

/// A pilot back in the hangar with a run saved for zone `zone`
/// (`costs`: saved in flight, resuming costs a ship).
fn saved(zone: u32, costs: bool) -> Game {
    with_save(early(), zone, costs)
}

/// The saved run flies on: in play, past zone 1, the save still kept.
fn resumed(game: &Game) -> bool {
    game.phase == Phase::Playing && game.field.zone() > 1 && game.saved_run.is_some()
}

/// The saved run is gone: no save kept (a fresh run, if one flies,
/// starts in zone 1).
fn dropped(game: &Game) -> bool {
    game.saved_run.is_none() && game.field.zone() == 1
}

/// A tap at `pos`, a second after the last input (no echo).
fn tap_at(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    game.steps += 60;
    let id = PointerId::Touch(1);
    game.handle(Event::Press { id, pos }, layout);
    game.handle(Event::Release { id }, layout);
}

fn tap_rect(game: &mut Game, layout: &Layout, rect: Rect) {
    tap_at(game, layout, center(rect));
}

/// `rect` in CSS px on a 390 x 844 phone: (w, h).
fn css_size(layout: &Layout, rect: Rect) -> (f32, f32) {
    let k = css(layout);
    (rect.w as f32 * k, rect.h as f32 * k)
}

fn whole_canvas(layout: &Layout) -> Rect {
    Rect::new(0, 0, layout.size.0, layout.size.1)
}

#[test]
fn a_saved_run_shows_resume_with_its_zone_and_cost_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let canvas = whole_canvas(&layout);
        let wall = &layout.hangar;
        let log = drawn(&saved(4, true), &layout);
        let resume = said(&log, "RESUME ZONE 4").expect("RESUME ZONE 4");
        assert!(within(wall.resume, resume.rect), "{:?}", layout.size);
        let new_run = said(&log, NEW_RUN).expect("NEW RUN");
        assert!(within(wall.fresh, new_run.rect));
        let cost = said(&log, RESUME_COST).expect("the ship it costs");
        assert_eq!(cost.color, GOLD);
        assert!(within(canvas, cost.rect) && within(wall.band, cost.rect));
        assert!(!overlap(cost.rect, wall.resume) && !overlap(cost.rect, wall.fresh));
        assert!(
            said(&log, "LAUNCH").is_none(),
            "RESUME takes LAUNCH's place"
        );
        // A save from a gate (not in flight) costs nothing: the call.
        let mut free = saved(12, false);
        free.steps = 0;
        let log = drawn(&free, &layout);
        assert!(said(&log, "RESUME ZONE 12").is_some());
        assert!(said(&log, RESUME_COST).is_none());
        assert!(said(&log, RESUME_CALL).is_some_and(|l| within(canvas, l.rect)));
        // No save: today's rail.
        let log = drawn(&early(), &layout);
        assert!(said(&log, "LAUNCH").is_some());
        assert!(said(&log, NEW_RUN).is_none());
    }
}

#[test]
fn a_run_left_at_a_gate_resumes_from_the_hangar_into_the_same_zone() {
    for layout in [portrait(), landscape()] {
        // Flown to gate 3; the tab closes there, with everything saved.
        let mut flown = super::round16_rules::gate_kept(3);
        let saves = flown.saves();
        // Not reloading: DIVE on into zone 4.
        dive_on(&mut flown);
        assert_eq!(flown.field.zone(), 4);
        // The tab reopens on the hangar: RESUME ZONE 4, free from a gate.
        let mut back = Game::new(false, 77, 0);
        back.load(|k| saves.iter().find(|(s, _)| s == k).map(|(_, v)| v.clone()));
        assert_eq!(back.phase, Phase::Ready);
        assert_eq!(back.resume_offer(), Some((4, false)));
        let log = drawn(&back, &layout);
        let plate = said(&log, &assist_ui::resume_line(4)).expect("RESUME ZONE 4");
        assert!(within(layout.hangar.resume, plate.rect));
        assert!(said(&log, RESUME_COST).is_none());
        // The bays light their news first; then RESUME takes a tap.
        while back.lighting().is_some() {
            back.steps += 1;
        }
        let runs = back.progress.runs;
        tap_rect(&mut back, &layout, layout.hangar.resume);
        assert_eq!((back.phase, back.field.leg), (Phase::Playing, Leg::Gate));
        assert_eq!(back.progress.runs, runs, "a resume is not a new run");
        assert_eq!(back.splits, flown.splits[..back.splits.len()]);
        // The same DIVE lands on the same next zone.
        dive_on(&mut back);
        assert_eq!(back.field.zone(), 4);
        assert_eq!(back.field.stage, flown.field.stage);
        assert_eq!(back.field.map, flown.field.map);
        assert_eq!(back.field.boss_kind(), flown.field.boss_kind());
        assert_eq!(
            (back.field.score, back.field.lives, back.field.bombs),
            (flown.field.score, flown.field.lives, flown.field.bombs)
        );
    }
}

#[test]
fn resume_and_new_run_are_thumb_sized_apart_and_clear_of_the_wall() {
    for layout in [portrait(), landscape()] {
        let wall = &layout.hangar;
        for rect in [wall.resume, wall.fresh] {
            let (w, h) = css_size(&layout, rect);
            assert!(w >= TARGET_CSS && h >= TARGET_CSS, "{rect:?}: {w} x {h}");
            assert!(within(wall.band, rect), "{rect:?} on the rail");
            assert!(!overlap(rect, chip_target(wall.chip)));
            for bay in wall.bays {
                assert!(!overlap(rect, bay));
            }
        }
        assert!(!overlap(wall.resume, wall.fresh));
        // At least 8 CSS px between them: upright one above the other,
        // sideways side by side.
        let gap = if wall.portrait {
            wall.resume.y - (wall.fresh.y + wall.fresh.h)
        } else {
            wall.resume.x - (wall.fresh.x + wall.fresh.w)
        };
        assert!(gap as f32 * css(&layout) >= 8.0, "gap {gap}");
        // The longest zone label still fits its plate.
        let (w, _) = pixelfont::text_size(&assist_ui::resume_line(99), 2);
        assert!(w + 8 <= wall.resume.w, "{w}");
    }
}

#[test]
fn resume_answers_a_tap_a_click_space_and_p() {
    for layout in [portrait(), landscape()] {
        let mut game = saved(4, true);
        tap_rect(&mut game, &layout, layout.hangar.resume);
        assert!(resumed(&game), "a tap");
        let mut game = saved(4, true);
        game.steps += 60;
        let pos = center(layout.hangar.resume);
        let id = PointerId::MouseLeft;
        game.handle(Event::Press { id, pos }, &layout);
        assert!(resumed(&game), "a click");
    }
    for start in [Key::Fire, Key::Start, Key::Pause] {
        let mut game = saved(4, false);
        assert_eq!(game.hub.focus, Focus::Launch, "the focus starts on RESUME");
        key(&mut game, start);
        assert!(resumed(&game), "{start:?}");
        assert_eq!(game.field.leg, Leg::Gate, "a gate save resumes at its gate");
    }
}

#[test]
fn new_run_asks_before_it_drops_the_save() {
    for layout in [portrait(), landscape()] {
        let mut game = saved(4, true);
        tap_rect(&mut game, &layout, layout.hangar.fresh);
        assert_eq!(game.phase, Phase::Ready, "a first tap only asks");
        assert_eq!(game.drop_asked(), Some(Fresh::Launch));
        assert!(game.resume_offer().is_some(), "still saved");
        let log = drawn(&game, &layout);
        let sure = said(&log, SURE).expect("SURE?");
        assert_eq!(sure.color, master::RED);
        assert!(within(layout.hangar.fresh, sure.rect));
        let ask = said(&log, DROP_ASK).expect("the ask");
        assert!(within(whole_canvas(&layout), ask.rect));
        // The second, in time, drops the save and flies a new run.
        let id = PointerId::Touch(1);
        let pos = center(layout.hangar.fresh);
        game.steps += 30;
        game.handle(Event::Press { id, pos }, &layout);
        assert!(dropped(&game));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.progress.runs, early().progress.runs + 1, "one new run");
    }
}

#[test]
fn the_ask_lapses_and_any_other_input_disarms_it() {
    let layout = portrait();
    // Too late: the second press asks again.
    let mut game = saved(4, true);
    tap_rect(&mut game, &layout, layout.hangar.fresh);
    game.steps += END_RUN_STEPS;
    assert_eq!(game.drop_asked(), None);
    tap_rect(&mut game, &layout, layout.hangar.fresh);
    assert_eq!(game.phase, Phase::Ready);
    assert!(game.resume_offer().is_some());
    // A key between: disarmed, the next press asks again.
    let mut game = saved(4, true);
    tap_rect(&mut game, &layout, layout.hangar.fresh);
    key(&mut game, Key::Left);
    assert_eq!(game.drop_asked(), None);
    tap_rect(&mut game, &layout, layout.hangar.fresh);
    assert_eq!(game.phase, Phase::Ready);
    assert!(game.resume_offer().is_some());
    // A finger lifting is not a new input: the ask stays.
    let mut game = saved(4, true);
    tap_rect(&mut game, &layout, layout.hangar.fresh);
    assert_eq!(game.drop_asked(), Some(Fresh::Launch));
}

#[test]
fn keys_reach_new_run_above_resume_and_confirm_it() {
    let mut game = saved(4, true);
    key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Fresh);
    key(&mut game, Key::Up);
    assert!(
        matches!(game.hub.focus, Focus::Bay(i) if i >= 3),
        "on to the bays"
    );
    key(&mut game, Key::Down);
    assert_eq!(game.hub.focus, Focus::Fresh, "back down to NEW RUN");
    key(&mut game, Key::Fire);
    assert_eq!(game.drop_asked(), Some(Fresh::Launch));
    key(&mut game, Key::Fire);
    assert!(dropped(&game));
    assert_eq!(game.phase, Phase::Playing);
    // Esc from NEW RUN goes back to RESUME.
    let mut game = saved(4, true);
    key(&mut game, Key::Up);
    key(&mut game, Key::Escape);
    assert_eq!(game.hub.focus, Focus::Launch);
}

#[test]
fn a_stray_tap_on_the_rail_never_starts_or_drops_a_saved_run() {
    for layout in [portrait(), landscape()] {
        let wall = &layout.hangar;
        let mut game = saved(4, true);
        game.take_sounds();
        // The rail's corner, off both plates.
        let corner = (wall.band.x + wall.band.w - 2, wall.band.y + 8);
        assert!(!full_hit(wall.resume, corner) && !full_hit(wall.fresh, corner));
        tap_at(&mut game, &layout, corner);
        assert_eq!(game.phase, Phase::Ready);
        assert_eq!(game.resume_offer(), Some((4, true)), "untouched");
        assert!(game.take_sounds().contains(&"nudge"));
    }
}

#[test]
fn fly_today_asks_too_with_a_run_saved() {
    let mut daily = with_save(opened(veteran_pilot(), Station::Daily), 3, false);
    key(&mut daily, Key::Fire);
    assert_eq!(daily.drop_asked(), Some(Fresh::Daily));
    assert_eq!(daily.phase, Phase::Ready);
    for layout in [portrait(), landscape()] {
        let log = drawn(&daily, &layout);
        let ask = said(&log, DROP_ASK).expect("the ask");
        assert!(within(whole_canvas(&layout), ask.rect));
        let panel = &layout.hangar.panel;
        for plate in [panel.back, panel.action] {
            assert!(!overlap(ask.rect, plate), "{:?}", layout.size);
        }
        assert!(!overlap(ask.rect, panel.content));
        assert!(said(&log, SURE).is_some_and(|l| within(panel.action, l.rect)));
    }
    key(&mut daily, Key::Fire);
    assert!(dropped(&daily));
    assert!(daily.daily_run);
    assert_eq!(daily.phase, Phase::Playing);
}

/// SETUP open on its ASSIST page, by keys.
fn assist_page() -> Game {
    let mut game = opened(early(), Station::Setup);
    let at = game
        .panel_targets(&landscape())
        .iter()
        .position(|&(t, _)| t == Target::Action)
        .expect("SETUP's page plate");
    game.hub.open.as_mut().unwrap().focus = at;
    key(&mut game, Key::Fire);
    assert_eq!(game.hub.open.unwrap().page, ASSIST_PAGE);
    game
}

#[test]
fn setup_turns_to_its_assist_page_and_back() {
    for layout in [portrait(), landscape()] {
        let mut game = opened(early(), Station::Setup);
        let log = drawn(&game, &layout);
        let plate = said(&log, ASSIST_PLATE).expect("ASSIST >");
        assert!(within(layout.hangar.panel.action, plate.rect));
        tap_rect(&mut game, &layout, layout.hangar.panel.action);
        assert_eq!(
            game.hub.open.unwrap().page,
            ASSIST_PAGE,
            "{:?}",
            layout.size
        );
        let log = drawn(&game, &layout);
        assert!(said(&log, SPEED_ROW).is_some() && said(&log, SHIELD_ROW).is_some());
        assert!(said(&log, SETUP_PLATE).is_some());
        // BACK goes back to SETUP's rows first, on ASSIST >.
        tap_rect(&mut game, &layout, layout.hangar.panel.back);
        let open = game.hub.open.expect("still open");
        assert_eq!(open.page, 0);
        let targets = game.panel_targets(&layout);
        assert_eq!(targets[open.focus].0, Target::Action);
    }
    let mut game = assist_page();
    let focus = game.hub.open.unwrap().focus;
    assert_eq!(game.panel_targets(&landscape())[focus].0, Target::Row(0));
    key(&mut game, Key::Escape);
    assert_eq!(game.hub.open.unwrap().page, 0);
}

#[test]
fn game_speed_steps_through_the_assist_speeds_and_extra_shield_toggles() {
    let layout = portrait();
    let mut game = assist_page();
    assert_eq!(game.assist, Assist::OFF);
    // A tap wraps round every speed.
    for &speed in ASSIST_SPEEDS[1..].iter().chain([&ASSIST_SPEEDS[0]]) {
        tap_rect(&mut game, &layout, Game::assist_row_rect(&layout, 0));
        assert_eq!(game.assist.speed, speed);
    }
    // Keys stop at the ends: Right slower, Left faster.
    for _ in 0..6 {
        key(&mut game, Key::Right);
    }
    assert_eq!(game.assist.speed, ASSIST_SPEEDS[ASSIST_SPEEDS.len() - 1]);
    for _ in 0..6 {
        key(&mut game, Key::Left);
    }
    assert_eq!(game.assist.speed, 100);
    key(&mut game, Key::Down);
    key(&mut game, Key::Fire);
    assert!(game.assist.shield);
    tap_rect(&mut game, &layout, Game::assist_row_rect(&layout, 1));
    assert!(!game.assist.shield);
}

#[test]
fn the_assist_page_reads_whole_with_thumb_rows_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let mut game = assist_page();
        game.set_assist(Assist {
            speed: 70,
            shield: true,
        });
        let log = drawn(&game, &layout);
        let content = layout.hangar.panel.content;
        for i in 0..2 {
            let row = Game::assist_row_rect(&layout, i);
            let (w, h) = css_size(&layout, row);
            assert!(w >= TARGET_CSS && h >= TARGET_CSS, "row {i}: {w} x {h}");
            assert!(within(content, row));
        }
        let rows = [
            Game::assist_row_rect(&layout, 0),
            Game::assist_row_rect(&layout, 1),
        ];
        assert!(!overlap(rows[0], rows[1]));
        assert!(said(&log, "X0.7").is_some(), "the speed");
        assert!(said(&log, "ON").is_some(), "the shield");
        // Every scale-2 line of the page inside the content, none on
        // another.
        let lines: Vec<&draw::log::Said> = log
            .said
            .iter()
            .filter(|l| overlap(content, l.rect) && l.size == draw::Size::Scale(2))
            .collect();
        for (i, a) in lines.iter().enumerate() {
            assert!(within(content, a.rect), "{} fits", a.text);
            for b in &lines[i + 1..] {
                assert!(!overlap(a.rect, b.rect), "{} / {}", a.text, b.text);
            }
        }
        let all: Vec<&str> = log.said.iter().map(|l| l.text.as_str()).collect();
        let words = all.join(" ");
        assert!(words.contains("KEEP THEIR OWN"), "{all:?}");
        assert!(words.contains("BEST, NO MEDALS"), "{all:?}");
        for line in &log.said {
            assert!(
                sandbox_ui::pixel::text::drawable(&line.text),
                "{}",
                line.text
            );
        }
        // The tag that teaches what the HUD's tag means, clear of words.
        let tag = *log.tags.iter().find(|&&t| within(content, t)).expect("tag");
        for line in &lines {
            assert!(!overlap(tag, line.rect), "{}", line.text);
        }
    }
}

#[test]
fn speeds_read_as_shares_of_full_speed() {
    let shown: Vec<String> = ASSIST_SPEEDS
        .iter()
        .map(|&s| assist_ui::speed_text(s))
        .collect();
    assert_eq!(shown, ["X1.0", "X0.9", "X0.8", "X0.7"]);
    assert_eq!(assist_ui::badge_speed(Assist::OFF), None);
    for text in shown {
        assert!(sandbox_ui::pixel::text::drawable(&text));
    }
}

/// A game in play flown with `assist` (set in SETUP before the launch).
fn assisted_play(assist: Assist) -> Game {
    let mut game = early();
    game.set_assist(assist);
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.run_assist(), Some(assist));
    game.banners.live = None;
    game
}

const SLOW_SHIELDED: Assist = Assist {
    speed: 80,
    shield: true,
};

#[test]
fn an_assisted_run_wears_its_tag_on_the_hud_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let canvas = whole_canvas(&layout);
        let game = assisted_play(SLOW_SHIELDED);
        let log = drawn(&game, &layout);
        assert_eq!(log.tags.len(), 1, "{:?}", layout.size);
        let tag = log.tags[0];
        assert_eq!((tag.w, tag.h), assist_ui::TAG);
        assert!(within(canvas, tag));
        let score = layout
            .stat_boxes
            .iter()
            .find(|&&(n, _)| n == "SCORE")
            .unwrap()
            .1;
        // On the SCORE box's top edge, right of its title, off the field.
        assert!(tag.x >= score.x && tag.x + tag.w <= score.x + score.w);
        assert!(tag.y <= score.y + 3);
        assert!(!overlap(tag, layout.field_rect()));
        let title_end = score.x + 7 + pixelfont::text_size("SCORE", 1).0;
        assert!(tag.x > title_end, "clear of the SCORE title");
        let speed = said(&log, "X0.8").expect("the speed");
        assert_eq!(speed.color, master::SKY);
        assert!(within(canvas, speed.rect) && speed.rect.x + speed.rect.w <= score.x + score.w);
        // Its words read at 8 CSS px or more on a phone.
        assert!(speed.rect.h as f32 * css(&layout) >= 8.0);
        // No tag on a run with no assist.
        assert!(drawn(&deep(1, 1), &layout).tags.is_empty());
    }
}

#[test]
fn a_resumed_run_wears_the_assist_it_was_saved_with() {
    for layout in [portrait(), landscape()] {
        // Saved at gate 2, flown slow and shielded.
        let mut run = early();
        run.set_assist(SLOW_SHIELDED);
        key(&mut run, Key::Fire);
        let run = super::round16_rules::gate_kept_from(run, 2);
        let text = run
            .saves()
            .into_iter()
            .find_map(|(k, v)| (k == RUN_KEY).then_some(v))
            .unwrap();
        // Back in the hangar the next run's pick is another.
        let mut back = early();
        back.read_run_save(Some(text));
        let picked = Assist {
            speed: 90,
            shield: false,
        };
        back.set_assist(picked);
        key(&mut back, Key::Start);
        assert_eq!(back.phase, Phase::Playing);
        assert_eq!(back.run_assist(), Some(SLOW_SHIELDED), "the save's");
        back.banners.live = None;
        let log = drawn(&back, &layout);
        assert_eq!(log.tags.len(), 1);
        assert!(said(&log, "X0.8").is_some() && said(&log, "X0.9").is_none());
    }
}

#[test]
fn pause_and_game_over_carry_the_tag_and_the_assist_best() {
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let mut game = assisted_play(SLOW_SHIELDED);
        key(&mut game, Key::Pause);
        assert_eq!(game.phase, Phase::Paused);
        let log = drawn(&game, &layout);
        let pause = Game::pause_rect(area);
        let words = said(&log, "ASSIST X0.8").expect("the badge on the pause");
        assert!(overlap(words.rect, pause) && within(area, words.rect));
        assert!(
            log.tags
                .iter()
                .any(|&t| overlap(t, pause) && within(area, t))
        );
        key(&mut game, Key::Pause);
        game.best = 900_000;
        game.field.lives = 1;
        game.field.ship.shield = false;
        shoot_ship(&mut game);
        assert_eq!(game.phase, Phase::Over);
        let log = drawn(&game, &layout);
        let rect = game.summary_rect(area);
        let badge = said(&log, "ASSIST X0.8").expect("the badge words");
        assert!(overlap(badge.rect, rect) && within(area, badge.rect));
        let best = said(&log, "ASSIST BEST 900000").expect("the assist best");
        assert!(!overlap(best.rect, badge.rect));
    }
}

#[test]
fn the_log_lists_the_assist_best_once_there_is_one() {
    let mut game = veteran_pilot();
    let names =
        |game: &Game| -> Vec<String> { game.log_rows().into_iter().map(|r| r.name).collect() };
    assert!(!names(&game).contains(&"ASSIST".to_string()));
    let all_heats = names(&game).len();
    game.set_assist(SLOW_SHIELDED);
    game.best = 4_321;
    game.set_assist(Assist::OFF);
    assert_eq!(game.assist_best(), 4_321);
    let rows = game.log_rows();
    let row = rows.last().unwrap();
    assert_eq!((row.name.as_str(), row.best), ("ASSIST", 4_321));
    assert_eq!(rows.len(), all_heats + 1);
    let game = opened(game, Station::Log);
    for layout in [portrait(), landscape()] {
        let content = layout.hangar.panel.content;
        let last = Game::log_row_rect(&layout, rows.len() - 1);
        assert!(within(content, last), "{:?}: {last:?}", layout.size);
        let log = drawn(&game, &layout);
        let words = said(&log, "ASSIST").expect("the ASSIST row");
        assert!(within(last, words.rect));
    }
}

#[test]
fn the_hangar_tags_the_best_when_the_next_run_is_assisted() {
    for layout in [portrait(), landscape()] {
        let canvas = whole_canvas(&layout);
        let mut game = early();
        assert!(drawn(&game, &layout).tags.is_empty());
        game.set_assist(Assist {
            speed: 90,
            shield: false,
        });
        game.best = 1_234_567;
        let log = drawn(&game, &layout);
        let best = said(&log, "BEST 1234567").expect("the best");
        assert_eq!(log.tags.len(), 1);
        let tag = log.tags[0];
        assert!(within(canvas, tag) && within(canvas, best.rect));
        assert!(!overlap(tag, best.rect));
        assert_eq!(tag.h, assist_ui::TAG.1 * 2, "scale 2 beside a scale-2 best");
        assert!(!overlap(tag, layout.hangar.band));
        assert!(!overlap(tag, layout.hangar.chip));
    }
}

#[test]
fn the_shielded_start_shows_on_launch_and_under_the_first_title() {
    for layout in [portrait(), landscape()] {
        // A pilot whose next run is helped.
        let mut game = pilot(1, 0, 0);
        let ships = game.help_level();
        assert!(ships > 0);
        let line = assist_ui::shielded_line(ships);
        let log = drawn(&game, &layout);
        let launch_plate = layout.hangar.launch;
        let help = log
            .said
            .iter()
            .find(|l| l.text == line && within(launch_plate, l.rect))
            .expect("on the LAUNCH plate");
        assert_eq!(help.color, master::SKY);
        assert!(help.rect.h as f32 * css(&layout) >= 8.0);
        let launch = said(&log, "LAUNCH").expect("LAUNCH");
        assert!(!overlap(launch.rect, help.rect));
        assert!(within(launch_plate, launch.rect));
        // CADET flies without it.
        key(&mut game, Key::Left);
        assert!(game.cadet);
        assert!(!drawn(&game, &layout).said.iter().any(|l| l.text == line));
        key(&mut game, Key::Right);
        key(&mut game, Key::Fire);
        assert!(game.field.helped());
        let title = game.sector_name();
        assert_eq!(game.second_line(&title, None), Some(line.as_str()));
        // A veteran's launch keeps the plain plate.
        let veteran = early();
        assert_eq!(veteran.help_level(), 0);
        let log = drawn(&veteran, &layout);
        let start = assist_ui::SHIELDED_START;
        assert!(!log.said.iter().any(|l| l.text.starts_with(start)));
    }
}

/// The way back in, in both layouts.
#[test]
fn round16_p3_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p3") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut resume = saved(4, true);
        resume.steps = 0;
        shot(&resume, "hangar-resume-costs");
        let mut free = saved(12, false);
        free.steps = 0;
        shot(&free, "hangar-resume-gate");
        let mut ask = saved(4, true);
        tap_rect(&mut ask, &layout, layout.hangar.fresh);
        shot(&ask, "hangar-drop-ask");
        let mut keyed = saved(4, true);
        key(&mut keyed, Key::Up);
        shot(&keyed, "hangar-new-run-focus");
        shot(&pilot(1, 0, 0), "hangar-shielded-start");
        let mut tagged = early();
        tagged.set_assist(SLOW_SHIELDED);
        shot(&tagged, "hangar-assist-best");
        shot(&opened(early(), Station::Setup), "setup-page");
        let mut page = assist_page();
        page.set_assist(SLOW_SHIELDED);
        shot(&page, "setup-assist");
        let mut play = assisted_play(SLOW_SHIELDED);
        shot(&play, "play-assist");
        key(&mut play, Key::Pause);
        shot(&play, "paused-assist");
        key(&mut play, Key::Pause);
        play.best = 900_000;
        play.field.lives = 1;
        play.field.ship.shield = false;
        shoot_ship(&mut play);
        shot(&play, "over-assist");
        let mut launch = pilot(1, 0, 0);
        key(&mut launch, Key::Fire);
        // The banner open, its second line up.
        for _ in 0..30 {
            launch.step(NOTHING);
        }
        shot(&launch, "launch-shielded");
        let mut daily = with_save(opened(veteran_pilot(), Station::Daily), 3, false);
        key(&mut daily, Key::Fire);
        shot(&daily, "daily-drop-ask");
    }
}

// Phase 4: the boss challenge beacon, the champion plate, and the way
// back in's leftovers (2.5, 2.7).

use crate::game::draw::assist as assist_words;
use crate::game::draw::map::{BEACON_LIT_LINE, BEACON_REWARD, MAP_HELP};
use skyfire_core::{Node, Pace, Tint};

const TINTS: [Tint; 3] = [Tint::Ember, Tint::Quick, Tint::Gilt];

/// `game` with its zone's beacon lit, as flying its node does.
fn lit(mut game: Game) -> Game {
    game.field.light_beacon();
    game
}

/// The map after leg B of zone 3 with a beacon on leg C in the second
/// choice's lane (so another choice stays), the cursor on choice
/// `cursor`; the beacon's lane.
fn beacon_map(cursor: usize) -> (Game, usize) {
    // The first seed whose leg C offers two choices or more.
    let mut game = (1..)
        .map(|seed| super::round15_ui::on_map_c(seed, 3))
        .find(|g| g.field.choices().len() >= 2)
        .unwrap();
    let choices = game.field.choices();
    let lane = choices[1].0;
    game.field.map.nodes[2][lane] = Some(Node::Beacon);
    game.route_cursor = cursor;
    assert_eq!(game.beacon_choice(), Some(lane));
    (game, lane)
}

/// Whether `text` is said anywhere in `log`.
/// A change made to a game set up by hand.
type Setter = fn(&mut Game);

fn says(log: &draw::log::Log, text: &str) -> bool {
    said(log, text).is_some()
}

#[test]
fn the_beacon_plate_wears_the_mark_and_the_foot_says_its_pay() {
    for layout in [portrait(), landscape()] {
        let (game, lane) = beacon_map(0);
        let log = drawn(&game, &layout);
        let plate = lanes::on_canvas(lanes::plate(3, lane), &layout);
        let panel = lanes::on_canvas(lanes::panel(), &layout);
        // The mark in the plate's corner, clear of its icon and words.
        let (mark, dim) = *log
            .champions
            .iter()
            .find(|(m, _)| within(plate, *m))
            .expect("a mark on the beacon plate");
        assert!(!dim, "the plate is open");
        let (x, _) = center(plate);
        let icon = Rect::new(x - 16, plate.y + 4, 32, 32);
        assert!(!overlap(mark, icon), "{mark:?} over the icon");
        for line in log.said.iter().filter(|l| within(plate, l.rect)) {
            assert!(!overlap(mark, line.rect), "{mark:?} over {}", line.text);
        }
        // The pay, big and gold, in the help's place.
        let pay = said(&log, BEACON_REWARD).expect("the beacon's pay");
        assert_eq!((pay.size, pay.color), (draw::Size::Scale(2), GOLD));
        assert!(within(panel, pay.rect), "{:?}", pay.rect);
        assert!(!says(&log, MAP_HELP));
        let lead = log
            .champions
            .iter()
            .find(|(m, _)| m.y < pay.rect.y + pay.rect.h && m.y + m.h > pay.rect.y)
            .expect("the mark leads the pay");
        assert!(within(panel, lead.0) && !overlap(lead.0, pay.rect));
        // On a phone the pay's capitals stand 10 CSS px or more.
        assert!(14.0 * css(&layout) >= 10.0);
    }
}

#[test]
fn the_boss_wears_the_champion_dim_until_the_cursor_or_the_beacon_lights_it() {
    for layout in [portrait(), landscape()] {
        let gate_foot = layout.field.1 + lanes::GATE_LINE_Y + 8;
        let (x, y) = lanes::node_center(ZONE_LEGS, skyfire_core::MIDDLE);
        let boss_icon = lanes::on_canvas(Rect::new(x - 16, y - 16, 32, 32), &layout);
        let word = |game: &Game| {
            let log = drawn(game, &layout);
            let line = said(&log, plate::CHAMPION_WORD).expect("CHAMPION").clone();
            let mark = log
                .champions
                .iter()
                .copied()
                .find(|(m, _)| m.y + m.h <= boss_icon.y && within(layout.field_rect(), *m))
                .expect("a mark over the boss");
            // Over the boss's icon, under the gate line, off leg C's
            // plates.
            for rect in [line.rect, mark.0] {
                assert!(rect.y >= gate_foot, "{rect:?} on the gate line");
                assert!(rect.y + rect.h <= boss_icon.y, "{rect:?} on the boss");
                for lane in 0..skyfire_core::LANES {
                    let plate = lanes::on_canvas(lanes::plate(3, lane), &layout);
                    assert!(!overlap(rect, plate));
                }
            }
            assert!(!overlap(line.rect, mark.0));
            (line.color, mark.1)
        };
        // A beacon offered, the cursor elsewhere: the champion may come.
        let (game, lane) = beacon_map(0);
        assert_ne!(game.cursor_lane(), Some(lane));
        assert_eq!(word(&game), (DIM, true));
        // The cursor on it: it will.
        let (game, _) = beacon_map(1);
        assert_eq!(word(&game), (master::SALMON, false));
        // Lit: it will, with the cursor anywhere.
        let (game, _) = beacon_map(0);
        assert_eq!(word(&lit(game)), (master::SALMON, false));
        // No beacon on the map: no champion, the help as before.
        let game = super::round15_ui::on_map_c(16, 3);
        assert_eq!(game.beacon_choice(), None);
        let log = drawn(&game, &layout);
        assert!(!says(&log, plate::CHAMPION_WORD));
        assert!(log.champions.is_empty());
        assert!(says(&log, MAP_HELP));
    }
}

#[test]
fn a_lit_beacon_marks_the_zone_on_the_hud_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let game = deep(5, 3);
        assert!(drawn(&game, &layout).champions.is_empty(), "unlit: none");
        let game = lit(game);
        let log = drawn(&game, &layout);
        let (name, rect) = *layout
            .stat_boxes
            .iter()
            .find(|(n, r)| *n == "ZONE" || (*n == DEPTH_BOX && r.h < 30))
            .expect("a box with the zone");
        let marks: Vec<Rect> = log
            .champions
            .iter()
            .filter(|(m, _)| overlap(rect, *m))
            .map(|(m, _)| *m)
            .collect();
        assert_eq!(marks.len(), 1, "{name}: {:?}", log.champions);
        let mark = marks[0];
        if name == "ZONE" {
            // Cut into the narrow box's top edge, inside its sides.
            assert!(mark.y < rect.y && mark.y + mark.h > rect.y, "{mark:?}");
            assert!(mark.x > rect.x + 2 && mark.x + mark.w < rect.x + rect.w - 2);
            assert!(log.cuts.contains(&mark), "the frame stops under it");
        } else {
            // Inside the strip's frame (2 px).
            let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
            assert!(within(inner, mark), "{name}: {mark:?} in {rect:?}");
        }
        assert!(within(whole_canvas(&layout), mark));
        for line in log.said.iter().filter(|l| overlap(rect, l.rect)) {
            assert!(!overlap(mark, line.rect), "{name}: over {}", line.text);
        }
        for (cell, _) in log.cells.iter().filter(|(c, _)| within(rect, *c)) {
            assert!(!overlap(mark, *cell), "{name}: over a pip");
        }
        for (fracture, _, sigil) in &log.marks {
            assert!(!overlap(mark, *sigil), "{name}: over {fracture:?}");
        }
    }
}

#[test]
fn the_beacon_leg_and_a_champion_warning_say_so() {
    // Flying the beacon: its title's second line.
    let mut game = deep(3, 3);
    game.field.node = Node::Beacon;
    let sector = game.sector_name();
    assert_eq!(game.second_line(&sector, None), Some(BEACON_LIT_LINE));
    // The zone boss's warning, lit: the champion in its tint, known
    // before it spawns.
    let game = deep(3, 4);
    assert!(game.field.is_final() && game.field.boss.is_none());
    let champions = TINTS.map(plate::champion_line);
    let line = game.second_line("WARNING", None);
    assert!(line.is_none_or(|l| !champions.contains(&l)), "unlit");
    let game = lit(game);
    let tint = game.field.champion_tint().expect("lit: a tint");
    assert_eq!(
        game.second_line("WARNING", None),
        Some(plate::champion_line(tint))
    );
    let mut fight = boss_fight(3, 4);
    fight.field.boss.as_mut().unwrap().crown(Tint::Gilt);
    assert_eq!(fight.second_line("WARNING", None), Some("GILT CHAMPION"));
    // A warden's warning on legs A to C never says it.
    let warden = lit(deep(3, 2));
    let line = warden.second_line("WARNING", None);
    assert!(line.is_none_or(|l| !champions.contains(&l)), "{line:?}");
    // Every line fits a banner on the field at scale 2.
    let lines = champions.into_iter().chain([BEACON_LIT_LINE]);
    for line in lines {
        assert!(pixelfont::text_size(line, 2).0 <= 240 - 16, "{line}");
        assert!(sandbox_ui::pixel::text::drawable(line), "{line}");
    }
}

#[test]
fn a_champion_plate_names_its_tint_beside_its_mark_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let band = plate_band(&layout);
        for tint in TINTS {
            // The real plate: the champion's word in the zone boss's place.
            let mut game = boss_fight(3, 4);
            game.field.boss.as_mut().unwrap().crown(tint);
            let real = game.boss_plate().unwrap();
            assert_eq!(
                (real.name, real.champion),
                (plate::CHAMPION_WORD, Some(tint))
            );
            // Every attack and the widest clock, by hand.
            for attack in ["FAN", "STREAM", "RING", "SWEEP", "DARTS"] {
                let mut hand = three_phases(2, attack, 599 * 60, false);
                hand.name = plate::CHAMPION_WORD;
                hand.champion = Some(tint);
                let log = plate_drawn(&hand, &layout, 0);
                let name = said(&log, tint.name()).expect("the tint's name");
                assert_eq!(name.size, draw::Size::Scale(2));
                assert_eq!(name.color, plate::mark_inks(Some(tint)).1);
                let &(mark, dim) = log.champions.first().expect("the mark");
                assert!(!dim && within(band, mark));
                for (i, w) in log.said.iter().enumerate() {
                    assert!(within(band, w.rect), "{} {:?}", w.text, w.rect);
                    assert!(!overlap(mark, w.rect), "the mark over {}", w.text);
                    for v in &log.said[i + 1..] {
                        assert!(!overlap(w.rect, v.rect), "{} over {}", w.text, v.text);
                    }
                }
            }
        }
    }
    // A plain zone boss carries no tint.
    let game = boss_fight(3, 4);
    assert_eq!(game.boss_plate().unwrap().champion, None);
}

#[test]
fn the_champion_mark_reads_without_its_colour() {
    for tint in TINTS.map(Some).into_iter().chain([None]) {
        let (band, point) = plate::mark_inks(tint);
        // On its black plate the points and the band carry the shape.
        assert!(master::contrast(point, master::BLACK) >= 4.5, "{tint:?}");
        assert!(master::contrast(band, master::BLACK) >= 3.0, "{tint:?}");
    }
    // Each tint has its own word, short enough for row two.
    let names = TINTS.map(Tint::name);
    for (i, a) in names.iter().enumerate() {
        assert!(a.len() <= 5 && sandbox_ui::pixel::text::drawable(a));
        assert!(names[i + 1..].iter().all(|b| b != a));
    }
}

#[test]
fn a_dropped_save_is_noted_once_in_the_hangar() {
    for layout in [portrait(), landscape()] {
        let mut game = early();
        game.read_run_save(Some("version=0;garbage".to_string()));
        assert!(game.dropped_save && game.resume_offer().is_none());
        let log = drawn(&game, &layout);
        let canvas = whole_canvas(&layout);
        let lines: Vec<_> = assist_words::DROPPED_LINES
            .iter()
            .map(|t| said(&log, t).expect(t).clone())
            .collect();
        for line in &lines {
            assert_eq!(line.size, draw::Size::Scale(2));
            assert!(within(canvas, line.rect), "{:?}", line.rect);
            for bay in layout.hangar.bays {
                assert!(!overlap(line.rect, bay), "{} on a bay", line.text);
            }
            assert!(!overlap(line.rect, layout.hangar.door), "{}", line.text);
        }
        assert!(!overlap(lines[0].rect, lines[1].rect));
        assert_eq!(lines[0].color, GOLD);
        // The first key sees it: gone, and not back.
        key(&mut game, Key::Down);
        assert!(!game.dropped_save);
        let log = drawn(&game, &layout);
        assert!(!says(&log, assist_words::DROPPED_LINES[0]));
        // A tap sees it too.
        let mut game = early();
        game.read_run_save(Some("garbage".to_string()));
        tap_at(&mut game, &layout, (2, layout.size.1 / 2));
        assert!(!game.dropped_save);
    }
    // A good save says nothing.
    let game = saved(4, true);
    assert!(!game.dropped_save);
}

#[test]
fn resume_says_the_mode_when_it_is_not_the_one_picked() {
    for layout in [portrait(), landscape()] {
        let base = saved(4, true);
        assert_eq!(base.resume_mode(), None, "saved in the mode picked");
        let log = drawn(&base, &layout);
        let line = said(&log, &assist_ui::resume_line(4)).unwrap();
        assert_eq!(center(line.rect).1, center(layout.hangar.resume).1);
        let cases: [(&str, Setter); 5] = [
            ("CADET", |g| {
                g.saved_run.as_mut().unwrap().0.pace = Pace::Cadet
            }),
            ("HEAT 2", |g| g.saved_run.as_mut().unwrap().0.heat = 2),
            ("NORMAL", |g| g.cadet = true),
            ("DAILY", |g| g.saved_run.as_mut().unwrap().0.daily = true),
            ("SEEDED", |g| g.saved_run.as_mut().unwrap().0.seeded = true),
        ];
        for (mode, set) in cases {
            let mut game = saved(4, true);
            set(&mut game);
            assert_eq!(game.resume_mode().as_deref(), Some(mode));
            let log = drawn(&game, &layout);
            let resume = layout.hangar.resume;
            let inner = Rect::new(resume.x + 2, resume.y + 2, resume.w - 4, resume.h - 4);
            let zone = said(&log, &assist_ui::resume_line(4)).unwrap();
            // On the plate (a bay may say DAILY too).
            let shown = log
                .said
                .iter()
                .find(|l| l.text == mode && overlap(l.rect, resume))
                .expect(mode);
            assert_eq!(shown.size, draw::Size::Scale(2));
            assert!(within(inner, zone.rect), "{mode}: {:?}", zone.rect);
            assert!(within(inner, shown.rect), "{mode}: {:?}", shown.rect);
            assert!(!overlap(zone.rect, shown.rect));
            assert!(said(&log, RESUME_COST).is_some(), "the cost stays");
        }
        // The widest mode fits the plate.
        let (w, _) = pixelfont::text_size("HEAT 99", 2);
        assert!(w + 8 <= layout.hangar.resume.w);
    }
}

#[test]
fn resume_takes_the_first_tap_while_the_bays_light_up() {
    for layout in [portrait(), landscape()] {
        let lit = || {
            let mut game = saved(4, true);
            game.hub.queue = vec![crate::game::hub::Lamp::Beacon(1)];
            game.hub.entered = game.steps;
            game.hub.skipped = false;
            assert!(game.lighting().is_some());
            game
        };
        let press = |game: &mut Game, pos: (i32, i32)| {
            let id = PointerId::Touch(1);
            game.handle(Event::Press { id, pos }, &layout);
            game.handle(Event::Release { id }, &layout);
        };
        // RESUME: the first tap flies on.
        let mut game = lit();
        press(&mut game, center(layout.hangar.resume));
        assert!(resumed(&game), "{:?}", layout.size);
        // NEW RUN: the first tap asks, as after the light-up.
        let mut game = lit();
        press(&mut game, center(layout.hangar.fresh));
        assert_eq!(game.drop_asked(), Some(Fresh::Launch));
        assert_eq!(game.phase, Phase::Ready);
        // Off the plates: it only skips the light-up.
        let mut game = lit();
        let wall = &layout.hangar;
        press(&mut game, (wall.band.x + wall.band.w - 2, wall.band.y + 8));
        assert_eq!(game.phase, Phase::Ready);
        assert!(game.lighting().is_none() && game.resume_offer().is_some());
    }
}

// Phase 4 glue: the real beacon, tints before the boss, the DIVE
// card's champion and the wardens' wrecks.

/// The colour of the top-left point of the champion mark whose plate
/// is `mark`, as `game` draws on `layout`.
fn mark_point(game: &Game, layout: &Layout, mark: Rect) -> Rgb {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, layout);
    canvas.get(mark.x + 1, mark.y + 1).expect("on the canvas")
}

/// The map after leg B of zone `zone` (3 on) with a real beacon on
/// offer: the first seed whose own map offers one there.
fn real_beacon_map(zone: u32) -> (Game, usize) {
    (1..)
        .map(|seed| super::round15_ui::on_map_c(seed, zone))
        .find_map(|game| game.beacon_choice().map(|lane| (game, lane)))
        .unwrap()
}

#[test]
fn the_map_and_the_hud_wear_the_real_tint() {
    for layout in [portrait(), landscape()] {
        // A real map: the beacon is the core's, its tint the zone's.
        let (game, lane) = real_beacon_map(4);
        let tint = game.field.zone_beacon().expect("a beacon");
        assert_eq!(game.map_tint(), Some(tint));
        let open = plate::mark_inks(Some(tint)).1;
        let log = drawn(&game, &layout);
        let plate = lanes::on_canvas(lanes::plate(3, lane), &layout);
        let &(mark, _) = log
            .champions
            .iter()
            .find(|(m, _)| within(plate, *m))
            .expect("the beacon plate's mark");
        assert_eq!(mark_point(&game, &layout, mark), open);
        // Lit, the HUD's mark and the WARNING say the tint the boss
        // will wear, before it spawns.
        let mut game = lit(deep(4, 3));
        let tint = game.champion_tint().expect("lit");
        assert_eq!(game.field.champion_tint(), Some(tint));
        let log = drawn(&game, &layout);
        let &(mark, _) = log.champions.first().expect("the HUD's mark");
        assert_eq!(
            mark_point(&game, &layout, mark),
            plate::mark_inks(Some(tint)).1
        );
        game.field.stage += 1;
        assert_eq!(
            game.second_line("WARNING", None),
            Some(plate::champion_line(tint))
        );
        game.field.start_boss();
        assert_eq!(game.field.boss.unwrap().champion, Some(tint));
    }
}

#[test]
fn the_dive_card_crowns_the_next_zones_champion_in_both_layouts() {
    let mut seen = [false; 2];
    for layout in [portrait(), landscape()] {
        for number in 1..=12 {
            let game = armed_gate(number);
            let card = lanes::on_canvas(lanes::choice_card(1), &layout);
            let log = drawn(&game, &layout);
            let marks: Vec<_> = log
                .champions
                .iter()
                .filter(|(m, _)| overlap(card, *m))
                .collect();
            // BOSS stays, and the boss's name under it.
            let boss = said(&log, DIVE_BOSS).expect("BOSS");
            assert!(within(card, boss.rect), "gate {number}");
            let Some(tint) = game.field.next_zone_beacon() else {
                assert!(marks.is_empty(), "gate {number}: no beacon, no mark");
                seen[0] = true;
                continue;
            };
            seen[1] = true;
            let &&(mark, dim) = marks.first().expect("the mark");
            assert_eq!(marks.len(), 1);
            assert!(!dim && within(card, mark), "gate {number}: {mark:?}");
            let name = said(&log, tint.name()).expect("the tint's name");
            assert!(within(card, name.rect), "gate {number}");
            assert_eq!(name.color, plate::mark_inks(Some(tint)).1);
            assert_eq!(mark_point(&game, &layout, mark), name.color);
            // Mark, name and BOSS on one row, apart, in that order.
            assert!(mark.x + mark.w <= name.rect.x && name.rect.x + name.rect.w <= boss.rect.x);
            for line in log.said.iter().filter(|l| within(card, l.rect)) {
                assert!(
                    !overlap(mark, line.rect),
                    "gate {number}: over {}",
                    line.text
                );
            }
            // Before the cards arm: dim, the name too.
            let mut early = game;
            early.steps -= GATE_ARM_STEPS;
            assert!(!early.gate_armed());
            let log = drawn(&early, &layout);
            let &(_, dim) = log
                .champions
                .iter()
                .find(|(m, _)| overlap(card, *m))
                .expect("the mark");
            assert!(dim);
            assert_eq!(said(&log, tint.name()).unwrap().color, DIM);
        }
    }
    assert_eq!(seen, [true, true], "gates with and without a beacon");
}

#[test]
fn a_fallen_warden_or_champion_burns_in_its_own_hull() {
    let inks = crate::palette::boss_ramps::inks(skyfire_core::Theme::Outpost, 3);
    let wreck = |warden, champion| Wreck {
        x: 120.0,
        y: 120.0,
        step: 1_000,
        theme: skyfire_core::Theme::Outpost,
        kind: BossKind::Core,
        lap: 3,
        warden,
        attack: skyfire_core::Attack::Ring,
        champion,
    };
    for warden in [skyfire_core::Warden::Skiff, skyfire_core::Warden::Picket] {
        let look = boss_art::BossLook::fallen(&wreck(Some(warden), None), inks);
        let (w, h) = warden.size();
        assert_eq!(look.warden, Some(warden));
        assert_eq!(look.size, (w as i32, h as i32));
        assert_eq!(look.mk2, None, "a warden has no second form");
        let part = boss_art::warden_part(skyfire_core::Attack::Ring);
        let own = boss_art::warden_hull(warden, part).art.rows;
        assert_eq!(look.hull().art.rows, own, "{warden:?}");
    }
    let look = boss_art::BossLook::fallen(&wreck(None, Some(Tint::Gilt)), inks);
    assert_eq!((look.warden, look.tint), (None, Some(Tint::Gilt)));
    assert_eq!(look.mk2, Some(false), "zone 3: its second form");
    // Drawn, each hull burns differently on the field.
    let layout = portrait();
    let picture = |warden, champion| {
        let mut game = playing();
        game.steps = 1_010;
        game.wreck = Some(wreck(warden, champion));
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        canvas.pixels().to_vec()
    };
    let skiff = picture(Some(skyfire_core::Warden::Skiff), None);
    let picket = picture(Some(skyfire_core::Warden::Picket), None);
    let core = picture(None, None);
    let gilt = picture(None, Some(Tint::Gilt));
    assert!(skiff != picket && skiff != core && picket != core);
    assert!(gilt != core, "a champion burns from its tint");
}

/// The beacon, the champion and the leftovers, in both layouts.
#[test]
fn round16_p4_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p4") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let (mut map, _) = beacon_map(0);
        map.steps = 0;
        shot(&map, "map-beacon-offered");
        let (mut on, _) = beacon_map(1);
        on.steps = 0;
        shot(&on, "map-beacon-cursor");
        // The core's own beacon, offered, then under the cursor.
        let (mut real, lane) = real_beacon_map(4);
        real.steps = 0;
        let choices = real.field.choices();
        let at = |on: bool| choices.iter().position(|&(l, _)| (l == lane) == on);
        real.route_cursor = at(false).expect("another choice");
        shot(&real, "map-real-beacon-offered");
        real.route_cursor = at(true).unwrap();
        shot(&real, "map-real-beacon-cursor");
        // The DIVE card of a gate whose next zone offers a beacon.
        let mut dive = (2..=12)
            .map(armed_gate)
            .find(|g| g.field.next_zone_beacon().is_some())
            .expect("a gate before a beacon");
        key(&mut dive, Key::Right);
        dive.steps = (dive.steps / 48 + 1) * 48;
        shot(&dive, "gate-dive-champion");
        // Wardens in their own hulls, and one fallen.
        for warden in [skyfire_core::Warden::Skiff, skyfire_core::Warden::Picket] {
            let mut fight = deep(5, 2);
            fight.field.ship.invulnerable = u32::MAX;
            fight.field.start_boss();
            let boss = fight.field.boss.as_mut().unwrap();
            assert!(boss.warden.is_some(), "leg B: a warden");
            boss.warden = Some(warden);
            boss.y = skyfire_core::BOSS_Y;
            for _ in 0..30 {
                let boss = fight.field.boss.as_mut().unwrap();
                boss.hp = boss.max_hp * 2 / 3;
                fight.field.ship.x = boss.x;
                fight.step(FIRE);
            }
            let hull = format!("{warden:?}").to_lowercase();
            shot(&fight, &format!("warden-{hull}"));
            let boss = fight.field.boss.unwrap();
            fight.field.boss = None;
            fight.field.bullets.clear();
            fight.wreck = Some(Wreck {
                x: boss.x,
                y: boss.y,
                step: fight.steps - 12,
                theme: fight.field.theme(),
                kind: boss.kind,
                lap: boss.zone,
                warden: boss.warden,
                attack: boss.attack,
                champion: None,
            });
            shot(&fight, &format!("warden-{hull}-fallen"));
        }
        let mut leg = lit(deep(5, 3));
        leg.field.node = Node::Beacon;
        leg.steps = 1_000;
        let sector = leg.sector_name();
        put_banner(&mut leg, &sector, 40);
        shot(&leg, "play-beacon-leg");
        let mut warning = lit(deep(5, 4));
        warning.steps = 1_000;
        warning.field.leg = Leg::Warning(100);
        put_banner(&mut warning, "WARNING", 40);
        shot(&warning, "warning-champion");
        for tint in TINTS {
            let mut fight = lit(boss_fight(5, 4));
            fight.field.boss.as_mut().unwrap().crown(tint);
            under_fire(&mut fight, 30);
            let name = tint.name().to_lowercase();
            shot(&fight, &format!("champion-{name}"));
            if tint == Tint::Gilt {
                let boss = fight.field.boss.take().unwrap();
                fight.field.bullets.clear();
                fight.wreck = Some(Wreck {
                    x: boss.x,
                    y: boss.y,
                    step: fight.steps - 12,
                    theme: fight.field.theme(),
                    kind: boss.kind,
                    lap: boss.zone,
                    warden: None,
                    attack: boss.attack,
                    champion: boss.champion,
                });
                shot(&fight, "champion-gilt-fallen");
            }
        }
        let mut dropped = early();
        dropped.read_run_save(Some("garbage".to_string()));
        dropped.steps = 0;
        shot(&dropped, "hangar-dropped-save");
        let mut cadet = saved(4, true);
        cadet.saved_run.as_mut().unwrap().0.pace = Pace::Cadet;
        cadet.steps = 0;
        shot(&cadet, "hangar-resume-cadet");
    }
}

// Phase 5: named synergies on the pod, the card, the banner, the HUD and
// the pause list (2.7); pop-ups kept off the callout; the crown's tint.

use crate::game::banners::{Expiry as BannerExpiry, Live, Message, Rank as BannerRank};
use crate::game::draw::synergy::{
    self as syn, CARD_H, POD_SIGIL_ABOVE, STRIP_SYNERGIES, SYNERGY_MARK,
};
use crate::game::draw::{POP_GAP, Size, clear_of};
use skyfire_core::items::PEDESTAL_Y;
use skyfire_core::synergy::Half;
use skyfire_core::{POP_STEPS, Pedestal, Pop, Synergy};

/// The gun, the items held and the item offered that form `synergy`.
fn halves(synergy: Synergy) -> (Family, Vec<Item>, Item) {
    let (a, b) = synergy.pair();
    let Half::Item(offered) = b else {
        panic!("{synergy:?}: the second half is an item");
    };
    match a {
        Half::Gun(family) => (family, Vec::new(), offered),
        Half::Item(item) => (Family::Fan, vec![item], offered),
    }
}

/// A salvage in zone 5 with `offers` resting at `PEDESTAL_Y` 50 px
/// apart, the gun `gun` and `held` items, the ship low.
pub(super) fn salvage(gun: Family, held: &[Item], offers: &[Item]) -> Game {
    let mut game = deep(5, 2);
    game.banners.live = None;
    game.field.leg = Leg::Salvage;
    game.field.enemies.clear();
    game.field.bullets.clear();
    game.field.ship.family = gun;
    game.field.items = held.to_vec();
    game.field.ship.x = 120.0;
    game.field.ship.y = 280.0;
    let start = 120.0 - 25.0 * (offers.len() as f32 - 1.0);
    game.field.pedestals = offers
        .iter()
        .enumerate()
        .map(|(i, &item)| Pedestal::new(item, start + 50.0 * i as f32, PEDESTAL_Y, 7))
        .collect();
    // On the blinking hint's lit beat.
    game.steps = 1_020;
    game
}

/// The salvage offering the item that forms `synergy` between two that
/// form none.
fn offering(synergy: Synergy) -> Game {
    let (gun, held, offered) = halves(synergy);
    salvage(gun, &held, &[Item::Afterburner, offered, Item::MicroHull])
}

fn css_px(layout: &Layout, rect: Rect) -> (f32, f32) {
    (rect.w as f32 * css(layout), rect.h as f32 * css(layout))
}

#[test]
fn every_pair_forms_its_synergy_through_the_pod() {
    for synergy in Synergy::ALL {
        let game = offering(synergy);
        let (_, _, offered) = halves(synergy);
        assert_eq!(game.pod_synergy(offered), Some(synergy));
        assert_eq!(game.pod_synergy(Item::Afterburner), None);
        assert!(game.held_synergies().is_empty(), "{synergy:?}");
    }
}

#[test]
fn a_pod_that_forms_a_synergy_wears_its_sigil_and_the_card_names_it() {
    for layout in [portrait(), landscape()] {
        let game = offering(Synergy::Skewer);
        let area = layout.field_rect();
        let log = drawn(&game, &layout);
        let pod = game.field.pedestals[1];
        let (x, y) = layout.to_canvas((pod.x, pod.y));
        // The pod itself says it first: its sigil just over it, and no
        // other pod wears one.
        let over: Vec<_> = log
            .synergies
            .iter()
            .filter(|(_, r)| r.y + r.h <= y - 8)
            .collect();
        assert_eq!(over.len(), 1, "{over:?}");
        let (s, sigil) = *over[0];
        assert_eq!(s, Synergy::Skewer);
        assert_eq!(sigil.x + sigil.w / 2, x);
        assert_eq!(sigil.y, y - POD_SIGIL_ABOVE);
        assert!(within(area, sigil));
        // The card under the pods: SYNERGY on its edge, the sigil and
        // the name in gold, what it does in white, all at scale 2.
        let card = Game::card_rect(area);
        assert!(log.boxes.contains(&card));
        assert!(within(area, card));
        assert!(sandbox_ui::pixel::text::drawable(syn::SYNERGY_WORD));
        for (text, color) in [("SKEWER", GOLD), (Synergy::Skewer.about(), WHITE)] {
            let line = said(&log, text).expect(text);
            assert_eq!(line.size, Size::Scale(2), "{text}");
            assert_eq!(line.color, color, "{text}");
            assert!(within(card, line.rect), "{text}");
        }
        let in_card = log
            .synergies
            .iter()
            .filter(|(_, r)| within(card, *r))
            .count();
        assert_eq!(in_card, 1);
        // Clear of the pods and the hint above it.
        let hint = said(&log, "TAKE ONE").expect("the hint");
        assert!(!overlap(card, hint.rect));
        for pod in &game.field.pedestals {
            let (px, py) = layout.to_canvas((pod.x, pod.y));
            assert!(!overlap(card, Rect::new(px - 8, py - 8, 16, 20)));
        }
        // No synergy, no card and no sigil.
        let plain = salvage(Family::Fan, &[], &[Item::Afterburner, Item::NeedleRounds]);
        let log = drawn(&plain, &layout);
        assert!(log.synergies.is_empty());
        assert!(!carded(&log, &layout));
    }
}

#[test]
fn every_synergy_card_reads_whole_at_scale_2_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let card = Game::card_rect(area);
        assert_eq!(card.h, CARD_H);
        for synergy in Synergy::ALL {
            let game = offering(synergy);
            let log = drawn(&game, &layout);
            for text in [synergy.name(), synergy.about()] {
                let line = said(&log, text).unwrap_or_else(|| panic!("{text}"));
                assert_eq!(line.size, Size::Scale(2), "{text}");
                // Inside the frame's two lines on each side.
                let inner = Rect::new(card.x + 3, card.y + 3, card.w - 6, card.h - 6);
                assert!(within(inner, line.rect), "{text}: {:?}", line.rect);
                // 7 px capitals at scale 2: 10 CSS px or more on a phone.
                assert!(css_px(&layout, line.rect).1 >= 10.0, "{text}");
            }
        }
        // The card is information, not a target: it never covers a
        // button, and every button stays thumb sized (48 CSS px).
        for button in &layout.buttons {
            assert!(!overlap(card, button.rect), "{}", button.action);
            let (w, h) = css_px(&layout, button.rect);
            assert!(w.min(h) >= 48.0, "{}: {w} x {h}", button.action);
        }
    }
}

#[test]
fn several_pods_with_synergies_card_the_one_nearest_the_ship() {
    // Arc emitter forms WILDFIRE with thermite held; needle rounds form
    // SKEWER on a RAY.
    let mut game = salvage(
        Family::Ray,
        &[Item::ThermiteTips],
        &[Item::NeedleRounds, Item::ArcEmitter],
    );
    let both = game.field.pedestals.clone();
    for (pod, want) in both.iter().zip([Synergy::Skewer, Synergy::Wildfire]) {
        game.field.ship.x = pod.x;
        assert_eq!(game.card_pod().map(|(_, s)| s), Some(want));
        let log = drawn(&game, &portrait());
        assert!(says(&log, want.name()));
        // Both pods keep their own sigils.
        let sigils: Vec<Synergy> = log.synergies.iter().map(|&(s, _)| s).collect();
        assert!(sigils.contains(&Synergy::Skewer) && sigils.contains(&Synergy::Wildfire));
    }
}

#[test]
fn a_pod_in_a_fight_wears_only_its_sigil_and_a_falling_one_no_card() {
    for layout in [portrait(), landscape()] {
        let mut fight = offering(Synergy::Halo);
        fight.field.leg = Leg::Waves;
        let log = drawn(&fight, &layout);
        assert!(!carded(&log, &layout), "no card in a fight");
        assert!(log.synergies.iter().any(|&(s, _)| s == Synergy::Halo));
        let mut falling = offering(Synergy::Halo);
        falling.field.pedestals[0].y = PEDESTAL_Y - 40.0;
        assert!(falling.card_pod().is_none());
        assert!(!carded(&drawn(&falling, &layout), &layout));
    }
}

/// `game` with the synergy banner for `synergy` up `age` steps.
fn synergy_banner(game: &mut Game, synergy: Synergy, age: u64) {
    let message = Message::new(
        syn::banner_key(synergy),
        BannerRank::News,
        BannerExpiry::Never,
        game.steps - age,
    )
    .two_lines();
    game.banners.live = Some(Live {
        message,
        shown: game.steps - age,
        held: 0,
        more: None,
    });
}

#[test]
fn a_synergy_banner_names_it_between_two_sigils_and_says_what_it_does() {
    let key = syn::banner_key(Synergy::ForkStorm);
    assert_eq!(syn::from_banner(&key), Some(Synergy::ForkStorm));
    assert_eq!(syn::from_banner("SKEWER"), None);
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        for synergy in Synergy::ALL {
            let (gun, mut held, offered) = halves(synergy);
            held.push(offered);
            let mut game = salvage(gun, &held, &[]);
            synergy_banner(&mut game, synergy, 40);
            let log = drawn(&game, &layout);
            let band = *log.bands.first().expect("a band");
            let name = said(&log, synergy.name()).expect("the name");
            assert_eq!((name.size, name.color), (Size::Scale(2), GOLD));
            let about = said(&log, synergy.about()).expect("what it does");
            assert_eq!(about.size, Size::Scale(2));
            assert!(within(band, name.rect) && within(band, about.rect));
            // Never the key: the plate does not say `SYNERGY: `.
            assert!(!log.said.iter().any(|l| l.text.starts_with(syn::BANNER_KEY)));
            let sigils: Vec<Rect> = log
                .synergies
                .iter()
                .filter(|&&(s, r)| s == synergy && within(band, r))
                .map(|&(_, r)| r)
                .collect();
            assert_eq!(sigils.len(), 2, "{synergy:?}");
            assert!(sigils[0].x + sigils[0].w < name.rect.x);
            assert!(sigils[1].x > name.rect.x + name.rect.w);
            for sigil in sigils {
                assert!(within(area, sigil) && !overlap(sigil, about.rect));
            }
        }
    }
}

#[test]
fn held_synergies_show_on_the_hud_in_both_layouts() {
    let held = [
        Item::NeedleRounds,
        Item::ThermiteTips,
        Item::ArcEmitter,
        Item::FusionCell,
    ];
    let mut game = salvage(Family::Ray, &held, &[]);
    assert_eq!(game.held_synergies(), [Synergy::Skewer, Synergy::Wildfire]);
    game.field.leg = Leg::Waves;
    // Sideways: in the CARGO box, on the row after the items.
    let layout = landscape();
    let cargo = layout.cargo.unwrap();
    let log = drawn(&game, &layout);
    let marks: Vec<Rect> = log
        .synergies
        .iter()
        .filter(|(_, r)| within(cargo, *r))
        .map(|&(_, r)| r)
        .collect();
    assert_eq!(marks.len(), 2);
    for mark in &marks {
        assert_eq!((mark.w, mark.h), (SYNERGY_MARK, SYNERGY_MARK));
        assert!(mark.y >= cargo.y + 12 + 16, "under the items' row");
    }
    // Upright: leading the foot's item row, which keeps its slots.
    let layout = portrait();
    let area = layout.field_rect();
    let strip = crate::game::draw::item_strip_y(area);
    let log = drawn(&game, &layout);
    let foot: Vec<Rect> = log
        .synergies
        .iter()
        .filter(|(_, r)| r.y == strip)
        .map(|&(_, r)| r)
        .collect();
    assert_eq!(foot.len(), 2);
    assert!(foot.iter().all(|r| within(area, *r)));
    assert!(!overlap(foot[0], foot[1]));
    let notes: Vec<Rect> = log
        .said
        .iter()
        .filter(|l| l.rect.y >= area.y + area.h - 14)
        .map(|l| l.rect)
        .collect();
    for r in &foot {
        assert!(notes.iter().all(|n| !overlap(*r, *n)), "{r:?} {notes:?}");
    }
    // Many held: the row gives them at most its first slots.
    game.field.items = Item::ALL.to_vec();
    game.field.ship.family = Family::Fan;
    let log = drawn(&game, &layout);
    let on_foot = log.synergies.iter().filter(|(_, r)| r.y == strip).count();
    assert!((1..=STRIP_SYNERGIES).contains(&on_foot), "{on_foot}");
}

#[test]
fn the_pause_list_names_held_synergies_first_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        let held = [Item::FusionCell, Item::NeedleRounds, Item::Afterburner];
        let mut game = salvage(Family::Ray, &held, &[]);
        key(&mut game, Key::Pause);
        assert_eq!(game.phase, Phase::Paused);
        let area = layout.field_rect();
        let rows = draw::build_rows(&layout);
        let list = Game::build_rect(area, rows);
        let log = drawn(&game, &layout);
        let name = said(&log, "SKEWER").expect("the synergy's row");
        assert_eq!(name.color, GOLD);
        assert_eq!(name.size.scale(), 2);
        assert!(within(list, name.rect));
        let about = said(&log, Synergy::Skewer.about()).expect("what it does");
        assert!(within(list, about.rect));
        // The newest item still has its row, under it.
        let item = said(&log, Item::Afterburner.info().name).expect("the newest item");
        assert!(item.rect.y > about.rect.y);
        assert!(within(area, list));
    }
}

// The callout over the ship and the pop-ups (round sixteen phase 4's
// shots had `FULL +200` and a kill's points over a red `X1`).

/// Every outlined pop-up and callout said on the field, with its rect.
fn pops_said(log: &draw::log::Log) -> Vec<(String, Rect)> {
    log.said
        .iter()
        .filter(|l| l.outlined)
        .map(|l| (l.text.clone(), l.rect))
        .collect()
}

fn apart(a: Rect, b: Rect) -> bool {
    a.x >= b.x + b.w + POP_GAP
        || b.x >= a.x + a.w + POP_GAP
        || a.y >= b.y + b.h + POP_GAP
        || b.y >= a.y + a.h + POP_GAP
}

#[test]
fn a_pop_up_moves_clear_of_what_is_placed_up_first_then_down() {
    let area = Rect::new(0, 0, 240, 320);
    let word = Rect::new(100, 100, 30, 7);
    assert_eq!(clear_of(word, &[], area), 0);
    let callout = Rect::new(95, 98, 20, 21);
    let dy = clear_of(word, &[callout], area);
    assert_eq!(word.y + dy + word.h + POP_GAP, callout.y);
    // A stack: past each in turn.
    let above = Rect::new(90, 80, 40, 10);
    let dy = clear_of(word, &[callout, above], area);
    let placed = Rect::new(word.x, word.y + dy, word.w, word.h);
    assert!(apart(placed, callout) && apart(placed, above));
    // At the field's top: down instead.
    let top = Rect::new(100, 2, 30, 7);
    let block = Rect::new(95, 0, 40, 12);
    let dy = clear_of(top, &[block], area);
    assert!(dy > 0 && apart(Rect::new(top.x, top.y + dy, top.w, top.h), block));
}

#[test]
fn full_and_kill_points_never_overlap_the_chain_callout_in_both_layouts() {
    for layout in [portrait(), landscape()] {
        for (mul, up) in [(1, false), (3, true)] {
            for age in [0, 6, 12, 20, 30] {
                let mut game = deep(5, 2);
                game.banners.live = None;
                game.steps = 1_000;
                let (x, y) = (120.0, 260.0);
                game.field.ship.x = x;
                game.field.ship.y = y;
                game.callout = Some(Callout {
                    mul,
                    up,
                    step: game.steps - age,
                });
                let pop = |points, full, quick| Pop {
                    x,
                    y,
                    steps: POP_STEPS - age as u32 % POP_STEPS,
                    big: false,
                    points,
                    mul: 2,
                    quick,
                    full,
                };
                game.field.pops = vec![
                    pop(0, true, false),
                    pop(200, false, false),
                    pop(450, false, true),
                ];
                let log = drawn(&game, &layout);
                let words = pops_said(&log);
                let callout = format!("X{mul}");
                assert!(words.iter().any(|(t, _)| *t == callout), "{words:?}");
                for want in ["FULL", "200", "450", "QUICK"] {
                    assert!(words.iter().any(|(t, _)| t == want), "{want}: {words:?}");
                }
                for (i, (a, ra)) in words.iter().enumerate() {
                    assert!(within(layout.field_rect(), *ra), "{a} {ra:?}");
                    for (b, rb) in &words[i + 1..] {
                        assert!(apart(*ra, *rb), "{a} {ra:?} on {b} {rb:?} ({mul} {age})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_crown_wears_its_tint_not_white() {
    let points: Vec<Rgb> = TINTS.iter().map(|&t| plate::mark_inks(Some(t)).1).collect();
    for (tint, &(r, g, b)) in TINTS.iter().zip(&points) {
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        assert!(lo <= 200, "{tint:?}: nearly white {r} {g} {b}");
        assert!(hi - lo >= 48, "{tint:?}: grey {r} {g} {b}");
        let (band, _) = plate::mark_inks(Some(*tint));
        assert_ne!(band, (r, g, b));
    }
    for (i, a) in points.iter().enumerate() {
        for b in &points[i + 1..] {
            let d = |x: u8, y: u8| (x as i32 - y as i32).abs();
            assert!(d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2) >= 96, "{a:?} {b:?}");
        }
    }
}

/// The synergy screens, the callouts kept apart and the crowns, in both
/// layouts.
#[test]
fn round16_p5_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p5") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        shot(&offering(Synergy::Skewer), "pod-card-skewer");
        shot(&offering(Synergy::ForkStorm), "pod-card-fork-storm");
        let mut two = salvage(
            Family::Ray,
            &[Item::ThermiteTips],
            &[Item::NeedleRounds, Item::ArcEmitter, Item::FusionCell],
        );
        two.field.ship.x = 150.0;
        shot(&two, "pod-card-two");
        let mut fight = offering(Synergy::Halo);
        fight.field.leg = Leg::Waves;
        shot(&fight, "pod-sigil-fight");
        let held = [
            Item::NeedleRounds,
            Item::ThermiteTips,
            Item::ArcEmitter,
            Item::FusionCell,
        ];
        let mut banner = salvage(Family::Ray, &held, &[]);
        synergy_banner(&mut banner, Synergy::Wildfire, 40);
        shot(&banner, "banner-wildfire");
        let mut long = salvage(Family::Fan, &[Item::ShatterShells, Item::ArcEmitter], &[]);
        synergy_banner(&mut long, Synergy::ForkStorm, 40);
        shot(&long, "banner-fork-storm");
        let mut hud = salvage(Family::Ray, &held, &[]);
        hud.field.leg = Leg::Waves;
        shot(&hud, "hud-synergies");
        key(&mut hud, Key::Pause);
        shot(&hud, "paused-synergies");
        // The overlap of phase 4: FULL +200 and a kill's points on X1.
        let mut crowded = deep(5, 2);
        crowded.banners.live = None;
        crowded.steps = 1_000;
        (crowded.field.ship.x, crowded.field.ship.y) = (150.0, 250.0);
        crowded.callout = Some(Callout {
            mul: 1,
            up: false,
            step: 994,
        });
        let pop = |points, full| Pop {
            x: 150.0,
            y: 250.0,
            steps: 12,
            points,
            mul: 1,
            full,
            ..Pop::default()
        };
        crowded.field.pops = vec![pop(0, true), pop(200, false)];
        shot(&crowded, "callouts-apart");
        for tint in TINTS {
            let mut fight = lit(boss_fight(5, 4));
            fight.field.boss.as_mut().unwrap().crown(tint);
            fight.field.bullets.clear();
            shot(&fight, &format!("crown-{}", tint.name().to_lowercase()));
            if tint == Tint::Gilt {
                let boss = fight.field.boss.take().unwrap();
                fight.steps += 12;
                fight.wreck = Some(Wreck {
                    x: boss.x,
                    y: boss.y,
                    step: fight.steps - 12,
                    theme: fight.field.theme(),
                    kind: boss.kind,
                    lap: boss.zone,
                    warden: None,
                    attack: boss.attack,
                    champion: boss.champion,
                });
                shot(&fight, "crown-gilt-fallen");
            }
        }
        // The real thing: a pod taken, its item's news, then the
        // synergy's banner opened.
        let mut taken = offering(Synergy::Wildfire);
        take_pod(&mut taken, Item::ArcEmitter);
        until_banner(&mut taken, &syn::banner_key(Synergy::Wildfire), 600);
        for _ in 0..30 {
            taken.step(NOTHING);
        }
        shot(&taken, "banner-real-wildfire");
        // A real late field: stackers (one glowing) and a waller's marks.
        shot(&late_field(), "late-field");
    }
}

/// Whether the pod card's box is drawn on `layout`.
fn carded(log: &draw::log::Log, layout: &Layout) -> bool {
    log.boxes.contains(&Game::card_rect(layout.field_rect()))
}

// The WALLER's telegraph: its coming gap marked before the wall drops.

#[test]
fn a_waller_marks_its_gap_before_the_wall_drops_in_both_layouts() {
    use crate::game::draw::cast::wall_mark_ink;
    use sandbox_ui::pixel::ramp;
    use skyfire_core::{WALL_GAP, WALL_LEAD, WALL_Y};
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    for layout in [portrait(), landscape()] {
        let mut game = deep(6, 1);
        game.field.script.clear();
        game.field.enemies.clear();
        game.field.bullets.clear();
        game.field.spawn(
            Wave::Waller {
                left: true,
                y: WALL_Y,
            },
            None,
        );
        let mut gap = None;
        for _ in 0..600 {
            game.field.ship.invulnerable = u32::MAX / 2;
            game.step(NOTHING);
            if let Some(&(x, left)) = game.field.wall_marks().first() {
                assert_eq!(left, WALL_LEAD, "marked as the gap is fixed");
                gap = Some(x);
                break;
            }
        }
        let gap = gap.expect("the waller fixes a gap");
        let area = layout.field_rect();
        let (ox, _) = layout.to_canvas((0.0, 0.0));
        let half = WALL_GAP / 2.0;
        // Every step until the wall drops: two brackets just outside the
        // gap's clear edges near the field's top, brightening, steady.
        let mut inks = Vec::new();
        while let Some(&(x, left)) = game.field.wall_marks().first() {
            assert_eq!(x, gap, "the gap stays where it was marked");
            let log = drawn(&game, &layout);
            let [(l, ink), (r, ink_r)] = log.wall_marks[..] else {
                panic!("{:?}", log.wall_marks);
            };
            assert_eq!(l.x + l.w, ox + (gap - half).round() as i32);
            assert_eq!(r.x, ox + (gap + half).round() as i32);
            for bar in [l, r] {
                assert!(within(area, bar), "{bar:?}");
                assert!(bar.y < area.y + 64, "near the top: {bar:?}");
            }
            assert_eq!(ink, ink_r);
            assert_eq!(ink, wall_mark_ink(left));
            assert!(!reserved.contains(&ink), "never a bullet's hue");
            if inks.last() != Some(&ink) {
                inks.push(ink);
            }
            game.field.ship.invulnerable = u32::MAX / 2;
            game.step(NOTHING);
        }
        // Lighter each change, never back (no blink): a few steps in all.
        let lum = |(r, g, b): Rgb| 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
        assert!(inks.len() >= 3 && inks.len() <= 4, "{inks:?}");
        assert!(inks.windows(2).all(|w| lum(w[1]) > lum(w[0])), "{inks:?}");
        // The wall that dropped has its way through where it was marked.
        let row: Vec<f32> = game.field.bullets.iter().map(|b| b.x).collect();
        assert!(row.len() > 20, "{row:?}");
        let left = row
            .iter()
            .copied()
            .filter(|&x| x < gap)
            .fold(f32::MIN, f32::max);
        let right = row
            .iter()
            .copied()
            .filter(|&x| x > gap)
            .fold(f32::MAX, f32::min);
        assert!(
            ((left + right) / 2.0 - gap).abs() < 0.01,
            "{left} {right} {gap}"
        );
        assert!(right - left > WALL_GAP, "{left} {right}");
        assert!(game.field.wall_marks().is_empty());
    }
}

/// `game` with its ship flown into the pod offering `item` (armed): the
/// step it takes it.
fn take_pod(game: &mut Game, item: Item) {
    let pod = game.field.pedestals.iter_mut().find(|p| p.item == item);
    let pod = pod.expect("the pod");
    pod.armed = true;
    let (x, y) = (pod.x, pod.y);
    (game.field.ship.x, game.field.ship.y) = (x, y);
    game.step(NOTHING);
    assert!(game.field.items.contains(&item), "{item:?} taken");
}

/// Step `game` until `text` is up on the banner, within `steps`.
fn until_banner(game: &mut Game, text: &str, steps: u32) {
    for _ in 0..steps {
        if game.banner() == Some(text) {
            return;
        }
        game.field.ship.invulnerable = u32::MAX / 2;
        game.step(NOTHING);
    }
    panic!("{text} never up: {:?} {:?}", game.banner(), game.waiting());
}

#[test]
fn taking_a_pod_that_forms_a_synergy_banners_the_item_then_the_synergy() {
    for synergy in Synergy::ALL {
        let (_, _, offered) = halves(synergy);
        let mut game = offering(synergy);
        take_pod(&mut game, offered);
        assert_eq!(game.synergy.map(|(s, _)| s), Some(synergy));
        assert_eq!(game.held_synergies(), [synergy]);
        let key = syn::banner_key(synergy);
        // The item's own news first (after a gun's prompt, if one is
        // up), the synergy's waiting behind it.
        let plan = game.plan(&key).expect("planned");
        assert_eq!(plan, (BannerRank::News, BannerExpiry::Never, 2));
        assert!(
            game.waiting().contains(&key.as_str()),
            "{:?}",
            game.waiting()
        );
        until_banner(&mut game, offered.info().name, 600);
        assert!(
            game.waiting().contains(&key.as_str()),
            "{:?}",
            game.waiting()
        );
        until_banner(&mut game, &key, 600);
    }
    // In a fight the synergy's plate reads in one line.
    let mut fight = offering(Synergy::Skewer);
    fight.field.leg = Leg::Waves;
    let key = syn::banner_key(Synergy::Skewer);
    assert_eq!(fight.plan(&key).map(|p| p.2), Some(1));
}

/// A real zone 6 field: a waller flown onto the field, then two
/// stackers, stepped until both show and one glows (its stack to come)
/// while the waller's marks are up; no banner.
pub(super) fn late_field() -> Game {
    use skyfire_core::{Enemy, WALL_LEAD, WALL_Y};
    let mut game = deep(6, 1);
    game.banners.live = None;
    game.field.script.clear();
    game.field.enemies.clear();
    game.field.bullets.clear();
    game.field.spawn(
        Wave::Waller {
            left: true,
            y: WALL_Y,
        },
        None,
    );
    let mut stackers = false;
    for _ in 0..900 {
        game.field.ship.invulnerable = u32::MAX / 2;
        game.step(NOTHING);
        let waller = game.field.enemies.iter().find(|e| e.kind == Kind::Waller);
        if !stackers && waller.is_some_and(|w| w.x >= 0.0) {
            game.field
                .spawn(Wave::Stackers { x: 120.0, count: 2 }, None);
            stackers = true;
        }
        let stacking = game
            .field
            .enemies
            .iter()
            .filter(|e| e.kind == Kind::Stacker);
        let shown: Vec<&Enemy> = stacking.filter(|e| e.y > 16.0).collect();
        let glowing = shown.iter().filter(|e| e.stack_lead()).count();
        let marked = game
            .field
            .wall_marks()
            .first()
            .is_some_and(|m| m.1 < WALL_LEAD);
        if shown.len() == 2 && glowing == 1 && marked {
            game.banners = Default::default();
            return game;
        }
    }
    panic!("no glowing stacker under a marked wall");
}
