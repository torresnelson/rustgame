//! Four in a Row's art as rows of `.abc` letters (clear, dark, mid,
//! light), lit from the top left; drawn at [`ART_SCALE`].

/// Screen pixels per art pixel: chunky.
pub const ART_SCALE: i32 = 2;

/// A disc, 18 x 18 (36 pixels on screen): a dark rim, a lit top-left
/// edge, a raised middle ringed by a groove, and a glint.
#[rustfmt::skip]
pub const DISC: [&str; 18] = [
    "......aaaaaa......",
    "....aaaccccaaa....",
    "...aaccbbbbcbaa...",
    "..accbbbbbbbbbba..",
    ".aacbbbaaaabbbbaa.",
    ".acbbaabbbbaabbba.",
    "aacbbabccbbbabbbaa",
    "acbbabccbbbbbcbbaa",
    "acbbabcbbbbbbcbbaa",
    "acbbabbbbbbbbcbbaa",
    "acbbabbbbbbbbcbbaa",
    "aacbbabbbbbbcbbaaa",
    ".abbbaabbbbccbbaa.",
    ".aabbbbccccbbbaaa.",
    "..abbbbbbbbbbaaa..",
    "...aabbbbbbaaaa...",
    "....aaaaaaaaaa....",
    "......aaaaaa......",
];

/// One hole of the board's face, 20 x 20 (40 pixels): the face in the
/// corners, the lip shadowed at the top left and lit at the bottom
/// right, clear in the middle so the disc behind it shows.
#[rustfmt::skip]
pub const FACE: [&str; 20] = [
    "bbbbbbbaaaaaabbbbbbb",
    "bbbbbaa......aabbbbb",
    "bbbaa..........aabbb",
    "bbaa............aabb",
    "bba..............bbb",
    "ba................bb",
    "ba................bb",
    "a..................c",
    "a..................c",
    "a..................c",
    "a..................c",
    "a..................c",
    "a..................c",
    "ba................cb",
    "ba................cb",
    "bba..............cbb",
    "bbaa............ccbb",
    "bbbaa..........ccbbb",
    "bbbbbbb......ccbbbbb",
    "bbbbbbbccccccbbbbbbb",
];

/// Every sprite by name, for tests.
#[cfg(test)]
pub const ALL: [(&str, &[&str]); 2] = [("DISC", &DISC), ("FACE", &FACE)];
