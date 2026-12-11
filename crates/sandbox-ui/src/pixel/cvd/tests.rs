use super::*;
use crate::pixel::palette::{BLACK, GREEN, MASTER, RED, WHITE};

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
