//! The swarm's large art: the three bugs (wasp, beetle, mite), the queen
//! moth and the sprayer, as rows of `.abc` letters, one field pixel each,
//! lit from the top left. Drafted from mirrored halves on a preview sheet
//! and corrected by hand there; the keyline comes from the blitter.

/// A wasp's wings spread wide (under the body).
#[rustfmt::skip]
pub const WASP_WINGS_SPREAD: [&str; 18] = [
    "........................",
    "........................",
    "........................",
    "........................",
    ".aa..................aa.",
    "abbaa..............aabba",
    "abbbbaa..........aabbbba",
    ".abbbbbaa......aabbbbba.",
    ".aabbbbbbaa..aabbbbbbaa.",
    "...aabbbbbbaabbbbbbaa...",
    ".....aaabbbaabbbaaa.....",
    "........aaa..aaa........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// A wasp's wings raised, seen short from above.
#[rustfmt::skip]
pub const WASP_WINGS_RAISED: [&str; 18] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "......aa........aa......",
    ".....abba......abba.....",
    "....abbbba....abbbba....",
    "....abbbbba..abbbbba....",
    ".....aaaabbaabbaaaa.....",
    "........aaa..aaa........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// A wasp's striped body, head down, legs in step A.
#[rustfmt::skip]
pub const WASP_BODY_A: [&str; 18] = [
    "...........cb...........",
    "..........cbba..........",
    ".........cbbbba.........",
    ".........aaaaaa.........",
    "........cbbbbbba........",
    "........cbbbbbba........",
    "........aaaaaaaa........",
    "........cbbbbbba........",
    ".........cbbbba.........",
    "..........aaaa..........",
    ".........cbbbba.........",
    ".......b.cbbbba.b.......",
    "......b...abba...b......",
    "......b.aacbbbaa.b......",
    ".....b..aabbbbaa..b.....",
    ".........abbbba.........",
    "..........a..a..........",
    "........................",
];

/// A wasp's striped body, head down, legs in step B.
#[rustfmt::skip]
pub const WASP_BODY_B: [&str; 18] = [
    "...........cb...........",
    "..........cbba..........",
    ".........cbbbba.........",
    ".........aaaaaa.........",
    "........cbbbbbba........",
    "........cbbbbbba........",
    "........aaaaaaaa........",
    "........cbbbbbba........",
    ".........cbbbba.........",
    "..........aaaa..........",
    ".........cbbbba.........",
    "......bb.cbbbba.bb......",
    ".....b....abba....b.....",
    ".....b..aacbbbaa..b.....",
    "........aabbbbaa........",
    ".........abbbba.........",
    "..........a..a..........",
    "........................",
];

/// A beetle's shell and head, legs in step A, jaws shut.
#[rustfmt::skip]
pub const BEETLE_SHELL_A_SHUT: [&str; 18] = [
    "........................",
    ".........cbbbba.........",
    "...a...ccbbbbbbaa...a...",
    "....a.cbbbbbbbbbba.a....",
    ".....cbbbbbbbbbbbba.....",
    ".....cbbbbbbbbbbbba.....",
    "....cbbbbbbbbbbbbbba....",
    "..aacbbbbbbbbbbbbbbaaa..",
    ".a..cbbbbbbbbbbbbbaa..a.",
    "....bbbbbbbbbbbbbbaa....",
    "....abbbbbbbbbbbbbaa....",
    ".....aabbbbbbbbbbaa.....",
    ".....aaaaaaaaaaaaaa.....",
    "....a..aaaaaaaaaa..a....",
    "....a....cbbbba....a....",
    ".........babbab.........",
    "........b......b........",
    ".........cb..bb.........",
];

/// A beetle's shell and head, legs in step A, jaws open.
#[rustfmt::skip]
pub const BEETLE_SHELL_A_OPEN: [&str; 18] = [
    "........................",
    ".........cbbbba.........",
    "...a...ccbbbbbbaa...a...",
    "....a.cbbbbbbbbbba.a....",
    ".....cbbbbbbbbbbbba.....",
    ".....cbbbbbbbbbbbba.....",
    "....cbbbbbbbbbbbbbba....",
    "..aacbbbbbbbbbbbbbbaaa..",
    ".a..cbbbbbbbbbbbbbaa..a.",
    "....bbbbbbbbbbbbbbaa....",
    "....abbbbbbbbbbbbbaa....",
    ".....aabbbbbbbbbbaa.....",
    ".....aaaaaaaaaaaaaa.....",
    "....a..aaaaaaaaaa..a....",
    "....a....cbbbba....a....",
    ".........babbab.........",
    "........b......b........",
    ".......c........b.......",
];

/// A beetle's shell and head, legs in step B, jaws shut.
#[rustfmt::skip]
pub const BEETLE_SHELL_B_SHUT: [&str; 18] = [
    "........................",
    ".........cbbbba.........",
    ".......ccbbbbbbaa.......",
    "....a.cbbbbbbbbbba.a....",
    "...a.cbbbbbbbbbbbba.a...",
    ".....cbbbbbbbbbbbba.....",
    ".aa.cbbbbbbbbbbbbbba.aa.",
    "...acbbbbbbbbbbbbbbaa...",
    "....cbbbbbbbbbbbbbaa....",
    "....bbbbbbbbbbbbbbaa....",
    "....abbbbbbbbbbbbbaa....",
    ".....aabbbbbbbbbbaa.....",
    "....aaaaaaaaaaaaaaaa....",
    "...a...aaaaaaaaaa...a...",
    ".........cbbbba.........",
    ".........babbab.........",
    "........b......b........",
    ".........cb..bb.........",
];

/// A beetle's shell and head, legs in step B, jaws open.
#[rustfmt::skip]
pub const BEETLE_SHELL_B_OPEN: [&str; 18] = [
    "........................",
    ".........cbbbba.........",
    ".......ccbbbbbbaa.......",
    "....a.cbbbbbbbbbba.a....",
    "...a.cbbbbbbbbbbbba.a...",
    ".....cbbbbbbbbbbbba.....",
    ".aa.cbbbbbbbbbbbbbba.aa.",
    "...acbbbbbbbbbbbbbbaa...",
    "....cbbbbbbbbbbbbbaa....",
    "....bbbbbbbbbbbbbbaa....",
    "....abbbbbbbbbbbbbaa....",
    ".....aabbbbbbbbbbaa.....",
    "....aaaaaaaaaaaaaaaa....",
    "...a...aaaaaaaaaa...a...",
    ".........cbbbba.........",
    ".........babbab.........",
    "........b......b........",
    ".......c........b.......",
];

/// A beetle's wing seam, collar and glints.
#[rustfmt::skip]
pub const BEETLE_DETAIL: [&str; 18] = [
    "........................",
    "........................",
    "...........a............",
    "........c..a............",
    ".......cc..a............",
    ".......c...a............",
    "...........a....c.......",
    "...........a............",
    "...........a............",
    "...........a............",
    "...........a............",
    "...........a............",
    "......aaaaaaaaaaaa......",
    ".......aaaaaaaaaa.......",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// A mite's round body, legs in step A.
#[rustfmt::skip]
pub const MITE_BODY_A: [&str; 18] = [
    "........................",
    "....aa....cbba....aa....",
    "......a.ccbbbbaa.a......",
    ".......cbcbbbbbba.......",
    "....aacccbbbbbbbbaaa....",
    "...a..cbbbbbbbbbba..a...",
    "......cbbbbbbbbbba......",
    ".....abbbbbbbbbbbaa.....",
    "....a.abbbbbbbbbaa.a....",
    "...a...abbbbbbbba...a...",
    "......a.aabbbbaa.a......",
    ".....a....aaaa....a.....",
    ".....a...abbbba...a.....",
    "..........abba..........",
    "..........a..a..........",
    "........................",
    "........................",
    "........................",
];

/// A mite's round body, legs in step B.
#[rustfmt::skip]
pub const MITE_BODY_B: [&str; 18] = [
    "........................",
    "..........cbba..........",
    "....a...ccbbbbaa...a....",
    ".....aacbcbbbbbbaaa.....",
    "......cccbbbbbbbba......",
    ".....acbbbbbbbbbbaa.....",
    "...aa.cbbbbbbbbbba.aa...",
    "......bbbbbbbbbbba......",
    ".....aabbbbbbbbbaaa.....",
    "....a..abbbbbbbba..a....",
    "....a...aabbbbaa...a....",
    "......a...aaaa...a......",
    "......a..abbbba..a......",
    ".....a....abba....a.....",
    "..........a..a..........",
    "........................",
    "........................",
    "........................",
];

/// A mite's eyes looking right.
#[rustfmt::skip]
pub const MITE_EYES_RIGHT: [&str; 18] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........cc..cc.........",
    ".........ca..ca.........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// A mite's eyes looking left.
#[rustfmt::skip]
pub const MITE_EYES_LEFT: [&str; 18] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........cc..cc.........",
    ".........ac..ac.........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The queen moth's wings spread, tails trailing.
#[rustfmt::skip]
pub const QUEEN_WINGS_SPREAD: [&str; 20] = [
    "....................................",
    ".aaa............................aaa.",
    "acccaaa......................aaabbba",
    "acbbbbbaaa................aaabbbbbba",
    ".acbbbbbbbaaa..........aaabbbbbbbba.",
    ".abbbbbbbbbbbaa......aabbbbbbbbbbba.",
    "..abbbbbbbbbbbbaa..aabbbbbbbbbbbba..",
    "..aabbbbbbbbbbbba..abbbbbbbbbbbbaa..",
    "....aaabbbbbbbbba..abbbbbbbbbaaa....",
    "......abbbbbbbbba..abbbbbbbbba......",
    ".....abbbbbbbbbba..abbbbbbbbbba.....",
    ".....abbbbbbbbbaa..aabbbbbbbbba.....",
    "......abbbbbbbaa....aabbbbbbba......",
    "......abbbbbbaa......aabbbbbba......",
    ".......abbbbaa........aabbbba.......",
    ".......abbba............abbba.......",
    "......abba................abba......",
    "......aba..................aba......",
    ".....aba....................aba.....",
    ".....aa......................aa.....",
];

/// The queen moth's furry body, feelers and eyespots (wings spread).
#[rustfmt::skip]
pub const QUEEN_BODY_SPREAD: [&str; 20] = [
    "....................................",
    "....................................",
    "................cbba................",
    "...............cbbbba...............",
    "........bb.....cbbbba.....bb........",
    ".......bccb....bbbbba....bccb.......",
    "........bb.....abbbaa.....bb........",
    "................cbba................",
    "...............cbbbba...............",
    "...............abbbaa...............",
    "................abaa................",
    "................cbba................",
    "................abba................",
    "...............b.aa.b...............",
    "..............b......b..............",
    ".............b........b.............",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

/// The queen moth's wings swept, tails trailing.
#[rustfmt::skip]
pub const QUEEN_WINGS_SWEPT: [&str; 20] = [
    "....................................",
    "....................................",
    ".........aaa............aaa.........",
    "......aaacccaa........aabbbaaa......",
    "....aacbbbbbbbaa....aabbbbbbbbaa....",
    "...acbbbbbbbbbbba..abbbbbbbbbbbba...",
    "..acbbbbbbbbbbbba..abbbbbbbbbbbbba..",
    "..abbbbbbbbbbbbba..abbbbbbbbbbbbba..",
    "...aabbbbbbbbbbba..abbbbbbbbbbbaa...",
    ".....aabbbbbbbbba..abbbbbbbbbaa.....",
    "......abbbbbbbbba..abbbbbbbbba......",
    "......abbbbbbbbaa..aabbbbbbbba......",
    ".......abbbbbbaa....aabbbbbba.......",
    ".......abbbbbaa......aabbbbba.......",
    "........abbbaa........aabbba........",
    "........abba............abba........",
    ".......abba..............abba.......",
    ".......aba................aba.......",
    "......aba..................aba......",
    "......aa....................aa......",
];

/// The queen moth's furry body, feelers and eyespots (wings swept).
#[rustfmt::skip]
pub const QUEEN_BODY_SWEPT: [&str; 20] = [
    "....................................",
    "....................................",
    "................cbba................",
    "...............cbbbba...............",
    "...............cbbbba...............",
    "..........bb...bbbbba...bb..........",
    ".........bccb..abbbaa..bccb.........",
    "..........bb....cbba....bb..........",
    "...............cbbbba...............",
    "...............abbbaa...............",
    "................abaa................",
    "................cbba................",
    "................abba................",
    "...............b.aa.b...............",
    "..............b......b..............",
    ".............b........b.............",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

/// The sprayer's tank.
#[rustfmt::skip]
pub const SPRAYER_TANK: [&str; 16] = [
    "........................",
    "........................",
    "........................",
    "........................",
    ".......cccbbbbbbbba.....",
    ".....ccbbbbbbbbbbbbba...",
    "....cbbccbbbbbbbbbbbba..",
    "....cbcbbbbbbbbbbbbbba..",
    "....cbbbbbbbbbbbbbbbba..",
    "....bbbbbbbbbbbbbbbbba..",
    "....abbbbbbbbbbbbbbbaa..",
    ".....aaaaaaaaaaaaaaaa...",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The sprayer's nozzle, band, gauge and wheels (one turn).
#[rustfmt::skip]
pub const SPRAYER_TRIM_A: [&str; 16] = [
    "...........cb...........",
    "...........cb...........",
    "...........ba...........",
    "..........cbba..........",
    "........................",
    "........................",
    "........................",
    "....aaaaaaaaaaaaaaaaaa..",
    "........................",
    "................cb......",
    "................ba......",
    "........................",
    "....aaaa........aaaa....",
    "...abccba......abccba...",
    "...acbbca......acbbca...",
    "....aaaa........aaaa....",
];

/// The sprayer's nozzle, band, gauge and wheels (the next turn).
#[rustfmt::skip]
pub const SPRAYER_TRIM_B: [&str; 16] = [
    "...........cb...........",
    "...........cb...........",
    "...........ba...........",
    "..........cbba..........",
    "........................",
    "........................",
    "........................",
    "....aaaaaaaaaaaaaaaaaa..",
    "........................",
    "................cb......",
    "................ba......",
    "........................",
    "....aaaa........aaaa....",
    "...acbbca......acbbca...",
    "...abccba......abccba...",
    "....aaaa........aaaa....",
];
