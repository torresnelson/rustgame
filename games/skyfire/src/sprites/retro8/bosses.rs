//! Retro8 boss art, drawn by hand on preview sheets: the hulls (zone
//! bosses SLAB, BARGE and SPIRE; wardens SKIFF and PICKET), the four
//! socket parts in their states, a warden's visor, the second-form
//! parts, cracks, shards, the champion crests, gun ports, burning holes
//! and smoke.
//!
//! **Hulls are background tiles** (decision 1), the late cartridge way
//! of drawing a big boss: whole 8 x 8 cells, each in one of two tile
//! sub-palettes, the armour (`a`-`c` of [`pal::ARMOUR`], swapped by
//! kind, station, form and tint) or the steel fittings (the `_FIT`
//! layer, [`pal::TRIM`]: wells, machinery, keels, the lance). The art
//! was laid out as a tile map on the sheets, symmetric tiles reused
//! where the light allows, and is stored here row for row. A hull's
//! second form and its wreck are tile swaps of its whole frame (a few
//! cells redrawn: spiked flanks, prongs, hazard ribs; torn plates and
//! broken claws) plus a palette swap, never new hull art: `hull_swaps`
//! in `game::tests::retro8_bosses` keeps them that way.
//!
//! **Parts** sit on their sockets as two-layer sprites: armour, plus a
//! fitting layer in the sub-palette of their state (steel at rest,
//! [`pal::HOT`] firing, [`pal::ORGAN`] for the open core, [`pal::SCORCH`]
//! broken, [`pal::DOORS`] for the bays). Frames [`REST`], [`ACTIVE`] and
//! [`BROKEN`] stand for the hi-bit art's; [`OPENING`] adds two frames
//! between rest and active (a turret aiming and cooling, the core's
//! shutters parting, a vent's slats opening, a bay's doors sliding).
//!
//! Places on a hull (gun ports, burning holes, cracks, crests) are art
//! px from its top-left; sockets come from the hi-bit layout, halved.
//! Light from the top left; the keyline is the blitter's.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1.
//! Palettes in `palette::retro8::bosses`; drawn by
//! `game::draw::retro8::boss`.

use super::{Class, Entry};
use crate::palette::retro8::bosses as pal;
use crate::sprites::hibit_bosses;
pub use crate::sprites::hibit_bosses::{ACTIVE, BROKEN, REST};
use sandbox_ui::pixel::{Palette, SpriteLayer};
use skyfire_core::{BossKind, Warden};

/// A part's two opening frames, between [`REST`] and [`ACTIVE`]: a third
/// and two thirds of the way.
pub const OPENING: [usize; 2] = [3, 4];
/// A visor's opening frame, between shut and open.
pub const VISOR_OPENING: usize = 3;
/// A zone hull's second-form frame (a tile swap of its first).
pub const SECOND_FORM: usize = 1;

/// CORE's hull, the SLAB (64 x 32, 8 x 4 tiles): claw blades at the
/// sides, a steel machinery band across the wings, the core's housing
/// and the chin gun's well down the middle. Frames: whole, second
/// form, wreck (tile swaps).
#[rustfmt::skip]
pub const SLAB: [[&str; 32]; 3] = [
    [
        "................................................................",
        "................................................................",
        "...........ccccccccccc....................ccccccccccc...........",
        "..........cbbbbbbbbbbbcc................ccbbbbbbbbbbba..........",
        ".........cbbbbbbbbbbbbab................babbbbbbbbbbbba.........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        ".......cbbbbbbbbbbbbbbab................babbbbbbbbbbbbbbc.......",
        "......ccbaaaaaaaaaaacbab................babaaaaaaaaaaacbbc......",
        ".....ccbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbc.....",
        "....ccbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbc....",
        "...ccbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbc...",
        "..ccbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbc..",
        ".ccbbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbbc.",
        "ccbbbbbbbccccccccccccbab................babccccccccccccbbbbbbbbc",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbbb................................................bbbbbbba",
        "cbcccccb................................................bcccccba",
        "cbcbbbab................................................bcbbbaba",
        "cbcbbbab................................................bcbbbaba",
        "cbcbbbab................................................bcbbbaba",
        "cbaaaaab................................................baaaaaba",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbba.abbbbbbbbbbbbbbcbbbbbbcbbbbbbbabbbbbbbbbbbbbba.cbbbbbba",
        "cbbbbbba....abbbbbbbbbbbcbbbbbbcbbbbbbbabbbbbbbbbbba....cbbbbbba",
        "cbbbbba........abbbbbbbbcbbbbbbcbbbbbbbabbbbbbbba........cbbbbba",
        "cbbbbba...........abbbbb.cbbbbbcbbbbbba.bbbbba...........cbbbbba",
        "cbbbba...............abb..cbbbbcbbbbba..bba...............cbbbba",
        "cbbba......................cbbbcbbbba......................cbbba",
        ".cba........................cbbcbbba........................cba.",
        "................................................................",
    ],
    [
        "................................................................",
        "................................................................",
        "...........ccccccccccc....................ccccccccccc...........",
        "..........cbbbbbbbbbbbcc................ccbbbbbbbbbbba..........",
        ".........cbbbbbbbbbbbbab................babbbbbbbbbbbba.........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        ".......cbbbbbbbbbbbbbbab................babbbbbbbbbbbbbbc.......",
        "......ccbaaaaaaaaaaacbab................babaaaaaaaaaaacbbc......",
        ".....ccbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbc.....",
        "....ccbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbc....",
        "...ccbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbc...",
        "..ccbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbc..",
        ".ccbbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbbc.",
        "ccbbbbbbbccccccccccccbab................babccccccccccccbbbbbbbbc",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbbb................................................bbbbbbba",
        "cbcabcab................................................bcabcaba",
        "cbcabcab................................................bcabcaba",
        "cbcabcab................................................bcabcaba",
        "cbcabcab................................................bcabcaba",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbba.abbbbbbbbbbbbbbcbbbbbbcbbbbbbbabbbbbbbbbbbbbba.cbbbbbba",
        "cbbbbba.....abbbbbbbbbbbcbbbbbbcbbbbbbbabbbbbbbbbbba.....cbbbbba",
        "cbbbbbba.......abbbbbbbbcbbbbbbcbbbbbbbabbbbbbbba.......cbbbbbba",
        "cbbbba............abbbbb.cbbbbbcbbbbbba.bbbbba............cbbbba",
        "cbbbbba..............abb..cbbbbcbbbbba..bba..............cbbbbba",
        "cbbba......................cbbbcbbbba......................cbbba",
        "cbba........................cbbcbbba........................cbba",
        ".ca..........................................................ca.",
    ],
    [
        "................................................................",
        "................................................................",
        "...........ccccccccccc....................ccc...ccccc...........",
        "..........cbbbbbbbbbbbcc................ccba....bbbbba..........",
        ".........cbbbbbbbbbbbbab................bab.....bbbbbba.........",
        "........cbbbbbbbbbbbbbab................babb..bbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbabbbbbbbbba........",
        "........cbbbbbbbbbbbbbab................babbbbbbbbbbbbba........",
        ".......cbbbbbbbbbbbbbbab................babbbbbbbbbbbbbbc.......",
        "......ccbaaaaaaaaaaacbab................babaaaaaaaaaaacbbc......",
        ".....ccbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbc.....",
        "....ccbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbc....",
        "...ccbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbc...",
        "..ccbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbc..",
        ".ccbbbbbbaaaaaaaaaaacbab................babaaaaaaaaaaacbbbbbbbc.",
        "ccbbbbbbbccccccccccccbab................babccccccccccccbbbbbbbbc",
        "cbbbbbbb................................................bbbbbbba",
        "cbba..ab................................................bbbbbbba",
        "cba....a................................................bcccccba",
        "cbaa..ab................................................bcbbbaba",
        "cbbaa.ab................................................bcbbbaba",
        "cbcbaaab................................................bcbbbaba",
        "cbaaaaab................................................baaaaaba",
        "cbbbbbbb................................................bbbbbbba",
        "cbbbbbba.abbbbbbbbbb.bbbcbbbbbbcbbbbbbbabbbbbbbbbbbbbba.cbbbbbba",
        "cbbbbbba....abbbbbb...bbcbb.bbbcbbbbbbbabbbbbbbbbbba.....cbbba..",
        "cbbbbba........abba..abbcb...bbcbbbbbbbabbbbbbbba.........cba...",
        "cbbbbba...........a.abbb.ca..bbcbbbbbba.bbbbba..................",
        "cbbbba...............abb..ca.bbcbbbbba..bba.....................",
        "cbbba......................cbbbcbbbba...........................",
        ".cba........................cbbcbbba............................",
        "................................................................",
    ],
];

/// The fittings of [`SLAB`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const SLAB_FIT: [[&str; 32]; 3] = [
    [
        "........................cccccccccccccccb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................bbbbbbbbbbbbbbba........................",
        "........cccccccccccccccccbaaaaaaaaaaaabbcccccccccccccccc........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........baaaaaaaaaaaaaaacbaaaaaaaaaaaabbbaaaaaaaaaaaaaaa........",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
    ],
    [
        "........................cccccccccccccccb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................bbbbbbbbbbbbbbba........................",
        "........cccccccccccccccccbaaaaaaaaaaaabbcccccccccccccccc........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........cbcaacaacaacaabacbaaaaaaaaaaaabbcbcaacaacaacaaba........",
        "........cbcaacaacaacaabacbaaaaaaaaaaaabbcbcaacaacaacaaba........",
        "........cbcaacaacaacaabacbaaaaaaaaaaaabbcbcaacaacaacaaba........",
        "........cbcaacaacaacaabacbaaaaaaaaaaaabbcbcaacaacaacaaba........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........baaaaaaaaaaaaaaacbaaaaaaaaaaaabbbaaaaaaaaaaaaaaa........",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
    ],
    [
        "........................cccccccccccccccb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbaaaaaaaaaaaabb........................",
        "........................cbbbbbbbbbbbbbbb........................",
        "........................bbbbbbbbbbbbbbba........................",
        "........cccccccccccccccccbaaaaaaaaaaaabbcccccccccccccccc........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbcbacbacbacbabacbaaaaaaaaaaaabbcbcbacbacbacbaba........",
        "........cbbbbbbbbbbbbbbacbaaaaaaaaaaaabbcbbbbbbbbbbbbbba........",
        "........baaaaaaaaaaaaaaacbaaaaaaaaaaaabbbaaaaaaaaaaaaaaa........",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
        "................................................................",
    ],
];

/// CARRIER's hull, the BARGE (72 x 28 in 9 x 4 tiles): a long deck
/// with a vent well each side, steel hangar pods round the dart bays,
/// the bridge carrying the core over a ribbed steel keel. Frames:
/// whole, second form, wreck.
#[rustfmt::skip]
pub const BARGE: [[&str; 32]; 3] = [
    [
        "..........................cccccc........cccccc..........................",
        "..........................cbbbbb........bbbbba..........................",
        "..........................cbbaaa........aaabba..........................",
        "...ccccccccccccccccccccccccbbaaa........aaabbaccccccccccccccccccccccc...",
        "..cbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbba..",
        ".cbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbba.",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cccccccccaaaaaaaaaaaaacccccbbaaa........aaabbacccaaaaaaaaaaaaaccccccccca",
        "baaaaaaabaaaaaaaaaaaaacaaacbbaaa........aaabbaaabaaaaaaaaaaaaacaaaaaaaaa",
        "abbbbbbbbccccccccccccccbbbcbbaaa........aaabbabbbccccccccccccccbbbbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbcbbaaa........aaabbabbbbbbbbbbbbbbbbbbbbbbbba.",
        "...abbbbbbbbbbbbbbbbbbbbbbcbbbaa........aabbbabbbbbbbbbbbbbbbbbbbbbba...",
        ".....abbabbbbbbbbbbbbbbaabcbbbbb........bbbbbabaabbbbbbbbbbbbbbabba.....",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcaaaaa........aaaaaaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcaaaaa........aaaaaaba........................",
        ".........................bcbbbbb........bbbbbab.........................",
        "..........................cbbbbb........bbbbba..........................",
        "............................cbbb........bbba............................",
        "..............................cb........ba..............................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
    [
        "c.........................cccccc........cccccc.........................a",
        "cb........................cbbbbb........bbbbba........................ba",
        "cbb.......................cbbaaa........aaabba.......................bba",
        "cbbccccccccccccccccccccccccbbaaa........aaabbaccccccccccccccccccccccbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cccccccccaaaaaaaaaaaaacccccbbaaa........aaabbacccaaaaaaaaaaaaaccccccccca",
        "baaaaaaabaaaaaaaaaaaaacaaacbbaaa........aaabbaaabaaaaaaaaaaaaacaaaaaaaaa",
        "abbbbbbbbccccccccccccccbbbcbbaaa........aaabbabbbccccccccccccccbbbbbbbba",
        "cabbbbbbbbbbbbbbbbbbbbbbbbcbbaaa........aaabbabbbbbbbbbbbbbbbbbbbbbbbbac",
        "ca.abbbbbbbbbbbbbbbbbbbbbbcbbbaa........aabbbabbbbbbbbbbbbbbbbbbbbbba.ac",
        "a....abbabbbbbbbbbbbbbbaabcbbbbb........bbbbbabaabbbbbbbbbbbbbbabba....a",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcaaaaa........aaaaaaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcaaaaa........aaaaaaba........................",
        ".........................bcbbbbb........bbbbbab.........................",
        "..........................cbbbbb........bbbbba..........................",
        "............................cbbb........bbba............................",
        "..............................cb........ba..............................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
    [
        "..........................cccccc........cccccc..........................",
        "..........................cbbbbb........bbbbba..........................",
        "..........................cbbaaa........aaabba..........................",
        "...ccccccccccccccccccccccccbbaaa........aaabbaccccccccccccccccccccc.....",
        "..cbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbba....",
        ".cbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbba...",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbba....",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbba...",
        "cbbbbbbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cbb..bbbbaaaaaaaaaaaaacbbbcbbaaa........aaabbabbbaaaaaaaaaaaaacbbbbbbbba",
        "cba...cccaaaaaaaaaaaaacccccbbaaa........aaabbacccaaaaaaaaaaaaaccccccccca",
        "ba...aaabaaaaaaaaaaaaacaaacbbaaa........aaabbaaabaaaaaaaaaaaaacaaaaaaaaa",
        "abaa.bbbbccccccccccccccbbbcbbaaa........aaabbabbbccccccccccccccbbbbbbbba",
        ".abbbbbbbbbbbbbbbbbbbbbbbbcbbaaa........aaabbabbbbbbbbbbbbbbbbbbbbbbbba.",
        "...abbbbbbbbbbbbbbbbbbbbbbcbbbaa........aabbbabbbbbbbbbbbbbbbbbbbbbba...",
        ".....abbabbbbbbbbbbbbbbaabcbbbbb........bbbbbabaabbbbbbbbbbbbbbabba.....",
        "........................abcbbbbb........bbbbbaba........................",
        "........................abcb..bb........bbbbbaba........................",
        "........................abc...ab........bbbbbaba........................",
        "........................abcaa.aa........aaaaaaba........................",
        "........................abcbbbbb........bbbbbaba........................",
        "........................ab..bbbb........bbbbbaba........................",
        "........................a....bbb........bbbbbaba........................",
        "........................abcaaaaa........aaaaaaba........................",
        ".........................bcbbbbb........bbbbbab.........................",
        "..........................cbbbbb........bbbbba..........................",
        "............................cbbb........bbba............................",
        "..............................cb........ba..............................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
];

/// The fittings of [`BARGE`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const BARGE_FIT: [[&str; 32]; 3] = [
    [
        "................................caaaaaab................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................baaaaaab................................",
        ".....cccbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabccb.....",
        ".....cbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....bbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        "......abbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabba......",
        ".......abbbbbbbbbbbbbbbb........abbbbbba........bbbbbbbbbbbbbbbba.......",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
    [
        "................................caaaaaab................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................baaaaaab................................",
        ".....cccbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabccb.....",
        ".....cbbbaaaaaaaaaaaaaab........cacacaca........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........acacacac........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........cacacaca........baaaaaaaaaaaaaabbba.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....bbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        "......abbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabba......",
        ".......abbbbbbbbbbbbbbbb........abbbbbba........bbbbbbbbbbbbbbbba.......",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
    [
        "................................caaaaaab................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................aaaaaaaa................................",
        "................................baaaaaab................................",
        ".....cccbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabccb.....",
        ".....cbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabbba.....",
        ".....cbabaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaababa.....",
        ".....cbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        ".....cbbbaaaaaaaaaaaaaab........aaaaaaaa........baaaaaaaaaaaaaabbba.....",
        ".....bbbbaaaaaaaaaaaaaab........cccccccc........baaaaaaaaaaaaaabbba.....",
        "......abbaaaaaaaaaaaaaab........bbbbbbbb........baaaaaaaaaaaaaabba......",
        ".......abbbbbbbbbbbbbbbb........abbbbbba........bbbbbbbbbbbbbbbba.......",
        "........................................................................",
        "........................................................................",
        "........................................................................",
        "........................................................................",
    ],
];

/// LANCER's hull, the SPIRE (48 x 40, 6 x 5 tiles): a wide armoured
/// head with a gun pod on each shoulder, the core in its brow, over a
/// long steel lance with the bore at its tip. Frames: whole, second
/// form, wreck.
#[rustfmt::skip]
pub const SPIRE: [[&str; 40]; 3] = [
    [
        "................................................",
        "..........cccccc................cccccc..........",
        ".........ccbbbbb................bbbbbba.........",
        ".......ccbbbbbbb................bbbbbbbba.......",
        "......ccbbbbbbbb................bbbbbbbbba......",
        ".....ccbbbbbbbbb................bbbbbbbbbba.....",
        ".....caaaaaaaaaa................aaaaaaaaaaa.....",
        ".....ccccccccccc................cccccccccca.....",
        "..ccccccbbbbbbbb................bbbbbbbbcccccc..",
        ".cbbbbbbbbbbbbbb................bbbbbbbbbbbbbba.",
        "cbbaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcbbbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbabbbbbcabbbbbbbabaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb.abbbbcabbbbbba.baaaaaaaaaaaaaca",
        "cbcccccccccccccb..cbbbcabbbbba..bcccccccccccccca",
        "cbbbbbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbba..................cbbbbbbbbbbbbba",
        "abbbbbbbbbbbba....................cbbbbbbbbbbbba",
        ".aaaaaaaaaaaa......................aaaaaaaaaaaa.",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
    ],
    [
        "................................................",
        "..........cccccc................cccccc..........",
        ".........ccbbbbb................bbbbbba.........",
        ".......ccbbbbbbb................bbbbbbbba.......",
        "......ccbbbbbbbb................bbbbbbbbba......",
        ".....ccbbbbbbbbb................bbbbbbbbbba.....",
        ".....caaaaaaaaaa................aaaaaaaaaaa.....",
        ".....ccccccccccc................cccccccccca.....",
        "..ccccccbbbbbbbb................bbbbbbbbcccccc..",
        ".cbbbbbbbbbbbbbb................bbbbbbbbbbbbbba.",
        "cbbaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcbbbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbabbbbbcabbbbbbbabaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb.abbbbcabbbbbba.baaaaaaaaaaaaaca",
        "cbcccccccccccccb..cbbbcabbbbba..bcccccccccccccca",
        "cbbbbbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbba..................cbbbbbbbbbbbbba",
        "abbbbbbbbbbbba....................cbbbbbbbbbbbba",
        "caaaaaaaaaaaa......................aaaaaaaaaaaac",
        "ca............................................ca",
        "a..............................................a",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
    ],
    [
        "................................................",
        "..........cccccc................ccc.............",
        ".........ccbbbbb................bbba............",
        ".......ccbbbbbbb................bbbba...a.......",
        "......ccbbbbbbbb................bbb.ab..ba......",
        ".....ccbbbbbbbbb................bb...bbbbba.....",
        ".....caaaaaaaaaa................aa..aaaaaaa.....",
        ".....ccccccccccc................cccccccccca.....",
        "..ccccccbbbbbbbb................bbbbbbbbcccccc..",
        ".cbbbbbbbbbbbbbb................bbbbbbbbbbbbbba.",
        "cbbaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacb................baaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcbbbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cbaaaaaaaaaaaacbbbbbbbcabbbbbbbbbaaaaaaaaaaaaaca",
        "cba..aaaaaaaaacbabbbbbcabbbbbbbabaaaaaaaaaaaaaca",
        "cb....aaaaaaaacb.abbbbcabbbbbba.baaaaaaaaaaaaaca",
        "cba..ccccccccccb..cbbbcabbbbba..bcccccccccccccca",
        "cbb.bbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbbbbbbbbbbbba...cbbbcabbbbba...cbbbbbbbbbbbbba",
        "cbbb.bbbbbbbbba..................cbbbbbbbbbbbbba",
        "abb...bbbbbbba....................cbbbbbbbbbbbba",
        ".aa....aaaaaa......................aaaaaaaaaaaa.",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
    ],
];

/// The fittings of [`SPIRE`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const SPIRE_FIT: [[&str; 40]; 3] = [
    [
        "................................................",
        "................cccccccccccccccb................",
        "................cbbbbbbbbbbbbbbb................",
        "................cbbaaaaaaaaaabbb................",
        "................bbaaaaaaaaaaaabb................",
        "................baaaaaaaaaaaaaab................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................baaaaaaaaaaaaaab................",
        "................cbaaaaaaaaaaaabb................",
        "................cbbaaaaaaaaaabbb................",
        "................cbbbaaaaaaaabbbb................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cccccccccccb..................",
        "..................baaaaaaaaaaa..................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cccccccccccb..................",
        "..................cbbbbbbbbbba..................",
        "...................cbbbbbbbba...................",
        "...................cbbbbbbbba...................",
        "...................cccccccccb...................",
        "....................cbbbbbba....................",
        "....................cbbaabba....................",
        ".....................cbaaba.....................",
        "......................baab......................",
    ],
    [
        "................................................",
        "................cccccccccccccccb................",
        "................cbbbbbbbbbbbbbbb................",
        "................cbbaaaaaaaaaabbb................",
        "................bbaaaaaaaaaaaabb................",
        "................baaaaaaaaaaaaaab................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................baaaaaaaaaaaaaab................",
        "................cbaaaaaaaaaaaabb................",
        "................cbbaaaaaaaaaabbb................",
        "................cbbbaaaaaaaabbbb................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "..................cbbbbbbbbbba..................",
        "..................cacacacacaca..................",
        "..................cccccccccccb..................",
        "..................baaaaaaaaaaa..................",
        "..................cbbbbbbbbbba..................",
        "..................cacacacacaca..................",
        "..................cbbbbbbbbbba..................",
        "..................cccccccccccb..................",
        "..................cbbbbbbbbbba..................",
        "...................cbbbbbbbba...................",
        "...................cbbbbbbbba...................",
        "...................cccccccccb...................",
        "....................cbbbbbba....................",
        "....................cbbaabba....................",
        ".....................cbaaba.....................",
        "......................baab......................",
    ],
    [
        "................................................",
        "................cccccccccccccccb................",
        "................cbbbbbbbbbbbbbbb................",
        "................cbbaaaaaaaaaabbb................",
        "................bbaaaaaaaaaaaabb................",
        "................baaaaaaaaaaaaaab................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................aaaaaaaaaaaaaaaa................",
        "................baaaaaaaaaaaaaab................",
        "................cbaaaaaaaaaaaabb................",
        "................cbbaaaaaaaaaabbb................",
        "................cbbbaaaaaaaabbbb................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cccccccccccb..................",
        "..................baaaaaaaaaaa..................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cbbbbbbbbbba..................",
        "..................cccccccccccb..................",
        "..................cbbbbbbbbbba..................",
        "...................cbbbbbbbba...................",
        "...................cbbbbbbbba...................",
        "...................cccccccccb...................",
        "....................cbbbbbba....................",
        "....................cbbaabba....................",
        ".....................cbaaba.....................",
        "......................baab......................",
    ],
];

/// A warden's hull, the SKIFF (40 x 20 in 5 x 3 tiles): a low
/// gunboat with swept wings, its part in a well under the cabin, its
/// visor on the brow. Frames: whole, wreck.
#[rustfmt::skip]
pub const SKIFF: [[&str; 24]; 2] = [
    [
        "...........ccccc........cccc............",
        "..........cbbbbb........bbbba...........",
        ".........cbbbbbb........cbbbba..........",
        ".........cbbbbbb........cbbbbba.........",
        ".........cbbbbba........cbbbbba.........",
        "........cbbbbbba........cbbbbbba........",
        "......ccbbbbbbba........cbbbbbbbcc......",
        ".....cbbbbbbbbba........cbbbbbbbbba.....",
        "....cbbbbbbbbbba........cbbbbbbbbbba....",
        "...cbbbbbbbbbbba........cbbbbbbbbbbba...",
        "..cbbbbbbbbbbbba........cbbbbbbbbbbbba..",
        ".cbbbbbbbbbbbbba........cbbbbbbbbbbbbba.",
        "cbbbbbbbbbbbbbba........cbbbbbbbbbbbbbba",
        "caaaaaaaaaaaaaaa........aaaaaaaaaaaaaaaa",
        "ccccccccccccccca........ccccccccccccccca",
        "cbbbbbbbbbbbbbba........cbbbbbbbbbbbbbba",
        "cbbbbba....abbba........cbbba....cbbbbba",
        "cbbba........aba........cba........cbbba",
        "aaa..................................aaa",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
    ],
    [
        "...........ccccc........cccc............",
        "..........cbbbbb........bbbba...........",
        ".........cbbbbbb........cbbbba..........",
        ".........cbbbbbb........cbbbbba.........",
        ".........cbbbbba........cbbbbba.........",
        "........cbbbbbba........cbbbbbba........",
        "......ccbbbbbbba........cbbbbbbbcc......",
        ".....cbbbbbbbbba........cbbbbbbbbba.....",
        "....cbbbbbbbbbba........cbbbbbbbbbba....",
        "...cbbbbbbbbbbba........cbbbbbbbbbbba...",
        "..cbbbbbbbbbbbba........cbbbbbbbbb..ba..",
        ".cbbbbbbbbbbbbba........cbbbbbbbb....ba.",
        "cbbbbbbbbbbbbbba........cbbbbbbbbb..bbba",
        "caaaaaaaaaaaaaaa........aaaaaaaaaaa.aaaa",
        "ccccccccccccccca........ccccccccccccccca",
        "cbbbbbbbbbbbbbba........cbbbbbbbbbbbbbba",
        "cbba.......abbba........cbbba....cbbbbba",
        "ca...........aba........cba........cbbba",
        ".....................................aaa",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
    ],
];

/// The fittings of [`SKIFF`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const SKIFF_FIT: [[&str; 24]; 2] = [
    [
        "................cccccccc................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................bbbbbbbb................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
    ],
    [
        "................cccccccc................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................aaaaaaaa................",
        "................bbbbbbbb................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
        "........................................",
    ],
];

/// A warden's hull, the PICKET (32 x 28 in 4 x 4 tiles): a tall
/// shield with hanging fins, its part on the crown, its visor low in
/// a steel collar. Frames: whole, wreck.
#[rustfmt::skip]
pub const PICKET: [[&str; 32]; 2] = [
    [
        "................................",
        "................................",
        "......cc................c.......",
        ".....cbb................ba......",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "...cabbb................bbbac...",
        "..cbabbb................bbbabc..",
        ".cbbabbb................bbbabbc.",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbab....................babbba",
        "cbbba......................abbba",
        "cbba........................abba",
        "cba........cbbbbbbbba........bba",
        "ca..........cbbbbbba..........ba",
        ".............cbbbba.............",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
    ],
    [
        "................................",
        "................................",
        "......cc................c.......",
        ".....cbb................ba......",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....cbbb................bba.....",
        "....abbb................bbbac...",
        "....abbb................bbbabc..",
        "...cabbb................bbbabbc.",
        "..cbabbb................bbbabbba",
        "...babbb................bbbabbba",
        "....abbb................bbbabbba",
        "...cabbb................bbbabbba",
        "cbbbabbb................bbbabbba",
        "cbbbabbb................bb..bbba",
        "cbbbabbb................b....bba",
        "cbbbabbb................bb..abba",
        "cbbbabbb................bbbabbba",
        "cbbbab....................babb..",
        "cbbba......................ab...",
        "cbba........................a...",
        "cba........cbbbbbbbba........bba",
        "ca..........cbbbbbba..........ba",
        ".............cbbbba.............",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
    ],
];

/// The fittings of [`PICKET`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const PICKET_FIT: [[&str; 32]; 2] = [
    [
        "................................",
        "................................",
        "........cccccccccccccccb........",
        "........cbbbbbbbbbbbbbbb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbbbbbbbbbbbbbbb........",
        "........bbbbbbbbbbbbbbba........",
        "........cccccccccccccccb........",
        "........cbbbbbbbbbbbbbbb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbbbbbbbbbbbbbbb........",
        ".........cbbbbbbbbbbbba.........",
        "..........cbbbbbbbbbba..........",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
    ],
    [
        "................................",
        "................................",
        "........cccccccccccccccb........",
        "........cbbbbbbbbbbbbbbb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbbbbbbbbbbbbbbb........",
        "........bbbbbbbbbbbbbbba........",
        "........cccccccccccccccb........",
        "........cbbbbbbbbbbbbbbb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbaaaaaaaaaaaabb........",
        "........cbbbbbbbbbbbbbbb........",
        ".........cbbbbbbbbbbbba.........",
        "..........cbbbbbbbbbba..........",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
    ],
];

/// A gun turret (16 x 16): a ring housing with a sight slit, twin
/// steel barrels toward the ship. Rest, hot (barrels and sight lit),
/// broken (housing torn open, a bent stub), aiming, cooling.
#[rustfmt::skip]
pub const PART_TURRET: [[&str; 16]; 5] = [
    [
        ".....cccccc.....",
        "....ccbbbbbb....",
        "...cbb.....ba...",
        "..cb..cccc..ba..",
        "..cb.cbbbbb.ba..",
        "..cb.cb...b.ba..",
        "..cb.cbbbba.ba..",
        "..cb.bbbbaa.ba..",
        "..cbb.aaaa.bba..",
        "...abb....bba...",
        ".......aa.......",
        ".......aa.......",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....ccbbbbbb....",
        "...cbb.....ba...",
        "..cb..cccc..ba..",
        "..cb.cbbbbb.ba..",
        "..cb.cb...b.ba..",
        "..cb.cbbbba.ba..",
        "..cb.bbbbaa.ba..",
        "..cbb.aaaa.bba..",
        "...abb....bba...",
        ".......aa.......",
        ".......aa.......",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cc.........",
        "....ccb.........",
        "...cbb..........",
        "..cb............",
        "..cb............",
        "..cb.........a..",
        "..cb.........ba.",
        "..cb.........ba.",
        "..cbb.......bba.",
        "...abb....bba...",
        ".......aa.......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....ccbbbbbb....",
        "...cbb.....ba...",
        "..cb..cccc..ba..",
        "..cb.cbbbbb.ba..",
        "..cb.cb...b.ba..",
        "..cb.cbbbba.ba..",
        "..cb.bbbbaa.ba..",
        "..cbb.aaaa.bba..",
        "...abb....bba...",
        ".......aa.......",
        ".......aa.......",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....ccbbbbbb....",
        "...cbb.....ba...",
        "..cb..cccc..ba..",
        "..cb.cbbbbb.ba..",
        "..cb.cb...b.ba..",
        "..cb.cbbbba.ba..",
        "..cb.bbbbaa.ba..",
        "..cbb.aaaa.bba..",
        "...abb....bba...",
        ".......aa.......",
        ".......aa.......",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// The fittings of [`PART_TURRET`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const PART_TURRET_FIT: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        "......aaaaa.....",
        "....aa....aa....",
        "....a......a....",
        "....a..aaa.a....",
        "....a......a....",
        "....a......a....",
        ".....a....a.....",
        "......aaaa......",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....ccb..ccb....",
        "....bab..bab....",
    ],
    [
        "................",
        "................",
        "......aaaaa.....",
        "....aa....aa....",
        "....a......a....",
        "....a..ccc.a....",
        "....a......a....",
        "....a......a....",
        ".....a....a.....",
        "......aaaa......",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....cbb..cbb....",
        "....ccb..ccb....",
        "....ccc..ccc....",
    ],
    [
        "................",
        "................",
        "......aa.b......",
        "....aaaaaac.....",
        "....aaaaaaaab...",
        "....aaabaaaaa...",
        "....aaaaaaaaa...",
        "....aaaaaaaca...",
        ".....aabaaaa....",
        "......aaaa......",
        "....bba.........",
        ".....bca........",
        "......bb........",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "......aaaaa.....",
        "....aa....aa....",
        "....a......a....",
        "....a..ccc.a....",
        "....a......a....",
        "....a......a....",
        ".....a....a.....",
        "......aaaa......",
        "....baa..baa....",
        "....baa..baa....",
        "....baa..baa....",
        "....baa..baa....",
        "....bba..bba....",
        "....aaa..aaa....",
    ],
    [
        "................",
        "................",
        "......aaaaa.....",
        "....aa....aa....",
        "....a......a....",
        "....a..ccc.a....",
        "....a......a....",
        "....a......a....",
        ".....a....a.....",
        "......aaaa......",
        "....bba..bba....",
        "....bba..bba....",
        "....bba..bba....",
        "....bba..bba....",
        "....cba..cba....",
        "....bcb..bcb....",
    ],
];

/// The core (16 x 16): a ring round four steel shutters meeting at a
/// cross seam. Shut, open (the organ and a tall slit of light: never
/// round), broken, then the two opening frames (shutters parting, the
/// dark organ waking).
#[rustfmt::skip]
pub const PART_IRIS: [[&str; 16]; 5] = [
    [
        ".....cccccc.....",
        "...ccbbbbbbba...",
        "..cbb......bba..",
        ".cb..........ba.",
        ".cb..........ba.",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "bb............ba",
        ".bb..........ba.",
        ".bb..........aa.",
        "..abb......baa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccc.....",
        "...ccbbbbbbba...",
        "..cbb......bba..",
        ".cb..........ba.",
        ".cb..........ba.",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "bb............ba",
        ".bb..........ba.",
        ".bb..........aa.",
        "..abb......baa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....ccc........",
        "...ccbbb........",
        "..cbb...........",
        ".cb.............",
        ".cb..........ba.",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "bb............ba",
        ".bb..........ba.",
        ".bb..........aa.",
        "..abb......baa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccc.....",
        "...ccbbbbbbba...",
        "..cbb......bba..",
        ".cb..........ba.",
        ".cb..........ba.",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "bb............ba",
        ".bb..........ba.",
        ".bb..........aa.",
        "..abb......baa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccc.....",
        "...ccbbbbbbba...",
        "..cbb......bba..",
        ".cb..........ba.",
        ".cb..........ba.",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "cb............ba",
        "bb............ba",
        ".bb..........ba.",
        ".bb..........aa.",
        "..abb......baa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
    ],
];

/// The fittings of [`PART_IRIS`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const PART_IRIS_FIT: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "...aaccaaccaa...",
        "...acbbaacbba...",
        "..acbbbaacbbba..",
        "..acbbbaacbbba..",
        "..aaaaacbaaaaa..",
        "..aaaaabbaaaaa..",
        "..accccaacccca..",
        "..acbbbaacbbba..",
        "...acbbaacbba...",
        "...aabbaabbaa...",
        ".....aaaaaa.....",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "...aaabbbbaaa...",
        "...aabbccbbaa...",
        "..aabbbccbbbaa..",
        "..abbbbccbbbba..",
        "..abbbbccbbbba..",
        "..abbbbccbbbba..",
        "..abbbbccbbbba..",
        "..aabbbccbbbaa..",
        "...aabbccbbaa...",
        "...aaabbbbaaa...",
        ".....aaaaaa.....",
        "................",
        "................",
    ],
    [
        "................",
        "..........b.....",
        ".....aaaaaac....",
        "...aaaaaaaaaab..",
        "...aabaaaaaaa...",
        "..aaaaaaaaaaaa..",
        "..aaaaaaaaabaa..",
        "..aaaaaaaaaaaa..",
        "..abaaaaaaaaaa..",
        "..aaaaaaaaaaac..",
        "..aaaaacaaaaaa..",
        "...aaaaaaaaaa...",
        "...aabaaaaaba...",
        ".....aaaaaa.....",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "...accaaaacca...",
        "...acbaaaacba...",
        "..acbbaaaacbba..",
        "..acbaaaaaacba..",
        "..aaaaaaaaaaaa..",
        "..aaaaaaaaaaaa..",
        "..accaaaaaacca..",
        "..acbbaaaacbba..",
        "...acbaaaacba...",
        "...aabaaaabaa...",
        ".....aaaaaa.....",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "...aaaaaaaaaa...",
        "...aaaaaaaaaa...",
        "..aaaaabbaaaaa..",
        "..aaaabbbbaaaa..",
        "..aaaabccbaaaa..",
        "..aaaabccbaaaa..",
        "..aaaabbbbaaaa..",
        "..aaaaabbaaaaa..",
        "...aaaaaaaaaa...",
        "...aaaaaaaaaa...",
        ".....aaaaaa.....",
        "................",
        "................",
    ],
];

/// A ring vent (16 x 12 in a 16 x 16 box): a ring round steel slats.
/// Cool, hot (light between the slats), broken (a slat hanging), slats
/// opening, warming.
#[rustfmt::skip]
pub const PART_VENT: [[&str; 16]; 5] = [
    [
        ".....cccccc.....",
        "....cbbbbbba....",
        "...cb......ba...",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "...b........a...",
        "....ab....ba....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cbbbbbba....",
        "...cb......ba...",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "...b........a...",
        "....ab....ba....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cbbbbbba....",
        "...cb......ba...",
        "..cb........ba..",
        "..cb.........a..",
        "..cb.........a..",
        "..cb............",
        "..cb............",
        "..cb.........a..",
        "...b........a...",
        "....ab....ba....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cbbbbbba....",
        "...cb......ba...",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "...b........a...",
        "....ab....ba....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        ".....cccccc.....",
        "....cbbbbbba....",
        "...cb......ba...",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "..cb........ba..",
        "...b........a...",
        "....ab....ba....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// The fittings of [`PART_VENT`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const PART_VENT_FIT: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "....acccccca....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....acccccca....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....acccccca....",
        "......bbbb......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....cccccccc....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....cccccccc....",
        "....abbbbbba....",
        "......aaaa......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "....aaaaaaaa....",
        "....abbaaaaac...",
        "....aacbbaaaa...",
        "....aaaacbbaa...",
        "....aaaaaaaba...",
        "....abaaaaaaa...",
        "....aaaaaaca....",
        "......aaaa......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "....acccccca....",
        "....aaaaaaaa....",
        "....aaaaaaaa....",
        "....acccccca....",
        "....aaaaaaaa....",
        "....aaaaaaaa....",
        "....acccccca....",
        "......aaaa......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".....aaaaaa.....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....bbbbbbbb....",
        "....abbbbbba....",
        "....aaaaaaaa....",
        "....bbbbbbbb....",
        "....abbbbbba....",
        "......aaaa......",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
];

/// A dart bay (16 x 16): an armour frame round steel blast doors
/// with hazard chevrons. Shut, open (a launch light inside), blown
/// in, doors parting, doors half open.
#[rustfmt::skip]
pub const PART_BAY: [[&str; 16]; 5] = [
    [
        "................",
        ".cccccccccccccb.",
        ".cbbbbbbbbbbbba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cbaaaaaaaaaaba.",
        ".baaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".cccccccccccccb.",
        ".cbbbbbbbbbbbba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cbaaaaaaaaaaba.",
        ".baaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".ccccccccc......",
        ".cbbbbbbb.......",
        ".cb.............",
        ".cb...........b.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cbaaaaaaaaaaba.",
        ".baaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".cccccccccccccb.",
        ".cbbbbbbbbbbbba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cbaaaaaaaaaaba.",
        ".baaaaaaaaaaaaa.",
        "................",
    ],
    [
        "................",
        ".cccccccccccccb.",
        ".cbbbbbbbbbbbba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cb..........ba.",
        ".cbaaaaaaaaaaba.",
        ".baaaaaaaaaaaaa.",
        "................",
    ],
];

/// The fittings of [`PART_BAY`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const PART_BAY_FIT: [[&str; 16]; 5] = [
    [
        "................",
        "................",
        "................",
        "...aaaaaaaaaa...",
        "...bbbbabbbbb...",
        "...cbbbabbbbc...",
        "...acbbabbbca...",
        "...bacbabbcab...",
        "...bbacabcabb...",
        "...bbbaccabbb...",
        "...bbbbaabbbb...",
        "...bbbbabbbbb...",
        "...bbbbabbbbb...",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "...aaaaaaaaaa...",
        "...baaaaaaaab...",
        "...baaaaaaaab...",
        "...caaaaaaaac...",
        "...aaaaaaaaaa...",
        "...baaaaaaaab...",
        "...baaaaaaaab...",
        "...baaaaaaaab...",
        "...baaccccaab...",
        "...baaaaaaaab...",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "............b...",
        ".........ac.....",
        "...aaaaaaaaac...",
        "...aaaaaaaaaab..",
        "...aabbaaaaaa...",
        "...aaabbaaaaa...",
        "...aaaabbaaaa...",
        "...acaaabbaaa...",
        "...aaaaaaaaaa...",
        "...aaaaaaaaca...",
        "...aaaaaaaaaa...",
        "...aaabaaaaaa...",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "...aaaaaaaaaa...",
        "...bbbaaaabbb...",
        "...cbbaaaabbc...",
        "...acbaaaabca...",
        "...bacaaaacab...",
        "...bbaaaaaabb...",
        "...bbbaaaabbb...",
        "...bbbaaaabbb...",
        "...bbbaaaabbb...",
        "...bbbaaaabbb...",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        "...aaaaaaaaaa...",
        "...bbaaaaaabb...",
        "...cbaaaaaabc...",
        "...acaaaaaaca...",
        "...baaaaaaaab...",
        "...bbaaaaaabb...",
        "...bbaaaaaabb...",
        "...bbaaaaaabb...",
        "...bbaaccaabb...",
        "...bbaaaaaabb...",
        "................",
        "................",
        "................",
    ],
];

/// A warden's core (12 x 4): a slot visor in a bezel, never round.
/// Shut, open (a long slit of light), broken, opening.
#[rustfmt::skip]
pub const VISOR: [[&str; 4]; 4] = [
    [
        ".cccccccccb.",
        "cb.........a",
        "cb.........a",
        ".aaaaaaaaaa.",
    ],
    [
        ".cccccccccb.",
        "cb.........a",
        "cb.........a",
        ".aaaaaaaaaa.",
    ],
    [
        ".ccc..cccab.",
        "cb.........a",
        "cb.........a",
        ".aaaaaaaaaa.",
    ],
    [
        ".cccccccccb.",
        "c..........a",
        "c..........a",
        ".aaaaaaaaaa.",
    ],
];

/// The fittings of [`VISOR`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const VISOR_FIT: [[&str; 4]; 4] = [
    [
        "............",
        "..ccccacccb.",
        "..bbbbabbbb.",
        "............",
    ],
    [
        "............",
        "..bcccccccb.",
        "..abbbbbbba.",
        "............",
    ],
    [
        "............",
        "..aabaaacaa.",
        "..aaaaabaaa.",
        "............",
    ],
    [
        "............",
        ".caaaaaaaac.",
        ".baaaaaaaab.",
        "............",
    ],
];

/// CORE II's collar over the core (24 x 7): a hood of two plates,
/// closed, then parted round the emitter.
#[rustfmt::skip]
pub const CORE_COLLAR: [[&str; 7]; 2] = [
    [
        "......cccccc.cccccb.....",
        "....ccbbb.bb.bb.bbba....",
        "...cbbbbbbbb.bbbbbbbba..",
        "..cbbaaaaaaa.aaaaaaabba.",
        ".cbba..............abba.",
        ".cba................aba.",
        ".aa..................aa.",
    ],
    [
        "....ccca........cccb....",
        "..cc.bba........b.bbba..",
        ".cbbbbba........bbbbbba.",
        ".cbbaaaa........aaaabba.",
        "cbba................abba",
        "cba..................aba",
        "aa....................aa",
    ],
];

/// The fittings of [`CORE_COLLAR`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const CORE_COLLAR_FIT: [[&str; 7]; 2] = [
    [
        "............a...........",
        ".........c..a..c........",
        "............a...........",
        "............a...........",
        "........................",
        "........................",
        "........................",
    ],
    [
        "........................",
        "....c............c......",
        "........................",
        "........................",
        "........................",
        "........................",
        "........................",
    ],
];

/// The hot ring emitter under CORE II's parted collar (10 x 3).
#[rustfmt::skip]
pub const CORE_EMITTER: [&str; 3] = [
    ".bbccccbb.",
    "bccccccccb",
    ".abbbbbba.",
];

/// CARRIER II's twin barrels either side of the keel (20 x 8),
/// raised, then dropped with hot mouths.
#[rustfmt::skip]
pub const CARRIER_BARRELS: [[&str; 8]; 2] = [
    [
        "cbba............cbba",
        "....................",
        "cbba............cbba",
        "cbba............cbba",
        "....................",
        "....................",
        "....................",
        "....................",
    ],
    [
        "cbba............cbba",
        "....................",
        "cbba............cbba",
        "cbba............cbba",
        "cbba............cbba",
        "cbba............cbba",
        "....................",
        "....................",
    ],
];

/// The fittings of [`CARRIER_BARRELS`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const CARRIER_BARRELS_FIT: [[&str; 8]; 2] = [
    [
        "....................",
        "abba............abba",
        "....................",
        "....................",
        "abba............abba",
        ".aa..............aa.",
        "....................",
        "....................",
    ],
    [
        "....................",
        "abba............abba",
        "....................",
        "....................",
        "....................",
        "....................",
        "abba............abba",
        "bccb............bccb",
    ],
];

/// LANCER II's crown (48 x 10): a nozzle on each shoulder, a shut
/// cone, then flared petals round a hot mouth.
#[rustfmt::skip]
pub const LANCER_CROWN: [[&str; 10]; 2] = [
    [
        "................................................",
        "......ca................................ca......",
        ".....cbba..............................cbba.....",
        "....cbbbba............................cbbbba....",
        "....cbbbba............................cbbbba....",
        "....cbbbba............................cbbbba....",
        "................................................",
        "....cbbbba............................cbbbba....",
        "....aaaaaa............................aaaaaa....",
        "................................................",
    ],
    [
        "...c......c..........................c......c...",
        "..cba....cba........................cba....cba..",
        "...cba..cba..........................cba..cba...",
        "...cbb..bba..........................cbb..bba...",
        "....cbbbba............................cbbbba....",
        "....cbbbba............................cbbbba....",
        "................................................",
        "....cbbbba............................cbbbba....",
        "....aaaaaa............................aaaaaa....",
        "................................................",
    ],
];

/// The fittings of [`LANCER_CROWN`], frame for frame, in their own
/// sub-palette (named in `REGISTRY` below).
#[rustfmt::skip]
pub const LANCER_CROWN_FIT: [[&str; 10]; 2] = [
    [
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "................................................",
        "....abbbba............................abbbba....",
        "................................................",
        "................................................",
        "................................................",
    ],
    [
        "................................................",
        "................................................",
        "................................................",
        "......cc................................cc......",
        "................................................",
        "................................................",
        "....abbbba............................abbbba....",
        "................................................",
        "................................................",
        "................................................",
    ],
];

/// A long crack across a plate (8 x 6): the gap black, the upper
/// wall in shadow, the lower lip lit.
#[rustfmt::skip]
pub const CRACK_LONG: [&str; 6] = [
    "ba......",
    "caab....",
    ".ccaab..",
    "...ccaab",
    ".....cca",
    ".......c",
];

/// A forked crack down a plate (6 x 8).
#[rustfmt::skip]
pub const CRACK_FORK: [&str; 8] = [
    "..ba..",
    "..ca..",
    ".bac..",
    ".acba.",
    "bac.ab",
    "ac..ac",
    "a....a",
    "c....c",
];

/// A wreck's flung plate (6 x 4).
#[rustfmt::skip]
pub const SHARD_WIDE: [&str; 4] = [
    ".cccb.",
    "cbbbba",
    ".bbaa.",
    "..aa..",
];

/// A tall shard (4 x 6).
#[rustfmt::skip]
pub const SHARD_TALL: [&str; 6] = [
    ".cb.",
    "cbba",
    "cbba",
    ".bba",
    ".ba.",
    "..a.",
];

/// A strip of torn plate (7 x 3).
#[rustfmt::skip]
pub const SHARD_STRIP: [&str; 3] = [
    "cccccb.",
    ".bbbbba",
    "...aaa.",
];

/// A champion's crest (8 x 6): the tint read by shape as well as
/// colour. EMBER: a blaze round a hot heart.
#[rustfmt::skip]
pub const EMBER_CREST: [&str; 6] = [
    "....c...",
    "...cb...",
    "..cbba..",
    ".cbccba.",
    ".cbccba.",
    "..aaaa..",
];

/// QUICK: two chevrons diving, one over the other.
#[rustfmt::skip]
pub const QUICK_CREST: [&str; 6] = [
    "cb....bc",
    ".cb..bc.",
    "..abba..",
    "cb....bc",
    ".cb..bc.",
    "..abba..",
];

/// GILT: a crown of three points on a studded band.
#[rustfmt::skip]
pub const GILT_CREST: [&str; 6] = [
    "c..cc..c",
    "cb.cb.cb",
    "cbbcbbcb",
    "bbbbbbba",
    "bcbcbcba",
    "aaaaaaaa",
];

/// A gun port glowing while the boss fires (2 x 2): two frames that
/// move the light, not flash it.
#[rustfmt::skip]
pub const PORT: [[&str; 2]; 2] = [
    [
        "cb",
        "ba",
    ],
    [
        "bc",
        "ab",
    ],
];

/// A burning hole in a damaged hull (4 x 4): three frames of fire,
/// cycled under 3 a second.
#[rustfmt::skip]
pub const HOLE: [[&str; 4]; 3] = [
    [
        ".ab.",
        "abca",
        "acba",
        ".aa.",
    ],
    [
        ".ba.",
        "acba",
        "abca",
        ".aa.",
    ],
    [
        ".ab.",
        "acca",
        "abba",
        ".aa.",
    ],
];

/// Smoke over a broken part (6 x 6): a puff swelling and thinning in
/// three frames, its edge dithered by hand.
#[rustfmt::skip]
pub const PUFF: [[&str; 6]; 3] = [
    [
        "......",
        "..bb..",
        ".bccb.",
        ".bcba.",
        "..aa..",
        "......",
    ],
    [
        "..bb..",
        ".bccb.",
        "bccbba",
        "bcbbaa",
        ".baa..",
        "......",
    ],
    [
        ".a.ba.",
        "a.bb.a",
        ".bbbab",
        "abbaa.",
        ".a.a.a",
        "......",
    ],
];

/// One layer of rows in `palette`, at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// The bosses family's registry.
pub const ALL: &[Entry] = &[
    Entry {
        name: "SLAB",
        class: Class::Hull,
        frames: &[
            &[layer(&SLAB[0], pal::ARMOUR), layer(&SLAB_FIT[0], pal::TRIM)],
            &[layer(&SLAB[1], pal::ARMOUR), layer(&SLAB_FIT[1], pal::TRIM)],
            &[layer(&SLAB[2], pal::ARMOUR), layer(&SLAB_FIT[2], pal::TRIM)],
        ],
        twin: &[&hibit_bosses::SLAB],
    },
    Entry {
        name: "BARGE",
        class: Class::Hull,
        frames: &[
            &[
                layer(&BARGE[0], pal::ARMOUR),
                layer(&BARGE_FIT[0], pal::TRIM),
            ],
            &[
                layer(&BARGE[1], pal::ARMOUR),
                layer(&BARGE_FIT[1], pal::TRIM),
            ],
            &[
                layer(&BARGE[2], pal::ARMOUR),
                layer(&BARGE_FIT[2], pal::TRIM),
            ],
        ],
        twin: &[&hibit_bosses::BARGE],
    },
    Entry {
        name: "SPIRE",
        class: Class::Hull,
        frames: &[
            &[
                layer(&SPIRE[0], pal::ARMOUR),
                layer(&SPIRE_FIT[0], pal::TRIM),
            ],
            &[
                layer(&SPIRE[1], pal::ARMOUR),
                layer(&SPIRE_FIT[1], pal::TRIM),
            ],
            &[
                layer(&SPIRE[2], pal::ARMOUR),
                layer(&SPIRE_FIT[2], pal::TRIM),
            ],
        ],
        twin: &[&hibit_bosses::SPIRE],
    },
    Entry {
        name: "SKIFF",
        class: Class::Hull,
        frames: &[
            &[
                layer(&SKIFF[0], pal::ARMOUR),
                layer(&SKIFF_FIT[0], pal::TRIM),
            ],
            &[
                layer(&SKIFF[1], pal::ARMOUR),
                layer(&SKIFF_FIT[1], pal::TRIM),
            ],
        ],
        twin: &[&hibit_bosses::SKIFF],
    },
    Entry {
        name: "PICKET",
        class: Class::Hull,
        frames: &[
            &[
                layer(&PICKET[0], pal::ARMOUR),
                layer(&PICKET_FIT[0], pal::TRIM),
            ],
            &[
                layer(&PICKET[1], pal::ARMOUR),
                layer(&PICKET_FIT[1], pal::TRIM),
            ],
        ],
        twin: &[&hibit_bosses::PICKET],
    },
    Entry {
        name: "PART_TURRET",
        class: Class::Part,
        frames: &[
            &[
                layer(&PART_TURRET[0], pal::ARMOUR),
                layer(&PART_TURRET_FIT[0], pal::TRIM),
            ],
            &[
                layer(&PART_TURRET[1], pal::ARMOUR),
                layer(&PART_TURRET_FIT[1], pal::HOT),
            ],
            &[
                layer(&PART_TURRET[2], pal::ARMOUR),
                layer(&PART_TURRET_FIT[2], pal::SCORCH),
            ],
            &[
                layer(&PART_TURRET[3], pal::ARMOUR),
                layer(&PART_TURRET_FIT[3], pal::HOT),
            ],
            &[
                layer(&PART_TURRET[4], pal::ARMOUR),
                layer(&PART_TURRET_FIT[4], pal::HOT),
            ],
        ],
        twin: &[
            &hibit_bosses::TURRET[0],
            &hibit_bosses::TURRET[1],
            &hibit_bosses::TURRET[2],
        ],
    },
    Entry {
        name: "PART_IRIS",
        class: Class::Part,
        frames: &[
            &[
                layer(&PART_IRIS[0], pal::ARMOUR),
                layer(&PART_IRIS_FIT[0], pal::TRIM),
            ],
            &[
                layer(&PART_IRIS[1], pal::ARMOUR),
                layer(&PART_IRIS_FIT[1], pal::ORGAN),
            ],
            &[
                layer(&PART_IRIS[2], pal::ARMOUR),
                layer(&PART_IRIS_FIT[2], pal::SCORCH),
            ],
            &[
                layer(&PART_IRIS[3], pal::ARMOUR),
                layer(&PART_IRIS_FIT[3], pal::TRIM),
            ],
            &[
                layer(&PART_IRIS[4], pal::ARMOUR),
                layer(&PART_IRIS_FIT[4], pal::ORGAN),
            ],
        ],
        twin: &[
            &hibit_bosses::IRIS[0],
            &hibit_bosses::IRIS[1],
            &hibit_bosses::IRIS[2],
        ],
    },
    Entry {
        name: "PART_VENT",
        class: Class::Part,
        frames: &[
            &[
                layer(&PART_VENT[0], pal::ARMOUR),
                layer(&PART_VENT_FIT[0], pal::TRIM),
            ],
            &[
                layer(&PART_VENT[1], pal::ARMOUR),
                layer(&PART_VENT_FIT[1], pal::HOT),
            ],
            &[
                layer(&PART_VENT[2], pal::ARMOUR),
                layer(&PART_VENT_FIT[2], pal::SCORCH),
            ],
            &[
                layer(&PART_VENT[3], pal::ARMOUR),
                layer(&PART_VENT_FIT[3], pal::TRIM),
            ],
            &[
                layer(&PART_VENT[4], pal::ARMOUR),
                layer(&PART_VENT_FIT[4], pal::HOT),
            ],
        ],
        twin: &[
            &hibit_bosses::VENT[0],
            &hibit_bosses::VENT[1],
            &hibit_bosses::VENT[2],
        ],
    },
    Entry {
        name: "PART_BAY",
        class: Class::Part,
        frames: &[
            &[
                layer(&PART_BAY[0], pal::ARMOUR),
                layer(&PART_BAY_FIT[0], pal::DOORS),
            ],
            &[
                layer(&PART_BAY[1], pal::ARMOUR),
                layer(&PART_BAY_FIT[1], pal::DOORS),
            ],
            &[
                layer(&PART_BAY[2], pal::ARMOUR),
                layer(&PART_BAY_FIT[2], pal::SCORCH),
            ],
            &[
                layer(&PART_BAY[3], pal::ARMOUR),
                layer(&PART_BAY_FIT[3], pal::DOORS),
            ],
            &[
                layer(&PART_BAY[4], pal::ARMOUR),
                layer(&PART_BAY_FIT[4], pal::DOORS),
            ],
        ],
        twin: &[
            &hibit_bosses::BAY[0],
            &hibit_bosses::BAY[1],
            &hibit_bosses::BAY[2],
        ],
    },
    Entry {
        name: "VISOR",
        class: Class::Part,
        frames: &[
            &[
                layer(&VISOR[0], pal::ARMOUR),
                layer(&VISOR_FIT[0], pal::TRIM),
            ],
            &[
                layer(&VISOR[1], pal::ARMOUR),
                layer(&VISOR_FIT[1], pal::ORGAN),
            ],
            &[
                layer(&VISOR[2], pal::ARMOUR),
                layer(&VISOR_FIT[2], pal::SCORCH),
            ],
            &[
                layer(&VISOR[3], pal::ARMOUR),
                layer(&VISOR_FIT[3], pal::TRIM),
            ],
        ],
        twin: &[
            &hibit_bosses::VISOR[0],
            &hibit_bosses::VISOR[1],
            &hibit_bosses::VISOR[2],
        ],
    },
    Entry {
        name: "PORT",
        class: Class::Part,
        frames: &[&[layer(&PORT[0], pal::PORT)], &[layer(&PORT[1], pal::PORT)]],
        twin: &[],
    },
    Entry {
        name: "HOLE",
        class: Class::Effect,
        frames: &[
            &[layer(&HOLE[0], pal::FIRE)],
            &[layer(&HOLE[1], pal::FIRE)],
            &[layer(&HOLE[2], pal::FIRE)],
        ],
        twin: &[],
    },
    Entry {
        name: "PUFF",
        class: Class::Effect,
        frames: &[
            &[layer(&PUFF[0], pal::SMOKE)],
            &[layer(&PUFF[1], pal::SMOKE)],
            &[layer(&PUFF[2], pal::SMOKE)],
        ],
        twin: &[],
    },
    Entry {
        name: "CORE_COLLAR",
        class: Class::Part,
        frames: &[
            &[
                layer(&CORE_COLLAR[0], pal::ARMOUR),
                layer(&CORE_COLLAR_FIT[0], pal::TRIM),
            ],
            &[
                layer(&CORE_COLLAR[1], pal::ARMOUR),
                layer(&CORE_COLLAR_FIT[1], pal::TRIM),
            ],
        ],
        twin: &[&hibit_bosses::COLLAR[0], &hibit_bosses::COLLAR[1]],
    },
    Entry {
        name: "CORE_EMITTER",
        class: Class::Part,
        frames: &[&[layer(&CORE_EMITTER, pal::HOT)]],
        twin: &[&hibit_bosses::EMITTER],
    },
    Entry {
        name: "CARRIER_BARRELS",
        class: Class::Part,
        frames: &[
            &[
                layer(&CARRIER_BARRELS[0], pal::ARMOUR),
                layer(&CARRIER_BARRELS_FIT[0], pal::TRIM),
            ],
            &[
                layer(&CARRIER_BARRELS[1], pal::ARMOUR),
                layer(&CARRIER_BARRELS_FIT[1], pal::HOT),
            ],
        ],
        twin: &[&hibit_bosses::BARRELS[0], &hibit_bosses::BARRELS[1]],
    },
    Entry {
        name: "LANCER_CROWN",
        class: Class::Part,
        frames: &[
            &[
                layer(&LANCER_CROWN[0], pal::ARMOUR),
                layer(&LANCER_CROWN_FIT[0], pal::TRIM),
            ],
            &[
                layer(&LANCER_CROWN[1], pal::ARMOUR),
                layer(&LANCER_CROWN_FIT[1], pal::HOT),
            ],
        ],
        twin: &[&hibit_bosses::CROWN[0], &hibit_bosses::CROWN[1]],
    },
    Entry {
        name: "CRACK_LONG",
        class: Class::Effect,
        frames: &[&[layer(&CRACK_LONG, pal::CRACK)]],
        twin: &[&hibit_bosses::CRACK_LONG],
    },
    Entry {
        name: "CRACK_FORK",
        class: Class::Effect,
        frames: &[&[layer(&CRACK_FORK, pal::CRACK)]],
        twin: &[&hibit_bosses::CRACK_FORK],
    },
    Entry {
        name: "SHARD_WIDE",
        class: Class::Effect,
        frames: &[&[layer(&SHARD_WIDE, pal::BURNT)]],
        twin: &[&hibit_bosses::SHARD_WIDE],
    },
    Entry {
        name: "SHARD_TALL",
        class: Class::Effect,
        frames: &[&[layer(&SHARD_TALL, pal::BURNT)]],
        twin: &[&hibit_bosses::SHARD_TALL],
    },
    Entry {
        name: "SHARD_STRIP",
        class: Class::Effect,
        frames: &[&[layer(&SHARD_STRIP, pal::BURNT)]],
        twin: &[&hibit_bosses::SHARD_STRIP],
    },
    Entry {
        name: "EMBER_CREST",
        class: Class::Mark,
        frames: &[&[layer(&EMBER_CREST, pal::ARMOUR)]],
        twin: &[&hibit_bosses::EMBER_CREST],
    },
    Entry {
        name: "QUICK_CREST",
        class: Class::Mark,
        frames: &[&[layer(&QUICK_CREST, pal::ARMOUR)]],
        twin: &[&hibit_bosses::QUICK_CREST],
    },
    Entry {
        name: "GILT_CREST",
        class: Class::Mark,
        frames: &[&[layer(&GILT_CREST, pal::ARMOUR)]],
        twin: &[&hibit_bosses::GILT_CREST],
    },
];

/// Places on a hull, art px from its top-left.
pub type Spots = &'static [(i32, i32)];

/// Where the SLAB's gun ports glow while it fires: the flank plates and
/// the prow beside the chin gun.
pub const SLAB_PORTS: [(i32, i32); 4] = [(3, 19), (59, 19), (25, 24), (37, 24)];
/// Where a damaged SLAB burns (the first three below two thirds of its
/// health, the rest below one third), on plate between its parts.
pub const SLAB_HOLES: [(i32, i32); 7] = [
    (2, 18),
    (58, 24),
    (17, 24),
    (44, 24),
    (3, 12),
    (57, 12),
    (24, 26),
];
/// Where the SLAB's plates crack, by the hi-bit crack list's order (its
/// art and stage come from there): the claws, then the slopes.
pub const SLAB_CRACKS: [(i32, i32); 4] = [(0, 24), (2, 9), (56, 24), (57, 9)];
/// A champion SLAB's crests, on its flank plates.
pub const SLAB_CRESTS: [(i32, i32); 2] = [(0, 17), (56, 17)];

/// The BARGE's gun ports: the pods' outer faces and the bridge.
pub const BARGE_PORTS: [(i32, i32); 4] = [(6, 20), (64, 20), (25, 4), (45, 4)];
pub const BARGE_HOLES: [(i32, i32); 7] = [
    (2, 8),
    (66, 8),
    (24, 9),
    (5, 18),
    (63, 18),
    (44, 9),
    (30, 22),
];
/// The BARGE's cracks: the bridge's sides and the keel.
pub const BARGE_CRACKS: [(i32, i32); 4] = [(24, 8), (24, 17), (42, 8), (40, 17)];
/// A champion BARGE's crests, on its wing plates.
pub const BARGE_CRESTS: [(i32, i32); 2] = [(0, 7), (64, 7)];

/// The SPIRE's gun ports: the lance's last ring and the head.
pub const SPIRE_PORTS: [(i32, i32); 4] = [(19, 30), (27, 30), (9, 4), (37, 4)];
pub const SPIRE_HOLES: [(i32, i32); 7] = [
    (8, 3),
    (36, 3),
    (19, 17),
    (1, 22),
    (43, 22),
    (25, 19),
    (12, 5),
];
/// The SPIRE's cracks: the head's top, then the pods.
pub const SPIRE_CRACKS: [(i32, i32); 4] = [(6, 3), (2, 20), (40, 20), (34, 3)];
/// A champion SPIRE's crest, on its neck.
pub const SPIRE_CRESTS: [(i32, i32); 1] = [(20, 17)];

/// A warden's cracks: a wing or fin each stage.
pub const SKIFF_CRACKS: [(i32, i32); 2] = [(1, 12), (32, 9)];
pub const PICKET_CRACKS: [(i32, i32); 2] = [(1, 12), (24, 12)];

/// A zone boss's hull entry and its gun ports and burning holes (the
/// first three below two thirds of its health, the rest below one
/// third), from its top-left.
pub fn hull(kind: BossKind) -> (&'static Entry, Spots, Spots) {
    match kind {
        BossKind::Core => (entry("SLAB"), &SLAB_PORTS, &SLAB_HOLES),
        BossKind::Carrier => (entry("BARGE"), &BARGE_PORTS, &BARGE_HOLES),
        BossKind::Lancer => (entry("SPIRE"), &SPIRE_PORTS, &SPIRE_HOLES),
    }
}

/// A warden's hull entry.
pub fn warden(warden: Warden) -> &'static Entry {
    match warden {
        Warden::Skiff => entry("SKIFF"),
        Warden::Picket => entry("PICKET"),
    }
}

/// Where a hull's cracks go (by the hi-bit crack list's order) and a
/// champion's crests sit, by the hull's entry name.
pub fn marks(hull: &str) -> (Spots, Spots) {
    match hull {
        "SLAB" => (&SLAB_CRACKS, &SLAB_CRESTS),
        "BARGE" => (&BARGE_CRACKS, &BARGE_CRESTS),
        "SPIRE" => (&SPIRE_CRACKS, &SPIRE_CRESTS),
        "SKIFF" => (&SKIFF_CRACKS, &[]),
        "PICKET" => (&PICKET_CRACKS, &[]),
        _ => (&[], &[]),
    }
}

/// A second-form part's closed and open frames and where it goes from
/// its boss's top-left (the hi-bit places, halved).
pub fn mk2(kind: BossKind) -> (&'static Entry, (i32, i32)) {
    let (x, y) = match kind {
        BossKind::Core => hibit_bosses::COLLAR_AT,
        BossKind::Carrier => hibit_bosses::BARRELS_AT,
        BossKind::Lancer => hibit_bosses::CROWN_AT,
    };
    let at = (x / 2, y / 2);
    match kind {
        BossKind::Core => (entry("CORE_COLLAR"), at),
        BossKind::Carrier => (entry("CARRIER_BARRELS"), at),
        BossKind::Lancer => (entry("LANCER_CROWN"), at),
    }
}

/// Where CORE II's emitter glows under its parted collar.
pub fn emitter_at() -> (i32, i32) {
    let (x, y) = hibit_bosses::EMITTER_AT;
    (x / 2, y / 2)
}

/// The entry called `name` in this family.
pub fn entry(name: &str) -> &'static Entry {
    ALL.iter().find(|e| e.name == name).unwrap_or(&ALL[0])
}

/// Entries still holding a phase 0 script draft: none, every boss piece
/// is drawn by hand.
pub const DRAFTS: &[&str] = &[];
