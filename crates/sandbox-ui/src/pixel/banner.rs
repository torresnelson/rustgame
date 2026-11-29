//! Banners and plates: a band across the field for "STAGE 2", "WARNING"
//! and the like, opening out from the middle, lit along its top edge
//! with a hard black shadow under it, optionally with hazard stripes.
//! Text goes on it once it is open (`widgets::title` for the headline).

use pixelfont::Rect;

use super::paint::{clip, fill};
use super::palette::{BLACK, Palette};
use crate::canvas::{Canvas, Rgb};

/// Hazard stripes repeat every this many pixels, half of them dark.
pub const STRIPE_PERIOD: i32 = 12;
pub const STRIPE_WIDTH: i32 = 6;

/// A banner's band `height` tall from `y`, across `area`, `age` steps
/// after it appeared: it opens out from the middle to the area's full
/// width over `grow` steps. Also says whether it is fully open (draw
/// the text only then).
pub fn opening(area: Rect, y: i32, height: i32, age: u64, grow: u64) -> (Rect, bool) {
    let grow = grow.max(1);
    let open = (age + 1).min(grow) as i32;
    let width = area.w * open / grow as i32;
    let middle = area.x + area.w / 2;
    let band = Rect::new(middle - width / 2, y, width, height);
    (band, open == grow as i32)
}

/// A plate on `rect`, clipped to `area`: `palette[0]` body, a lit
/// `palette[2]` top line with a `palette[1]` line under it (light from
/// above), and two black rows at the bottom. `stripes` lays hazard
/// stripes of that colour over the body, shifted `offset` pixels (move
/// it with the step count to make them crawl).
pub fn plate(
    canvas: &mut Canvas,
    rect: Rect,
    palette: Palette,
    stripes: Option<(Rgb, i32)>,
    area: Rect,
) {
    fill(canvas, rect, area, palette[0]);
    if let Some((color, offset)) = stripes {
        hazard(canvas, rect, color, offset, area);
    }
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w, 1),
        area,
        palette[2],
    );
    fill(
        canvas,
        Rect::new(rect.x, rect.y + 1, rect.w, 1),
        area,
        palette[1],
    );
    let bottom = Rect::new(rect.x, rect.y + rect.h - 2, rect.w, 2);
    fill(canvas, bottom, area, BLACK);
}

/// Stripes leaning one pixel per row across `rect`, clipped to it and to
/// `area`.
pub fn hazard(canvas: &mut Canvas, rect: Rect, color: Rgb, offset: i32, area: Rect) {
    let Some(inside) = clip(rect, area) else {
        return;
    };
    for k in 0..rect.h {
        let y = rect.y + k;
        let mut x = rect.x - (k + offset).rem_euclid(STRIPE_PERIOD);
        while x < rect.x + rect.w {
            let stripe = Rect::new(x.max(rect.x), y, STRIPE_WIDTH, 1);
            fill(canvas, stripe, inside, color);
            x += STRIPE_PERIOD;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::{MAROON, RED, SILVER, SLATE, WHITE};

    #[test]
    fn a_banner_opens_from_the_middle() {
        let area = Rect::new(10, 0, 200, 300);
        let (first, open) = opening(area, 96, 26, 0, 8);
        assert!(!open);
        assert_eq!(first.w, 25);
        assert_eq!(first.x + first.w / 2, 110);
        let (last, open) = opening(area, 96, 26, 7, 8);
        assert!(open);
        assert_eq!(last, Rect::new(10, 96, 200, 26));
        assert_eq!(opening(area, 96, 26, 500, 8).0, last);
    }

    #[test]
    fn a_plate_is_lit_on_top_with_a_shadow_below() {
        let mut canvas = Canvas::new(40, 20);
        let area = Rect::new(0, 0, 40, 20);
        let rect = Rect::new(2, 2, 30, 12);
        plate(&mut canvas, rect, [SLATE, SILVER, WHITE], None, area);
        assert_eq!(canvas.get(5, 2), Some(WHITE));
        assert_eq!(canvas.get(5, 3), Some(SILVER));
        assert_eq!(canvas.get(5, 8), Some(SLATE));
        assert_eq!(canvas.get(5, 12), Some(BLACK));
        assert_eq!(canvas.get(5, 13), Some(BLACK));
        assert_eq!(canvas.get(35, 8), Some(BLACK));
    }

    #[test]
    fn hazard_stripes_cover_half_and_stay_inside() {
        let mut canvas = Canvas::new(60, 20);
        let area = Rect::new(0, 0, 60, 20);
        let rect = Rect::new(6, 4, 48, 10);
        plate(
            &mut canvas,
            rect,
            [MAROON, MAROON, RED],
            Some((WHITE, 3)),
            area,
        );
        let row: Vec<_> = (6..54).map(|x| canvas.get(x, 8).unwrap()).collect();
        let white = row.iter().filter(|&&c| c == WHITE).count();
        assert!((20..=30).contains(&white), "{white}");
        assert!((0..60).all(|x| canvas.get(x, 3) != Some(WHITE)));
        assert!((0..6).all(|x| canvas.get(x, 8) != Some(WHITE)));
        assert!((54..60).all(|x| canvas.get(x, 8) != Some(WHITE)));
    }
}
