//! The Skyfire art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Animated ones have two or more frames. Station tiles are 8 x 8 rows of
//! the same letters in their stage's tile palette. Kept one row per line
//! (no rustfmt) so they read as pictures.

/// The fighter, nose up, level.
#[rustfmt::skip]
pub const SHIP: [&str; 16] = [
    ".......cb.......",
    ".......cb.......",
    "......ccbb......",
    "......caab......",
    "......caab......",
    ".c....cbab....b.",
    ".c...ccbbbb...b.",
    ".cb..cbbbbbb..bb",
    ".cb.cbbaabbbb.bb",
    ".cbcbbbaabbbbbbb",
    "cbbbbcbbbbbbbbba",
    "cbaabbbbbbbaabba",
    ".ab.abbbbbba.ba.",
    "....cbbaabba....",
    "....caa..aaa....",
    ".....a....a.....",
];

/// The fighter banking left and right.
#[rustfmt::skip]
pub const SHIP_BANK: [[&str; 16]; 2] = [
    [
        "......cb........",
        "......cb........",
        ".....ccbb.......",
        ".....caab.......",
        ".....caab.......",
        "..c..cbab.....b.",
        "..c.ccbbbb....b.",
        "..cbcbbbbbb...bb",
        "..cbbbaabbbb..bb",
        "..cbbbaabbbbbbbb",
        ".cbbcbbbbbbbbbba",
        ".caabbbbbbbaabba",
        "..a.abbbbbba.ba.",
        "...cbbaabba.....",
        "...caa..aaa.....",
        "....a....a......",
    ],
    [
        "........cb......",
        "........cb......",
        ".......cbbb.....",
        ".......caab.....",
        ".......caab.....",
        ".c.....cabb..c..",
        ".c....cbbbbb.c..",
        "cb...cbbbbbbbb..",
        "cb..cbbbaabbbb..",
        "cbbbbbbbaabbbb..",
        "abbbbbbbbbbbbbb.",
        "abbaabbbbbbbaab.",
        ".ab.abbbbbba.a..",
        ".....abbaabbb...",
        ".....aaa..aab...",
        "......a....a....",
    ],
];

/// The engine flames under the fighter (two frames).
#[rustfmt::skip]
pub const FLAME: [[&str; 4]; 2] = [
    [
        "....bcb..bcb....",
        "....aba..aba....",
        ".....a....a.....",
        "................",
    ],
    [
        "....bcb..bcb....",
        "....bcb..bcb....",
        "....aba..aba....",
        ".....a....a.....",
    ],
];

/// A dart: an arrowhead drone diving nose down (fins beat).
#[rustfmt::skip]
pub const DART: [[&str; 12]; 2] = [
    [
        "cc..........cc",
        "cbc........cba",
        ".cbc......cba.",
        ".cbbc.cc.cbba.",
        "..cbbcbbcbba..",
        "..cbbbaabbba..",
        "...cbaccaba...",
        "...cbbbbbba...",
        "....cbbbba....",
        "....cbbbba....",
        ".....cbba.....",
        "......ca......",
    ],
    [
        "..............",
        "cc..........cc",
        "cbcc......ccba",
        ".cbbc.cc.cbba.",
        "..cbbcbbcbba..",
        "..cbbbaabbba..",
        "...cbaaaaba...",
        "...cbbbbbba...",
        "....cbbbba....",
        "....cbbbba....",
        ".....cbba.....",
        "......ca......",
    ],
];

/// A sweeper: a spinning disc craft (its rim lights run).
#[rustfmt::skip]
pub const SWEEPER: [[&str; 12]; 2] = [
    [
        "..............",
        ".....cccc.....",
        "....cbbbbc....",
        "...cbaaabbc...",
        "..cbbbbbbbbc..",
        ".cbbbbbbbbbbc.",
        "cbabcbabcbabcb",
        "cbbbbbbbbbbbba",
        ".cbbbbbbbbbba.",
        "..caaaaaaaaa..",
        "..............",
        "..............",
    ],
    [
        "..............",
        ".....cccc.....",
        "....cbbbbc....",
        "...cbaaabbc...",
        "..cbbbbbbbbc..",
        ".cbbbbbbbbbbc.",
        "abcbabcbabcbab",
        "cbbbbbbbbbbbba",
        ".cbbbbbbbbbba.",
        "..caaaaaaaaa..",
        "..............",
        "..............",
    ],
];

/// A gunship: a heavy armoured craft, its gun ports glowing.
#[rustfmt::skip]
pub const GUNSHIP: [[&str; 20]; 2] = [
    [
        "....cbb..............cbb....",
        "...cbbba.....cb.....cbbba...",
        "...cabba....cbba....cabba...",
        "...cbbba..ccbbbbba..cbbba...",
        "..ccbbbbccbbbbbbbbbbcbbbba..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbaaaaaabbbbbbbbbbaaaaaabba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbcbbcbbcbbbaaaaabbcbbcbbcba",
        "cbabbabbabbaccccbabbabbabbba",
        ".cbbbbbbbbbacbbbbabbbbbbbba.",
        ".caabbbbbbbacbbbbabbbbbaaba.",
        "..cba.cbbbbbaaaaaabbbba.aba.",
        "..cba..cbbbbbbbbbbbbba..aba.",
        "..cba...cbbbbaabbbbba...aba.",
        "..cba....cbbbaabbbba....aba.",
        "...a......cbbbbbbba......a..",
        "...........cbbbbba..........",
        "............cbaba...........",
        ".............a.a............",
    ],
    [
        "....cbb..............cbb....",
        "...cbbba.....cb.....cbbba...",
        "...cabba....cbba....cabba...",
        "...cbbba..ccbbbbba..cbbba...",
        "..ccbbbbccbbbbbbbbbbcbbbba..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbaaaaaabbbbbbbbbbaaaaaabba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbbbbbbbbbbaaaaabbbbbbbbbba",
        "cbabbabbabbacbbbbabbabbabbba",
        ".cbbbbbbbbbacbccbabbbbbbbba.",
        ".caabbbbbbbacbbbbabbbbbaaba.",
        "..cba.cbbbbbaaaaaabbbba.aba.",
        "..cba..cbbbbbbbbbbbbba..aba.",
        "..cba...cbbbbaabbbbba...aba.",
        "..cba....cbbbaabbbba....aba.",
        "...a......cbbbbbbba......a..",
        "...........cbbbbba..........",
        "............cbaba...........",
        ".............a.a............",
    ],
];

/// A turret: a gun emplacement built into the hull, its core pulsing.
#[rustfmt::skip]
pub const TURRET: [[&str; 16]; 2] = [
    [
        "......aaaa......",
        "....aaaaaaaa....",
        "..aaacccccbaaa..",
        "..aacccbbcbbaa..",
        ".aaccbbbbbbbbaa.",
        ".accbbaaaabbbba.",
        "aaccbaccccabbbaa",
        "aacbbaccccabbaaa",
        "aacbbaccccabbaaa",
        "aaccbaccccabaaaa",
        ".abbbbaaaabbaaa.",
        ".aabbbbbbbbaaaa.",
        "..aabbbbbaaaaa..",
        "..aaabbaaaaaaa..",
        "....aaaaaaaa....",
        "......aaaa......",
    ],
    [
        "......aaaa......",
        "....aaaaaaaa....",
        "..aaacccccbaaa..",
        "..aacccbbcbbaa..",
        ".aaccbbbbbbbbaa.",
        ".accbbaaaabbbba.",
        "aaccbaccccabbbaa",
        "aacbbacbbcabbaaa",
        "aacbbacbbcabbaaa",
        "aaccbaccccabaaaa",
        ".abbbbaaaabbaaa.",
        ".aabbbbbbbbaaaa.",
        "..aabbbbbaaaaa..",
        "..aaabbaaaaaaa..",
        "....aaaaaaaa....",
        "......aaaa......",
    ],
];

/// The P item (a wider shot), its outline pulsing.
#[rustfmt::skip]
pub const ITEM_SPREAD: [[&str; 12]; 2] = [
    [
        "..aaaaaaaa..",
        ".abbbbbbbba.",
        "abbccccbbbba",
        "abbcaaacbbba",
        "abbcabbcabba",
        "abbccccbabba",
        "abbcaaaabbba",
        "abbcabbbbbba",
        "abbcabbbbbba",
        "abbbabbbbbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccc..",
        ".cbbbbbbbbc.",
        "cbbccccbbbbc",
        "cbbcaaacbbbc",
        "cbbcabbcabbc",
        "cbbccccbabbc",
        "cbbcaaaabbbc",
        "cbbcabbbbbbc",
        "cbbcabbbbbbc",
        "cbbbabbbbbbc",
        ".cbbbbbbbbc.",
        "..cccccccc..",
    ],
];

/// The S item (a shield).
#[rustfmt::skip]
pub const ITEM_SHIELD: [[&str; 12]; 2] = [
    [
        "..aaaaaaaa..",
        ".abbbbbbbba.",
        "abbbcccbbbba",
        "abbcbaacbbba",
        "abbcabbbabba",
        "abbbcccbbbba",
        "abbbbaacbbba",
        "abbcbbbcabba",
        "abbbcccbabba",
        "abbbbaaabbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccc..",
        ".cbbbbbbbbc.",
        "cbbbcccbbbbc",
        "cbbcbaacbbbc",
        "cbbcabbbabbc",
        "cbbbcccbbbbc",
        "cbbbbaacbbbc",
        "cbbcbbbcabbc",
        "cbbbcccbabbc",
        "cbbbbaaabbbc",
        ".cbbbbbbbbc.",
        "..cccccccc..",
    ],
];

/// The B item (one more bomb).
#[rustfmt::skip]
pub const ITEM_BOMB: [[&str; 12]; 2] = [
    [
        "..aaaaaaaa..",
        ".abbbbbbbba.",
        "abbccccbbbba",
        "abbcaaacbbba",
        "abbcabbcabba",
        "abbccccbabba",
        "abbcaaacbbba",
        "abbcabbcabba",
        "abbccccbabba",
        "abbbaaaabbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccc..",
        ".cbbbbbbbbc.",
        "cbbccccbbbbc",
        "cbbcaaacbbbc",
        "cbbcabbcabbc",
        "cbbccccbabbc",
        "cbbcaaacbbbc",
        "cbbcabbcabbc",
        "cbbccccbabbc",
        "cbbbaaaabbbc",
        ".cbbbbbbbbc.",
        "..cccccccc..",
    ],
];

/// An enemy bullet: a round glowing pellet (two frames).
#[rustfmt::skip]
pub const PELLET: [[&str; 6]; 2] = [
    [
        ".aaaa.",
        "abbbba",
        "abccba",
        "abccba",
        "abbbba",
        ".aaaa.",
    ],
    [
        ".aaaa.",
        "acccca",
        "acccca",
        "acccca",
        "acccca",
        ".aaaa.",
    ],
];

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

/// A ship left, for the LIVES box.
#[rustfmt::skip]
pub const LIFE_ICON: [&str; 7] = [
    "...c...",
    "..cab..",
    "..cab..",
    ".cbbbb.",
    "cbbbbba",
    "ab.b.ba",
    "...a...",
];

/// A bomb left, for the BOMB button.
#[rustfmt::skip]
pub const BOMB_ICON: [&str; 7] = [
    "....ca.",
    "...a...",
    ".cbbba.",
    "cbcbbba",
    "cbbbbba",
    "cbbbbaa",
    ".aaaaa.",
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

/// The item icons (on their pods, in the CARGO box and the build lists).
/// A power cell with a spark down it.
#[rustfmt::skip]
pub const ICON_FUSION: [&str; 12] = [
    "....cccc....",
    "...cbbbba...",
    "..cbbbbbba..",
    "..cbbcbbba..",
    "..cbccbbba..",
    "..cbbccbba..",
    "..cbbbccba..",
    "..cbbcbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "...abbbba...",
    "....aaaa....",
];

/// A loop of cooling pipe.
#[rustfmt::skip]
pub const ICON_COOLANT: [&str; 12] = [
    "...cccccc...",
    "..cbbbbbba..",
    ".cba....aba.",
    "cba......aba",
    "cb........ba",
    "cb........ba",
    "cb........ba",
    "cb........ba",
    "cbc......aba",
    ".cbc....aba.",
    "..abbbbbba..",
    "...aaaaaa...",
];

/// One big round-nosed slug.
#[rustfmt::skip]
pub const ICON_HEAVY: [&str; 12] = [
    ".....cc.....",
    "....cbba....",
    "...cbbbba...",
    "...cbbbba...",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..cbbbbbba..",
    "..aaaaaaaa..",
    "..cbbbbbba..",
    "..aaaaaaaa..",
];

/// Three thin needles.
#[rustfmt::skip]
pub const ICON_NEEDLE: [&str; 12] = [
    "..c...c...c.",
    "..c...c...c.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".cb..cb..cb.",
    ".ab..ab..ab.",
    ".ab..ab..ab.",
    ".aa..aa..aa.",
    "............",
];

/// A shell bursting into shards.
#[rustfmt::skip]
pub const ICON_SHATTER: [&str; 12] = [
    "c....c....c.",
    ".c...c...c..",
    "..c..b..c...",
    "............",
    "....cbba....",
    "...cbbbba...",
    "cb.cbbbba.ba",
    "...cbbbba...",
    "....abba....",
    "............",
    "..a..b..a...",
    ".a...a...a..",
];

/// A guidance chip with a target eye.
#[rustfmt::skip]
pub const ICON_SEEKER: [&str; 12] = [
    "..b..b..b...",
    ".cccccccccb.",
    ".cbbbbbbbba.",
    "bcbbcccbbbab",
    ".cbcbaacbba.",
    "bcbcaaacbbab",
    ".cbcbaacbba.",
    "bcbbcccbbbab",
    ".cbbbbbbbba.",
    ".abbbbbbbba.",
    ".aaaaaaaaaa.",
    "..b..b..b...",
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

/// Hull edges, raised: a lit lip on top...
#[rustfmt::skip]
pub const TILE_TOP: Tile = [
    "cccccccc",
    "bbbbbbbb",
    "aaaaaaaa",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];
/// ...and the shaded side wall below.
#[rustfmt::skip]
pub const TILE_BOTTOM: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "cccccccc",
    "abbbabbb",
    "abbbabbb",
    "aaaaaaaa",
    "aaaaaaaa",
];
#[rustfmt::skip]
pub const TILE_LEFT: Tile = [
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
];
#[rustfmt::skip]
pub const TILE_RIGHT: Tile = [
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
];
#[rustfmt::skip]
pub const TILE_TOP_LEFT: Tile = [
    "cccccccc",
    "cbbbbbbb",
    "cbaaaaaa",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
];
#[rustfmt::skip]
pub const TILE_TOP_RIGHT: Tile = [
    "cccccccb",
    "bbbbbbaa",
    "aaaaaaaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
];
#[rustfmt::skip]
pub const TILE_BOTTOM_LEFT: Tile = [
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cccccccc",
    "cabbabbb",
    "cabbabbb",
    "caaaaaaa",
    "aaaaaaaa",
];
#[rustfmt::skip]
pub const TILE_BOTTOM_RIGHT: Tile = [
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "cccccaaa",
    "abbbabaa",
    "abbbabaa",
    "aaaaaaaa",
    "aaaaaaaa",
];
/// The quarters of a 16 px hull panel: seams and a rivet each.
#[rustfmt::skip]
pub const TILE_PANEL_TL: Tile = [
    "aaaaaaaa",
    "accccccc",
    "acbbbbbb",
    "acbcbbbb",
    "acbbabbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
];
#[rustfmt::skip]
pub const TILE_PANEL_TR: Tile = [
    "aaaaaaaa",
    "cccccccb",
    "bbbbbbbb",
    "bbbbcbbb",
    "bbbbbabb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];
#[rustfmt::skip]
pub const TILE_PANEL_BL: Tile = [
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "abbbbbbb",
];
#[rustfmt::skip]
pub const TILE_PANEL_BR: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];
/// A strip of lit windows (glow palette).
#[rustfmt::skip]
pub const TILE_WINDOW: Tile = [
    "aaaaaaaa",
    "bbbbbbbb",
    "bccbbccb",
    "bccbbccb",
    "bcbbbcbb",
    "bbbbbbbb",
    "aaaaaaaa",
    "aaaaaaaa",
];
#[rustfmt::skip]
pub const TILE_VENT: Tile = [
    "bbbbbbbb",
    "baaaaaac",
    "bbbbbbbc",
    "baaaaaac",
    "bbbbbbbc",
    "baaaaaac",
    "bccccccc",
    "bbbbbbbb",
];
#[rustfmt::skip]
pub const TILE_HATCH: Tile = [
    "bbbbbbbb",
    "bbaaaabb",
    "babbbbcb",
    "bababbcb",
    "babbabcb",
    "babbbbcb",
    "bbccccbb",
    "bbbbbbbb",
];
/// A floor grate; space shows through.
#[rustfmt::skip]
pub const TILE_GRATE: Tile = [
    "cccccccc",
    "b..b..b.",
    "a..a..a.",
    "cccccccc",
    "b..b..b.",
    "a..a..a.",
    "cccccccc",
    "aaaaaaaa",
];
/// The outpost's radar dish.
#[rustfmt::skip]
pub const TILE_DISH: Tile = [
    "bbccccbb",
    "bccbbbab",
    "bcbbbbab",
    "bcbbcbab",
    "bcbbbbab",
    "bbbbbaab",
    "bbaaaabb",
    "bbbbbbbb",
];
/// The refinery's tank top (glow palette).
#[rustfmt::skip]
pub const TILE_TANK: Tile = [
    "abccccba",
    "bcbbbbab",
    "cbaaaabb",
    "cbbbbbba",
    "cbaaaabb",
    "cbbbbbba",
    "bbbbbbab",
    "abaaaaba",
];
/// The fortress's glowing core vent (glow palette).
#[rustfmt::skip]
pub const TILE_CORE: Tile = [
    "aaaaaaaa",
    "abbbbbba",
    "abccccba",
    "abcbbcba",
    "abcbbcba",
    "abccccba",
    "abbbbbba",
    "aaaaaaaa",
];
/// A lattice girder out over space.
#[rustfmt::skip]
pub const TILE_GIRDER: Tile = [
    "cccccccc",
    ".b....b.",
    "..b..b..",
    "...bb...",
    "...bb...",
    "..b..b..",
    ".b....b.",
    "aaaaaaaa",
];
/// A docking clamp at the end of a girder.
#[rustfmt::skip]
pub const TILE_DOCK: Tile = [
    "..cccc..",
    ".cbbbba.",
    "cbbaabba",
    "cba..aba",
    "cba..aba",
    "cbbaabba",
    ".abbbba.",
    "..aaaa..",
];
#[rustfmt::skip]
pub const TILE_PIPE: Tile = [
    "..cbba..",
    "..cbba..",
    "..cbba..",
    ".ccbbaa.",
    ".abbbaa.",
    "..cbba..",
    "..cbba..",
    "..cbba..",
];
#[rustfmt::skip]
pub const TILE_MAST: Tile = [
    "...cb...",
    "...ca...",
    "..cbba..",
    "...ca...",
    "...cb...",
    "...ca...",
    "..cbba..",
    "...ca...",
];
/// A beacon on a mast (glow palette, blinks).
#[rustfmt::skip]
pub const TILE_BEACON: Tile = [
    "........",
    "...cc...",
    "..cccc..",
    "..cccc..",
    "...cc...",
    "...bb...",
    "...ab...",
    "...ab...",
];

/// An 8 x 8 station tile.
pub type Tile = [&'static str; 8];
