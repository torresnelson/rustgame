//! Merge's art as rows of palette letters (`.` clear, `a` dark, `b` mid,
//! `c` light; see `sandbox_ui::pixel::sprite`), lit from the top left.
//! Tiles themselves are drawn at any size by `game::draw_tile`.

/// The backdrop, tiled: soft diamonds with a lit upper edge.
#[rustfmt::skip]
pub const BACKDROP: [&str; 16] = [
    "aaaaaaabbaaaaaaa",
    "aaaaaabccbaaaaaa",
    "aaaaabcbbbbaaaaa",
    "aaaabcbbbbbbaaaa",
    "aaabcbbbbbbbbaaa",
    "aabcbbbbbbbbbbaa",
    "abcbbbbbbbbbbbba",
    "bcbbbbbbbbbbbbbb",
    "abbbbbbbbbbbbbba",
    "aabbbbbbbbbbbbaa",
    "aaabbbbbbbbbbaaa",
    "aaaabbbbbbbbaaaa",
    "aaaaabbbbbbaaaaa",
    "aaaaaabbbbaaaaaa",
    "aaaaaaabbaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// A four-point spark, two frames: bright, then fading.
#[rustfmt::skip]
pub const SPARK: [[&str; 7]; 2] = [
    [
        "...c...",
        "...c...",
        "..bcb..",
        "ccccccc",
        "..bcb..",
        "...c...",
        "...c...",
    ],
    [
        ".......",
        "...a...",
        "...b...",
        ".abcba.",
        "...b...",
        "...a...",
        ".......",
    ],
];

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("BACKDROP", vec![&BACKDROP[..]]),
        ("SPARK", SPARK.iter().map(|f| &f[..]).collect()),
    ]
}
