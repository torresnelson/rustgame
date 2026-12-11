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
