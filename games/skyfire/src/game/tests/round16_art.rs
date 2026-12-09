//! Round sixteen's art (`plans/claude/skyfire-round16.md`): wardens, part
//! flash, champion tints, the late kinds and the HUD marks.
//!
//! Phase 1: the fracture sigils keep the trait sigil's budget (12 x 12
//! art px, 6 colours, off the bullets' hues), show their rank by shape,
//! and stand out on the panels and gate cards they sit on, in normal
//! sight and as the three dichromats see it.
//!
//! Phase 2: a hit lights one part, or the rim near it, on a beat of at
//! most 3 a second, and the hull keeps its own colours with fire held; a
//! capped hit throws steel sparks and no flash; a warden wears its
//! kind's hull with its core alone.
//!
//! Phase 3: the assist tag keeps a mark's budget in the ship's STEEL
//! alone, reads apart from a fracture or a boon (a light left-pointing
//! label, no FAULT or GOLD), and its letter and edges stand out on the
//! panels and on black, in normal sight and as each dichromat sees it.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::game::draw::boss::{self, BossLook, Lit};
use crate::palette::{boss_ramps, mark_ramps, scene_ramps};
use crate::sprites::hibit_bosses::Part;
use crate::sprites::hibit_marks::{
    ASSIST_TAG, PIP, PIP_ROW, SIGIL_FINE, Sigil, TAG_FINE, Tag, assist_tag, fracture_sigil,
};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::fine::{Art, ink};
use sandbox_ui::pixel::palette::{contrast, luminance};
use sandbox_ui::pixel::ramp;
use skyfire_core::Fracture;

/// The trait sigil's budget (look spec, section 4): 12 x 12 art px, at
/// most 6 colours.
const SIGIL_ART: i32 = 12;
const SIGIL_BUDGET: usize = 6;
/// Graphics against what they sit on (WCAG 1.4.11).
const GRAPHICS: f32 = 3.0;

/// Every sigil the game can show: each fracture at each rank, 0 (a
/// fracture not yet taken) to its top.
fn all_sigils() -> Vec<(String, Fracture, Sigil)> {
    Fracture::ALL
        .into_iter()
        .flat_map(|f| {
            (0..=f.max_rank())
                .map(move |rank| (format!("{f:?} {rank}"), f, fracture_sigil(f, rank)))
        })
        .collect()
}

/// The sigil's symbols, row by row (pips over the plate).
fn grid(sigil: &Sigil) -> Vec<Vec<u8>> {
    let (w, h) = SIGIL_FINE;
    (0..h)
        .map(|y| (0..w).map(|x| sigil.symbol(x, y)).collect())
        .collect()
}

/// The fills a sigil sits on: the panel's two rows (HUD panels and the
/// gate's cards are `draw_box`), the bare black round the field, and
/// the lit and shut sign bodies (glass and sky).
fn fills() -> Vec<Rgb> {
    let mut fills = scene_ramps::PANEL.to_vec();
    fills.push(sandbox_ui::pixel::palette::BLACK);
    fills.extend(scene_ramps::SIGN_LIT.body);
    fills.extend(scene_ramps::SIGN_SHUT.body);
    fills
}

#[test]
fn fracture_sigils_keep_their_budget() {
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    assert_eq!(
        SIGIL_FINE,
        (SIGIL_ART * RENDER_SCALE, SIGIL_ART * RENDER_SCALE)
    );
    assert_eq!(
        sandbox_ui::pixel::fine::RampSprite::new(&PIP).check(),
        Ok(())
    );
    for (name, _, sigil) in all_sigils() {
        assert_eq!(sigil.plate.check(), Ok(()), "{name}");
        let (w, h) = sigil.plate.size();
        assert_eq!(w, SIGIL_FINE.0, "{name}");
        assert!(h <= PIP_ROW, "{name}: the plate runs into its pips");
        for (x, y) in sigil.pips() {
            assert!(
                x >= 0 && x + 6 <= SIGIL_FINE.0 && y + 4 <= SIGIL_FINE.1,
                "{name}"
            );
        }
        let mut symbols: Vec<u8> = grid(&sigil).concat();
        symbols.retain(|&s| s != b'.');
        symbols.sort_unstable();
        symbols.dedup();
        assert!(
            symbols.len() <= SIGIL_BUDGET,
            "{name}: {} colours, budget {SIGIL_BUDGET}",
            symbols.len()
        );
        for symbol in symbols {
            let color = ink(symbol, &sigil.inks).expect("a ramp symbol");
            assert!(ramp::is_15_bit(color), "{name}: {color:?}");
            // Rule B4: the bullets' hues are theirs alone.
            assert!(!reserved.contains(&color), "{name}: {color:?}");
        }
    }
}

#[test]
fn mark_ramps_rise_and_keep_off_the_bullets() {
    for (name, ramp) in mark_ramps::RAMPS {
        for pair in ramp.windows(2) {
            assert!(luminance(pair[0]) < luminance(pair[1]), "{name}: {pair:?}");
        }
        assert!(ramp.iter().all(|&c| ramp::is_15_bit(c)), "{name}");
        for color in ramp {
            assert!(
                !ramp::ROSE.contains(&color) && !ramp::VIOLET.contains(&color),
                "{name}: {color:?}"
            );
        }
    }
}

/// The opaque fine pixels of a sigil, as a silhouette.
fn silhouette(sigil: &Sigil) -> Vec<bool> {
    grid(sigil)
        .concat()
        .into_iter()
        .map(|s| s != b'.')
        .collect()
}

/// The runs of opaque pixels along the pip row's middle line: one per
/// pip, each `(start, width)`.
fn pip_runs(sigil: &Sigil) -> Vec<(i32, i32)> {
    let y = PIP_ROW + 1;
    let mut runs = Vec::new();
    let mut x = 0;
    while x < SIGIL_FINE.0 {
        if sigil.symbol(x, y) == b'.' {
            x += 1;
            continue;
        }
        let start = x;
        while x < SIGIL_FINE.0 && sigil.symbol(x, y) != b'.' {
            x += 1;
        }
        runs.push((start, x - start));
    }
    runs
}

#[test]
fn ranks_read_by_shape() {
    // A rank is a count of pips under the plate, each at least 3 art px
    // across with a gap of more than one art px between (rule 7), so a
    // black silhouette shows it; every rank of a fracture has its own
    // silhouette.
    for f in Fracture::ALL {
        let mut shapes = Vec::new();
        for rank in 0..=f.max_rank() {
            let sigil = fracture_sigil(f, rank);
            let runs = pip_runs(&sigil);
            assert_eq!(runs.len(), usize::from(rank), "{f:?} {rank}: {runs:?}");
            for &(_, width) in &runs {
                assert!(width >= 3 * RENDER_SCALE, "{f:?} {rank}: {runs:?}");
            }
            for pair in runs.windows(2) {
                let gap = pair[1].0 - (pair[0].0 + pair[0].1);
                assert!(gap > RENDER_SCALE, "{f:?} {rank}: {runs:?}");
            }
            shapes.push(silhouette(&sigil));
        }
        for (i, a) in shapes.iter().enumerate() {
            for b in &shapes[i + 1..] {
                assert_ne!(a, b, "{f:?}: two ranks share a silhouette");
            }
        }
    }
    // A rank past the top shows the top; THIN HULL has only rank I.
    assert_eq!(fracture_sigil(Fracture::ThinHull, 3).rank, 1);
    assert_eq!(fracture_sigil(Fracture::Crowded, 9).rank, 3);
}

#[test]
fn fractures_read_by_their_glyphs() {
    // The four glyphs (their FAULT pixels) differ in at least a third
    // of the pixels either one covers: told apart by shape, not hue,
    // since all four share their inks.
    let glyph = |f: Fracture| -> Vec<bool> {
        grid(&fracture_sigil(f, 0))
            .concat()
            .into_iter()
            .map(|s| (b'a'..=b'h').contains(&s))
            .collect()
    };
    for (i, &a) in Fracture::ALL.iter().enumerate() {
        for &b in &Fracture::ALL[i + 1..] {
            let (ga, gb) = (glyph(a), glyph(b));
            let union = ga.iter().zip(&gb).filter(|(x, y)| **x || **y).count();
            let differ = ga.iter().zip(&gb).filter(|(x, y)| x != y).count();
            assert!(differ * 3 >= union, "{a:?} and {b:?}: {differ} of {union}");
        }
    }
}

#[test]
fn sigils_stand_out_on_the_panels() {
    // On every panel and card fill: the plate's lit rim and the pips
    // stand 3:1 off the fill; inside, the glyph's body stands 3:1 off
    // the plate; in normal sight and as each dichromat sees it.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let inks = mark_ramps::FRACTURE;
    let lit = inks[0][mark_ramps::PLATE_LIT];
    let body = inks[0][mark_ramps::PLATE_BODY];
    let glyph = inks[1][mark_ramps::GLYPH_BODY];
    // The pip's body is its glyph body too.
    assert_eq!(ink(PIP[1].as_bytes()[1], &inks), Some(glyph));
    let mut misses = Vec::new();
    for fill in fills() {
        for (part, color) in [("lit rim", lit), ("pip", glyph)] {
            let read = contrast(color, fill);
            if read < GRAPHICS {
                misses.push(format!("{part} on {fill:?}: {read:.2}"));
            }
            for (sight, matrix) in DICHROMATS {
                let read = ratio(seen_lum(color, &matrix), seen_lum(fill, &matrix));
                if read < GRAPHICS {
                    misses.push(format!("{part} {sight} on {fill:?}: {read:.2}"));
                }
            }
        }
    }
    let read = contrast(glyph, body);
    if read < GRAPHICS {
        misses.push(format!("glyph on its plate: {read:.2}"));
    }
    for (sight, matrix) in DICHROMATS {
        let read = ratio(seen_lum(glyph, &matrix), seen_lum(body, &matrix));
        if read < GRAPHICS {
            misses.push(format!("glyph {sight} on its plate: {read:.2}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    // And the art uses those steps for those roles.
    for (name, _, sigil) in all_sigils() {
        let symbols = grid(&sigil).concat();
        let count = |s: u8| symbols.iter().filter(|&&x| x == s).count();
        assert_eq!(sigil.symbol(2, 0), b'6', "{name}: the top rim is lit");
        assert_eq!(sigil.symbol(0, 8), b'6', "{name}: the left rim is lit");
        let shade = b'0' + mark_ramps::PLATE_SHADE as u8;
        assert_eq!(
            sigil.symbol(23, 8),
            shade,
            "{name}: the right rim is shaded"
        );
        assert_eq!(
            sigil.symbol(8, 17),
            shade,
            "{name}: the bottom rim is shaded"
        );
        let glyph_body = b'a' + mark_ramps::GLYPH_BODY as u8;
        let most = (b'a'..=b'h').max_by_key(|&s| count(s)).unwrap();
        assert_eq!(most, glyph_body, "{name}: the glyph's body");
    }
}

#[test]
fn a_sigil_draws_where_it_says() {
    // Drawn at a logical top-left on a panel, the sigil covers 12 x 12
    // logical px: its art where it is opaque, the panel elsewhere.
    let area = Rect::new(0, 0, 20, 20);
    let at = (4, 3);
    let k = RENDER_SCALE;
    for (name, _, sigil) in all_sigils() {
        let mut canvas = Canvas::with_scale(area.w, area.h, k);
        canvas.fill_rect(area, scene_ramps::PANEL[0]);
        sigil.draw(&mut canvas, at, 1, area);
        for y in 0..SIGIL_FINE.1 {
            for x in 0..SIGIL_FINE.0 {
                let want = ink(sigil.symbol(x, y), &sigil.inks).unwrap_or(scene_ramps::PANEL[0]);
                let got = canvas.get_fine(at.0 * k + x, at.1 * k + y);
                assert_eq!(got, Some(want), "{name} ({x}, {y})");
            }
        }
    }
}

/// The preview sheet, written only when `RUSTGAME_SHOTS` names a folder:
/// every sigil at 1x and 4x on each fill (`skyfire-sigils.ppm`).
#[test]
fn sigil_sheet() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let sigils = all_sigils();
    let k = RENDER_SCALE;
    let pad = 4;
    let small = SIGIL_ART + pad;
    let big = SIGIL_ART * 4 + pad;
    let band = SIGIL_ART + 4 * SIGIL_ART + 3 * pad;
    let fills = fills();
    let w = pad + sigils.len() as i32 * big;
    let h = fills.len() as i32 * band;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (row, &fill) in fills.iter().enumerate() {
        let top = row as i32 * band;
        canvas.fill_rect(Rect::new(0, top, w, band), fill);
        for (i, (_, _, sigil)) in sigils.iter().enumerate() {
            sigil.draw(&mut canvas, (pad + i as i32 * small, top + pad), 1, area);
            let at = ((pad + i as i32 * big) * k, (top + 2 * pad + SIGIL_ART) * k);
            sigil.draw_fine(&mut canvas, at, 4, area);
        }
    }
    shots.save("sigils", &canvas);
}

// Phase 3: the assist tag (decision 6, 2.8).

/// The tag's size in art px: one art px taller than the HUD's capitals.
const TAG_ART: (i32, i32) = (12, 8);
/// Text against what it sits on (WCAG 1.4.3): the tag's letter.
const TEXT: f32 = 4.5;

/// The fills the tag sits on: the HUD, pause and game-over panels
/// (`draw_box`, its two rows) and the bare black round the field.
fn tag_fills() -> Vec<Rgb> {
    let mut fills = scene_ramps::PANEL.to_vec();
    fills.push(sandbox_ui::pixel::palette::BLACK);
    fills
}

/// The tag's symbols, row by row.
fn tag_grid(tag: &Tag) -> Vec<Vec<u8>> {
    let (w, h) = TAG_FINE;
    (0..h)
        .map(|y| (0..w).map(|x| tag.symbol(x, y)).collect())
        .collect()
}

/// The symbol of a STEEL step.
fn step(i: usize) -> u8 {
    b'0' + i as u8
}

#[test]
fn the_assist_tag_keeps_its_budget() {
    let tag = assist_tag();
    assert_eq!(
        TAG_FINE,
        (TAG_ART.0 * RENDER_SCALE, TAG_ART.1 * RENDER_SCALE)
    );
    assert_eq!(tag.art.check(), Ok(()));
    assert_eq!(tag.art.size(), TAG_FINE);
    assert_eq!(ASSIST_TAG.len() as i32, TAG_FINE.1);
    let mut symbols: Vec<u8> = tag_grid(&tag).concat();
    symbols.retain(|&s| s != b'.');
    symbols.sort_unstable();
    symbols.dedup();
    assert!(
        symbols.len() <= SIGIL_BUDGET,
        "{} colours, budget {SIGIL_BUDGET}",
        symbols.len()
    );
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    for symbol in symbols {
        let color = ink(symbol, &tag.inks).expect("a ramp symbol");
        assert!(ramp::is_15_bit(color), "{color:?}");
        // Rule B4: the bullets' hues are theirs alone.
        assert!(!reserved.contains(&color), "{color:?}");
        // Calm and neutral: the ship's STEEL, never a fracture's FAULT
        // or a boon's GOLD.
        assert!(ramp::STEEL.contains(&color), "{color:?}");
        assert!(!mark_ramps::FAULT.contains(&color), "{color:?}");
        assert!(!ramp::GOLD.contains(&color), "{color:?}");
    }
}

#[test]
fn the_assist_tag_reads_apart_from_a_fracture() {
    let tag = assist_tag();
    let grid = tag_grid(&tag);
    // A label wider than tall, pointing left: its point's tip on the
    // left edge in the middle rows, its left corners clear.
    let (w, h) = TAG_FINE;
    assert!(w > h);
    for y in [h / 2 - 1, h / 2] {
        assert_ne!(grid[y as usize][0], b'.', "the point at row {y}");
    }
    for y in [0, h - 1] {
        assert_eq!(grid[y as usize][..6], *b"......", "corner at row {y}");
    }
    // A light face, where a fracture is a dark plate: the face is
    // brighter than any fracture plate step and the letter darker.
    let face = mark_ramps::ASSIST[0][mark_ramps::TAG_FACE];
    let letter = mark_ramps::ASSIST[0][mark_ramps::TAG_LETTER];
    let plate = mark_ramps::FRACTURE[0];
    assert!(luminance(face) > luminance(plate[mark_ramps::PLATE_LIT]));
    assert!(luminance(letter) < luminance(face));
    let symbols = grid.concat();
    let count = |s: u8| symbols.iter().filter(|&&x| x == s).count();
    let most = (b'0'..=b'7').max_by_key(|&s| count(s)).unwrap();
    assert_eq!(most, step(mark_ramps::TAG_FACE), "the face");
    // The letter (rule 7): an A at least 3 art px across and tall, its
    // strokes 1 art px thick, in the face (right of the point).
    let letter_px: Vec<(i32, i32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| x >= 8 && tag.symbol(x, y) == step(mark_ramps::TAG_LETTER))
        .collect();
    let span = |f: fn(&(i32, i32)) -> i32| {
        let v: Vec<i32> = letter_px.iter().map(f).collect();
        v.iter().max().unwrap() - v.iter().min().unwrap() + 1
    };
    assert!(span(|p| p.0) >= 3 * RENDER_SCALE);
    assert!(span(|p| p.1) >= 3 * RENDER_SCALE);
    for y in 0..h {
        let mut x = 8;
        while x < w {
            if tag.symbol(x, y) != step(mark_ramps::TAG_LETTER) {
                x += 1;
                continue;
            }
            let start = x;
            while x < w && tag.symbol(x, y) == step(mark_ramps::TAG_LETTER) {
                x += 1;
            }
            assert!(x - start >= RENDER_SCALE, "a hairline at row {y}");
        }
    }
}

#[test]
fn the_assist_tag_stands_out_on_the_panels() {
    // Its edges and face stand 3:1 off every fill (graphics); its letter
    // 4.5:1 off its face (text); in normal sight and as each dichromat
    // sees it. And the art uses those steps for those roles.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let inks = mark_ramps::ASSIST;
    let lit = inks[0][mark_ramps::TAG_LIT];
    let shade = inks[0][mark_ramps::TAG_SHADE];
    let face = inks[0][mark_ramps::TAG_FACE];
    let letter = inks[0][mark_ramps::TAG_LETTER];
    let mut misses = Vec::new();
    let mut check = |part: &str, a: Rgb, b: Rgb, want: f32| {
        let read = contrast(a, b);
        if read < want {
            misses.push(format!("{part} on {b:?}: {read:.2}"));
        }
        for (sight, matrix) in DICHROMATS {
            let read = ratio(seen_lum(a, &matrix), seen_lum(b, &matrix));
            if read < want {
                misses.push(format!("{part} {sight} on {b:?}: {read:.2}"));
            }
        }
    };
    for fill in tag_fills() {
        for (part, color) in [("lit rim", lit), ("shaded rim", shade), ("face", face)] {
            check(part, color, fill, GRAPHICS);
        }
    }
    check("letter", letter, face, TEXT);
    assert!(misses.is_empty(), "{misses:#?}");
    let tag = assist_tag();
    let (lit, shade) = (step(mark_ramps::TAG_LIT), step(mark_ramps::TAG_SHADE));
    assert_eq!(tag.symbol(12, 0), lit, "the top rim is lit");
    assert_eq!(tag.symbol(2, 5), lit, "the upper point is lit");
    assert_eq!(tag.symbol(2, 10), shade, "the lower point is shaded");
    assert_eq!(tag.symbol(12, 15), shade, "the bottom rim is shaded");
    assert_eq!(tag.symbol(23, 8), shade, "the right rim is shaded");
}

#[test]
fn an_assist_tag_draws_where_it_says() {
    // Drawn at a logical top-left on a panel, at scale 1 (the HUD) and
    // 2 (beside a best), the tag covers 12 x 8 logical px a scale: its
    // art where it is opaque, the panel elsewhere.
    let area = Rect::new(0, 0, 40, 30);
    let at = (5, 3);
    let k = RENDER_SCALE;
    let tag = assist_tag();
    for scale in [1, 2] {
        let mut canvas = Canvas::with_scale(area.w, area.h, k);
        canvas.fill_rect(area, scene_ramps::PANEL[0]);
        tag.draw(&mut canvas, at, scale, area);
        for y in -2..TAG_FINE.1 * scale + 2 {
            for x in -2..TAG_FINE.0 * scale + 2 {
                let symbol = tag.symbol(x.div_euclid(scale), y.div_euclid(scale));
                let want = ink(symbol, &tag.inks).unwrap_or(scene_ramps::PANEL[0]);
                let got = canvas.get_fine(at.0 * k + x, at.1 * k + y);
                assert_eq!(got, Some(want), "scale {scale} ({x}, {y})");
            }
        }
    }
}

/// The preview sheet, written only when `RUSTGAME_SHOTS` names a folder
/// (`skyfire-assist.ppm`): on each fill, the tag at 1x beside the HUD's
/// `ASSIST 80%` and a fracture sigil, at 2x beside a best, and at 4x.
#[test]
fn assist_tag_sheet() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    let tag = assist_tag();
    let fills = tag_fills();
    let (w, band) = (160, 48);
    let h = fills.len() as i32 * band;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (row, &fill) in fills.iter().enumerate() {
        let top = row as i32 * band;
        canvas.fill_rect(Rect::new(0, top, w, band), fill);
        tag.draw(&mut canvas, (4, top + 4), 1, area);
        canvas.text("ASSIST 80%", (19, top + 5), ramp::WHITE, 1, None, false);
        fracture_sigil(Fracture::Crowded, 2).draw(&mut canvas, (82, top + 2), 1, area);
        tag.draw(&mut canvas, (98, top + 4), 1, area);
        tag.draw(&mut canvas, (4, top + 20), 2, area);
        canvas.text("123450", (32, top + 21), ramp::WHITE, 2, None, false);
        tag.draw_fine(&mut canvas, (104 * k, (top + 14) * k), 4, area);
    }
    shots.save("assist", &canvas);
}

// Phase 2: the part and rim flash, armour sparks and the wardens'
// stand-in look (2.2). The core does not set `struck` and `armoured`
// yet, so these tests set them by hand.

/// A boss of `kind` in zone `zone` at its height, at half its health
/// (its first part broken, its first plates cracked).
fn fighting(kind: BossKind, zone: u32) -> Boss {
    let mut boss = Boss::in_zone(5, kind, zone);
    boss.y = skyfire_core::BOSS_Y;
    boss.hp = boss.max_hp / 2;
    boss
}

/// The sky a lone boss is drawn over in these tests.
const BACK: Rgb = ramp::DECK[1];
/// The board a lone boss is drawn on (logical px).
const BOARD: (i32, i32) = (120, 80);

/// The hit box's top-left (fine) of `look` centred on the [`BOARD`].
fn board_at(look: &BossLook) -> (i32, i32) {
    let k = RENDER_SCALE;
    let (w, h) = look.size;
    ((BOARD.0 - w) / 2 * k, (BOARD.1 - h) / 2 * k)
}

/// `look` alone on a [`BOARD`] of [`BACK`], its hit box centred.
fn alone(look: &BossLook) -> Canvas {
    let area = Rect::new(0, 0, BOARD.0, BOARD.1);
    let mut canvas = Canvas::with_scale(BOARD.0, BOARD.1, RENDER_SCALE);
    canvas.fill_rect(area, BACK);
    boss::draw(&mut canvas, board_at(look), look, area);
    canvas
}

/// Every fine pixel of a board.
fn pixels(canvas: &Canvas) -> impl Iterator<Item = (i32, i32)> {
    let (w, h) = canvas.fine_size();
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

/// The fine pixels where two boards differ.
fn changed(a: &Canvas, b: &Canvas) -> Vec<(i32, i32)> {
    pixels(a)
        .filter(|&(x, y)| a.get_fine(x, y) != b.get_fine(x, y))
        .collect()
}

/// The fine pixels a boss covers on its board.
fn covered(canvas: &Canvas) -> Vec<(i32, i32)> {
    pixels(canvas)
        .filter(|&(x, y)| canvas.get_fine(x, y) != Some(BACK))
        .collect()
}

/// Where held fire lands on step `step`: along the hull's underside,
/// its middle and its flanks, the way a weaving ship's shots do.
fn spray(kind: BossKind, step: u32) -> (i16, i16) {
    let (w, h) = kind.size();
    let (w, h) = (w as i32, h as i32);
    let x = (step as i32 * 7) % w - w / 2;
    let y = match step % 3 {
        0 => h / 2 - 2,
        1 => h / 4,
        _ => 0,
    };
    (x as i16, y as i16)
}

#[test]
fn held_fire_keeps_the_hull_in_its_own_colours() {
    // The critique (round 16, problem 2): any hit inked the whole hull
    // white for 4 steps, so with fire held the boss flickered or stayed
    // white, hiding its cracks and bays. Now, hit every step for 2 s, at
    // least 80 % of what the boss covers keeps its own colours on every
    // frame; a flash lights at most one part or a stretch of rim, on a
    // beat of at most 3 a second.
    let k = RENDER_SCALE;
    for kind in BossKind::ALL {
        for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
            let inks = boss_ramps::inks(Theme::Outpost, zone);
            let mut boss = fighting(kind, zone);
            let mut flashes = 0;
            let mut was_lit = false;
            for step in 0..120 {
                boss.flash = skyfire_core::FLASH_STEPS;
                boss.struck = Some(spray(kind, step));
                let look = BossLook::of(&boss, inks, false, u64::from(step));
                let (hit, calm) = (alone(&look), alone(&BossLook { hit: false, ..look }));
                let body = covered(&calm);
                let diff = changed(&hit, &calm);
                let lost = diff.iter().filter(|p| body.contains(p)).count();
                let name = format!("{kind:?} zone {zone} step {step}");
                assert!(
                    (body.len() - lost) * 100 >= body.len() * 80,
                    "{name}: {lost} of {} lost",
                    body.len()
                );
                let lit = look.lit(k);
                assert_eq!(diff.is_empty(), lit.is_none(), "{name}: {lit:?}");
                if !diff.is_empty() && !was_lit {
                    flashes += 1;
                }
                was_lit = !diff.is_empty();
                // What changed lies within the part it lit (with its
                // keyline) or the rim's reach round the hit.
                let hull = look.hull_at(board_at(&look), k);
                let (x0, y0, x1, y1) = match lit {
                    None => (0, 0, 0, 0),
                    Some(Lit::Part(i)) => {
                        let (sx, sy) = boss::hull(kind).sockets[i].at;
                        let (x, y) = (hull.0 + sx, hull.1 + sy);
                        (x - k, y - k, x + 32 + k, y + 32 + k)
                    }
                    Some(Lit::Rim((rx, ry))) => {
                        let (cx, cy) = ((hull.0 + rx) / k, (hull.1 + ry) / k);
                        let r = boss::RIM_REACH;
                        ((cx - r) * k, (cy - r) * k, (cx + r) * k, (cy + r) * k)
                    }
                };
                for &(x, y) in &diff {
                    assert!(
                        (x0..x1).contains(&x) && (y0..y1).contains(&y),
                        "{name}: {lit:?} changed ({x}, {y})"
                    );
                }
                // A rim flash lights the keyline only: the plate keeps
                // its colours.
                if let Some(Lit::Rim(_)) = lit {
                    for &(x, y) in &diff {
                        assert_eq!(hit.get_fine(x, y), Some(boss_ramps::RIM_LIT), "{name}");
                    }
                }
            }
            // Fire held 2 s: it does show, at most 3 times a second.
            assert!(
                (1..=6).contains(&flashes),
                "{kind:?} zone {zone}: {flashes}"
            );
        }
    }
}

#[test]
fn a_hit_lights_the_part_it_lands_on() {
    // A hit on a part's middle lights that part (on the beat); one on a
    // broken part lights the rim near it instead.
    let k = RENDER_SCALE;
    for kind in BossKind::ALL {
        let hull = boss::hull(kind);
        let (w, h) = hull.art.size();
        let mut boss = fighting(kind, 1);
        boss.hp = boss.max_hp;
        boss.flash = skyfire_core::FLASH_STEPS;
        let inks = boss_ramps::inks(Theme::Outpost, 1);
        for (i, socket) in hull.sockets.iter().enumerate() {
            let (x, y) = (socket.at.0 + 16 - w / 2, socket.at.1 + 16 - h / 2);
            boss.struck = Some(((x / k) as i16, (y / k) as i16));
            let look = BossLook::of(&boss, inks, false, 0);
            assert_eq!(look.lit(k), Some(Lit::Part(i)), "{kind:?} {socket:?}");
            let off_beat = BossLook::of(&boss, inks, false, boss::PART_FLASH_STEPS);
            assert_eq!(off_beat.lit(k), None, "{kind:?}");
            if let Some(stage) = socket.breaks {
                let broken = BossLook { stage, ..look };
                assert!(matches!(broken.lit(k), Some(Lit::Rim(_))), "{kind:?}");
            }
        }
    }
}

#[test]
fn a_capped_hit_throws_sparks_and_no_flash() {
    // A capped hit (`Boss::armoured`) shows less than one that told: a
    // few grey chips of steel off the plate, on the beat or off it, and
    // no flash anywhere.
    let k = RENDER_SCALE;
    let sparks = boss_ramps::ARMOUR_SPARK;
    for kind in BossKind::ALL {
        let inks = boss_ramps::inks(Theme::Outpost, 1);
        let mut boss = fighting(kind, 1);
        boss.flash = skyfire_core::FLASH_STEPS;
        boss.struck = Some(spray(kind, 0));
        for age in 0..boss::ARMOUR_STEPS {
            boss.armoured = age;
            for steps in [0, 1, 7] {
                let look = BossLook::of(&boss, inks, false, steps);
                assert!(look.deflected());
                assert_eq!(look.lit(k), None, "{kind:?} age {age}");
                let hit = alone(&look);
                let diff = changed(&hit, &alone(&BossLook { hit: false, ..look }));
                assert!(!diff.is_empty(), "{kind:?} age {age}: no sparks");
                assert!(diff.len() <= 5 * 4, "{kind:?} age {age}: {}", diff.len());
                for (x, y) in diff {
                    let c = hit.get_fine(x, y).unwrap();
                    assert!(sparks.contains(&c), "{kind:?} age {age}: {c:?}");
                }
            }
        }
        // Spent: nothing once `ARMOUR_STEPS` have passed and the flash
        // ran out.
        boss.armoured = boss::ARMOUR_STEPS;
        boss.flash = 0;
        let look = BossLook::of(&boss, inks, false, 0);
        let calm = BossLook::of(&fighting(kind, 1), inks, false, 0);
        assert!(changed(&alone(&look), &alone(&calm)).is_empty());
    }
}

#[test]
fn the_flash_and_sparks_read_and_keep_off_the_bullets() {
    // The lit rim stands 4.5:1 off the keyline it sits on, in normal
    // sight and as each dichromat sees it; the rim and the sparks wear no bullet hue (B4) and stay
    // under a bullet's white core.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let rim = boss_ramps::RIM_LIT;
    let mut misses = Vec::new();
    // The glint lies outside the black keyline, which stays: it reads
    // against that line on any deck, and the line keeps the hull off a
    // light one (`bosses_stand_out_on_every_deck`).
    for tone in [crate::palette::KEYLINE] {
        let c = contrast(rim, tone);
        if c < 4.5 {
            misses.push(format!("rim on {tone:?}: {c:.2}"));
        }
        for (sight, matrix) in DICHROMATS {
            let c = ratio(seen_lum(rim, &matrix), seen_lum(tone, &matrix));
            if c < 4.5 {
                misses.push(format!("rim {sight} on {tone:?}: {c:.2}"));
            }
        }
    }
    // And on the dark decks and skies it lights up the edge outright.
    for tone in ramp::DECK[..=2].iter().chain(&ramp::SKY[..=3]) {
        let c = contrast(rim, *tone);
        if c < 3.0 {
            misses.push(format!("rim on {tone:?}: {c:.2}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    for c in boss_ramps::ARMOUR_SPARK.into_iter().chain([rim]) {
        assert!(!reserved.contains(&c), "{c:?}");
        assert!(luminance(c) < luminance(ramp::WHITE), "{c:?}");
    }
}

#[test]
fn a_warden_wears_its_hull_with_one_part() {
    // Until the wardens' own hulls come (phase 4), a warden is its
    // kind's hull carrying one part, its core: no other socket, no
    // second-form part, centred on its hit box whatever its size.
    let k = RENDER_SCALE;
    for kind in BossKind::ALL {
        for warden in [skyfire_core::Warden::Skiff, skyfire_core::Warden::Picket] {
            let mut boss = fighting(kind, skyfire_core::SECOND_FORM_ZONE);
            boss.warden = Some(warden);
            let inks = boss_ramps::inks(Theme::Outpost, boss.zone);
            let look = BossLook::of(&boss, inks, true, 0);
            assert_eq!(look.mk2, None, "{kind:?}");
            let hull = boss::hull(kind);
            let carried: Vec<_> = hull.sockets.iter().filter(|s| look.carries(s)).collect();
            assert_eq!(carried.len(), 1, "{kind:?}");
            assert_eq!(carried[0].part, Part::Iris, "{kind:?}");
            // Centred on its box, whether the box is its kind's or the
            // warden's own: the same picture on the board either way.
            let (ww, wh) = warden.size();
            let own = BossLook {
                size: (ww as i32, wh as i32),
                ..look
            };
            assert!(changed(&alone(&look), &alone(&own)).is_empty(), "{kind:?}");
            let (w, h) = hull.art.size();
            let at = (40, 30);
            let (x, y) = own.hull_at(at, k);
            assert_eq!(
                (x + w / 2, y + h / 2),
                (at.0 + own.size.0 * k / 2, at.1 + own.size.1 * k / 2),
                "{kind:?} {warden:?}"
            );
        }
    }
}

/// Before and after frame strips of a boss under held fire for 2 s,
/// written only when `RUSTGAME_SHOTS` names a folder:
/// `skyfire-heldfire-<kind>-<before|after>-<nn>`, one frame every 2
/// steps. Before: the old look, the whole hull in the flash inks while
/// hit (drawn over the frame). After: the part and rim flash, then from
/// the second second on the cap biting (armour sparks).
#[test]
fn held_fire_frames() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let layout = landscape();
    let k = RENDER_SCALE;
    for kind in [BossKind::Core, BossKind::Carrier, BossKind::Lancer] {
        let mut game = playing();
        game.banners.live = None;
        game.field.set_zone(1);
        game.field.script.clear();
        game.field.leg = Leg::Boss;
        let start = fighting(kind, 1);
        game.field.boss = Some(start);
        let mut armoured = u32::MAX;
        for step in 0..120u32 {
            // Weave under the boss with fire held.
            let sway = (step as f32 * 0.08).sin() * 26.0;
            game.field.ship.x = start.x + sway;
            game.field.ship.invulnerable = u32::MAX / 2;
            game.step(Held {
                fire: true,
                ..NOTHING
            });
            let Some(b) = game.field.boss.as_mut() else {
                break;
            };
            b.hp = start.hp;
            // Held in place, so the strip frames it.
            b.x = start.x;
            armoured = armoured.saturating_add(1);
            // Held fire lands a hit every 4 steps or so (set by hand: the
            // shots in this scene do not always reach the hull).
            if step % 4 == 0 {
                b.flash = skyfire_core::FLASH_STEPS;
                let (w, h) = kind.size();
                let x = (game.field.ship.x - b.x).clamp(-w / 2.0 + 2.0, w / 2.0 - 2.0);
                b.struck = Some((x as i16, (h / 2.0 - 3.0) as i16));
                if step >= 60 {
                    armoured = 0;
                }
            }
            b.armoured = armoured;
            if step % 2 != 0 {
                continue;
            }
            let frame = step / 2;
            let mut after = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut after, &layout);
            shots.save(&format!("heldfire-{kind:?}-after-{frame:02}"), &after);
            let b = game.field.boss.unwrap();
            let mut before = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut before, &layout);
            if b.flash > 0 {
                let inks = boss_ramps::inks(game.field.theme(), b.zone);
                let old = BossLook {
                    inks: crate::palette::cast_ramps::FLASHED,
                    hit: false,
                    ..BossLook::of(&b, inks, false, game.steps)
                };
                let rect = b.rect();
                let (x, y) = layout.to_canvas((rect.x, rect.y));
                boss::draw(&mut before, (x * k, y * k), &old, layout.field_rect());
            }
            shots.save(&format!("heldfire-{kind:?}-before-{frame:02}"), &before);
        }
    }
}
