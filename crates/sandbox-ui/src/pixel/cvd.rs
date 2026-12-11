//! Colour-blind previews and checks: greyscale and the deutan, protan and
//! tritan maps of Machado, Oliveira and Fernandes (2009) at severity 1,
//! applied to stored values (a preview, not a measurement), and named
//! colour pairs that must stay apart in luminance under each map
//! (`plans/claude/collection-kit.md`, section 2.1).
//!
//! Two uses, two kinds of arithmetic, both copied from Skyfire's tests
//! so its migration changes no result:
//! - the previews ([`grey`], [`deutan`], [`protan`], [`tritan`], through
//!   [`mapped`]) apply a matrix to the stored 8-bit values and round, as
//!   Skyfire's preview sheets do: good enough to look at, cheap and
//!   steady;
//! - the measurement ([`seen_lum`], [`check_pairs`]) applies the matrix
//!   to linear sRGB and takes the relative luminance, as Skyfire's
//!   rim-versus-ground tests do.

use pixelfont::Rect;

use crate::canvas::{Canvas, Rgb};

/// The luminance ratio two colours that must be told apart (friend and
/// foe, pickup and hazard) keep under every colour-blind map: Skyfire's
/// rim-versus-ground rule.
pub const CVD_APART: f32 = 1.5;

/// A 3 x 3 colour matrix, rows giving red, green and blue out.
pub type Matrix = [[f32; 3]; 3];

/// Deuteranopia (no green cones), Machado, Oliveira and Fernandes 2009,
/// severity 1.
pub const DEUTAN: Matrix = [
    [0.367_322, 0.860_646, -0.227_968],
    [0.280_085, 0.672_501, 0.047_413],
    [-0.011_820, 0.042_940, 0.968_881],
];

/// Protanopia (no red cones), Machado, Oliveira and Fernandes 2009,
/// severity 1.
pub const PROTAN: Matrix = [
    [0.152_286, 1.052_583, -0.204_868],
    [0.114_503, 0.786_281, 0.099_216],
    [-0.003_882, -0.048_116, 1.051_998],
];

/// Tritanopia (no blue cones), Machado, Oliveira and Fernandes 2009,
/// severity 1.
pub const TRITAN: Matrix = [
    [1.255_528, -0.076_749, -0.178_779],
    [-0.078_411, 0.930_809, 0.147_602],
    [0.004_733, 0.691_367, 0.303_900],
];

/// The three dichromat maps by name, in the order checks report them.
pub const DICHROMATS: [(&str, Matrix); 3] = [
    ("deuteranopia", DEUTAN),
    ("protanopia", PROTAN),
    ("tritanopia", TRITAN),
];

/// Greyscale by luminance (Rec. 709 weights on the stored values).
pub fn grey((r, g, b): Rgb) -> Rgb {
    let l = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32).round() as u8;
    (l, l, l)
}

/// `matrix` applied to the stored values, rounded and clamped: the
/// preview arithmetic of [`deutan`], [`protan`] and [`tritan`].
pub fn preview((r, g, b): Rgb, matrix: &Matrix) -> Rgb {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    let row = |m: [f32; 3]| c(m[0] * r + m[1] * g + m[2] * b);
    (row(matrix[0]), row(matrix[1]), row(matrix[2]))
}

/// A preview of `c` under deuteranopia.
pub fn deutan(c: Rgb) -> Rgb {
    preview(c, &DEUTAN)
}

/// A preview of `c` under protanopia.
pub fn protan(c: Rgb) -> Rgb {
    preview(c, &PROTAN)
}

/// A preview of `c` under tritanopia.
pub fn tritan(c: Rgb) -> Rgb {
    preview(c, &TRITAN)
}

/// The relative luminance (0 to 1) of `c` as a dichromat (`matrix`)
/// sees it: the matrix on linear sRGB, clamped, then Rec. 709 weights.
pub fn seen_lum((r, g, b): Rgb, matrix: &Matrix) -> f32 {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let rgb = [linear(r), linear(g), linear(b)];
    let [r, g, b] = matrix.map(|row| (0..3).map(|i| row[i] * rgb[i]).sum::<f32>().clamp(0.0, 1.0));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The contrast ratio of two relative luminances (WCAG's formula).
pub fn ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `canvas` with every fine pixel passed through `f`, at the same size
/// and render scale.
pub fn mapped(canvas: &Canvas, f: impl Fn(Rgb) -> Rgb) -> Canvas {
    let (w, h) = canvas.size();
    let mut out = Canvas::with_scale(w, h, canvas.scale());
    let (fw, fh) = canvas.fine_size();
    for y in 0..fh {
        for x in 0..fw {
            if let Some(c) = canvas.get_fine(x, y) {
                out.fill_fine(Rect::new(x, y, 1, 1), f(c));
            }
        }
    }
    out
}

/// Named pairs that must stay apart (`(name, colour, name, colour)`:
/// friend and foe, pickup and hazard, rim and ground): one miss for each
/// pair and map whose [`seen_lum`] ratio is under [`CVD_APART`].
pub fn check_pairs(pairs: &[(&str, Rgb, &str, Rgb)]) -> Vec<String> {
    let mut misses = Vec::new();
    for &(a_name, a, b_name, b) in pairs {
        for (map, matrix) in &DICHROMATS {
            let apart = ratio(seen_lum(a, matrix), seen_lum(b, matrix));
            if apart < CVD_APART {
                misses.push(format!(
                    "{a_name} {a:?} and {b_name} {b:?} under {map}: {apart:.2}:1, \
                     under {CVD_APART}:1"
                ));
            }
        }
    }
    misses
}

#[cfg(test)]
mod tests;
