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
//! capped hit throws steel sparks and no flash.
//!
//! Phase 3: the assist tag keeps a mark's budget in the ship's STEEL
//! alone, reads apart from a fracture or a boon (a light left-pointing
//! label, no FAULT or GOLD), and its letter and edges stand out on the
//! panels and on black, in normal sight and as each dichromat sees it.
//!
//! Phase 4: the wardens wear hulls of their own, twice their boxes,
//! smaller and plainer than any zone boss, with the part their attack
//! fires from and a visor that opens by shape; a champion's tint is a
//! hull ramp swap that stands 3:1 off every deck in any sight, with a
//! crest of its own shape on plate no part covers; the beacon's route
//! icon keeps a part's budget and reads apart from every other by shape.
//!
//! Phase 5: the STACKER and WALLER keep their budgets and hit boxes,
//! stand off every deck and sky in any sight, and read apart from every
//! other enemy as black shapes; the stacker's lead lights its lens; the
//! waller takes the plate rim. The synergy sigils keep a sigil's budget,
//! read apart from the fractures, boons and assist tag, and draw pixel
//! exact. A fallen champion burns as dark as a plain wreck, and the
//! champion's crown carries its tint, not white.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::game::draw::boss::{self, BossLook, Lit};
use crate::palette::{KEYLINE, boss_ramps, mark_ramps, scene_ramps};
use crate::sprites::hibit_bosses::{ACTIVE, BROKEN, Part, REST};
use crate::sprites::hibit_marks::{
    ASSIST_TAG, BEACON_ICON, PIP, PIP_ROW, SIGIL_FINE, Sigil, TAG_FINE, Tag, assist_tag,
    fracture_sigil,
};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::fine::{Art, RampSprite, ink};
use sandbox_ui::pixel::palette::{contrast, luminance};
use sandbox_ui::pixel::ramp::{self, Inks};
use skyfire_core::{Attack, Fracture, Tint, Warden};
use std::collections::HashSet;

/// The trait sigil's budget (look spec, section 4): 12 x 12 art px, at
/// most 6 colours.
const SIGIL_ART: i32 = 12;
const SIGIL_BUDGET: usize = 6;
/// Graphics against what they sit on (WCAG 1.4.11): the kit's.
use sandbox_ui::pixel::measure::GRAPHICS;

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

// Phase 4: the wardens' own hulls, the champions' tints and crests, and
// the challenge beacon's icon (2.6, 2.7).

const WARDENS: [Warden; 2] = [Warden::Skiff, Warden::Picket];
const THEMES: [Theme; 3] = [Theme::Outpost, Theme::Refinery, Theme::Fortress];
/// A part's colour budget (look spec, section 4), for the crests, the
/// visor and the beacon icon.
const PART_BUDGET: usize = 12;

/// A warden of `warden` firing `attack` in zone `zone`, at its height,
/// fighting.
fn warden_boss(warden: Warden, attack: Attack, zone: u32) -> Boss {
    let mut boss = Boss::warden(5, BossKind::Core, zone, (warden, attack));
    boss.y = skyfire_core::BOSS_Y;
    boss
}

/// `look` with its box the warden's own (track A's `Warden::size()`),
/// whatever box the core gives it now.
fn own_box(look: BossLook) -> BossLook {
    let (w, h) = look.warden.map_or((0.0, 0.0), Warden::size);
    BossLook {
        size: (w as i32, h as i32),
        ..look
    }
}

/// The opaque pixels of `rows`.
fn shape_of(rows: &[&str]) -> HashSet<(i32, i32)> {
    let mut out = HashSet::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, s) in row.bytes().enumerate() {
            if s != b'.' {
                out.insert((x as i32, y as i32));
            }
        }
    }
    out
}

/// How much of two shapes' pixels they share (intersection over
/// union): 1 the same shape, 0 nothing in common.
fn shared(a: &HashSet<(i32, i32)>, b: &HashSet<(i32, i32)>) -> f32 {
    a.intersection(b).count() as f32 / a.union(b).count().max(1) as f32
}

/// The opaque pixels of `art` (any frame) placed at `at`.
fn placed(art: &RampSprite, at: (i32, i32)) -> HashSet<(i32, i32)> {
    let (w, h) = art.size();
    let mut out = HashSet::new();
    for y in 0..h {
        for x in 0..w {
            if art.row(y as usize)[x as usize] != b'.' {
                out.insert((at.0 + x, at.1 + y));
            }
        }
    }
    out
}

/// Whether every pixel of `art` at `at` lies on `hull`'s plate, a pixel
/// inside its edge.
fn on_plate(hull: &RampSprite, art: &RampSprite, at: (i32, i32)) -> bool {
    let (w, h) = hull.size();
    let solid = |x: i32, y: i32| {
        (0..w).contains(&x) && (0..h).contains(&y) && hull.row(y as usize)[x as usize] != b'.'
    };
    placed(art, at).into_iter().all(|(x, y)| {
        [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .all(|&(dx, dy)| solid(x + dx, y + dy))
    })
}

#[test]
fn warden_hulls_fit_their_sizes() {
    // A warden's hull is twice its hit box (2x art density, `Warden::size`)
    // and everything on it (its part, its visor, its cracks) lies within
    // the hull: the art never asks for a bigger box. Its part fires, so
    // it never breaks; its cracks lie on its plate.
    let k = RENDER_SCALE;
    for warden in WARDENS {
        let (w, h) = warden.size();
        for part in [Part::Turret, Part::Vent, Part::Bay] {
            let name = format!("{warden:?} {part:?}");
            let hull = boss::warden_hull(warden, part);
            let (hw, hh) = hull.art.size();
            assert_eq!((hw, hh), (w as i32 * k, h as i32 * k), "{name}");
            assert_eq!(hull.art.check(), Ok(()), "{name}");
            let inside = |(x, y): (i32, i32), (sw, sh): (i32, i32)| {
                x >= 0 && y >= 0 && x + sw <= hw && y + sh <= hh
            };
            let [socket] = hull.sockets else {
                panic!("{name}: one socket");
            };
            assert_eq!(socket.part, part, "{name}");
            assert_eq!(socket.breaks, None, "{name}: a warden's part fires");
            for frame in [REST, ACTIVE, BROKEN] {
                let art = boss::part_art(part, frame);
                assert!(inside(socket.at, art.size()), "{name} {frame}");
                let visor = hull.visor.expect("a warden's core");
                assert!(inside(visor, boss::visor_art(frame).size()), "{name}");
            }
            assert!(!hull.cracks.is_empty(), "{name}");
            for crack in hull.cracks {
                let art = RampSprite::new(crack.art);
                assert!(on_plate(&hull.art, &art, crack.at), "{name} {crack:?}");
            }
            assert!(hull.crests.is_empty(), "{name}: champions are zone bosses");
        }
    }
}

#[test]
fn a_warden_reads_as_a_lesser_threat() {
    // Smaller and plainer than any zone boss: under half the smallest
    // zone boss's box and about half its plate (under 60 %), one part
    // against three or more, a slot visor for a core (not the iris), no
    // second-form part.
    let plate = |art: &RampSprite| placed(art, (0, 0)).len();
    let smallest = BossKind::ALL
        .iter()
        .map(|&kind| plate(&boss::hull(kind).art))
        .min()
        .unwrap();
    for kind in BossKind::ALL {
        assert!(boss::hull(kind).sockets.len() >= 3, "{kind:?}");
    }
    for warden in WARDENS {
        let hull = boss::warden_hull(warden, Part::Turret);
        assert!(5 * plate(&hull.art) < 3 * smallest, "{warden:?}");
        let (w, h) = warden.size();
        for kind in BossKind::ALL {
            let (kw, kh) = kind.size();
            assert!(2.0 * w * h < kw * kh, "{warden:?} {kind:?}");
        }
        assert!(
            hull.sockets.iter().all(|s| s.part != Part::Iris),
            "{warden:?}"
        );
        let boss = warden_boss(warden, Attack::Fan, skyfire_core::SECOND_FORM_ZONE + 2);
        let look = BossLook::of(&boss, boss_ramps::inks(Theme::Outpost, boss.zone), true, 0);
        assert_eq!(look.mk2, None, "{warden:?}");
    }
}

#[test]
fn a_warden_wears_its_own_hull_and_the_part_it_fires_from() {
    // A warden draws its own hull, centred on its box, carrying the part
    // its attack fires from (a gun for FAN, STREAM and SWEEP, a vent for
    // RING, a bay for darts), drawn pixel for pixel at its socket, and its
    // visor open while it fights.
    let k = RENDER_SCALE;
    let wants = [
        (Attack::Fan, Part::Turret),
        (Attack::Stream, Part::Turret),
        (Attack::Sweep, Part::Turret),
        (Attack::Ring, Part::Vent),
        (Attack::Spawn, Part::Bay),
    ];
    for warden in WARDENS {
        for (attack, part) in wants {
            let name = format!("{warden:?} {attack:?}");
            assert_eq!(boss::warden_part(attack), part, "{name}");
            let boss = warden_boss(warden, attack, 9);
            let inks = boss_ramps::inks(Theme::Fortress, boss.zone);
            let look = own_box(BossLook::of(&boss, inks, false, 0));
            assert_eq!(look.warden, Some(warden), "{name}");
            let hull = look.hull();
            assert_eq!(hull.sockets[0].part, part, "{name}");
            let (w, h) = hull.art.size();
            let board = board_at(&look);
            let at = look.hull_at(board, k);
            assert_eq!(at, board, "{name}: the hull is its box");
            assert_eq!(
                (at.0 + w / 2, at.1 + h / 2),
                (board.0 + look.size.0 * k / 2, board.1 + look.size.1 * k / 2),
                "{name}"
            );
            let canvas = alone(&look);
            let socket = hull.sockets[0];
            let art = boss::part_art(part, look.frame(&socket, 0));
            let visor = boss::visor_art(look.visor_frame());
            assert_eq!(look.visor_frame(), ACTIVE, "{name}: open while it fights");
            let pieces = [(art, socket.at), (visor, hull.visor.unwrap())];
            for (art, (sx, sy)) in pieces {
                let (pw, ph) = art.size();
                for y in 0..ph {
                    for x in 0..pw {
                        let symbol = art.row(y as usize)[x as usize];
                        let Some(want) = ink(symbol, &inks) else {
                            continue;
                        };
                        let got = canvas.get_fine(at.0 + sx + x, at.1 + sy + y);
                        // The visor sits under the part where they touch.
                        if got != Some(want) && art.size() == visor.size() {
                            continue;
                        }
                        assert_eq!(got, Some(want), "{name} ({x}, {y})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_wardens_visor_opens_by_shape() {
    // A warden's core reads open or shut by shape, never colour alone:
    // the same bezel, shut on a seam, open on a long slit of white at
    // least 6 art px long; never round (three times as wide as tall).
    // Shut while it comes down, open while it fights, broken on a wreck.
    let [shut, open, broken] = [REST, ACTIVE, BROKEN].map(boss::visor_art);
    let (w, h) = shut.size();
    assert!(w >= 3 * h, "a slot, not a ball");
    let outline = |art: &RampSprite| placed(art, (0, 0));
    assert_eq!(outline(&shut), outline(&open));
    assert_eq!(outline(&shut), outline(&broken));
    let slit = |art: &RampSprite| {
        (0..h)
            .map(|y| art.row(y as usize).iter().filter(|&&s| s == b'W').count())
            .max()
            .unwrap()
    };
    assert_eq!(slit(&shut), 0);
    assert!(slit(&open) >= 2 * 6, "{}", slit(&open));
    assert_eq!(slit(&broken), 0);
    for warden in WARDENS {
        let mut boss = warden_boss(warden, Attack::Fan, 1);
        let inks = boss_ramps::inks(Theme::Outpost, 1);
        assert_eq!(BossLook::of(&boss, inks, false, 0).visor_frame(), ACTIVE);
        boss.y = skyfire_core::BOSS_Y - 20.0;
        assert_eq!(BossLook::of(&boss, inks, false, 0).visor_frame(), REST);
        let wreck = BossLook {
            wreck: true,
            ..BossLook::warden(warden, Attack::Fan, inks, 0)
        };
        assert_eq!(wreck.visor_frame(), BROKEN);
    }
}

#[test]
fn a_fallen_warden_burns_in_its_own_hull() {
    // A warden's wreck is its own small hull, burnt, not a zone boss's:
    // what it draws round its centre stays inside its box (grown by the
    // shadow and the keyline), early on, before its plates fly far.
    let k = RENDER_SCALE;
    let inks = boss_ramps::inks(Theme::Outpost, 1);
    for warden in WARDENS {
        let look = own_box(BossLook::warden(warden, Attack::Ring, inks, 0));
        let mut canvas = Canvas::with_scale(BOARD.0, BOARD.1, k);
        let area = Rect::new(0, 0, BOARD.0, BOARD.1);
        canvas.fill_rect(area, BACK);
        let centre = (BOARD.0 * k / 2, BOARD.1 * k / 2);
        boss::draw_fallen(&mut canvas, &look, centre, 0, area);
        let (w, h) = (look.size.0 * k, look.size.1 * k);
        let (x0, y0) = (centre.0 - w / 2 - 2, centre.1 - h / 2 - 2);
        let (x1, y1) = (x0 + w + 4 + boss::SHADOW.0, y0 + h + 4 + boss::SHADOW.1);
        let hull_pixels = covered(&canvas)
            .into_iter()
            .filter(|&(x, y)| (x0..x1).contains(&x) && (y0..y1).contains(&y))
            .count();
        assert!(hull_pixels > 0, "{warden:?}");
        // The burnt hull: no pixel in its plain inks' face.
        let face = inks[0][boss_ramps::FACE];
        assert!(
            pixels(&canvas).all(|(x, y)| canvas.get_fine(x, y) != Some(face)),
            "{warden:?}: burnt"
        );
    }
}

/// Every champion's inks: each tint over each station, in each form.
fn champion_inks() -> Vec<(String, Tint, Inks)> {
    let mut all = Vec::new();
    for tint in boss_ramps::TINTS {
        for theme in THEMES {
            for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
                let inks = boss_ramps::tinted(boss_ramps::inks(theme, zone), Some(tint));
                all.push((format!("{tint:?} {theme:?} zone {zone}"), tint, inks));
            }
        }
    }
    all
}

#[test]
fn champions_stand_out_on_every_deck() {
    // A champion's face (its tint's step 6, the colour most of its hull
    // wears) or its black keyline stands 3:1 off every deck and sky tone,
    // in normal sight and as each dichromat sees it; its face stands 3:1
    // off its keyline; its hull ramp is the tint's (a ramp swap), its
    // trim and core its own; and no tint wears a bullet's ROSE or VIOLET
    // (rule B4; every step is checked in `every_boss_sprite_keeps_its_budget`).
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let tones = super::hibit_bosses::deck_tones();
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let mut misses = Vec::new();
    for (name, tint, inks) in champion_inks() {
        assert_eq!(inks[0], boss_ramps::champion(tint), "{name}");
        assert!(inks[0].iter().all(|c| !reserved.contains(c)), "{name}");
        let body = inks[0][boss_ramps::FACE];
        for &tone in &tones {
            let edge = contrast(body, tone).max(contrast(KEYLINE, tone));
            if edge < GRAPHICS {
                misses.push(format!("{name} on {tone:?}: {edge:.2}"));
            }
            for (sight, matrix) in DICHROMATS {
                let deck = seen_lum(tone, &matrix);
                let edge = ratio(seen_lum(body, &matrix), deck)
                    .max(ratio(seen_lum(KEYLINE, &matrix), deck));
                if edge < GRAPHICS {
                    misses.push(format!("{name} {sight} on {tone:?}: {edge:.2}"));
                }
            }
        }
        let inside = contrast(body, KEYLINE);
        if inside < GRAPHICS {
            misses.push(format!("{name} inside its keyline: {inside:.2}"));
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    for pair in boss_ramps::RAMPS.iter().map(|(_, r)| r) {
        assert!(pair.windows(2).all(|w| luminance(w[0]) < luminance(w[1])));
    }
}

#[test]
fn champions_read_apart_from_each_other_and_the_plain_boss() {
    // Where hue reads, each tint's face is a colour of its own: at least
    // 32 apart (a plain RGB distance) from the others and from the plain
    // and second-form faces. Where it does not, the crest carries it
    // (next test).
    let dist = |a: Rgb, b: Rgb| {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        ((d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)) as f32).sqrt()
    };
    let face = |inks: Inks| inks[0][boss_ramps::FACE];
    let mut faces: Vec<(String, Rgb)> = boss_ramps::TINTS
        .iter()
        .map(|&t| (format!("{t:?}"), boss_ramps::champion(t)[boss_ramps::FACE]))
        .collect();
    faces.push(("plain".into(), face(boss_ramps::inks(Theme::Outpost, 1))));
    let second = skyfire_core::SECOND_FORM_ZONE;
    faces.push((
        "second".into(),
        face(boss_ramps::inks(Theme::Outpost, second)),
    ));
    for (i, (a, ca)) in faces.iter().enumerate() {
        for (b, cb) in &faces[i + 1..] {
            assert!(dist(*ca, *cb) >= 32.0, "{a} and {b}: {ca:?} {cb:?}");
        }
    }
}

/// A champion's crest art.
fn crest_rows(tint: Tint) -> &'static [&'static str] {
    use crate::sprites::hibit_bosses::{EMBER_CREST, GILT_CREST, QUICK_CREST};
    match tint {
        Tint::Ember => &EMBER_CREST,
        Tint::Quick => &QUICK_CREST,
        Tint::Gilt => &GILT_CREST,
    }
}

#[test]
fn every_tint_wears_a_crest_of_its_own() {
    // Colour is never the only cue: each tint has a crest whose shape
    // shares at most 60 % of its pixels with another's (a blaze, two
    // chevrons, a crown), at least 4 x 5 art px. Every zone hull wears it
    // on plate clear of every part and second-form part, so nothing
    // covers it.
    for (i, &a) in boss_ramps::TINTS.iter().enumerate() {
        let shape = shape_of(crest_rows(a));
        let (w, h) = RampSprite::new(crest_rows(a)).size();
        let xs = shape.iter().map(|p| p.0);
        let ys = shape.iter().map(|p| p.1);
        let across = xs.clone().max().unwrap() - xs.min().unwrap() + 1;
        let tall = ys.clone().max().unwrap() - ys.min().unwrap() + 1;
        assert!(
            across >= 8 && tall >= 10,
            "{a:?}: {across} x {tall} of {w} x {h}"
        );
        for &b in &boss_ramps::TINTS[i + 1..] {
            let s = shared(&shape, &shape_of(crest_rows(b)));
            assert!(s <= 0.6, "{a:?} and {b:?} share {s:.2}");
        }
    }
    for kind in BossKind::ALL {
        let hull = boss::hull(kind);
        assert!(!hull.crests.is_empty(), "{kind:?}");
        let mut parts = HashSet::new();
        for socket in hull.sockets {
            for frame in [REST, ACTIVE, BROKEN] {
                parts.extend(placed(&boss::part_art(socket.part, frame), socket.at));
            }
        }
        let (frames, at) = boss::mk2_frames(kind);
        for frame in &frames {
            parts.extend(placed(frame, at));
        }
        for tint in boss_ramps::TINTS {
            let crest = boss::crest(tint);
            for &at in hull.crests {
                assert!(on_plate(&hull.art, &crest, at), "{kind:?} {tint:?}");
                let clash = placed(&crest, at).intersection(&parts).count();
                assert_eq!(clash, 0, "{kind:?} {tint:?}: under a part");
            }
        }
    }
}

#[test]
fn a_champion_shows_its_crest_where_it_says() {
    // Drawn, a champion differs from a boss in its tint's inks with no
    // crest only where its crests are (and their keylines), and there in
    // most of their pixels: the crest is drawn, keyed, over the plate.
    let k = RENDER_SCALE;
    for kind in BossKind::ALL {
        for tint in boss_ramps::TINTS {
            let zone = skyfire_core::SECOND_FORM_ZONE;
            let boss = fighting(kind, zone);
            let inks = boss_ramps::inks(Theme::Outpost, zone);
            let champion = BossLook {
                tint: Some(tint),
                ..BossLook::of(&boss, inks, false, 0)
            };
            let bare = BossLook {
                inks: boss_ramps::tinted(inks, Some(tint)),
                tint: None,
                ..champion
            };
            let diff = changed(&alone(&champion), &alone(&bare));
            let at = champion.hull_at(board_at(&champion), k);
            let crest = boss::crest(tint);
            let mut near = HashSet::new();
            let mut drawn = HashSet::new();
            for &(x, y) in champion.hull().crests {
                for p in placed(&crest, (at.0 + x, at.1 + y)) {
                    drawn.insert(p);
                    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                        near.insert((p.0 + dx, p.1 + dy));
                    }
                }
            }
            assert!(diff.iter().all(|p| near.contains(p)), "{kind:?} {tint:?}");
            let shown = diff.iter().filter(|p| drawn.contains(p)).count();
            assert!(
                2 * shown >= drawn.len(),
                "{kind:?} {tint:?}: {shown} of {}",
                drawn.len()
            );
        }
    }
}

/// The beacon's route icon's size in fine pixels (16 x 16 art px, a
/// route card's icon).
const BEACON_FINE: (i32, i32) = (32, 32);

/// The beacon's route icon: its rows (as `draw::node_icon` gives them)
/// in its own inks.
fn beacon_icon() -> Tag {
    Tag {
        art: RampSprite::new(crate::game::draw::node_icon(Node::Beacon)),
        inks: scene_ramps::NODE_BEACON,
    }
}

#[test]
fn the_beacon_icon_keeps_its_budget() {
    // A route card's icon (16 x 16 art px), at most a part's 12 colours,
    // 15-bit and off the bullets' hues; its inks are the beacon node's.
    let icon = beacon_icon();
    assert_eq!(icon.art.check(), Ok(()));
    assert_eq!(icon.art.size(), BEACON_FINE);
    let symbols = icon.art.symbols();
    assert!(symbols.len() <= PART_BUDGET, "{} colours", symbols.len());
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    for symbol in symbols {
        let color = ink(symbol, &icon.inks).unwrap();
        assert!(ramp::is_15_bit(color), "{color:?}");
        assert!(!reserved.contains(&color), "{color:?}");
    }
    assert_eq!(icon.inks, crate::palette::node(Node::Beacon));
    assert_eq!(crate::sprites::hibit_marks::beacon_rows(), &BEACON_ICON[..]);
    assert_ne!(
        crate::palette::node(Node::Beacon),
        crate::palette::node(Node::Hard)
    );
}

#[test]
fn the_beacon_icon_reads_apart_from_every_route_icon() {
    // By shape alone: the beacon's silhouette shares at most 60 % of its
    // pixels with any other route card's icon. And it stands off the
    // card's black: most of its pixels (the mast, the beams) 3:1 or more.
    let beacon = shape_of(&BEACON_ICON);
    for node in [
        Node::Normal,
        Node::Hard,
        Node::Nest,
        Node::Treasure,
        Node::Shop,
        Node::Derelict,
        Node::Repair,
        Node::Boss,
    ] {
        let s = shared(&beacon, &shape_of(crate::game::draw::node_icon(node)));
        assert!(s <= 0.6, "{node:?}: {s:.2}");
    }
    let icon = beacon_icon();
    let black = sandbox_ui::pixel::palette::BLACK;
    let bright = beacon
        .iter()
        .filter(|&&(x, y)| {
            let symbol = icon.symbol(x, y);
            contrast(ink(symbol, &icon.inks).unwrap(), black) >= GRAPHICS
        })
        .count();
    assert!(
        10 * bright >= 9 * beacon.len(),
        "{bright} of {}",
        beacon.len()
    );
}

#[test]
fn the_beacon_icon_draws_where_it_says() {
    // Drawn at a logical top-left on a route card's black, at scale 1
    // and 2, the icon covers 16 x 16 logical px a scale: its art where it
    // is opaque, the card elsewhere, pixel for pixel.
    let black = sandbox_ui::pixel::palette::BLACK;
    let area = Rect::new(0, 0, 48, 40);
    let at = (5, 3);
    let k = RENDER_SCALE;
    let icon = beacon_icon();
    for scale in [1, 2] {
        let mut canvas = Canvas::with_scale(area.w, area.h, k);
        canvas.fill_rect(area, black);
        icon.draw(&mut canvas, at, scale, area);
        for y in -2..BEACON_FINE.1 * scale + 2 {
            for x in -2..BEACON_FINE.0 * scale + 2 {
                let symbol = icon.symbol(x.div_euclid(scale), y.div_euclid(scale));
                let want = ink(symbol, &icon.inks).unwrap_or(black);
                let got = canvas.get_fine(at.0 * k + x, at.1 * k + y);
                assert_eq!(got, Some(want), "scale {scale} ({x}, {y})");
            }
        }
    }
}

/// The preview sheets, written only when `RUSTGAME_SHOTS` names a
/// folder:
/// - `skyfire-wardens`: each warden with each part, shut and open, at
///   1x on four backdrop tones, then at 2x (each tone a band);
/// - `skyfire-champions`: each zone hull plain, second form and in each
///   tint (zone 3), at 1x on the outpost deck and the refinery's;
/// - `skyfire-beacon`: every route card icon on its black card, the
///   beacon last, at 1x and 3x.
#[test]
fn round16_phase4_sheets() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    let tones = [
        ramp::DECK[1],
        ramp::SKY[2],
        ramp::DECK[4],
        palette::tiles(Theme::Refinery).hull[1],
    ];
    let attacks = [Attack::Fan, Attack::Ring, Attack::Spawn];
    let (cell_w, cell_h) = (50, 36);
    let band = cell_h + 72;
    let w = cell_w * (attacks.len() as i32 * 2) * 2 + 8;
    let h = band * tones.len() as i32;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (row, &tone) in tones.iter().enumerate() {
        let top = row as i32 * band;
        canvas.fill_rect(Rect::new(0, top, w, band), tone);
        let mut x = 4;
        for warden in WARDENS {
            for attack in attacks {
                for open in [false, true] {
                    let inks = boss_ramps::inks(Theme::Outpost, 1);
                    let look = BossLook {
                        open,
                        firing: open,
                        ring: open,
                        bays: open,
                        ..BossLook::warden(warden, attack, inks, 0)
                    };
                    boss::draw(&mut canvas, (x * k, (top + 4) * k), &look, area);
                    x += cell_w;
                }
            }
        }
        // 2x: the same at double size (a phone held close), one each.
        let mut x = 4;
        for warden in WARDENS {
            let inks = boss_ramps::inks(Theme::Outpost, 1);
            let look = BossLook {
                open: true,
                firing: true,
                ..BossLook::warden(warden, Attack::Fan, inks, 0)
            };
            let mut big = Canvas::with_scale(48, 32, k);
            let small = Rect::new(0, 0, 48, 32);
            big.fill_rect(small, tone);
            boss::draw(&mut big, (4 * k, 2 * k), &look, small);
            for yy in 0..64 {
                for xx in 0..96 {
                    let c = big.get_fine(xx, yy).unwrap();
                    let at = Rect::new(x * k + xx * 2, (top + cell_h) * k + yy * 2, 2, 2);
                    canvas.fill_fine(at, c);
                }
            }
            x += 100;
        }
    }
    shots.save("wardens", &canvas);

    let kinds = BossKind::ALL;
    let (cw, ch) = (80, 48);
    let looks = 5;
    let w = cw * looks + 8;
    let h = ch * kinds.len() as i32 * 2 + 8;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (band, theme) in [Theme::Outpost, Theme::Refinery].into_iter().enumerate() {
        let top = band as i32 * ch * kinds.len() as i32;
        let tone = palette::tiles(theme).hull[1];
        canvas.fill_rect(Rect::new(0, top, w, ch * kinds.len() as i32), tone);
        for (row, &kind) in kinds.iter().enumerate() {
            let y = top + row as i32 * ch + 4;
            let second = skyfire_core::SECOND_FORM_ZONE;
            let mut column = |i: i32, zone: u32, tint: Option<Tint>| {
                let mut look = BossLook::of(
                    &fighting(kind, zone),
                    boss_ramps::inks(theme, zone),
                    false,
                    0,
                );
                look.tint = tint;
                look.stage = 0;
                let (bw, _) = kind.size();
                let x = 4 + i * cw + (cw - bw as i32) / 2;
                boss::draw(&mut canvas, (x * k, y * k), &look, area);
            };
            column(0, 1, None);
            column(1, second, None);
            for (i, tint) in boss_ramps::TINTS.into_iter().enumerate() {
                column(2 + i as i32, second, Some(tint));
            }
        }
    }
    shots.save("champions", &canvas);

    let nodes = [
        Node::Normal,
        Node::Hard,
        Node::Nest,
        Node::Treasure,
        Node::Shop,
        Node::Derelict,
        Node::Repair,
        Node::Boss,
    ];
    let w = 24 * (nodes.len() as i32 + 1) + 56 + 8;
    let mut canvas = Canvas::with_scale(w, 60, k);
    let area = Rect::new(0, 0, w, 60);
    canvas.fill_rect(area, sandbox_ui::pixel::palette::BLACK);
    for (i, &node) in nodes.iter().enumerate() {
        let rows = crate::game::draw::node_icon(node);
        let inks = crate::palette::node(node);
        RampSprite::new(rows).draw(
            &mut canvas,
            ((4 + i as i32 * 24) * k, 4 * k),
            &inks,
            sandbox_ui::pixel::Look::PLAIN,
            area,
        );
    }
    let icon = beacon_icon();
    icon.draw(&mut canvas, (4 + nodes.len() as i32 * 24, 4), 1, area);
    icon.draw(&mut canvas, (4 + (nodes.len() as i32 + 1) * 24, 4), 3, area);
    shots.save("beacon", &canvas);
}

/// Before and after crops of a warden fight, written only when
/// `RUSTGAME_SHOTS` names a folder: `skyfire-warden-<hull>-<attack>-
/// <before|after>-<nn>`, a frame every 6 steps for 1 s with fire held.
/// Before: phase 3's stand-in (its kind's hull with only its core,
/// redrawn here as it was drawn). After: the game's own frame.
#[test]
fn warden_fight_frames() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let layout = landscape();
    let k = RENDER_SCALE;
    for (warden, kind, attack) in [
        (Warden::Skiff, BossKind::Core, Attack::Fan),
        (Warden::Picket, BossKind::Carrier, Attack::Ring),
        (Warden::Skiff, BossKind::Lancer, Attack::Spawn),
    ] {
        let mut game = playing();
        game.banners.live = None;
        game.field.set_zone(5);
        game.field.script.clear();
        game.field.leg = Leg::Boss;
        let mut start = Boss::warden(5, kind, 5, (warden, attack));
        start.y = skyfire_core::BOSS_Y;
        game.field.boss = Some(start);
        for step in 0..60u32 {
            game.field.ship.invulnerable = u32::MAX / 2;
            game.step(Held {
                fire: true,
                ..NOTHING
            });
            let Some(b) = game.field.boss.as_mut() else {
                break;
            };
            b.hp = start.hp;
            b.x = start.x;
            if step % 6 != 0 {
                continue;
            }
            let frame = step / 6;
            let mut after = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut after, &layout);
            let name = format!("warden-{warden:?}-{attack:?}");
            shots.save(&format!("{name}-after-{frame:02}"), &after);
            let b = game.field.boss.unwrap();
            let mut before = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut before, &layout);
            // Paint over the new hull with the deck under it, then draw
            // the stand-in: the kind's hull, its core alone.
            let inks = boss_ramps::inks(game.field.theme(), b.zone);
            let look = BossLook::of(&b, inks, false, game.steps);
            let rect = b.rect();
            let (x, y) = layout.to_canvas((rect.x, rect.y));
            stand_in(&mut before, (x * k, y * k), &look, layout.field_rect());
            shots.save(&format!("{name}-before-{frame:02}"), &before);
        }
    }
}

/// Phase 3's warden, redrawn for the before crops: its kind's hull keyed
/// over its shadow, its core alone on its socket, centred on its box.
fn stand_in(canvas: &mut Canvas, at: (i32, i32), look: &BossLook, area: Rect) {
    let hull = boss::hull(look.kind);
    let k = canvas.scale();
    let (w, h) = hull.art.size();
    let at = (
        at.0 + (look.size.0 * k - w) / 2,
        at.1 + (look.size.1 * k - h) / 2,
    );
    let look_plain = sandbox_ui::pixel::Look::PLAIN;
    let key = crate::palette::KEYLINE;
    hull.art.keyline(canvas, at, key, look_plain, area);
    hull.art.draw(canvas, at, &look.inks, look_plain, area);
    for socket in hull.sockets.iter().filter(|s| s.part == Part::Iris) {
        let art = boss::part_art(Part::Iris, if look.open { ACTIVE } else { REST });
        let p = (at.0 + socket.at.0, at.1 + socket.at.1);
        art.draw_keyed(canvas, p, &look.inks, look_plain, key, area);
    }
}

#[test]
fn a_champion_wears_its_tint_on_the_hull() {
    // Through the game's own path (`BossLook::of` a boss whose
    // `champion` is set, drawn in its zone's plain inks), the hull itself
    // wears the tint: its face is the tint's on the plate, and the plain
    // face is gone.
    for kind in BossKind::ALL {
        for tint in boss_ramps::TINTS {
            let zone = skyfire_core::SECOND_FORM_ZONE;
            let mut boss = fighting(kind, zone);
            boss.champion = Some(tint);
            let inks = boss_ramps::inks(Theme::Outpost, zone);
            let canvas = alone(&BossLook::of(&boss, inks, false, 0));
            let count = |c: Rgb| {
                pixels(&canvas)
                    .filter(|&(x, y)| canvas.get_fine(x, y) == Some(c))
                    .count()
            };
            let tinted = count(boss_ramps::champion(tint)[boss_ramps::FACE]);
            let plain = count(inks[0][boss_ramps::FACE]);
            assert!(tinted > 1000, "{kind:?} {tint:?}: {tinted}");
            assert_eq!(plain, 0, "{kind:?} {tint:?}");
        }
    }
}

// Phase 5: the late kinds (2.7), the synergy sigils, and two phase 4
// follow-ups (a fallen champion burns dark; the crown carries its tint).

use crate::game::draw::cast::stacker_lead;
use crate::palette::cast_ramps;
use crate::sprites::hibit_marks::synergy_sigil;
use skyfire_core::Synergy;

/// Every kind of enemy, the late ones last.
const ALL_KINDS: [Kind; 9] = draw::KINDS;
const LATE: [Kind; 2] = [Kind::Stacker, Kind::Waller];

/// The late kinds' frames, with the inks they are drawn in: idle, a
/// stacker's lead, flashed and marked (the marks' first ramp is gold).
fn late_looks() -> Vec<(String, Kind, RampSprite<'static>, Inks)> {
    let mut all = Vec::new();
    for kind in LATE {
        let (frames, inks) = draw::enemy_cast(kind);
        let mut arts: Vec<(String, RampSprite<'static>)> = frames
            .iter()
            .enumerate()
            .map(|(i, &a)| (format!("{kind:?} {i}"), a))
            .collect();
        if kind == Kind::Stacker {
            for (i, &a) in stacker_lead().iter().enumerate() {
                arts.push((format!("{kind:?} lead {i}"), a));
            }
        }
        for (name, art) in arts {
            all.push((name.clone(), kind, art, inks));
            all.push((format!("{name} flashed"), kind, art, cast_ramps::FLASHED));
            all.push((
                format!("{name} marked"),
                kind,
                art,
                cast_ramps::marked(inks),
            ));
        }
    }
    all
}

#[test]
fn late_kinds_keep_their_budgets() {
    // Twice their hit boxes (which art never changes), every frame the
    // same size, within their class's colours (section 4: a 16 x 16
    // stacker is small, 10; a 32 x 16 waller big, 13), every colour a
    // ramp step and none a bullet's ROSE or VIOLET 4 to 7 (rule B4).
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    let k = RENDER_SCALE as f32;
    for (name, kind, art, inks) in late_looks() {
        assert_eq!(art.check(), Ok(()), "{name}");
        let (w, h) = art.size();
        assert_eq!((w as f32 / k, h as f32 / k), kind.size(), "{name}");
        let budget = match kind {
            Kind::Stacker => 10,
            _ => 13,
        };
        let symbols = art.symbols();
        assert!(
            symbols.len() <= budget,
            "{name}: {} colours, budget {budget}",
            symbols.len()
        );
        for symbol in symbols {
            let color = ink(symbol, &inks).expect("a ramp symbol");
            let own = cast_ramps::RAMPS.iter().any(|(_, r)| r.contains(&color));
            assert!(ramp::is_ramp_step(color) || own, "{name}: {color:?}");
            assert!(ramp::is_15_bit(color), "{name}: {color:?}");
            assert!(!reserved.contains(&color), "{name}: {color:?}");
        }
    }
    // The waller is plated (it takes the plate rim) and the stacker not:
    // the core's rule, which the art follows.
    assert!(Kind::Waller.plated() && !Kind::Stacker.plated());
}

/// The colour most of `art`'s pixels wear.
fn most_worn(art: &RampSprite, inks: &Inks) -> Rgb {
    let (w, h) = art.size();
    let mut counts = std::collections::HashMap::new();
    for r in 0..h as usize {
        for &symbol in &art.row(r)[..w as usize] {
            if symbol != b'.' {
                *counts.entry(symbol).or_insert(0) += 1;
            }
        }
    }
    let most = counts.into_iter().max_by_key(|&(s, n)| (n, s)).unwrap().0;
    ink(most, inks).unwrap()
}

#[test]
fn late_kinds_stand_out_on_every_deck_and_sky() {
    // On every tone under the action (each station's plates and glows,
    // the deck's steps 0 to 4, the sky's 0 to 3), the body (the colour
    // most of it wears) or its black keyline stands 3:1 off the tone, in
    // normal sight and as each dichromat sees it; and the body 3:1 off
    // its keyline. Plain, flashed and marked.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let tones = super::hibit_bosses::deck_tones();
    let mut misses = Vec::new();
    for (name, _, art, inks) in late_looks() {
        let body = most_worn(&art, &inks);
        for &tone in &tones {
            let edge = contrast(body, tone).max(contrast(KEYLINE, tone));
            if edge < GRAPHICS {
                misses.push(format!("{name} on {tone:?}: {edge:.2}"));
            }
            for (sight, matrix) in DICHROMATS {
                let deck = seen_lum(tone, &matrix);
                let edge = ratio(seen_lum(body, &matrix), deck)
                    .max(ratio(seen_lum(KEYLINE, &matrix), deck));
                if edge < GRAPHICS {
                    misses.push(format!("{name} {sight} on {tone:?}: {edge:.2}"));
                }
            }
        }
        let inside = contrast(body, KEYLINE);
        if inside < GRAPHICS {
            misses.push(format!("{name} inside its keyline: {inside:.2}"));
        }
        for (sight, matrix) in DICHROMATS {
            let inside = ratio(seen_lum(body, &matrix), seen_lum(KEYLINE, &matrix));
            if inside < GRAPHICS {
                misses.push(format!("{name} {sight} inside its keyline: {inside:.2}"));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

#[test]
fn the_stacker_lead_reads_by_its_lens() {
    // The tell before a stack (2.7): the lens in its nose, 4 x 2 art px
    // (rule 7), goes from a dark ember to a light one, at least 3:1
    // brighter, in every sight; the body does not change.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let (idle, inks) = draw::enemy_cast(Kind::Stacker);
    let lead = stacker_lead();
    let lens = |art: &RampSprite| -> Vec<(i32, i32, u8)> {
        (28..32)
            .flat_map(|y| (12..20).map(move |x| (x, y)))
            .map(|(x, y)| (x, y, art.row(y as usize)[x as usize]))
            .collect()
    };
    for (i, art) in idle.iter().chain(&lead).enumerate() {
        let cells = lens(art);
        assert_eq!(cells.len(), 8 * 4, "frame {i}");
        assert!(
            // (White hot at the lead's end: ember up to white.)
            cells
                .iter()
                .all(|&(_, _, s)| (b'a'..=b'h').contains(&s) || s == b'W'),
            "frame {i}: the lens is all ember"
        );
    }
    let mean = |art: &RampSprite, matrix: Option<&[[f32; 3]; 3]>| {
        let cells = lens(art);
        let sum: f32 = cells
            .iter()
            .map(|&(_, _, s)| {
                let c = ink(s, &inks).unwrap();
                // Normal sight: the identity, linearised as the WCAG does.
                let normal = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
                seen_lum(c, matrix.unwrap_or(&normal))
            })
            .sum();
        sum / cells.len() as f32
    };
    for idle in &idle {
        for lead in &lead {
            assert!(ratio(mean(lead, None), mean(idle, None)) >= GRAPHICS);
            for (sight, matrix) in DICHROMATS {
                let read = ratio(mean(lead, Some(&matrix)), mean(idle, Some(&matrix)));
                assert!(read >= GRAPHICS, "{sight}: {read:.2}");
            }
            // Only the lens and the vents change: the stack's shape and
            // its jade body stay.
            for y in 0..32 {
                for (a, b) in idle.row(y).iter().zip(lead.row(y)) {
                    assert_eq!(*a == b'.', *b == b'.', "row {y}: same silhouette");
                    if a.is_ascii_digit() || b.is_ascii_digit() {
                        assert_eq!(a, b, "row {y}: the jade is the same");
                    }
                }
            }
        }
    }
}

/// An enemy's opaque fine pixels (frame 0), as a set.
fn mask(kind: Kind) -> HashSet<(i32, i32)> {
    let (frames, _) = draw::enemy_cast(kind);
    let art = frames[0];
    let (w, h) = art.size();
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| art.row(y as usize)[x as usize] != b'.')
        .collect()
}

/// `a` and `b` as a phone shows them at 1x: one logical px lit where
/// any of its fine px is.
fn logical(cells: &HashSet<(i32, i32)>) -> HashSet<(i32, i32)> {
    cells
        .iter()
        .map(|&(x, y)| (x / RENDER_SCALE, y / RENDER_SCALE))
        .collect()
}

/// The share of their union two silhouettes differ in, laid with their
/// centres together, at the best of small shifts (the closest match).
fn differ(a: &HashSet<(i32, i32)>, b: &HashSet<(i32, i32)>) -> f32 {
    let centre = |s: &HashSet<(i32, i32)>| {
        let (x0, x1) = (
            s.iter().map(|p| p.0).min().unwrap(),
            s.iter().map(|p| p.0).max().unwrap(),
        );
        let (y0, y1) = (
            s.iter().map(|p| p.1).min().unwrap(),
            s.iter().map(|p| p.1).max().unwrap(),
        );
        ((x0 + x1) / 2, (y0 + y1) / 2)
    };
    let (ca, cb) = (centre(a), centre(b));
    let mut best = f32::MAX;
    for dx in -2..=2 {
        for dy in -2..=2 {
            let moved: HashSet<(i32, i32)> = b
                .iter()
                .map(|&(x, y)| (x - cb.0 + ca.0 + dx, y - cb.1 + ca.1 + dy))
                .collect();
            let union = a.union(&moved).count();
            let both = a.intersection(&moved).count();
            best = best.min((union - both) as f32 / union as f32);
        }
    }
    best
}

#[test]
fn late_kinds_read_apart_by_silhouette() {
    // As black shapes, at the fine density and at 1x on a phone, each
    // late kind differs from every other enemy in at least a third of
    // the pixels the two cover, at their closest overlap.
    for kind in LATE {
        for other in ALL_KINDS.into_iter().filter(|&o| o != kind) {
            let fine = differ(&mask(kind), &mask(other));
            let phone = differ(&logical(&mask(kind)), &logical(&mask(other)));
            assert!(fine >= 1.0 / 3.0, "{kind:?} and {other:?}: {fine:.2} fine");
            assert!(
                phone >= 1.0 / 3.0,
                "{kind:?} and {other:?}: {phone:.2} at 1x"
            );
        }
    }
    // And by their own marks of shape: the stacker's three plates
    // narrow down its spine with deep notches between them (only the
    // 4 px spine between), the waller's underside is crenellated (five
    // gaps between its towers and teeth) and its towers stand above it.
    let stacker = logical(&mask(Kind::Stacker));
    for y in [4, 8] {
        let width = (0..16).filter(|&x| stacker.contains(&(x, y))).count();
        assert_eq!(width, 4, "the notch at row {y}");
    }
    let widths: Vec<usize> = [2, 6, 10]
        .iter()
        .map(|&y| (0..16).filter(|&x| stacker.contains(&(x, y))).count())
        .collect();
    assert!(
        widths.windows(2).all(|w| w[0] > w[1]),
        "plates narrow: {widths:?}"
    );
    assert!(widths[2] >= 8, "the last plate: {widths:?}");
    let waller = logical(&mask(Kind::Waller));
    let row: Vec<bool> = (0..32).map(|x| waller.contains(&(x, 12))).collect();
    let gaps = row.windows(2).filter(|w| w[0] && !w[1]).count();
    assert_eq!(gaps, 5, "the waller's ports: {row:?}");
    let top: Vec<bool> = (0..32).map(|x| waller.contains(&(x, 1))).collect();
    assert!(
        top[..5].iter().all(|&t| t) && top[27..].iter().all(|&t| t),
        "towers"
    );
    assert!(
        top[5..27].iter().all(|&t| !t),
        "the slab sits below its towers"
    );
}

/// A game in play with one enemy of `kind` at field (120, 100), plain
/// (no mark, elite, spite or flash) and nothing else on the field.
fn with_one(kind: Kind) -> Game {
    let mut game = playing();
    game.field.script.clear();
    game.field.spawn(Wave::Column { x: 120.0, count: 1 }, None);
    game.field.enemies.truncate(1);
    let enemy = &mut game.field.enemies[0];
    enemy.kind = kind;
    enemy.hp = kind.hp();
    (enemy.x, enemy.y) = (120.0, 100.0);
    enemy.carries = None;
    enemy.elite = None;
    enemy.spite = false;
    enemy.flash = 0;
    game
}

#[test]
fn late_kinds_fit_their_hit_boxes() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // Drawn in play, the art covers its hit box (twice it in fine px)
    // edge to edge, and nothing it draws strays past it but the 1 fine
    // px keyline.
    let k = RENDER_SCALE;
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        for kind in LATE {
            let mut game = with_one(kind);
            let rect = game.field.enemies[0].rect();
            let mut with = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut with, &layout);
            game.field.enemies.clear();
            let mut without = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut without, &layout);
            let drawn = changed(&with, &without);
            assert!(!drawn.is_empty(), "{name} {kind:?}");
            let (x, y) = layout.to_canvas((rect.x, rect.y));
            let (x0, y0) = (x * k, y * k);
            let (x1, y1) = (x0 + rect.w as i32 * k, y0 + rect.h as i32 * k);
            for &(px, py) in &drawn {
                assert!(
                    (x0 - 1..=x1).contains(&px) && (y0 - 1..=y1).contains(&py),
                    "{name} {kind:?}: ({px}, {py}) outside {x0}..{x1} x {y0}..{y1}"
                );
            }
            let min_x = drawn.iter().map(|p| p.0).min().unwrap();
            let max_x = drawn.iter().map(|p| p.0).max().unwrap();
            let min_y = drawn.iter().map(|p| p.1).min().unwrap();
            let max_y = drawn.iter().map(|p| p.1).max().unwrap();
            assert!(min_x <= x0 && max_x >= x1 - 1, "{name} {kind:?}: its width");
            assert!(
                min_y <= y0 && max_y >= y1 - 1,
                "{name} {kind:?}: its height"
            );
        }
    }
}

#[test]
fn the_waller_takes_the_plate_rim_and_the_stacker_not() {
    // The hi-bit look's own rule, kept while that look exists.
    let _hibit = hibit_look();
    // From the plating sector on, a plated heavy's underside wears the
    // plate rim (a cool chrome no plated kind wears in its art): the
    // waller's towers and teeth, never the stacker.
    let layout = landscape();
    for kind in LATE {
        let mut game = with_one(kind);
        game.field.stage = skyfire_core::PLATE_FROM;
        let plated = game.field.is_plated(&game.field.enemies[0]);
        assert_eq!(plated, kind.plated(), "{kind:?}");
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        let rim = pixels(&canvas)
            .filter(|&(x, y)| canvas.get_fine(x, y) == Some(cast_ramps::PLATE_RIM))
            .count();
        if plated {
            // Two fine px under each of its 64 columns.
            assert!(rim >= 2 * 64, "{kind:?}: {rim}");
        }
        let (frames, inks) = draw::enemy_cast(kind);
        for art in frames {
            for symbol in art.symbols() {
                assert_ne!(ink(symbol, &inks), Some(cast_ramps::PLATE_RIM), "{kind:?}");
            }
        }
    }
}

// The synergy sigils.

fn all_synergy_sigils() -> Vec<(Synergy, Sigil)> {
    Synergy::ALL
        .into_iter()
        .map(|s| (s, synergy_sigil(s)))
        .collect()
}

#[test]
fn synergy_sigils_keep_the_sigil_budget() {
    // A fracture sigil's type and size (12 x 12 art px), rank 0 and no
    // pips, at most 6 colours, all LINK, none a bullet's.
    let reserved: Vec<Rgb> = ramp::ROSE[4..]
        .iter()
        .chain(&ramp::VIOLET[4..])
        .copied()
        .collect();
    for (s, sigil) in all_synergy_sigils() {
        assert_eq!(sigil.plate.check(), Ok(()), "{s:?}");
        assert_eq!(sigil.plate.size(), SIGIL_FINE, "{s:?}");
        assert_eq!(sigil.rank, 0, "{s:?}");
        assert_eq!(sigil.pips().count(), 0, "{s:?}");
        assert_eq!(sigil.inks, mark_ramps::SYNERGY, "{s:?}");
        let symbols = sigil.plate.symbols();
        assert!(symbols.len() <= SIGIL_BUDGET, "{s:?}: {}", symbols.len());
        for symbol in symbols {
            let color = ink(symbol, &sigil.inks).unwrap();
            assert!(mark_ramps::LINK.contains(&color), "{s:?}: {color:?}");
            assert!(!reserved.contains(&color), "{s:?}: {color:?}");
        }
    }
}

#[test]
fn synergy_sigils_read_apart_from_the_other_marks() {
    // By shape: a hexagon, its four corners clear where a fracture's
    // square plate is solid but for a 2 px chamfer, pointed on top and
    // below; by colour where colour reads: no step of FAULT, GOLD (the
    // boons) or STEEL (the assist tag). And the six glyphs differ in a
    // third of the pixels either covers.
    let hexagon = |sigil: &Sigil| -> Vec<bool> {
        (0..24)
            .flat_map(|y| (0..24).map(move |x| (x, y)))
            .map(|(x, y)| sigil.symbol(x, y) != b'.')
            .collect()
    };
    let fracture = hexagon(&fracture_sigil(Fracture::Crowded, 0));
    for (s, sigil) in all_synergy_sigils() {
        for (x, y) in [
            (0, 0),
            (23, 0),
            (0, 23),
            (23, 23),
            (4, 1),
            (19, 1),
            (4, 22),
            (19, 22),
        ] {
            assert_eq!(sigil.symbol(x, y), b'.', "{s:?}: corner ({x}, {y})");
        }
        for y in [0, 23] {
            let row: Vec<u8> = (0..24).map(|x| sigil.symbol(x, y)).collect();
            let width = row.iter().filter(|&&c| c != b'.').count();
            assert!(width <= 4, "{s:?}: a point at row {y}, {width} wide");
        }
        let shape = hexagon(&sigil);
        let apart = shape.iter().zip(&fracture).filter(|(a, b)| a != b).count();
        assert!(
            apart >= 24 * 24 / 8,
            "{s:?}: {apart} px from a fracture's plate"
        );
        for symbol in sigil.plate.symbols() {
            let color = ink(symbol, &sigil.inks).unwrap();
            for (name, r) in [
                ("FAULT", mark_ramps::FAULT),
                ("GOLD", ramp::GOLD),
                ("STEEL", ramp::STEEL),
            ] {
                assert!(!r.contains(&color), "{s:?}: a {name} step");
            }
        }
    }
    let glyph_step = |i: usize| b'0' + i as u8;
    let glyph = |s: Synergy| -> Vec<bool> {
        let sigil = synergy_sigil(s);
        (0..24)
            .flat_map(|y| (0..24).map(move |x| (x, y)))
            .map(|(x, y)| {
                let c = sigil.symbol(x, y);
                [
                    mark_ramps::GLYPH,
                    mark_ramps::GLYPH_TOP,
                    mark_ramps::RIM_LIT,
                ]
                .iter()
                .any(|&i| c == glyph_step(i))
                    && (3..21).contains(&x)
                    && (3..21).contains(&y)
            })
            .collect()
    };
    for (i, &a) in Synergy::ALL.iter().enumerate() {
        for &b in &Synergy::ALL[i + 1..] {
            let (ga, gb) = (glyph(a), glyph(b));
            let union = ga.iter().zip(&gb).filter(|(x, y)| **x || **y).count();
            let differ = ga.iter().zip(&gb).filter(|(x, y)| x != y).count();
            assert!(differ * 3 >= union, "{a:?} and {b:?}: {differ} of {union}");
        }
    }
}

#[test]
fn synergy_sigils_stand_out_on_the_panels() {
    // On every panel and card fill the lit rim stands 3:1 off the fill;
    // inside, the glyph's body 3:1 off the well; in every sight. The art
    // wears those steps in those roles: the top and left rims lit, the
    // right and lower rims shaded, the well the most worn step, and the
    // glyph (rule 7) at least 3 art px across and tall.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let link = mark_ramps::LINK;
    let (lit, well, glyph) = (
        link[mark_ramps::RIM_LIT],
        link[mark_ramps::WELL],
        link[mark_ramps::GLYPH],
    );
    let mut misses = Vec::new();
    let mut pairs: Vec<(String, Rgb, Rgb)> = fills()
        .into_iter()
        .map(|f| (format!("lit rim on {f:?}"), lit, f))
        .collect();
    pairs.push(("glyph in its well".into(), glyph, well));
    for (what, a, b) in pairs {
        if contrast(a, b) < GRAPHICS {
            misses.push(format!("{what}: {:.2}", contrast(a, b)));
        }
        for (sight, matrix) in DICHROMATS {
            let read = ratio(seen_lum(a, &matrix), seen_lum(b, &matrix));
            if read < GRAPHICS {
                misses.push(format!("{what} {sight}: {read:.2}"));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    let step = |i: usize| b'0' + i as u8;
    for (s, sigil) in all_synergy_sigils() {
        assert_eq!(sigil.symbol(11, 0), step(mark_ramps::RIM_LIT), "{s:?}: top");
        assert_eq!(
            sigil.symbol(0, 10),
            step(mark_ramps::RIM_LIT),
            "{s:?}: left"
        );
        assert_eq!(
            sigil.symbol(23, 10),
            step(mark_ramps::RIM_SHADE),
            "{s:?}: right"
        );
        assert_eq!(
            sigil.symbol(12, 23),
            step(mark_ramps::RIM_SHADE),
            "{s:?}: foot"
        );
        let mut counts = std::collections::HashMap::new();
        for y in 0..24 {
            for x in 0..24 {
                *counts.entry(sigil.symbol(x, y)).or_insert(0) += 1;
            }
        }
        counts.remove(&b'.');
        let most = counts.iter().max_by_key(|&(s, n)| (n, s)).unwrap().0;
        assert_eq!(*most, step(mark_ramps::WELL), "{s:?}: the well");
        let lit_glyph: Vec<(i32, i32)> = (3..21)
            .flat_map(|y| (3..21).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let c = sigil.symbol(x, y);
                c == step(mark_ramps::GLYPH) || c == step(mark_ramps::GLYPH_TOP)
            })
            .collect();
        let span = |f: fn(&(i32, i32)) -> i32| {
            let v: Vec<i32> = lit_glyph.iter().map(f).collect();
            v.iter().max().unwrap() - v.iter().min().unwrap() + 1
        };
        assert!(span(|p| p.0) >= 3 * RENDER_SCALE, "{s:?}: glyph width");
        assert!(span(|p| p.1) >= 3 * RENDER_SCALE, "{s:?}: glyph height");
    }
}

#[test]
fn a_synergy_sigil_draws_where_it_says() {
    // Pixel exact: drawn at a logical top-left on a panel, at scale 1
    // and 2, every fine px is its art where opaque and the panel
    // elsewhere.
    let k = RENDER_SCALE;
    for scale in [1, 2] {
        let area = Rect::new(0, 0, 40, 40);
        let at = (5, 3);
        for (s, sigil) in all_synergy_sigils() {
            let mut canvas = Canvas::with_scale(area.w, area.h, k);
            canvas.fill_rect(area, scene_ramps::PANEL[0]);
            sigil.draw(&mut canvas, at, scale, area);
            for y in 0..SIGIL_FINE.1 * scale {
                for x in 0..SIGIL_FINE.0 * scale {
                    let symbol = sigil.symbol(x / scale, y / scale);
                    let want = ink(symbol, &sigil.inks).unwrap_or(scene_ramps::PANEL[0]);
                    let got = canvas.get_fine(at.0 * k + x, at.1 * k + y);
                    assert_eq!(got, Some(want), "{s:?} x{scale} ({x}, {y})");
                }
            }
            // Nothing past its box.
            let outside = pixels(&canvas)
                .filter(|&(x, y)| {
                    let (dx, dy) = (x - at.0 * k, y - at.1 * k);
                    !((0..SIGIL_FINE.0 * scale).contains(&dx)
                        && (0..SIGIL_FINE.1 * scale).contains(&dy))
                })
                .all(|(x, y)| canvas.get_fine(x, y) == Some(scene_ramps::PANEL[0]));
            assert!(outside, "{s:?} x{scale}");
        }
    }
}

// Phase 4 follow-ups.

#[test]
fn a_fallen_champion_burns_dark() {
    // Every champion's wreck hull is burnt: its face no lighter than a
    // plain wreck's (the plain hull two steps down), in every sight, and
    // far darker than its living face; yet each tint's wreck is its own
    // (it burns from its tint, not as the plain boss).
    let face = boss_ramps::FACE;
    for theme in THEMES {
        for zone in [1, skyfire_core::SECOND_FORM_ZONE] {
            let plain = boss_ramps::inks(theme, zone);
            let plain_wreck = boss_ramps::wrecked(plain)[0][face];
            let ceiling = luminance(boss_ramps::wrecked(boss_ramps::inks(theme, 1))[0][face])
                .max(luminance(plain_wreck));
            for tint in boss_ramps::TINTS {
                let worn = boss_ramps::tinted(plain, Some(tint));
                let burnt = boss_ramps::wrecked(worn);
                let wreck_face = burnt[0][face];
                let name = format!("{tint:?} {theme:?} zone {zone}");
                assert!(
                    luminance(wreck_face) <= ceiling * 1.05,
                    "{name}: {wreck_face:?} {:.3} over {ceiling:.3}",
                    luminance(wreck_face)
                );
                let live = worn[0][face];
                let fall = contrast(live, wreck_face);
                assert!(fall >= 2.0, "{name}: {live:?} to {wreck_face:?}, {fall:.2}");
                for (sight, matrix) in DICHROMATS {
                    let seen = seen_lum(wreck_face, &matrix);
                    let roof = seen_lum(
                        boss_ramps::wrecked(boss_ramps::inks(theme, 1))[0][face],
                        &matrix,
                    )
                    .max(seen_lum(plain_wreck, &matrix));
                    assert!(
                        seen <= roof * 1.15 + 0.01,
                        "{name} {sight}: {seen:.3} {roof:.3}"
                    );
                }
                assert_ne!(burnt[0], boss_ramps::wrecked(plain)[0], "{name}");
                // Trim and core burn as before.
                assert_eq!(burnt[1], boss_ramps::wrecked(plain)[1], "{name}");
                assert_eq!(burnt[2], boss_ramps::wrecked(plain)[2], "{name}");
            }
        }
    }
}

#[test]
fn a_fallen_gilt_champion_draws_no_bright_gold() {
    // Through the wreck's own path (`draw_fallen`), a GILT champion's
    // hull shows none of its living gold steps (4 to 7 of GILT_HULL)
    // and its face is the burnt one.
    let k = RENDER_SCALE;
    let wreck = crate::game::Wreck {
        x: 120.0,
        y: 120.0,
        step: 0,
        theme: Theme::Outpost,
        kind: BossKind::Core,
        lap: 3,
        warden: None,
        attack: Attack::Ring,
        champion: Some(Tint::Gilt),
    };
    let inks = boss_ramps::inks(Theme::Outpost, 3);
    let look = BossLook::fallen(&wreck, inks);
    let area = Rect::new(0, 0, BOARD.0, BOARD.1);
    let mut canvas = Canvas::with_scale(BOARD.0, BOARD.1, k);
    canvas.fill_rect(area, BACK);
    boss::draw_fallen(
        &mut canvas,
        &look,
        (BOARD.0 * k / 2, BOARD.1 * k / 2),
        0,
        area,
    );
    let bright: Vec<Rgb> = boss_ramps::GILT_HULL[4..].to_vec();
    let mut burnt_face = 0;
    for (x, y) in pixels(&canvas) {
        let c = canvas.get_fine(x, y).unwrap();
        assert!(!bright.contains(&c), "({x}, {y}): {c:?}");
        if c == boss_ramps::GILT_WRECK[boss_ramps::FACE] {
            burnt_face += 1;
        }
    }
    assert!(burnt_face > 500, "{burnt_face}");
}

#[test]
fn the_crown_carries_its_tint() {
    // The champion's crown (`mark_ramps::crown`, for the HUD's, plate's
    // and map's mark): its light points are a colour, not white (a
    // channel spread of at least 25 % of the brightest), each tint's
    // apart from the others' (32 apart), on its black plate 4.5:1 (the
    // tint's name is written in it) and the band 3:1, in every sight.
    let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    let black = sandbox_ui::pixel::palette::BLACK;
    let spread = |(r, g, b): Rgb| {
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        f32::from(hi - lo) / f32::from(hi.max(1))
    };
    let dist = |a: Rgb, b: Rgb| {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        ((d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)) as f32).sqrt()
    };
    for tint in boss_ramps::TINTS {
        let (band, point) = mark_ramps::crown(tint);
        assert!(spread(point) >= 0.25, "{tint:?}: {point:?} is near white");
        assert!(luminance(point) < 230.0, "{tint:?}: {point:?}");
        assert!(contrast(point, black) >= TEXT, "{tint:?} point");
        assert!(contrast(band, black) >= GRAPHICS, "{tint:?} band");
        for (sight, matrix) in DICHROMATS {
            let read = ratio(seen_lum(point, &matrix), seen_lum(black, &matrix));
            assert!(read >= TEXT, "{tint:?} {sight}: {read:.2}");
        }
        // Its own tint's ramp.
        let own = match tint {
            Tint::Ember => ramp::EMBER,
            Tint::Quick => ramp::QUICK,
            Tint::Gilt => ramp::GILT,
        };
        assert!(own.contains(&band) && own.contains(&point), "{tint:?}");
    }
    for (i, &a) in boss_ramps::TINTS.iter().enumerate() {
        for &b in &boss_ramps::TINTS[i + 1..] {
            let (pa, pb) = (mark_ramps::crown(a).1, mark_ramps::crown(b).1);
            assert!(dist(pa, pb) >= 32.0, "{a:?} and {b:?}");
        }
    }
}

// Preview sheets and a field shot, written only when `RUSTGAME_SHOTS`
// names a folder.

/// The late kinds (every frame: idle, lead, flashed, marked) at 1x and
/// 4x on the deck and sky tones; the synergy sigils at 1x and 4x on the
/// panel fills beside the fracture sigils and the assist tag; the
/// champions' wrecks before and after; the crowns. `skyfire-late.ppm`,
/// `skyfire-synergy.ppm`, `skyfire-wrecks.ppm`.
#[test]
fn late_sheet() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire") else {
        return;
    };
    let k = RENDER_SCALE;
    let looks = late_looks();
    let tones: Vec<Rgb> = vec![
        ramp::SKY[0],
        ramp::SKY[3],
        ramp::DECK[1],
        ramp::DECK[3],
        ramp::DECK[4],
        palette::tiles(Theme::Refinery).hull[1],
    ];
    let pad = 4;
    // The widest frame (the waller, 64 fine) at 4x, in logical px.
    let cell = 64 * 4 / k + pad;
    let band = pad + 16 + 2 * pad + 32 * 4 / k + pad;
    let w = pad + looks.len() as i32 * cell;
    let h = tones.len() as i32 * band;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (row, &tone) in tones.iter().enumerate() {
        let top = row as i32 * band;
        canvas.fill_rect(Rect::new(0, top, w, band), tone);
        for (i, (_, _, art, inks)) in looks.iter().enumerate() {
            let x = pad + i as i32 * cell;
            let look1 = sandbox_ui::pixel::Look::PLAIN;
            art.draw_keyed(
                &mut canvas,
                (x * k, (top + pad) * k),
                inks,
                look1,
                KEYLINE,
                area,
            );
            let look4 = sandbox_ui::pixel::Look::scaled(4);
            art.draw_keyed(
                &mut canvas,
                (x * k, (top + pad + 18) * k),
                inks,
                look4,
                KEYLINE,
                area,
            );
        }
    }
    shots.save("late", &canvas);

    // The sigils.
    let mut sigils: Vec<Sigil> = Synergy::ALL.into_iter().map(synergy_sigil).collect();
    sigils.extend(
        Fracture::ALL
            .into_iter()
            .map(|f| fracture_sigil(f, f.max_rank())),
    );
    let fills = fills();
    let small = SIGIL_ART + pad;
    let big = SIGIL_ART * 4 + pad;
    let band = SIGIL_ART + 4 * SIGIL_ART + 3 * pad;
    let w = pad + (sigils.len() as i32 + 1) * big;
    let h = fills.len() as i32 * band;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    for (row, &fill) in fills.iter().enumerate() {
        let top = row as i32 * band;
        canvas.fill_rect(Rect::new(0, top, w, band), fill);
        for (i, sigil) in sigils.iter().enumerate() {
            sigil.draw(&mut canvas, (pad + i as i32 * small, top + pad), 1, area);
            let at = ((pad + i as i32 * big) * k, (top + 2 * pad + SIGIL_ART) * k);
            sigil.draw_fine(&mut canvas, at, 4, area);
        }
        let tag = assist_tag();
        let x = pad + sigils.len() as i32 * small;
        tag.draw(&mut canvas, (x, top + pad), 1, area);
        let at = (
            (pad + sigils.len() as i32 * big) * k,
            (top + 2 * pad + SIGIL_ART) * k,
        );
        tag.draw_fine(&mut canvas, at, 4, area);
    }
    shots.save("synergy", &canvas);

    // Wrecks: each tint, living then fallen; then the crowns' colours as
    // swatches (band, points) on black.
    let tints = [None, Some(Tint::Ember), Some(Tint::Quick), Some(Tint::Gilt)];
    let (cw, ch) = (80, 50);
    let w = cw * tints.len() as i32;
    let h = ch * 2 + 16;
    let mut canvas = Canvas::with_scale(w, h, k);
    let area = Rect::new(0, 0, w, h);
    canvas.fill_rect(area, ramp::DECK[1]);
    for (i, &tint) in tints.iter().enumerate() {
        let inks = boss_ramps::inks(Theme::Outpost, 3);
        let wreck = crate::game::Wreck {
            x: 0.0,
            y: 0.0,
            step: 0,
            theme: Theme::Outpost,
            kind: BossKind::Core,
            lap: 3,
            warden: None,
            attack: Attack::Ring,
            champion: tint,
        };
        let fallen = BossLook::fallen(&wreck, inks);
        let mut live = BossLook::plain(BossKind::Core, inks, 0);
        live.tint = tint;
        let cx = i as i32 * cw + cw / 2;
        let (bw, bh) = live.size;
        boss::draw(
            &mut canvas,
            ((cx - bw / 2) * k, (ch / 2 - bh / 2) * k),
            &live,
            area,
        );
        boss::draw_fallen(&mut canvas, &fallen, (cx * k, (ch + ch / 2) * k), 0, area);
        if let Some(tint) = tint {
            let (band, point) = mark_ramps::crown(tint);
            let y = 2 * ch + 2;
            canvas.fill_rect(
                Rect::new(cx - 14, y, 28, 12),
                sandbox_ui::pixel::palette::BLACK,
            );
            canvas.fill_rect(Rect::new(cx - 12, y + 2, 10, 8), band);
            canvas.fill_rect(Rect::new(cx + 2, y + 2, 10, 8), point);
        }
    }
    shots.save("wrecks", &canvas);
}

/// The late kinds in play, in both layouts, and a frame strip of their
/// beat: `skyfire-r16p5-<layout>-late` and `skyfire-r16p5-strip-<nn>`.
#[test]
fn late_field_shots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-r16p5") else {
        return;
    };
    let place = |game: &mut Game| {
        game.field.script.clear();
        game.field.set_zone(6);
        game.field.stage = skyfire_core::PLATE_FROM;
        game.field.spawn(Wave::Column { x: 120.0, count: 4 }, None);
        let spots = [
            (Kind::Waller, (120.0, 60.0)),
            (Kind::Stacker, (60.0, 110.0)),
            (Kind::Stacker, (180.0, 120.0)),
            (Kind::Hunter, (120.0, 150.0)),
        ];
        for (enemy, (kind, at)) in game.field.enemies.iter_mut().zip(spots) {
            enemy.kind = kind;
            enemy.hp = kind.hp();
            (enemy.x, enemy.y) = at;
            enemy.carries = None;
            enemy.elite = None;
            enemy.spite = false;
        }
        game.field.enemies.truncate(spots.len());
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut game = playing();
        game.banners.live = None;
        place(&mut game);
        for _ in 0..30 {
            game.field.ship.invulnerable = u32::MAX / 2;
            game.step(Held {
                fire: true,
                ..NOTHING
            });
            place(&mut game);
        }
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        shots.save(&format!("{name}-late"), &canvas);
    }
    let layout = portrait();
    let mut game = playing();
    game.banners.live = None;
    place(&mut game);
    for frame in 0..8 {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        shots.save(&format!("strip-{frame:02}"), &canvas);
        for _ in 0..4 {
            game.steps += 1;
        }
    }
}
