//! The Skyfire art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Animated ones have two or more frames. Kept one row per line (no
//! rustfmt) so they read as pictures.
//!
//! The hi-bit look redraws them at twice the density, sprite by sprite,
//! as ramp art: [`hibit_field`] (ship, shots, bullets), [`hibit_cast`]
//! (enemies, pods, icons) and [`hibit_scene`] (station tiles, route and
//! bay icons, shards, pips).

pub mod hibit_cast;

pub mod hibit_field;
pub mod hibit_scene;

/// The boss: an armoured station core with a glass dome and gun pods.
#[rustfmt::skip]
pub const BOSS: [&str; 32] = [
    "................c..............................c................",
    "..............ccbcc..........................ccbcc..............",
    "..............cbbba..........................cbbba..............",
    "..............cbbba.........cccccccc.........cbbba..............",
    "..............cbbba.......ccbbbbbbbbcc.......cbbba..............",
    "............ccbbbbbcccccccbbbbccccbbbbcccccccbbbbbcc............",
    "...........cbbbbbbbbbbbbbbbbccaaaaccbbbbbbbbbbbbbbbbc...........",
    "..........cbbacbbbbbbbacbbccaaccaaaabbbbbacbbbbbbbacbc..........",
    ".........cbbbacbbbbbbbacbbcaccaaaaaaabbbbacbbbbbbbacbbc.........",
    "cccccccccbbbbacbbbbbbbacbcaacaaaaaaaaabbbacbbbbbbbacbbbccccccccc",
    "cbbbbbbbbbbbbacbbbbbbbacbcaaaaaaaaaaaabbbacbbbbbbbacbbbbbbbbbbba",
    "cbbbbbbbbbbbbacbbbbbbbacbcaaaaaaaaaaaabbbacbbbbbbbacbbbbbbbbbbba",
    "cbaaabbbbbbbbacbbbbbbbacbcaaaaaaaaaaaabbbacbbbbbbbacbbbbbbbaaaba",
    "cbbbbbbbbbbbbacbbbbbbbacbcaaaaaaaaaaaabbbacbbbbbbbacbbbbbbbbbbba",
    "cbbbbbbbbbbbbacbbbbbbbacbbcaaaaaaaaaabbbbacbbbbbbbacbbbbbbbbbbba",
    "cbaaabbbbbbbbacbbbbbbbacbbbbbbbbbbbbbbbbbacbbbbbbbacbbbbbbbaaaba",
    "cbbbbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbba",
    "cbbbbbbcccccccacccccccccaccccccccccccccacccccccccacccccccbbbbbba",
    "cbaaabbbbbbbbbacbbbbbbbbacbbbbbbbbbbbbbacbbbbbbbbacbbbbbbbbaaaba",
    "cbbbbbbbbbcbbbaccbbbbbcbacbbcbbbbbcbbbbacbbbbbcbbacbcbbbbbbbbbba",
    "cbbbbbbbbbbbbbacbbbbbbbbacbbbbbbbbbbbbbacbbbbbbbbacbbbbbbbbbbbba",
    "cbaaabbbbbbbbbacbbbbbbbbacbbbbbbbbbbbbbacbbbbbbbbacbbbbbbbbaaaba",
    "cbbbbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbba",
    "cbbbbbbcaaccccacccccccccaccccccccccccccacccccccccaccccaacbbbbbba",
    "cbbbbbba..cabbacbbbbbbbbacbbbbbbbbbbbbbacbbbbbbbbacbaa..cbbbbbba",
    "cabbbbaa....caaccbbbbbcbacbbcbbbbbcbbbbacbbbbbcbbaaa....cabbbbaa",
    "..cbba........aabbbbbbbbacbbbbbbbbbbbbbacbbbbbbbaa........cbba..",
    "..cbba..........caaaaaaaaaaabbbbbbbbaaaaaaaaaaaa..........cbba..",
    "..cbba......................cbbbbbba......................cbba..",
    "..cbba......................cabbbbaa......................cbba..",
    "..caaa........................cbba........................caaa..",
    "..............................caaa..............................",
];

/// A boss gun port, glowing (drawn at `PORTS`).
#[rustfmt::skip]
pub const PORT: [[&str; 2]; 2] = [
    [
        "cc",
        "bb",
    ],
    [
        "bb",
        "aa",
    ],
];

/// A burning hole in a damaged boss (drawn at `HOLES`).
#[rustfmt::skip]
pub const HOLE: [[&str; 4]; 2] = [
    [
        ".ac.",
        "aaab",
        ".ab.",
        "..a.",
    ],
    [
        ".ab.",
        "aaac",
        ".ac.",
        "..a.",
    ],
];

/// An item pod left by a fallen boss: an open cradle the item floats in,
/// with lights along its keel (`c`, in the colour of the item's quality).
#[rustfmt::skip]
pub const POD: [&str; 16] = [
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cb............ba",
    "cbb..........bba",
    "cbbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    ".bcbbcbbcbbcbba.",
    "..abbbbbbbbbba..",
    "...aaaaaaaaaa...",
    "......abba......",
];

/// A dock's exit beacon: a landing ring, its core blinking.
#[rustfmt::skip]
pub const BEACON: [[&str; 16]; 2] = [
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...ccaa...ba.",
        "cba..cbbbba..aba",
        "cb...cbbbba...ba",
        "cb...cbbbba...ba",
        "cba..cbbbba..aba",
        ".cb...ccaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
    [
        "................",
        ".....cbbbba.....",
        "...cbbaaaabba...",
        "..cba......aba..",
        ".cba........aba.",
        ".cb...aaaa...ba.",
        "cba..abbbba..aba",
        "cb...abbbba...ba",
        "cb...abbbba...ba",
        "cba..abbbba..aba",
        ".cb...aaaa...ba.",
        ".cba........aba.",
        "..cba......aba..",
        "...cbbaaaabba...",
        ".....abbbba.....",
        "................",
    ],
];

/// Where the boss's gun ports are, from its top-left.
pub const PORTS: [(i32, i32); 8] = [
    (12, 20),
    (19, 20),
    (42, 20),
    (49, 20),
    (3, 27),
    (59, 27),
    (30, 25),
    (32, 25),
];

/// Where a damaged boss burns, from its top-left: the first three
/// below two thirds of its health, the rest below one third.
pub const HOLES: [(i32, i32); 7] = [
    (10, 14),
    (44, 18),
    (24, 24),
    (52, 12),
    (16, 22),
    (36, 6),
    (5, 17),
];

/// The carrier boss: a long deck with a bridge and two launch bays.
#[rustfmt::skip]
pub const CARRIER: [&str; 28] = [
    "...............................ccccccccca...............................",
    "...............................cbbbbbbbba...............................",
    "...cccca....cccca..........cccccbbbbbbbbaccca..........cccca....cccca...",
    "...cbbba....cbbba..........cbbbaaaaaaaaaabbba..........cbbba....cbbba...",
    "...cbbba....cbbba..........cbbbbbbbbbbbbbbbba..........cbbba....cbbba...",
    "...cbbba....cbbba..........cbaabaabaabaabaaba..........cbbba....cbbba...",
    "cccaaaaaccccaaaaacca.......cbbbbbbbbbbbbbbbba.......cccaaaaaccccaaaaacca",
    "cbbbbbbbbbbbbbbbbbba.......cbbbbbbbbbbbbbbbba.......cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbba.......cbbbbbbbbbbbbbbbba.......cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbba..cccccaaaaaaaaaaaaaaaaaacccca..cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbcccccabbbbbbbbbbbbbbbbbbbbbbbbcccccabbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbcbbbbabcbbbbbcbbbbbcbbbbbcbbbbcbbbbabbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbcbbbbabbbbbbbbbbbbbbbbbbbbbbbbcbbbbabbbbbbbbbbbbbbbbba",
    "cbbbccccccccccccbbcbbbbabbbbbbbbbbbbbbbbbbbbbbbbcbbbbabbccccccccccccbbba",
    "cbbbaaaaaaaaaaaabbcbbbbaaaaaaaaaaaaaaaaaaaaaaaaaabbbbabbaaaaaaaaaaaabbba",
    "cbbbaaaaaaaaaaaabbcbbbbccccccccccccccccccccccccccbbbbabbaaaaaaaaaaaabbba",
    "cbbbaaaaaaaaaaaabbcbbbbabbbbbbbbbbbbbbbbbbbbbbbbcbbbbabbaaaaaaaaaaaabbba",
    "cbbbaaaaaaaaaaaabbcbbbbabbbbbbbbbbbbbbbbbbbbbbbbcbbbbabbaaaaaaaaaaaabbba",
    "cbbbaaaaaaaaaaaabbaaaaaababbbbbabbbbbabbbbbabbbbaaaaaabbaaaaaaaaaaaabbba",
    "cbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbbbbbbbbbba..cbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbba..aaaacccccccccccccccccccaaaaa..cbbbbbbbbbbbbbbbbbba",
    "aaaaaaaaaaaaaaaaaaaa......cbbbbbbbbbbbbbbbbbba......aaaaaaaaaaaaaaaaaaaa",
    "..........................cbbbbbbbbbbbbbbbbbba..........................",
    "..........................cbbbbbbbbbbbbbbbbbba..........................",
    "..........................aaaaaacccccccaaaaaaa..........................",
    "................................aaaaaaaa................................",
];

/// The lancer boss: a wide head over a long gun spine.
#[rustfmt::skip]
pub const LANCER: [&str; 40] = [
    "..............ccccccccccccccccccca..............",
    "..............cbbbbbbbbbbbbbbbbbba..............",
    "......cccccccccbbbbbbbbbbbbbbbbbbaccccccca......",
    "......cbbbbbbbaaaaaaaaaaaaaaaaaaaabbbbbbba......",
    "......cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba......",
    "......cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba......",
    "......cbbbbbcbbbbbbbbbbbbbbbbbbbbbbabbbbba......",
    "......cbbbbbbbcbbbbbbbbbbbbbbbbbbabbbbbbba......",
    "cccccccabbbbbbbbcbbbbbbbbbbbbbbabbbbbbbbccccccca",
    "cbbbbbbabbbbbbbbbbcbbbbbbbbbbabbbbbbbbbbcbbbbbba",
    "cbbbbbbabbbbbbbbbbbbcbbbbbbabbbbbbbbbbbbcbbbbbba",
    "cbaaaababbbbbbbbbbbbccccccccbbbbbbbbbbbbcbaaaaba",
    "cbbbbbbabbbbbbbbbbaaaaaaaaaaaabbbbbbbbbbcbbbbbba",
    "cbbbbbbabbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbbbbbba",
    "cbaaaababbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbaaaaba",
    "cbbbbbbabbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbbbbbba",
    "cbbbbbbabbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbbbbbba",
    "cbaaaabaaaaaaaaaacccccccccccccaaaaaaaaaacbaaaaba",
    "cbbbbbba.........cbbbbbbbbbbbba.........cbbbbbba",
    "cbbbbbba.........cbbbbbbbbbbbba.........cbbbbbba",
    "cbaaaaba.........cbbbbbbbbbbbba.........cbaaaaba",
    "cbbbbbba.........caaaaaaaaaaaaa.........cbbbbbba",
    "cbbbbbba.........ccccccccccccca.........cbbbbbba",
    "cbaaaaba.........cbbbbbbbbbbbba.........cbaaaaba",
    "cbbbbbba.........cbbbbbbbbbbbba.........cbbbbbba",
    "aaaaaaaa.........caaaaaaaaaaaaa.........aaaaaaaa",
    ".................ccccccccccccca.................",
    ".................cbbbbbbbbbbbba.................",
    ".................cbbbbbbbbbbbba.................",
    ".................caaaaaaaaaaaaa.................",
    ".................ccccccccccccca.................",
    ".................aacccccccccaaa.................",
    "...................cbbbbbbbba...................",
    "...................cbbbaabbba...................",
    "...................cbbbaabbba...................",
    "...................cbbbaabbba...................",
    "...................aaccaacaaa...................",
    ".....................cbaaba.....................",
    ".....................cbaaba.....................",
    ".....................aaaaaa.....................",
];

/// Where the carrier's gun ports and burning holes are, from its top-left.
pub const CARRIER_PORTS: [(i32, i32); 6] =
    [(9, 17), (61, 17), (28, 24), (35, 24), (42, 24), (35, 26)];
pub const CARRIER_HOLES: [(i32, i32); 7] = [
    (8, 9),
    (60, 9),
    (30, 12),
    (40, 18),
    (14, 20),
    (52, 20),
    (34, 4),
];

/// Where the lancer's gun ports and burning holes are, from its top-left.
pub const LANCER_PORTS: [(i32, i32); 6] =
    [(23, 37), (3, 16), (43, 16), (21, 12), (26, 12), (23, 33)];
pub const LANCER_HOLES: [(i32, i32); 7] = [
    (10, 4),
    (32, 8),
    (20, 22),
    (2, 18),
    (42, 10),
    (25, 26),
    (14, 13),
];

/// CORE II's collar: four armour plates arched over the dome, closed
/// and parted (drawn at `CORE_COLLAR_AT`).
#[rustfmt::skip]
pub const CORE_COLLAR: [[&str; 6]; 2] = [
    [
        "......cccccaccccca......",
        "......cbbbbacbbbba......",
        ".ccccaaaaaaaaaaaaacccca.",
        ".cbbba............cbbba.",
        ".aaaaa............aaaaa.",
        "........................",
    ],
    [
        "....ccccca....ccccca....",
        "....cbbbba....cbbbba....",
        "....aaaaaa....aaaaaa....",
        "cccca..............cccca",
        "cbbba..............cbbba",
        "aaaaa..............aaaaa",
    ],
];

/// The hot ring emitter under the parted collar, in fire colours.
#[rustfmt::skip]
pub const CORE_EMITTER: [&str; 2] = [
    "abbbbbbbba",
    "bccccccccb",
];

/// CARRIER II's twin barrels slung either side of the keel, up and
/// dropped (drawn at `CARRIER_BARRELS_AT`).
#[rustfmt::skip]
pub const CARRIER_BARRELS: [[&str; 6]; 2] = [
    [
        "ccccca....................ccccca",
        "cbbbba....................cbbbba",
        "cbbbba....................cbbbba",
        ".cbba......................cbba.",
        ".aaaa......................aaaa.",
        "................................",
    ],
    [
        "ccccca....................ccccca",
        "cbbbba....................cbbbba",
        "cbbbba....................cbbbba",
        ".cbba......................cbba.",
        ".cbba......................cbba.",
        ".aaaa......................aaaa.",
    ],
];

/// LANCER II's crown of three nozzles (the shoulders and the head),
/// closed and flared (drawn at `LANCER_CROWN_AT`).
#[rustfmt::skip]
pub const LANCER_CROWN: [[&str; 6]; 2] = [
    [
        "..ca...................ca...................ca..",
        "..ca...................ca...................ca..",
        ".cbba.................cbba.................cbba.",
        "cbbbba...............cbbbba...............cbbbba",
        "cbbbba...............cbbbba...............cbbbba",
        "aaaaaa...............aaaaaa...............aaaaaa",
    ],
    [
        "cb..ba...............cb..ba...............cb..ba",
        ".cbba.................cbba.................cbba.",
        ".cbba.................cbba.................cbba.",
        "cbbbba...............cbbbba...............cbbbba",
        "cbbbba...............cbbbba...............cbbbba",
        "aaaaaa...............aaaaaa...............aaaaaa",
    ],
];

/// Where each MK II part is drawn, from its boss's top-left.
pub const CORE_COLLAR_AT: (i32, i32) = (20, 0);
pub const CORE_EMITTER_AT: (i32, i32) = (27, 1);
pub const CARRIER_BARRELS_AT: (i32, i32) = (20, 22);
pub const LANCER_CROWN_AT: (i32, i32) = (0, 2);
