use super::*;
use crate::canvas::{Blend, Level};
use crate::pixel::paint::{Dither, dither, fill};
use crate::pixel::palette::{
    AZURE, BLUE, DUSK, GUNMETAL, MAROON, NAVY, RED, SKY, SPACE, WHITE, WINE,
};
use crate::pixel::ramp::STEEL;

#[test]
fn thresholds_are_the_published_ones() {
    assert_eq!(FLASH_LIMIT, 3);
    assert_eq!(FLASH_DELTA, 0.1);
    assert_eq!(FLASH_DARK, 0.8);
    assert_eq!(STEPS_PER_SECOND, 60);
    assert_eq!(GRAPHICS, 3.0);
    assert_eq!(TEXT, 4.5);
    const { assert!(FIELD_COLOURS < FIELD_MAX) };
}

/// Steps a bomb lasts in Skyfire (`skyfire_core::BOMB_STEPS`).
const BOMB_STEPS: u32 = 40;

/// Skyfire's retro bomb flash (`fx8::bomb_flash`): white for 2 steps,
/// then a half dither of SKY for 2 and a quarter of AZURE for 2.
fn bomb_flash(canvas: &mut Canvas, area: Rect, age: u32) {
    match age {
        0..=1 => fill(canvas, area, area, WHITE),
        2..=3 => dither(canvas, area, Dither::Half, SKY, area),
        4..=5 => dither(canvas, area, Dither::Quarter, AZURE, area),
        _ => {}
    }
}

/// A `w` x `h` canvas all `color`.
fn ground(w: i32, h: i32, color: Rgb) -> Canvas {
    let mut canvas = Canvas::new(w, h);
    canvas.fill(color);
    canvas
}

#[test]
fn four_bombs_flash_four_times() {
    // Skyfire's fixture in `flashes_stay_under_three_a_second`: four
    // bombs as fast as one can follow another, over a 240 x 320 field.
    let field = Rect::new(0, 0, 240, 320);
    let lums: Vec<f32> = (0..180)
        .map(|step| {
            let mut canvas = ground(240, 320, SPACE);
            if (10..10 + BOMB_STEPS * 4).contains(&step) {
                bomb_flash(&mut canvas, field, (step - 10) % BOMB_STEPS);
            }
            mean_luminance(&canvas, field)
        })
        .collect();
    let bombs = flashes(&lums);
    assert_eq!(bombs, [12, 52, 92, 132]);
    assert_eq!(worst_second(&bombs), 2);
    assert!(worst_second(&bombs) <= FLASH_LIMIT);
}

#[test]
fn a_steady_strip_never_flashes() {
    assert!(flashes(&[]).is_empty());
    assert!(flashes(&[0.3; 120]).is_empty());
    // A slow fade up and down, under the delta each step and each way.
    let fade: Vec<f32> = (0..120).map(|i| 0.2 + 0.05 * (i % 2) as f32).collect();
    assert!(flashes(&fade).is_empty());
    // A bright field that only dims: one change, not a pair.
    assert!(flashes(&[0.9, 0.9, 0.2, 0.2]).is_empty());
}

#[test]
fn a_flash_from_bright_does_not_count() {
    // Both states over the dark threshold: no general flash.
    assert!(flashes(&[0.85, 0.97, 0.85, 0.97, 0.85]).is_empty());
    assert_eq!(flashes(&[0.1, 0.5, 0.1, 0.5, 0.1]), [2, 4]);
}

#[test]
fn worst_second_counts_any_sixty_steps() {
    assert_eq!(worst_second(&[]), 0);
    assert_eq!(worst_second(&[0, 15, 30, 45]), 4);
    assert_eq!(worst_second(&[0, 15, 30, 45, 60]), 4);
    assert_eq!(worst_second(&[0, 60, 120]), 1);
    assert_eq!(worst_second(&[100, 20, 59, 21]), 3);
}

#[test]
fn mean_luminance_is_wcag_relative_luminance() {
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    let rect = Rect::new(0, 0, 4, 4);
    assert!(close(mean_luminance(&ground(4, 4, BLACK), rect), 0.0));
    let white = mean_luminance(&ground(4, 4, WHITE), rect);
    assert!(
        close(white, 0.05 * contrast(WHITE, BLACK) - 0.05),
        "{white}"
    );
    // Half white, half black.
    let mut canvas = ground(4, 4, BLACK);
    canvas.fill_rect(Rect::new(0, 0, 2, 4), WHITE);
    assert!(close(mean_luminance(&canvas, rect), white / 2.0));
    // Off the canvas is black; nothing is nothing.
    let wide = mean_luminance(&ground(4, 4, WHITE), Rect::new(0, 0, 8, 4));
    assert!(close(wide, white / 2.0));
    assert_eq!(mean_luminance(&canvas, Rect::new(0, 0, 0, 4)), 0.0);
}

#[test]
fn colours_lists_what_the_rect_shows() {
    let mut canvas = ground(8, 8, SPACE);
    canvas.fill_rect(Rect::new(0, 0, 2, 2), RED);
    canvas.fill_rect(Rect::new(6, 6, 2, 2), BLUE);
    let all = colours(&canvas, Rect::new(0, 0, 8, 8));
    assert_eq!(all, BTreeSet::from([SPACE, RED, BLUE]));
    let corner = colours(&canvas, Rect::new(0, 0, 3, 3));
    assert_eq!(corner, BTreeSet::from([SPACE, RED]));
    // Off the canvas adds nothing.
    assert_eq!(
        colours(&canvas, Rect::new(-4, -4, 5, 5)),
        BTreeSet::from([RED])
    );
}

#[test]
fn off_master_finds_ramps_and_blends() {
    let mut canvas = ground(8, 8, SPACE);
    assert!(off_master(&canvas, Rect::new(0, 0, 8, 8)).is_empty());
    canvas.set(3, 1, STEEL[2]);
    canvas.set(5, 1, STEEL[2]);
    canvas.blend_fine(Rect::new(2, 6, 1, 1), WHITE, Blend::Mix(Level::Half));
    let off = off_master(&canvas, Rect::new(0, 0, 8, 8));
    assert_eq!(off.len(), 2, "{off:?}");
    assert_eq!(off[0], (STEEL[2], (3, 1)));
    assert_eq!(off[1].1, (2, 6));
    assert!(off_master(&canvas, Rect::new(0, 2, 8, 4)).is_empty());
    // At render scale 2 a single blended fine pixel is found, at its
    // logical position.
    let mut fine = Canvas::with_scale(4, 4, 2);
    fine.blend_fine(Rect::new(5, 3, 1, 1), WHITE, Blend::Mix(Level::Half));
    assert_eq!(fine.get(2, 1), Some(BLACK), "the logical pixel hides it");
    let off = off_master(&fine, Rect::new(0, 0, 4, 4));
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].1, (2, 1));
    // At most a few are listed.
    let mut many = ground(16, 1, SPACE);
    for (x, &c) in STEEL.iter().chain(&STEEL).enumerate() {
        many.set(x as i32, 0, c);
    }
    let off = off_master(&many, Rect::new(0, 0, 16, 1));
    assert_eq!(off.len(), OFF_MASTER_SHOWN.min(STEEL.len()));
}

/// `n` screens, the first `over` with `colours` colours each and the
/// rest with 10.
fn screens(n: usize, over: usize, colours: usize) -> Vec<(String, BTreeSet<Rgb>)> {
    let set = |k: usize| (0..k).map(|i| (i as u8, 0, 0)).collect::<BTreeSet<Rgb>>();
    (0..n)
        .map(|i| (format!("s{i}"), set(if i < over { colours } else { 10 })))
        .collect()
}

/// [`check_colour_budget`] with the default numbers over `screens`.
fn budget(screens: &[(String, BTreeSet<Rgb>)]) -> Vec<String> {
    let named: Vec<(&str, BTreeSet<Rgb>)> = screens
        .iter()
        .map(|(n, s)| (n.as_str(), s.clone()))
        .collect();
    check_colour_budget(&named, FIELD_COLOURS, FIELD_SHARE, FIELD_MAX)
}

#[test]
fn the_colour_budget_takes_a_share_and_a_ceiling() {
    // One screen in ten over 32 is the share Skyfire allows.
    assert!(budget(&screens(10, 1, 36)).is_empty());
    let misses = budget(&screens(10, 2, 36));
    assert_eq!(misses.len(), 1);
    assert!(
        misses[0].starts_with("2 of 10 screens over 32"),
        "{misses:?}"
    );
    // No screen over 40, whatever the share.
    let misses = budget(&screens(100, 1, 41));
    assert_eq!(misses, ["s0: 41 colours on the field, over 40"]);
    assert!(budget(&screens(100, 1, 40)).is_empty());
    assert_eq!(budget(&[]), ["no screens to measure"]);
}

#[test]
fn check_hard_fails_at_scale_two_and_after_one_blend() {
    let mut canvas = ground(8, 8, SPACE);
    assert!(check_hard(&canvas).is_empty());
    canvas.blend_fine(Rect::new(0, 0, 1, 1), WHITE, Blend::Add(Level::Quarter));
    assert_eq!(check_hard(&canvas), ["1 blended pixels"]);
    canvas.reset_blended();
    assert!(check_hard(&canvas).is_empty());
    assert_eq!(
        check_hard(&Canvas::with_scale(8, 8, 2)),
        ["render scale 2, not 1"]
    );
}

#[test]
fn stands_out_is_symmetric_and_a_keyline_lifts_a_dark_body() {
    for (a, b, g) in [
        (NAVY, BLACK, GUNMETAL),
        (WHITE, RED, SPACE),
        (WINE, SKY, DUSK),
    ] {
        assert_eq!(stands_out(a, b, g), stands_out(b, a, g));
    }
    // A navy body melts into GUNMETAL; its BLACK keyline carries it.
    assert!(contrast(NAVY, GUNMETAL) < GRAPHICS);
    assert!(stands_out(NAVY, BLACK, GUNMETAL) >= GRAPHICS);
}

#[test]
fn check_stand_out_names_the_dead_band() {
    let pellet = [MAROON, WHITE, WHITE];
    let dart = [NAVY, NAVY, BLUE];
    let grounds = [GUNMETAL, DUSK];
    assert!(check_stand_out(&[("pellet", pellet)], &grounds, BLACK).is_empty());
    let misses = check_stand_out(&[("pellet", pellet), ("dart", dart)], &grounds, BLACK);
    assert_eq!(misses.len(), 2, "{misses:?}");
    assert!(misses[0].starts_with(&format!("dart on {DUSK:?}")));
    assert!(misses[1].starts_with("dart inside its keyline"));
}
