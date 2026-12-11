//! Retro8 boss art: the hulls (zone bosses SLAB, BARGE and SPIRE from
//! the 15d6c57 BOSS, CARRIER and LANCER; wardens SKIFF and PICKET),
//! gun ports and burning holes, the second-form parts, the four socket
//! parts in their three states, the visor, cracks, shards and the
//! champion crests.
//!
//! Hulls are built like background tiles (decision 1): whole 8 x 8
//! cells, padded with clear rows under the hit box where it is not a
//! multiple of 8, in at most two tile sub-palettes.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1.
//! Palettes in `palette::retro8::bosses`; drawn by
//! `game::draw::retro8::boss`.

use super::{Class, Entry};
use crate::palette::retro8::bosses as pal;
use crate::sprites::hibit_bosses;
use sandbox_ui::pixel::palette::{BLACK, MAROON, SALMON};
use skyfire_core::{BossKind, Warden};

/// The armour every hull and part is registered in (the sheets' look;
/// the game swaps in its kind's, station's and tint's).
const ARMOUR: sandbox_ui::pixel::Palette = [BLACK, MAROON, SALMON];

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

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
/// Its 72 x 28 hit box padded with four clear rows to whole tiles.
#[rustfmt::skip]
pub const CARRIER: [&str; 32] = [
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
    "........................................................................",
    "........................................................................",
    "........................................................................",
    "........................................................................",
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

// Script drafts (phase 0): placeholders until the family redraws
// them by hand; each is named in `DRAFTS`.

/// Script draft (phase 0) of the hi-bit `SKIFF`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SKIFF: [&str; 24] = [
    "...........ccccccccccccccccc............",
    "..........ccccccccccccccccccb...........",
    ".........ccccccccccccccccccccb..........",
    ".........cccccccccccccccccccccb.........",
    ".........cccccccccccccccccccccb.........",
    "........ccccccccccccccccccccccbb........",
    "......ccccccccccccccccccccccccbccc......",
    ".....cccccccccaaaaaaaaaaabccccbcccb.....",
    "....ccccccccccaaaaaaaaaaabccccbccccb....",
    "...cccccccccccaaaaaaaaaaabccccbcccccc...",
    "..ccccccccccccaaaaaaaaaaabccccbccccccb..",
    ".cbbbbbbbcccccaaaaaaaaaaabccccbbbbbbbbb.",
    "ccaaaaaabcccccaaaaaaaaaaabccccbaaaaaaacb",
    "ccccccccbcccccaaaaaaaaaaabccccbccccccccb",
    "ccccccccccccccaaaaaaaaaaabccccbccccccccb",
    "ccccccccaaccccaaaaaaaaaaabcccc.acccccccb",
    "ccccccb...acccaaaaaaaaaaabccbc...bcccccb",
    "cccccb.....accaaaaaaaaaaabcb......bccccb",
    "ccca........aca..........bb.........accb",
    "........................................",
    "........................................",
    "........................................",
    "........................................",
    "........................................",
];

/// Script draft (phase 0) of the hi-bit `PICKET`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PICKET: [&str; 32] = [
    "................................",
    "................................",
    "......ccccccccccccccccccc.......",
    ".....cccccaaaaaaaaaaaccccb......",
    "....cccccaaaaaaaaaaaaaccccb.....",
    "....cccccaaaaaaaaaaaaabccccb....",
    "....cccccaaaaaaaaaaaaabccccb....",
    "....cccccaaaaaaaaaaaaabccccb....",
    "....cccccaaaaaaaaaaaaabccccb....",
    "...ccccccaaaaaaaaaaaaabccccbb...",
    "..cccccccaaaaaaaaaaaaabccccbcb..",
    ".ccccccccaaaaaaaaaaaaabccccbccb.",
    "cccccccccaaaaaaaaaaaaabccccbcccb",
    "cccccccccaaaaaaaaaaaaabccccbcccb",
    "cccccccccbbbbbbbbbbbbbbccccbcccb",
    "cccccccccccccccccccccccccccbcccb",
    "cccccaaaaaaaaaaaaaaaaaaaaaabcccb",
    "ccccbccccccccccccccccccccccbcccb",
    "cccccbccccccccccccccccccccbccccb",
    "ccccccbccccccccccccccccccbcccccb",
    "caaaabacccccccccccccccccbabaaaab",
    "caaaaa..bccccccccccccccb..aaaaab",
    "cccca....bccccccccccccb....ccccb",
    "cccb......bccccccccccb......bccb",
    "ccb........bccccccccb........bcb",
    "bb..........acccccca..........ba",
    ".............abbbba.............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// Script draft (phase 0) of the hi-bit `VISOR`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const VISOR: [[&str; 4]; 3] = [
    [
        "bbccccccccb.",
        "bccccccccbbb",
        "bbbbbbbbbbba",
        "bbbbbbbbbbaa",
    ],
    [
        "bbbbbbbbbbb.",
        "bbaccccccabb",
        "bbaccccccaba",
        "bbbbbbbbbbaa",
    ],
    [
        "bbbbbbbbbbb.",
        "babaaaaaaaab",
        "baaaaaaaaaaa",
        "bbbbaaaaaaaa",
    ],
];

/// Script draft (phase 0) of the hi-bit `TURRET`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PART_TURRET: [[&str; 16]; 3] = [
    [
        ".....bbbbbb.....",
        "....bbbbbbbb....",
        "...bbccccccbb...",
        "..bbcccccccbbb..",
        "..bbcccccccbbb..",
        "..bbcccccbcbbb..",
        "..bbcccccccbbb..",
        "..bbcbbbbbbbaa..",
        "..bbbbcbbcbaaa..",
        "...bbbcbbcbaa...",
        "....bbcbacba....",
        ".....bcbacb.....",
        ".....bcbbcb.....",
        ".....bcbbcb.....",
        ".....bcbbcb.....",
        "......aa.aa.....",
    ],
    [
        ".....bbbbbb.....",
        "....bbbbbbbb....",
        "...bbccccccbb...",
        "..bbcccccccbbb..",
        "..bbcccccccbbb..",
        "..bbcccccbcbbb..",
        "..bbcccccccbbb..",
        "..bbcbbbbbbbaa..",
        "..bbbbcbbcbaaa..",
        "...bbbcbbcbaa...",
        "....bbcbacba....",
        ".....bcbacb.....",
        ".....bcbbcb.....",
        ".....bcbbcb.....",
        ".....bcbbcb.....",
        "......ca.ca.....",
    ],
    [
        ".....bbbbbb.....",
        "....bbaaaabb....",
        "...bbaaaaaabb...",
        "..bbaaaaaaaabb..",
        "..baaaaaaaaaab..",
        "..baaaaaaaaaab..",
        "..baaaaaaaaaab..",
        "..baaaaaaaaaaa..",
        "..bbaaaaaaaaaa..",
        "...bbaaaaaaaa...",
        "....bbaaabaa....",
        ".....bbaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// Script draft (phase 0) of the hi-bit `IRIS`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PART_IRIS: [[&str; 16]; 3] = [
    [
        ".....bbbbbb.....",
        "....bbbbbbbb....",
        "...bbbcbbbbbb...",
        "..bbcccccbbbbb..",
        ".bbccccccbbbbbb.",
        "bbbccccccbbbbbbb",
        "bbcccccccbbbbbbb",
        "bbbccccbbbbbbbbb",
        "bbbccccbbccccbbb",
        "bbbbbbbbcbbbbbaa",
        "bbbbbbbbcbbbbbaa",
        ".bbbbbbbcbbbaba.",
        "..bbbbbbcbbaaa..",
        "...bbbbaabbba...",
        "....bbbaaaaa....",
        ".....bbaaaa.....",
    ],
    [
        ".....bbbbbb.....",
        "....bbbbbbbb....",
        "...bbbbbbbbbb...",
        "..bbbbbbbbbbbb..",
        ".bbbbaabbaabbbb.",
        "bbbbaaaccaaabbbb",
        "bbbbaabccbaabbbb",
        "bbbbaabccbaabbbb",
        "bbbbaabccbaabbbb",
        "bbbbaabccbaabbaa",
        "bbbbaaaccaaabaaa",
        ".bbbbaabbaabaaa.",
        "..bbbbbbbbbaaa..",
        "...bbbbbbbaaa...",
        "....bbbaaaaa....",
        ".....bbaaaa.....",
    ],
    [
        ".....bbbbbb.....",
        "....bbbbbbbb....",
        "...bbbbbbbbbb...",
        "..bbcbaaaaabbb..",
        ".bbbaaaaaaabbbb.",
        "bbbaaaaaaaaaabbb",
        "bbbaaaaaaaaaabbb",
        "bbbaaaaaaaaaabbb",
        "bbbaaaaaaaaaaabb",
        "bbbaaaaaaaaaaaaa",
        "bbbaaaaaaaabaaaa",
        ".bbbaaaaaaaaaaa.",
        "..bbbaaaaaaaaa..",
        "...bbbbaaaaaa...",
        "....bbbaaaaa....",
        ".....bbaaaa.....",
    ],
];

/// Script draft (phase 0) of the hi-bit `VENT`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PART_VENT: [[&str; 16]; 3] = [
    [
        ".....cccccc.....",
        "....cccccccc....",
        "...cccaaaaccc...",
        "..ccccccbccbbb..",
        "..ccccccbcccbb..",
        "..ccbbbbbbbbbb..",
        "..ccccccbcccbb..",
        "..ccccccbcccbb..",
        "..cccbbbbbbbbb..",
        "...bbbccbcbbb...",
        "....bbbbbbbb....",
        ".....bbbbbb.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cccccccc....",
        "...cccaaaaccc...",
        "..ccccccbccbbb..",
        "..ccccccccccbb..",
        "..ccccccbcccbb..",
        "..ccccccbcccbb..",
        "..ccccccccccbb..",
        "..ccccccbccbbb..",
        "...bbbccbcbbb...",
        "....bbbbbbbb....",
        ".....bbbbbb.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cccccccc....",
        "...cccaaaaccc...",
        "..cccaaaaaabbb..",
        "..ccabaaaaaabb..",
        "..ccaaaaaaaabb..",
        "..ccaaaaaaaabb..",
        "..ccaaaaaaaabb..",
        "..cccaaaaaabbb..",
        "...bbbaaaabab...",
        "....bbbbbbbb....",
        ".....bbbbbb.....",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// Script draft (phase 0) of the hi-bit `BAY`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const PART_BAY: [[&str; 16]; 3] = [
    [
        "................",
        ".cccccccccccccc.",
        ".cccccccccccccb.",
        ".cbccccbbcccbbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbccccbbccccbb.",
        ".cbbbbbbbbbbbbb.",
        ".cbbbbbbbbbbbbb.",
        ".aaaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".cccccccccccccc.",
        ".cccccccccccccb.",
        ".cbbbbbbbbbbbbb.",
        ".cbcbccccccbcbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbcaaaaaaaacbb.",
        ".cbbbbbbbbbbbbb.",
        ".cbbbbbbbbbbbbb.",
        ".aaaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".cccccccccccccc.",
        ".ccccccccccccab.",
        ".cbbbbbbbbbbabb.",
        ".cbaaaaaaaaaabb.",
        ".cbcaaaaaaaaabb.",
        ".cbcaaaaaaaaabb.",
        ".cbaaaaaaaaaabb.",
        ".cbaaaaaaaaaabb.",
        ".cbaaaaaaaaaabb.",
        ".cbaaaaaaaaaabb.",
        ".cbaaaaaaaaaabb.",
        ".cbbbbbbbbbbbbb.",
        ".cbbbbbbbbbbbbb.",
        ".aaaaaaaaaaaaaa.",
        "................",
    ],
];

/// Script draft (phase 0) of the hi-bit `CRACK_LONG`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const CRACK_LONG: [&str; 6] = [
    "a.......",
    "cba.....",
    ".ccbabb.",
    "...cbbc.",
    "....ccc.",
    "........",
];

/// Script draft (phase 0) of the hi-bit `CRACK_FORK`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const CRACK_FORK: [&str; 8] = [
    "..aa..",
    "..bc..",
    ".bc...",
    "bac...",
    "ccba..",
    "..bcc.",
    "..bc..",
    "..c...",
];

/// Script draft (phase 0) of the hi-bit `SHARD_WIDE`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SHARD_WIDE: [&str; 3] = [
    "cccb",
    "ccbb",
    ".bba",
];

/// Script draft (phase 0) of the hi-bit `SHARD_TALL`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SHARD_TALL: [&str; 4] = [
    "cca",
    "cba",
    "bba",
    ".aa",
];

/// Script draft (phase 0) of the hi-bit `SHARD_STRIP`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const SHARD_STRIP: [&str; 2] = [
    "cccbbb",
    "bbbbaa",
];

/// Script draft (phase 0) of the hi-bit `EMBER_CREST`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const EMBER_CREST: [&str; 6] = [
    "...bb...",
    "...bba..",
    "..bbba..",
    "..bccaa.",
    "..bbbba.",
    "..bbba..",
];

/// Script draft (phase 0) of the hi-bit `QUICK_CREST`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const QUICK_CREST: [&str; 6] = [
    "ccc..ccc",
    "acccccbb",
    "..acbb..",
    "ccc..ccc",
    "acccccbb",
    "..acbb..",
];

/// Script draft (phase 0) of the hi-bit `GILT_CREST`: downsampled, not yet
/// hand-finished. Listed in `DRAFTS`.
#[rustfmt::skip]
pub const GILT_CREST: [&str; 6] = [
    "...cb...",
    "c..cc..c",
    "cbcccbcb",
    "cccccccb",
    "cccccccb",
    "aaaaaaaa",
];

/// A socket part's three states, in `REST`, `ACTIVE`, `BROKEN` order
/// (`sprites::hibit_bosses`).
macro_rules! part {
    ($name:expr, $art:ident, $twin:expr) => {
        Entry {
            name: $name,
            class: Class::Part,
            frames: plain!(ARMOUR; $art[0], $art[1], $art[2]),
            twin: &[&$twin[0], &$twin[1], &$twin[2]],
        }
    };
}

/// One-frame art in the armour.
macro_rules! one {
    ($name:expr, $class:expr, $art:ident, $twin:expr) => {
        Entry {
            name: $name,
            class: $class,
            frames: plain!(ARMOUR; $art),
            twin: &[&$twin],
        }
    };
}

/// The bosses family's registry.
pub const ALL: &[Entry] = &[
    one!("SLAB", Class::Hull, BOSS, hibit_bosses::SLAB),
    one!("BARGE", Class::Hull, CARRIER, hibit_bosses::BARGE),
    one!("SPIRE", Class::Hull, LANCER, hibit_bosses::SPIRE),
    one!("SKIFF", Class::Hull, SKIFF, hibit_bosses::SKIFF),
    one!("PICKET", Class::Hull, PICKET, hibit_bosses::PICKET),
    part!("PART_TURRET", PART_TURRET, hibit_bosses::TURRET),
    part!("PART_IRIS", PART_IRIS, hibit_bosses::IRIS),
    part!("PART_VENT", PART_VENT, hibit_bosses::VENT),
    part!("PART_BAY", PART_BAY, hibit_bosses::BAY),
    Entry {
        name: "VISOR",
        class: Class::Part,
        frames: plain!(ARMOUR; VISOR[0], VISOR[1], VISOR[2]),
        twin: &[
            &hibit_bosses::VISOR[0],
            &hibit_bosses::VISOR[1],
            &hibit_bosses::VISOR[2],
        ],
    },
    Entry {
        name: "PORT",
        class: Class::Part,
        frames: plain!(pal::PORT; PORT[0], PORT[1]),
        twin: &[],
    },
    Entry {
        name: "HOLE",
        class: Class::Effect,
        frames: plain!(pal::FIRE; HOLE[0], HOLE[1]),
        twin: &[],
    },
    Entry {
        name: "CORE_COLLAR",
        class: Class::Part,
        frames: plain!(ARMOUR; CORE_COLLAR[0], CORE_COLLAR[1]),
        twin: &[&hibit_bosses::COLLAR[0], &hibit_bosses::COLLAR[1]],
    },
    one!(
        "CORE_EMITTER",
        Class::Part,
        CORE_EMITTER,
        hibit_bosses::EMITTER
    ),
    Entry {
        name: "CARRIER_BARRELS",
        class: Class::Part,
        frames: plain!(ARMOUR; CARRIER_BARRELS[0], CARRIER_BARRELS[1]),
        twin: &[&hibit_bosses::BARRELS[0], &hibit_bosses::BARRELS[1]],
    },
    Entry {
        name: "LANCER_CROWN",
        class: Class::Part,
        frames: plain!(ARMOUR; LANCER_CROWN[0], LANCER_CROWN[1]),
        twin: &[&hibit_bosses::CROWN[0], &hibit_bosses::CROWN[1]],
    },
    one!(
        "CRACK_LONG",
        Class::Effect,
        CRACK_LONG,
        hibit_bosses::CRACK_LONG
    ),
    one!(
        "CRACK_FORK",
        Class::Effect,
        CRACK_FORK,
        hibit_bosses::CRACK_FORK
    ),
    one!(
        "SHARD_WIDE",
        Class::Effect,
        SHARD_WIDE,
        hibit_bosses::SHARD_WIDE
    ),
    one!(
        "SHARD_TALL",
        Class::Effect,
        SHARD_TALL,
        hibit_bosses::SHARD_TALL
    ),
    one!(
        "SHARD_STRIP",
        Class::Effect,
        SHARD_STRIP,
        hibit_bosses::SHARD_STRIP
    ),
    one!(
        "EMBER_CREST",
        Class::Mark,
        EMBER_CREST,
        hibit_bosses::EMBER_CREST
    ),
    one!(
        "QUICK_CREST",
        Class::Mark,
        QUICK_CREST,
        hibit_bosses::QUICK_CREST
    ),
    one!(
        "GILT_CREST",
        Class::Mark,
        GILT_CREST,
        hibit_bosses::GILT_CREST
    ),
];

/// Places on a hull, from its top-left (gun ports, burning holes).
pub type Spots = &'static [(i32, i32)];

/// A zone boss's hull entry and its gun ports and burning holes (the
/// first three below two thirds of its health, the rest below one
/// third), from its top-left.
pub fn hull(kind: BossKind) -> (&'static Entry, Spots, Spots) {
    match kind {
        BossKind::Core => (entry("SLAB"), &PORTS, &HOLES),
        BossKind::Carrier => (entry("BARGE"), &CARRIER_PORTS, &CARRIER_HOLES),
        BossKind::Lancer => (entry("SPIRE"), &LANCER_PORTS, &LANCER_HOLES),
    }
}

/// A warden's hull entry.
pub fn warden(warden: Warden) -> &'static Entry {
    match warden {
        Warden::Skiff => entry("SKIFF"),
        Warden::Picket => entry("PICKET"),
    }
}

/// A second-form part's closed and open frames and where it goes from
/// its boss's top-left.
pub fn mk2(kind: BossKind) -> (&'static Entry, (i32, i32)) {
    match kind {
        BossKind::Core => (entry("CORE_COLLAR"), CORE_COLLAR_AT),
        BossKind::Carrier => (entry("CARRIER_BARRELS"), CARRIER_BARRELS_AT),
        BossKind::Lancer => (entry("LANCER_CROWN"), LANCER_CROWN_AT),
    }
}

/// The entry called `name` in this family.
pub fn entry(name: &str) -> &'static Entry {
    ALL.iter().find(|e| e.name == name).unwrap_or(&ALL[0])
}

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &[
    "SKIFF",
    "PICKET",
    "PART_TURRET",
    "PART_IRIS",
    "PART_VENT",
    "PART_BAY",
    "VISOR",
    "CRACK_LONG",
    "CRACK_FORK",
    "SHARD_WIDE",
    "SHARD_TALL",
    "SHARD_STRIP",
    "EMBER_CREST",
    "QUICK_CREST",
    "GILT_CREST",
];
