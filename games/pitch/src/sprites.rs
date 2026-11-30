//! The Pitch art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), lit from the top left. A player's uniform
//! uses his team's kit (`a` outline, `b` jersey, `c` trim); faces and
//! hands are drawn on top in a skin palette, and the bat and the
//! pitcher's throwing arm are drawn as moving pieces, so the big
//! figures need few frames. Kept one row per line (no rustfmt) so they
//! read as pictures.

/// The batter seen from the mound, facing left to the plate: helmet,
/// jersey, belt, pants, socks, shoes. Drawn at scale 2; the hands and
/// bat follow the swing (`game::draw::bat_pose`).
#[rustfmt::skip]
pub const BATTER: [&str; 36] = [
    "........aaaa........",
    ".......acccca.......",
    "......acccccca......",
    ".....aacccccccaa....",
    "....aaaaaaaaaaaa....",
    "......abbbbbba......",
    "......abbbbbba......",
    "......abbbbbba......",
    ".......abbbba.......",
    "......abbbbbbaa.....",
    ".....abbbbbbbbbaa...",
    "....abbbbbbbbbbbba..",
    "....abbcbbbbbbbbba..",
    "....abbcbbbbbbbbba..",
    "....abbbbbbbbbbbba..",
    ".....abbbbbbbbbba...",
    ".....abbbbbbbbbba...",
    ".....abbbbbbbbbba...",
    ".....acccccccccca...",
    ".....abbbbbbbbbba...",
    ".....abbbbbbbbbba...",
    "....abbbbbaabbbbba..",
    "....abbbba..abbbba..",
    "...abbbba....abbbba.",
    "...abbbba....abbbba.",
    "...abbba......abbba.",
    "...abbba......abbba.",
    "..abbbba......abbba.",
    "..abbba.......abbba.",
    "..acccca......accca.",
    "..acccca......accca.",
    "..acccca......accca.",
    "..acccca......accca.",
    ".aaaaaa......aaaaaa.",
    "aaaaaaa......aaaaaaa",
    "aaaaaa........aaaaaa",
];

/// Where the batter's face goes on [`BATTER`] (art pixels).
pub const BATTER_FACE: (i32, i32) = (7, 5);

/// A face looking left (skin palette), 6 x 4.
#[rustfmt::skip]
pub const FACE_LEFT: [&str; 4] = [
    "bbbbbc",
    "abbbbb",
    "bbbbbb",
    ".bbbb.",
];

/// The pitcher from behind: cap, the back of his head, the number on
/// his back, belt, legs apart. Drawn at scale 3; his throwing arm is
/// drawn over it from [`PITCHER_SHOULDER`].
#[rustfmt::skip]
pub const PITCHER: [&str; 28] = [
    ".......aaaaaa.......",
    "......acccccca......",
    "......acccccca......",
    ".....aaaaaaaaaa.....",
    "......aaaaaaaa......",
    ".......abbbba.......",
    "....aaabbbbbbaaa....",
    "...abbbbbbbbbbbba...",
    "..abbbbbbbbbbbbbba..",
    "..abbbbccccccbbbba..",
    "..abbbbcbbbbcbbbba..",
    "..abbbbcbbbbcbbbba..",
    "..abbbbccccccbbbba..",
    "...abbbbbbbbbbbba...",
    "...abbbbbbbbbbbba...",
    "...accccccccccccca..",
    "...abbbbbbbbbbbba...",
    "...abbbbbaabbbbba...",
    "...abbbba..abbbba...",
    "..abbbba....abbbba..",
    "..abbbba....abbbba..",
    "..abbba......abbba..",
    "..abbba......abbba..",
    "..acca........acca..",
    "..acca........acca..",
    "..acca........acca..",
    ".aaaaa........aaaaa.",
    "aaaaaa........aaaaaa",
];

/// The pitcher's throwing shoulder and glove hand on [`PITCHER`].
pub const PITCHER_SHOULDER: (i32, i32) = (15, 8);
pub const PITCHER_GLOVE: (i32, i32) = (3, 11);

/// The catcher crouched behind the plate, facing us: cap, mask, chest
/// protector in trim, knees out. Scale 2; the mitt is drawn on top.
#[rustfmt::skip]
pub const CATCHER: [&str; 16] = [
    ".....aaaaaa.....",
    "....acccccca....",
    "....aacacaca....",
    "....acacacaa....",
    ".....aaaaaa.....",
    "...aabbbbbbaa...",
    "..abcccccccccba.",
    "..abcccccccccba.",
    ".aabcccccccccbaa",
    ".abbacccccccabba",
    ".abba.accca.abba",
    "abbba.......abbb",
    "abbbba.....abbba",
    "aacca.......acca",
    "aaaaa.......aaaa",
    ".aaa.........aa.",
];

/// The umpire behind the catcher, in dark blue with a grey chest
/// protector and mask. Scale 2.
#[rustfmt::skip]
pub const UMPIRE: [&str; 22] = [
    "....aaaaaa....",
    "...abbbbbba...",
    "..aaaaaaaaaa..",
    "....acacaca...",
    "....acacaca...",
    ".....aaaaa....",
    "..aabbbbbbbaa.",
    ".abccccccccba.",
    ".abccccccccba.",
    ".abccccccccba.",
    ".abccccccccba.",
    ".abbbbbbbbbba.",
    "..abbbbbbbba..",
    "..abbbbbbbba..",
    "..abbbaabbba..",
    "..abbba.abbba.",
    "..abbba..abba.",
    "..abba...abba.",
    "..abba...abba.",
    "..abba...abba.",
    ".aaaa...aaaa..",
    ".aaaa...aaaa..",
];

/// A player seen from above in the field view, two frames of running
/// (legs apart and together). Cap in trim, jersey, shadowed outline.
#[rustfmt::skip]
pub const PLAYER: [[&str; 8]; 2] = [
    [
        ".acca.",
        "acccca",
        ".abba.",
        "abbbba",
        "abbbba",
        ".abba.",
        ".a..a.",
        "aa..aa",
    ],
    [
        ".acca.",
        "acccca",
        ".abba.",
        "abbbba",
        "abbbba",
        ".abba.",
        "..aa..",
        "..aa..",
    ],
];

/// A base bag, seen from above.
#[rustfmt::skip]
pub const BAG: [&str; 4] = [
    ".cc.",
    "cccc",
    "cccb",
    ".bb.",
];
