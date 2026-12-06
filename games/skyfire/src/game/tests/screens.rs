//! Round six's screens: the dead moat round the mode chip, END RUN in
//! the pause box, and the shield's shatter (with `SHIELD GONE` in CADET).

use super::*;

// The chip's moat (S9).

#[test]
fn a_tap_in_the_chip_moat_does_nothing() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let game = chip_up(over);
            let target = game.heat_target_at(&layout);
            let moat = game.heat_moat_at(&layout);
            assert!(inside_rect(layout.field_rect(), moat), "{moat:?}");
            let (mx, my) = center(target);
            let (left, right) = (target.x - 1, target.x + target.w);
            let (top, bottom) = (target.y - 1, target.y + target.h);
            let m = CHIP_MOAT;
            // Just outside the slop, the moat's far edges and its corners.
            for pos in [
                (left, my),
                (right, my),
                (mx, top),
                (mx, bottom),
                (left, top),
                (right, bottom),
                (target.x - m, my),
                (right - 1 + m, my),
                (mx, target.y - m),
                (mx, bottom - 1 + m),
                (target.x - m, target.y - m),
                (right - 1 + m, bottom - 1 + m),
            ] {
                assert!(contains(moat, pos), "{pos:?} in {moat:?}");
                let mut game = chip_up(over);
                game.take_sounds();
                let tapped = tap_chip(&mut game, &layout, pos);
                assert_eq!(tapped, ("< NORMAL >".to_string(), true), "{over} {pos:?}");
                assert!(game.take_sounds().is_empty(), "{over} {pos:?}");
                // Nothing waits for the next step either.
                game.step(NOTHING);
                assert_eq!(game.phase, chip_up(over).phase, "{over} {pos:?}");
            }
        }
    }
}

#[test]
fn a_tap_beyond_the_moat_starts() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let moat = chip_up(over).heat_moat_at(&layout);
            let (mx, my) = center(moat);
            for pos in [
                (moat.x - 1, my),
                (moat.x + moat.w, my),
                (mx, moat.y - 1),
                (mx, moat.y + moat.h),
            ] {
                let mut game = chip_up(over);
                press(&mut game, &layout, FINGER, pos);
                assert_eq!(game.phase, Phase::Playing, "{over} {pos:?}");
                assert_eq!(game.field.heat, 0, "NORMAL, as picked");
            }
        }
    }
}

#[test]
fn the_chip_moat_covers_no_button() {
    for over in [false, true] {
        for layout in [landscape(), portrait()] {
            let moat = chip_up(over).heat_moat_at(&layout);
            let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
            rects.push(layout.full);
            for rect in rects {
                assert!(!overlaps(moat, rect), "{over} {moat:?} {rect:?}");
            }
        }
    }
}
