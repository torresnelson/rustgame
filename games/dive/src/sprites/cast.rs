//! Dive's large art: the moth, the wasp, the beetle commander and the
//! ship, as rows of `.abc` letters, one field pixel each, lit from the
//! top left. Drafted on a preview sheet (halves mirrored, then the
//! shade side corrected by hand); the keyline comes from the blitter.

/// A moth's wings spread, a glowing spot on each forewing.
#[rustfmt::skip]
pub const MOTH_WINGS_OPEN: [&str; 18] = [
    "....................",
    ".aaa............aaa.",
    "acccaa........aaccba",
    "acbbccaa....aaccbbba",
    "acbccbbba..abbbccbba",
    "acbccbbbbaabbbbccbba",
    ".abbbbbbbaabbbbbbba.",
    "..aabbbbbaabbbbbaa..",
    "....aabbbaabbbaa....",
    "...acbbbbaabbbbba...",
    "..acbbbba..abbbbba..",
    "..abbbba....abbbba..",
    "...aabba....abbaa...",
    ".....aa......aa.....",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A moth's wings half raised.
#[rustfmt::skip]
pub const MOTH_WINGS_HALF: [&str; 18] = [
    "....................",
    "....................",
    "...aa..........aa...",
    "..acca........acba..",
    "..acbcaa....aacbba..",
    "..accbbba..abbbcba..",
    "..acbbbbbaabbbbbba..",
    "...abbbbbaabbbbba...",
    "....aabbbaabbbaa....",
    "....acbbbaabbbba....",
    "....acbbbaabbbba....",
    "....abbba..abbba....",
    ".....aaa....aaa.....",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A moth's wings folded up over its back.
#[rustfmt::skip]
pub const MOTH_WINGS_SHUT: [&str; 18] = [
    "............aa......",
    "......aa...acba.....",
    ".....acca.abbba.....",
    ".....acbbaabbbba....",
    ".....acbbaabbbba....",
    ".....acbbaabcbba....",
    ".....abcbaabbba.....",
    "......abbaabbba.....",
    "......abbaabbba.....",
    "......abbaabbba.....",
    "......abbaabba......",
    ".......abaaa........",
    "........aa..........",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A moth's furry body, head down, feelers spread.
#[rustfmt::skip]
pub const MOTH_BODY: [&str; 18] = [
    "..........a.........",
    ".........cba........",
    "........cbba........",
    "........cbaa........",
    "........abba........",
    "........cbba........",
    "........cbaa........",
    "........abbba.......",
    ".......ccbbba.......",
    ".......cbbbaa.......",
    ".......abbba........",
    "........abbc........",
    "........cbba........",
    "........ab..b.......",
    ".......b.....b......",
    "......b......bb.....",
    ".....bb.............",
    "....................",
];

/// A wasp's wings swept out and up.
#[rustfmt::skip]
pub const WASP_WINGS_OUT: [&str; 18] = [
    "....................",
    ".aa..............aa.",
    "acba............abca",
    "abcba..........abcba",
    ".abcba........abbba.",
    "..abbba......abbba..",
    "...abbba....abbba...",
    "....abbba..abbba....",
    ".....aabbaabbaa.....",
    "........aaaa........",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A wasp's wings raised, seen short from above.
#[rustfmt::skip]
pub const WASP_WINGS_UP: [&str; 18] = [
    "....................",
    "....................",
    "....aa........aa....",
    "...acba......abca...",
    "...abcba....abcba...",
    "....abba....abba....",
    "....abbba..abbba....",
    ".....abbbaabbba.....",
    ".....aabbaabbaa.....",
    "........aaaa........",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A wasp's wings swept back along its sides.
#[rustfmt::skip]
pub const WASP_WINGS_BACK: [&str; 18] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "........aaaa........",
    "......aabbbbaa......",
    "....aacbbaabcbaa....",
    "..aacbbba..abbbbaa..",
    ".acbbbaa....aabbbba.",
    "acbbaa........aabbba",
    ".aaa............aaa.",
    "....................",
    "....................",
    "....................",
    "....................",
];

/// A wasp's striped body, sting up, head down, legs in step A.
#[rustfmt::skip]
pub const WASP_BODY_A: [&str; 18] = [
    ".........ca.........",
    "........cbba........",
    ".......cbbbba.......",
    ".......aaaaaa.......",
    ".......ccbbba.......",
    ".......cbbbba.......",
    ".......aaaaaa.......",
    "........cbba........",
    ".........aa.........",
    "........ccba........",
    "......bcbbbba.......",
    ".....b.bbbba.b......",
    "........abba..b.....",
    ".......acccca.......",
    ".......abbbba.......",
    "........abba........",
    "........a..a........",
    ".......a....a.......",
];

/// A wasp's body, legs in step B.
#[rustfmt::skip]
pub const WASP_BODY_B: [&str; 18] = [
    ".........ca.........",
    "........cbba........",
    ".......cbbbba.......",
    ".......aaaaaa.......",
    ".......ccbbba.......",
    ".......cbbbba.......",
    ".......aaaaaa.......",
    "........cbba........",
    ".........aa.........",
    "......bccbbab.......",
    ".......bbbbba.......",
    "......b.bbba........",
    ".....b..abba........",
    ".......acccca.......",
    ".......abbbba.......",
    "........abba........",
    ".......a....a.......",
    "........a..a........",
];

/// A beetle's domed wing cases, shut over its back.
#[rustfmt::skip]
pub const BEETLE_SHELL_SHUT: [&str; 18] = [
    "......aaaaaaaa......",
    "....aacccaacbbaa....",
    "...accccbaacbbbba...",
    "...accbbbaabbbbbba..",
    "..acbbbbbaabbbbbbba.",
    "..acbbbbbaabbbbbbba.",
    "..abbbbbbaabbbbbbba.",
    "..abbbbbbaabbbbbbaa.",
    "...abbbbbaabbbbbaa..",
    "...aabbbbaabbbbaaa..",
    "....aaaaaaaaaaaa....",
    "....acccbbbbbbaa....",
    ".....abbbbbbbaa.....",
    ".......abbbaa.......",
    "........aaa.........",
    "....................",
    "....................",
    "....................",
];

/// A beetle's wing cases lifted apart in flight.
#[rustfmt::skip]
pub const BEETLE_SHELL_OPEN: [&str; 18] = [
    "....aaaa....aaaa....",
    "...acccba..accbba...",
    "..accbbba..abbbbba..",
    "..acbbbba..abbbbba..",
    ".acbbbbba..abbbbbba.",
    ".acbbbbba..abbbbbba.",
    ".abbbbbba..abbbbbba.",
    ".abbbbbba..abbbbbaa.",
    "..abbbbba..abbbbaa..",
    "..aabbbaa..aabbaa...",
    "....aaaaaaaaaaaa....",
    "....acccbbbbbbaa....",
    ".....abbbbbbbaa.....",
    ".......abbbaa.......",
    "........aaa.........",
    "....................",
    "....................",
    "....................",
];

/// A beetle's pincers, eyes and legs (step A).
#[rustfmt::skip]
pub const BEETLE_JAWS_A: [&str; 18] = [
    "....................",
    "....................",
    "....................",
    "....................",
    ".b................b.",
    "b..................b",
    "....................",
    ".b................b.",
    "b..................b",
    "....................",
    ".b................b.",
    "b..................b",
    ".......c....c.......",
    "......cb....ba......",
    ".....cb......ba.....",
    ".....b........b.....",
    "......b......b......",
    ".......a....a.......",
];

/// A beetle's pincers, eyes and legs (step B).
#[rustfmt::skip]
pub const BEETLE_JAWS_B: [&str; 18] = [
    "....................",
    "....................",
    "....................",
    ".b................b.",
    "b..................b",
    "....................",
    ".b................b.",
    "b..................b",
    "....................",
    ".b................b.",
    "b..................b",
    "....................",
    ".......c....c.......",
    "......cb....ba......",
    ".....cb......ba.....",
    ".....b........b.....",
    "......b......b......",
    ".......a....a.......",
];

/// A hit beetle: its cases split, glowing copper from inside, the
/// pincers scorched.
#[rustfmt::skip]
pub const BEETLE_CRACKS: [&str; 18] = [
    "....................",
    "....................",
    ".......a.....a......",
    "......ac....ac......",
    "....aac....ab.......",
    "...acc....acb.......",
    "....a.....cb........",
    ".......a..ba........",
    "......acb.a.........",
    ".....acb............",
    "....................",
    "....................",
    ".......a....a.......",
    "......ab....ba......",
    ".....ab......aa.....",
    ".....a........a.....",
    "......a......a......",
    ".......a....a.......",
];

/// The ship flying level, nose up: swept wings, gun pods, the engine
/// block under the canopy.
#[rustfmt::skip]
pub const SHIP_LEVEL: [&str; 20] = [
    ".........cb.........",
    "........cbba........",
    "........cbba........",
    ".......cbbbba.......",
    ".......cb..ba.......",
    ".......cb..ba.......",
    "......cbb..bba......",
    "......cbbbbbba......",
    ".....cbbbbbbbba.....",
    "..c.cbbbbbbbbbba.a..",
    "..ccbbbbbbbbbbbbaa..",
    ".cbccbbbbbbbbbbabba.",
    ".cbbbcbbbbbbbbabbba.",
    "cbbbbbcbbbbbbabbbbba",
    "cbbbbaacbbbbaabbbbba",
    "abbaa..cbbbba..aabba",
    ".aa...acbbbbaa...aa.",
    "......abbbbbaa......",
    ".......aabbaa.......",
    "....................",
];

/// The ship banking left: the left wing dips toward the light.
#[rustfmt::skip]
pub const SHIP_BANK_LEFT: [&str; 20] = [
    ".........cb.........",
    "........cbba........",
    "........cbba........",
    ".......cbbbba.......",
    ".......cb..ba.......",
    ".......cb..ba.......",
    "......cbb..bba......",
    "......cbbbbbba......",
    "......cbbbbbbba.....",
    "....c.cbbbbbbbba.a..",
    "....cccbbbbbbbbbaa..",
    "...cccccbbbbbbbaaba.",
    "...cccccbbbbbbaabba.",
    "..ccccccbbbbbaabbbba",
    "..cccbaacbbbaaabbbaa",
    "..abba.acbbba..aaaaa",
    "...aa..acbbbaa...aa.",
    "......abbbbbaa......",
    ".......aabbaa.......",
    "....................",
];

/// The ship banking right: the right wing lifts into shade.
#[rustfmt::skip]
pub const SHIP_BANK_RIGHT: [&str; 20] = [
    ".........cb.........",
    "........cbba........",
    "........cbba........",
    ".......cbbbba.......",
    ".......cb..ba.......",
    ".......cb..ba.......",
    "......cbb..bba......",
    "......cbbbbbba......",
    ".....cbbbbbbba......",
    "..c.cbbbbbbbba.a....",
    "..ccbbbbbbbbbaaa....",
    ".cbccbbbbbbbaaaaa...",
    ".cbbbcbbbbbbaaaaa...",
    "cbbbbbcbbbbbaaaaaa..",
    "cbbbbaacbbbaaaaaaa..",
    "abbaa..cbbbaa.aaaa..",
    ".aa...acbbbaa..aa...",
    "......abbbbbaa......",
    ".......aabbaa.......",
    "....................",
];

/// The canopy, wing stripes and nozzles, flying level.
#[rustfmt::skip]
pub const SHIP_TRIM_LEVEL: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    ".........cb.........",
    ".........ba.........",
    ".........ba.........",
    "....................",
    "....................",
    "....................",
    "....................",
    ".....b........a.....",
    "....bb........ab....",
    "...bb..........ab...",
    "....................",
    "....................",
    "....................",
    "....................",
    "........aaaa........",
    "....................",
];

/// The trim, banking left.
#[rustfmt::skip]
pub const SHIP_TRIM_LEFT: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    ".........cb.........",
    ".........ba.........",
    ".........ba.........",
    "....................",
    "....................",
    "....................",
    "....................",
    "......b.......a.....",
    ".....bb.......aa....",
    "....bb.........aa...",
    "....................",
    "....................",
    "....................",
    "....................",
    "........aaaa........",
    "....................",
];

/// The trim, banking right.
#[rustfmt::skip]
pub const SHIP_TRIM_RIGHT: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    ".........cb.........",
    ".........ba.........",
    ".........ba.........",
    "....................",
    "....................",
    "....................",
    "....................",
    ".....b.......a......",
    "....bb.......aa.....",
    "...bb.........aa....",
    "....................",
    "....................",
    "....................",
    "....................",
    "........aaaa........",
    "....................",
];
