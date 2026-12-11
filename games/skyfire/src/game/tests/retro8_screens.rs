//! Tests of the screens in the retro 8-bit look: the logo, banners and
//! plates, panels, the hangar, the map, the text that stands for 1.5x.
//!
//! Owner: F7 (with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1: the family's own rules (every screen in both layouts, text
//! sizes in CSS px) go here; the registry rules every family shares are
//! in `retro8.rs`.

use super::retro8::family_draws;
use super::*;
use crate::game::draw::retro8::{self as look8, Look};
use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::MASTER;
use std::collections::BTreeMap;

#[test]
fn screens_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::screens::ALL);
}

/// The colours of `canvas` that are not master colours, with their
/// pixel count and the box round them.
fn off_master(canvas: &Canvas) -> BTreeMap<Rgb, (usize, Rect)> {
    /// A count and the corners (left, top, right, bottom) round it.
    type Seen = (usize, (i32, i32, i32, i32));
    let (w, h) = canvas.size();
    let mut out: BTreeMap<Rgb, Seen> = BTreeMap::new();
    for y in 0..h {
        for x in 0..w {
            let Some(c) = canvas.get(x, y) else { continue };
            if MASTER.contains(&c) {
                continue;
            }
            let e = out.entry(c).or_insert((0, (x, y, x, y)));
            e.0 += 1;
            e.1 = (e.1.0.min(x), e.1.1.min(y), e.1.2.max(x), e.1.3.max(y));
        }
    }
    out.into_iter()
        .map(|(c, (n, (x0, y0, x1, y1)))| (c, (n, Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1))))
        .collect()
}

/// CSS px per canvas px on a 390 x 844 phone held the layout's way.
fn css(layout: &Layout) -> f32 {
    (390.0 / layout.size.0.min(layout.size.1) as f32)
        .min(844.0 / layout.size.0.max(layout.size.1) as f32)
}

/// The 1.5x text's stand-in (decision 2): scale 2 where it fits, its
/// capitals 21.3 CSS px upright and 16.3 sideways (above the hi-bit
/// 1.5x's 16.0 and 12.2); the beacon's long pay line at scale 1, still
/// at least 8 CSS px (8.1 sideways), and inside the field.
#[test]
fn mid_text_reads_on_a_phone_in_both_layouts() {
    use crate::game::draw::map::BEACON_REWARD;
    use crate::game::draw::plate;
    use crate::game::draw::retro8::screens::{mid_scale, mid_size};
    for word in [plate::CHAMPION_WORD, "14S", "599S"] {
        assert_eq!(mid_scale(word), 2, "{word}");
    }
    assert_eq!(mid_scale(BEACON_REWARD), 1);
    let field = portrait().field_rect().w;
    for layout in [portrait(), landscape()] {
        for word in [plate::CHAMPION_WORD, "599S", BEACON_REWARD] {
            let cap = 7.0 * mid_scale(word) as f32 * css(&layout);
            assert!(cap >= 8.0, "{word}: {cap} CSS px");
            assert!(mid_size(word).0 <= field - 20, "{word}");
        }
        let big = 14.0 * css(&layout);
        let hibit = 10.5 * css(&layout);
        assert!(big > hibit, "{big} {hibit}");
    }
    // The numbers the F7 note records.
    let caps = |layout: &Layout| (7.0 * css(layout), 14.0 * css(layout));
    let (small, big) = caps(&portrait());
    assert!((small - 10.66).abs() < 0.05 && (big - 21.33).abs() < 0.05);
    let (small, big) = caps(&landscape());
    assert!((small - 8.13).abs() < 0.05 && (big - 16.25).abs() < 0.05);
}

/// The boss plate's armour row in the retro look: the time at scale 2
/// on the clock's row, the word on a name's, nothing over anything,
/// all on the plate, in both layouts.
#[test]
fn the_armour_row_fits_the_plate_at_scale_2() {
    use crate::game::draw::plate;
    for layout in [portrait(), landscape()] {
        let area = layout.field_rect();
        let band = Rect::new(area.x, area.y, area.w, plate::PLATE_FOOT + 1);
        for armour in [720, 2_700, 599 * 60] {
            let p = plate::Plate {
                name: "ZONE BOSS",
                hp: (130, 240),
                clock: Some(599 * 60),
                warden: false,
                row: plate::Row::Phase {
                    phase: 2,
                    phases: 3,
                    attack: "STREAM",
                    breaking: false,
                },
                champion: None,
                armour: Some(armour),
                lamp: Some(true),
            };
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let log = look8::forced(Look::Retro8, || {
                draw::log::record(|| plate::draw_plate(&mut canvas, area, &p, 0))
            });
            let time = plate::armour_time(armour);
            let said = |t: &str| log.said.iter().find(|s| s.text == t).map(|s| s.rect);
            let words = said(&time).expect("time");
            let word = said(plate::ARMOUR_WORD).expect("word");
            let clock = said("9:59").expect("clock");
            assert_eq!(words.h, 14, "{time} at scale 2");
            assert_eq!(words.y, clock.y, "on the clock's row");
            let (left, right) = plate::bar_span_on(&canvas, &p, area.w);
            let bar = Rect::new(area.x + left, area.y + 3, right - left, 9);
            // Any armour a boss has (GILT's 45 s is the longest) keeps
            // the zone boss's bar longer than a warden's; three digits
            // still fit, on a shorter bar.
            if armour < 100 * 60 {
                assert!(bar.w > plate::WARDEN_BAR_W, "{bar:?}");
            } else {
                assert!(bar.w >= 48, "{bar:?}");
            }
            let (lamp, _) = log.lamps[0];
            let rects = [
                ("time", words),
                ("word", word),
                ("bar", bar),
                ("lamp", lamp),
            ];
            for (i, (a, ra)) in rects.iter().enumerate() {
                let inside = ra.x >= band.x
                    && ra.y >= band.y
                    && ra.x + ra.w <= band.x + band.w
                    && ra.y + ra.h <= band.y + band.h;
                assert!(inside, "{a} {ra:?}");
                for (b, rb) in &rects[i + 1..] {
                    let over = ra.x < rb.x + rb.w
                        && rb.x < ra.x + ra.w
                        && ra.y < rb.y + rb.h
                        && rb.y < ra.y + ra.h;
                    assert!(!over, "{a} over {b}");
                }
            }
        }
    }
}

/// The logo: two words of two layers each, master colours, keyed; at
/// scale 3 it fits the hangar door's star window and the sideways
/// corner box the font logo had, in both layouts; its sheen sweeps
/// once every `SHEEN_EVERY` steps (well under 3 flashes a second) and
/// not at all when calm.
#[test]
fn the_logo_fits_its_places_and_sweeps_rarely() {
    use crate::game::draw::retro8::screens::draw_logo;
    use crate::sprites::retro8::screens::LOGO_SIZE;
    let font = pixelfont::text_size("SKYFIRE", 3);
    let (w, h) = LOGO_SIZE;
    assert!(
        w + 2 <= font.0 + 8 && h + 2 <= font.1,
        "{LOGO_SIZE:?} {font:?}"
    );
    for door in [
        crate::game::hub::portrait_hangar().door,
        crate::game::hub::landscape_hangar().door,
    ] {
        assert!(w + 2 <= door.w && h + 2 <= door.h, "{door:?}");
    }
    let lit = |steps: u64, calm: bool| {
        let mut canvas = Canvas::new(140, 40);
        let area = Rect::new(0, 0, 140, 40);
        let rect = draw_logo(&mut canvas, (70, 8), 3, steps, calm, area);
        assert!(rect.x >= 0 && rect.x + rect.w <= 140 && rect.y >= 0 && rect.y + rect.h <= 40);
        let off = off_master(&canvas);
        assert!(off.is_empty(), "{off:?}");
        (0..40)
            .flat_map(|y| (0..140).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(sandbox_ui::pixel::palette::WHITE))
            .count()
    };
    assert_eq!(
        lit(draw::SHEEN_EVERY / 2, false),
        0,
        "no sheen between sweeps"
    );
    assert!(lit(draw::SHEEN_STEPS / 2, false) > 0, "the sheen sweeps");
    assert_eq!(lit(draw::SHEEN_STEPS / 2, true), 0, "calm: no sheen");
    // At most one sweep (one flash) in any second.
    const { assert!(draw::SHEEN_EVERY >= 60) };
}

/// The banner plates and the bay signs: master colours, and the titles
/// they carry (GOLD and WHITE on plain and item plates, WHITE on a
/// warning's) at least 4.5:1 on both body bands.
#[test]
fn plates_and_signs_read() {
    use crate::palette::retro8::screens as pal;
    use sandbox_ui::pixel::palette::{GOLD, WHITE, contrast};
    for (plate, inks) in [
        (pal::PLATE_PLAIN, &[GOLD, WHITE][..]),
        (pal::PLATE_ITEM, &[GOLD, WHITE][..]),
        (pal::PLATE_WARNING, &[WHITE][..]),
    ] {
        let mut all = vec![plate.top, plate.bottom, plate.rim, plate.mid];
        all.extend(plate.stripes);
        assert!(all.iter().all(|c| MASTER.contains(c)), "{plate:?}");
        for &ink in inks {
            for body in [plate.top, plate.bottom] {
                let c = contrast(ink, body);
                assert!(c >= 4.5, "{ink:?} on {body:?}: {c}");
            }
        }
    }
    for sign in [
        pal::SIGN_LIT,
        pal::SIGN_FOCUS,
        pal::SIGN_SHUT,
        pal::ITEM_BANNER,
    ] {
        assert!(sign.iter().all(|c| MASTER.contains(c)), "{sign:?}");
    }
    assert!(MASTER.contains(&pal::VALUE_FOOT));
}

/// Every pixel of every retro8 screen is a master colour: the hi-bit
/// fills of the shared screen code (panels, plates, the hangar, the
/// map, banners) are gone.
#[test]
fn every_retro8_screen_is_master() {
    let bad = std::cell::RefCell::new(Vec::new());
    look8::forced(Look::Retro8, || {
        screenshot_set(&|name, canvas| {
            let off = off_master(canvas);
            if !off.is_empty() {
                bad.borrow_mut().push(format!("{name}: {off:?}"));
            }
        });
    });
    let bad = bad.into_inner();
    assert!(bad.is_empty(), "{} screens:\n{}", bad.len(), bad.join("\n"));
}
