//! The Crates art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), lit from the top left. Cell sprites are 16 x 16
//! and drawn at scale 2, so they fill the 32 px of the smallest cell; the
//! floor and wall tiles repeat across the board. Kept one row per line
//! (no rustfmt) so they read as pictures.

/// A floor tile (drawn at scale 2, so 16 px), its seam lit on the top
/// and left.
#[rustfmt::skip]
pub const FLOOR: [&str; 8] = [
    "cccccccb",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "cbbbbbba",
    "baaaaaaa",
];

/// A scuffed floor tile.
#[rustfmt::skip]
pub const FLOOR_WORN: [&str; 8] = [
    "cccccccb",
    "cbbbbbba",
    "cbbabbba",
    "cbbbabba",
    "cbbbbbba",
    "cbabbbba",
    "cbbbbbba",
    "baaaaaaa",
];

/// A cracked floor tile.
#[rustfmt::skip]
pub const FLOOR_CRACKED: [&str; 8] = [
    "cccccccb",
    "cbbbbbaa",
    "cbbbbaba",
    "cbbbaaba",
    "cbbabbba",
    "cbabbbba",
    "cbbbbbba",
    "baaaaaaa",
];

/// Two courses of bricks, the second offset by half a brick (drawn at
/// scale 2, so 32 x 16 px).
#[rustfmt::skip]
pub const BRICKS: [&str; 8] = [
    "cccccccaccccccca",
    "cbbbbbbacbbbbbba",
    "cbbbbbbacbbbbbba",
    "aaaaaaaaaaaaaaaa",
    "cccacccccccacccc",
    "bbbacbbbbbbacbbb",
    "bbbacbbbbbbacbbb",
    "aaaaaaaaaaaaaaaa",
];

/// A crate: a lit frame of planks, nails in the corners, boards with
/// seams and a diagonal brace.
#[rustfmt::skip]
pub const CRATE: [&str; 16] = [
    ".aaaaaaaaaaaaaa.",
    "acccccccccccccba",
    "acacbbbbbbbbcaba",
    "accbbbbbbbbbbbba",
    "acaaaaaaaaaaaaba",
    "acbbbbbbbbbbccba",
    "acbbbbbbbbccabba",
    "acaaaaaaccaaaaba",
    "acbbbbccabbbbbba",
    "acbbccabbbbbbbba",
    "acaaaaaaaaaaaaba",
    "accbbbbbbbbbbbba",
    "acacbbbbbbbbcaba",
    "abbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbba",
    ".aaaaaaaaaaaaaa.",
];

/// The lamp stripe a crate on a goal shows across its middle board.
#[rustfmt::skip]
pub const STRIPE: [&str; 2] = [
    "cccccccccccc",
    "bbbbbbbbbbbb",
];
/// Where the stripe goes on the crate (its top-left, in crate pixels).
pub const STRIPE_AT: (i32, i32) = (2, 7);

/// A goal pad: a glowing ring with corner marks.
#[rustfmt::skip]
pub const PAD: [&str; 16] = [
    "................",
    ".cc..........cc.",
    ".c............c.",
    "......aaaa......",
    ".....abbbba.....",
    "....abccccba....",
    "...abcbbbbcba...",
    "...abcbaabcba...",
    "...abcbaabcba...",
    "...abcbbbbcba...",
    "....abccccba....",
    ".....abbbba.....",
    "......aaaa......",
    ".c............c.",
    ".cc..........cc.",
    "................",
];

/// The worker facing down (towards you): cap, shirt, overalls, boots.
/// The face and hands are [`SKIN_DOWN`] on top.
#[rustfmt::skip]
pub const WORKER_DOWN: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "....accccbba....",
    "...acbbbbbbba...",
    "..aaaaaaaaaaaa..",
    "...a........a...",
    "...a........a...",
    "....a......a....",
    "...aabaaaabaa...",
    "..acbbcbbcbbba..",
    "..acbbcbbcbbba..",
    "...abbbbbbbba...",
    "...abbbaabbba...",
    "...abba..abba...",
    "..aabba..abbaa..",
    "..aaaaa..aaaaa..",
];

#[rustfmt::skip]
pub const SKIN_DOWN: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "....cccccccc....",
    "....cbabbabb....",
    ".....bbbbbb.....",
    "................",
    "................",
    ".c............c.",
    ".b............b.",
    "................",
    "................",
    "................",
    "................",
];

/// The worker facing up (away from you): the back of the cap, the
/// straps of the overalls.
#[rustfmt::skip]
pub const WORKER_UP: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "....accccbba....",
    "...acbbbbbbba...",
    "...acbbbbbbba...",
    "...aabbbbbbaa...",
    "....aaaaaaaa....",
    ".....a....a.....",
    "...aabbbbbbaa...",
    "..acbbbbbbbbba..",
    "..acbcbbbbcbba..",
    "...abcbbbbcba...",
    "...abbbaabbba...",
    "...abba..abba...",
    "..aabba..abbaa..",
    "..aaaaa..aaaaa..",
];

#[rustfmt::skip]
pub const SKIN_UP: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......bbbb......",
    "................",
    "................",
    ".c............c.",
    ".b............b.",
    "................",
    "................",
    "................",
    "................",
];

/// The worker facing right, walking (flipped for left).
#[rustfmt::skip]
pub const WORKER_SIDE: [&str; 16] = [
    "................",
    "....aaaaaa......",
    "...accccbba.....",
    "..acbbbbbbbaaa..",
    "..aaaaaaaaaaaaa.",
    "...aa......a....",
    "...aa.......a...",
    "....a.....a.....",
    "....aabbbaa.....",
    "...acbbbbbba....",
    "...acbbcbbba....",
    "...abbcbbbba....",
    "....abbbbba.....",
    "....abbaabba....",
    "...aabba.abbaa..",
    "...aaaa..aaaaa..",
];

#[rustfmt::skip]
pub const SKIN_SIDE: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....cccccc.....",
    ".....cbbbabb....",
    "......bbbb......",
    "................",
    "................",
    "................",
    ".......cb.......",
    "................",
    "................",
    "................",
    "................",
];

/// The worker facing right, leaning into a crate with both arms out
/// (flipped for left).
#[rustfmt::skip]
pub const WORKER_PUSH: [&str; 16] = [
    "................",
    ".....aaaaaa.....",
    "....accccbba....",
    "...acbbbbbbbaaa.",
    "...aaaaaaaaaaaaa",
    "....aa......a...",
    "....aa.......a..",
    ".....a.....a....",
    "....aabbbbaa....",
    "...acbbbbbbbbba.",
    "...acbbcbbbbbba.",
    "...abbcbbbaaaa..",
    "...abbbbbba.....",
    "..abbaabbba.....",
    ".aabba..abbaa...",
    ".aaaa...aaaaa...",
];

#[rustfmt::skip]
pub const SKIN_PUSH: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "......cccccc....",
    "......cbbbabb...",
    ".......bbbb.....",
    "................",
    "...............c",
    "...............b",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// A padlock for a level not open yet.
#[rustfmt::skip]
pub const LOCK: [&str; 10] = [
    "..aaaa..",
    ".ac..ba.",
    ".a....a.",
    ".a....a.",
    "aaaaaaaa",
    "acccccba",
    "acbaabba",
    "acbaabba",
    "abbbbbba",
    "aaaaaaaa",
];
