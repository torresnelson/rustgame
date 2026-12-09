//! Round sixteen's interface (`plans/claude/skyfire-round16.md`): the gate's
//! fracture step, the depth HUD, the DIVE card, phase plates,
//! RESUME, SETUP's assist rows.
//!
//! The phase 0 core offers no fracture card and has no way to set a
//! rank, so the fracture tests set the cards on offer and the ranks held
//! through `gate::stand_in` (a test-only override on this thread).

use super::round15_ui::at_gate;
use super::*;
use crate::game::draw::map::{
    BACK_WORDS, DIVE_BOSS, DIVE_FRACTURE, DIVE_WORDS, FRACTURE_CALL, legs_line, legs_to_rung,
};
use crate::game::draw::{DEPTH_BOX, FRACTURE_MARK};
use crate::game::gate::{FRACTURE_STEP, stand_in};
use crate::game::lanes;
use skyfire_core::Fracture;
use skyfire_core::route::ZONE_LEGS;
use skyfire_core::zone::Rung;

/// What `game` draws on `layout`.
fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

fn said<'a>(log: &'a draw::log::Log, text: &str) -> Option<&'a draw::log::Said> {
    log.said.iter().find(|l| l.text == text)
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

/// Gate 4 with `cards` on offer and `held` held, at the fracture step,
/// armed.
fn fracture_gate(cards: &[Fracture], held: &[(Fracture, u8)]) -> Game {
    stand_in::set(cards, held);
    let mut game = armed_gate(4);
    key(&mut game, Key::Right);
    key(&mut game, Key::Fire);
    assert!(game.fracture_step());
    game.steps += GATE_ARM_STEPS;
    game
}

/// In play in zone `zone`, leg `leg` (1 is A).
fn deep(zone: u32, leg: u32) -> Game {
    let mut game = playing();
    game.field.stage = (zone - 1) * ZONE_LEGS + leg;
    game.field.score = 1_234_567;
    game.field.chain.links = 12;
    game.field.chain.gauge = 50;
    game
}

/// The layouts with the DEPTH box the HUD asks of the rules track (the
/// hook in this phase's report): upright, a full-width strip under
/// CHAIN and DANGER with the canvas 22 px taller (at 390 CSS px wide
/// nothing shrinks: the width still sets the scale); sideways, the BEST
/// box's right half.
fn with_depth(layout: Layout) -> Layout {
    let mut layout = layout;
    if layout.size.0 < layout.size.1 {
        let dy = 22;
        layout.size.1 += dy;
        layout.field.1 += dy;
        for button in &mut layout.buttons {
            if button.rect.y > layout.field.1 {
                button.rect.y += dy;
            }
        }
        layout.full.y += dy;
        layout
            .stat_boxes
            .push((DEPTH_BOX, Rect::new(4, 62, 248, STRIP_H)));
    } else {
        for (name, rect) in &mut layout.stat_boxes {
            if *name == "BEST" {
                rect.w = 70;
            }
        }
        layout
            .stat_boxes
            .push((DEPTH_BOX, Rect::new(78, 64, 70, 44)));
    }
    layout
}

/// Every pair of cards a gate can deal, and one card alone.
fn deals() -> Vec<Vec<Fracture>> {
    let mut deals = Vec::new();
    for a in Fracture::ALL {
        deals.push(vec![a]);
        for b in Fracture::ALL {
            if a != b {
                deals.push(vec![a, b]);
            }
        }
    }
    deals
}

#[test]
fn dive_from_gate_four_opens_the_cards_and_back_returns_by_key() {
    let mut game = fracture_gate(&[Fracture::Crowded, Fracture::ThinHull], &[]);
    assert_eq!(game.field.leg, Leg::Gate);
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
    assert_eq!(stand_in::taken(), vec![1]);
    assert!(matches!(game.field.leg, Leg::Clear(_)), "dived");
    assert_eq!(game.gate_cursor, 0);
}

#[test]
fn a_mashed_fire_never_takes_a_card_before_the_step_arms() {
    stand_in::set(&[Fracture::HeavySky, Fracture::SecondWind], &[]);
    let mut game = armed_gate(4);
    key(&mut game, Key::Right);
    for _ in 0..GATE_ARM_STEPS {
        key(&mut game, Key::Fire);
        game.steps += 1;
    }
    assert!(game.fracture_step());
    assert!(stand_in::taken().is_empty());
    assert_eq!(game.field.leg, Leg::Gate);
}

#[test]
fn a_tap_takes_a_card_once_armed_and_bank_stays_the_way_out() {
    for layout in [portrait(), landscape()] {
        stand_in::set(&[Fracture::Crowded, Fracture::SecondWind], &[]);
        let mut game = armed_gate(4);
        tap_field(&mut game, &layout, lanes::choice_card(1));
        assert!(game.fracture_step());
        // The DIVE tap's twin lands on a card: nothing yet.
        tap_field(&mut game, &layout, lanes::fracture_card(0));
        assert!(stand_in::taken().is_empty());
        game.steps += GATE_ARM_STEPS;
        // BACK, then BANK ends the run as a clear.
        tap_field(&mut game, &layout, lanes::back_row());
        assert!(!game.fracture_step());
        game.steps += GATE_ARM_STEPS;
        tap_field(&mut game, &layout, lanes::choice_card(0));
        assert!(game.field.banked.is_some(), "banked");
        assert!(stand_in::taken().is_empty());

        stand_in::set(&[Fracture::Crowded, Fracture::SecondWind], &[]);
        let mut game = fracture_gate(&[Fracture::Crowded, Fracture::SecondWind], &[]);
        tap_field(&mut game, &layout, lanes::fracture_card(1));
        assert_eq!(stand_in::taken(), vec![1]);
        assert!(matches!(game.field.leg, Leg::Clear(_)));
    }
}

#[test]
fn before_gate_four_dive_dives_at_once() {
    // The phase 0 core offers no card anywhere; with none on offer DIVE
    // flies on with no third step, by key and by tap.
    for number in [1, 2, 3] {
        stand_in::set(&[], &[]);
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
    // Live once the rules track deals cards: until then the stub offers
    // none, and this only checks gates before 4 offer none either.
    for number in 1..=8 {
        let game = armed_gate(number);
        let cards = game.field.fracture_cards();
        if number < skyfire_core::FRACTURE_GATE {
            assert!(cards.is_empty(), "gate {number}");
        }
        assert!(cards.len() <= skyfire_core::fracture::FRACTURE_CARDS);
    }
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
                let game = fracture_gate(&deal, &held);
                let log = drawn(&game, &layout);
                assert!(said(&log, FRACTURE_CALL).is_some());
                assert!(said(&log, BACK_WORDS).is_some());
                for (i, f) in deal.iter().enumerate() {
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
    let game = fracture_gate(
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
            stand_in::set(&[], &[]);
            let game = armed_gate(number);
            let (_, boss) = game.field.next_zone_boss();
            let log = drawn(&game, &layout);
            let card = lanes::on_canvas(lanes::choice_card(1), &layout);
            for text in [
                DIVE_WORDS[0].to_string(),
                format!("ZONE {}", number + 1),
                game.field.dive_label(false),
                DIVE_BOSS.to_string(),
                boss.to_string(),
                DIVE_WORDS[1].to_string(),
            ] {
                let inside = log
                    .said
                    .iter()
                    .any(|l| l.text == text && within(card, l.rect));
                assert!(inside, "gate {number}: {text}");
            }
            // The card's lines keep apart.
            let lines: Vec<_> = log.said.iter().filter(|l| within(card, l.rect)).collect();
            for (i, a) in lines.iter().enumerate() {
                for b in &lines[i + 1..] {
                    assert!(!overlap(a.rect, b.rect), "{} over {}", a.text, b.text);
                }
            }
        }
        // From gate 4 the foot says a fracture comes with the dive.
        stand_in::set(&[Fracture::Crowded, Fracture::HeavySky], &[]);
        let log = drawn(&armed_gate(4), &layout);
        assert!(said(&log, DIVE_FRACTURE).is_some());
        assert!(said(&log, DIVE_WORDS[1]).is_none());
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
            stand_in::set(&[], &[]);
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
    for layout in [with_depth(portrait()), with_depth(landscape())] {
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
            stand_in::set(&[], &held);
            let game = deep(5, 3);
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
            // Every fracture's letter inside the box and clear of the
            // numbers.
            for &(f, _) in &held {
                let letter = draw::fracture_letter(f);
                let mark = log
                    .said
                    .iter()
                    .find(|l| l.text == letter && within(rect, l.rect))
                    .unwrap_or_else(|| panic!("{letter}"));
                assert!(!overlap(mark.rect, mul.rect), "{letter}");
                assert!(mark.rect.h <= FRACTURE_MARK);
            }
        }
    }
}

#[test]
fn the_proposed_depth_layouts_fit_without_overlaps() {
    for layout in [with_depth(portrait()), with_depth(landscape())] {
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
    for layout in [portrait(), landscape()] {
        stand_in::set(&[], &[]);
        let game = deep(5, 3);
        let log = drawn(&game, &layout);
        assert!(said(&log, &game.field.multiplier_label()).is_some());
    }
}

#[test]
fn the_fracture_step_cursor_survives_a_pause() {
    let mut game = fracture_gate(&[Fracture::Crowded, Fracture::ThinHull], &[]);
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
    let layouts = [
        ("landscape", landscape()),
        ("portrait", portrait()),
        ("landscape-depth", with_depth(landscape())),
        ("portrait-depth", with_depth(portrait())),
    ];
    for (name, layout) in layouts {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        stand_in::set(&[], &[]);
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
        stand_in::set(&[Fracture::Crowded, Fracture::HeavySky], &held);
        shot(&armed_gate(4), "gate4-dive");
        shot(&deep(7, 2), "play-z7-fractures");
        shot(
            &fracture_gate(&[Fracture::Crowded, Fracture::HeavySky], &held),
            "gate4-fracture",
        );
        let mut back = fracture_gate(&[Fracture::SecondWind, Fracture::ThinHull], &[]);
        key(&mut back, Key::Down);
        key(&mut back, Key::Down);
        shot(&back, "gate4-fracture-back");
        let one = fracture_gate(&[Fracture::ThinHull], &held);
        shot(&one, "gate4-fracture-one");
        stand_in::set(&[], &[]);
    }
}
