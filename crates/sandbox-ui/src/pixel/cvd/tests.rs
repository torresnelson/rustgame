use super::*;
use crate::pixel::palette::{BLACK, BLUE, GOLD, GREEN, MASTER, RED, SILVER, SKY, WHITE};

/// The previews Skyfire's sheets use, copied as they are in
/// `games/skyfire/src/game/tests/retro8.rs`: the reference the kit's
/// maps must match bit for bit.
fn skyfire_grey((r, g, b): Rgb) -> Rgb {
    let l = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32).round() as u8;
    (l, l, l)
}

fn skyfire_deutan((r, g, b): Rgb) -> Rgb {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    (
        c(0.367_322 * r + 0.860_646 * g - 0.227_968 * b),
        c(0.280_085 * r + 0.672_501 * g + 0.047_413 * b),
        c(-0.011_820 * r + 0.042_940 * g + 0.968_881 * b),
    )
}

/// A spread of colours: the master palette and a coarse cube.
fn samples() -> Vec<Rgb> {
    let mut all: Vec<Rgb> = MASTER.to_vec();
    for r in (0..=255).step_by(17) {
        for g in (0..=255).step_by(17) {
            for b in (0..=255).step_by(51) {
                all.push((r as u8, g as u8, b as u8));
            }
        }
    }
    all
}

fn distance(a: Rgb, b: Rgb) -> f32 {
    let d = |x: u8, y: u8| (f32::from(x) - f32::from(y)).powi(2);
    (d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)).sqrt()
}

#[test]
fn pairs_stay_half_again_apart() {
    assert_eq!(CVD_APART, 1.5);
}

#[test]
fn grey_and_deutan_are_skyfires_previews() {
    for c in samples() {
        assert_eq!(grey(c), skyfire_grey(c), "{c:?}");
        assert_eq!(deutan(c), skyfire_deutan(c), "{c:?}");
    }
}

#[test]
fn grey_is_idempotent() {
    for c in samples() {
        let g = grey(c);
        assert_eq!(grey(g), g, "{c:?}");
        assert_eq!(g.0, g.1);
        assert_eq!(g.1, g.2);
    }
}

#[test]
fn every_map_keeps_black_and_white() {
    for map in [grey, deutan, protan, tritan] {
        assert_eq!(map(BLACK), BLACK);
        assert_eq!(map(WHITE), WHITE);
        assert_eq!(map((255, 255, 255)), (255, 255, 255));
    }
    for (name, matrix) in &DICHROMATS {
        assert_eq!(seen_lum(BLACK, matrix), 0.0, "{name}");
        assert!(
            (seen_lum((255, 255, 255), matrix) - 1.0).abs() < 1e-4,
            "{name}"
        );
    }
}

#[test]
fn red_and_green_converge_under_deutan_and_stay_apart_under_tritan() {
    let normal = distance(RED, GREEN);
    let deut = distance(deutan(RED), deutan(GREEN));
    let trit = distance(tritan(RED), tritan(GREEN));
    assert!(deut < normal / 2.0, "deutan {deut:.1} of {normal:.1}");
    assert!(trit > normal * 0.75, "tritan {trit:.1} of {normal:.1}");
    assert!(trit > 2.0 * deut);
}

#[test]
fn seen_lum_is_skyfires_rim_arithmetic() {
    // Skyfire's `seen_lum` (retro8_field.rs) on a few known colours:
    // with the identity matrix it is the WCAG relative luminance.
    let identity: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let wcag = crate::pixel::palette::relative_luminance;
    for c in samples() {
        assert!((seen_lum(c, &identity) - wcag(c)).abs() < 1e-4, "{c:?}");
    }
    // And with it, the WCAG contrast ratio.
    let contrast = crate::pixel::palette::contrast;
    for c in samples() {
        let apart = ratio(seen_lum(c, &identity), seen_lum(BLACK, &identity));
        assert!((apart - contrast(c, BLACK)).abs() < 1e-3, "{c:?}");
    }
    assert!((ratio(1.0, 0.0) - 21.0).abs() < 1e-4);
    assert_eq!(ratio(0.2, 0.5), ratio(0.5, 0.2));
}

#[test]
fn mapped_maps_every_fine_pixel_and_keeps_the_scale() {
    let mut canvas = Canvas::with_scale(3, 2, 2);
    canvas.fill_fine(Rect::new(1, 0, 1, 1), RED);
    canvas.fill_rect(Rect::new(2, 1, 1, 1), GREEN);
    let out = mapped(&canvas, deutan);
    assert_eq!(out.size(), canvas.size());
    assert_eq!(out.scale(), 2);
    let (w, h) = canvas.fine_size();
    for y in 0..h {
        for x in 0..w {
            let c = canvas.get_fine(x, y).unwrap();
            assert_eq!(out.get_fine(x, y), Some(deutan(c)), "({x}, {y})");
        }
    }
}

#[test]
fn check_pairs_names_the_pair_and_the_map() {
    assert!(check_pairs(&[("ship", WHITE, "ground", BLACK)]).is_empty());
    let misses = check_pairs(&[("friend", RED, "foe", GREEN)]);
    assert!(!misses.is_empty());
    assert!(
        misses
            .iter()
            .all(|m| m.contains("friend") && m.contains("foe"))
    );
    assert!(
        misses.iter().any(|m| m.contains("deuteranopia")),
        "{misses:#?}"
    );
    // One miss per map for a colour against itself.
    let same = check_pairs(&[("a", RED, "b", RED)]);
    assert_eq!(same.len(), DICHROMATS.len());
}

/// The identity map: the colour as it is.
const NORMAL: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[test]
fn seen_lab_is_cielab() {
    // Known sRGB values in CIE 1976 L*a*b* (D65), to a unit.
    let known = [
        (BLACK, [0.0, 0.0, 0.0]),
        ((255, 255, 255), [100.0, 0.0, 0.0]),
        ((255, 0, 0), [53.24, 80.09, 67.20]),
        ((0, 255, 0), [87.73, -86.18, 83.18]),
        ((0, 0, 255), [32.30, 79.19, -107.86]),
    ];
    for (c, want) in known {
        let got = seen_lab(c, &NORMAL);
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1.0, "{c:?}: {got:?} want {want:?}");
        }
    }
    // Lightness follows the luminance the ratio uses.
    for c in samples() {
        let [l, _, _] = seen_lab(c, &DEUTAN);
        let y = seen_lum(c, &DEUTAN);
        let from_y = if y > 0.008_856 {
            116.0 * y.cbrt() - 16.0
        } else {
            903.3 * y
        };
        assert!((l - from_y).abs() < 0.5, "{c:?}: {l} and {from_y}");
    }
}

#[test]
fn hue_apart_ignores_lightness_and_is_symmetric() {
    // Greys differ only in lightness.
    assert!(hue_apart(BLACK, WHITE, &NORMAL) < 0.5);
    assert!(hue_apart((60, 60, 60), (200, 200, 200), &PROTAN) < 0.5);
    for (a, b) in [(RED, GREEN), (BLUE, GOLD), (SKY, SILVER)] {
        for (_, m) in &DICHROMATS {
            assert_eq!(hue_apart(a, b, m), hue_apart(b, a, m));
        }
    }
}

#[test]
fn pairs_apart_in_hue_pass_and_the_red_green_confusion_still_misses() {
    // Swarm's gap: blue against gold at like luminance is two hues for
    // every dichromat but the tritan, and the luminance check missed it.
    let (blue, gold) = ((40, 120, 248), (200, 140, 0));
    let lum = ratio(seen_lum(blue, &PROTAN), seen_lum(gold, &PROTAN));
    assert!(lum < CVD_APART, "close in luminance: {lum:.2}");
    assert!(hue_apart(blue, gold, &PROTAN) > 2.0 * CVD_HUE_APART);
    let pair = [("sprayer", blue, "wasp", gold)];
    assert!(check_pairs(&pair).is_empty(), "{:#?}", check_pairs(&pair));
    let old = check_pairs_luminance(&pair);
    assert!(old.iter().any(|m| m.contains("protanopia")), "{old:#?}");
    // Red and green under deuteranopia: close in luminance and in hue.
    assert!(hue_apart(RED, GREEN, &DEUTAN) < CVD_HUE_APART);
    let misses = check_pairs(&[("friend", RED, "foe", GREEN)]);
    assert!(
        misses
            .iter()
            .any(|m| m.contains("deuteranopia") && m.contains("hue")),
        "{misses:#?}"
    );
    // The other calibration points in `CVD_HUE_APART`'s doc.
    assert!(hue_apart(SKY, SILVER, &PROTAN) < CVD_HUE_APART);
    assert!(hue_apart(BLUE, GOLD, &PROTAN) > CVD_HUE_APART);
}

#[test]
fn the_hue_check_only_ever_forgives() {
    // Every miss of `check_pairs` is a miss of the luminance check:
    // hue tells more pairs apart, never fewer.
    let mut pairs = Vec::new();
    for &a in MASTER.iter() {
        for &b in MASTER.iter() {
            pairs.push(("a", a, "b", b));
        }
    }
    let new = check_pairs(&pairs).len();
    let old = check_pairs_luminance(&pairs).len();
    assert!(new < old, "{new} of {old}");
    for &c in MASTER.iter() {
        assert_eq!(check_pairs(&[("a", c, "b", c)]).len(), DICHROMATS.len());
    }
}

#[test]
fn grey_pairs_need_value_not_hue() {
    use crate::pixel::palette::{BROWN, LAVENDER, ORCHID};
    assert_eq!(GREY_APART, 1.5);
    // Flap's bat against its columns: apart in hue, one grey.
    let flap = [("bat", LAVENDER, "stone", BROWN)];
    assert!(check_pairs(&flap).is_empty());
    let misses = check_grey_pairs(&flap);
    assert_eq!(misses.len(), 1, "{misses:?}");
    assert!(misses[0].contains("1.13:1"), "{misses:?}");
    // Arena's robot against the turret pellet's rim.
    let misses = check_grey_pairs(&[("robot", SILVER, "pellet", ORCHID)]);
    assert!(misses[0].contains("1.22:1"), "{misses:?}");
    // Value apart passes, in either order.
    assert!(
        check_grey_pairs(&[("ship", WHITE, "rock", BLUE), ("rock", BLUE, "ship", WHITE)])
            .is_empty()
    );
    assert!(check_grey_pairs(&[]).is_empty());
}
