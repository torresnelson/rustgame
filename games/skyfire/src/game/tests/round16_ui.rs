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
    // One drain of `Field::take_phases` feeds the callouts and
    // `Game::phase_end`.
    for layout in [portrait(), landscape()] {
        let mut game = boss_fight(3, 4);
        into_phase(&mut game, 2);
        let (end, _) = game.phase_end.expect("the phase end kept");
        assert!(end.no_hit && end.bonus > 0, "{end:?}");
        assert_eq!(game.banners.phase_pops.len(), 1);
        assert_eq!(game.banners.phase_pops[0].end, end);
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
        let bonus = format!("+{}", game.phase_end.unwrap().0.bonus);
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
fn phase_end(phase: u8, no_hit: bool, timed_out: bool, bonus: u32) -> skyfire_core::PhaseEnd {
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
