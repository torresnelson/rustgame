//! Banners and plates: a band across the field for "STAGE 2", "WARNING"
//! and the like, opening out from the middle, lit along its top edge
//! with a hard black shadow under it, optionally with hazard stripes.
//! Text goes on it once it is open (`widgets::title` for the headline).
//!
//! Timing (Skyfire's, `games/skyfire/src/game/banners.rs`): a banner
//! opens over [`GROW`] steps, is read [`READ_STEPS`] after that (one
//! line; [`READ_STEPS_TWO`] for two) and goes after [`BANNER_STEPS`].
//! [`Shown`] keeps one banner's clock. Never more than one banner at a
//! time: a game with competing messages shows the newest (Skyfire's
//! ranked queue stays Skyfire's).

use pixelfont::Rect;

use super::paint::{clip, fill};
use super::palette::{BLACK, Palette};
use crate::canvas::{Canvas, Rgb};

/// Hazard stripes repeat every this many pixels, half of them dark.
pub const STRIPE_PERIOD: i32 = 12;
pub const STRIPE_WIDTH: i32 = 6;

/// A banner's band opens out to the area's width over this many steps;
/// its words show once it is open.
pub const GROW: u64 = 8;

/// A one-line banner is read this many steps (1 s) after it has opened:
/// about four words a second of silent reading plus a glance away from
/// the action.
pub const READ_STEPS: u64 = 60;

/// A two-line banner is read this many steps (1.5 s) after it opened.
pub const READ_STEPS_TWO: u64 = 90;

/// A banner shows this many steps (2 s) in all.
pub const BANNER_STEPS: u64 = 120;

/// One banner up: its words, the step it came and its lines (1 or 2;
/// lines are split at `'\n'`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    pub born: u64,
    pub lines: u8,
}

impl Shown {
    /// A banner of `text` up from step `born`.
    pub fn new(text: impl Into<String>, born: u64) -> Self {
        let text = text.into();
        let lines = text.lines().count().clamp(1, u8::MAX as usize) as u8;
        Self { text, born, lines }
    }

    /// Steps it has been up.
    pub fn age(&self, step: u64) -> u64 {
        step.saturating_sub(self.born)
    }

    /// Its band at `step` ([`opening`] over [`GROW`]), and whether it is
    /// open (draw the words only then).
    pub fn band(&self, area: Rect, y: i32, height: i32, step: u64) -> (Rect, bool) {
        opening(area, y, height, self.age(step), GROW)
    }

    /// Whether it has been open long enough to read: [`READ_STEPS`]
    /// after [`GROW`] for one line, [`READ_STEPS_TWO`] for more. A newer
    /// banner should wait for this before replacing it.
    pub fn read(&self, step: u64) -> bool {
        let read = if self.lines > 1 {
            READ_STEPS_TWO
        } else {
            READ_STEPS
        };
        self.age(step) >= GROW + read
    }

    /// Whether its time is up ([`BANNER_STEPS`]).
    pub fn over(&self, step: u64) -> bool {
        self.age(step) >= BANNER_STEPS
    }
}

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
    fn the_timings_are_skyfires() {
        assert_eq!((GROW, READ_STEPS, READ_STEPS_TWO), (8, 60, 90));
        assert_eq!(BANNER_STEPS, 120);
        const { assert!(GROW + READ_STEPS_TWO < BANNER_STEPS) };
    }

    #[test]
    fn a_shown_banner_opens_over_grow_and_is_read_after_read_steps() {
        let area = Rect::new(0, 0, 240, 320);
        let banner = Shown::new("STAGE 2", 100);
        assert_eq!(banner.lines, 1);
        for step in 100..100 + GROW - 1 {
            let (band, open) = banner.band(area, 80, 24, step);
            assert!(!open && band.w < area.w, "{step}");
        }
        let (band, open) = banner.band(area, 80, 24, 100 + GROW - 1);
        assert!(open && band == Rect::new(0, 80, 240, 24));
        assert!(!banner.read(100 + GROW + READ_STEPS - 1));
        assert!(banner.read(100 + GROW + READ_STEPS));
        assert!(!banner.over(100 + BANNER_STEPS - 1));
        assert!(banner.over(100 + BANNER_STEPS));
        // Before it came (a clock running behind) it is new, not over.
        assert_eq!(banner.age(50), 0);
        let two = Shown::new("WAVE 3\nCLEAR", 0);
        assert_eq!(two.lines, 2);
        assert!(!two.read(GROW + READ_STEPS) && two.read(GROW + READ_STEPS_TWO));
        assert_eq!(Shown::new("", 0).lines, 1);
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
