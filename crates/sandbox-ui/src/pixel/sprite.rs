//! Sprites as rows of palette letters: `.` clear, `a` `b` `c` the
//! sprite's three colours (dark, mid, light; see [`Palette`]), one pixel
//! each, lit from the top left. Keep the art in `const` arrays of `&str`,
//! one row per line under `#[rustfmt::skip]`, so it reads as a picture:
//!
//! ```
//! use sandbox_ui::pixel::{Sprite, palette};
//! #[rustfmt::skip]
//! const GEM: [&str; 4] = [
//!     ".cb.",
//!     "cbba",
//!     ".ba.",
//!     "..a.",
//! ];
//! let gem = Sprite::new(&GEM);
//! assert_eq!(gem.size(), (4, 4));
//! assert_eq!(gem.check(), Ok(()));
//! let mut canvas = sandbox_ui::Canvas::new(8, 8);
//! let colors = [palette::MAROON, palette::RED, palette::WHITE];
//! gem.draw(&mut canvas, (2, 2), &colors, sandbox_ui::Rect::new(0, 0, 8, 8));
//! assert_eq!(canvas.get(3, 2), Some(palette::WHITE));
//! ```
//!
//! Animated sprites are arrays of frames; [`frame`] picks one from the
//! game's step count.

use pixelfont::Rect;

use super::paint::{fill, overlaps};
use super::palette::Palette;
use crate::canvas::{Canvas, Drawn, Rgb};

/// The letters a sprite may use.
pub const LETTERS: &[u8] = b".abc";

/// The colour of a palette letter, `None` for clear.
pub fn color_of(letter: u8, palette: &Palette) -> Option<Rgb> {
    match letter {
        b'a' => Some(palette[0]),
        b'b' => Some(palette[1]),
        b'c' => Some(palette[2]),
        _ => None,
    }
}

/// How a sprite is drawn: mirrored, and each letter `scale` pixels
/// square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// Mirror left to right (a sprite facing the other way).
    pub flip_x: bool,
    /// Mirror top to bottom.
    pub flip_y: bool,
    pub scale: i32,
}

impl Look {
    pub const PLAIN: Look = Look {
        flip_x: false,
        flip_y: false,
        scale: 1,
    };
    pub const FLIP_X: Look = Look {
        flip_x: true,
        ..Look::PLAIN
    };

    pub const fn scaled(scale: i32) -> Look {
        Look {
            scale,
            ..Look::PLAIN
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Look::PLAIN
    }
}

/// A sprite: rows of palette letters, all the same width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sprite<'a> {
    pub rows: &'a [&'a str],
}

impl<'a> Sprite<'a> {
    pub const fn new(rows: &'a [&'a str]) -> Self {
        Self { rows }
    }

    /// Width and height in letters.
    pub fn size(&self) -> (i32, i32) {
        let width = self.rows.first().map_or(0, |r| r.len() as i32);
        (width, self.rows.len() as i32)
    }

    /// Whether the art is well formed: only `.abc`, every row as wide as
    /// the first, and at least one coloured letter.
    pub fn check(&self) -> Result<(), String> {
        let (width, _) = self.size();
        for row in self.rows {
            if let Some(bad) = row.bytes().find(|b| !LETTERS.contains(b)) {
                return Err(format!("{row:?} has {:?}, not one of .abc", bad as char));
            }
            if row.len() as i32 != width {
                return Err(format!("{row:?} is not {width} wide"));
            }
        }
        if !self.rows.iter().any(|r| r.contains(['a', 'b', 'c'])) {
            return Err("no colour at all".to_owned());
        }
        Ok(())
    }

    /// The letters used, sorted (at most `abc`): a sprite never has more
    /// than three colours plus clear.
    pub fn letters(&self) -> Vec<u8> {
        let mut used: Vec<u8> = self
            .rows
            .iter()
            .flat_map(|r| r.bytes())
            .filter(|&b| b != b'.')
            .collect();
        used.sort_unstable();
        used.dedup();
        used
    }

    /// Draw with the top-left at `at`, one pixel per letter, clipped to
    /// `area`.
    pub fn draw(&self, canvas: &mut Canvas, at: (i32, i32), palette: &Palette, area: Rect) {
        self.draw_as(canvas, at, palette, Look::PLAIN, area);
    }

    /// Draw with the top-left of the drawn (flipped, scaled) box at `at`,
    /// clipped to `area`, in horizontal runs of one colour. Kept in the
    /// canvas's draw record ([`Canvas::drawn`]) at `look.scale`.
    pub fn draw_as(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        palette: &Palette,
        look: Look,
        area: Rect,
    ) {
        self.record(canvas, at, look.scale, look, area);
        self.paint(canvas, at, palette, look, area);
    }

    /// Note a draw at `at` in the canvas's draw record, its art pixels
    /// `pixel` logical px (`look.scale`, or more for art drawn in
    /// blocks), when it reaches `area`.
    pub(crate) fn record(
        &self,
        canvas: &mut Canvas,
        (x, y): (i32, i32),
        pixel: i32,
        look: Look,
        area: Rect,
    ) {
        let (width, height) = self.size();
        let s = look.scale.max(1);
        let rect = Rect::new(x, y, width * s, height * s);
        if overlaps(rect, area) {
            canvas.draw_record(Drawn {
                scale: pixel.max(1),
                rect,
            });
        }
    }

    /// [`Sprite::draw_as`] without the record: for keylines, layers and
    /// blasts, which record the whole actor once.
    pub(crate) fn paint(
        &self,
        canvas: &mut Canvas,
        (x, y): (i32, i32),
        palette: &Palette,
        look: Look,
        area: Rect,
    ) {
        let (width, height) = self.size();
        let s = look.scale.max(1);
        if !overlaps(Rect::new(x, y, width * s, height * s), area) {
            return;
        }
        for (r, line) in self.rows.iter().enumerate() {
            let r = if look.flip_y {
                height - 1 - r as i32
            } else {
                r as i32
            };
            let py = y + r * s;
            if py + s <= area.y || py >= area.y + area.h {
                continue;
            }
            let bytes = line.as_bytes();
            let mut c = 0;
            while c < bytes.len() {
                let letter = bytes[c];
                let start = c;
                while c < bytes.len() && bytes[c] == letter {
                    c += 1;
                }
                let Some(color) = color_of(letter, palette) else {
                    continue;
                };
                let run = (c - start) as i32;
                let left = if look.flip_x {
                    width - c as i32
                } else {
                    start as i32
                };
                fill(canvas, Rect::new(x + left * s, py, run * s, s), area, color);
            }
        }
    }

    /// Draw a 1 px outline of `key` round the opaque pixels, then the
    /// sprite, clipped to `area` like [`Sprite::draw`]: the 8-bit keyline
    /// that keeps a sprite off a busy background whatever its colours.
    pub fn draw_keyed(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        palette: &Palette,
        key: Rgb,
        area: Rect,
    ) {
        self.draw_keyed_as(canvas, at, palette, Look::PLAIN, key, area);
    }

    /// [`Sprite::draw_keyed`] mirrored or scaled (the keyline stays 1 px).
    pub fn draw_keyed_as(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        palette: &Palette,
        look: Look,
        key: Rgb,
        area: Rect,
    ) {
        self.outline(canvas, at, key, look, 1, area);
        self.draw_as(canvas, at, palette, look, area);
    }

    /// The sprite's silhouette in `color`, moved by every offset of at
    /// most `reach` px (up, down, left, right and between): drawn before
    /// the sprite it leaves a rim `reach` px wide round it. A keyline is
    /// `reach` 1; a wider rim drawn first and a keyline over it give a
    /// coloured ring outside the keyline (an elite's).
    pub fn outline(
        &self,
        canvas: &mut Canvas,
        (x, y): (i32, i32),
        color: Rgb,
        look: Look,
        reach: i32,
        area: Rect,
    ) {
        let silhouette = [color; 3];
        for dy in -reach..=reach {
            let left = reach - dy.abs();
            for dx in -left..=left {
                if (dx, dy) != (0, 0) {
                    self.paint(canvas, (x + dx, y + dy), &silhouette, look, area);
                }
            }
        }
    }

    /// Draw `self` centred on `(cx, cy)`.
    pub fn draw_centered(
        &self,
        canvas: &mut Canvas,
        (cx, cy): (i32, i32),
        palette: &Palette,
        look: Look,
        area: Rect,
    ) {
        let (w, h) = self.size();
        let s = look.scale.max(1);
        let at = (cx - w * s / 2, cy - h * s / 2);
        self.draw_as(canvas, at, palette, look, area);
    }
}

/// One layer of a [`Layers`] actor: a `.abc` sprite in its own palette,
/// its top-left `at` px from the actor's (never negative).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteLayer<'a> {
    pub sprite: Sprite<'a>,
    pub palette: Palette,
    pub at: (i32, i32),
}

impl<'a> SpriteLayer<'a> {
    pub const fn new(rows: &'a [&'a str], palette: Palette, at: (i32, i32)) -> Self {
        Self {
            sprite: Sprite::new(rows),
            palette,
            at,
        }
    }
}

/// A layered sprite: a stack of `.abc` layers drawn as one actor, the
/// era's way of giving a character more than three colours (a body in
/// one sub-palette, a cockpit or engine overlaid in another). Each
/// layer keeps the house rule of three colours plus clear; the actor is
/// keyed, flipped, flashed and palette-swapped as a whole: one keyline
/// round the union of the layers, mirrored about the actor's box.
///
/// ```
/// use sandbox_ui::pixel::{Layers, SpriteLayer, palette};
/// let hull = [palette::NAVY, palette::BLUE, palette::SKY];
/// let lamp = [palette::MAROON, palette::RED, palette::WHITE];
/// let layers = [
///     SpriteLayer::new(&["abba", "abba"], hull, (0, 0)),
///     SpriteLayer::new(&["c"], lamp, (1, 0)),
/// ];
/// let actor = Layers::new(&layers);
/// assert_eq!(actor.size(), (4, 2));
/// assert_eq!(actor.colors().len(), 3);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layers<'a> {
    pub layers: &'a [SpriteLayer<'a>],
}

impl<'a> Layers<'a> {
    pub const fn new(layers: &'a [SpriteLayer<'a>]) -> Self {
        Self { layers }
    }

    /// The actor's box in px: from its top-left to the far edge of its
    /// furthest layer.
    pub fn size(&self) -> (i32, i32) {
        self.layers.iter().fold((0, 0), |(w, h), layer| {
            let (lw, lh) = layer.sprite.size();
            (w.max(layer.at.0 + lw), h.max(layer.at.1 + lh))
        })
    }

    /// Whether every layer is well formed ([`Sprite::check`]) and sits
    /// at a non-negative offset.
    pub fn check(&self) -> Result<(), String> {
        if self.layers.is_empty() {
            return Err("no layers".to_owned());
        }
        for (i, layer) in self.layers.iter().enumerate() {
            layer
                .sprite
                .check()
                .map_err(|e| format!("layer {i}: {e}"))?;
            if layer.at.0 < 0 || layer.at.1 < 0 {
                return Err(format!("layer {i} at {:?} is outside the box", layer.at));
            }
        }
        Ok(())
    }

    /// The distinct colours the actor shows: each layer's colours for
    /// the letters it uses, in layer order, without repeats.
    pub fn colors(&self) -> Vec<Rgb> {
        let mut colors = Vec::new();
        for layer in self.layers {
            for letter in layer.sprite.letters() {
                if let Some(color) = color_of(letter, &layer.palette)
                    && !colors.contains(&color)
                {
                    colors.push(color);
                }
            }
        }
        colors
    }

    /// Where `layer` goes when the actor's top-left is at `(x, y)`,
    /// mirrored about the actor's box by `look`'s flips.
    fn placed(&self, layer: &SpriteLayer<'_>, (x, y): (i32, i32), look: Look) -> (i32, i32) {
        let (w, h) = self.size();
        let (lw, lh) = layer.sprite.size();
        let s = look.scale.max(1);
        let lx = if look.flip_x {
            w - layer.at.0 - lw
        } else {
            layer.at.0
        };
        let ly = if look.flip_y {
            h - layer.at.1 - lh
        } else {
            layer.at.1
        };
        (x + lx * s, y + ly * s)
    }

    /// Draw every layer in order, the actor's top-left at `at`, clipped
    /// to `area`.
    pub fn draw(&self, canvas: &mut Canvas, at: (i32, i32), look: Look, area: Rect) {
        self.draw_swapped(canvas, at, look, None, |_, p| p, area);
    }

    /// [`Layers::draw`] with a 1 px `key` outline round the union of the
    /// layers (not round each one).
    pub fn draw_keyed(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        look: Look,
        key: Rgb,
        area: Rect,
    ) {
        self.draw_swapped(canvas, at, look, Some(key), |_, p| p, area);
    }

    /// The whole actor in its hit flash ([`super::palette::flash`] on
    /// every layer), keyed in `key` if given.
    pub fn draw_flashed(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        look: Look,
        key: Option<Rgb>,
        area: Rect,
    ) {
        let flash = |_, p| super::palette::flash(p);
        self.draw_swapped(canvas, at, look, key, flash, area);
    }

    /// The whole actor as a solid white silhouette, keyed in `key` if
    /// given: the strong hit flash. [`Layers::draw_flashed`] lifts each
    /// letter one step, so a dark sprite barely whitens; this one reads
    /// as a flash on any sprite.
    pub fn draw_white(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        look: Look,
        key: Option<Rgb>,
        area: Rect,
    ) {
        let white = |_, _| super::palette::solid(super::palette::WHITE);
        self.draw_swapped(canvas, at, look, key, white, area);
    }

    /// Draw with each layer's palette swapped by `swap(index, palette)`
    /// (a tint, a flash, a damaged state), keyed in `key` if given:
    /// every layer's keyline first, then every body, so the keyline
    /// rings the union.
    pub fn draw_swapped(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        look: Look,
        key: Option<Rgb>,
        swap: impl Fn(usize, Palette) -> Palette,
        area: Rect,
    ) {
        let (w, h) = self.size();
        let s = look.scale.max(1);
        let reach = Rect::new(at.0 - 1, at.1 - 1, w * s + 2, h * s + 2);
        if !overlaps(reach, area) {
            return;
        }
        canvas.draw_record(Drawn {
            scale: s,
            rect: Rect::new(at.0, at.1, w * s, h * s),
        });
        if let Some(key) = key {
            for layer in self.layers {
                let p = self.placed(layer, at, look);
                layer.sprite.outline(canvas, p, key, look, 1, area);
            }
        }
        for (i, layer) in self.layers.iter().enumerate() {
            let p = self.placed(layer, at, look);
            let palette = swap(i, layer.palette);
            layer.sprite.paint(canvas, p, &palette, look, area);
        }
    }
}

/// Which of `count` frames shows at `steps`, each frame held for `hold`
/// steps (a two-frame idle at `hold = 8` beats about four times a
/// second at 60 steps a second).
pub fn frame(steps: u64, hold: u64, count: usize) -> usize {
    ((steps / hold.max(1)) % count.max(1) as u64) as usize
}

/// [`frame`] for one actor of a formation: its x (in px, negatives taken
/// as 0) added to `steps`, so neighbours do not idle in lock step
/// (Skyfire's 4-beat enemy idle: `frame(steps + x, hold, beats)`).
pub fn beat(steps: u64, x: i32, hold: u64, count: usize) -> usize {
    frame(steps + x.max(0) as u64, hold, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::{BLACK, BLUE, GOLD, NAVY, WHITE};

    #[rustfmt::skip]
    const ARROW: [&str; 3] = [
        "ab..",
        "abc.",
        "a...",
    ];
    const COLORS: Palette = [NAVY, BLUE, WHITE];
    const ALL: Rect = Rect::new(0, 0, 20, 20);

    fn lit(canvas: &Canvas) -> Vec<(i32, i32, Rgb)> {
        let (w, h) = canvas.size();
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter_map(|(x, y)| canvas.get(x, y).map(|c| (x, y, c)))
            .filter(|&(_, _, c)| c != (0, 0, 0))
            .collect()
    }

    #[test]
    fn a_sprite_parses_its_letters() {
        let arrow = Sprite::new(&ARROW);
        assert_eq!(arrow.size(), (4, 3));
        assert_eq!(arrow.check(), Ok(()));
        assert_eq!(arrow.letters(), b"abc");
        assert_eq!(color_of(b'b', &COLORS), Some(BLUE));
        assert_eq!(color_of(b'.', &COLORS), None);
        assert!(Sprite::new(&["ab", "a"]).check().is_err());
        assert!(Sprite::new(&["ad"]).check().is_err());
        assert!(Sprite::new(&["..", ".."]).check().is_err());
    }

    #[test]
    fn a_sprite_draws_its_three_colours_and_leaves_clear_alone() {
        let mut canvas = Canvas::new(20, 20);
        canvas.fill_rect(Rect::new(0, 0, 20, 20), GOLD);
        Sprite::new(&ARROW).draw(&mut canvas, (5, 6), &COLORS, ALL);
        assert_eq!(canvas.get(5, 6), Some(NAVY));
        assert_eq!(canvas.get(6, 6), Some(BLUE));
        assert_eq!(canvas.get(7, 7), Some(WHITE));
        assert_eq!(canvas.get(7, 6), Some(GOLD));
        assert_eq!(canvas.get(8, 7), Some(GOLD));
    }

    #[test]
    fn flips_mirror_the_art() {
        let mut canvas = Canvas::new(20, 20);
        let look = Look {
            flip_x: true,
            flip_y: true,
            scale: 1,
        };
        Sprite::new(&ARROW).draw_as(&mut canvas, (0, 0), &COLORS, look, ALL);
        // "a..." at the bottom, flipped both ways, is the top-right pixel.
        assert_eq!(canvas.get(3, 0), Some(NAVY));
        assert_eq!(canvas.get(1, 1), Some(WHITE));
        assert_eq!(canvas.get(2, 2), Some(BLUE));
        assert_eq!(canvas.get(3, 2), Some(NAVY));
        assert_eq!(lit(&canvas).len(), 6);
    }

    #[test]
    fn scaled_sprites_are_chunky() {
        let mut canvas = Canvas::new(20, 20);
        Sprite::new(&ARROW).draw_as(&mut canvas, (0, 0), &COLORS, Look::scaled(3), ALL);
        assert_eq!(lit(&canvas).len(), 6 * 9);
        assert_eq!(canvas.get(8, 5), Some(WHITE));
    }

    #[test]
    fn drawing_is_clipped_to_the_area() {
        let mut canvas = Canvas::new(20, 20);
        let area = Rect::new(6, 6, 2, 2);
        Sprite::new(&ARROW).draw(&mut canvas, (5, 6), &COLORS, area);
        assert_eq!(lit(&canvas), [(6, 6, BLUE), (6, 7, BLUE), (7, 7, WHITE)]);
        // Wholly outside: nothing, and no panic.
        let mut canvas = Canvas::new(20, 20);
        Sprite::new(&ARROW).draw(&mut canvas, (-50, 70), &COLORS, ALL);
        assert!(lit(&canvas).is_empty());
    }

    /// Whether the art at `(x, y)` of a sprite drawn at `at` is opaque.
    fn opaque(rows: &[&str], at: (i32, i32), (x, y): (i32, i32)) -> bool {
        let (c, r) = (x - at.0, y - at.1);
        r >= 0
            && c >= 0
            && rows
                .get(r as usize)
                .is_some_and(|row| row.as_bytes().get(c as usize).is_some_and(|&b| b != b'.'))
    }

    #[test]
    fn a_keyed_sprite_has_its_outline_and_nothing_more() {
        let mut canvas = Canvas::new(20, 20);
        canvas.fill_rect(ALL, GOLD);
        let at = (5, 6);
        Sprite::new(&ARROW).draw_keyed(&mut canvas, at, &COLORS, BLACK, ALL);
        for y in 0..20 {
            for x in 0..20 {
                let near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|&(dx, dy)| opaque(&ARROW, at, (x + dx, y + dy)));
                let want = match (opaque(&ARROW, at, (x, y)), near) {
                    (true, _) => canvas.get(x, y).filter(|&c| c != BLACK && c != GOLD),
                    (false, true) => Some(BLACK),
                    (false, false) => Some(GOLD),
                };
                assert_eq!(canvas.get(x, y), want, "({x}, {y})");
            }
        }
        // The art itself is untouched.
        assert_eq!(canvas.get(5, 6), Some(NAVY));
        assert_eq!(canvas.get(7, 7), Some(WHITE));
    }

    #[test]
    fn an_outline_of_reach_two_rings_a_keyline() {
        let mut canvas = Canvas::new(20, 20);
        let dot = Sprite::new(&["b"]);
        dot.outline(&mut canvas, (10, 10), GOLD, Look::PLAIN, 2, ALL);
        dot.draw_keyed(&mut canvas, (10, 10), &COLORS, BLACK, ALL);
        assert_eq!(canvas.get(10, 10), Some(BLUE));
        assert_eq!(canvas.get(11, 10), Some(BLACK));
        assert_eq!(canvas.get(12, 10), Some(GOLD));
        assert_eq!(canvas.get(11, 11), Some(GOLD));
        assert_eq!(canvas.get(13, 10), Some(BLACK), "nothing past the reach");
        // A diamond: 1 + 4 + 8 pixels.
        let gold = lit(&canvas).iter().filter(|p| p.2 == GOLD).count();
        assert_eq!(gold, 8);
        // Clipped like any drawing.
        let mut canvas = Canvas::new(20, 20);
        dot.draw_keyed(&mut canvas, (0, 0), &COLORS, GOLD, Rect::new(0, 0, 1, 1));
        assert_eq!(lit(&canvas), [(0, 0, BLUE)]);
    }

    #[test]
    fn frames_follow_the_step_count() {
        assert_eq!(frame(7, 8, 2), 0);
        assert_eq!(frame(8, 8, 2), 1);
        assert_eq!(frame(16, 8, 2), 0);
        assert_eq!(frame(25, 5, 6), 5);
        assert_eq!(frame(100, 0, 0), 0);
    }

    #[test]
    fn beat_offsets_each_actor_by_its_x() {
        // Skyfire's idle: `frame(steps + x.max(0.0) as u64, 8, 4)`.
        for (steps, x) in [(0, 0), (37, 12), (500, 233), (9, -40)] {
            let skyfire = frame(steps + (x as f32).max(0.0) as u64, 8, 4);
            assert_eq!(beat(steps, x, 8, 4), skyfire, "{steps} {x}");
        }
        // Two actors 8 px apart are a beat apart at a hold of 8.
        assert_eq!(beat(0, 8, 8, 4), (beat(0, 0, 8, 4) + 1) % 4);
        assert_eq!(beat(3, -5, 8, 4), frame(3, 8, 4));
    }

    #[rustfmt::skip]
    const HULL: [&str; 3] = [
        "abbb",
        "abbb",
        "aaaa",
    ];
    const EYE: Palette = [BLACK, GOLD, WHITE];

    fn actor() -> [SpriteLayer<'static>; 2] {
        [
            SpriteLayer::new(&HULL, COLORS, (0, 0)),
            SpriteLayer::new(&["c"], EYE, (3, 0)),
        ]
    }

    #[test]
    fn layers_draw_in_order_as_one_actor() {
        let layers = actor();
        let actor = Layers::new(&layers);
        assert_eq!(actor.size(), (4, 3));
        assert_eq!(actor.check(), Ok(()));
        // NAVY and BLUE from the hull, WHITE from the eye.
        assert_eq!(actor.colors(), [NAVY, BLUE, WHITE]);
        let mut canvas = Canvas::new(20, 20);
        actor.draw(&mut canvas, (2, 2), Look::PLAIN, ALL);
        assert_eq!(canvas.get(2, 2), Some(NAVY));
        assert_eq!(canvas.get(4, 2), Some(BLUE));
        // The top layer covers the one under it.
        assert_eq!(canvas.get(5, 2), Some(WHITE));
        assert_eq!(lit(&canvas).len(), 12);
    }

    #[test]
    fn layers_take_one_keyline_round_their_union() {
        let body = [SpriteLayer::new(&["bb"], COLORS, (0, 0))];
        let fin = [
            SpriteLayer::new(&["bb"], COLORS, (0, 0)),
            SpriteLayer::new(&["c"], EYE, (2, 0)),
        ];
        let keyline = |c: &Canvas| {
            let (w, h) = c.size();
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|&(x, y)| c.get(x, y) == Some(BLACK))
                .count()
        };
        let mut canvas = Canvas::new(20, 20);
        canvas.fill_rect(ALL, GOLD);
        Layers::new(&fin).draw_keyed(&mut canvas, (5, 5), Look::PLAIN, BLACK, ALL);
        // No keyline between the layers, one round the outside.
        assert_eq!(canvas.get(6, 5), Some(BLUE));
        assert_eq!(canvas.get(7, 5), Some(WHITE));
        assert_eq!(canvas.get(8, 5), Some(BLACK));
        assert_eq!(canvas.get(4, 5), Some(BLACK));
        assert_eq!(canvas.get(7, 4), Some(BLACK));
        // Two above and below each pixel, one at each end: 6 round the
        // 2 px body, 8 once the second layer makes it 3 px long.
        let mut plain = Canvas::new(20, 20);
        plain.fill_rect(ALL, GOLD);
        Layers::new(&body).draw_keyed(&mut plain, (5, 5), Look::PLAIN, BLACK, ALL);
        assert_eq!(keyline(&plain), 6);
        assert_eq!(keyline(&canvas), 8);
    }

    #[test]
    fn layers_flip_and_scale_about_the_actors_box() {
        let layers = actor();
        let mut canvas = Canvas::new(20, 20);
        Layers::new(&layers).draw(&mut canvas, (0, 0), Look::FLIP_X, ALL);
        // The eye at the right goes to the left, the hull's dark edge to
        // the right.
        assert_eq!(canvas.get(0, 0), Some(WHITE));
        assert_eq!(canvas.get(3, 0), Some(NAVY));
        let mut scaled = Canvas::new(20, 20);
        Layers::new(&layers).draw(&mut scaled, (0, 0), Look::scaled(2), ALL);
        assert_eq!(scaled.get(6, 0), Some(WHITE));
        assert_eq!(scaled.get(7, 1), Some(WHITE));
        assert_eq!(lit(&scaled).len(), 12 * 4);
    }

    #[test]
    fn layers_flash_and_swap_per_layer() {
        let layers = actor();
        let actor = Layers::new(&layers);
        let mut canvas = Canvas::new(20, 20);
        actor.draw_flashed(&mut canvas, (0, 0), Look::PLAIN, None, ALL);
        // A flash shifts every letter up a step: a mid, b light, c white.
        assert_eq!(canvas.get(0, 0), Some(BLUE));
        assert_eq!(canvas.get(1, 0), Some(WHITE));
        assert_eq!(canvas.get(3, 0), Some(WHITE));
        let mut swapped = Canvas::new(20, 20);
        let gold = [GOLD; 3];
        let swap = |i, p| if i == 1 { gold } else { p };
        actor.draw_swapped(&mut swapped, (0, 0), Look::PLAIN, None, swap, ALL);
        assert_eq!(swapped.get(3, 0), Some(GOLD));
        assert_eq!(swapped.get(0, 0), Some(NAVY));
    }

    #[test]
    fn layers_draw_white_as_a_solid_silhouette() {
        // Swarm's gap: a flash lifts a dark sprite only one step.
        let dark = [SpriteLayer::new(&["aab", "aaa"], COLORS, (0, 0))];
        let actor = Layers::new(&dark);
        let mut flashed = Canvas::new(20, 20);
        actor.draw_flashed(&mut flashed, (2, 2), Look::PLAIN, None, ALL);
        assert_eq!(flashed.get(2, 2), Some(BLUE), "a flash keeps it dark");
        let mut white = Canvas::new(20, 20);
        canvas_gold(&mut white);
        actor.draw_white(&mut white, (2, 2), Look::FLIP_X, Some(BLACK), ALL);
        let mut plain = Canvas::new(20, 20);
        canvas_gold(&mut plain);
        actor.draw_keyed(&mut plain, (2, 2), Look::FLIP_X, BLACK, ALL);
        // Every pixel the actor covers is white, its keyline as before,
        // and nothing else changes.
        for y in 0..20 {
            for x in 0..20 {
                let (p, w) = (plain.get(x, y), white.get(x, y));
                match p {
                    Some(GOLD) | Some(BLACK) => assert_eq!(w, p, "({x}, {y})"),
                    _ => assert_eq!(w, Some(WHITE), "({x}, {y})"),
                }
            }
        }
        assert_eq!(lit_white(&white), 6);
    }

    fn canvas_gold(canvas: &mut Canvas) {
        canvas.fill_rect(ALL, GOLD);
    }

    fn lit_white(canvas: &Canvas) -> usize {
        lit(canvas).iter().filter(|&&(_, _, c)| c == WHITE).count()
    }

    #[test]
    fn layers_are_clipped_and_checked() {
        let layers = actor();
        let mut canvas = Canvas::new(20, 20);
        let area = Rect::new(0, 0, 2, 1);
        Layers::new(&layers).draw_keyed(&mut canvas, (0, 0), Look::PLAIN, GOLD, area);
        assert_eq!(lit(&canvas), [(0, 0, NAVY), (1, 0, BLUE)]);
        assert!(Layers::new(&[]).check().is_err());
        let outside = [SpriteLayer::new(&["b"], COLORS, (-1, 0))];
        assert!(Layers::new(&outside).check().is_err());
        let wrong = [SpriteLayer::new(&["d"], COLORS, (0, 0))];
        assert!(Layers::new(&wrong).check().is_err());
    }
}
