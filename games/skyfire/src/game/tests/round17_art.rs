//! Round seventeen's art (`plans/claude/skyfire-round17.md`, 2.6): the
//! reshaded dart under deuteranopia, the plate lamp, the armour pips
//! and the surge band. Track D fills it in.
//!
//! Phase 1: the NO-HIT lamp and the armour pip keep a mark's budget and
//! fit the boss plate's row one, stay off the bullets' hues, stand out
//! on every tone the plate's row sits on, and the lamp's lit and out
//! states differ by value and by shape, in normal sight and as each
//! dichromat sees it.
//!
//! Phase 2: the SURGE warning's band keeps a tile's budget and tiles the
//! field in both layouts, stays under the bullets' light and off their
//! hues, lets a bullet read on every step of it, points down by shape
//! and value, and marches without pulsing or flashing.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::palette::{KEYLINE, mark_ramps};
use crate::sprites::hibit_field::PELLET;
use crate::sprites::hibit_r17::{
    BAND, SURGE_BAND_FRAMES, SURGE_BAND_HOLD, armour_pips, no_hit_lamp, surge_band, surge_band_at,
};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::contrast;
use sandbox_ui::pixel::ramp::{self, Inks};

/// A HUD mark's budget (the trait sigil's, look spec section 4): at
/// most 6 colours.
const MARK_BUDGET: usize = 6;
/// Graphics against what they sit on (WCAG 1.4.11).
const GRAPHICS: f32 = 3.0;
/// Row one of the plate leaves room for this much, keyline included
/// (fine px): the lamp between the bar and the clock, the pip before
/// `ARMOUR 14S`.
const LAMP_ROOM: (i32, i32) = (24, 24);
const PIP_ROOM: (i32, i32) = (12, 16);

/// The art, its inks and the room it has on the plate.
fn marks() -> [(&'static str, RampSprite<'static>, Inks, (i32, i32)); 3] {
    [
        (
            "lamp lit",
            no_hit_lamp(true),
            mark_ramps::NO_HIT_LAMP,
            LAMP_ROOM,
        ),
        (
            "lamp out",
            no_hit_lamp(false),
            mark_ramps::NO_HIT_LAMP,
            LAMP_ROOM,
        ),
        (
            "armour pip",
            armour_pips(),
            mark_ramps::ARMOUR_PIP,
            PIP_ROOM,
        ),
    ]
}

/// The colours a mark draws, clear left out.
fn colours(art: &RampSprite, inks: &Inks) -> Vec<Rgb> {
    art.symbols()
        .into_iter()
        .map(|s| ink(s, inks).expect("a ramp symbol"))
        .collect()
}

/// What the plate's row sits on: the field's top, sky or deck, in every
/// zone's sky.
fn plate_tones() -> Vec<Rgb> {
    let mut tones: Vec<Rgb> = ramp::SKY[..4].to_vec();
    tones.extend(&ramp::DECK[..5]);
    for sky in crate::palette::SKIES {
        tones.extend([sky.core, sky.edge, sky.far]);
    }
    tones
}

/// Contrast as a dichromat (`matrix`) sees it.
fn seen_contrast(a: Rgb, b: Rgb, matrix: &[[f32; 3]; 3]) -> f32 {
    let (a, b) = (seen_lum(a, matrix), seen_lum(b, matrix));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Whether a symbol is opaque at `(x, y)`.
fn opaque(art: &RampSprite, x: i32, y: i32) -> bool {
    let (w, h) = art.size();
    (0..w).contains(&x) && (0..h).contains(&y) && art.row(y as usize)[x as usize] != b'.'
}

#[test]
fn the_plate_marks_keep_their_budget_and_room() {
    for (name, art, inks, room) in marks() {
        assert_eq!(art.check(), Ok(()), "{name}");
        let (w, h) = art.size();
        // Even sizes: whole art px at render scale 2.
        assert_eq!((w % RENDER_SCALE, h % RENDER_SCALE), (0, 0), "{name}");
        // Keyed one fine px round, it fits the plate's row.
        assert!(w + 2 <= room.0 && h + 2 <= room.1, "{name}: {w} x {h}");
        // Rule 7: at least 3 art px across.
        assert!(w.min(h) >= 3 * RENDER_SCALE, "{name}: {w} x {h}");
        let used = colours(&art, &inks);
        assert!(used.len() <= MARK_BUDGET, "{name}: {} colours", used.len());
        for color in used {
            assert!(ramp::is_15_bit(color), "{name}: {color:?}");
            // Rule B4: the bullets' hues are theirs alone.
            assert!(
                !ramp::ROSE[4..].contains(&color) && !ramp::VIOLET[4..].contains(&color),
                "{name}: {color:?} is a bullet's"
            );
        }
    }
    // The lamp's two states are one size, so it never jumps.
    assert_eq!(no_hit_lamp(true).size(), no_hit_lamp(false).size());
}

#[test]
fn the_plate_marks_stand_out_on_the_plate_row() {
    // Each mark's silhouette stands 3:1 off every tone under the plate
    // through its keyline or its own lightest rim, and its rim stands
    // 3:1 off the keyline, so the mark's shape reads inside the key: in
    // normal sight and as each dichromat sees it.
    let mut misses = Vec::new();
    for (name, art, inks, _) in marks() {
        let used = colours(&art, &inks);
        let rim = used
            .iter()
            .copied()
            .max_by(|a, b| {
                sandbox_ui::pixel::palette::luminance(*a)
                    .total_cmp(&sandbox_ui::pixel::palette::luminance(*b))
            })
            .expect("a colour");
        let mut check = |what: &str, read: f32| {
            if read < GRAPHICS {
                misses.push(format!("{name} {what}: {read:.2}"));
            }
        };
        check("rim on key", contrast(rim, KEYLINE));
        for (sight, matrix) in DICHROMATS {
            check(
                &format!("rim on key, {sight}"),
                seen_contrast(rim, KEYLINE, &matrix),
            );
        }
        for tone in plate_tones() {
            check(
                &format!("on {tone:?}"),
                contrast(KEYLINE, tone).max(contrast(rim, tone)),
            );
            for (sight, matrix) in DICHROMATS {
                let read =
                    seen_contrast(KEYLINE, tone, &matrix).max(seen_contrast(rim, tone, &matrix));
                check(&format!("on {tone:?}, {sight}"), read);
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_lamp_goes_out_by_value_and_by_shape() {
    let (lit, out) = (no_hit_lamp(true), no_hit_lamp(false));
    let inks = mark_ramps::NO_HIT_LAMP;
    let (w, h) = lit.size();
    // Value: the lens's body, the symbol most of it wears, lit is GOLD
    // and out is dark PLATE glass, 3:1 apart in any sight.
    let body = |art: &RampSprite| {
        let symbols: Vec<u8> = (0..h as usize).flat_map(|r| art.row(r).to_vec()).collect();
        let count = |s: u8| symbols.iter().filter(|&&x| x == s).count();
        let most = *art.symbols().iter().max_by_key(|&&s| count(s)).unwrap();
        ink(most, &inks).unwrap()
    };
    let (glow, dead) = (body(&lit), body(&out));
    assert_eq!(glow, inks[1][mark_ramps::LENS_LIT]);
    assert_eq!(dead, inks[0][mark_ramps::LENS_OUT]);
    assert!(contrast(glow, dead) >= 4.5, "{:.2}", contrast(glow, dead));
    for (sight, matrix) in DICHROMATS {
        let read = seen_contrast(glow, dead, &matrix);
        assert!(read >= GRAPHICS, "{sight}: {read:.2}");
    }
    // Shape: the lit lamp's rays stand off its four corners where the
    // out lamp is clear, a cluster of at least 6 fine px in each.
    let half = w / 2;
    for (cx, cy) in [(0, 0), (half, 0), (0, half), (half, half)] {
        let rays = (cy..cy + half)
            .flat_map(|y| (cx..cx + half).map(move |x| (x, y)))
            .filter(|&(x, y)| opaque(&lit, x, y) && !opaque(&out, x, y))
            .count();
        assert!(rays >= 6, "corner ({cx}, {cy}): {rays}");
    }
    // ...and the out lamp's crack crosses its lens: a line of the dead
    // glass's light step from the upper right to the lower left.
    let crack: Vec<(i32, i32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| out.row(y as usize)[x as usize] == b'3')
        .collect();
    let rows: Vec<i32> = crack.iter().map(|p| p.1).collect();
    assert!(rows.iter().max().unwrap() - rows.iter().min().unwrap() >= 3 * RENDER_SCALE);
    let first = crack.iter().min_by_key(|p| p.1).unwrap();
    let last = crack.iter().max_by_key(|p| p.1).unwrap();
    assert!(first.0 > last.0, "the crack runs down to the left");
    // Neither is round (rule B3: round and small means a bullet): the
    // lamp is a diamond, its middle rows wider than its top by its full
    // height's slope.
    let width = |art: &RampSprite, y: i32| (0..w).filter(|&x| opaque(art, x, y)).count();
    assert_eq!(width(&out, 2), 2, "the diamond's tip");
    assert_eq!(width(&out, h / 2), 16, "the diamond's waist");
}

// Phase 2: the SURGE warning's hazard band.

/// A tile's colour budget (look spec section 4).
const TILE_BUDGET: usize = 5;
/// Game steps a second.
const STEPS_PER_SECOND: f32 = 60.0;
/// The flash limit: at most this many flashes a second.
const FLASHES: f32 = 3.0;

/// Every frame of the band as art.
fn band_frames() -> Vec<RampSprite<'static>> {
    BAND.iter().map(|rows| RampSprite::new(rows)).collect()
}

#[test]
fn the_surge_band_keeps_a_tiles_budget_and_tiles_the_field() {
    let inks = mark_ramps::SURGE_BAND;
    let (w, h) = surge_band().size();
    assert_eq!(surge_band().row(9), RampSprite::new(&BAND[0]).row(9));
    // Whole art px, and twenty tiles span the field in both layouts.
    assert_eq!((w % RENDER_SCALE, h % RENDER_SCALE), (0, 0));
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect().w * RENDER_SCALE;
        assert_eq!(field % w, 0, "{field} fine across");
        assert_eq!(field / w, 20);
    }
    // Rule 7: the band is at least 8 art px tall, its chevron 8 wide.
    assert!(h >= 8 * RENDER_SCALE, "{h}");
    for (i, art) in band_frames().iter().enumerate() {
        assert_eq!(art.check(), Ok(()), "frame {i}");
        assert_eq!(art.size(), (w, h), "frame {i}");
        let used = colours(art, &inks);
        assert!(used.len() <= TILE_BUDGET, "frame {i}: {}", used.len());
        for color in used {
            assert!(ramp::is_15_bit(color), "{color:?}");
            assert!(
                !ramp::ROSE[4..].contains(&color) && !ramp::VIOLET[4..].contains(&color),
                "frame {i}: {color:?} is a bullet's"
            );
        }
        // Seamless: each row's two ends wear the same step, so the
        // tiles join without a seam, and the band is opaque.
        for y in 0..h as usize {
            let row = art.row(y);
            assert_eq!(row[0], row[w as usize - 1], "frame {i} row {y}");
            assert!(!row.contains(&b'.'), "frame {i} row {y}");
        }
    }
}

#[test]
fn the_surge_band_stays_under_the_bullets() {
    let inks = mark_ramps::SURGE_BAND;
    let lum = sandbox_ui::pixel::palette::luminance;
    let body = crate::palette::PELLET[1];
    let core = crate::palette::PELLET[2];
    let mut tones: Vec<Rgb> = Vec::new();
    for art in band_frames() {
        tones.extend(colours(&art, &inks));
    }
    tones.sort_unstable();
    tones.dedup();
    let lit = inks[0][mark_ramps::BAND_LIT];
    assert!(tones.contains(&lit));
    for &tone in &tones {
        // Value hierarchy: no band step as light as a pellet's body.
        assert!(lum(tone) < lum(body), "{tone:?}");
        assert!(lum(tone) <= lum(lit), "{tone:?} over the lit rail");
        // B2: a bullet over the band reads by its keyline or its core.
        let read = contrast(KEYLINE, tone).max(contrast(core, tone));
        assert!(read >= 4.5, "{tone:?}: {read:.2}");
        for (sight, matrix) in DICHROMATS {
            let read =
                seen_contrast(KEYLINE, tone, &matrix).max(seen_contrast(core, tone, &matrix));
            assert!(read >= GRAPHICS, "{sight} {tone:?}: {read:.2}");
        }
    }
}

/// Where the chevron's steps (2 to 4) sit in a frame, under the rails.
fn chevron(art: &RampSprite) -> Vec<(i32, i32)> {
    let (w, h) = art.size();
    (2..h - 2)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| matches!(art.row(y as usize)[x as usize], b'2'..=b'4'))
        .collect()
}

#[test]
fn the_surge_band_points_down_by_shape_and_value() {
    let inks = mark_ramps::SURGE_BAND;
    let dark = inks[0][mark_ramps::BAND_DARK];
    let body = inks[0][mark_ramps::BAND_CHEVRON];
    let lit = inks[0][mark_ramps::BAND_LIT];
    // Value: the chevron's body and the lit rail stand 3:1 off the
    // strip's dark, in any sight, so the shape reads in greyscale.
    for (what, c) in [("chevron", body), ("rail", lit)] {
        assert!(contrast(c, dark) >= GRAPHICS, "{what}");
        for (sight, matrix) in DICHROMATS {
            let read = seen_contrast(c, dark, &matrix);
            assert!(read >= GRAPHICS, "{what}, {sight}: {read:.2}");
        }
    }
    for (i, art) in band_frames().iter().enumerate() {
        let cells = chevron(art);
        let (w, _) = art.size();
        // Mirror-symmetric in silhouette.
        for &(x, y) in &cells {
            assert!(cells.contains(&(w - 1 - x, y)), "frame {i} ({x}, {y})");
        }
        // A V: each row's span narrows going down to a tip 2 fine px
        // wide, from arms 16 fine px (8 art) across.
        let mut rows: Vec<i32> = cells.iter().map(|c| c.1).collect();
        rows.dedup();
        let span = |y: i32| {
            let xs: Vec<i32> = cells.iter().filter(|c| c.1 == y).map(|c| c.0).collect();
            xs.iter().max().unwrap() - xs.iter().min().unwrap() + 1
        };
        assert_eq!(span(rows[0]), 16, "frame {i}");
        assert_eq!(span(*rows.last().unwrap()), 2, "frame {i}");
        for pair in rows.windows(2) {
            assert!(span(pair[1]) <= span(pair[0]), "frame {i}");
        }
        // Light from the top left: every column's lowest chevron pixel
        // is shaded, and the rising right arm's upper edge is lit.
        for x in 0..w {
            let ys: Vec<i32> = cells.iter().filter(|c| c.0 == x).map(|c| c.1).collect();
            let (Some(&hi), Some(&lo)) = (ys.iter().min(), ys.iter().max()) else {
                continue;
            };
            assert_eq!(art.row(lo as usize)[x as usize], b'2', "frame {i} x {x}");
            if x >= w / 2 {
                assert_eq!(art.row(hi as usize)[x as usize], b'4', "frame {i} x {x}");
            }
        }
    }
}

#[test]
fn the_surge_band_marches_without_flashing() {
    let frames = band_frames();
    let (w, h) = frames[0].size();
    let histogram = |art: &RampSprite| {
        let mut n = [0usize; 8];
        for y in 0..h as usize {
            for &s in art.row(y) {
                n[(s - b'0') as usize] += 1;
            }
        }
        n
    };
    for (i, art) in frames.iter().enumerate() {
        // The band's light never pulses: every frame wears each step on
        // as many pixels.
        assert_eq!(histogram(art), histogram(&frames[0]), "frame {i}");
        // A march down: the next frame's chevron is this one's, one fine
        // px lower.
        if let Some(next) = frames.get(i + 1) {
            let moved: Vec<(i32, i32)> = chevron(art).iter().map(|&(x, y)| (x, y + 1)).collect();
            assert_eq!(chevron(next), moved, "frame {i}");
        }
    }
    // Per pixel, a flash is a swing between the dark steps (0, 1) and
    // the light ones (3, 4) and back: at most one a cycle, and the
    // cycles come under the flash limit.
    let light = |s: u8| match s {
        b'0' | b'1' => Some(false),
        b'3' | b'4' => Some(true),
        _ => None,
    };
    let mut worst = 0;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let states: Vec<bool> = frames.iter().filter_map(|f| light(f.row(y)[x])).collect();
            let swings = (0..states.len())
                .filter(|&k| states[k] != states[(k + 1) % states.len()])
                .count();
            worst = worst.max(swings);
        }
    }
    assert!(worst <= 2, "{worst} swings a cycle");
    let cycles = STEPS_PER_SECOND / (SURGE_BAND_HOLD as f32 * SURGE_BAND_FRAMES as f32);
    assert!(
        cycles * (worst as f32 / 2.0) <= FLASHES,
        "{cycles} a second"
    );
    // `surge_band_at` walks the frames at the hold.
    for step in 0..2 * SURGE_BAND_HOLD * SURGE_BAND_FRAMES as u64 {
        let frame = (step / SURGE_BAND_HOLD) as usize % SURGE_BAND_FRAMES;
        let rows = RampSprite::new(&BAND[frame]);
        for y in 0..h as usize {
            assert_eq!(surge_band_at(step).row(y), rows.row(y), "step {step}");
        }
    }
}

/// The surge band's preview sheets, written only when `RUSTGAME_SHOTS`
/// names a folder:
/// - `skyfire-surge-band`: the frames in turn, tiled across a 240 px
///   field at 1x, on every sky mood's gradient and on each station deck's
///   dark and light step, a keyed pellet over the band and one under it;
///   then two tiles of each frame at 4x;
/// - `skyfire-surge-<layout>`: a game in play with the band, frame 0,
///   over the field's top edge.
#[test]
fn surge_band_sheets() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    let inks = mark_ramps::SURGE_BAND;
    let (tw, th) = surge_band().size();
    let field_w = 240;
    let cell = 40;
    let grounds: Vec<Vec<Rgb>> = crate::palette::SKIES
        .iter()
        .map(|sky| sky.rows.to_vec())
        .chain(
            [Theme::Outpost, Theme::Refinery, Theme::Fortress]
                .into_iter()
                .flat_map(|t| {
                    let hull = crate::palette::tiles(t).hull;
                    [vec![hull[1]; 2], vec![hull[hull.len() - 1]; 2]]
                }),
        )
        .collect();
    let rows = grounds.len() as i32;
    let big = 4;
    let big_h = th / k * big + 8;
    let w = field_w + 8;
    let h = rows * cell + SURGE_BAND_FRAMES as i32 * big_h + 8;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    canvas.fill_rect(area, sandbox_ui::pixel::palette::BLACK);
    let pellet = RampSprite::new(&PELLET[0]);
    let pellet_inks = crate::palette::field_ramps::PELLET_INKS;
    for (row, ground) in grounds.iter().enumerate() {
        let top = 4 + row as i32 * cell;
        let strip = Rect::new(4, top, field_w, cell - 4);
        crate::backdrop::smooth_rows(&mut canvas, strip, ground, area);
        let art = RampSprite::new(&BAND[row % SURGE_BAND_FRAMES]);
        for t in 0..field_w * k / tw {
            art.draw(
                &mut canvas,
                (4 * k + t * tw, top * k),
                &inks,
                Look::PLAIN,
                area,
            );
        }
        // A pellet over the band and one under it, drawn last (B1).
        for (x, y) in [(60, top + 5), (180, top + 24)] {
            let at = pellet.centred_at((x * k, y * k), Look::PLAIN);
            pellet.draw_keyed(&mut canvas, at, &pellet_inks, Look::PLAIN, KEYLINE, area);
        }
    }
    // 4x: two tiles of each frame.
    let tile_area = Rect::new(0, 0, 2 * tw / k, th / k);
    for (i, frame) in BAND.iter().enumerate() {
        let mut tile = Canvas::with_scale(tile_area.w, tile_area.h, k);
        let art = RampSprite::new(frame);
        for t in 0..2 {
            art.draw(&mut tile, (t * tw, 0), &inks, Look::PLAIN, tile_area);
        }
        let y0 = (rows * cell + 4 + i as i32 * big_h) * k;
        for yy in 0..th {
            for xx in 0..2 * tw {
                let c = tile.get_fine(xx, yy).unwrap();
                canvas.fill_fine(Rect::new(4 * k + xx * big, y0 + yy * big, big, big), c);
            }
        }
    }
    shots.save("surge-band", &canvas);

    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut game = playing();
        for _ in 0..240 {
            game.step(NOTHING);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let field = layout.field_rect();
        let art = surge_band();
        for t in 0..field.w * k / tw {
            let at = (field.x * k + t * tw, field.y * k);
            art.draw(&mut canvas, at, &inks, Look::PLAIN, field);
        }
        shots.save(&format!("surge-{name}"), &canvas);
    }
}
