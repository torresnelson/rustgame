//! Colour-blind previews and checks: greyscale and the deutan, protan and
//! tritan maps of Machado, Oliveira and Fernandes (2009) at severity 1,
//! applied to stored values (a preview, not a measurement), and named
//! colour pairs that must stay apart under each map, in luminance or in
//! hue and chroma (`plans/claude/collection-kit.md`, section 2.1 and
//! "Kit fix 2").
//!
//! Two uses, two kinds of arithmetic, both copied from Skyfire's tests
//! so its migration changes no result:
//! - the previews ([`grey`], [`deutan`], [`protan`], [`tritan`], through
//!   [`mapped`]) apply a matrix to the stored 8-bit values and round, as
//!   Skyfire's preview sheets do: good enough to look at, cheap and
//!   steady;
//! - the measurements ([`seen_lum`], [`seen_lab`], [`check_pairs`])
//!   apply the matrix to linear sRGB and take the relative luminance,
//!   as Skyfire's rim-versus-ground tests do, or the CIELAB colour.
//!
//! [`check_pairs`] passes a pair that differs in hue alone, so it cannot
//! tell whether a greyscale screenshot, a dim phone or a player who
//! reads by value keeps the player off what kills it (principle 3 of
//! `plans/claude/pixel-principles.md`: Flap's bat and columns pass it,
//! 1.13:1 apart in grey). [`check_grey_pairs`] is that check, required
//! next to it for the player against every hazard and background.

use pixelfont::Rect;

use crate::canvas::{Canvas, Rgb};

/// The luminance ratio two colours that must be told apart (friend and
/// foe, pickup and hazard) keep under every colour-blind map: Skyfire's
/// rim-versus-ground rule.
pub const CVD_APART: f32 = 1.5;

/// The plain greyscale luminance ratio the player keeps against every
/// hazard and against the backgrounds it crosses ([`check_grey_pairs`]):
/// the same 1.5:1 as [`CVD_APART`], with no hue to fall back on.
pub const GREY_APART: f32 = 1.5;

/// The distance in CIELAB's a*b* plane (hue and chroma together, in
/// Delta E*ab units; lightness is [`CVD_APART`]'s part) at which two
/// colours a dichromat sees read apart by hue: about 17 just noticeable
/// differences (2.3 each), a clear difference between two small
/// sprites rather than a barely visible one. Calibrated on the master
/// palette: RED and GREEN under deuteranopia are 31 apart and miss
/// (the textbook confusion), SKY and SILVER under protanopia 37 and
/// miss, BLUE and GOLD under protanopia 156 and pass.
pub const CVD_HUE_APART: f32 = 40.0;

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
pub fn seen_lum(c: Rgb, matrix: &Matrix) -> f32 {
    let [r, g, b] = seen_linear(c, matrix);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The CIELAB colour (`[L*, a*, b*]`, D65 white) of `c` as a dichromat
/// (`matrix`) sees it: the matrix on linear sRGB, clamped, then sRGB's
/// XYZ and CIE 1976 L*a*b*.
pub fn seen_lab(c: Rgb, matrix: &Matrix) -> [f32; 3] {
    let [r, g, b] = seen_linear(c, matrix);
    let x = 0.412_4 * r + 0.357_6 * g + 0.180_5 * b;
    let y = 0.212_6 * r + 0.715_2 * g + 0.072_2 * b;
    let z = 0.019_3 * r + 0.119_2 * g + 0.950_5 * b;
    let f = |t: f32| {
        const D: f32 = 6.0 / 29.0;
        if t > D * D * D {
            t.cbrt()
        } else {
            t / (3.0 * D * D) + 4.0 / 29.0
        }
    };
    let (fx, fy, fz) = (f(x / 0.950_47), f(y), f(z / 1.088_83));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// How far apart in hue and chroma a dichromat (`matrix`) sees `a` and
/// `b`: the distance between their [`seen_lab`] colours in the a*b*
/// plane, lightness left out.
pub fn hue_apart(a: Rgb, b: Rgb, matrix: &Matrix) -> f32 {
    let [_, a1, b1] = seen_lab(a, matrix);
    let [_, a2, b2] = seen_lab(b, matrix);
    (a1 - a2).hypot(b1 - b2)
}

/// `matrix` on the linear sRGB of `c`, each channel clamped to 0 to 1.
fn seen_linear((r, g, b): Rgb, matrix: &Matrix) -> [f32; 3] {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let rgb = [linear(r), linear(g), linear(b)];
    matrix.map(|row| (0..3).map(|i| row[i] * rgb[i]).sum::<f32>().clamp(0.0, 1.0))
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

/// Named pairs that must read apart in plain greyscale (`(name, colour,
/// name, colour)`: the player's body against each hazard's body and
/// core, and against each background tone it crosses): one miss for
/// each pair whose WCAG relative luminance ratio
/// ([`palette::contrast`](super::palette::contrast)) is under
/// [`GREY_APART`]. Hue does not count: this is the value check
/// [`check_pairs`] cannot make, so a kit test calls both.
pub fn check_grey_pairs(pairs: &[(&str, Rgb, &str, Rgb)]) -> Vec<String> {
    let mut misses = Vec::new();
    for &(a_name, a, b_name, b) in pairs {
        let apart = super::palette::contrast(a, b);
        if apart < GREY_APART {
            misses.push(format!(
                "{a_name} {a:?} and {b_name} {b:?} in grey: {apart:.2}:1, under {GREY_APART}:1"
            ));
        }
    }
    misses
}

/// Named pairs that must stay apart (`(name, colour, name, colour)`:
/// friend and foe, pickup and hazard, rim and ground): one miss for each
/// pair and map under which they are close both in luminance (a
/// [`seen_lum`] ratio under [`CVD_APART`]) and in hue and chroma (a
/// [`hue_apart`] distance under [`CVD_HUE_APART`]). Either difference
/// tells them apart: a blue friend and a gold foe pass under protanopia
/// at like luminance, red and green still miss under deuteranopia.
///
/// Passing on hue alone, a pair can still be one grey: pair it with
/// [`check_grey_pairs`] for the player against each hazard.
pub fn check_pairs(pairs: &[(&str, Rgb, &str, Rgb)]) -> Vec<String> {
    pairs_missing(pairs, true)
}

/// [`check_pairs`] on luminance alone, as the kit judged before kit
/// fix 2 (Skyfire's rim-versus-ground rule): one miss for each pair and
/// map whose [`seen_lum`] ratio is under [`CVD_APART`], whatever their
/// hues.
pub fn check_pairs_luminance(pairs: &[(&str, Rgb, &str, Rgb)]) -> Vec<String> {
    pairs_missing(pairs, false)
}

/// The misses of [`check_pairs`] (`by_hue`) or [`check_pairs_luminance`].
fn pairs_missing(pairs: &[(&str, Rgb, &str, Rgb)], by_hue: bool) -> Vec<String> {
    let mut misses = Vec::new();
    for &(a_name, a, b_name, b) in pairs {
        for (map, matrix) in &DICHROMATS {
            let apart = ratio(seen_lum(a, matrix), seen_lum(b, matrix));
            if apart >= CVD_APART {
                continue;
            }
            let luminance = format!(
                "{a_name} {a:?} and {b_name} {b:?} under {map}: {apart:.2}:1, \
                 under {CVD_APART}:1"
            );
            if !by_hue {
                misses.push(luminance);
                continue;
            }
            let hue = hue_apart(a, b, matrix);
            if hue < CVD_HUE_APART {
                misses.push(format!(
                    "{luminance}, and {hue:.0} apart in hue, under {CVD_HUE_APART}"
                ));
            }
        }
    }
    misses
}

#[cfg(test)]
mod tests;
