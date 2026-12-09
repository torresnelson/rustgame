//! The hi-bit scene (round fifteen's critique, item 6): the smooth sky
//! that warms with the danger over the whole field, the panels' and
//! plates' smooth fills, the station decks' shadow and parallax, and
//! the art the restyle had left at 8 bits.

use super::*;
use crate::game::draw::RENDER_SCALE;
use crate::palette::scene_ramps;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::{DIM, contrast, luminance};
use sandbox_ui::pixel::ramp::{self, SKY};

/// The colours of fine row `y` of `canvas` between fine `x0` and `x1`.
fn row_colours(canvas: &Canvas, y: i32, (x0, x1): (i32, i32)) -> Vec<Rgb> {
    let mut colours: Vec<Rgb> = (x0..x1).filter_map(|x| canvas.get_fine(x, y)).collect();
    colours.sort_unstable();
    colours.dedup();
    colours
}

/// A 5-bit channel step between two 15-bit colours, the largest of the
/// three.
fn step(a: Rgb, b: Rgb) -> i32 {
    let d = |x: u8, y: u8| (i32::from(x >> 3) - i32::from(y >> 3)).abs();
    d(a.0, b.0).max(d(a.1, b.1)).max(d(a.2, b.2))
}

/// The sky alone in `mood` on a full field.
fn sky(mood: usize) -> Canvas {
    let mut canvas = Canvas::with_scale(240, 320, RENDER_SCALE);
    let skies = backdrop::Skies {
        now: palette::SKIES[mood],
        blend: None,
    };
    backdrop::draw_sky(&mut canvas, Rect::new(0, 0, 240, 320), skies);
    canvas
}

#[test]
fn the_sky_is_smooth_with_no_band() {
    // One line colour a fine row: neighbouring rows differ by at most
    // one 5-bit step of a channel (an ordered dither joins them), every
    // row holds at most two colours, every colour is 15-bit, and the
    // sky has many lines, not four bands.
    let k = RENDER_SCALE;
    for mood in 0..palette::SKIES.len() {
        let canvas = sky(mood);
        let mut lines = Vec::new();
        for y in 0..320 * k {
            let colours = row_colours(&canvas, y, (0, 240 * k));
            assert!(colours.len() <= 2, "mood {mood} row {y}: {colours:?}");
            if let [a, b] = colours[..] {
                assert!(step(a, b) <= 1, "mood {mood} row {y}: {a:?} {b:?}");
            }
            for &c in &colours {
                assert!(ramp::is_15_bit(c), "{c:?}");
                if lines.last() != Some(&c) && !lines.contains(&c) {
                    lines.push(c);
                }
            }
        }
        for pair in lines.windows(2) {
            assert!(step(pair[0], pair[1]) <= 1, "mood {mood}: {pair:?}");
        }
        assert!(lines.len() >= 8, "mood {mood}: {} lines", lines.len());
        // No flat run is taller than a quarter of the field.
        let mut run = 0;
        let mut longest = 0;
        let mut last = None;
        for y in 0..320 * k {
            let colours = row_colours(&canvas, y, (0, 240 * k));
            run = if Some(&colours) == last.as_ref() {
                run + 1
            } else {
                1
            };
            longest = longest.max(run);
            last = Some(colours);
        }
        assert!(longest <= 80 * k, "mood {mood}: a band {longest} rows tall");
    }
}

#[test]
fn the_danger_warms_the_whole_sky() {
    // From calm to fury the sky's middle and its top both change hue
    // toward red, never above the backdrop's ceiling for the sky (SKY
    // step 3); every line colour is under it.
    let k = RENDER_SCALE;
    let ceiling = luminance(SKY[3]);
    // Warmth as the hue turning from blue (240) through violet and wine
    // to red (360) and ember past it.
    let warmth = |(r, g, b): Rgb| {
        let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let hue = if max == min {
            0.0
        } else if max == r {
            60.0 * ((g - b) / (max - min)).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / (max - min) + 2.0)
        } else {
            60.0 * ((r - g) / (max - min) + 4.0)
        };
        if hue < 180.0 { hue + 360.0 } else { hue }
    };
    for row in [0, 80, 160, 240] {
        let at = |mood| sky(mood).get_fine(120 * k, row * k).unwrap();
        let (calm, fury) = (at(0), at(3));
        assert!(
            warmth(fury) >= warmth(calm) + 60.0,
            "row {row}: {calm:?} {fury:?}"
        );
        // Each mood as warm as the last or warmer.
        let moods: Vec<f32> = (0..4).map(|m| warmth(at(m))).collect();
        assert!(
            moods.windows(2).all(|p| p[1] >= p[0]),
            "row {row}: {moods:?}"
        );
    }
    for sky in palette::SKIES {
        for c in sky.rows {
            assert!(luminance(c) <= ceiling + 1e-6, "{c:?}");
            assert!(ramp::is_15_bit(c), "{c:?}");
        }
    }
    // A change of mood passes through the halfway colours.
    let half = backdrop::sky_rows(backdrop::Skies {
        now: palette::SKIES[0],
        blend: Some(palette::SKIES[3]),
    });
    for (i, c) in half.into_iter().enumerate() {
        let (a, b) = (palette::SKIES[0].rows[i], palette::SKIES[3].rows[i]);
        assert!(
            step(a, c) <= step(a, b) && step(c, b) <= step(a, b),
            "{c:?}"
        );
    }
}

#[test]
fn the_sky_on_the_field_follows_the_danger() {
    // The whole backdrop at danger 0 and at 10 (sky, nebula, stars,
    // planet, haze, as the field draws it): the field's middle column
    // differs on nearly every row, not only at the edges.
    let k = RENDER_SCALE;
    let area = Rect::new(0, 0, 240, 320);
    let middle = |d: u32| {
        let mut canvas = Canvas::with_scale(240, 320, k);
        let skies = backdrop::Skies {
            now: palette::SKIES[palette::mood(d)],
            blend: None,
        };
        backdrop::draw_sky(&mut canvas, area, skies);
        let planet = palette::planet(Theme::Outpost);
        backdrop::draw(&mut canvas, area, (300.0, 0.0, 0), planet, skies, false);
        (0..320 * k)
            .map(|y| canvas.get_fine(120 * k, y).unwrap())
            .collect::<Vec<_>>()
    };
    let (calm, fury) = (middle(0), middle(10));
    let differ = calm.iter().zip(&fury).filter(|(a, b)| a != b).count();
    assert!(differ * 10 >= calm.len() * 9, "{differ} of {}", calm.len());
}

#[test]
fn panels_fill_smoothly_and_dim_text_reads_on_every_row() {
    // A panel's fill runs from SKY step 1 to step 0 in single 5-bit
    // steps, dithered at each, so no edge crosses its text; DIM (help,
    // labels) and WHITE stand 4.5:1 off every colour of every row.
    let k = RENDER_SCALE;
    let rect = Rect::new(4, 4, 200, 120);
    let mut canvas = Canvas::with_scale(210, 130, k);
    draw::draw_box(&mut canvas, rect, None);
    let inside = ((rect.x + 3) * k, (rect.x + rect.w - 3) * k);
    let mut lines = Vec::new();
    for y in (rect.y + 3) * k..(rect.y + rect.h - 3) * k {
        let colours = row_colours(&canvas, y, inside);
        assert!(colours.len() <= 2, "row {y}: {colours:?}");
        for c in colours {
            for text in [DIM, sandbox_ui::pixel::palette::WHITE] {
                let read = contrast(text, c);
                assert!(read >= 4.5, "{text:?} on {c:?} row {y}: {read:.2}");
            }
            if !lines.contains(&c) {
                lines.push(c);
            }
        }
    }
    assert!(lines.len() >= 3, "{lines:?}");
    for pair in lines.windows(2) {
        assert!(step(pair[0], pair[1]) <= 1, "{pair:?}");
    }
    assert_eq!(scene_ramps::PANEL, [SKY[1], SKY[0]]);
}

#[test]
fn banner_plates_fill_smoothly() {
    // A banner's plate body is one smooth gradient, not two halves.
    let k = RENDER_SCALE;
    let band = Rect::new(0, 10, 200, 40);
    let mut canvas = Canvas::with_scale(200, 60, k);
    let area = Rect::new(0, 0, 200, 60);
    let plate = crate::palette::cast_ramps::PLATE_PLAIN;
    draw::framed_plate(&mut canvas, band, &plate, 0, area);
    let mut lines = Vec::new();
    // Between the rims (3 rows) and the foot (4 rows).
    for y in (band.y + 3) * k..(band.y + band.h - 4) * k {
        for c in row_colours(&canvas, y, (0, 200 * k)) {
            if !lines.contains(&c) {
                lines.push(c);
            }
        }
    }
    assert!(lines.len() > 2, "{lines:?}");
    for pair in lines.windows(2) {
        assert!(step(pair[0], pair[1]) <= 1, "{pair:?}");
    }
}
