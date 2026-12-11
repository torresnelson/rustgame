//! Title text in the shared 5 x 7 pixel font (`pixelfont`): a graded
//! logo with an outline and a drop shadow, and outlined text that reads
//! over a busy backdrop. Plain text stays with `widgets` (`label`,
//! `centered`, `title`); these draw the same glyphs, so sizes and places
//! agree with it (`pixelfont::text_size`).

use pixelfont::{GLYPH_HEIGHT, Rect};

use super::paint::fill;
use crate::canvas::{Canvas, Rgb, Said};

/// Whether the pixel font has every character of `text` (it has
/// upper-case letters, digits and common punctuation; no lower case).
pub fn drawable(text: &str) -> bool {
    text.chars().all(|c| pixelfont::glyph_rows(c).is_some())
}

/// A logo's colours: one per row of the font's 7 glyph rows, top to
/// bottom (light at the top, as if lit from above), an outline one pixel
/// round every letter, and a drop shadow down and right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Logo {
    pub rows: [Rgb; GLYPH_HEIGHT as usize],
    pub outline: Rgb,
    pub shadow: Rgb,
}

/// The rects of `text` at `scale`, placed with its top-left at `origin`
/// and grown by `grow` on every side.
fn placed(text: &str, scale: i32, origin: (i32, i32), grow: i32) -> impl Iterator<Item = Rect> {
    pixelfont::pixel_rects(text, scale)
        .into_iter()
        .map(move |r| {
            Rect::new(
                origin.0 + r.x - grow,
                origin.1 + r.y - grow,
                r.w + 2 * grow,
                r.h + 2 * grow,
            )
        })
}

/// Draw `text` as a logo centred on `cx` with its top at `top`, clipped
/// to `area`; the shadow falls `scale / 2 + 1` pixels down and right.
/// Returns the box of the letters (without outline and shadow).
pub fn logo(
    canvas: &mut Canvas,
    text: &str,
    (cx, top): (i32, i32),
    scale: i32,
    look: &Logo,
    area: Rect,
) -> Rect {
    debug_assert!(drawable(text), "{text:?} has a character the font lacks");
    let (w, h) = pixelfont::text_size(text, scale);
    let x0 = cx - w / 2;
    let drop = scale / 2 + 1;
    for r in placed(text, scale, (x0 + drop, top + drop), 1) {
        fill(canvas, r, area, look.shadow);
    }
    for r in placed(text, scale, (x0, top), 1) {
        fill(canvas, r, area, look.outline);
    }
    for r in pixelfont::pixel_rects(text, scale) {
        for k in 0..r.h {
            let row = ((r.y + k) / scale) as usize;
            let color = look.rows[row.min(look.rows.len() - 1)];
            fill(
                canvas,
                Rect::new(x0 + r.x, top + r.y + k, r.w, 1),
                area,
                color,
            );
        }
    }
    Rect::new(x0, top, w, h)
}

/// Text centred on `center` with a one-pixel `outline` all round each
/// letter, clipped to `area`: HUD text and labels over stars, tiles or
/// sprites. Returns the box of the letters. Recorded in the canvas's
/// text record ([`Canvas::record_text`]); a [`logo`] is not.
pub fn outlined(
    canvas: &mut Canvas,
    text: &str,
    (cx, cy): (i32, i32),
    color: Rgb,
    outline: Rgb,
    scale: i32,
    area: Rect,
) -> Rect {
    debug_assert!(drawable(text), "{text:?} has a character the font lacks");
    let (w, h) = pixelfont::text_size(text, scale);
    let origin = (cx - w / 2, cy - h / 2);
    for r in placed(text, scale, origin, 1) {
        fill(canvas, r, area, outline);
    }
    for r in placed(text, scale, origin, 0) {
        fill(canvas, r, area, color);
    }
    let rect = Rect::new(origin.0, origin.1, w, h);
    if canvas.recording_text() {
        canvas.say(Said {
            text: text.to_owned(),
            scale,
            color,
            rect,
            shadow: None,
            outline: Some(outline),
            label: false,
        });
    }
    rect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::{BLACK, COPPER, CREAM, GOLD, MAROON, SAND, WHITE};

    const FIRE_LOGO: Logo = Logo {
        rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
        outline: MAROON,
        shadow: BLACK,
    };

    fn colors(canvas: &Canvas) -> Vec<Rgb> {
        let (w, h) = canvas.size();
        let mut all: Vec<Rgb> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter_map(|(x, y)| canvas.get(x, y))
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    #[test]
    fn the_font_draws_upper_case_digits_and_punctuation_only() {
        assert!(drawable("GAME OVER! SCORE 1234"));
        assert!(drawable("PRESS SPACE: 3-2-1."));
        assert!(drawable("%"));
        assert!(drawable("ESCAPED 70%") && drawable("70% PAID"));
        assert!(!drawable("lower"));
    }

    #[test]
    fn a_logo_is_graded_outlined_and_shadowed() {
        let mut canvas = Canvas::new(80, 40);
        canvas.fill(WHITE);
        let area = Rect::new(0, 0, 80, 40);
        let rect = logo(&mut canvas, "HI", (40, 6), 3, &FIRE_LOGO, area);
        assert_eq!(rect.w, pixelfont::text_size("HI", 3).0);
        // H's left stem: cream at the top, copper at the bottom.
        let x = rect.x + 1;
        assert_eq!(canvas.get(x, rect.y), Some(CREAM));
        assert_eq!(canvas.get(x, rect.y + rect.h - 1), Some(COPPER));
        assert_eq!(canvas.get(rect.x - 1, rect.y), Some(MAROON));
        let used = colors(&canvas);
        for c in [CREAM, GOLD, SAND, COPPER, MAROON, BLACK, WHITE] {
            assert!(used.contains(&c), "{c:?}");
        }
        assert_eq!(used.len(), 7);
    }

    #[test]
    fn outlined_text_is_centred_ringed_and_clipped() {
        let mut canvas = Canvas::new(60, 20);
        let area = Rect::new(0, 0, 60, 20);
        let rect = outlined(&mut canvas, "GO", (30, 10), GOLD, BLACK, 1, area);
        let centred = pixelfont::text_rect("GO", (30, 10), 1, false, true);
        assert_eq!(rect, centred);
        canvas.fill(WHITE);
        outlined(&mut canvas, "GO", (30, 10), GOLD, BLACK, 1, area);
        assert!(colors(&canvas).contains(&GOLD));
        // A ring: the pixel left of the G's first column is outline.
        assert_eq!(canvas.get(rect.x - 1, rect.y + 3), Some(BLACK));
        let mut canvas = Canvas::new(60, 20);
        outlined(
            &mut canvas,
            "GO",
            (30, 10),
            GOLD,
            WHITE,
            1,
            Rect::new(0, 0, 30, 20),
        );
        assert!((30..60).all(|x| (0..20).all(|y| canvas.get(x, y) == Some((0, 0, 0)))));
    }

    #[test]
    fn outlined_text_is_recorded_and_logos_are_not() {
        let mut canvas = Canvas::new(80, 40);
        let area = Rect::new(0, 0, 80, 40);
        canvas.record_text(true);
        logo(&mut canvas, "HI", (40, 2), 2, &FIRE_LOGO, area);
        let rect = outlined(&mut canvas, "GO", (40, 30), WHITE, BLACK, 1, area);
        let said = canvas.said();
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].text, "GO");
        assert_eq!(
            (said[0].scale, said[0].color, said[0].rect),
            (1, WHITE, rect)
        );
        assert_eq!((said[0].shadow, said[0].outline), (None, Some(BLACK)));
    }
}
