//! The Arena art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Kept one row per line (no rustfmt) so they read as pictures. Every
//! actor's sprite is as wide as its hit circle and drawn centred on it.

/// The robot facing down (towards you), stepping (two frames), 10 x 10.
#[rustfmt::skip]
pub const ROBOT_FRONT: [[&str; 10]; 2] = [
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".cbaaaaba.",
        ".cbaaaaba.",
        ".abbbbbba.",
        "cbbbbbbbba",
        "abcbbbbbab",
        ".abbbbbba.",
        ".cba..cba.",
        ".aa....aa.",
    ],
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".cbaaaaba.",
        ".cbaaaaba.",
        ".abbbbbba.",
        "cbbbbbbbba",
        "abcbbbbbab",
        ".abbbbbba.",
        "..cba.cba.",
        "..aa...aa.",
    ],
];

/// The robot facing up (its back), stepping.
#[rustfmt::skip]
pub const ROBOT_BACK: [[&str; 10]; 2] = [
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".cbbbbbba.",
        ".cbbcbbba.",
        ".abbbbbba.",
        "cbbbbbbbba",
        "abcbbbbbab",
        ".abbbbbba.",
        ".cba..cba.",
        ".aa....aa.",
    ],
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".cbbbbbba.",
        ".cbbcbbba.",
        ".abbbbbba.",
        "cbbbbbbbba",
        "abcbbbbbab",
        ".abbbbbba.",
        "..cba.cba.",
        "..aa...aa.",
    ],
];

/// The robot facing left (flipped to face right), stepping.
#[rustfmt::skip]
pub const ROBOT_SIDE: [[&str; 10]; 2] = [
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".aabbbbba.",
        ".aabbbbba.",
        ".abbbbbba.",
        "..cbbbbba.",
        "..cbbbbab.",
        "..abbbba..",
        "..cba.ba..",
        ".aa..aa...",
    ],
    [
        "..cccbb...",
        ".cbbbbbba.",
        ".aabbbbba.",
        ".aabbbbba.",
        ".abbbbbba.",
        "..cbbbbba.",
        "..cbbbbab.",
        "..abbbba..",
        "...cbab...",
        "...aaaa...",
    ],
];

/// The visor lit over the front and side frames.
#[rustfmt::skip]
pub const VISOR_FRONT: [&str; 4] = [
    "..........",
    "..........",
    "...cbbb...",
    "...bbba...",
];
#[rustfmt::skip]
pub const VISOR_SIDE: [&str; 4] = [
    "..........",
    "..........",
    ".cb.......",
    ".bb.......",
];

/// The flash at the gun's muzzle (two frames).
#[rustfmt::skip]
pub const MUZZLE: [[&str; 5]; 2] = [
    [
        "a.b.a",
        ".bcb.",
        "bcccb",
        ".bcb.",
        "a.b.a",
    ],
    [
        "..b..",
        ".bcb.",
        "bcccb",
        ".bcb.",
        "..b..",
    ],
];

/// The robot's bolt.
#[rustfmt::skip]
pub const BOLT: [&str; 4] = [
    ".cb.",
    "ccba",
    "bbaa",
    ".aa.",
];

/// A turret's shot, pulsing (two frames), 6 x 6.
#[rustfmt::skip]
pub const PELLET: [[&str; 6]; 2] = [
    [
        ".abba.",
        "abccba",
        "bccccb",
        "bccccb",
        "abccba",
        ".abba.",
    ],
    [
        "..aa..",
        ".abba.",
        "abccba",
        "abccba",
        ".abba.",
        "..aa..",
    ],
];

/// A slime, bouncing (two frames), 12 x 12.
#[rustfmt::skip]
pub const SLIME: [[&str; 12]; 2] = [
    [
        "............",
        "....cccb....",
        "...cbbbbb...",
        "..cbbbbbbb..",
        "..cbbbbbbba.",
        ".cbbbbbbbbba",
        ".cbbbbbbbbba",
        ".bbbbbbbbbba",
        "cbbbbbbbbbba",
        "abbbbbbbbbba",
        ".abbbbbbbba.",
        "..aaaaaaaa..",
    ],
    [
        "............",
        "............",
        "....ccbb....",
        "..ccbbbbbb..",
        ".cbbbbbbbbb.",
        ".cbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "abbbbbbbbbba",
        "aabbbbbbbbaa",
        ".aaaaaaaaaa.",
    ],
];

/// A drone, its rotor spinning (two frames), 10 x 10.
#[rustfmt::skip]
pub const DRONE: [[&str; 10]; 2] = [
    [
        "cccc..cccc",
        "....aa....",
        "..cbbbba..",
        ".cbbccbba.",
        ".cbcaacba.",
        "abbcaacbba",
        "abbbccbbba",
        ".abbbbbba.",
        "..abbbba..",
        "...aaaa...",
    ],
    [
        "..cccccc..",
        "....aa....",
        "..cbbbba..",
        ".cbbccbba.",
        ".cbcaacba.",
        "abbcaacbba",
        "abbbccbbba",
        ".abbbbbba.",
        "..abbbba..",
        "...aaaa...",
    ],
];

/// A splitting blob, wobbling (two frames), 16 x 16.
#[rustfmt::skip]
pub const BLOB: [[&str; 16]; 2] = [
    [
        "................",
        "......cccb......",
        "....ccbbbbbb....",
        "...cbbbbbbbbba..",
        "..cbbbbbbbbbbba.",
        "..cbbbbbbbbbbba.",
        ".cbbbbbbbbbbbbba",
        ".cbbbbbbbbbbbbba",
        ".cbbbbbbbbbbbbba",
        ".bbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbbba",
        "abbbbbbbbbbbbbba",
        ".abbbbbbbbbbbba.",
        "..abbbbbbbbbba..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        "................",
        "................",
        ".....cccbbb.....",
        "...ccbbbbbbbb...",
        "..cbbbbbbbbbbba.",
        ".cbbbbbbbbbbbbba",
        ".cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbbba",
        "abbbbbbbbbbbbbba",
        "abbbbbbbbbbbbbba",
        ".abbbbbbbbbbbba.",
        "..aabbbbbbbbaa..",
        "....aaaaaaaa....",
    ],
];

/// A bit split off a blob (two frames), 8 x 8.
#[rustfmt::skip]
pub const BIT: [[&str; 8]; 2] = [
    [
        "..ccb...",
        ".cbbbb..",
        "cbbbbbba",
        "cbbbbbba",
        "bbbbbbba",
        "abbbbbba",
        ".abbbba.",
        "..aaaa..",
    ],
    [
        "........",
        "..cccb..",
        ".cbbbbb.",
        "cbbbbbba",
        "cbbbbbba",
        "abbbbbba",
        "abbbbbba",
        ".aaaaaa.",
    ],
];

/// Eyes for slimes and blobs (whites and pupils, looking ahead), and
/// the bit's two small ones.
#[rustfmt::skip]
pub const EYES: [&str; 2] = [
    "cc..cc",
    "ca..ca",
];
#[rustfmt::skip]
pub const BIT_EYES: [&str; 1] = [
    "c..c",
];

/// A turret, its lamps blinking (two frames), 12 x 12; the barrel is
/// drawn pointing at the robot.
#[rustfmt::skip]
pub const TURRET: [[&str; 12]; 2] = [
    [
        "............",
        ".cccccccccb.",
        "cbbbbbbbbbba",
        "cbcbbbbbbcba",
        "cbbbaaaabbba",
        "cbbaaaaaabba",
        "cbbaaaaaabba",
        "cbbbaaaabbba",
        "cbcbbbbbbcba",
        "cbbbbbbbbbba",
        "abbbbbbbbbba",
        ".aaaaaaaaaa.",
    ],
    [
        "............",
        ".cccccccccb.",
        "cbbbbbbbbbba",
        "cbabbbbbbaba",
        "cbbbaaaabbba",
        "cbbaaaaaabba",
        "cbbaaaaaabba",
        "cbbbaaaabbba",
        "cbabbbbbbaba",
        "cbbbbbbbbbba",
        "abbbbbbbbbba",
        ".aaaaaaaaaa.",
    ],
];

/// A brute's armour shell, 22 x 22, round a socket for its core.
#[rustfmt::skip]
pub const BRUTE: [&str; 22] = [
    ".......ccccccbb.......",
    ".....ccbbbbbbbbba.....",
    "....cbbbbbbbbbbbba....",
    "...cbbcbbbbbbbbcbba...",
    "..cbbbbbbbbbbbbbbbba..",
    ".cbbbbbbaaaaaabbbbbba.",
    ".cbbbbbaaaaaaaabbbbba.",
    "cbbbbbaaaaaaaaaabbbbba",
    "cbbbbbaaaaaaaaaabbbbba",
    "cbcbbbaaaaaaaaaabbbcba",
    "cbbbbbaaaaaaaaaabbbbba",
    "cbbbbbaaaaaaaaaabbbbba",
    "cbcbbbaaaaaaaaaabbbcba",
    "cbbbbbaaaaaaaaaabbbbba",
    "cbbbbbaaaaaaaaaabbbbba",
    ".cbbbbbaaaaaaaabbbbba.",
    ".cbbbbbbaaaaaabbbbbba.",
    "..bbbbbbbbbbbbbbbbba..",
    "...abbcbbbbbbbbcbba...",
    "....abbbbbbbbbbbba....",
    ".....aabbbbbbbbaa.....",
    ".......aaaaaaaa.......",
];

/// The brute's core, pulsing (two frames), 8 x 8.
#[rustfmt::skip]
pub const CORE: [[&str; 8]; 2] = [
    [
        "..abba..",
        ".abccba.",
        "abcccbba",
        "bcccccba",
        "bbcccbba",
        "abbcbbba",
        ".abbbba.",
        "..aaaa..",
    ],
    [
        "..aaaa..",
        ".abbbba.",
        "abbbbbba",
        "abbccbba",
        "abbccbba",
        "abbbbbba",
        ".abbbba.",
        "..aaaa..",
    ],
];

/// Pickups, 12 x 12 like their circles: rapid fire (R), triple shot
/// (3) and an extra life (a heart).
#[rustfmt::skip]
pub const RAPID: [&str; 12] = [
    "aaaaaaaaaaaa",
    "abbbbbbbbbba",
    "abbccccbbbba",
    "abbcbbbcbbba",
    "abbcbbbcbbba",
    "abbccccbbbba",
    "abbcbcbbbbba",
    "abbcbbcbbbba",
    "abbcbbbcbbba",
    "abbbbbbbbbba",
    "abbbbbbbbbba",
    "aaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const TRIPLE: [&str; 12] = [
    "aaaaaaaaaaaa",
    "abbbbbbbbbba",
    "abbccccbbbba",
    "abbbbbbcbbba",
    "abbbbbbcbbba",
    "abbbcccbbbba",
    "abbbbbbcbbba",
    "abbbbbbcbbba",
    "abbccccbbbba",
    "abbbbbbbbbba",
    "abbbbbbbbbba",
    "aaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const LIFE: [&str; 12] = [
    "aaaaaaaaaaaa",
    "abbbbbbbbbba",
    "abbccbccbbba",
    "abcccccccbba",
    "abcccccccbba",
    "abcccccccbba",
    "abbcccccbbba",
    "abbbcccbbbba",
    "abbbbcbbbbba",
    "abbbbbbbbbba",
    "abbbbbbbbbba",
    "aaaaaaaaaaaa",
];

/// A floor slab, 16 x 16: grout on its bottom and right, worn on its top
/// and left, a crack or two.
#[rustfmt::skip]
pub const FLOOR: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbabbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbcbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbcbba",
    "cbbbbbbbbbbbbbba",
    "cbbabbbbbbbbbbba",
    "cbbbabbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];

/// A small robot for the LIVES box.
#[rustfmt::skip]
pub const ICON: [&str; 8] = [
    "..ccb...",
    ".cbbbba.",
    ".caaaba.",
    ".abbbba.",
    "cbbbbbba",
    ".abbbba.",
    ".cb..ba.",
    ".a....a.",
];
