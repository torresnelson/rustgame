//! Round seventeen's art (`plans/claude/skyfire-round17.md`, 2.6): the
//! reshaded dart under deuteranopia, the plate lamp, the armour pips
//! and the surge band. Track D fills it in.
//!
//! Phase 1: the NO-HIT lamp and the armour pip keep a mark's budget and
//! fit the boss plate's row one, stay off the bullets' hues, stand out
//! on every tone the plate's row sits on, and the lamp's lit and out
//! states differ by value and by shape, in normal sight and as each
//! dichromat sees it.

use super::hibit_field::{DICHROMATS, seen_lum};
use super::*;
use crate::palette::{KEYLINE, mark_ramps};
use crate::sprites::hibit_r17::{armour_pips, no_hit_lamp};
use sandbox_ui::Rgb;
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
