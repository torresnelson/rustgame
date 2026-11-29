//! Lights' art as rows of palette letters (`.` clear, `a` dark, `b` mid,
//! `c` light; see `sandbox_ui::pixel::sprite`), lit from the top left.
//! The lamps themselves are lit spheres drawn at the cell's size.

/// The grille behind the panel, tiled: staggered holes, each with a
/// shadowed upper edge and a lit lower lip.
#[rustfmt::skip]
pub const GRILLE: [&str; 8] = [
    "bbbbbbbb",
    "baabbbbb",
    "baacbbbb",
    "bbccbbbb",
    "bbbbbbbb",
    "bbbbbaab",
    "bbbbbaac",
    "bbbbbbcc",
];

/// A domed rivet, its light on the top left.
#[rustfmt::skip]
pub const RIVET: [&str; 5] = [
    ".bbb.",
    "bccba",
    "bcbba",
    "bbbaa",
    ".aaa.",
];

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![("GRILLE", vec![&GRILLE[..]]), ("RIVET", vec![&RIVET[..]])]
}
