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

/// A gun pod: a diamond (the item pods are round) in its family's
/// colours, its outline pulsing; its letter is drawn on top
/// ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const GUN_POD: [[&str; 12]; 2] = [
    [
        ".....aa.....",
        "....acba....",
        "...acbbba...",
        "..acbbbbba..",
        ".acbbbbbbba.",
        "acbbbbbbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..abbbbbba..",
        "...abbbba...",
        "....abba....",
        ".....aa.....",
    ],
    [
        ".....cc.....",
        "....ccbc....",
        "...ccbbbc...",
        "..ccbbbbbc..",
        ".ccbbbbbbbc.",
        "ccbbbbbbbbbc",
        "cbbbbbbbbbbc",
        ".cbbbbbbbbc.",
        "..cbbbbbbc..",
        "...cbbbbc...",
        "....cbbc....",
        ".....cc.....",
    ],
];

/// The pods' letters, the font's 5 x 7 capitals: F, R and H (in
/// `Family::ALL` order), then S and B. Drawn white with a black keyline
/// at `LETTER_AT` on the pod, they are the pod's main shape.
#[rustfmt::skip]
pub const POD_LETTERS: [[&str; 7]; 5] = [
    ["ccccc", "c....", "c....", "cccc.", "c....", "c....", "c...."],
    ["cccc.", "c...c", "c...c", "cccc.", "c.c..", "c..c.", "c...c"],
    ["c...c", "c...c", "c...c", "ccccc", "c...c", "c...c", "c...c"],
    [".cccc", "c....", "c....", ".ccc.", "....c", "....c", "cccc."],
    ["cccc.", "c...c", "c...c", "cccc.", "c...c", "c...c", "cccc."],
];
/// The S and B letters' places in `POD_LETTERS`.
pub const LETTER_S: usize = 3;
pub const LETTER_B: usize = 4;
/// A letter's top left on its pod: rows 3 to 9, columns 3 to 7 of the
/// 12 x 12 pod; its keyline (one more each side) inside the round pod,
/// on the diamond's rim at its corners.
pub const LETTER_AT: (i32, i32) = (3, 3);

/// The S and B items' round pod (the gun pods are diamonds), its outline
/// pulsing; its letter is drawn on top ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const ITEM_POD: [[&str; 12]; 2] = [
    [
        "..aaaaaaaa..",
        ".acccccbbba.",
        "acbbbbbbbbba",
        "acbbbbbbbbba",
        "acbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccc..",
        ".cbbbbbbbbc.",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
        "cbbbbbbbbbbc",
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

/// A HOUND dart flying up: a chevron head on a 2 px stem, as tall as
/// its hit box and centred on it (the head is drawing only). Flipped top
/// to bottom it flies down.
#[rustfmt::skip]
pub const HOUND_UP: [&str; 8] = [
    ".cc.",
    "cbba",
    "b..a",
    ".ba.",
    ".ba.",
    ".ba.",
    ".ba.",
    ".aa.",
];

/// A HOUND dart flying up and right (flipped for the other diagonals).
#[rustfmt::skip]
pub const HOUND_SLANT: [&str; 6] = [
    "..cccc",
    "...bca",
    "..bb.a",
    ".bba.a",
    "bba...",
    "ba....",
];

/// A HOUND dart flying right (flipped, it flies left).
#[rustfmt::skip]
pub const HOUND_SIDE: [&str; 4] = [
    ".....cc.",
    "bbbbb.bc",
    "aaaaa.ba",
    ".....aa.",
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

/// A cargo freighter: a slow box of containers, its running lights blinking.
#[rustfmt::skip]
pub const FREIGHTER: [[&str; 20]; 2] = [
    [
        "....cbbba..............cbbba....",
        "....cbaba..............cbaba....",
        "....cbbba....cbbbba....cbbba....",
        "..cccbbbbcccccbbbbbccccbbbbaa...",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..abbcbbbbbbbbbbbbbbbbbbbcbbba..",
        "....abbbbbbbbbbbbbbbbbbbbbba....",
        ".........abbbbbccbbbbba.........",
        "...........abbcccbbba...........",
        ".............aabbaa.............",
    ],
    [
        "....cbbba..............cbbba....",
        "....cbaba..............cbaba....",
        "....cbbba....cbbbba....cbbba....",
        "..cccbbbbcccccbbbbbccccbbbbaa...",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
        "cbbccccccbbccccccbbccccccbbbbbba",
        "cbbcbbbbabbcbbbbabbcbbbbabbbbbba",
        "cbbaaaaaabbaaaaaabbaaaaaabbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..abbabbbbbbbbbbbbbbbbbbbabbba..",
        "....abbbbbbbbbbbbbbbbbbbbbba....",
        ".........abbbbbccbbbbba.........",
        "...........abbbbbbbba...........",
        ".............aabbaa.............",
    ],
];

/// An escort drone: a small round craft with a lit eye.
#[rustfmt::skip]
pub const DRONE: [&str; 8] = [
    "..cbba..",
    ".cbbbba.",
    "cbbccbba",
    "cbcaacba",
    "cbbccbba",
    ".abbbba.",
    "..a..a..",
    ".a....a.",
];

/// The decoy: a hollow outline of the fighter.
#[rustfmt::skip]
pub const DECOY: [&str; 10] = [
    "....cb....",
    "...c..a...",
    "...c..a...",
    "..c....a..",
    "cc......bb",
    "c..cbba..a",
    "..c....a..",
    "...c..a...",
    "..c.aa.a..",
    "..........",
];

/// A bit of scrap: a twisted plate, its glint moving.
#[rustfmt::skip]
pub const SCRAP: [[&str; 6]; 2] = [
    [
        "..cb..",
        ".cbba.",
        "cbbcba",
        ".abba.",
        "..ba..",
        "...a..",
    ],
    [
        "..cc..",
        ".cbba.",
        "cbbbba",
        ".abca.",
        "..ba..",
        "...a..",
    ],
];

/// A shield held, for the status row.
#[rustfmt::skip]
pub const SHIELD_ICON: [&str; 7] = [
    "ccccccb",
    "cbbbbba",
    "cbcbbba",
    "cbbbbba",
    ".cbbba.",
    "..cba..",
    "...a...",
];

/// Rings spreading out.
#[rustfmt::skip]
pub const ICON_PULSE: [&str; 12] = [
    "...cccccc...",
    "..cb....ba..",
    ".cb.cccc.ba.",
    "cb.cb..ba.ba",
    "c.cb.cc.ba.a",
    "c.c.cbba.a.a",
    "c.c.cbba.a.a",
    "c.ca.aa.aa.a",
    "cb.ca..aa.ba",
    ".cb.aaaa.ba.",
    "..cb....ba..",
    "...aaaaaa...",
];

/// An hourglass.
#[rustfmt::skip]
pub const ICON_DILATOR: [&str; 12] = [
    "cccccccccccc",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...cbbbba...",
    "....cbba....",
    ".....ca.....",
    ".....ca.....",
    "....c..a....",
    "...c.bb.a...",
    "..c.bbbb.a..",
    ".cbbbbbbbba.",
    "aaaaaaaaaaaa",
];

/// A beam going up from its emitter.
#[rustfmt::skip]
pub const ICON_LANCE: [&str; 12] = [
    ".....cc.....",
    ".....cb.....",
    ".....cb.....",
    "....ccba....",
    ".....cb.....",
    ".....cb.....",
    "....ccba....",
    ".....cb.....",
    "..cbbbbbba..",
    ".cbbccbbbba.",
    ".cbbbbbbbba.",
    "..aaaaaaaa..",
];

/// A dotted outline of the fighter.
#[rustfmt::skip]
pub const ICON_DECOY: [&str; 12] = [
    ".....cb.....",
    ".....cb.....",
    "....c..a....",
    "....c..a....",
    ".c.c....a.b.",
    ".cc......bb.",
    ".c........b.",
    ".c.c.cb.a.b.",
    "..c..cb..a..",
    "....c..a....",
    "...c....a...",
    "....aaaa....",
];

/// Three missiles in a rack.
#[rustfmt::skip]
pub const ICON_MISSILE: [&str; 12] = [
    ".c...c...c..",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "cba.cba.cba.",
    "aba.aba.aba.",
    "c.a.c.a.c.a.",
    "............",
    "bbbbbbbbbbbb",
    "aaaaaaaaaaaa",
];

/// A rail wound with a coil.
#[rustfmt::skip]
pub const ICON_RAIL: [&str; 12] = [
    "....cccc....",
    "...c.bb.a...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...cbbbba...",
    "....cbba....",
    "...c.bb.a...",
    "....aaaa....",
    "............",
];

/// A shield's rim over a hull.
#[rustfmt::skip]
pub const ICON_DEFLECTOR: [&str; 12] = [
    "...cccccc...",
    ".ccbbbbbbaa.",
    "cbb......bba",
    "cb........ba",
    "c..........a",
    "............",
    "....cbba....",
    "...cbbbba...",
    "...cbbbba...",
    "....abba....",
    "............",
    "............",
];

/// A wing with a gun pod at each tip.
#[rustfmt::skip]
pub const ICON_WING: [&str; 12] = [
    "............",
    ".c........c.",
    "cba......cba",
    "cba..cb..cba",
    "cbbbcbbabbba",
    "cbbbbbbbbbba",
    "abbbbbbbbbba",
    ".a..abba..a.",
    ".....aa.....",
    "............",
    "............",
    "............",
];

/// A round drone with a lit eye.
#[rustfmt::skip]
pub const ICON_DRONE: [&str; 12] = [
    "............",
    "....cccc....",
    "...cbbbba...",
    "..cbbccbba..",
    "ccbbcaacbbaa",
    "cbbbcaacbbba",
    "..cbbccbba..",
    "...cbbbba...",
    "....aaaa....",
    "...a....a...",
    "..a......a..",
    "............",
];

/// A jet flame.
#[rustfmt::skip]
pub const ICON_AFTERBURNER: [&str; 12] = [
    ".....c......",
    "....cb......",
    "....cba.....",
    "...cbbba....",
    "...cbcba....",
    "..cbcccba...",
    "..cbcccbba..",
    ".cbbcccbba..",
    ".cbbbcbbba..",
    "..cbbbbba...",
    "...abbba....",
    "....aaa.....",
];

/// A small fighter between corner marks.
#[rustfmt::skip]
pub const ICON_MICRO: [&str; 12] = [
    "cc........aa",
    "c..........a",
    ".....cb.....",
    "....cbba....",
    "...cbbbba...",
    "..cbbaabba..",
    "..cbbaabba..",
    "...ab..ba...",
    "............",
    "............",
    "c..........a",
    "cc........aa",
];

/// A lightning bolt.
#[rustfmt::skip]
pub const ICON_ARC: [&str; 12] = [
    "......ccc...",
    ".....cbba...",
    "....cbba....",
    "...cbba.....",
    "..cbbbbbba..",
    "...aacbba...",
    ".....cba....",
    "....cba.....",
    "...cba......",
    "..cba.......",
    ".cba........",
    ".a..........",
];

/// A shot's tip over a flame.
#[rustfmt::skip]
pub const ICON_THERMITE: [&str; 12] = [
    ".....c......",
    "....cba.....",
    "....cba.....",
    "...cbbba....",
    "...cbbba....",
    "...cbbba....",
    "...aaaaa....",
    "..c.b.b.a...",
    "...cb.ba....",
    "..c.cba.a...",
    "....cba.....",
    ".....a......",
];

/// An armour plate throwing sparks.
#[rustfmt::skip]
pub const ICON_PLATING: [&str; 12] = [
    "c....c....c.",
    ".c...c...c..",
    "............",
    "cbbbbbbbbbba",
    "cbccbbccbbba",
    "cbbbbbbbbbba",
    "cbccbbccbbba",
    "cbbbbbbbbbba",
    "aaaaaaaaaaaa",
    "............",
    ".a...a...a..",
    "a....a....a.",
];

/// A dial turned up.
#[rustfmt::skip]
pub const ICON_OVERCLOCK: [&str; 12] = [
    "...cccccc...",
    "..cbbbbbba..",
    ".cbbbcbbbba.",
    ".cbbbcbbbba.",
    "cbbbbcbbbbba",
    "cbbbbccccbba",
    "cbbbbbbbbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..abbbbbba..",
    "...aaaaaa...",
    "............",
];

/// A hull and its shifted ghost.
#[rustfmt::skip]
pub const ICON_PHASE: [&str; 12] = [
    "............",
    "cccccc......",
    "cb..ba......",
    "cb..ba......",
    "cb.cccccc...",
    "cb.cbbbbba..",
    "aaacbbbbba..",
    "...cbbbbba..",
    "...cbbbbba..",
    "...aaaaaaa..",
    "............",
    "............",
];

/// WRECK SCANNER: rings that sweep for wrecks (round fourteen; a first
/// drawing, the ui-expert may redraw it).
#[rustfmt::skip]
pub const ICON_SCANNER: [&str; 12] = [
    "...cccccc...",
    "..cb....ba..",
    ".cb.cccc.ba.",
    ".c.cb..ba.a.",
    ".c.c.cc.a.a.",
    ".c.c.ca.a.a.",
    ".c.cb..ba.a.",
    ".cb.aaaa.ba.",
    "..cb....ba..",
    "...aaaaaa...",
    ".....cb.....",
    "....cbba....",
];

/// A grabbing claw.
#[rustfmt::skip]
pub const ICON_SALVAGE: [&str; 12] = [
    "....cccc....",
    "....cbba....",
    ".....cb.....",
    ".....cb.....",
    "..ccccbbaa..",
    ".cb......ba.",
    "cb........ba",
    "cb........ba",
    "ca........aa",
    ".c........a.",
    "............",
    "............",
];

/// Two crossed spanners.
#[rustfmt::skip]
pub const ICON_SPARE: [&str; 12] = [
    "..c......c..",
    ".cba....cba.",
    "..cba..cba..",
    "...cbacba...",
    "....cbba....",
    "....cbba....",
    "...cbacba...",
    "..cba..cba..",
    ".cba....cba.",
    "cba......cba",
    "aa........aa",
    "............",
];

/// A horseshoe magnet.
#[rustfmt::skip]
pub const ICON_MAGNET: [&str; 12] = [
    "cccc....cccc",
    "cbba....cbba",
    "cbba....cbba",
    "cbba....cbba",
    "cbba....cbba",
    "cbbba..cbbba",
    ".cbbbccbbba.",
    "..cbbbbbba..",
    "...aaaaaa...",
    "............",
    "..c..c..c...",
    "............",
];

/// A route card: a patrol, a plain fight.
#[rustfmt::skip]
pub const NODE_PATROL: [&str; 16] = [
    ".......ca.......",
    ".......ca.......",
    "......cbba......",
    "......cbba......",
    ".....cbbbba.....",
    ".....cbcaba.....",
    "....cbbcabba....",
    "...cbbbbbbbba...",
    "..cbbbbbbbbbba..",
    ".cbbbaabbaabbba.",
    "cbbba.cbba.abbba",
    "cba...cbba...aba",
    "ca....cbba....aa",
    "......cbba......",
    ".....cbbbba.....",
    ".....aaaaaa.....",
];

/// A hard fight: a warning sign.
#[rustfmt::skip]
pub const NODE_HARD: [&str; 16] = [
    "................",
    ".......ca.......",
    "......cbba......",
    "......cbba......",
    ".....cbbbba.....",
    ".....cbaaba.....",
    "....cbbaabba....",
    "....cbbaabba....",
    "...cbbbaabbba...",
    "...cbbbbbbbba...",
    "..cbbbbaabbbba..",
    "..cbbbbbbbbbba..",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
];

/// A nest: a hive full of cells.
#[rustfmt::skip]
pub const NODE_NEST: [&str; 16] = [
    "................",
    ".....cbbbba.....",
    "....cbbbbbba....",
    "...cbaabbaaba...",
    "...cbaabbaaba...",
    "..cbbbbbbbbbba..",
    ".cbbbbbbbbbbbba.",
    ".cbaabbbbbbaaba.",
    ".cbaabbbbbbaaba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    "..cbbaabbaabba..",
    "..cbbaabbaabba..",
    "...cbbbbbbbba...",
    "....cbbbbbba....",
    ".....aaaaaa.....",
];

/// Treasure: a cargo chest.
#[rustfmt::skip]
pub const NODE_TREASURE: [&str; 16] = [
    "................",
    "................",
    "................",
    "..ccccccaaaaaa..",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    ".cbbbbbcabbbbba.",
    ".cbbbbbcabbbbba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
    "................",
];

/// A shop: a credit chip.
#[rustfmt::skip]
pub const NODE_SHOP: [&str; 16] = [
    "................",
    ".....cccaaa.....",
    "...ccbbbbbbaa...",
    "..cbbbbbbbbbba..",
    ".cbbaaaaaaaabba.",
    ".cbbabbbbbbabba.",
    "cbbbabbbbbbabbba",
    "cbbbaaaaaaaabbba",
    "cbbbbbbaabbbbbba",
    "cbbbbbbaabbbbbba",
    ".cbbaaaaaaaabba.",
    ".cbbbbbbbbbbbba.",
    "..cbbbbbbbbbba..",
    "...aabbbbbbaa...",
    ".....aaaaaa.....",
    "................",
];

/// A derelict: a cracked hull.
#[rustfmt::skip]
pub const NODE_DERELICT: [&str; 16] = [
    "................",
    ".c............a.",
    ".cb..........ba.",
    ".cbb........bba.",
    ".cbbb..ca..bbba.",
    ".cbbbbcbbabbbba.",
    ".cbabbbbbbbbaba.",
    ".cbbabbbbbbabba.",
    ".cbbbabbbbabbba.",
    ".cbbabbbbbbabba.",
    ".cbabbbbbbbbaba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    "................",
    "................",
];

/// A repair yard: a cross.
#[rustfmt::skip]
pub const NODE_REPAIR: [&str; 16] = [
    "................",
    "................",
    ".....cccaaa.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    "..ccccbbbbaaaa..",
    "..cbbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..aaaabbbbaaaa..",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....cbbbba.....",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// The final: a skull.
#[rustfmt::skip]
pub const NODE_FINAL: [&str; 16] = [
    "................",
    "................",
    "....ccccaaaa....",
    "...cbbbbbbbba...",
    "..cbbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..cbaaabbaaaba..",
    "..cbaaabbaaaba..",
    "..cbbbbbbbbbba..",
    "...cbbbaabbba...",
    "...cbbbbbbbba...",
    "....cbcbbaba....",
    "....cbcbbaba....",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// A shield refit (a service).
#[rustfmt::skip]
pub const ICON_REFIT: [&str; 12] = [
    ".cccccaaaaa.",
    "cbbbbbbbbbba",
    "cbbbbcabbbba",
    "cbbbcbbabbba",
    "cbbbcbbabbba",
    "cbbbbcabbbba",
    "cbbbbbbbbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...cbbbba...",
    "....caaa....",
];

/// GLASS REACTOR (a curse): a cracked crystal.
#[rustfmt::skip]
pub const ICON_GLASS: [&str; 12] = [
    ".....cc.....",
    "....cbba....",
    "...cbcbba...",
    "..cbbcbbba..",
    ".cbbbbcbbba.",
    "cbbbbacbbbba",
    "cbbbacbbbbba",
    ".cbbbacbbba.",
    "..cbbbacba..",
    "...cbbbca...",
    "....cbba....",
    ".....aa.....",
];

/// HOT CORE (a curse): a reactor core with its heat rising.
#[rustfmt::skip]
pub const ICON_HOT_CORE: [&str; 12] = [
    "..c..c..c...",
    ".c..c..c....",
    "..c..c..c...",
    "............",
    "..cbbbbbba..",
    ".cbccccccba.",
    ".cbcbbbbcba.",
    ".cbcbccbcba.",
    ".cbcbbbbcba.",
    ".cbaaaaaaba.",
    "..abbbbbba..",
    "...aaaaaa...",
];

/// BLACK MARKET (a curse): a hooded crate with a coin slot.
#[rustfmt::skip]
pub const ICON_MARKET: [&str; 12] = [
    "....cccc....",
    "...cbbbba...",
    "..cbbaabba..",
    "..cbaccaba..",
    "..cbbaabba..",
    "cccccccccccc",
    "cbbbbbbbbbba",
    "cbbbaaaabbba",
    "cbbbbbbbbbba",
    "cbbcbbbbcbba",
    "cbbbbbbbbbba",
    "aaaaaaaaaaaa",
];

/// A bomb refill (a service).
#[rustfmt::skip]
pub const ICON_REFILL: [&str; 12] = [
    ".....ca.....",
    "....caaa....",
    "...cbbbba...",
    "..cbbbbbba..",
    ".cbbbbbbbba.",
    "cbbbccaabbba",
    "cbbbbcabbbba",
    "cbbbbcabbbba",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    "..cbbbbbba..",
    "...aaaaaa...",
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

/// A mine layer: a flat craft with a lit mine bay underneath.
#[rustfmt::skip]
pub const LAYER: [[&str; 14]; 2] = [
    [
        "....cccccccc....",
        "..ccbbbbbbbbba..",
        ".cbbbaaaaaabbba.",
        "cbbbacccccabbbba",
        "cbbbbbbbbbbbbbba",
        "cbcbbcbbbbcbbcba",
        ".cbbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....abbbbbba....",
        "....acccccca....",
        "....abaaaaba....",
        ".....abbbba.....",
        "......aaaa......",
        "................",
    ],
    [
        "....cccccccc....",
        "..ccbbbbbbbbba..",
        ".cbbbaaaaaabbba.",
        "cbbbacccccabbbba",
        "cbbbbbbbbbbbbbba",
        "cbbcbbcbbcbbcbba",
        ".cbbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....abbbbbba....",
        "....acbcbcba....",
        "....abaccaba....",
        ".....abbbba.....",
        "......aaaa......",
        "................",
    ],
];

/// A hunter: a small pronged drone with a staring eye (it blinks).
#[rustfmt::skip]
pub const HUNTER: [[&str; 12]; 2] = [
    [
        "c....cc....c",
        "cb..cbba..ba",
        ".cbcbbbbaba.",
        "..cbbccbba..",
        "..cbcaacba..",
        "..cbcaacba..",
        "..cbbccbba..",
        ".cbabbbbaba.",
        "cb..abba..ba",
        "c....aa....a",
        "............",
        "............",
    ],
    [
        "............",
        "c....cc....c",
        "cb..cbba..ba",
        ".cbcbbbbaba.",
        "..cbbccbba..",
        "..cbcccbba..",
        "..cbbccbba..",
        ".cbabbbbaba.",
        "cb..abba..ba",
        "c....aa....a",
        "............",
        "............",
    ],
];

/// A mine: a spiked ball, its core blinking (unlike a round pellet).
#[rustfmt::skip]
pub const MINE: [[&str; 6]; 2] = [
    [
        "a.bb.a",
        ".abba.",
        "bbccbb",
        "bbccbb",
        ".abba.",
        "a.bb.a",
    ],
    [
        "a.bb.a",
        ".abba.",
        "bbaabb",
        "bbaabb",
        ".abba.",
        "a.bb.a",
    ],
];

/// An elite's pip, at its top right, in the colours of its kind.
#[rustfmt::skip]
pub const ELITE_PIP: [&str; 5] = [
    "..c..",
    ".cba.",
    "cbbba",
    ".bba.",
    "..a..",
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

// The hangar (`game::draw::hangar`): bay icons, the deck's win marks,
// the goal's flag and MEDALS' discs.

/// The MEDALS bay: a disc on a ribbon.
#[rustfmt::skip]
pub const MEDAL_ICON: [&str; 16] = [
    "..cbba....cbba..",
    "...cbba..cbba...",
    "....cbbacbba....",
    ".....cbbbba.....",
    "......cbba......",
    ".....cccbbb.....",
    "....ccbbbbba....",
    "...ccbbccbbba...",
    "...cbbcbbcbba...",
    "...cbbbccbbba...",
    "...cbbcbbcbba...",
    "...cbbbbbbbba...",
    "....bbbbbbbaa...",
    ".....aaaaaa.....",
    "................",
    "................",
];

/// The LOG bay: rising bars on a base line.
#[rustfmt::skip]
pub const LOG_ICON: [&str; 14] = [
    "............cb..",
    "............cba.",
    "........cb..cba.",
    "........cba.cba.",
    "........cba.cba.",
    "....cb..cba.cba.",
    "....cba.cba.cba.",
    "....cba.cba.cba.",
    "cb..cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cba.cba.cba.cba.",
    "cccccccccccccccc",
    "aaaaaaaaaaaaaaaa",
];

/// The SETUP bay: a speaker and its waves.
#[rustfmt::skip]
pub const SETUP_ICON: [&str; 14] = [
    "......c.........",
    ".....cb.........",
    "....cbb.....c...",
    "...cbbb..c...c..",
    "ccccbbb...c..c..",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "cbbbbbb...c...c.",
    "aaaabbb...c..c..",
    "...abbb..c...c..",
    "....abb.....c...",
    ".....ab.........",
    "......a.........",
];

/// The DAILY bay: a day's page with today marked.
#[rustfmt::skip]
pub const DAILY_ICON: [&str; 14] = [
    "...cb.....cb....",
    ".aacbaaaaacbaaa.",
    ".abbbbbbbbbbbba.",
    ".abbbbbbbbbbbba.",
    ".aaaaaaaaaaaaaa.",
    ".acccccccccccca.",
    ".acaacaacaacaca.",
    ".acccccccccccca.",
    ".acaacaacaacaca.",
    ".acccccccccccca.",
    ".acaacaabbacaca.",
    ".accccccbbcccca.",
    ".acccccccccccca.",
    ".aaaaaaaaaaaaaa.",
];

/// The CHART bay: a branching route, node to node.
#[rustfmt::skip]
pub const CHART_ICON: [&str; 15] = [
    "......cbb.......",
    "......cba.......",
    "......aaa.......",
    ".......a........",
    "......a.a.......",
    ".....a...a......",
    "...cbb...cbb....",
    "...cba...cba....",
    "...aaa...aaa....",
    "....a.....a.....",
    ".....a...a......",
    "......a.a.......",
    "......cbb.......",
    "......cba.......",
    "......aaa.......",
];

/// A win on the launch deck: an upward chevron.
#[rustfmt::skip]
pub const WIN_MARK: [&str; 5] = [
    "...c...",
    "..cbc..",
    ".cb.bc.",
    "cb...ba",
    "a.....a",
];

/// The pinned goal's flag.
#[rustfmt::skip]
pub const GOAL_FLAG: [&str; 12] = [
    "cb.......",
    "cbccccc..",
    "cbbbbbbcc",
    "cbbbbbbba",
    "cbbbbbaa.",
    "cbaaaa...",
    "cb.......",
    "cb.......",
    "cb.......",
    "cb.......",
    "cb.......",
    "aa.......",
];

/// A medal tile's disc, earned (gold) or not (an outline).
#[rustfmt::skip]
pub const MEDAL_DISC: [&str; 12] = [
    "...cccbb....",
    "..ccbbbbba..",
    ".ccbbccbbba.",
    "ccbbcbbcbbba",
    "cbbbcbbcbbba",
    "cbbbbccbbbba",
    "cbbbcbbcbbba",
    "cbbbcbbcbbba",
    ".bbbbccbbba.",
    ".abbbbbbbaa.",
    "..aabbbbaa..",
    "....aaaa....",
];
