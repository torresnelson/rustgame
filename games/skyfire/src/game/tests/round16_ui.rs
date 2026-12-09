//! Round sixteen's interface (`plans/claude/skyfire-round16.md`): the gate's
//! fracture step, the depth HUD, the DIVE card, phase plates,
//! RESUME, SETUP's assist rows.
//!
//! The cards are the real core's: a test picks the pair on offer by
//! holding every other fracture at its top rank ([`dealt`]), and sets
//! ranks with `Fractures::with`.

use super::round15_ui::at_gate;
use super::*;
use crate::game::draw::map::{
    BACK_WORDS, DIVE_BOSS, DIVE_FRACTURE, DIVE_WORDS, FRACTURE_CALL, GATE_HELP, legs_line,
    legs_to_rung,
};
use crate::game::draw::{DEPTH_BOX, FRACTURE_MARK};
use crate::game::gate::FRACTURE_STEP;
use crate::game::lanes;
use skyfire_core::route::ZONE_LEGS;
use skyfire_core::zone::Rung;
use skyfire_core::{Fracture, Fractures};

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
fn deep(zone: u32, leg: u32) -> Game {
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
