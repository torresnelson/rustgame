//! The cast drawn row by row: the robot (a shell layer and a glass
//! layer), the flyer (wings and body, then its eye), the gem as it
//! turns, and the dust of a landing. Drafted on a preview sheet from
//! mirrored and shared parts, then corrected by hand at 1x and 4x.

/// Running, contact.
#[rustfmt::skip]
pub const RUN_0: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "...cbbbbbbbaa...",
    "..cbcbbbbbbaaa..",
    ".ab.abbbbbaa....",
    ".....abbbba.....",
    "....aa..cbb.....",
    "...aaa...cbb....",
    "..aaa.....cbb...",
    ".aaa.......cbb..",
    ".aa........cbbb.",
    "aaa........aaaa.",
];

/// Running, down.
#[rustfmt::skip]
pub const RUN_1: [&str; 22] = [
    "................",
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "...cbbbbbbbaa...",
    "..cbcbbbbbbaaa..",
    ".ab.abbbbbaa....",
    ".....abbbba.....",
    ".....aacbb......",
    "..aaaa..cbb.....",
    ".aa.....cbb.....",
    ".......cbbbb....",
    ".......aaaa.....",
];

/// Running, passing.
#[rustfmt::skip]
pub const RUN_2: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....abbbbbaa....",
    ".....abbbba.....",
    "......cbbaaa....",
    "......cbb..aa...",
    "......cbb.aa....",
    "......cbb.a.....",
    ".....cbbbb......",
    ".....aaaaa......",
];

/// Running, contact, the other leg.
#[rustfmt::skip]
pub const RUN_3: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "..aacbbbcbba....",
    ".aa.cbbbbbcbb...",
    "....abbbbbaab...",
    ".....abbbba.....",
    "....cb..aaa.....",
    "...cbb...aaa....",
    "..cbb.....aaa...",
    ".cbb.......aaa..",
    ".cb........aaaa.",
    "cbb........cbbb.",
];

/// Running, down, the other leg.
#[rustfmt::skip]
pub const RUN_4: [&str; 22] = [
    "................",
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "..aacbbbcbba....",
    ".aa.cbbbbbcbb...",
    "....abbbbbaab...",
    ".....abbbba.....",
    ".....cbaaa......",
    "..cbbb..aaa.....",
    ".cb.....aaa.....",
    ".......aaaaa....",
    ".......cbbb.....",
];

/// Running, passing, the other leg.
#[rustfmt::skip]
pub const RUN_5: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....abbbbbaa....",
    ".....abbbba.....",
    "......aaacbb....",
    "......aaa..cb...",
    "......aaa.cb....",
    "......aaa.c.....",
    ".....aaaaa......",
    ".....cbbbb......",
];

/// Waiting, standing tall.
#[rustfmt::skip]
pub const STAND_0: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....abbbbbaa....",
    ".....abbbba.....",
    ".....aacbb......",
    ".....aacbb......",
    ".....aacbb......",
    ".....aacbb......",
    "...aaaacbbbb....",
    "...aaaaaaaaa....",
];

/// Waiting, breathing out.
#[rustfmt::skip]
pub const STAND_1: [&str; 22] = [
    "................",
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....cbbbbbba....",
    "....abbbbbaa....",
    ".....abbbba.....",
    ".....aacbb......",
    ".....aacbb......",
    ".....aacbb......",
    "...aaaacbbbb....",
    "...aaaaaaaaa....",
];

/// Going up: knees tucked, arms up.
#[rustfmt::skip]
pub const RISE: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "..aacbbbbbbcb...",
    "...acbbbbbcbb...",
    "....cbbbbbba....",
    "....abbbbbaa....",
    ".....abbbba.....",
    ".....aa.cbb.....",
    "....aaa..cbbb...",
    "...aaa....aaa...",
    "...aa...........",
    "................",
    "................",
];

/// Coming down: legs reaching for the ground.
#[rustfmt::skip]
pub const FALL: [&str; 22] = [
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "..aacbbbcbba....",
    ".aa.cbbbbbcbb...",
    "....abbbbbaab...",
    ".....abbbba.....",
    ".....aa.cbb.....",
    ".....aa..cbb....",
    "....aa...cbb....",
    "....aa....cbb...",
    "...aaa....cbbb..",
    "...aaa....aaaa..",
];

/// Landing: knees bent under the weight.
#[rustfmt::skip]
pub const LAND: [&str; 22] = [
    "................",
    "................",
    "................",
    "........a.......",
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "....aabbbbaa....",
    "......abba......",
    "....cbbbbbba....",
    "...cbbbbbbbaa...",
    "..cbcbbbbbbaaa..",
    ".ab.abbbbbaa....",
    ".....abbbba.....",
    "....aaa.cbb.....",
    "...aaa...cbb....",
    "..aaaa..cbbbb...",
    "..aaaa..aaaa....",
];

/// The bulb, visor and chest light, over every standing frame.
#[rustfmt::skip]
pub const ROBOT_GLASS: [&str; 14] = [
    "........cb......",
    "................",
    "................",
    "................",
    "................",
    ".......bbcc.....",
    ".......abbb.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......cb........",
    "......ba........",
];

/// Ducking, one foot forward.
#[rustfmt::skip]
pub const DUCK_0: [&str; 12] = [
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "...cbbbbbbbbba..",
    "..cbbbbbbbbbbaa.",
    "..aaa...cbb.....",
    ".aaa.....cbbb...",
    ".aaa.....aaaa...",
];

/// Ducking, the other foot forward.
#[rustfmt::skip]
pub const DUCK_1: [&str; 12] = [
    ".....ccbbbb.....",
    "....cccbbbbb....",
    "...ccbaaaaaaa...",
    "...cbba....aa...",
    "...cbba....aa...",
    "...cbbbaaaaaa...",
    "...abbbbbbbaa...",
    "...cbbbbbbbbba..",
    "..cbbbbbbbbbbaa.",
    "...aa..cbb......",
    "..aaa..cbbbb....",
    "..aaa..aaaa.....",
];

/// The visor over a ducking frame.
#[rustfmt::skip]
pub const DUCK_GLASS: [&str; 5] = [
    "................",
    "................",
    "................",
    ".......bbcc.....",
    ".......abbb.....",
];

/// FLYER_UP
#[rustfmt::skip]
pub const FLYER_UP: [&str; 13] = [
    "cc................cc",
    "bbc..............cbb",
    "abbc....cccb....cbba",
    ".abbc..cbbbbb..cbba.",
    "..abbbcbaabbbabbba..",
    "...abbcbbbbbbbaba...",
    "....aacbbbbbbbaa....",
    "......cbbbbbbba.....",
    "......abbbbbbba.....",
    ".......aabbbaa......",
    "........a...a.......",
    "....................",
    "....................",
];

/// FLYER_MID
#[rustfmt::skip]
pub const FLYER_MID: [&str; 13] = [
    "....................",
    "....................",
    "........cccb........",
    ".......cbbbbb.......",
    "cc....cbaabbba..ccc.",
    "bbcc..cbbbbbbbacbbb.",
    "abbbbbcbbbbbbbabbba.",
    ".aaabbcbbbbbbbaaa...",
    "......abbbbbbba.....",
    ".......aabbbaa......",
    "........a...a.......",
    "....................",
    "....................",
];

/// FLYER_DOWN
#[rustfmt::skip]
pub const FLYER_DOWN: [&str; 13] = [
    "....................",
    "....................",
    "........cccb........",
    ".......cbbbbb.......",
    "......cbaabbba......",
    "......cbbbbbbba.....",
    ".....ccbbbbbbba.....",
    "....cbcbbbbbbbac....",
    "...cbbabbbbbbbabc...",
    "..cbba.aabbbaaabbc..",
    ".cbaa...a...a..aabc.",
    ".ba..............ab.",
    "....................",
];

/// The eye and fang.
#[rustfmt::skip]
pub const FLYER_EYE: [&str; 10] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......bbb..........",
    ".......aab..........",
    ".......aab..........",
    "....................",
    "........bab.........",
];

/// GEM_FACE
#[rustfmt::skip]
pub const GEM_FACE: [&str; 10] = [
    "...ccbb...",
    "..cccbbb..",
    ".ccbcbbba.",
    "cbbbcbbbaa",
    "abbbbbbbaa",
    ".abbbbbaa.",
    "..abbbaa..",
    "...abaa...",
    "....aa....",
    "..........",
];

/// GEM_TURN
#[rustfmt::skip]
pub const GEM_TURN: [&str; 10] = [
    "...ccbb...",
    "...cbbb...",
    "..cbcbba..",
    "..bbcbba..",
    "..abbbaa..",
    "..abbbaa..",
    "...abba...",
    "...abaa...",
    "....aa....",
    "..........",
];

/// GEM_EDGE
#[rustfmt::skip]
pub const GEM_EDGE: [&str; 10] = [
    "....cb....",
    "....cb....",
    "....cb....",
    "....cb....",
    "....ba....",
    "....ba....",
    "....ba....",
    "....ba....",
    "....aa....",
    "..........",
];

/// dust 0
#[rustfmt::skip]
pub const DUST_0: [&str; 5] = [
    "........",
    "........",
    "........",
    "...cc...",
    "..cbba..",
];

/// dust 1
#[rustfmt::skip]
pub const DUST_1: [&str; 5] = [
    "........",
    "..cc....",
    ".cbbc.c.",
    "cbbbbaba",
    ".aaaaa..",
];

/// dust 2
#[rustfmt::skip]
pub const DUST_2: [&str; 5] = [
    ".c......",
    "....c...",
    "c.b...c.",
    ".b.a.b..",
    "..a.a...",
];
