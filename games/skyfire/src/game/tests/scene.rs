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

/// A hi-bit scene sprite: name, frames, inks, colour budget and size in
/// field px.
type SceneArt = (
    String,
    Vec<&'static [&'static str]>,
    sandbox_ui::pixel::Inks,
    usize,
    (i32, i32),
);

/// Every hi-bit scene sprite off the field.
fn scene_art() -> Vec<SceneArt> {
    use crate::sprites::hibit_scene::SHARD;
    let mut all: Vec<SceneArt> = Vec::new();
    for node in draw::NODES {
        let name = format!("node {node:?}");
        let rows = draw::node_icon(node);
        all.push((name, vec![rows], palette::node(node), 12, (16, 16)));
    }
    for (name, rows, inks) in draw::wall::ART {
        let size = (rows[0].len() as i32 / 2, rows.len() as i32 / 2);
        all.push((name.to_string(), vec![rows], inks, 12, size));
    }
    for elite in [Elite::Armoured, Elite::Shielded, Elite::Gunner] {
        let (rows, inks) = palette::elite(elite);
        all.push((format!("pip {elite:?}"), vec![rows], inks, 6, (5, 5)));
    }
    let shards = SHARD.iter().map(|f| &f[..]).collect();
    all.push(("shard".into(), shards, scene_ramps::SHARD, 8, (3, 3)));
    all
}

#[test]
fn every_scene_sprite_keeps_its_budget() {
    // Spec section 4: well-formed ramp art within its colour budget,
    // twice its field size in symbols at render scale 2, and never the
    // enemy bullets' light ROSE and VIOLET steps (rule B4).
    use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
    let k = RENDER_SCALE;
    for (name, frames, inks, budget, (w, h)) in scene_art() {
        for rows in frames {
            let art = RampSprite::new(rows);
            assert_eq!(art.check(), Ok(()), "{name}");
            assert!(art.symbols().len() <= budget, "{name}: {:?}", art.symbols());
            assert_eq!(art.size(), (w * k, h * k), "{name}");
            for symbol in art.symbols() {
                let color = ink(symbol, &inks).unwrap();
                assert!(!crate::palette::field_ramps::bullet_only(color), "{name}");
            }
        }
    }
}

#[test]
fn the_route_icons_differ_by_shape_and_read_on_the_panels() {
    // Each stop's icon is its own silhouette (colour is never the only
    // cue), and its lit steps stand 3:1 off the panel it sits on.
    use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
    let mask = |rows: &[&str]| -> Vec<bool> {
        rows.iter()
            .flat_map(|r| r.bytes().map(|b| b != b'.'))
            .collect()
    };
    for (i, a) in draw::NODES.iter().enumerate() {
        for b in &draw::NODES[i + 1..] {
            let (ma, mb) = (mask(draw::node_icon(*a)), mask(draw::node_icon(*b)));
            assert_ne!(ma, mb, "{a:?} {b:?}");
        }
        let art = RampSprite::new(draw::node_icon(*a));
        let inks = palette::node(*a);
        let lightest = art
            .symbols()
            .into_iter()
            .filter_map(|s| ink(s, &inks))
            .fold(0.0f32, |m, c| m.max(luminance(c)));
        for fill in scene_ramps::PANEL {
            let read = (lightest + 0.05) / (luminance(fill) + 0.05);
            assert!(read >= 3.0, "{a:?} on {fill:?}: {read:.2}");
        }
    }
}

#[test]
fn the_shield_breaks_into_glass_shards() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // The shards are hi-bit GLASS (its light steps while fresh), and
    // the elite pips' shapes differ by kind.
    use sandbox_ui::pixel::ramp::GLASS;
    let layout = portrait();
    let mut game = playing();
    game.banners.live = None;
    let at = game.field.ship.pos();
    game.shatter = Some(crate::game::Shatter {
        x: at.0,
        y: at.1,
        step: game.steps,
    });
    let glass = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let (w, h) = canvas.fine_size();
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| GLASS[5..].contains(&canvas.get_fine(x, y).unwrap()))
            .count()
    };
    let with = glass(&game);
    game.shatter = None;
    let without = glass(&game);
    // Twelve shards of 3 x 3 field px, a few light glass pixels each.
    assert!(with >= without + 12 * 4, "{with} against {without}");
    let shapes: Vec<&[&str]> = [Elite::Armoured, Elite::Shielded, Elite::Gunner]
        .iter()
        .map(|&e| palette::elite(e).0)
        .collect();
    assert!(shapes[0] != shapes[1] && shapes[1] != shapes[2] && shapes[0] != shapes[2]);
}
