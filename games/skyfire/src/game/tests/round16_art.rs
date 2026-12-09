//! Round sixteen's art (`plans/claude/skyfire-round16.md`): wardens, part
//! flash, champion tints, the late kinds and the HUD marks.
//!
//! Phase 1: the fracture sigils keep the trait sigil's budget (12 x 12
//! art px, 6 colours, off the bullets' hues), show their rank by shape,
//! and stand out on the panels and gate cards they sit on, in normal
//! sight and as the three dichromats see it.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::palette::{mark_ramps, scene_ramps};
use crate::sprites::hibit_marks::{PIP, PIP_ROW, SIGIL_FINE, Sigil, fracture_sigil};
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
