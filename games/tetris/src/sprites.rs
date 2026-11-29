//! Tetris' art as rows of palette letters (`.` clear, `a` dark, `b` mid,
//! `c` light; see `sandbox_ui::pixel::sprite`), lit from the top left.
//! Blocks are painted at any size by `draw::block`.

/// The backdrop, tiled: a quilt of raised squares with lit top-left
/// edges and a stitch in each corner.
#[rustfmt::skip]
pub const BACKDROP: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbabbbbbbbbbbaba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbabbbbbbbbbbaba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![("BACKDROP", vec![&BACKDROP[..]])]
}
