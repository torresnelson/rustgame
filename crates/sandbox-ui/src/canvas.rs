//! A CPU pixel buffer the games draw on, like the pygame surfaces they came
//! from: plain rectangle fills, so drawing is exact and testable without a GPU.
//! The display module uploads it to the screen once per frame.
//!
//! A canvas has a logical size, the pixels every layout, hit box, touch
//! target and text size is measured in, and a render scale K (1 unless a
//! game asks for more, see [`Canvas::with_scale`]): its buffer holds
//! K x K fine pixels per logical pixel. Everything drawn through the
//! logical API ([`Canvas::fill_rect`], [`Canvas::text`], the widgets and
//! the 8-bit toolkit) covers whole K x K blocks, so a game looks the same
//! at any K; the hi-bit toolkit ([`crate::pixel::fine`]) draws single
//! fine pixels between them. At K = 1 the buffer is exactly what it was
//! before render scales existed.
//!
//! A canvas can also keep a list of the text drawn on it
//! ([`Canvas::record_text`], [`Canvas::said`]): what a test checks for
//! size, place and contrast. It is off by default and costs nothing then.
//! The same switch keeps a list of the art drawn ([`Canvas::drawn`]):
//! each sprite, layered actor and blast with the size of its art
//! pixels, what `pixel::measure::check_one_grid` checks for mixed pixel
//! sizes.

use pixelfont::Rect;

pub type Rgb = (u8, u8, u8);

pub const BLACK: Rgb = (0, 0, 0);

/// The largest render scale: 3 already falls off a cache cliff on a
/// phone (`plans/claude/research/skyfire-hires-tech.md`).
pub const MAX_SCALE: i32 = 4;

/// One of the four fixed blend levels of the era's hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// 25 %.
    Quarter,
    /// 50 %.
    Half,
    /// 75 %.
    ThreeQuarters,
    /// 100 %.
    Full,
}

impl Level {
    /// The level in quarters, 1 to 4.
    pub const fn quarters(self) -> u16 {
        match self {
            Level::Quarter => 1,
            Level::Half => 2,
            Level::ThreeQuarters => 3,
            Level::Full => 4,
        }
    }
}

/// How a blended colour meets the pixel under it. Integer maths only,
/// and every result is quantised to 15-bit colour, so native and wasm
/// builds draw the same bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    /// Additive light (glows, shots, flames): the pixel plus the colour
    /// at the level, saturating at white.
    Add(Level),
    /// Translucency (shadows, smoke, shields, nebulae): the pixel moved
    /// toward the colour by the level.
    Mix(Level),
}

impl Blend {
    /// One channel: `under` with `over` blended on.
    pub const fn channel(self, under: u8, over: u8) -> u8 {
        let (under, over) = (under as u16, over as u16);
        let value = match self {
            Blend::Add(level) => {
                let sum = under + over * level.quarters() / 4;
                if sum > 255 { 255 } else { sum }
            }
            Blend::Mix(level) => {
                let q = level.quarters();
                (under * (4 - q) + over * q + 2) / 4
            }
        };
        crate::pixel::ramp::q5(value as u8)
    }
}

/// A line of text as drawn, recorded while [`Canvas::record_text`] is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    /// The font scale (1 is the 5 x 7 font at one px a font px).
    pub scale: i32,
    pub color: Rgb,
    /// The letters' box, without shadow or outline.
    pub rect: Rect,
    /// A drop shadow's colour, one font px down and right.
    pub shadow: Option<Rgb>,
    /// An outline's colour, one px all round each letter.
    pub outline: Option<Rgb>,
    /// A HUD label: the name of a value (a stat box's name cut into its
    /// top edge, `widgets::hud_label`), which decides nothing, so
    /// `widgets::check_decision_text` passes it at scale 1.
    pub label: bool,
}

/// A piece of art as drawn, recorded while [`Canvas::record_text`] is
/// on: a sprite (`pixel::Sprite`), a layered actor (`pixel::Layers`,
/// one record for the actor) or a blast (`pixel::Blast`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    /// Logical px per art pixel: the draw's `Look::scale`, times 2 for
    /// art whose rows are drawn in 2 x 2 blocks (the old `BLAST`). On
    /// screen one art pixel is this times the render scale fine px.
    pub scale: i32,
    /// The drawn box (before clipping), logical px.
    pub rect: Rect,
}

/// An opaque RGBA8 image, `width` x `height` logical pixels at render
/// scale `scale`, origin at the top-left.
#[derive(Clone, Debug)]
pub struct Canvas {
    width: i32,
    height: i32,
    scale: i32,
    pixels: Vec<u8>,
    /// Fine pixels blended since the count was last reset.
    blended: usize,
    /// The text drawn since recording was turned on, or `None` when off.
    said: Option<Vec<Said>>,
    /// The art drawn since recording was turned on, or `None` when off.
    drawn: Option<Vec<Drawn>>,
}

/// Canvases are equal when they show the same picture (the blend count
/// and the text record are bookkeeping).
impl PartialEq for Canvas {
    fn eq(&self, other: &Self) -> bool {
        (self.width, self.height, self.scale) == (other.width, other.height, other.scale)
            && self.pixels == other.pixels
    }
}

impl Eq for Canvas {}

impl Canvas {
    /// A black canvas at render scale 1.
    pub fn new(width: i32, height: i32) -> Self {
        Self::with_scale(width, height, 1)
    }

    /// A black canvas of `width` x `height` logical pixels with `scale`
    /// x `scale` fine pixels each (1 to [`MAX_SCALE`]).
    pub fn with_scale(width: i32, height: i32, scale: i32) -> Self {
        let mut canvas = Self {
            width,
            height,
            scale: scale.clamp(1, MAX_SCALE),
            pixels: Vec::new(),
            blended: 0,
            said: None,
            drawn: None,
        };
        canvas.resize(width, height);
        canvas
    }

    /// Logical width.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Logical height.
    pub fn height(&self) -> i32 {
        self.height
    }

    /// Logical size: what layouts, pointers and text are measured in.
    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// The render scale: fine pixels per logical pixel, each way.
    pub fn scale(&self) -> i32 {
        self.scale
    }

    /// Change the render scale (1 to [`MAX_SCALE`]); a new scale makes
    /// the content black, the same one changes nothing.
    pub fn set_scale(&mut self, scale: i32) {
        let scale = scale.clamp(1, MAX_SCALE);
        if scale != self.scale {
            self.scale = scale;
            self.resize(self.width, self.height);
        }
    }

    /// The buffer's size in fine pixels: the logical size times the
    /// scale (what the screen shows).
    pub fn fine_size(&self) -> (i32, i32) {
        (self.width * self.scale, self.height * self.scale)
    }

    /// A logical position (a world point on a field drawn one world unit
    /// a logical pixel) to the nearest fine pixel: half-logical-pixel
    /// steps at K = 2.
    pub fn to_fine(&self, (x, y): (f32, f32)) -> (i32, i32) {
        let k = self.scale as f32;
        ((x * k).round() as i32, (y * k).round() as i32)
    }

    /// RGBA bytes of the fine pixels, row by row (what the screen
    /// receives).
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Change the logical size, keeping the scale; the content becomes
    /// black.
    pub fn resize(&mut self, width: i32, height: i32) {
        self.width = width.max(1);
        self.height = height.max(1);
        let (w, h) = self.fine_size();
        self.pixels = [0, 0, 0, 255].repeat((w * h) as usize);
    }

    /// The colour of logical pixel `(x, y)`: its top-left fine pixel.
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return None;
        }
        self.get_fine(x * self.scale, y * self.scale)
    }

    /// The colour of fine pixel `(x, y)`.
    pub fn get_fine(&self, x: i32, y: i32) -> Option<Rgb> {
        let (w, h) = self.fine_size();
        if !(0..w).contains(&x) || !(0..h).contains(&y) {
            return None;
        }
        let i = ((y * w + x) * 4) as usize;
        Some((self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]))
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgb) {
        self.fill_rect(Rect::new(x, y, 1, 1), color);
    }

    pub fn fill(&mut self, color: Rgb) {
        self.fill_rect(Rect::new(0, 0, self.width, self.height), color);
    }

    /// Fill `rect` (logical pixels), clipped to the canvas.
    pub fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        let k = self.scale;
        self.fill_fine(
            Rect::new(rect.x * k, rect.y * k, rect.w * k, rect.h * k),
            color,
        );
    }

    /// The part of `rect` (fine pixels) on the canvas, as fine bounds.
    fn fine_bounds(&self, rect: Rect) -> Option<(i32, i32, i32, i32)> {
        let (w, h) = self.fine_size();
        let (x0, y0) = (rect.x.max(0), rect.y.max(0));
        let (x1, y1) = ((rect.x + rect.w).min(w), (rect.y + rect.h).min(h));
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    /// Fill `rect` in fine pixels, clipped to the canvas.
    pub fn fill_fine(&mut self, rect: Rect, color: Rgb) {
        let Some((x0, y0, x1, y1)) = self.fine_bounds(rect) else {
            return;
        };
        let stride = self.width * self.scale;
        let pixel = [color.0, color.1, color.2, 255];
        for y in y0..y1 {
            let start = ((y * stride + x0) * 4) as usize;
            let end = ((y * stride + x1) * 4) as usize;
            let (row, _) = self.pixels[start..end].as_chunks_mut::<4>();
            row.fill(pixel);
        }
    }

    /// Blend `color` over `rect` in fine pixels, clipped to the canvas,
    /// and count the pixels (for effect budgets).
    pub fn blend_fine(&mut self, rect: Rect, color: Rgb, how: Blend) {
        let Some((x0, y0, x1, y1)) = self.fine_bounds(rect) else {
            return;
        };
        let stride = self.width * self.scale;
        for y in y0..y1 {
            let start = ((y * stride + x0) * 4) as usize;
            let end = ((y * stride + x1) * 4) as usize;
            let (row, _) = self.pixels[start..end].as_chunks_mut::<4>();
            for pixel in row {
                pixel[0] = how.channel(pixel[0], color.0);
                pixel[1] = how.channel(pixel[1], color.1);
                pixel[2] = how.channel(pixel[2], color.2);
            }
        }
        self.blended += ((x1 - x0) * (y1 - y0)) as usize;
    }

    /// Fine pixels blended since [`Canvas::reset_blended`] (or since
    /// the canvas was made): what an effect budget counts.
    pub fn blended(&self) -> usize {
        self.blended
    }

    /// Start counting blended pixels again (each frame).
    pub fn reset_blended(&mut self) {
        self.blended = 0;
    }

    /// A `width`-pixel border drawn inside `rect` (like `pygame.draw.rect(..., width)`).
    pub fn outline(&mut self, rect: Rect, color: Rgb, width: i32) {
        let w = width.min(rect.w).min(rect.h).max(1);
        self.fill_rect(Rect::new(rect.x, rect.y, rect.w, w), color);
        self.fill_rect(Rect::new(rect.x, rect.y + rect.h - w, rect.w, w), color);
        self.fill_rect(Rect::new(rect.x, rect.y, w, rect.h), color);
        self.fill_rect(Rect::new(rect.x + rect.w - w, rect.y, w, rect.h), color);
    }

    /// Turn the draw record on (empty) or off. While on, every line drawn
    /// through [`Canvas::text`] (so every widget) or `pixel::outlined` is
    /// kept, in drawing order ([`Canvas::said`]), and so is every piece
    /// of art with its pixel size ([`Canvas::drawn`]).
    pub fn record_text(&mut self, on: bool) {
        self.said = on.then(Vec::new);
        self.drawn = on.then(Vec::new);
    }

    /// Whether the text record is on.
    pub fn recording_text(&self) -> bool {
        self.said.is_some()
    }

    /// The text drawn since [`Canvas::record_text`] turned the record on
    /// (empty when it is off).
    pub fn said(&self) -> &[Said] {
        self.said.as_deref().unwrap_or_default()
    }

    /// Record a line drawn some other way; nothing when the record is off.
    pub fn say(&mut self, said: Said) {
        if let Some(record) = &mut self.said {
            record.push(said);
        }
    }

    /// The art drawn since [`Canvas::record_text`] turned the record on,
    /// in drawing order (empty when it is off).
    pub fn drawn(&self) -> &[Drawn] {
        self.drawn.as_deref().unwrap_or_default()
    }

    /// Record a piece of art; nothing when the record is off.
    pub fn draw_record(&mut self, drawn: Drawn) {
        if let Some(record) = &mut self.drawn {
            record.push(drawn);
        }
    }

    /// Mark the line recorded last as a HUD label ([`Said::label`]);
    /// nothing when the record is off or empty.
    pub fn mark_label(&mut self) {
        if let Some(last) = self.said.as_mut().and_then(|r| r.last_mut()) {
            last.label = true;
        }
    }

    /// Draw `text` in the pixel font at `pos` (top-left, or centre when `center`).
    ///
    /// Same result as the Python `pixelfont.draw`: `shadow` adds a drop shadow
    /// offset by one font pixel; returns the box the text covers.
    pub fn text(
        &mut self,
        text: &str,
        pos: (i32, i32),
        color: Rgb,
        scale: i32,
        shadow: Option<Rgb>,
        center: bool,
    ) -> Rect {
        let area = pixelfont::text_rect(text, pos, scale, shadow.is_some(), center);
        let rects = pixelfont::pixel_rects(text, scale);
        if let Some(shadow) = shadow {
            for r in &rects {
                self.fill_rect(
                    Rect::new(area.x + r.x + scale, area.y + r.y + scale, r.w, r.h),
                    shadow,
                );
            }
        }
        for r in &rects {
            self.fill_rect(Rect::new(area.x + r.x, area.y + r.y, r.w, r.h), color);
        }
        if self.recording_text() {
            let (w, h) = pixelfont::text_size(text, scale);
            self.say(Said {
                text: text.to_owned(),
                scale,
                color,
                rect: Rect::new(area.x, area.y, w, h),
                shadow,
                outline: None,
                label: false,
            });
        }
        area
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::ramp::q5;

    /// [`blends_are_deterministic`]'s pinned checksum.
    const CHECKSUM: u32 = 1_496_307_188;

    const WHITE: Rgb = (255, 255, 255);

    #[test]
    fn new_canvas_is_black_and_opaque() {
        let canvas = Canvas::new(3, 2);
        assert_eq!(canvas.pixels().len(), 3 * 2 * 4);
        assert!(canvas.pixels().chunks(4).all(|p| p == [0, 0, 0, 255]));
        assert_eq!(canvas.get(2, 1), Some(BLACK));
        assert_eq!(canvas.get(3, 0), None);
    }

    #[test]
    fn fill_rect_is_clipped_to_the_canvas() {
        let mut canvas = Canvas::new(4, 4);
        canvas.fill_rect(Rect::new(-2, 2, 4, 10), WHITE);
        let lit: Vec<(i32, i32)> = (0..4)
            .flat_map(|y| (0..4).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(WHITE))
            .collect();
        assert_eq!(lit, [(0, 2), (1, 2), (0, 3), (1, 3)]);
        canvas.fill_rect(Rect::new(10, 10, 3, 3), WHITE); // fully outside: no panic
    }

    #[test]
    fn outline_draws_a_border_inside_the_rect() {
        let mut canvas = Canvas::new(5, 5);
        canvas.outline(Rect::new(0, 0, 5, 5), WHITE, 1);
        assert_eq!(canvas.get(0, 0), Some(WHITE));
        assert_eq!(canvas.get(4, 4), Some(WHITE));
        assert_eq!(canvas.get(4, 2), Some(WHITE));
        assert_eq!(canvas.get(2, 2), Some(BLACK));
    }

    #[test]
    fn text_fills_glyph_pixels_like_python() {
        let mut canvas = Canvas::new(40, 30);
        let area = canvas.text("I", (3, 4), WHITE, 2, None, false);
        assert_eq!(area, Rect::new(3, 4, 10, 14));
        let on = pixelfont::glyph_pixels('I');
        for y in 0..pixelfont::GLYPH_HEIGHT {
            for x in 0..pixelfont::GLYPH_WIDTH {
                let lit = canvas.get(3 + x * 2 + 1, 4 + y * 2 + 1) != Some(BLACK);
                assert_eq!(lit, on.contains(&(x, y)), "({x}, {y})");
            }
        }
    }

    #[test]
    fn text_center_and_shadow_like_python() {
        let mut canvas = Canvas::new(40, 30);
        let area = canvas.text("HI", (20, 15), WHITE, 1, Some((100, 0, 0)), true);
        assert_eq!(area, Rect::new(15, 12, 12, 8));
        // 'H' top-left pixel is lit; the shadow sits one pixel down-right of the last row.
        assert_eq!(canvas.get(15, 12), Some(WHITE));
        assert_eq!(canvas.get(16, 19), Some((100, 0, 0)));
    }

    /// Every fine pixel of `canvas` as a logical picture would set it:
    /// each logical pixel a `k` x `k` block.
    fn blocks_of(canvas: &Canvas) -> bool {
        let k = canvas.scale();
        let (w, h) = canvas.fine_size();
        (0..h).all(|y| (0..w).all(|x| canvas.get_fine(x, y) == canvas.get(x / k, y / k)))
    }

    #[test]
    fn scale_one_is_the_old_canvas_byte_for_byte() {
        let mut canvas = Canvas::new(5, 4);
        assert_eq!(canvas.scale(), 1);
        assert_eq!(canvas.fine_size(), (5, 4));
        canvas.fill_rect(Rect::new(1, 1, 2, 2), WHITE);
        let mut bytes = [0, 0, 0, 255].repeat(20);
        for (x, y) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
            let i = (y * 5 + x) * 4;
            bytes[i..i + 3].copy_from_slice(&[255, 255, 255]);
        }
        assert_eq!(canvas.pixels(), &bytes[..]);
    }

    #[test]
    fn logical_drawing_fills_whole_blocks_at_any_scale() {
        for k in 1..=MAX_SCALE {
            let mut canvas = Canvas::with_scale(12, 10, k);
            assert_eq!(canvas.size(), (12, 10), "logical size kept");
            assert_eq!(canvas.fine_size(), (12 * k, 10 * k));
            assert_eq!(canvas.pixels().len(), (12 * k * 10 * k * 4) as usize);
            canvas.fill_rect(Rect::new(-1, 2, 4, 3), WHITE);
            canvas.outline(Rect::new(5, 0, 5, 5), (9, 9, 9), 1);
            canvas.text("I", (6, 1), (200, 0, 0), 1, None, false);
            assert!(blocks_of(&canvas), "k = {k}");
            // Logical reads see the same picture at every scale.
            let one = {
                let mut c = Canvas::new(12, 10);
                c.fill_rect(Rect::new(-1, 2, 4, 3), WHITE);
                c.outline(Rect::new(5, 0, 5, 5), (9, 9, 9), 1);
                c.text("I", (6, 1), (200, 0, 0), 1, None, false);
                c
            };
            for y in 0..10 {
                for x in 0..12 {
                    assert_eq!(canvas.get(x, y), one.get(x, y), "k = {k} ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn fine_fills_touch_single_fine_pixels() {
        let mut canvas = Canvas::with_scale(3, 3, 2);
        canvas.fill_fine(Rect::new(1, 1, 1, 3), WHITE);
        assert_eq!(canvas.get_fine(1, 1), Some(WHITE));
        assert_eq!(canvas.get_fine(1, 3), Some(WHITE));
        assert_eq!(canvas.get_fine(0, 1), Some(BLACK));
        assert_eq!(canvas.get_fine(1, 4), Some(BLACK));
        // Logical (0, 0) reads its top-left fine pixel, still black.
        assert_eq!(canvas.get(0, 0), Some(BLACK));
        assert_eq!(canvas.get(0, 1), Some(BLACK));
        canvas.fill_fine(Rect::new(4, 4, 9, 9), WHITE); // clipped at the edge
        assert_eq!(canvas.get(2, 2), Some(WHITE));
        assert_eq!(canvas.get_fine(6, 0), None);
    }

    #[test]
    fn to_fine_rounds_to_half_logical_pixels() {
        let canvas = Canvas::with_scale(4, 4, 2);
        assert_eq!(canvas.to_fine((1.0, 2.0)), (2, 4));
        assert_eq!(canvas.to_fine((1.5, 2.26)), (3, 5));
        assert_eq!(canvas.to_fine((1.2, 0.74)), (2, 1));
        assert_eq!(Canvas::new(4, 4).to_fine((1.5, 2.4)), (2, 2));
    }

    #[test]
    fn scale_changes_keep_the_logical_size_and_clear() {
        let mut canvas = Canvas::new(4, 3);
        canvas.fill(WHITE);
        canvas.set_scale(1);
        assert_eq!(
            canvas.get(0, 0),
            Some(WHITE),
            "the same scale changes nothing"
        );
        canvas.set_scale(2);
        assert_eq!((canvas.size(), canvas.fine_size()), ((4, 3), (8, 6)));
        assert_eq!(canvas.get(0, 0), Some(BLACK));
        canvas.resize(2, 2);
        assert_eq!((canvas.scale(), canvas.fine_size()), (2, (4, 4)));
        canvas.set_scale(99);
        assert_eq!(canvas.scale(), MAX_SCALE);
        assert_ne!(Canvas::new(4, 4), Canvas::with_scale(4, 4, 2));
    }

    #[test]
    fn blends_are_integer_15_bit_and_counted() {
        let add = |level| Blend::Add(level);
        let mix = |level| Blend::Mix(level);
        // Adds saturate; every level is a quarter more.
        assert_eq!(add(Level::Quarter).channel(100, 200), q5(150));
        assert_eq!(add(Level::Full).channel(100, 200), 255);
        assert_eq!(add(Level::Half).channel(0, 255), q5(127));
        // Mixes move a quarter of the way at a time, rounded.
        assert_eq!(mix(Level::Quarter).channel(0, 255), q5(64));
        assert_eq!(mix(Level::Half).channel(0, 255), q5(128));
        assert_eq!(mix(Level::ThreeQuarters).channel(0, 255), q5(191));
        assert_eq!(mix(Level::Full).channel(17, 200), q5(200));
        // Every result is 15-bit, so a blend of a blend stays there.
        for under in 0..=255u8 {
            for over in [0u8, 1, 99, 128, 254, 255] {
                for how in [add(Level::Half), mix(Level::ThreeQuarters)] {
                    let v = how.channel(under, over);
                    assert_eq!(q5(v), v, "{how:?} {under} {over}");
                }
            }
        }
        let mut canvas = Canvas::with_scale(4, 4, 2);
        canvas.fill((100, 0, 40));
        canvas.blend_fine(Rect::new(-2, 0, 4, 3), (255, 255, 255), add(Level::Half));
        assert_eq!(canvas.blended(), 6, "clipped pixels are not counted");
        assert_eq!(canvas.get_fine(1, 2), Some((q5(227), q5(127), q5(167))));
        assert_eq!(canvas.get_fine(2, 0), Some((100, 0, 40)));
        let before = canvas.clone();
        canvas.reset_blended();
        assert_eq!(canvas.blended(), 0);
        assert_eq!(canvas, before, "the count is not part of the picture");
    }

    #[test]
    fn blends_are_deterministic() {
        // Integer maths only: a pinned checksum of a blended gradient,
        // the same on every platform.
        let mut canvas = Canvas::with_scale(16, 4, 2);
        for x in 0..32 {
            canvas.fill_fine(Rect::new(x, 0, 1, 8), (x as u8 * 8, 255 - x as u8 * 8, 77));
        }
        canvas.blend_fine(
            Rect::new(0, 0, 32, 4),
            (250, 120, 9),
            Blend::Add(Level::ThreeQuarters),
        );
        canvas.blend_fine(
            Rect::new(0, 2, 32, 6),
            (12, 40, 200),
            Blend::Mix(Level::Quarter),
        );
        let sum = canvas
            .pixels()
            .iter()
            .fold(0u32, |a, &b| a.wrapping_mul(16_777_619) ^ b as u32);
        assert_eq!(sum, CHECKSUM);
    }

    #[test]
    fn resize_clears_to_black() {
        let mut canvas = Canvas::new(2, 2);
        canvas.fill(WHITE);
        canvas.resize(3, 1);
        assert_eq!(canvas.size(), (3, 1));
        assert_eq!(canvas.get(2, 0), Some(BLACK));
    }

    #[test]
    fn record_text_keeps_each_line_and_nothing_when_off() {
        let mut canvas = Canvas::new(80, 40);
        canvas.text("OFF", (0, 0), WHITE, 1, None, false);
        assert!(!canvas.recording_text());
        assert!(canvas.said().is_empty(), "off by default");

        let quiet = canvas.clone();
        canvas.record_text(true);
        let area = canvas.text("HI", (40, 20), WHITE, 2, Some(BLACK), true);
        let (w, h) = pixelfont::text_size("HI", 2);
        assert_eq!(
            canvas.said(),
            [Said {
                text: "HI".to_owned(),
                scale: 2,
                color: WHITE,
                rect: Rect::new(area.x, area.y, w, h),
                shadow: Some(BLACK),
                outline: None,
                label: false,
            }]
        );
        assert_eq!(area.w, w + 2, "the drawn area keeps its shadow");

        let mut other = quiet;
        other.text("HI", (40, 20), WHITE, 2, Some(BLACK), true);
        assert_eq!(canvas, other, "recording changes no pixel");

        canvas.record_text(false);
        canvas.text("AGAIN", (0, 0), WHITE, 1, None, false);
        assert!(canvas.said().is_empty());
    }
}
