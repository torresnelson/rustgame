use super::*;

#[test]
fn floors_are_the_users_decisions() {
    assert_eq!(CAP_FLOOR_CSS, 8.0);
    assert_eq!(CRITICAL_SCALE, 2);
    assert_eq!((TARGET_FLOOR_CSS, TARGET_CSS), (24.0, 44.0));
    const { assert!(CAP_FLOOR_CSS < CAP_TARGET_CSS) };
    const { assert!(PHONE.0 < PHONE.1, "held upright") };
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn skyfire_upright_is_one_and_a_half_css_px_a_pixel() {
    // Skyfire's portrait canvas: 390 / 256 = 1.523, capitals 10.66 CSS px.
    let css = css_per_px((256, 504));
    assert!(near(css, 1.523), "{css}");
    assert!((cap_css(1, (256, 504)) - 10.66).abs() < 0.05);
    // A landscape canvas is held sideways: the same either way round.
    assert_eq!(css_per_px((504, 256)), css);
}

#[test]
fn a_wide_portrait_canvas_needs_scale_two() {
    // The audit's gap 2: a 376 px wide portrait canvas. The fit (1.037)
    // keeps 0.93 of its area at a whole 3 device px, so it shows at
    // exactly one CSS px a canvas px.
    let size = (376, 640);
    assert!(near(css_per_px(size), 1.0));
    let (one, two) = (cap_css(1, size), cap_css(2, size));
    assert!(one < CAP_FLOOR_CSS && (one - 7.0).abs() < 0.05, "{one}");
    assert!(two >= CAP_FLOOR_CSS && (two - 14.0).abs() < 0.05, "{two}");
    assert_eq!(floor_scale(size), 2);
    assert_eq!(floor_scale((256, 504)), 1);
}

#[test]
fn sizes_follow_the_shown_scale_not_the_fit() {
    // 360 x 640 upright: the fit is 390 / 360 = 1.083, but the display
    // shows it at a whole 3 device px (1.0 CSS px); held sideways, the
    // same. A 44 px button is 44 CSS px, not 47.7.
    for size in [(360, 640), (640, 360)] {
        assert_eq!(css_per_px(size), 1.0, "{size:?}");
        assert_eq!(target_css(Rect::new(0, 0, 44, 60), size), 44.0);
    }
    // Skyfire sideways fills its fit (sharp): 390 / 336.
    assert!(near(css_per_px((560, 336)), 390.0 / 336.0));
}

#[test]
fn a_tall_canvas_is_fitted_by_its_height() {
    // 844 / 1000 is smaller than 390 / 300.
    assert!(near(css_per_px((300, 1000)), 0.844));
    assert!(near(css_per_px((0, 0)), 390.0), "never divides by zero");
}

#[test]
fn targets_are_measured_by_their_shorter_side() {
    let size = (390, 844); // one CSS px a canvas px
    assert_eq!(target_css(Rect::new(0, 0, 100, 44), size), 44.0);
    assert_eq!(target_css(Rect::new(0, 0, 30, 90), size), 30.0);
}

#[test]
fn check_targets_names_small_stray_and_overlapping_buttons() {
    let size = (390, 844);
    let good = [
        ("left", Rect::new(0, 780, 64, 64)),
        ("right", Rect::new(326, 780, 64, 64)),
    ];
    assert!(check_targets(&good, size, TARGET_CSS).is_empty());
    let small = [("fire", Rect::new(10, 10, 43, 60))];
    let misses = check_targets(&small, size, TARGET_CSS);
    assert_eq!(misses.len(), 1);
    assert!(misses[0].starts_with("fire: 43.0 CSS px"), "{misses:?}");
    // 43 px is plenty for a secondary button.
    assert!(check_targets(&small, size, TARGET_FLOOR_CSS).is_empty());
    let off = [("pause", Rect::new(350, 0, 48, 48))];
    let misses = check_targets(&off, size, TARGET_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("leaves"),
        "{misses:?}"
    );
    let both = [
        ("a", Rect::new(0, 0, 48, 48)),
        ("b", Rect::new(47, 0, 48, 48)),
    ];
    let misses = check_targets(&both, size, TARGET_CSS);
    assert!(
        misses.len() == 1 && misses[0].contains("a and b overlap"),
        "{misses:?}"
    );
    // Touching edges are not an overlap.
    let side = [
        ("a", Rect::new(0, 0, 48, 48)),
        ("b", Rect::new(48, 0, 48, 48)),
    ];
    assert!(check_targets(&side, size, TARGET_CSS).is_empty());
}
