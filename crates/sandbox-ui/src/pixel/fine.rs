//! Hi-bit drawing at the canvas's fine resolution: a canvas with a
//! render scale K (see [`Canvas::with_scale`]) has K x K fine pixels per
//! logical pixel, and the art of the hi-bit look (Skyfire's, at K = 2)
//! is placed on that fine grid, at half-logical-pixel positions. At
//! K = 1 a fine pixel is a logical one, so everything here also works on
//! a plain canvas.
//!
//! Positions and sizes of shapes are in fine pixels; the clip `area` is
//! in logical pixels, like every other area in the toolkit (a game's
//! field, a panel), and is scaled here. [`Canvas::to_fine`] turns a
//! logical (world) position into fine pixels.
//!
//! [`RampSprite`] is the art: rows of ramp digits, one fine pixel each,
//! kept in `const` arrays under `#[rustfmt::skip]` as with [`Sprite`]:
//!
//! - `.` clear;
//! - `0` to `7`: steps of the sprite's first ramp ([`Inks`]);
//! - `a` to `h`: steps of its second ramp;
//! - `p` to `w`: steps of its third ramp;
//! - `W`: 15-bit white ([`WHITE`]).
//!
//! At most [`MAX_COLORS`] symbols (colours) per sprite plus clear; the
//! keyline is drawn by the blitter ([`Art::draw_keyed`]), not in the art.
//! Each pixel is a ramp step placed by hand: no shading at run time.
//!
//! ```
//! use sandbox_ui::pixel::fine::{Art, RampSprite};
//! use sandbox_ui::pixel::{Look, ramp};
//! use sandbox_ui::{Canvas, Rect};
//! #[rustfmt::skip]
//! const GEM: [&str; 4] = [
//!     ".76.",
//!     "7543",
//!     ".42.",
//!     "..1W",
//! ];
//! let gem = RampSprite::new(&GEM);
//! assert_eq!(gem.check(), Ok(()));
//! let inks = [ramp::GOLD, ramp::GLASS, ramp::STEEL];
//! // A 4 x 4 logical canvas has 8 x 8 fine pixels at K = 2.
//! let mut canvas = Canvas::with_scale(4, 4, 2);
//! gem.draw(&mut canvas, (3, 1), &inks, Look::PLAIN, Rect::new(0, 0, 4, 4));
//! assert_eq!(canvas.get_fine(4, 1), Some(ramp::GOLD[7]));
//! assert_eq!(canvas.get_fine(6, 4), Some(ramp::WHITE));
//! ```
//!
//! [`Sprite`]: super::Sprite

use pixelfont::Rect;

use super::paint::{clip, overlaps};
use super::ramp::{Inks, WHITE};
use super::sprite::Look;
use crate::canvas::{Blend, Canvas, Rgb};

/// The symbols a ramp sprite may use.
pub const SYMBOLS: &[u8] = b".01234567abcdefghpqrstuvwW";

/// Colours a ramp sprite may use, clear and the keyline not counted
/// (the 16-colour palettes of the era: 15 plus clear).
pub const MAX_COLORS: usize = 15;

/// The colour of a ramp sprite's symbol, `None` for clear (or a symbol
/// that is not one).
pub fn ink(symbol: u8, inks: &Inks) -> Option<Rgb> {
    match symbol {
        b'0'..=b'7' => Some(inks[0][(symbol - b'0') as usize]),
        b'a'..=b'h' => Some(inks[1][(symbol - b'a') as usize]),
        b'p'..=b'w' => Some(inks[2][(symbol - b'p') as usize]),
        b'W' => Some(WHITE),
        _ => None,
    }
}

/// A logical clip area in fine pixels.
pub fn fine_area(canvas: &Canvas, area: Rect) -> Rect {
    let k = canvas.scale();
    Rect::new(area.x * k, area.y * k, area.w * k, area.h * k)
}

/// Fill the part of `rect` (fine pixels) inside `area` (logical).
pub fn fill(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb) {
    if let Some(rect) = clip(rect, fine_area(canvas, area)) {
        canvas.fill_fine(rect, color);
    }
}

/// Blend `color` over the part of `rect` (fine pixels) inside `area`
/// (logical).
pub fn blend(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb, how: Blend) {
    if let Some(rect) = clip(rect, fine_area(canvas, area)) {
        canvas.blend_fine(rect, color, how);
    }
}

/// Hi-bit art: a grid of ramp symbols (see the module docs), drawn one
/// fine pixel per symbol (times `Look::scale`), in horizontal runs.
/// [`RampSprite`] (const art) and [`Frame`] (generated, e.g. rotated)
/// both are art.
pub trait Art {
    /// Width and height in symbols.
    fn size(&self) -> (i32, i32);

    /// Row `r`'s symbols (`r` below the height).
    fn row(&self, r: usize) -> &[u8];

    /// Whether the art is well formed: only [`SYMBOLS`], every row as
    /// wide as the first, at least one colour and at most
    /// [`MAX_COLORS`].
    fn check(&self) -> Result<(), String> {
        let (width, height) = self.size();
        for r in 0..height.max(0) as usize {
            let row = self.row(r);
            if let Some(&bad) = row.iter().find(|b| !SYMBOLS.contains(b)) {
                return Err(format!("row {r} has {:?}, not a ramp symbol", bad as char));
            }
            if row.len() as i32 != width {
                return Err(format!("row {r} is not {width} wide"));
            }
        }
        match self.symbols().len() {
            0 => Err("no colour at all".to_owned()),
            n if n > MAX_COLORS => Err(format!("{n} colours, more than {MAX_COLORS}")),
            _ => Ok(()),
        }
    }

    /// The symbols used, sorted, clear left out: one per colour.
    fn symbols(&self) -> Vec<u8> {
        let (_, height) = self.size();
        let mut used: Vec<u8> = (0..height.max(0) as usize)
            .flat_map(|r| self.row(r).iter().copied())
            .filter(|&b| b != b'.')
            .collect();
        used.sort_unstable();
        used.dedup();
        used
    }

    /// Every horizontal run of one symbol that is not clear, as the
    /// fine rect it covers when the art's top-left is at `at`, drawn
    /// with `look`; rows wholly outside `clip_to` (fine) are skipped.
    fn runs(&self, (x, y): (i32, i32), look: Look, clip_to: Rect, mut each: impl FnMut(u8, Rect)) {
        let (width, height) = self.size();
        let s = look.scale.max(1);
        if !overlaps(Rect::new(x, y, width * s, height * s), clip_to) {
            return;
        }
        for r in 0..height {
            let drawn = if look.flip_y { height - 1 - r } else { r };
            let py = y + drawn * s;
            if py + s <= clip_to.y || py >= clip_to.y + clip_to.h {
                continue;
            }
            let bytes = self.row(r as usize);
            let mut c = 0;
            while c < bytes.len() {
                let symbol = bytes[c];
                let start = c;
                while c < bytes.len() && bytes[c] == symbol {
                    c += 1;
                }
                if symbol == b'.' {
                    continue;
                }
                let run = (c - start) as i32;
                let left = if look.flip_x {
                    width - c as i32
                } else {
                    start as i32
                };
                each(symbol, Rect::new(x + left * s, py, run * s, s));
            }
        }
    }

    /// Draw with the top-left of the drawn box at `at` (fine pixels),
    /// clipped to `area` (logical).
    fn draw(&self, canvas: &mut Canvas, at: (i32, i32), inks: &Inks, look: Look, area: Rect) {
        let fine = fine_area(canvas, area);
        self.runs(at, look, fine, |symbol, rect| {
            if let (Some(color), Some(rect)) = (ink(symbol, inks), clip(rect, fine)) {
                canvas.fill_fine(rect, color);
            }
        });
    }

    /// Draw blended over what is there (an additive glow, a translucent
    /// shield): each pixel's colour mixed or added at `how`'s level.
    fn draw_blend(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        inks: &Inks,
        look: Look,
        how: Blend,
        area: Rect,
    ) {
        let fine = fine_area(canvas, area);
        self.runs(at, look, fine, |symbol, rect| {
            if let (Some(color), Some(rect)) = (ink(symbol, inks), clip(rect, fine)) {
                canvas.blend_fine(rect, color, how);
            }
        });
    }

    /// The silhouette in `color`, moved one art pixel up, down, left and
    /// right: drawn before the art, a keyline round it.
    fn keyline(&self, canvas: &mut Canvas, (x, y): (i32, i32), color: Rgb, look: Look, area: Rect) {
        let s = look.scale.max(1);
        let fine = fine_area(canvas, area);
        for (dx, dy) in [(0, -s), (-s, 0), (s, 0), (0, s)] {
            self.runs((x + dx, y + dy), look, fine, |_, rect| {
                if let Some(rect) = clip(rect, fine) {
                    canvas.fill_fine(rect, color);
                }
            });
        }
    }

    /// A keyline of `key` round the opaque pixels, then the art: what
    /// keeps a threat or a bullet off a busy background whatever its
    /// colours.
    fn draw_keyed(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        inks: &Inks,
        look: Look,
        key: Rgb,
        area: Rect,
    ) {
        self.keyline(canvas, at, key, look, area);
        self.draw(canvas, at, inks, look, area);
    }

    /// The top-left that centres the drawn art on `(cx, cy)` (fine).
    fn centred_at(&self, (cx, cy): (i32, i32), look: Look) -> (i32, i32) {
        let (w, h) = self.size();
        let s = look.scale.max(1);
        (cx - w * s / 2, cy - h * s / 2)
    }
}

/// Ramp art kept as `const` rows of symbols (see the module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampSprite<'a> {
    pub rows: &'a [&'a str],
}

impl<'a> RampSprite<'a> {
    pub const fn new(rows: &'a [&'a str]) -> Self {
        Self { rows }
    }
}

impl Art for RampSprite<'_> {
    fn size(&self) -> (i32, i32) {
        let width = self.rows.first().map_or(0, |r| r.len() as i32);
        (width, self.rows.len() as i32)
    }

    fn row(&self, r: usize) -> &[u8] {
        self.rows[r].as_bytes()
    }
}

/// Ramp art made at start-up (a rotation, a scaled copy): a grid of
/// symbols owned in one buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    width: i32,
    height: i32,
    cells: Vec<u8>,
}

impl Frame {
    /// A clear frame, `width` x `height` symbols.
    pub fn clear(width: i32, height: i32) -> Self {
        let (width, height) = (width.max(0), height.max(0));
        Self {
            width,
            height,
            cells: vec![b'.'; (width * height) as usize],
        }
    }

    /// A copy of any art.
    pub fn of(art: &impl Art) -> Self {
        let (width, height) = art.size();
        let mut frame = Self::clear(width, height);
        for r in 0..height as usize {
            let row = art.row(r);
            let n = row.len().min(width as usize);
            frame.cells[r * width as usize..][..n].copy_from_slice(&row[..n]);
        }
        frame
    }

    /// The symbol at `(x, y)`, clear outside.
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            self.cells[(y * self.width + x) as usize]
        } else {
            b'.'
        }
    }

    /// Set the symbol at `(x, y)`; outside does nothing.
    pub fn set(&mut self, x: i32, y: i32, symbol: u8) {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            self.cells[(y * self.width + x) as usize] = symbol;
        }
    }
}

impl Art for Frame {
    fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    fn row(&self, r: usize) -> &[u8] {
        let w = self.width as usize;
        &self.cells[r * w..(r + 1) * w]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Level;
    use crate::pixel::ramp::{GLASS, GOLD, STEEL};

    const INKS: Inks = [STEEL, GOLD, GLASS];
    const BLACK: Rgb = (0, 0, 0);
    const KEY: Rgb = (16, 0, 24);

    #[rustfmt::skip]
    const ARROW: [&str; 4] = [
        "..7..",
        ".a6p.",
        "W.5.1",
        "..h..",
    ];

    fn lit(canvas: &Canvas) -> Vec<(i32, i32, Rgb)> {
        let (w, h) = canvas.fine_size();
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let c = canvas.get_fine(x, y)?;
                (c != BLACK).then_some((x, y, c))
            })
            .collect()
    }

    #[test]
    fn symbols_pick_ramp_steps_and_white() {
        assert_eq!(ink(b'0', &INKS), Some(STEEL[0]));
        assert_eq!(ink(b'7', &INKS), Some(STEEL[7]));
        assert_eq!(ink(b'a', &INKS), Some(GOLD[0]));
        assert_eq!(ink(b'h', &INKS), Some(GOLD[7]));
        assert_eq!(ink(b'p', &INKS), Some(GLASS[0]));
        assert_eq!(ink(b'w', &INKS), Some(GLASS[7]));
        assert_eq!(ink(b'W', &INKS), Some(WHITE));
        assert_eq!(ink(b'.', &INKS), None);
        assert_eq!(ink(b'8', &INKS), None);
    }

    #[test]
    fn check_takes_good_art_and_names_the_fault() {
        let arrow = RampSprite::new(&ARROW);
        assert_eq!(arrow.check(), Ok(()));
        assert_eq!(arrow.symbols(), b"1567Wahp".to_vec());
        assert!(
            RampSprite::new(&["..", ".x"])
                .check()
                .unwrap_err()
                .contains("'x'")
        );
        assert!(
            RampSprite::new(&["..", "."])
                .check()
                .unwrap_err()
                .contains("wide")
        );
        assert!(
            RampSprite::new(&["..", ".."])
                .check()
                .unwrap_err()
                .contains("no colour")
        );
        // Sixteen colours is one too many.
        let many = ["01234567abcdefgh"];
        assert!(RampSprite::new(&many).check().unwrap_err().contains("16"));
        assert_eq!(RampSprite::new(&["01234567abcdefg"]).check(), Ok(()));
    }

    #[test]
    fn art_draws_one_fine_pixel_per_symbol_at_half_logical_positions() {
        // A 4 x 3 logical canvas at K = 2: the arrow lands on odd fine
        // pixels, between logical ones.
        let mut canvas = Canvas::with_scale(5, 4, 2);
        let area = Rect::new(0, 0, 5, 4);
        RampSprite::new(&ARROW).draw(&mut canvas, (1, 3), &INKS, Look::PLAIN, area);
        let got = lit(&canvas);
        let want = vec![
            (3, 3, STEEL[7]),
            (2, 4, GOLD[0]),
            (3, 4, STEEL[6]),
            (4, 4, GLASS[0]),
            (1, 5, WHITE),
            (3, 5, STEEL[5]),
            (5, 5, STEEL[1]),
            (3, 6, GOLD[7]),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn flips_and_scale_mirror_the_runs() {
        let mut flipped = Canvas::with_scale(8, 8, 2);
        let mut plain = Canvas::with_scale(8, 8, 2);
        let area = Rect::new(0, 0, 8, 8);
        let arrow = RampSprite::new(&ARROW);
        let look = Look {
            flip_x: true,
            flip_y: true,
            scale: 2,
        };
        arrow.draw(&mut flipped, (2, 2), &INKS, look, area);
        arrow.draw(&mut plain, (2, 2), &INKS, Look::scaled(2), area);
        // Every fine pixel of the plain one lands mirrored in the other.
        let (w, h) = (10, 8);
        for y in 0..h {
            for x in 0..w {
                assert_eq!(
                    plain.get_fine(2 + x, 2 + y),
                    flipped.get_fine(2 + w - 1 - x, 2 + h - 1 - y),
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn drawing_is_clipped_to_the_logical_area() {
        let mut canvas = Canvas::with_scale(6, 6, 2);
        // Logical (1, 1, 2, 2) is fine (2, 2, 4, 4).
        let area = Rect::new(1, 1, 2, 2);
        let block = ["7777777777"; 10];
        RampSprite::new(&block).draw(&mut canvas, (0, 0), &INKS, Look::PLAIN, area);
        let got = lit(&canvas);
        assert_eq!(got.len(), 16);
        assert!(
            got.iter()
                .all(|&(x, y, _)| (2..6).contains(&x) && (2..6).contains(&y))
        );
    }

    #[test]
    fn a_keyline_rings_the_art_one_art_pixel_wide() {
        let mut canvas = Canvas::with_scale(4, 4, 2);
        let area = Rect::new(0, 0, 4, 4);
        RampSprite::new(&["W"]).draw_keyed(&mut canvas, (3, 3), &INKS, Look::PLAIN, KEY, area);
        let got = lit(&canvas);
        assert_eq!(
            got,
            vec![
                (3, 2, KEY),
                (2, 3, KEY),
                (3, 3, WHITE),
                (4, 3, KEY),
                (3, 4, KEY)
            ]
        );
        // Scaled art takes a keyline as wide as one of its pixels.
        let mut big = Canvas::with_scale(4, 4, 2);
        RampSprite::new(&["W"]).draw_keyed(&mut big, (2, 2), &INKS, Look::scaled(2), KEY, area);
        assert_eq!(big.get_fine(2, 0), Some(KEY));
        assert_eq!(big.get_fine(3, 1), Some(KEY));
        assert_eq!(big.get_fine(0, 0), Some(BLACK), "no corners");
    }

    #[test]
    fn blended_art_adds_light_and_is_counted() {
        let mut canvas = Canvas::with_scale(2, 2, 2);
        canvas.fill((64, 0, 0));
        let area = Rect::new(0, 0, 2, 2);
        let how = Blend::Add(Level::Half);
        RampSprite::new(&["WW"]).draw_blend(&mut canvas, (0, 0), &INKS, Look::PLAIN, how, area);
        // 64 + 255 / 2 = 191 (q5: 189); 0 + 127 = 127 (q5: 123).
        assert_eq!(canvas.get_fine(0, 0), Some((189, 123, 123)));
        assert_eq!(canvas.get_fine(2, 0), Some((64, 0, 0)));
        assert_eq!(canvas.blended(), 2);
    }

    #[test]
    fn frames_copy_art_and_draw_the_same() {
        let arrow = RampSprite::new(&ARROW);
        let frame = Frame::of(&arrow);
        assert_eq!(frame.size(), (5, 4));
        assert_eq!(frame.get(2, 0), b'7');
        assert_eq!(frame.get(-1, 0), b'.');
        let area = Rect::new(0, 0, 5, 5);
        let mut a = Canvas::with_scale(5, 5, 2);
        let mut b = Canvas::with_scale(5, 5, 2);
        arrow.draw_keyed(&mut a, (2, 2), &INKS, Look::PLAIN, KEY, area);
        frame.draw_keyed(&mut b, (2, 2), &INKS, Look::PLAIN, KEY, area);
        assert_eq!(a, b);
        assert_eq!(arrow.centred_at((10, 10), Look::scaled(2)), (5, 6));
    }

    #[test]
    fn fine_fills_and_blends_clip_to_the_logical_area() {
        let mut canvas = Canvas::with_scale(4, 4, 2);
        let area = Rect::new(1, 0, 2, 4);
        fill(&mut canvas, Rect::new(0, 0, 8, 1), area, WHITE);
        let row: Vec<bool> = (0..8)
            .map(|x| canvas.get_fine(x, 0) == Some(WHITE))
            .collect();
        assert_eq!(row, [false, false, true, true, true, true, false, false]);
        blend(
            &mut canvas,
            Rect::new(0, 1, 8, 1),
            area,
            WHITE,
            Blend::Mix(Level::Full),
        );
        assert_eq!(canvas.blended(), 4);
    }
}
