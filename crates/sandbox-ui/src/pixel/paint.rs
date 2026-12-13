//! Painting always clipped to an area (a game's field, a panel): filled
//! rectangles, rings, lit spheres, ordered dithering and dithered
//! gradients. Everything is drawn in horizontal single-colour runs, so a
//! row of one colour is one fill, which keeps the browser fast.
//!
//! The hi-bit effects work on the canvas's fine pixels (see
//! [`super::fine`]): [`add`] (additive light) and [`mix`]
//! (translucency) at four fixed levels, and [`row_gradient`], one colour
//! a fine row. Their blends are integer maths quantised to 15-bit
//! colour, so native and wasm builds draw the same bytes.

use pixelfont::Rect;

use super::fine;
use super::palette::Palette;
use crate::canvas::{Blend, Canvas, Level, Rgb};

/// Whether two rectangles share a pixel.
pub fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// The part of `rect` inside `area` (empty when they do not overlap).
pub fn clip(rect: Rect, area: Rect) -> Option<Rect> {
    let x0 = rect.x.max(area.x);
    let y0 = rect.y.max(area.y);
    let x1 = (rect.x + rect.w).min(area.x + area.w);
    let y1 = (rect.y + rect.h).min(area.y + area.h);
    (x0 < x1 && y0 < y1).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// Fill the part of `rect` inside `area`.
pub fn fill(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb) {
    if let Some(rect) = clip(rect, area) {
        canvas.fill_rect(rect, color);
    }
}

/// A number in 0..1 from three numbers, the same every time (for star
/// places, debris angles and the like: never random per frame, so
/// nothing flickers).
pub fn hash(a: i64, b: i64, salt: u64) -> f32 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// A ring `thickness` pixels wide just inside `radius`, round `(cx, cy)`,
/// as runs on each row.
pub fn ring(
    canvas: &mut Canvas,
    (cx, cy): (i32, i32),
    radius: i32,
    thickness: i32,
    color: Rgb,
    area: Rect,
) {
    let outer = radius as f32;
    let inner = (radius - thickness) as f32;
    for dy in -radius..radius {
        let y = dy as f32 + 0.5;
        let reach = |r: f32| (r * r - y * y).max(0.0).sqrt().round() as i32;
        if y.abs() > outer {
            continue;
        }
        let o = reach(outer);
        if y.abs() >= inner {
            fill(canvas, Rect::new(cx - o, cy + dy, 2 * o, 1), area, color);
        } else {
            let i = reach(inner);
            fill(canvas, Rect::new(cx - o, cy + dy, o - i, 1), area, color);
            fill(canvas, Rect::new(cx + i, cy + dy, o - i, 1), area, color);
        }
    }
}

/// A sphere lit from the top left: a lit cap in `palette[2]`, the body in
/// `palette[1]`, the dark side in `palette[0]`, dithered where they meet;
/// `banded` adds two-pixel dark bands every nine rows (a gas giant).
pub fn sphere(
    canvas: &mut Canvas,
    (cx, cy): (i32, i32),
    radius: i32,
    palette: Palette,
    banded: bool,
    area: Rect,
) {
    let r = radius as f32;
    for dy in -radius..radius {
        let y = dy as f32 + 0.5;
        let half = (r * r - y * y).max(0.0).sqrt();
        let x0 = (-half).round() as i32;
        let x1 = half.round() as i32;
        let mut run: Option<(i32, Rgb)> = None;
        for dx in x0..=x1 {
            let color = (dx < x1).then(|| {
                let x = dx as f32 + 0.5;
                // Light from the top left: how far towards it this point is.
                let lit = -(x + y) / (r * std::f32::consts::SQRT_2);
                let dither = (dx + dy).rem_euclid(2) == 0;
                let band = banded && (dy + radius).rem_euclid(9) < 2;
                match lit {
                    l if l > 0.45 && !band => palette[2],
                    l if l > 0.5 && dither => palette[2],
                    l if l > -0.35 => palette[1],
                    l if l > -0.5 && dither => palette[1],
                    _ => palette[0],
                }
            });
            match (run, color) {
                (Some((_, c)), Some(color)) if c == color => {}
                _ => {
                    if let Some((start, c)) = run {
                        let rect = Rect::new(cx + start, cy + dy, dx - start, 1);
                        fill(canvas, rect, area, c);
                    }
                    run = color.map(|c| (dx, c));
                }
            }
        }
    }
}

/// How much of an area an ordered dither covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    /// One pixel in four.
    Quarter,
    /// A checkerboard.
    Half,
    /// Three pixels in four.
    ThreeQuarters,
}

impl Dither {
    /// Whether the pixel `(x, y)` (counted from the pattern's origin) is
    /// set. A 2 x 2 ordered (Bayer) pattern, so the levels nest: every
    /// pixel of `Quarter` is in `Half`, every pixel of `Half` in
    /// `ThreeQuarters`.
    pub fn covers(self, x: i32, y: i32) -> bool {
        // Bayer order of the 2 x 2 cell: (0,0) 0, (1,1) 1, (1,0) 2, (0,1) 3.
        let rank = match (x.rem_euclid(2), y.rem_euclid(2)) {
            (0, 0) => 0,
            (1, 1) => 1,
            (1, 0) => 2,
            _ => 3,
        };
        rank < match self {
            Dither::Quarter => 1,
            Dither::Half => 2,
            Dither::ThreeQuarters => 3,
        }
    }
}

/// Dither `color` over the part of `rect` inside `area`; the pattern is
/// anchored at the area's top-left: fixed to the screen, so neighbouring
/// fills line up. Right for things that hold still on screen (a sky
/// band, a screen flash); a dithered thing that moves (a scrolling
/// deck, a shadow under an actor, anything drawn at a shaken origin)
/// takes [`dither_at`] with its own anchor, or its checker crawls over
/// it a pixel at a time.
pub fn dither(canvas: &mut Canvas, rect: Rect, level: Dither, color: Rgb, area: Rect) {
    dither_at(canvas, rect, level, color, (area.x, area.y), area);
}

/// [`dither`] with the pattern counted from `anchor` (canvas px)
/// instead of the area's corner: world-locked dither (principle 3 of
/// `plans/claude/pixel-principles.md`). Pass a point that moves with the
/// thing: an actor's top-left, a deck row's world position on screen,
/// the shaken field's origin. Moving `rect` and `anchor` together by a
/// pixel moves the pattern with them, never over them.
pub fn dither_at(
    canvas: &mut Canvas,
    rect: Rect,
    level: Dither,
    color: Rgb,
    (ax, ay): (i32, i32),
    area: Rect,
) {
    let Some(rect) = clip(rect, area) else {
        return;
    };
    for y in rect.y..rect.y + rect.h {
        let mut x = rect.x;
        while x < rect.x + rect.w {
            if level.covers(x - ax, y - ay) {
                let start = x;
                while x < rect.x + rect.w && level.covers(x - ax, y - ay) {
                    x += 1;
                }
                canvas.fill_rect(Rect::new(start, y, x - start, 1), color);
            } else {
                x += 1;
            }
        }
    }
}

/// A top-to-bottom gradient through `colors` over `rect` (clipped to
/// `area`): equal bands, each joined to the next by rows dithered a
/// quarter, a half and three quarters of the way, so it reads as a
/// smooth 8-bit sky. A band thinner than 8 rows is drawn without the
/// dithered rows.
pub fn gradient(canvas: &mut Canvas, rect: Rect, colors: &[Rgb], area: Rect) {
    let Some((&first, rest)) = colors.split_first() else {
        return;
    };
    let bands = colors.len() as i32;
    let edge = |i: i32| rect.y + rect.h * i / bands;
    fill(canvas, rect, area, first);
    for (i, &color) in rest.iter().enumerate() {
        let top = edge(i as i32 + 1);
        let below = Rect::new(rect.x, top, rect.w, rect.y + rect.h - top);
        fill(canvas, below, area, color);
        let thick = (edge(i as i32 + 1) - edge(i as i32)) / 8;
        if thick == 0 {
            continue;
        }
        // Dither the new colour up into the band above it.
        let previous = colors[i];
        for (k, level) in [Dither::ThreeQuarters, Dither::Half, Dither::Quarter]
            .into_iter()
            .enumerate()
        {
            let row = Rect::new(rect.x, top - (k as i32 + 1) * thick, rect.w, thick);
            fill(canvas, row, area, previous);
            dither(canvas, row, level, color, area);
        }
    }
}

/// Add `color` as light over `rect` (fine pixels), clipped to `area`
/// (logical): each channel plus the colour's at `level`, saturating.
/// Glows, shots, flames, sparks; counted in [`Canvas::blended`].
pub fn add(canvas: &mut Canvas, rect: Rect, level: Level, color: Rgb, area: Rect) {
    fine::blend(canvas, rect, area, color, Blend::Add(level));
}

/// Move `rect` (fine pixels), clipped to `area` (logical), toward
/// `color` by `level`: shadows, smoke, a shield, a nebula. Counted in
/// [`Canvas::blended`].
pub fn mix(canvas: &mut Canvas, rect: Rect, level: Level, color: Rgb, area: Rect) {
    fine::blend(canvas, rect, area, color, Blend::Mix(level));
}

/// A top-to-bottom gradient over `rect` (logical, like a layout area),
/// clipped to `area`: one colour a fine row, `colors` in equal bands
/// (a ramp's steps make the era's line-colour sky). No dither: at K = 2
/// the bands are half as tall as a logical row can make them.
pub fn row_gradient(canvas: &mut Canvas, rect: Rect, colors: &[Rgb], area: Rect) {
    if colors.is_empty() {
        return;
    }
    let fine_rect = fine::fine_area(canvas, rect);
    let rows = fine_rect.h.max(1);
    let bands = colors.len() as i32;
    for row in 0..fine_rect.h {
        let color = colors[(row * bands / rows) as usize];
        let line = Rect::new(fine_rect.x, fine_rect.y + row, fine_rect.w, 1);
        fine::fill(canvas, line, area, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::{BLUE, GOLD, NAVY, WHITE};
    use crate::pixel::ramp::{SKY, q5};

    fn count(canvas: &Canvas, color: Rgb) -> usize {
        let (w, h) = canvas.size();
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(color))
            .count()
    }

    #[test]
    fn fill_stays_inside_its_area() {
        let mut canvas = Canvas::new(10, 10);
        let area = Rect::new(2, 2, 4, 4);
        fill(&mut canvas, Rect::new(0, 0, 10, 3), area, GOLD);
        assert_eq!(count(&canvas, GOLD), 4);
        assert_eq!(canvas.get(2, 2), Some(GOLD));
        assert_eq!(canvas.get(1, 1), Some((0, 0, 0)));
        assert_eq!(clip(Rect::new(20, 20, 2, 2), area), None);
        assert!(overlaps(area, Rect::new(5, 5, 9, 9)));
        assert!(!overlaps(area, Rect::new(6, 2, 9, 9)));
    }

    #[test]
    fn hash_is_steady_and_spread() {
        assert_eq!(hash(3, 4, 5), hash(3, 4, 5));
        let values: Vec<f32> = (0..1000).map(|i| hash(i, 1, 2)).collect();
        assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
        let low = values.iter().filter(|&&v| v < 0.5).count();
        assert!((400..600).contains(&low), "{low}");
    }

    #[test]
    fn dither_levels_cover_a_quarter_a_half_and_three_quarters() {
        for (level, want) in [
            (Dither::Quarter, 16),
            (Dither::Half, 32),
            (Dither::ThreeQuarters, 48),
        ] {
            let mut canvas = Canvas::new(8, 8);
            let area = Rect::new(0, 0, 8, 8);
            dither(&mut canvas, area, level, WHITE, area);
            assert_eq!(count(&canvas, WHITE), want, "{level:?}");
        }
        // The levels nest, and the half level is a checkerboard.
        for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) {
            if Dither::Quarter.covers(x, y) {
                assert!(Dither::Half.covers(x, y));
            }
            if Dither::Half.covers(x, y) {
                assert!(Dither::ThreeQuarters.covers(x, y));
            }
            assert_eq!(Dither::Half.covers(x, y), (x + y) % 2 == 0);
        }
    }

    #[test]
    fn dither_is_anchored_to_its_area_and_clipped() {
        let mut canvas = Canvas::new(10, 10);
        let area = Rect::new(3, 3, 4, 4);
        dither(
            &mut canvas,
            Rect::new(0, 0, 10, 10),
            Dither::Half,
            GOLD,
            area,
        );
        assert_eq!(count(&canvas, GOLD), 8);
        assert_eq!(canvas.get(3, 3), Some(GOLD));
        assert_eq!(canvas.get(4, 3), Some((0, 0, 0)));
    }

    /// The lit pixels of `canvas` inside `rect`, relative to `rect`'s
    /// top-left.
    fn pattern(canvas: &Canvas, rect: Rect) -> Vec<(i32, i32)> {
        (0..rect.h)
            .flat_map(|y| (0..rect.w).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(rect.x + x, rect.y + y) != Some((0, 0, 0)))
            .collect()
    }

    #[test]
    fn world_locked_dither_moves_with_its_thing() {
        let area = Rect::new(0, 0, 20, 20);
        let draw = |(dx, dy): (i32, i32), level| {
            let mut canvas = Canvas::new(20, 20);
            let rect = Rect::new(5 + dx, 6 + dy, 6, 5);
            dither_at(&mut canvas, rect, level, GOLD, (rect.x, rect.y), area);
            (pattern(&canvas, rect), canvas)
        };
        for level in [Dither::Quarter, Dither::Half, Dither::ThreeQuarters] {
            let (still, _) = draw((0, 0), level);
            assert!(!still.is_empty());
            for step in [(1, 0), (0, 1), (1, 1), (-3, 2)] {
                assert_eq!(draw(step, level).0, still, "{level:?} {step:?}");
            }
        }
        // Screen-fixed dither crawls: one px over, the checker flips.
        let screen = |dx: i32| {
            let mut canvas = Canvas::new(20, 20);
            let rect = Rect::new(5 + dx, 6, 6, 5);
            dither(&mut canvas, rect, Dither::Half, GOLD, area);
            pattern(&canvas, rect)
        };
        assert_ne!(screen(1), screen(0));
        // Anchored at the area's corner it is the old dither, byte for byte.
        let mut old = Canvas::new(20, 20);
        let mut new = Canvas::new(20, 20);
        let inner = Rect::new(3, 1, 15, 17);
        dither(&mut old, area, Dither::Quarter, GOLD, inner);
        dither_at(&mut new, area, Dither::Quarter, GOLD, (3, 1), inner);
        assert_eq!(old, new);
    }

    #[test]
    fn a_gradient_runs_through_its_colours_with_dithered_joins() {
        let mut canvas = Canvas::new(4, 64);
        let area = Rect::new(0, 0, 4, 64);
        gradient(&mut canvas, area, &[NAVY, BLUE], area);
        assert_eq!(canvas.get(0, 0), Some(NAVY));
        assert_eq!(canvas.get(0, 63), Some(BLUE));
        // The rows just above the join mix both colours.
        let row = |y| (0..4).filter_map(|x| canvas.get(x, y)).collect::<Vec<_>>();
        let mixed = row(29);
        assert!(mixed.contains(&NAVY) && mixed.contains(&BLUE), "{mixed:?}");
        assert_eq!(count(&canvas, NAVY) + count(&canvas, BLUE), 4 * 64);
    }

    #[test]
    fn add_and_mix_blend_fine_rects_inside_the_area() {
        let mut canvas = Canvas::with_scale(4, 4, 2);
        canvas.fill((40, 40, 40));
        let area = Rect::new(1, 1, 2, 2);
        add(
            &mut canvas,
            Rect::new(0, 0, 8, 3),
            Level::Half,
            (200, 100, 0),
            area,
        );
        // Fine (2..6, 2..3) is in the area: 4 pixels lit, nothing else.
        assert_eq!(canvas.blended(), 4);
        assert_eq!(canvas.get_fine(2, 2), Some((q5(140), q5(90), q5(40))));
        assert_eq!(canvas.get_fine(2, 1), Some((40, 40, 40)));
        assert_eq!(canvas.get_fine(1, 2), Some((40, 40, 40)));
        mix(&mut canvas, Rect::new(5, 5, 3, 3), Level::Full, NAVY, area);
        assert_eq!(canvas.blended(), 5);
        assert_eq!(canvas.get_fine(5, 5), Some((0, 0, q5(188))));
        assert_eq!(canvas.get_fine(6, 6), Some((40, 40, 40)));
        // A shadow at half over white lands half way, quantised.
        let mut white = Canvas::new(1, 1);
        white.fill(WHITE);
        mix(
            &mut white,
            Rect::new(0, 0, 1, 1),
            Level::Half,
            (0, 0, 0),
            Rect::new(0, 0, 1, 1),
        );
        assert_eq!(white.get(0, 0), Some((q5(126), q5(126), q5(126))));
    }

    #[test]
    fn a_row_gradient_is_one_colour_a_fine_row() {
        let mut canvas = Canvas::with_scale(3, 4, 2);
        let all = Rect::new(0, 0, 3, 4);
        row_gradient(&mut canvas, all, &SKY[..4], all);
        // Eight fine rows through four colours: two rows each, so the
        // bands are a logical pixel tall but need not start on one.
        let column: Vec<Rgb> = (0..8).filter_map(|y| canvas.get_fine(1, y)).collect();
        assert_eq!(
            column,
            [
                SKY[0], SKY[0], SKY[1], SKY[1], SKY[2], SKY[2], SKY[3], SKY[3]
            ]
        );
        // Three colours over eight rows: no row skipped, in order.
        let mut canvas = Canvas::with_scale(3, 4, 2);
        row_gradient(&mut canvas, all, &[NAVY, BLUE, WHITE], all);
        let column: Vec<Rgb> = (0..8).filter_map(|y| canvas.get_fine(0, y)).collect();
        assert_eq!(column, [NAVY, NAVY, NAVY, BLUE, BLUE, BLUE, WHITE, WHITE]);
        // Clipped to the area, and every pixel of a row the same.
        let mut canvas = Canvas::with_scale(3, 4, 2);
        row_gradient(&mut canvas, all, &[GOLD], Rect::new(1, 1, 1, 1));
        assert_eq!(count(&canvas, GOLD), 1);
        assert_eq!(canvas.get_fine(3, 3), Some(GOLD));
        assert_eq!(canvas.get_fine(4, 3), Some((0, 0, 0)));
        row_gradient(&mut canvas, all, &[], all);
    }

    #[test]
    fn ring_and_sphere_stay_round_and_clipped() {
        let mut canvas = Canvas::new(40, 40);
        let area = Rect::new(0, 0, 20, 40);
        ring(&mut canvas, (20, 20), 10, 2, WHITE, area);
        assert_eq!(canvas.get(10, 20), Some(WHITE));
        assert_eq!(canvas.get(15, 20), Some((0, 0, 0)));
        assert!((20..40).all(|x| (0..40).all(|y| canvas.get(x, y) == Some((0, 0, 0)))));
        let mut canvas = Canvas::new(40, 40);
        let all = Rect::new(0, 0, 40, 40);
        sphere(&mut canvas, (20, 20), 12, [NAVY, BLUE, WHITE], false, all);
        // Lit at the top left, dark at the bottom right.
        assert_eq!(canvas.get(13, 13), Some(WHITE));
        assert_eq!(canvas.get(26, 26), Some(NAVY));
        assert_eq!(canvas.get(20, 20), Some(BLUE));
        assert_eq!(canvas.get(2, 2), Some((0, 0, 0)));
    }
}
