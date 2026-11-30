//! The Rally art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the sprite's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Cars face up the road. Kept one row per line (no rustfmt) so they
//! read as pictures.

/// A car body, 12 x 16 like its hit box: bonnet up, a light roof stripe.
/// The player's rally car and plain traffic and changers share it.
#[rustfmt::skip]
pub const CAR: [&str; 16] = [
    "...cccccc...",
    "..cbbbbbba..",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbcccbbba.",
    ".cbbcccbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".abbbbbbbba.",
    "..abbbbbba..",
    "...aaaaaa...",
];

/// Tyres, windscreen and rear window over [`CAR`] (`palette::GLASS`).
#[rustfmt::skip]
pub const GLASS: [&str; 16] = [
    "............",
    "............",
    "a..........a",
    "a..........a",
    "a..ccbbbb..a",
    "...cbbbbbb..",
    "............",
    "............",
    "............",
    "............",
    "...bbbbbbb..",
    "a..........a",
    "a..........a",
    "a..........a",
    "............",
    "............",
];

/// [`CAR`] a quarter turn round (bonnet right), for a spin.
#[rustfmt::skip]
pub const CAR_SIDE: [&str; 12] = [
    "................",
    "..accccccccccc..",
    ".abbbbbbbbbbbbc.",
    "abbbbbbbbbbbbbbc",
    "abbbbbbccbbbbbbc",
    "abbbbbbccbbbbbbc",
    "abbbbbbccbbbbbbc",
    "abbbbbbbbbbbbbbc",
    "abbbbbbbbbbbbbbc",
    ".abbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
    "................",
];

/// [`GLASS`] a quarter turn round.
#[rustfmt::skip]
pub const GLASS_SIDE: [&str; 12] = [
    "..aaa......aaa..",
    "................",
    "................",
    ".....b....cc....",
    ".....b....bc....",
    ".....b....bb....",
    ".....b....bb....",
    ".....b....bb....",
    ".....b....bb....",
    ".....b....b.....",
    "................",
    "..aaa......aaa..",
];

/// A racer: a pointed nose, twin stripes and a rear wing, 12 x 16.
#[rustfmt::skip]
pub const RACER: [&str; 16] = [
    "....cccc....",
    "...cbbbba...",
    "..cbbbbbba..",
    "..cbbbbbba..",
    ".cbbbbbbbba.",
    ".cbbbbbbbba.",
    ".cbcbbbbcba.",
    ".cbcbbbbcba.",
    ".cbcbbbbcba.",
    ".cbcbbbbcba.",
    ".cbbbbbbbba.",
    ".abbbbbbbba.",
    "..abbbbbba..",
    "cccccccccccb",
    "abbbbbbbbbba",
    ".aaa....aaa.",
];

/// Tyres and a low canopy over [`RACER`].
#[rustfmt::skip]
pub const RACER_GLASS: [&str; 16] = [
    "............",
    "............",
    "............",
    "a..........a",
    "a...cbbb...a",
    "a...bbbb...a",
    "............",
    "............",
    "............",
    "............",
    "a..........a",
    "a..........a",
    "a..........a",
    "............",
    "............",
    "............",
];

/// A truck, 14 x 26: a cab, then a slatted wooden cargo box.
#[rustfmt::skip]
pub const TRUCK: [&str; 26] = [
    "...cccccccc...",
    "..cbbbbbbbbba.",
    "..cbbbbbbbbba.",
    "..cbbbbbbbbba.",
    "..cbbbbbbbbba.",
    "..abbbbbbbbaa.",
    "...aaaaaaaaa..",
    "cccccccccccccb",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "caaaaaaaaaaaaa",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "caaaaaaaaaaaaa",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "caaaaaaaaaaaaa",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    "abbbbbbbbbbbba",
    "aaaaaaaaaaaaaa",
];

/// The truck's windscreen and front wheels.
#[rustfmt::skip]
pub const TRUCK_GLASS: [&str; 26] = [
    "..............",
    "..............",
    "...ccbbbbbbb..",
    "...cbbbbbbbb..",
    ".a..........a.",
    ".a..........a.",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// A fuel can, 10 x 12: a handle and a cross on the side.
#[rustfmt::skip]
pub const CAN: [&str; 12] = [
    "..cccc....",
    "..c..b....",
    "cccccccbb.",
    "cbbbbbbbba",
    "cbcbbbbcba",
    "cbbcbbcbba",
    "cbbbccbbba",
    "cbbbccbbba",
    "cbbcbbcbba",
    "cbcbbbbcba",
    "abbbbbbbba",
    ".aaaaaaaa.",
];

/// An oil slick, 16 x 10, with a sheen.
#[rustfmt::skip]
pub const OIL: [&str; 10] = [
    "....aaaaaa......",
    "..aaaaaaaaaaa...",
    ".aaabbaaaaaaaa..",
    "aaabccbaaaaaaaa.",
    "aaaabbaaaaaaaaaa",
    ".aaaaaaaaabbaaaa",
    "..aaaaaaaabcbaa.",
    "...aaaaaaaabaa..",
    ".....aaaaaaaa...",
    ".......aaaa.....",
];

/// A tree seen from above, 14 x 13.
#[rustfmt::skip]
pub const TREE: [&str; 13] = [
    ".....cccc.....",
    "...ccbbbbcc...",
    "..cbbbcbbbba..",
    ".cbbcbbbbbbba.",
    ".cbbbbbbcbbba.",
    "cbbbbbbbbbbbba",
    "cbbcbbbbbbbbba",
    "cbbbbbbbbcbbba",
    "cbbbbbbbbbbbaa",
    ".abbbcbbbbbaa.",
    ".abbbbbbbbbaa.",
    "..aabbbbbaaa..",
    "...aaaaaaaa...",
];

/// A low bush, 10 x 7.
#[rustfmt::skip]
pub const BUSH: [&str; 7] = [
    "..ccc.cc..",
    ".cbbbcbbc.",
    "cbbcbbbbba",
    "cbbbbbcbba",
    "abbbbbbbba",
    ".aabbbbaa.",
    "...aaaa...",
];

/// A cactus, 9 x 14.
#[rustfmt::skip]
pub const CACTUS: [&str; 14] = [
    "...cb....",
    "..cbba...",
    "..cbba...",
    "..cbba.c.",
    "c.cbba.ba",
    "cbcbba.ba",
    "cbcbbacba",
    "abcbbabba",
    ".acbbaaa.",
    "..cbba...",
    "..cbba...",
    "..cbba...",
    "..cbba...",
    "..aaaa...",
];

/// A rock, 10 x 8.
#[rustfmt::skip]
pub const ROCK: [&str; 8] = [
    "...ccc....",
    "..cbbbcc..",
    ".cbbbbbbc.",
    "cbbbbbbbba",
    "cbbbbbbbba",
    ".bbbbbbbaa",
    ".abbbbaaa.",
    "..aaaaa...",
];

/// A racer coming from behind: an arrow up at the bottom edge, 9 x 7.
#[rustfmt::skip]
pub const ARROW: [&str; 7] = [
    "....c....",
    "...cba...",
    "..cbbba..",
    ".cbbbbba.",
    "aaabbbaaa",
    "..abbba..",
    "..aaaaa..",
];

/// A tiny car for the lives box, 7 x 9.
#[rustfmt::skip]
pub const LIFE: [&str; 9] = [
    "..ccc..",
    ".cbbba.",
    "acbbbaa",
    ".cbbba.",
    ".cbcba.",
    ".cbbba.",
    "acbbbaa",
    ".abbba.",
    "..aaa..",
];
