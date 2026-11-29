//! The Minesweeper art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), lit from the top left. A part in other colours
//! is a second sprite on top (the mine's fuse and spark, the flag's
//! cloth on its pole). Kept one row per line (no rustfmt) so they read as
//! pictures.

/// A mine with its fuse fits in this square (art pixels); drawn at
/// scale 1 on small cells and 2 on big ones.
pub const MINE_BOX: i32 = 14;
/// Where the shell, the fuse and the spark go in the mine's box.
pub const SHELL_AT: (i32, i32) = (0, 2);
pub const FUSE_AT: (i32, i32) = (9, 0);
pub const SPARK_AT: (i32, i32) = (11, 0);

/// The mine's shell: a spiked ball with a glint on its upper left.
#[rustfmt::skip]
pub const SHELL: [&str; 12] = [
    ".....aa.....",
    ".a..aaaa....",
    "..aaccbbaa..",
    "..acccbbba..",
    ".aacbbbbbaa.",
    "aaabbbbbbaaa",
    "aaabbbbbbaaa",
    ".aabbbbbbaa.",
    "..abbbbbaa..",
    "..aabbbaaa..",
    ".a..aaaa..a.",
    ".....aa.....",
];

/// The fuse curling up from the shell.
#[rustfmt::skip]
pub const FUSE: [&str; 4] = [
    "....",
    "..c.",
    ".b..",
    "a...",
];

/// The spark on the fuse's end, two frames.
#[rustfmt::skip]
pub const SPARK: [[&str; 3]; 2] = [
    [
        ".b.",
        "bcb",
        ".a.",
    ],
    [
        "a.a",
        ".c.",
        "a.a",
    ],
];

/// A flag fits in this square (art pixels), like the mine.
pub const FLAG_BOX: i32 = 12;

/// The flag's pole on its foot.
#[rustfmt::skip]
pub const POLE: [&str; 12] = [
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "...cb.......",
    "..abba......",
    ".abbbbba....",
    "aaaaaaaaa...",
];

/// The flag's cloth, two frames of a wave (same box as the pole).
#[rustfmt::skip]
pub const CLOTH: [[&str; 12]; 2] = [
    [
        ".....ccc....",
        ".....cbbbb..",
        ".....cbbbbbb",
        ".....bbbbbba",
        ".....bbbaaa.",
        ".....aa.....",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
    [
        ".....cc.....",
        ".....cbbb...",
        ".....cbbbbbc",
        ".....bbbbbba",
        ".....bbbbaa.",
        ".....baa....",
        ".....a......",
        "............",
        "............",
        "............",
        "............",
        "............",
    ],
];

/// The cross over a flag that turned out wrong.
#[rustfmt::skip]
pub const CROSS: [&str; 10] = [
    "aaa....aaa",
    "acba..abba",
    "aabbaabbaa",
    ".aabbbbaa.",
    "..aabbaa..",
    "..aabbaa..",
    ".aabbbbaa.",
    "aabbaabbaa",
    "abba..abba",
    "aaa....aaa",
];

/// The clock on the TIME panel.
#[rustfmt::skip]
pub const CLOCK: [&str; 10] = [
    "..aaaaaa..",
    ".acccbbba.",
    "acccbabbba",
    "accbbabbba",
    "acbbbabbba",
    "abbbbaaaba",
    "abbbbbbbba",
    "abbbbbbbba",
    ".abbbbbba.",
    "..aaaaaa..",
];

/// The backdrop is a plate of this many pixels a square, a stud on each.
pub const PLATE: i32 = 16;

/// A stud on the backdrop plate.
#[rustfmt::skip]
pub const STUD: [&str; 4] = [
    ".cc.",
    "cbba",
    "cbba",
    ".aa.",
];
