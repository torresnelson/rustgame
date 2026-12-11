use super::*;
use crate::pixel::text::drawable;

#[test]
fn full_motion_by_default() {
    assert!(!Motion::default().reduced);
    assert_eq!(Motion::REDUCED, Motion { reduced: true });
}

#[test]
fn the_setting_survives_its_save_text() {
    for motion in [Motion::default(), Motion::REDUCED] {
        assert_eq!(Motion::parse(Some(motion.text())), motion);
    }
}

#[test]
fn nothing_saved_or_junk_is_full_motion() {
    assert_eq!(Motion::parse(None), Motion::default());
    assert_eq!(Motion::parse(Some("")), Motion::default());
    assert_eq!(Motion::parse(Some("yes")), Motion::default());
    assert_eq!(Motion::parse(Some(" 1 \n")), Motion::REDUCED);
}

#[test]
fn one_key_for_every_game() {
    assert_eq!(STORAGE_KEY, "motion.reduced");
}

#[test]
fn toggling_twice_is_no_change() {
    let motion = Motion::default();
    assert_eq!(motion.toggled(), Motion::REDUCED);
    assert_eq!(motion.toggled().toggled(), motion);
}

#[test]
fn labels_draw_and_differ() {
    let (full, less) = (Motion::default().label(), Motion::REDUCED.label());
    assert!(drawable(full) && drawable(less));
    assert_ne!(full, less);
}

#[test]
fn reduced_motion_holds_shake_and_pop_ups_still() {
    let full = Motion::default();
    assert_eq!(full.offset((2, -3)), (2, -3));
    assert_eq!(full.rise(7), 7);
    for offset in [(0, 0), (3, 3), (-3, 1)] {
        assert_eq!(Motion::REDUCED.offset(offset), (0, 0));
    }
    for px in 0..=crate::juice::POP_RISE {
        assert_eq!(Motion::REDUCED.rise(px), 0);
    }
}

/// Whether a point is lit by any of `rects`.
fn lit(rects: &[Rect], (x, y): (i32, i32)) -> bool {
    rects
        .iter()
        .any(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
}

#[test]
fn a_full_flash_lights_the_whole_field() {
    let area = Rect::new(4, 6, 50, 40);
    assert_eq!(Motion::default().flash_rects(area), vec![area]);
}

#[test]
fn a_reduced_flash_lights_only_a_border() {
    let area = Rect::new(4, 6, 50, 40);
    let rects = Motion::REDUCED.flash_rects(area);
    for y in area.y - 2..area.y + area.h + 2 {
        for x in area.x - 2..area.x + area.w + 2 {
            let inside = x >= area.x && x < area.x + area.w && y >= area.y && y < area.y + area.h;
            let edge = x < area.x + BORDER_PX
                || x >= area.x + area.w - BORDER_PX
                || y < area.y + BORDER_PX
                || y >= area.y + area.h - BORDER_PX;
            assert_eq!(lit(&rects, (x, y)), inside && edge, "({x}, {y})");
        }
    }
    // The edges do not overlap, so a blend would not double up.
    let total: i32 = rects.iter().map(|r| r.w * r.h).sum();
    assert_eq!(
        total,
        2 * BORDER_PX * (area.w + area.h) - 4 * BORDER_PX * BORDER_PX
    );
}

#[test]
fn a_tiny_field_keeps_a_sane_border() {
    for area in [Rect::new(0, 0, 3, 3), Rect::new(0, 0, 1, 8)] {
        for r in Motion::REDUCED.flash_rects(area) {
            assert!(r.w >= 0 && r.h >= 0, "{r:?}");
            assert!(r.x >= area.x && r.x + r.w <= area.x + area.w, "{r:?}");
            assert!(r.y >= area.y && r.y + r.h <= area.y + area.h, "{r:?}");
        }
    }
}

// The plan's reduced-motion tests over the real effects (`Shake`,
// `FlashGate` and `Popups`): each one reads `Motion`.

#[test]
fn reduced_motion_shake_gives_no_offset() {
    use crate::juice::{SHAKE_MAX_PX, SHAKE_MAX_STEPS, Shake};
    for px in 1..=SHAKE_MAX_PX {
        let mut shake = Shake::default();
        shake.kick((px, SHAKE_MAX_STEPS));
        let mut moved = false;
        for step in 0..u64::from(SHAKE_MAX_STEPS) {
            assert_eq!(shake.offset(step, Motion::REDUCED), (0, 0), "{px} {step}");
            moved |= shake.offset(step, Motion::default()) != (0, 0);
            shake.tick();
        }
        assert!(moved, "{px} px: the same shake moves at full motion");
    }
}

#[test]
fn reduced_motion_gate_never_flashes_the_field() {
    use crate::canvas::Canvas;
    use crate::juice::FlashGate;
    use crate::pixel::measure::{flashes, mean_luminance};
    use crate::pixel::palette::SPACE;
    let (w, h) = (120, 160);
    let field = Rect::new(0, 0, w, h);
    let lums = |motion: Motion| -> Vec<f32> {
        let mut gate = FlashGate::default();
        (0..240u64)
            .map(|step| {
                // Mashed every step: the gate lets one through each gap.
                gate.try_flash(step);
                let mut canvas = Canvas::new(w, h);
                canvas.fill(SPACE);
                gate.draw(&mut canvas, field, step, motion);
                if motion.reduced {
                    // Only the border lights; the field's middle keeps
                    // its ground.
                    for y in BORDER_PX..h - BORDER_PX {
                        for x in BORDER_PX..w - BORDER_PX {
                            assert_eq!(canvas.get(x, y), Some(SPACE), "{step}: ({x}, {y})");
                        }
                    }
                }
                mean_luminance(&canvas, field)
            })
            .collect()
    };
    assert!(!flashes(&lums(Motion::default())).is_empty());
    assert!(flashes(&lums(Motion::REDUCED)).is_empty());
}

#[test]
fn reduced_motion_pop_ups_stay_put() {
    use crate::canvas::Canvas;
    use crate::juice::{POP_STEPS, Popup, Popups};
    use crate::pixel::palette::GOLD;
    let area = Rect::new(0, 0, 80, 60);
    let mut popups: Popups<2> = Popups::new();
    popups.push(Popup::new("500", (40, 40), GOLD, 0));
    let drawn = |step, motion| {
        let mut canvas = Canvas::new(80, 60);
        popups.draw(&mut canvas, area, step, motion);
        canvas
    };
    let born = drawn(0, Motion::REDUCED);
    assert_ne!(born, Canvas::new(80, 60));
    for step in 1..POP_STEPS {
        assert_eq!(drawn(step, Motion::REDUCED), born, "{step}");
    }
    assert_ne!(
        drawn(POP_STEPS - 1, Motion::default()),
        born,
        "it rises at full motion"
    );
    assert_eq!(drawn(POP_STEPS, Motion::REDUCED), Canvas::new(80, 60));
}
