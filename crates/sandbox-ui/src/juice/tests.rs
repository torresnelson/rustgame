use super::*;
use crate::pixel::measure::{FLASH_LIMIT, STEPS_PER_SECOND, flashes, mean_luminance, worst_second};
use crate::pixel::palette::{GOLD, SPACE};

const REDUCED: Motion = Motion { reduced: true };
const FULL: Motion = Motion { reduced: false };

#[test]
fn the_flash_gap_keeps_flashes_under_the_limit() {
    // One flash every FLASH_GAP steps is the most the gate lets through.
    let most = (STEPS_PER_SECOND as u64).div_ceil(FLASH_GAP) as usize;
    assert!(most <= FLASH_LIMIT, "{most} flashes a second");
}

#[test]
fn limits_are_skyfires() {
    assert_eq!(HITSTOP_MAX, 8);
    assert_eq!((SHAKE_MAX_PX, SHAKE_MAX_STEPS), (3, 16));
    assert_eq!((POP_RISE, POP_STEPS), (10, 40));
    assert_eq!(FLASH_GAP, 20);
}

#[test]
fn hit_stop_takes_the_larger_never_the_sum_and_caps() {
    let mut stop = HitStop::default();
    assert!(!stop.tick());
    stop.hit(6);
    stop.hit(3);
    assert_eq!(stop.left, 6);
    stop.hit(6);
    assert_eq!(stop.left, 6, "two at once never sum");
    stop.hit(20);
    assert_eq!(stop.left, HITSTOP_MAX);
    let frozen = (0..20).filter(|_| stop.tick()).count();
    assert_eq!(frozen, HITSTOP_MAX as usize);
    assert_eq!(stop.left, 0);
    // A hit while frozen runs from its own length, not on top.
    stop.hit(5);
    stop.tick();
    stop.tick();
    stop.hit(4);
    assert_eq!(stop.left, 4);
}

#[test]
fn shake_decays_to_nothing_within_its_steps_and_its_reach() {
    for px in 0..=SHAKE_MAX_PX {
        for steps in 1..=SHAKE_MAX_STEPS {
            let mut shake = Shake::default();
            shake.kick((px, steps));
            assert_eq!(shake.reach(), px);
            let mut last = px;
            for step in 0..steps as u64 {
                let reach = shake.reach();
                assert!(reach <= last && reach <= px, "{px} {steps}: {reach}");
                last = reach;
                let (dx, dy) = shake.offset(step, FULL);
                assert!(dx.abs() <= reach && dy.abs() <= reach, "{dx} {dy}");
                assert_eq!(shake.offset(step, FULL), (dx, dy), "steady");
                shake.tick();
            }
            assert_eq!(shake.reach(), 0, "{px} {steps}");
            assert_eq!(shake.offset(99, FULL), (0, 0));
        }
    }
}

#[test]
fn shake_jolts_both_ways_and_matches_skyfire() {
    let mut shake = Shake::default();
    shake.kick((3, 16));
    let offsets: Vec<(i32, i32)> = (0..16).map(|s| shake.offset(s, FULL)).collect();
    assert!(offsets.iter().any(|&(x, _)| x < 0) && offsets.iter().any(|&(x, _)| x > 0));
    // Skyfire's `shake_offset`, written out.
    for (step, &got) in offsets.iter().enumerate() {
        let reach = 3;
        let jolt = |salt| (hash(step as i64, 0, salt) * 7.0) as i32 - reach;
        assert_eq!(got, (jolt(11), jolt(12)));
    }
}

#[test]
fn a_shake_replaces_only_a_weaker_one() {
    let mut shake = Shake::default();
    shake.kick((3, 16));
    shake.kick((1, 6));
    assert_eq!((shake.px, shake.steps), (3, 16), "a weaker kick is ignored");
    for _ in 0..12 {
        shake.tick();
    }
    // 3 px with 4 of 16 steps left reaches 1: an equal kick takes over.
    assert_eq!(shake.reach(), 1);
    shake.kick((1, 6));
    assert_eq!((shake.px, shake.steps, shake.left), (1, 6, 6));
}

#[test]
fn reduced_motion_never_shakes() {
    let mut shake = Shake::default();
    shake.kick((3, 16));
    assert!((0..16).all(|s| shake.offset(s, REDUCED) == (0, 0)));
}

#[test]
fn the_gate_lets_through_at_most_three_a_second_at_any_pace() {
    for every in 1..=40u64 {
        for gap in [0, FLASH_GAP, 30] {
            let mut gate = FlashGate { at: None, gap };
            let lit: Vec<usize> = (0..600u64)
                .filter(|&step| step.is_multiple_of(every) && gate.try_flash(step))
                .map(|step| step as usize)
                .collect();
            assert!(!lit.is_empty());
            assert!(
                worst_second(&lit) <= FLASH_LIMIT,
                "every {every}, gap {gap}: {lit:?}"
            );
            assert!(lit.windows(2).all(|w| w[1] - w[0] >= FLASH_GAP as usize));
        }
    }
}

#[test]
fn flashes_stay_under_three_a_second() {
    // Drawn frames of a field mashed at every pace from 1 to 40 steps,
    // counted as WCAG general flashes on the field's mean luminance.
    let field = Rect::new(0, 0, 64, 48);
    for every in 1..=40u64 {
        let mut gate = FlashGate::default();
        let lums: Vec<f32> = (0..240u64)
            .map(|step| {
                if step.is_multiple_of(every) {
                    gate.try_flash(step);
                }
                let mut canvas = Canvas::new(64, 48);
                canvas.fill(SPACE);
                gate.draw(&mut canvas, field, step, FULL);
                mean_luminance(&canvas, field)
            })
            .collect();
        let seen = flashes(&lums);
        assert!(!seen.is_empty(), "every {every}: no flash");
        assert!(
            worst_second(&seen) <= FLASH_LIMIT,
            "every {every}: {seen:?}"
        );
    }
}

#[test]
fn a_screen_flash_is_white_then_dithered_then_gone() {
    let area = Rect::new(2, 2, 8, 8);
    let drawn = |age, motion| {
        let mut canvas = Canvas::new(12, 12);
        screen_flash(&mut canvas, area, age, motion);
        canvas
    };
    let count = |c: &Canvas, color| {
        (0..12)
            .flat_map(|y| (0..12).map(move |x| (x, y)))
            .filter(|&(x, y)| c.get(x, y) == Some(color))
            .count()
    };
    for age in 0..2 {
        assert_eq!(count(&drawn(age, FULL), WHITE), 64);
    }
    for age in 2..4 {
        assert_eq!(count(&drawn(age, FULL), SKY), 32);
    }
    for age in 4..6 {
        assert_eq!(count(&drawn(age, FULL), AZURE), 16);
    }
    assert_eq!(drawn(FLASH_STEPS, FULL), Canvas::new(12, 12));
    // Nothing outside the area.
    let canvas = drawn(0, FULL);
    assert_eq!(canvas.get(1, 1), Some(BLACK));
    assert_eq!(canvas.get(10, 10), Some(BLACK));
}

#[test]
fn reduced_motion_flashes_a_border_too_small_to_count() {
    let field = Rect::new(0, 0, 240, 320);
    let mut canvas = Canvas::new(240, 320);
    screen_flash(&mut canvas, field, 0, REDUCED);
    // Only the border is lit: the middle keeps its ground.
    assert_eq!(canvas.get(1, 1), Some(WHITE));
    assert_eq!(canvas.get(238, 318), Some(WHITE));
    assert_eq!(
        canvas.get(motion::BORDER_PX, motion::BORDER_PX),
        Some(BLACK)
    );
    assert_eq!(canvas.get(120, 160), Some(BLACK));
    // Mashed under reduced motion: no general flash at all.
    let mut gate = FlashGate::default();
    let lums: Vec<f32> = (0..240u64)
        .map(|step| {
            gate.try_flash(step);
            let mut canvas = Canvas::new(240, 320);
            gate.draw(&mut canvas, field, step, REDUCED);
            mean_luminance(&canvas, field)
        })
        .collect();
    assert!(flashes(&lums).is_empty());
}

#[test]
fn a_gate_never_shortens_its_gap() {
    let mut gate = FlashGate { at: None, gap: 1 };
    assert!(gate.try_flash(0));
    assert!(!gate.try_flash(FLASH_GAP - 1));
    assert!(gate.try_flash(FLASH_GAP));
    assert_eq!(gate.age(FLASH_GAP + 3), Some(3));
    assert_eq!(gate.age(FLASH_GAP + FLASH_STEPS), None);
    assert_eq!(gate.age(FLASH_GAP - 1), None);
}

#[test]
fn pop_ups_rise_their_height_over_their_life_and_vanish() {
    let popup = Popup::new("100", (50, 60), GOLD, 10);
    assert_eq!(popup.centre(9, FULL), None);
    assert_eq!(popup.centre(10, FULL), Some((50, 60)));
    assert_eq!(
        popup.centre(10 + POP_STEPS / 2, FULL),
        Some((50, 60 - POP_RISE / 2))
    );
    let last = popup.centre(10 + POP_STEPS - 1, FULL).unwrap();
    assert_eq!(last, (50, 60 - POP_RISE * 39 / 40));
    assert_eq!(popup.centre(10 + POP_STEPS, FULL), None);
    // Sinking, and still under reduced motion.
    let sink = popup.rising(-6);
    assert_eq!(sink.centre(30, FULL), Some((50, 63)));
    for step in 10..10 + POP_STEPS {
        assert_eq!(popup.centre(step, REDUCED), Some((50, 60)));
    }
}

#[test]
fn pop_ups_draw_the_same_inside_the_area_and_then_nothing() {
    let area = Rect::new(10, 10, 60, 40);
    let mut popups: Popups<4> = Popups::new();
    popups.push(Popup::new("X3", (20, 14), GOLD, 0));
    popups.push(Popup::new("500", (66, 48), WHITE, 5).scaled(1));
    for step in 0..60 {
        let draw = || {
            let mut canvas = Canvas::new(80, 60);
            popups.draw(&mut canvas, area, step, FULL);
            canvas
        };
        let canvas = draw();
        assert_eq!(canvas, draw());
        for y in 0..60 {
            for x in 0..80 {
                if !(10..70).contains(&x) || !(10..50).contains(&y) {
                    assert_eq!(canvas.get(x, y), Some(BLACK), "{step}: ({x}, {y})");
                }
            }
        }
        let shown = canvas != Canvas::new(80, 60);
        assert_eq!(shown, step < 5 + POP_STEPS, "{step}");
    }
}

#[test]
fn pop_ups_move_with_a_shaken_field() {
    // Rocks's gap: a field drawn at a shaken origin had to copy its
    // pop-ups to shift them. `draw_offset` draws what the shifted
    // copies would.
    let area = Rect::new(0, 0, 120, 80);
    let mut popups: Popups<4> = Popups::new();
    popups.push(Popup::new("X3", (40, 30), GOLD, 0));
    popups.push(Popup::new("500", (80, 50), WHITE, 3).scaled(1));
    for offset in [(0, 0), (2, -1), (-3, 3)] {
        let mut shifted: Popups<4> = Popups::new();
        for p in popups.live(3) {
            let (x, y) = p.at;
            shifted.push(Popup {
                at: (x + offset.0, y + offset.1),
                ..*p
            });
        }
        for step in [3, 12, 30] {
            let mut moved = Canvas::new(120, 80);
            popups.draw_offset(&mut moved, offset, area, step, FULL);
            let mut copied = Canvas::new(120, 80);
            shifted.draw(&mut copied, area, step, FULL);
            assert_eq!(moved, copied, "{offset:?} at {step}");
        }
    }
    let mut plain = Canvas::new(120, 80);
    popups.draw(&mut plain, area, 12, FULL);
    let mut still = Canvas::new(120, 80);
    popups.draw_offset(&mut still, (0, 0), area, 12, FULL);
    assert_eq!(plain, still, "no offset draws as `draw`");
}

#[test]
fn a_full_set_of_pop_ups_replaces_the_oldest() {
    let mut popups: Popups<2> = Popups::default();
    popups.push(Popup::new("A", (0, 0), GOLD, 0));
    popups.push(Popup::new("B", (0, 0), GOLD, 1));
    popups.push(Popup::new("C", (0, 0), GOLD, 2));
    let texts: Vec<&str> = popups.live(2).map(|p| p.text.as_str()).collect();
    assert_eq!(texts.len(), 2);
    assert!(texts.contains(&"B") && texts.contains(&"C"), "{texts:?}");
    // A pop-up that is over frees its slot for the next.
    popups.push(Popup::new("D", (0, 0), GOLD, 1 + POP_STEPS));
    let texts: Vec<&str> = popups
        .live(1 + POP_STEPS)
        .map(|p| p.text.as_str())
        .collect();
    assert!(texts.contains(&"C") && texts.contains(&"D"), "{texts:?}");
    popups.clear();
    assert_eq!(popups.live(2).count(), 0);
}

#[test]
fn a_label_holds_short_text_and_cuts_long() {
    assert_eq!(Label::new("NEW BEST").as_str(), "NEW BEST");
    assert_eq!(Label::new("").as_str(), "");
    let long = Label::new("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    assert_eq!(long.as_str(), "ABCDEFGHIJKLMNOP");
    // Never cut inside a character.
    let cut = Label::new("ABCDEFGHIJKLMNO\u{e9}");
    assert_eq!(cut.as_str(), "ABCDEFGHIJKLMNO");
}

#[test]
fn sparks_draw_the_same_inside_the_area_and_end() {
    let area = Rect::new(20, 20, 24, 24);
    for at in [(32, 32), (21, 21), (43, 30)] {
        let mut drew = false;
        for age in 0..10 {
            let draw = |motion| {
                let mut canvas = Canvas::new(64, 64);
                Sparks::PLATED.draw(&mut canvas, at, age, area, motion);
                canvas
            };
            let canvas = draw(FULL);
            assert_eq!(canvas, draw(FULL), "{at:?} {age}");
            for y in 0..64 {
                for x in 0..64 {
                    if !(20..44).contains(&x) || !(20..44).contains(&y) {
                        assert_eq!(canvas.get(x, y), Some(BLACK), "{at:?} {age}");
                    }
                }
            }
            let shown = canvas != Canvas::new(64, 64);
            drew |= shown;
            if age >= Sparks::PLATED.steps {
                assert!(!shown, "{at:?} {age}");
            }
        }
        assert!(drew);
    }
}

#[test]
fn sparks_move_with_a_shaken_field_and_keep_their_pattern() {
    // Arena's gap: sparks seeded from a shaken canvas position changed
    // pattern with every jolt. `draw_offset` draws where the field is
    // and seeds from the hit's place on it.
    let area = Rect::new(0, 0, 64, 64);
    let at = (30, 28);
    for age in 0..Sparks::PLATED.steps {
        let mut plain = Canvas::new(64, 64);
        Sparks::PLATED.draw(&mut plain, at, age, area, FULL);
        let mut still = Canvas::new(64, 64);
        Sparks::PLATED.draw_offset(&mut still, (0, 0), at, age, area, FULL);
        assert_eq!(plain, still, "no offset draws as `draw` at {age}");
        for (dx, dy) in [(2, -1), (-3, 3)] {
            let mut moved = Canvas::new(64, 64);
            Sparks::PLATED.draw_offset(&mut moved, (dx, dy), at, age, area, FULL);
            let mut copied = Canvas::new(64, 64);
            let shifted = (at.0 + dx, at.1 + dy);
            let seed = Sparks::seed_of(at);
            Sparks::PLATED.draw_seeded(&mut copied, shifted, age, seed, area, FULL);
            assert_eq!(moved, copied, "({dx}, {dy}) at {age}");
            // The same picture, moved: every lit pixel shifts by the offset.
            for y in 4..60 {
                for x in 4..60 {
                    assert_eq!(plain.get(x, y), moved.get(x + dx, y + dy), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn reduced_motion_sparks_burn_out_where_struck() {
    let area = Rect::new(0, 0, 64, 64);
    let spread = |motion| {
        let mut canvas = Canvas::new(64, 64);
        Sparks::PLATED.draw(&mut canvas, (32, 32), 5, area, motion);
        (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) != Some(BLACK))
            .map(|(x, y)| (x - 32).abs().max((y - 32).abs()))
            .max()
            .unwrap_or(0)
    };
    assert!(spread(REDUCED) <= 4, "{}", spread(REDUCED));
    assert!(spread(FULL) > spread(REDUCED));
}

#[test]
fn the_hud_holds_still_under_a_shake() {
    let field = Rect::new(0, 10, 40, 30);
    let gauge = Rect::new(2, 36, 20, 2);
    // A screen: a HUD strip above the field, a body on the field and a
    // gauge along its bottom, the field (and maybe the gauge) shaken.
    let screen = |(dx, dy): (i32, i32), gauge_shakes: bool| {
        let mut canvas = Canvas::new(40, 40);
        canvas.fill_rect(Rect::new(0, 0, 40, 10), SPACE);
        canvas.fill_rect(Rect::new(4, 2, 8, 4), GOLD);
        canvas.fill_rect(Rect::new(18 + dx, 20 + dy, 4, 4), GOLD);
        let (gx, gy) = if gauge_shakes { (dx, dy) } else { (0, 0) };
        canvas.fill_rect(Rect::new(gauge.x + gx, gauge.y + gy, 12, 2), WHITE);
        canvas
    };
    let still = screen((0, 0), false);
    let hud = [("gauge", gauge)];
    assert!(check_still(&still, &screen((2, -1), false), field, &hud).is_empty());
    // The gauge drawn from the shaken layout moves: named.
    let misses = check_still(&still, &screen((2, -1), true), field, &hud);
    assert_eq!(misses.len(), 1, "{misses:?}");
    assert!(misses[0].starts_with("HUD gauge: "), "{misses:?}");
    // A HUD outside the field that moves is caught without a name.
    let mut moved = screen((2, 0), false);
    moved.fill_rect(Rect::new(4, 2, 8, 4), SPACE);
    moved.fill_rect(Rect::new(5, 2, 8, 4), GOLD);
    let misses = check_still(&still, &moved, field, &[]);
    assert!(
        misses[0].starts_with("outside the field: 8 pixels"),
        "{misses:?}"
    );
    // No shake drawn proves nothing.
    assert_eq!(check_still(&still, &still, field, &hud).len(), 1);
}
