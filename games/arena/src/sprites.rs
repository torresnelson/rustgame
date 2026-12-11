//! The Arena art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the layer's three colours (dark, mid,
//! light; see `palette`), one floor pixel each, lit from the top left.
//! Actors are stacks of up to two layers ([`SpriteLayer`]): a body and
//! its trim, eyes or lamps, keyed in black as one by the blitter. Every
//! actor's art is centred on its hit circle and up to 4 px larger than
//! it on each side (`hit_box`); nothing is rotated or scaled at run
//! time: the robot has drawn front, back and side walks, the gun and
//! barrels drawn east, south-east and south (flipped for the rest).
//! Kept one row per line (no rustfmt) so they read as pictures.

use crate::palette;
use arena_core::{Kind, Power};
#[cfg(test)]
use arena_core::{PICKUP_RADIUS, PLAYER_RADIUS};
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

#[rustfmt::skip]
const ROBOT_FRONT_0_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...ccaaaaaacb...",
    "...ccaaaaaabb...",
    "....bcccccba....",
    ".cc.cccccccb.cb.",
    ".cb.ccccccbb.bb.",
    ".cb.cccccbbb.ba.",
    ".bb.bcccbbba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "....cba..cba....",
    "...ccba..ccba...",
    "...aaaa..aaaa...",
];

#[rustfmt::skip]
const ROBOT_FRONT_0_L1: [&str; 16] = [
    ".......c........",
    "......c.........",
    "................",
    ".....cbbbbb.....",
    ".....bbbbba.....",
    "................",
    "..c..c..........",
    ".......cb.......",
    ".......ba.......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const ROBOT_FRONT_1_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...ccaaaaaacb...",
    "...ccaaaaaabb...",
    "....bcccccba....",
    ".cc.cccccccb.cb.",
    ".cb.ccccccbb.bb.",
    ".cb.cccccbbb.ba.",
    ".bb.bcccbbba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "...ccba..cba....",
    "...aaaa..ccba...",
    ".........aaaa...",
];

#[rustfmt::skip]
const ROBOT_FRONT_3_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...ccaaaaaacb...",
    "...ccaaaaaabb...",
    "....bcccccba....",
    ".cc.cccccccb.cb.",
    ".cb.ccccccbb.bb.",
    ".cb.cccccbbb.ba.",
    ".bb.bcccbbba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "....cba..ccba...",
    "...ccba..aaaa...",
    "...aaaa.........",
];

#[rustfmt::skip]
const ROBOT_BACK_0_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...cccccccccb...",
    "...ccccccccbb...",
    "....bbbbbbba....",
    ".cc.cccccccb.cb.",
    ".cb.ccaaaabb.bb.",
    ".cb.ccaaaabb.ba.",
    ".bb.bcaaaaba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "....cba..cba....",
    "...ccba..ccba...",
    "...aaaa..aaaa...",
];

#[rustfmt::skip]
const ROBOT_BACK_0_L1: [&str; 16] = [
    ".......c........",
    "......c.........",
    "................",
    "................",
    "................",
    "................",
    "..c..c..........",
    "......cbbc......",
    "......abba......",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const ROBOT_BACK_1_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...cccccccccb...",
    "...ccccccccbb...",
    "....bbbbbbba....",
    ".cc.cccccccb.cb.",
    ".cb.ccaaaabb.bb.",
    ".cb.ccaaaabb.ba.",
    ".bb.bcaaaaba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "...ccba..cba....",
    "...aaaa..ccba...",
    ".........aaaa...",
];

#[rustfmt::skip]
const ROBOT_BACK_3_L0: [&str; 16] = [
    ".......ab.......",
    ".....ccccbb.....",
    "....cccccccb....",
    "...cccccccccb...",
    "...ccccccccbb...",
    "....bbbbbbba....",
    ".cc.cccccccb.cb.",
    ".cb.ccaaaabb.bb.",
    ".cb.ccaaaabb.ba.",
    ".bb.bcaaaaba.ba.",
    ".ba.abbbbbaa.aa.",
    "....aabbbbaa....",
    "....cba..cba....",
    "....cba..ccba...",
    "...ccba..aaaa...",
    "...aaaa.........",
];

#[rustfmt::skip]
const ROBOT_SIDE_0_L0: [&str; 16] = [
    "........ab......",
    "......ccccb.....",
    ".....ccccccbb...",
    "....caaacccccb..",
    "....caaaccccbb..",
    ".....bccccbba...",
    ".....cccccbb....",
    ".....bccbbbb....",
    ".....bccbbba....",
    ".....bccbbba....",
    ".....abcaaaa....",
    ".....aabbbaa....",
    "......cbba......",
    "......cbba......",
    ".....ccbba......",
    ".....aaaaa......",
];

#[rustfmt::skip]
const ROBOT_SIDE_0_L1: [&str; 16] = [
    "........c.......",
    ".......c........",
    "................",
    ".....bba........",
    ".....aab........",
    "................",
    "......c.........",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const ROBOT_SIDE_1_L0: [&str; 16] = [
    "........ab......",
    "......ccccb.....",
    ".....ccccccbb...",
    "....caaacccccb..",
    "....caaaccccbb..",
    ".....bccccbba...",
    ".....cccccbb....",
    ".....bccbbbb....",
    ".....bccbbba....",
    ".....bccbbba....",
    ".....abcaaaa....",
    ".....aabbbaa....",
    ".....cba.ba.....",
    "....cba..cba....",
    "...ccba...cba...",
    "...aaaa...aaa...",
];

#[rustfmt::skip]
const ROBOT_SIDE_3_L0: [&str; 16] = [
    "........ab......",
    "......ccccb.....",
    ".....ccccccbb...",
    "....caaacccccb..",
    "....caaaccccbb..",
    ".....bccccbba...",
    ".....cccccbb....",
    ".....bccbbbb....",
    ".....bccbbba....",
    ".....bccbbba....",
    ".....abcaaaa....",
    ".....aabbbaa....",
    "......cbba......",
    ".....cba.ba.....",
    ".....cba.cba....",
    ".....aaa.aaa....",
];

#[rustfmt::skip]
const SLIME_0_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".....ccccbb.....",
    "...cccccbbbbb...",
    "..ccccbbbbbbbb..",
    ".cccbbbbbbbbbbb.",
    ".ccbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".bbbbbbbbbbbbba.",
    ".bbbbbbbbbbbbaa.",
    ".abbbbbbbbbbbaa.",
    ".aabbbbbbbbbaaa.",
    "..aaabbbbbaaaa..",
    "....aaaaaaaa....",
];

#[rustfmt::skip]
const SLIME_0_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....bb.........",
    "....b...........",
    "................",
    "....cc...cc.....",
    "....ca...ca.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const SLIME_1_L0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "....cccccbbb....",
    "..ccccccbbbbbb..",
    ".cccbbbbbbbbbbb.",
    "ccbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "bbbbbbbbbbbbbbaa",
    "bbbbbbbbbbbbbbaa",
    "abbbbbbbbbbbbaaa",
    ".aaabbbbbbbbaaa.",
    "..aaaaaaaaaaaa..",
];

#[rustfmt::skip]
const SLIME_1_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....bb.........",
    "....b...........",
    "................",
    "....cc....cc....",
    "....ca....ca....",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const SLIME_3_L0: [&str; 16] = [
    "................",
    "................",
    "......cccb......",
    ".....ccccbb.....",
    "....cccbbbbb....",
    "...cccbbbbbbb...",
    "...ccbbbbbbbb...",
    "..ccbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..cbbbbbbbbbba..",
    "..bbbbbbbbbbba..",
    "..bbbbbbbbbbaa..",
    "..abbbbbbbbbaa..",
    "..aabbbbbbbaaa..",
    "...aaabbbbaaa...",
    ".....aaaaaa.....",
];

#[rustfmt::skip]
const SLIME_3_L1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "......bb........",
    ".....b..........",
    "................",
    "....cc...cc.....",
    "....ca...ca.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const DRONE_0_L0: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "....cccbbb....",
    "...ccbbbbba...",
    "..ccbbbbbbba..",
    ".ccbbaaaabbba.",
    ".cbbaaccaabba.",
    ".cbbacbbaabba.",
    ".bbbbaaaabbba.",
    "..bbbbbbbbaa..",
    "...abbbbbaa...",
    ".....aaaa.....",
    "..............",
];

#[rustfmt::skip]
const DRONE_0_L1: [&str; 14] = [
    "abbbbbbbbbbbba",
    "......ab......",
    "......ab......",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "...a......a...",
    "..............",
];

#[rustfmt::skip]
const DRONE_1_L0: [&str; 14] = [
    "..............",
    "..............",
    "..............",
    "..............",
    "....cccbbb....",
    "...ccbbbbba...",
    "..ccbbbbbbba..",
    ".ccbbaaaabbba.",
    ".cbbaaccaabba.",
    ".cbbacbbaabba.",
    ".bbbbaaaabbba.",
    "..bbbbbbbbaa..",
    "...abbbbbaa...",
    ".....aaaa.....",
];

#[rustfmt::skip]
const DRONE_1_L1: [&str; 14] = [
    "..............",
    "...abbbbbba...",
    "......ab......",
    "......ab......",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "....a....a....",
    "..............",
];

#[rustfmt::skip]
const DRONE_2_L1: [&str; 14] = [
    "..............",
    ".....abba.....",
    "......ab......",
    "......ab......",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "....a....a....",
    "..............",
];

#[rustfmt::skip]
const DRONE_3_L1: [&str; 14] = [
    "..abbbbbbbba..",
    "......ab......",
    "......ab......",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
    "...a......a...",
    "..............",
];

#[rustfmt::skip]
const BLOB_0_L0: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    ".......ccccbb.......",
    ".....cccccbbbbb.....",
    "....ccccbbbbbbbb....",
    "...cccbbbbbbbbbbb...",
    "..cccbbbbbbbbbbbba..",
    "..ccbbbbbbbbbbbbba..",
    ".ccbbbbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbba.",
    ".cbbbbaabbbbaabbbba.",
    ".bbbbaaabbbaaabbbaa.",
    ".bbbbaaabbbaaabbbaa.",
    ".abbbbabbbbbabbbaaa.",
    "..abbbbbbbbbbbbaaa..",
    "...aabbbbbbbbbaaa...",
    ".....aaaaaaaaaa.....",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BLOB_0_L1: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".....bb.............",
    "....................",
    "....................",
    "......cc....cc......",
    "......ca....ca......",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BLOB_1_L0: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "......ccccbb........",
    "....cccccbbbbb......",
    "...ccccbbbbbbbb.....",
    "..cccbbbbbbbbbbb....",
    ".cccbbbbbbbbbbbba...",
    ".ccbbbbbbbbbbbbba...",
    "ccbbbbbbbbbbbbbbba..",
    "cbbbbbbbbbbbbbbbba..",
    "cbbbbaabbbbaabbbba..",
    "bbbbaaabbbaaabbbaa..",
    ".bbbbaaabbbaaabbbaa.",
    ".abbbbabbbbbabbbaaa.",
    "..abbbbbbbbbbbbaaa..",
    "...aabbbbbbbbbaaa...",
    ".....aaaaaaaaaa.....",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BLOB_1_L1: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....bb..............",
    "....................",
    "....................",
    ".....cc....cc.......",
    ".....ca....ca.......",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BLOB_3_L0: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "........ccccbb......",
    "......cccccbbbbb....",
    ".....ccccbbbbbbbb...",
    "....cccbbbbbbbbbbb..",
    "...cccbbbbbbbbbbbba.",
    "...ccbbbbbbbbbbbbba.",
    ".ccbbbbbbbbbbbbbbba.",
    ".cbbbbbbbbbbbbbbbba.",
    ".cbbbbaabbbbaabbbba.",
    ".bbbbaaabbbaaabbbaa.",
    ".bbbbaaabbbaaabbbaa.",
    ".abbbbabbbbbabbbaaa.",
    "..abbbbbbbbbbbbaaa..",
    "...aabbbbbbbbbaaa...",
    ".....aaaaaaaaaa.....",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BLOB_3_L1: [&str; 20] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "......bb............",
    "....................",
    "....................",
    ".......cc....cc.....",
    ".......ca....ca.....",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
];

#[rustfmt::skip]
const BIT_0_L0: [&str; 10] = [
    "..........",
    "...cccb...",
    "..ccbbbb..",
    ".ccbbbbbb.",
    ".cbbbbbba.",
    ".bbbbbbba.",
    ".bbbbbbaa.",
    ".abbbbbaa.",
    "..aaaaaa..",
    "..........",
];

#[rustfmt::skip]
const BIT_0_L1: [&str; 10] = [
    "..........",
    "..........",
    "..........",
    "..........",
    "...c..c...",
    "...a..a...",
    "..........",
    "..........",
    "..........",
    "..........",
];

#[rustfmt::skip]
const BIT_1_L0: [&str; 10] = [
    "..........",
    "..........",
    "...cccb...",
    ".cccbbbbb.",
    "ccbbbbbbba",
    "cbbbbbbbba",
    "bbbbbbbbaa",
    "abbbbbbbaa",
    ".aaaaaaaa.",
    "..........",
];

#[rustfmt::skip]
const BIT_1_L1: [&str; 10] = [
    "..........",
    "..........",
    "..........",
    "..........",
    "..........",
    "...c..c...",
    "...a..a...",
    "..........",
    "..........",
    "..........",
];

#[rustfmt::skip]
const TURRET_0_L0: [&str; 16] = [
    "................",
    "..ccccccccccbb..",
    ".ccbbbbbbbbbbba.",
    ".cbbbbbbbbbbbba.",
    ".cbbbacccbabbba.",
    ".cbbacccbbbabba.",
    ".cbbaccbbbbabba.",
    ".cbbacbbbbbabba.",
    ".cbbabbbbbbabba.",
    ".cbbabbbbbaabba.",
    ".cbbaabbbaaabba.",
    ".cbbbaaaaaabbba.",
    ".cbbbbbbbbbbbba.",
    ".bbbbbbbbbbbbba.",
    "..aaaaaaaaaaaa..",
    "................",
];

#[rustfmt::skip]
const TURRET_0_L1: [&str; 16] = [
    "................",
    "................",
    "..cc........cc..",
    "..cc........cc..",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..cc........cc..",
    "..cc........cc..",
    "................",
    "................",
];

#[rustfmt::skip]
const TURRET_1_L1: [&str; 16] = [
    "................",
    "................",
    "..bb........bb..",
    "..bb........bb..",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..bb........bb..",
    "..bb........bb..",
    "................",
    "................",
];

#[rustfmt::skip]
const BRUTE_0_L0: [&str; 26] = [
    ".........cccccbbb.........",
    ".......cccccccbbbbb.......",
    ".....cccccbbbbbbbbbbb.....",
    "...cccbbbbbbbbbbbbbbbba...",
    "..cccbbbbbbbbbbbbbbbbbba..",
    ".cccbbbbbbbbbbbbbbbbbbbba.",
    ".ccbbbbbbbbbbbbbbbbbbbbba.",
    "ccbbbbbbbbbbbbbbbbbbbbbbaa",
    "cbbbbbbbbaaaaaaaabbbbbbbaa",
    "cbbbbbbbaaaaaaaaaabbbbbbaa",
    "cbbbbbbaaaaaaaaaaaabbbbbaa",
    "cbbbbbbaaaaaaaaaaaabbbbbaa",
    "cbbbbbbaaaaaaaaaaaabbbbbaa",
    "cbbbbbbaaaaaaaaaaaabbbbbaa",
    "cbbbbbbaaaaaaaaaaaabbbbbaa",
    "cbbbbbbbaaaaaaaaaabbbbbbaa",
    "bbbbbbbbbaaaaaaaabbbbbbbaa",
    "abbbbbbbbbbbbbbbbbbbbbbaaa",
    ".abbbbbbbbbbbbbbbbbbbbaaa.",
    "..aabbbbbbbbbbbbbbbbaaaa..",
    "...aaaaaaaaaaaaaaaaaaaa...",
    "....cbbba........cbbba....",
    "....cbbba........cbbba....",
    "...ccbbba........ccbbba...",
    "...aaaaaa........aaaaaa...",
    "..........................",
];

#[rustfmt::skip]
const BRUTE_0_L1: [&str; 26] = [
    "..........................",
    "..........................",
    "..........................",
    "....cb..............cb....",
    "....bb..............bb....",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "...c..................c...",
    "...b..................b...",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
];

#[rustfmt::skip]
const BRUTE_1_L1: [&str; 26] = [
    "..........................",
    "..........................",
    "..........................",
    "....cb..............cb....",
    "....bb..............bb....",
    "...a......................",
    "....a.....................",
    "....aa....................",
    "......a...................",
    "..........................",
    "..........................",
    "..........................",
    "...c..................c...",
    "...b..................b...",
    "..........................",
    "..........................",
    "..........................",
    ".....................a....",
    "....................a.....",
    "...................a......",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
];

#[rustfmt::skip]
const BRUTE_2_L1: [&str; 26] = [
    "..........................",
    "..........................",
    "..........................",
    "....cb..............cb....",
    "....bb..............ba....",
    "...a................a.....",
    "....a.............aa......",
    "....aa............a.......",
    "......a...................",
    "..........................",
    "..........................",
    "..........................",
    "...c..................c...",
    "...b..................b...",
    "..........................",
    "..........................",
    "....a.....................",
    ".....a...............a....",
    ".....a.....aaa......a.....",
    ".............a.....a......",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
    "..........................",
];

#[rustfmt::skip]
const CORE_0_L0: [&str; 8] = [
    "..abba..",
    ".abccba.",
    "abcccbba",
    "bcccccba",
    "bbcccbba",
    "abbcbbba",
    ".abbbba.",
    "..aaaa..",
];

#[rustfmt::skip]
const CORE_1_L0: [&str; 8] = [
    "..aaaa..",
    ".abbbba.",
    "abbbbbba",
    "abbccbba",
    "abbccbba",
    "abbbbbba",
    ".abbbba.",
    "..aaaa..",
];

#[rustfmt::skip]
const PICKUP_RAPID_L0: [&str; 14] = [
    "..ccccccccbb..",
    ".ccbbbbbbbbba.",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    "cbaaaaaaaaaaba",
    ".abbbbbbbbbba.",
    "..aaaaaaaaaa..",
];

#[rustfmt::skip]
const PICKUP_RAPID_L1: [&str; 14] = [
    "..............",
    "..............",
    "..aaaaaaaaaa..",
    "..aaaaaccaaa..",
    "..aaaaccaaaa..",
    "..aaaccaaaaa..",
    "..aaccccccaa..",
    "..aaaaaccaaa..",
    "..aaaaccaaaa..",
    "..aaaccaaaaa..",
    "..aaccaaaaaa..",
    "..aaaaaaaaaa..",
    "..............",
    "..............",
];

#[rustfmt::skip]
const PICKUP_TRIPLE_L1: [&str; 14] = [
    "..............",
    "..............",
    "..aaaaaaaaaa..",
    "..aaaaccaaaa..",
    "..aaaccccaaa..",
    "..aaaaccaaaa..",
    "..aaaaaaaaaa..",
    "..accaaaacca..",
    "..ccccaacccc..",
    "..accaaaacca..",
    "..aaaaaaaaaa..",
    "..aaaaaaaaaa..",
    "..............",
    "..............",
];

#[rustfmt::skip]
const PICKUP_LIFE_L1: [&str; 14] = [
    "..............",
    "..............",
    "..aaaaaaaaaa..",
    "..accaaaacca..",
    "..ccccaacccc..",
    "..cccccccccc..",
    "..cccccccccc..",
    "..acccccccca..",
    "..aaccccccaa..",
    "..aaaccccaaa..",
    "..aaaaccaaaa..",
    "..aaaaaaaaaa..",
    "..............",
    "..............",
];

#[rustfmt::skip]
const BOLT_0_L0: [&str; 5] = [
    "..a..",
    ".aba.",
    "abcba",
    ".aba.",
    "..a..",
];

#[rustfmt::skip]
const PELLET_0_L0: [&str; 8] = [
    "..abba..",
    ".abccba.",
    "abccccba",
    "bccccccb",
    "bccccccb",
    "abccccba",
    ".abccba.",
    "..abba..",
];

#[rustfmt::skip]
const PELLET_1_L0: [&str; 8] = [
    "..aaaa..",
    ".abbbba.",
    "abbccbba",
    "abccccba",
    "abccccba",
    "abbccbba",
    ".abbbba.",
    "..aaaa..",
];

#[rustfmt::skip]
const GUN_0_L0: [&str; 8] = [
    "........",
    "........",
    "cbb.....",
    "bccccccc",
    "aaaaaaab",
    "aaa.....",
    "........",
    "........",
];

#[rustfmt::skip]
const GUN_1_L0: [&str; 8] = [
    "........",
    ".cb.....",
    ".bcb....",
    "..acb...",
    "...acb..",
    "....acb.",
    ".....aa.",
    "........",
];

#[rustfmt::skip]
const GUN_2_L0: [&str; 8] = [
    "........",
    "..cbba..",
    "..abaa..",
    "...ca...",
    "...ca...",
    "...ca...",
    "...cb...",
    "........",
];

#[rustfmt::skip]
const MUZZLE_0_L0: [&str; 5] = [
    "a.b.a",
    ".bcb.",
    "bcccb",
    ".bcb.",
    "a.b.a",
];

#[rustfmt::skip]
const MUZZLE_1_L0: [&str; 5] = [
    "..b..",
    ".bcb.",
    "bcccb",
    ".bcb.",
    "..b..",
];

#[rustfmt::skip]
const ICON_0_L0: [&str; 8] = [
    "...cb...",
    "..cccb..",
    ".caaaab.",
    ".ccccbb.",
    "cbccbbba",
    ".cbbbba.",
    ".cb..ba.",
    ".aa..aa.",
];

pub const ROBOT_FRONT: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&ROBOT_FRONT_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_FRONT_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_FRONT_1_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_FRONT_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_FRONT_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_FRONT_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_FRONT_3_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_FRONT_0_L1, palette::TRIM, (0, 0)),
    ],
];

pub const ROBOT_BACK: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&ROBOT_BACK_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_BACK_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_BACK_1_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_BACK_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_BACK_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_BACK_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_BACK_3_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_BACK_0_L1, palette::TRIM, (0, 0)),
    ],
];

pub const ROBOT_SIDE: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&ROBOT_SIDE_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_SIDE_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_SIDE_1_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_SIDE_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_SIDE_0_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_SIDE_0_L1, palette::TRIM, (0, 0)),
    ],
    &[
        SpriteLayer::new(&ROBOT_SIDE_3_L0, palette::ROBOT, (0, 0)),
        SpriteLayer::new(&ROBOT_SIDE_0_L1, palette::TRIM, (0, 0)),
    ],
];

pub const SLIME: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&SLIME_0_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_0_L1, palette::GLOSS, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_1_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_1_L1, palette::GLOSS, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_0_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_0_L1, palette::GLOSS, (0, 0)),
    ],
    &[
        SpriteLayer::new(&SLIME_3_L0, palette::SLIME, (0, 0)),
        SpriteLayer::new(&SLIME_3_L1, palette::GLOSS, (0, 0)),
    ],
];

pub const DRONE: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&DRONE_0_L0, palette::DRONE, (0, 0)),
        SpriteLayer::new(&DRONE_0_L1, palette::ROTOR, (0, 0)),
    ],
    &[
        SpriteLayer::new(&DRONE_1_L0, palette::DRONE, (0, 0)),
        SpriteLayer::new(&DRONE_1_L1, palette::ROTOR, (0, 0)),
    ],
    &[
        SpriteLayer::new(&DRONE_1_L0, palette::DRONE, (0, 0)),
        SpriteLayer::new(&DRONE_2_L1, palette::ROTOR, (0, 0)),
    ],
    &[
        SpriteLayer::new(&DRONE_0_L0, palette::DRONE, (0, 0)),
        SpriteLayer::new(&DRONE_3_L1, palette::ROTOR, (0, 0)),
    ],
];

pub const BLOB: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&BLOB_0_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BLOB_0_L1, palette::JELLY_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BLOB_1_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BLOB_1_L1, palette::JELLY_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BLOB_0_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BLOB_0_L1, palette::JELLY_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BLOB_3_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BLOB_3_L1, palette::JELLY_EYES, (0, 0)),
    ],
];

pub const BIT: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&BIT_0_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BIT_0_L1, palette::JELLY_EYES, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BIT_1_L0, palette::BLOB, (0, 0)),
        SpriteLayer::new(&BIT_1_L1, palette::JELLY_EYES, (0, 0)),
    ],
];

pub const TURRET: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&TURRET_0_L0, palette::TURRET, (0, 0)),
        SpriteLayer::new(&TURRET_0_L1, palette::LAMP, (0, 0)),
    ],
    &[
        SpriteLayer::new(&TURRET_0_L0, palette::TURRET, (0, 0)),
        SpriteLayer::new(&TURRET_1_L1, palette::LAMP, (0, 0)),
    ],
];

pub const BRUTE: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&BRUTE_0_L0, palette::BRUTE, (0, 0)),
        SpriteLayer::new(&BRUTE_0_L1, palette::STEEL, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BRUTE_0_L0, palette::BRUTE, (0, 0)),
        SpriteLayer::new(&BRUTE_1_L1, palette::STEEL, (0, 0)),
    ],
    &[
        SpriteLayer::new(&BRUTE_0_L0, palette::BRUTE, (0, 0)),
        SpriteLayer::new(&BRUTE_2_L1, palette::STEEL, (0, 0)),
    ],
];

pub const CORE: &[&[SpriteLayer]] = &[
    &[SpriteLayer::new(&CORE_0_L0, palette::CORE, (0, 0))],
    &[SpriteLayer::new(&CORE_1_L0, palette::CORE, (0, 0))],
];

pub const PICKUP_RAPID: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_RAPID_L0, palette::PICKUP, (0, 0)),
    SpriteLayer::new(&PICKUP_RAPID_L1, palette::RAPID, (0, 0)),
]];

pub const PICKUP_TRIPLE: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_RAPID_L0, palette::PICKUP, (0, 0)),
    SpriteLayer::new(&PICKUP_TRIPLE_L1, palette::TRIPLE, (0, 0)),
]];

pub const PICKUP_LIFE: &[&[SpriteLayer]] = &[&[
    SpriteLayer::new(&PICKUP_RAPID_L0, palette::PICKUP, (0, 0)),
    SpriteLayer::new(&PICKUP_LIFE_L1, palette::LIFE, (0, 0)),
]];

pub const BOLT: &[&[SpriteLayer]] = &[&[SpriteLayer::new(&BOLT_0_L0, palette::BOLT, (0, 0))]];

pub const PELLET: &[&[SpriteLayer]] = &[
    &[SpriteLayer::new(&PELLET_0_L0, palette::PELLET, (0, 0))],
    &[SpriteLayer::new(&PELLET_1_L0, palette::PELLET, (0, 0))],
];

pub const GUN: &[&[SpriteLayer]] = &[
    &[SpriteLayer::new(&GUN_0_L0, palette::GUN, (0, 0))],
    &[SpriteLayer::new(&GUN_1_L0, palette::GUN, (0, 0))],
    &[SpriteLayer::new(&GUN_2_L0, palette::GUN, (0, 0))],
];

pub const MUZZLE: &[&[SpriteLayer]] = &[
    &[SpriteLayer::new(&MUZZLE_0_L0, palette::MUZZLE, (0, 0))],
    &[SpriteLayer::new(&MUZZLE_1_L0, palette::MUZZLE, (0, 0))],
];

pub const ICON: &[&[SpriteLayer]] = &[&[SpriteLayer::new(&ICON_0_L0, palette::ROBOT, (0, 0))]];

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

/// A small robot for the LIVES box (`ICON` in the robot's colours).
pub const LIFE_ICON: &[&[SpriteLayer]] = ICON;

/// The frames of an enemy kind: a 4-beat idle (slimes bounce, drones
/// spin their rotor, blobs wobble), 2 beats for bits and turrets, and
/// for brutes one frame a state of their armour (whole, cracked,
/// broken; [`brute_frame`]).
pub fn enemy_frames(kind: Kind) -> &'static [&'static [SpriteLayer<'static>]] {
    match kind {
        Kind::Chaser => SLIME,
        Kind::Wanderer => DRONE,
        Kind::Splitter => BLOB,
        Kind::Bit => BIT,
        Kind::Shooter => TURRET,
        Kind::Brute => BRUTE,
    }
}

/// The brute's frame for the hits it has left out of `full`: whole,
/// then cracked under two thirds, broken under a third.
pub fn brute_frame(hp: u32, full: u32) -> usize {
    if 3 * hp > 2 * full {
        0
    } else if 3 * hp > full {
        1
    } else {
        2
    }
}

/// A pickup's art.
pub fn pickup_art(power: Power) -> &'static [&'static [SpriteLayer<'static>]] {
    match power {
        Power::Rapid => PICKUP_RAPID,
        Power::Triple => PICKUP_TRIPLE,
        Power::Life => PICKUP_LIFE,
    }
}

/// The registry name of an enemy kind's art.
#[cfg(test)]
pub fn enemy_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Chaser => "slime",
        Kind::Wanderer => "drone",
        Kind::Splitter => "blob",
        Kind::Bit => "bit",
        Kind::Shooter => "turret",
        Kind::Brute => "brute",
    }
}

/// Every piece of art with its budget, for the kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    let mut all = vec![
        Art::new("robot_front", Budget::LARGE, ROBOT_FRONT),
        Art::new("robot_back", Budget::LARGE, ROBOT_BACK),
        Art::new("robot_side", Budget::LARGE, ROBOT_SIDE),
        Art::new("gun", Budget::FLAT, GUN),
        Art::new("muzzle", Budget::FLAT, MUZZLE),
        Art::new("bolt", Budget::FLAT, BOLT),
        Art::new("bullet_pellet", Budget::FLAT, PELLET),
        Art::new("core", Budget::FLAT, CORE),
        Art::new("pickup_rapid", Budget::SMALL, PICKUP_RAPID),
        Art::new("pickup_triple", Budget::SMALL, PICKUP_TRIPLE),
        Art::new("pickup_life", Budget::SMALL, PICKUP_LIFE),
        Art::new("life_icon", Budget::FLAT, LIFE_ICON),
        Art::plain("floor", &[&FLOOR], palette::FLOOR),
    ];
    for kind in [
        Kind::Chaser,
        Kind::Wanderer,
        Kind::Splitter,
        Kind::Bit,
        Kind::Shooter,
    ] {
        all.push(Art::new(
            enemy_name(kind),
            Budget::SMALL,
            enemy_frames(kind),
        ));
    }
    all.push(Art::new("brute", Budget::LARGE, BRUTE));
    all
}

/// The hit box (the rules' circle's width, both ways) of a named piece
/// of art, if it has one.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    let across = |radius: f32| {
        let d = (2.0 * radius) as i32;
        Some((d, d))
    };
    let kind = |k: Kind| across(k.radius());
    match name {
        "robot_front" | "robot_back" | "robot_side" => across(PLAYER_RADIUS),
        "bolt" => across(arena_core::BULLET_RADIUS),
        "bullet_pellet" => across(arena_core::ENEMY_SHOT_RADIUS),
        "pickup_rapid" | "pickup_triple" | "pickup_life" => across(PICKUP_RADIUS),
        "slime" => kind(Kind::Chaser),
        "drone" => kind(Kind::Wanderer),
        "blob" => kind(Kind::Splitter),
        "bit" => kind(Kind::Bit),
        "turret" => kind(Kind::Shooter),
        "brute" => kind(Kind::Brute),
        _ => None,
    }
}
