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
//!
//! Phase 3: the CRIMSON dart reads 3:1 off the sky as a deuteranope
//! sees it (G15), keeps its light from the top left, and stays darker
//! than the sweeper.
//!
//! Phase 4: the champion crown keeps a mark's budget and fills the
//! mark's plate, its three points are 3 art px, it stands out on its
//! plate and on what the plate sits on, and the three tints' crowns tell
//! apart by value in normal sight and as each dichromat sees them.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::game::draw::plate;
use crate::palette::{KEYLINE, mark_ramps};
use crate::sprites::hibit_field::PELLET;
use crate::sprites::hibit_r17::{
    BAND, SURGE_BAND_FRAMES, SURGE_BAND_HOLD, armour_pips, champion_crown, no_hit_lamp, surge_band,
    surge_band_at,
};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Look;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::contrast;
use sandbox_ui::pixel::ramp::{self, Inks};
use skyfire_core::Tint;

/// A HUD mark's budget (the trait sigil's, look spec section 4): at
/// most 6 colours.
const MARK_BUDGET: usize = 6;
/// Graphics against what they sit on (WCAG 1.4.11): the kit's.
use sandbox_ui::pixel::measure::GRAPHICS;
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

// Phase 3: the CRIMSON dart (2.6, G15).

/// G15: the share of a dart's CRIMSON pixels that must stand 3:1 off
/// every sky step (SKY 0 to 3) as a deuteranope sees them, in percent
/// (round 16: 154 of 236, 65 %).
const DART_READS: usize = 80;

/// The CRIMSON steps (the first ramp, `0`-`7`) of one frame of a cast
/// sprite, with their column.
fn first_ramp_steps(frame: &[&str]) -> Vec<(usize, usize)> {
    frame
        .iter()
        .flat_map(|row| row.bytes().enumerate())
        .filter(|(_, b)| b.is_ascii_digit())
        .map(|(x, b)| (x, usize::from(b - b'0')))
        .collect()
}

/// The deuteranopia matrix.
fn deuteranopia() -> [[f32; 3]; 3] {
    DICHROMATS
        .iter()
        .find(|(name, _)| *name == "deuteranopia")
        .expect("the deuteranopia matrix")
        .1
}

#[test]
fn the_dart_reads_on_the_sky_as_a_deuteranope_sees_it() {
    // G15, measured on the real art and inks: in each frame at least
    // 80 % of the dart's CRIMSON pixels stand 3:1 off every sky step
    // under the deuteranopia matrix.
    let matrix = deuteranopia();
    let crimson = crate::palette::cast_ramps::DART[0];
    let reads = |step: usize| {
        ramp::SKY[..4]
            .iter()
            .all(|&sky| seen_contrast(crimson[step], sky, &matrix) >= GRAPHICS)
    };
    for (i, frame) in crate::sprites::hibit_cast::DART.iter().enumerate() {
        let steps = first_ramp_steps(frame);
        let read = steps.iter().filter(|&&(_, s)| reads(s)).count();
        println!("dart frame {i}: {read} of {} read", steps.len());
        assert!(
            read * 100 >= DART_READS * steps.len(),
            "frame {i}: {read} of {} CRIMSON pixels at 3:1",
            steps.len()
        );
    }
}

#[test]
fn the_dart_is_lit_from_the_top_left() {
    // The lift keeps the light: no blade on step 2, step 1 only as the
    // shadow rim down the right side (and the tail's slot under the
    // canopy, one column left of the middle), and the left blade lighter
    // on average than the right one.
    for (i, frame) in crate::sprites::hibit_cast::DART.iter().enumerate() {
        let steps = first_ramp_steps(frame);
        let half = frame[0].len() / 2;
        assert!(steps.iter().all(|&(_, s)| s != 2), "frame {i}: step 2");
        assert!(
            steps.iter().all(|&(x, s)| s != 1 || x + 1 >= half),
            "frame {i}: step 1 on the lit side"
        );
        let mean = |left: bool| {
            let side: Vec<usize> = steps
                .iter()
                .filter(|&&(x, _)| (x < half) == left)
                .map(|&(_, s)| s)
                .collect();
            side.iter().sum::<usize>() as f32 / side.len() as f32
        };
        let (left, right) = (mean(true), mean(false));
        println!("dart frame {i}: left {left:.2}, right {right:.2}");
        assert!(
            left >= right + 0.5,
            "frame {i}: left {left:.2}, right {right:.2}"
        );
    }
}

#[test]
fn the_dart_stays_darker_than_the_sweeper() {
    // The lift keeps the dart apart from the sweeper by value as well as
    // by shape: the sweeper's body stays at least 1.4:1 lighter on
    // average, in normal sight and as each dichromat sees them.
    use crate::palette::cast_ramps;
    use crate::sprites::hibit_cast::{DART, SWEEPER};
    let normal = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let body = |frame: &[&str], inks: &Inks, matrix: &[[f32; 3]; 3]| {
        let steps = first_ramp_steps(frame);
        steps
            .iter()
            .map(|&(_, s)| seen_lum(inks[0][s], matrix))
            .sum::<f32>()
            / steps.len() as f32
    };
    for (name, matrix) in std::iter::once(("normal", normal)).chain(DICHROMATS) {
        for i in 0..2 {
            let dart = body(&DART[i], &cast_ramps::DART, &matrix);
            let sweeper = body(&SWEEPER[i], &cast_ramps::SWEEPER, &matrix);
            let apart = (sweeper + 0.05) / (dart + 0.05);
            println!("{name} frame {i}: sweeper over dart {apart:.2}");
            assert!(apart >= 1.4, "{name} frame {i}: {apart:.2}");
        }
    }
}

/// The dart's preview sheets, written only when `RUSTGAME_SHOTS` names
/// a folder:
/// - `skyfire-dart-sheet`: on every sky mood's gradient and on each
///   station deck's dark and light hull step, the dart's two frames, a
///   sweeper and a keyed pellet at 1x, then the two frames and the
///   sweeper at 4x on SKY 2 (greyscale and deuteranopia views are made
///   from it outside the test);
/// - `skyfire-darts-sky-<layout>` and `skyfire-darts-hull-<layout>`: a
///   game in play with darts over the sky and over a station.
#[test]
fn dart_sheets() {
    use crate::palette::cast_ramps;
    use crate::sprites::hibit_cast::{DART, SWEEPER};
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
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
    let cell = 20;
    let big = 4;
    let (aw, ah) = RampSprite::new(&DART[0]).size();
    // A 4x tile: the art and a margin of 1 logical px all round.
    let big_w = (aw / k + 2) * big + 4;
    let w = (3 * big_w).max(110) + 8;
    let h = grounds.len() as i32 * cell + (ah / k + 2) * big + 12;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    canvas.fill_rect(area, sandbox_ui::pixel::palette::BLACK);
    let pellet = RampSprite::new(&PELLET[0]);
    let pellet_inks = crate::palette::field_ramps::PELLET_INKS;
    let cast: [(&[&str], Inks); 3] = [
        (&DART[0], cast_ramps::DART),
        (&DART[1], cast_ramps::DART),
        (&SWEEPER[0], cast_ramps::SWEEPER),
    ];
    for (row, ground) in grounds.iter().enumerate() {
        let top = 4 + row as i32 * cell;
        let strip = Rect::new(4, top, w - 8, cell - 2);
        crate::backdrop::smooth_rows(&mut canvas, strip, ground, area);
        for (i, (rows, inks)) in cast.iter().enumerate() {
            let art = RampSprite::new(rows);
            let at = ((8 + i as i32 * 20) * k, (top + 3) * k);
            art.draw_keyed(&mut canvas, at, inks, Look::PLAIN, KEYLINE, area);
        }
        let at = pellet.centred_at((76 * k, (top + 9) * k), Look::PLAIN);
        pellet.draw_keyed(&mut canvas, at, &pellet_inks, Look::PLAIN, KEYLINE, area);
    }
    let y0 = 8 + grounds.len() as i32 * cell;
    for (i, (rows, inks)) in cast.iter().enumerate() {
        let art = RampSprite::new(rows);
        let (sw, sh) = art.size();
        let tile_area = Rect::new(0, 0, sw / k + 2, sh / k + 2);
        let mut tile = Canvas::with_scale(tile_area.w, tile_area.h, k);
        tile.fill_rect(tile_area, ramp::SKY[2]);
        art.draw_keyed(&mut tile, (k, k), inks, Look::PLAIN, KEYLINE, tile_area);
        let x0 = (4 + i as i32 * big_w) * k;
        for yy in 0..tile_area.h * k {
            for xx in 0..tile_area.w * k {
                let c = tile.get_fine(xx, yy).unwrap();
                canvas.fill_fine(Rect::new(x0 + xx * big, y0 * k + yy * big, big, big), c);
            }
        }
    }
    shots.save("dart-sheet", &canvas);

    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut game = playing();
        game.field.script.clear();
        game.field.leg = Leg::Waves;
        game.field.ship.invulnerable = u32::MAX;
        game.field.spawn(Wave::Vee { x: 120.0, arm: 3 }, None);
        game.field.spawn(Wave::Column { x: 60.0, count: 3 }, None);
        game.field.spawn(
            Wave::Sweep {
                left: true,
                y: 90.0,
                count: 3,
            },
            None,
        );
        for _ in 0..80 {
            game.step(NOTHING);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        shots.save(&format!("darts-sky-{name}"), &canvas);

        let mut game = over_hull(1);
        for _ in 0..70 {
            game.step(NOTHING);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        shots.save(&format!("darts-hull-{name}"), &canvas);
    }
}

// Phase 4: the champion crown (`plate::MARK`).

/// Every screen the champion crown stands on, in both layouts, written
/// only when `RUSTGAME_SHOTS` names a folder (`skyfire-crown-*`): the
/// boss plate of each tint's champion, the map with a beacon offered
/// (the tag dim) and under the cursor (the tag lit, the beacon plate's
/// corner and the pay line), a real beacon's tint, the DIVE card's boss
/// row and the HUD's zone box with the beacon lit.
#[test]
fn crown_screens() {
    use super::round16_ui::{armed_gate, beacon_map, deep, lit, real_beacon_map};
    use super::round17_ui::boss_fight;
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-crown") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        for tint in [Tint::Ember, Tint::Quick, Tint::Gilt] {
            let mut champion = boss_fight(5, 4);
            champion.field.boss.as_mut().unwrap().crown(tint);
            shot(&champion, &format!("plate-{}", tint.name().to_lowercase()));
        }
        let (mut map, _) = beacon_map(0);
        map.steps = 0;
        shot(&map, "map-offered");
        let (mut on, _) = beacon_map(1);
        on.steps = 0;
        shot(&on, "map-cursor");
        let (mut real, lane) = real_beacon_map(4);
        real.steps = 0;
        let choices = real.field.choices();
        real.route_cursor = choices.iter().position(|&(l, _)| l == lane).unwrap();
        shot(&real, "map-real");
        let mut dive = (2..=12)
            .map(armed_gate)
            .find(|g| g.field.next_zone_beacon().is_some())
            .expect("a gate before a beacon");
        key(&mut dive, Key::Right);
        dive.steps = (dive.steps / 48 + 1) * 48;
        shot(&dive, "dive");
        let mut hud = lit(deep(4, 3));
        hud.banners.live = None;
        shot(&hud, "hud");
    }
}

/// The three champion tints.
const TINTS: [Tint; 3] = [Tint::Ember, Tint::Quick, Tint::Gilt];

/// The crown's inks for every tint it is drawn in (a known one, or the
/// boss hull's PLATE before the tint is known).
fn crown_inks() -> [(&'static str, Inks); 4] {
    [
        ("EMBER", mark_ramps::crown_inks(Some(Tint::Ember))),
        ("QUICK", mark_ramps::crown_inks(Some(Tint::Quick))),
        ("GILT", mark_ramps::crown_inks(Some(Tint::Gilt))),
        ("unknown", mark_ramps::crown_inks(None)),
    ]
}

/// The colour a crown wears most (its body).
fn crown_body(inks: &Inks) -> Rgb {
    let art = champion_crown();
    let (_, h) = art.size();
    let symbols: Vec<u8> = (0..h as usize).flat_map(|r| art.row(r).to_vec()).collect();
    let count = |s: u8| symbols.iter().filter(|&&x| x == s).count();
    let most = *art.symbols().iter().max_by_key(|&&s| count(s)).unwrap();
    ink(most, inks).unwrap()
}

/// The crown's first full row (the band's top, under the points).
fn crown_band() -> i32 {
    let art = champion_crown();
    let (w, h) = art.size();
    (0..h)
        .find(|&y| (0..w).all(|x| opaque(&art, x, y)))
        .expect("a band")
}

#[test]
fn the_crown_keeps_its_budget_and_fills_the_marks_plate() {
    let art = champion_crown();
    assert_eq!(art.check(), Ok(()));
    let (w, h) = art.size();
    assert_eq!((w % RENDER_SCALE, h % RENDER_SCALE), (0, 0));
    // Keyed one fine px round, it is the mark's plate exactly, the same
    // footprint at the plate's row two, the map's tag and beacon plate,
    // the pay line, the DIVE card and the HUD's zone box.
    let (mw, mh) = plate::MARK_SIZE;
    assert_eq!((w + 2, h + 2), (mw * RENDER_SCALE, mh * RENDER_SCALE));
    // One art for every tint: a ramp swap, each within a mark's budget,
    // 15-bit, off the bullets' hues (B4).
    for (name, inks) in crown_inks() {
        let used = colours(&art, &inks);
        assert!(used.len() <= MARK_BUDGET, "{name}: {} colours", used.len());
        for color in used {
            assert!(ramp::is_15_bit(color), "{name}: {color:?}");
            assert!(
                !ramp::ROSE[4..].contains(&color) && !ramp::VIOLET[4..].contains(&color),
                "{name}: {color:?} is a bullet's"
            );
        }
    }
    for tint in TINTS {
        let inks = mark_ramps::crown_inks(Some(tint));
        // Each tint's name is written in a step its crown wears.
        let (dark, name) = mark_ramps::crown(tint);
        let used = colours(&art, &inks);
        assert!(used.contains(&name) && used.contains(&dark), "{tint:?}");
        // Its body is the step the tints stand apart on.
        assert_eq!(crown_body(&inks), inks[0][mark_ramps::CROWN_BODY]);
    }
}

/// The crown's points: each one's columns at the band's top (the first
/// full row), split at the middle of the notches over it, and its tip's
/// row (fine px).
fn crown_points() -> Vec<(std::ops::Range<i32>, i32)> {
    let art = champion_crown();
    let (w, _) = art.size();
    let band = crown_band();
    // The notches: clear runs inside the row over the band.
    let over = band - 1;
    let mut cuts = vec![0];
    let mut x = 0;
    while x < w {
        if opaque(&art, x, over) {
            x += 1;
            continue;
        }
        let start = x;
        while x < w && !opaque(&art, x, over) {
            x += 1;
        }
        if start > 0 && x < w {
            cuts.push((start + x) / 2);
        }
    }
    cuts.push(w);
    cuts.windows(2)
        .map(|c| {
            let tip = (0..band)
                .find(|&y| (c[0]..c[1]).any(|x| opaque(&art, x, y)))
                .expect("a tip");
            (c[0]..c[1], tip)
        })
        .collect()
}

#[test]
fn the_crowns_three_points_are_3_art_px() {
    // Rule 7: the round sixteen mark's points were one logical px; each
    // of the crown's three is at least 3 art px across at its foot and
    // 3 tall, and the middle one stands tallest.
    let band = crown_band();
    let points = crown_points();
    assert_eq!(points.len(), 3, "{points:?}");
    for (cols, tip) in &points {
        let (across, tall) = (cols.len() as i32, band - tip);
        assert!(
            across >= 3 * RENDER_SCALE && tall >= 3 * RENDER_SCALE,
            "{points:?}"
        );
    }
    assert!(points[1].1 < points[0].1 && points[1].1 < points[2].1);
    // Lit from the top left: each point's tip starts in a lit step (the
    // face's or brighter), and the band's rim runs lit across its top.
    let art = champion_crown();
    let (w, _) = art.size();
    let step = |x: i32, y: i32| usize::from(art.row(y as usize)[x as usize] - b'0');
    for (cols, tip) in points {
        let x = cols.clone().find(|&x| opaque(&art, x, tip)).unwrap();
        assert!(step(x, tip) >= mark_ramps::CROWN_FACE, "tip at {x}");
    }
    assert!((0..w - 1).all(|x| step(x, band + 1) >= mark_ramps::CROWN_LIT));
}

#[test]
fn the_crown_stands_out_on_its_plate_the_hud_and_the_map() {
    // The crown sits on its black plate (the keyline), which sits on the
    // boss plate's row (the field's sky or deck), the map's and the
    // DIVE card's black panels and the HUD's boxes. Its lit face and rim
    // stand 3:1 off the black in every sight, so its silhouette's lit
    // top and left edges read; the plate's black, or the crown's rim,
    // stands 3:1 off every tone round the plate.
    let mut misses = Vec::new();
    let mut tones = plate_tones();
    tones.extend([
        sandbox_ui::pixel::palette::BLACK,
        sandbox_ui::widgets::BOX_BLUE,
    ]);
    for (name, inks) in crown_inks() {
        let face = inks[0][mark_ramps::CROWN_FACE];
        let rim = inks[0][mark_ramps::CROWN_LIT];
        let mut check = |what: String, read: f32| {
            if read < GRAPHICS {
                misses.push(format!("{name} {what}: {read:.2}"));
            }
        };
        for color in [face, rim] {
            check(format!("{color:?} on the plate"), contrast(color, KEYLINE));
            for (sight, matrix) in DICHROMATS {
                let read = seen_contrast(color, KEYLINE, &matrix);
                check(format!("{color:?} on the plate, {sight}"), read);
            }
        }
        for &tone in &tones {
            check(
                format!("on {tone:?}"),
                contrast(KEYLINE, tone).max(contrast(rim, tone)),
            );
            for (sight, matrix) in DICHROMATS {
                let read =
                    seen_contrast(KEYLINE, tone, &matrix).max(seen_contrast(rim, tone, &matrix));
                check(format!("on {tone:?}, {sight}"), read);
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_three_tints_crowns_tell_apart_in_every_sight() {
    // Hue tells the tints apart in normal sight; the body's value does
    // it in any: EMBER darkest, then QUICK, then GILT, at least 1.4:1
    // apart and 36 apart in colour (CIE76, the pods' 28 and more; 39.7
    // at worst, EMBER and GILT to a deuteranope) as each dichromat sees
    // them, as in normal sight. The tint's name, written beside the
    // crown on the boss plate and the DIVE card, says it in words too.
    use super::ui::seen_apart;
    const NORMAL: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let sights = std::iter::once(("normal", NORMAL)).chain(DICHROMATS);
    let bodies = TINTS.map(|t| crown_body(&mark_ramps::crown_inks(Some(t))));
    for (sight, matrix) in sights {
        let lums = bodies.map(|b| seen_lum(b, &matrix));
        assert!(lums[0] < lums[1] && lums[1] < lums[2], "{sight}: {lums:?}");
        for i in 0..3 {
            for j in i + 1..3 {
                let (a, b) = (bodies[i], bodies[j]);
                let read = seen_contrast(a, b, &matrix);
                let apart = seen_apart(a, b, &matrix);
                let pair = format!("{:?} and {:?}, {sight}", TINTS[i], TINTS[j]);
                assert!(read >= 1.4, "{pair}: {read:.2}");
                assert!(apart >= 36.0, "{pair}: {apart:.1}");
            }
        }
    }
}

/// A copy of `canvas` with each colour as `see` maps it.
fn seen_as(canvas: &Canvas, see: impl Fn(Rgb) -> Rgb) -> Canvas {
    let (w, h) = canvas.size();
    let k = canvas.scale();
    let mut out = Canvas::with_scale(w, h, k);
    for y in 0..h * k {
        for x in 0..w * k {
            let c = canvas.get_fine(x, y).unwrap();
            out.fill_fine(Rect::new(x, y, 1, 1), see(c));
        }
    }
    out
}

/// `color` as a dichromat (`matrix`) sees it, back in sRGB.
fn simulated((r, g, b): Rgb, matrix: &[[f32; 3]; 3]) -> Rgb {
    let lin = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let srgb = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.003_130_8 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    };
    let v = [lin(r), lin(g), lin(b)];
    let m = |i: usize| srgb((0..3).map(|j| matrix[i][j] * v[j]).sum());
    (m(0), m(1), m(2))
}

/// The champion crown's preview sheets, written only when
/// `RUSTGAME_SHOTS` names a folder: `skyfire-crown-sheet` has a row for
/// each tone the mark meets (every sky mood's top, each station deck's
/// dark and light steps, the black panels and the HUD box's blue), with
/// the crown at 1x in EMBER, QUICK, GILT, unknown and dim; then each at
/// 4x on its plate. `skyfire-crown-sheet-grey` and
/// `skyfire-crown-sheet-deuteranopia` are the same sheet in greyscale
/// and as a deuteranope sees it.
#[test]
fn crown_sheets() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    let (mw, mh) = plate::MARK_SIZE;
    let looks: [(Option<Tint>, bool); 5] = [
        (Some(Tint::Ember), false),
        (Some(Tint::Quick), false),
        (Some(Tint::Gilt), false),
        (None, false),
        (None, true),
    ];
    let mut grounds: Vec<Rgb> = crate::palette::SKIES.iter().map(|s| s.rows[0]).collect();
    for t in [Theme::Outpost, Theme::Refinery, Theme::Fortress] {
        let hull = crate::palette::tiles(t).hull;
        grounds.extend([hull[1], hull[hull.len() - 1]]);
    }
    grounds.extend([
        sandbox_ui::pixel::palette::BLACK,
        sandbox_ui::widgets::BOX_BLUE,
    ]);
    let (cell, big) = (16, 4);
    let pitch = mw * big + 4;
    let w = 8 + looks.len() as i32 * pitch;
    let h = 8 + grounds.len() as i32 * cell + mh * big + 8;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    canvas.fill_rect(area, sandbox_ui::pixel::palette::BLACK);
    for (row, &ground) in grounds.iter().enumerate() {
        let top = 4 + row as i32 * cell;
        canvas.fill_rect(Rect::new(4, top, w - 8, cell - 2), ground);
        for (i, &(tint, dim)) in looks.iter().enumerate() {
            let x = 8 + i as i32 * pitch;
            plate::draw_champion_mark(&mut canvas, (x, top + 3), (tint, 1, dim), area);
        }
    }
    // 4x: each look drawn at 1x, each fine px blown up to 4 x 4.
    let y0 = (8 + grounds.len() as i32 * cell) * k;
    for (i, &(tint, dim)) in looks.iter().enumerate() {
        let tile_area = Rect::new(0, 0, mw, mh);
        let mut tile = Canvas::with_scale(mw, mh, k);
        plate::draw_champion_mark(&mut tile, (0, 0), (tint, 1, dim), tile_area);
        let x0 = (8 + i as i32 * pitch) * k;
        for yy in 0..mh * k {
            for xx in 0..mw * k {
                let c = tile.get_fine(xx, yy).unwrap();
                let px = Rect::new(x0 + xx * big, y0 + yy * big, big, big);
                canvas.fill_fine(px, c);
            }
        }
    }
    shots.save("crown-sheet", &canvas);
    let grey = seen_as(&canvas, |(r, g, b)| {
        let l = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
        let l = l.round() as u8;
        (l, l, l)
    });
    shots.save("crown-sheet-grey", &grey);
    let matrix = DICHROMATS[0].1;
    let deut = seen_as(&canvas, |c| simulated(c, &matrix));
    shots.save("crown-sheet-deuteranopia", &deut);
}
