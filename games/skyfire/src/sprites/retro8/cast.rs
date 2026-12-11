//! Retro8 cast art: the nine enemy kinds (and a stacker leading its
//! stack), the escort and decoy, the pods, their letters and the item
//! cradle, scrap, the elite pips, the dock's exit beacon, the turret's
//! barrel.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1. Palettes
//! in `palette::retro8::cast`; drawn by `game::draw::retro8::cast`.
//!
//! Every kind is drawn by hand as two `.abc` layers (decision 1, the
//! layered cartridge): its body, and a part in a second sub-palette (a
//! canopy, a dome, an eye, gun ports, a ring, a hull). The second layer
//! is stored cropped to its box over all frames, at a fixed offset in
//! the actor (`*_AT`). Each kind idles on four beats (decision 7); light
//! falls from the top left; the black keyline comes from the blitter,
//! never from the art. Original designs.

use super::{Class, Entry};
use crate::palette::retro8::cast as pal;
use crate::sprites::{hibit_cast, hibit_late, hibit_scene};
use sandbox_ui::pixel::SpriteLayer;
use skyfire_core::{Elite, Kind};

/// A dart: a crimson arrowhead diving nose down, a spine to its engine
/// at the top (rear). Idle: four beats of the engine's flame, the
/// wingtips catching a light on the last.
#[rustfmt::skip]
pub const DART: [[&str; 12]; 4] = [
    [
        "cb..........ca",
        "cbb........cba",
        ".cbb..ba..cba.",
        ".cbba.cb.cbba.",
        "..cbbacbbabba.",
        "..cbbbcbbbba..",
        "...cbb..bba...",
        "....cb..ba....",
        "....cbbbba....",
        ".....cbba.....",
        ".....cbaa.....",
        "......ba......",
    ],
    [
        "cb..........ca",
        "cbb........cba",
        ".cbb..ba..cba.",
        ".cbba.cb.cbba.",
        "..cbbacbbabba.",
        "..cbbbcbbbba..",
        "...cbb..bba...",
        "....cb..ba....",
        "....cbbbba....",
        ".....cbba.....",
        ".....cbaa.....",
        "......ba......",
    ],
    [
        "cb..........ca",
        "cbb........cba",
        ".cbb..ba..cba.",
        ".cbba.cb.cbba.",
        "..cbbacbbabba.",
        "..cbbbcbbbba..",
        "...cbb..bba...",
        "....cb..ba....",
        "....cbbbba....",
        ".....cbba.....",
        ".....cbaa.....",
        "......ba......",
    ],
    [
        ".b..........c.",
        "cbb........cba",
        ".cbb..ba..cba.",
        ".cbba.cb.cbba.",
        "..cbbacbbabba.",
        "..cbbbcbbbba..",
        "...cbb..bba...",
        "....cb..ba....",
        "....cbbbba....",
        ".....cbba.....",
        ".....cbaa.....",
        "......ba......",
    ],
];

/// The dart's engine flame and black canopy ([`DART`]'s second layer).
#[rustfmt::skip]
pub const DART_LIT: [[&str; 8]; 4] = [
    [
        "......b.......",
        "......cb......",
        "..............",
        "..............",
        "..............",
        "..............",
        "......ca......",
        "......aa......",
    ],
    [
        "......bb......",
        "......cc......",
        "..............",
        "..............",
        "..............",
        "..............",
        "......ca......",
        "......aa......",
    ],
    [
        ".......b......",
        "......bc......",
        "..............",
        "..............",
        "..............",
        "..............",
        "......ca......",
        "......aa......",
    ],
    [
        "c............c",
        "......cb......",
        "..............",
        "..............",
        "..............",
        "..............",
        "......ca......",
        "......aa......",
    ],
];

/// A sweeper: a toxic-green saucer, a dark rim band whose three lights
/// chase round it over four beats, a short keel under it.
#[rustfmt::skip]
pub const SWEEPER: [[&str; 12]; 4] = [
    [
        "..............",
        "..............",
        "..............",
        "...c......a...",
        "..cccccbbbba..",
        ".ccbbbbbbbbbb.",
        "cbbbbbbbbbbbba",
        "acaaacaaacaaaa",
        ".abbbbbbbbbba.",
        "...aaaaaaaa...",
        ".....abba.....",
        "..............",
    ],
    [
        "..............",
        "..............",
        "..............",
        "...c......a...",
        "..cccccbbbba..",
        ".ccbbbbbbbbbb.",
        "cbbbbbbbbbbbba",
        "aacaaacaaacaaa",
        ".abbbbbbbbbba.",
        "...aaaaaaaa...",
        ".....abba.....",
        "..............",
    ],
    [
        "..............",
        "..............",
        "..............",
        "...c......a...",
        "..cccccbbbba..",
        ".ccbbbbbbbbbb.",
        "cbbbbbbbbbbbba",
        "aaacaaacaaacaa",
        ".abbbbbbbbbba.",
        "...aaaaaaaa...",
        ".....abba.....",
        "..............",
    ],
    [
        "..............",
        "..............",
        "..............",
        "...c......a...",
        "..cccccbbbba..",
        ".ccbbbbbbbbbb.",
        "cbbbbbbbbbbbba",
        "aaaacaaacaaaca",
        ".abbbbbbbbbba.",
        "...aaaaaaaa...",
        ".....abba.....",
        "..............",
    ],
];

/// The sweeper's glass dome ([`SWEEPER`]'s second layer).
#[rustfmt::skip]
pub const SWEEPER_DOME: [[&str; 3]; 4] = [
    [
        ".ccbb.",
        "cbbbbb",
        "bbbbbb",
    ],
    [
        ".ccbb.",
        "cbbbbb",
        "bbbbbb",
    ],
    [
        ".ccbb.",
        "cbbbbb",
        "bbbbbb",
    ],
    [
        ".ccbb.",
        "cbbbbb",
        "bbbbbb",
    ],
];

/// A hunter: a teal seeker, a round head with one hot eye that scans
/// left, middle, right, middle; two fangs reaching down.
#[rustfmt::skip]
pub const HUNTER: [[&str; 12]; 4] = [
    [
        "....cccb....",
        "..ccbbbbba..",
        ".cbbbbbbbba.",
        ".cbb....bba.",
        "cbb......bba",
        "cbb......bba",
        ".abb....bba.",
        ".cbaabbaaba.",
        ".cb......ba.",
        ".cb......ba.",
        "..cb....ba..",
        "...b....a...",
    ],
    [
        "....cccb....",
        "..ccbbbbba..",
        ".cbbbbbbbba.",
        ".cbb....bba.",
        "cbb......bba",
        "cbb......bba",
        ".abb....bba.",
        ".cbaabbaaba.",
        ".cb......ba.",
        ".cb......ba.",
        "..cb....ba..",
        "...b....a...",
    ],
    [
        "....cccb....",
        "..ccbbbbba..",
        ".cbbbbbbbba.",
        ".cbb....bba.",
        "cbb......bba",
        "cbb......bba",
        ".abb....bba.",
        ".cbaabbaaba.",
        ".cb......ba.",
        ".cb......ba.",
        "..cb....ba..",
        "...b....a...",
    ],
    [
        "....cccb....",
        "..ccbbbbba..",
        ".cbbbbbbbba.",
        ".cbb....bba.",
        "cbb......bba",
        "cbb......bba",
        ".abb....bba.",
        ".cbaabbaaba.",
        ".cb......ba.",
        ".cb......ba.",
        "..cb....ba..",
        "...b....a...",
    ],
];

/// The hunter's eye ([`HUNTER`]'s second layer).
#[rustfmt::skip]
pub const HUNTER_EYE: [[&str; 4]; 4] = [
    [
        ".aaaa.",
        "abcbba",
        "abbbba",
        ".aaaa.",
    ],
    [
        ".aaaa.",
        "abccba",
        "abbbba",
        ".aaaa.",
    ],
    [
        ".aaaa.",
        "abbcca",
        "abbbba",
        ".aaaa.",
    ],
    [
        ".aaaa.",
        "abccba",
        "abbbba",
        ".aaaa.",
    ],
];

/// A gunship: a teal heavy, two engine nacelles at its rear, a wing
/// with four gun ports, side cannons and a nose gun. Idle: the
/// engines breathe and the ports and muzzles glow in turn.
#[rustfmt::skip]
pub const GUNSHIP: [[&str; 20]; 4] = [
    [
        "............................",
        "....c..b............c..b....",
        "...cbbbba...cbba...cbbbba...",
        "...cbbbba..cbbbba..cbbbba...",
        "..ccbbbbba.cbaaba.cbbbbbba..",
        ".ccccccccccccccccccccccccbb.",
        "cbbbbbbbbaccbbbbbacbbbbbbbba",
        "cbb..bb..acbbbbbbac..bb..bba",
        "cbb..bb..acbbaabbac..bb..bba",
        ".aaaaaaaaacbbbbbbaaaaaaaaaa.",
        "..cbbba..cbbbbbbbba..cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbaa...cbbbbbba...cbaaa..",
        "...cba.....cbbbba.....cba...",
        "...cba.....cbbbba.....cba...",
        "............cbba............",
        "............cbba............",
        "............abba............",
        ".............aa.............",
    ],
    [
        "............................",
        "....c..b............c..b....",
        "...cbbbba...cbba...cbbbba...",
        "...cbbbba..cbbbba..cbbbba...",
        "..ccbbbbba.cbaaba.cbbbbbba..",
        ".ccccccccccccccccccccccccbb.",
        "cbbbbbbbbaccbbbbbacbbbbbbbba",
        "cbb..bb..acbbbbbbac..bb..bba",
        "cbb..bb..acbbaabbac..bb..bba",
        ".aaaaaaaaacbbbbbbaaaaaaaaaa.",
        "..cbbba..cbbbbbbbba..cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbaa...cbbbbbba...cbaaa..",
        "...cba.....cbbbba.....cba...",
        "...cba.....cbbbba.....cba...",
        "............cbba............",
        "............cbba............",
        "............abba............",
        ".............aa.............",
    ],
    [
        "............................",
        "....c..b............c..b....",
        "...cbbbba...cbba...cbbbba...",
        "...cbbbba..cbbbba..cbbbba...",
        "..ccbbbbba.cbaaba.cbbbbbba..",
        ".ccccccccccccccccccccccccbb.",
        "cbbbbbbbbaccbbbbbacbbbbbbbba",
        "cbb..bb..acbbbbbbac..bb..bba",
        "cbb..bb..acbbaabbac..bb..bba",
        ".aaaaaaaaacbbbbbbaaaaaaaaaa.",
        "..cbbba..cbbbbbbbba..cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbaa...cbbbbbba...cbaaa..",
        "...cba.....cbbbba.....cba...",
        "...cba.....cbbbba.....cba...",
        "............cbba............",
        "............cbba............",
        "............abba............",
        ".............aa.............",
    ],
    [
        "............................",
        "....c..b............c..b....",
        "...cbbbba...cbba...cbbbba...",
        "...cbbbba..cbbbba..cbbbba...",
        "..ccbbbbba.cbaaba.cbbbbbba..",
        ".ccccccccccccccccccccccccbb.",
        "cbbbbbbbbaccbbbbbacbbbbbbbba",
        "cbb..bb..acbbbbbbac..bb..bba",
        "cbb..bb..acbbaabbac..bb..bba",
        ".aaaaaaaaacbbbbbbaaaaaaaaaa.",
        "..cbbba..cbbbbbbbba..cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbba...cbb..bba...cbbba..",
        "..cbbaa...cbbbbbba...cbaaa..",
        "...cba.....cbbbba.....cba...",
        "...cba.....cbbbba.....cba...",
        "............cbba............",
        "............cbba............",
        "............abba............",
        ".............aa.............",
    ],
];

/// The gunship's flames, ports and muzzles ([`GUNSHIP`]'s second layer).
#[rustfmt::skip]
pub const GUNSHIP_GUNS: [[&str; 17]; 4] = [
    [
        "..bb..............bb..",
        "..cc..............cc..",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "bb..bb..........bb..bb",
        "aa..aa..........aa..aa",
        "......................",
        "......................",
        "..........cb..........",
        "..........ba..........",
        "......................",
        "......................",
        "......................",
        "bb..................bb",
    ],
    [
        "......................",
        "..cc..............cc..",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "cb..bb..........bb..cb",
        "aa..aa..........aa..aa",
        "......................",
        "......................",
        "..........cb..........",
        "..........ba..........",
        "......................",
        "......................",
        "......................",
        "bb..................bb",
    ],
    [
        "..cb..............cb..",
        "..cc..............cc..",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "bb..cb..........cb..bb",
        "aa..aa..........aa..aa",
        "......................",
        "......................",
        "..........cb..........",
        "..........ba..........",
        "......................",
        "......................",
        "......................",
        "bb..................bb",
    ],
    [
        "......................",
        "..cc..............cc..",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "bb..bb..........bb..bb",
        "aa..aa..........aa..aa",
        "......................",
        "......................",
        "..........cb..........",
        "..........ba..........",
        "......................",
        "......................",
        "......................",
        "cb..................cb",
    ],
];

/// A turret: a scarlet gun dome sunk in an armoured ring set into the
/// hull, its core pulsing; the barrel ([`TURRET_BARREL`]) is drawn
/// over it.
#[rustfmt::skip]
pub const TURRET: [[&str; 16]; 4] = [
    [
        "................",
        "................",
        "................",
        ".....ccbbbb.....",
        "....ccbbbbbb....",
        "...ccbbbbbbba...",
        "...cbbaaaabba...",
        "...cbbaccabba...",
        "...cbbacbabaa...",
        "...cbbaaaabaa...",
        "...bbbbbbbbaa...",
        "....bbbbbaaa....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        ".....ccbbbb.....",
        "....ccbbbbbb....",
        "...ccbbbbbbba...",
        "...cbbaaaabba...",
        "...cbbaccabba...",
        "...cbbaccabaa...",
        "...cbbaaaabaa...",
        "...bbbbbbbbaa...",
        "....bbbbbaaa....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        ".....ccbbbb.....",
        "....ccbbbbbb....",
        "...ccbbbbbbba...",
        "...cbbaaaabba...",
        "...cbbabbabba...",
        "...cbbabbabaa...",
        "...cbbaaaabaa...",
        "...bbbbbbbbaa...",
        "....bbbbbaaa....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        "................",
        ".....ccbbbb.....",
        "....ccbbbbbb....",
        "...ccbbbbbbba...",
        "...cbbaaaabba...",
        "...cbbacbabba...",
        "...cbbabbabaa...",
        "...cbbaaaabaa...",
        "...bbbbbbbbaa...",
        "....bbbbbaaa....",
        ".....aaaaaa.....",
        "................",
        "................",
        "................",
    ],
];

/// The turret's grey armoured ring ([`TURRET`]'s second layer).
#[rustfmt::skip]
pub const TURRET_RING: [[&str; 16]; 4] = [
    [
        ".....cccccb.....",
        "...cccccbbbbb...",
        "..ccbaaaaaaaab..",
        ".cbaa......bbba.",
        ".cba........bba.",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "bbb..........bba",
        ".bbb........bba.",
        ".bbbb......bbba.",
        "..bbbbbbbbbbba..",
        "...bbbbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccb.....",
        "...cccccbbbbb...",
        "..ccbaaaaaaaab..",
        ".cbaa......bbba.",
        ".cba........bba.",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "bbb..........bba",
        ".bbb........bba.",
        ".bbbb......bbba.",
        "..bbbbbbbbbbba..",
        "...bbbbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccb.....",
        "...cccccbbbbb...",
        "..ccbaaaaaaaab..",
        ".cbaa......bbba.",
        ".cba........bba.",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "bbb..........bba",
        ".bbb........bba.",
        ".bbbb......bbba.",
        "..bbbbbbbbbbba..",
        "...bbbbbbbbaa...",
        ".....aaaaaa.....",
    ],
    [
        ".....cccccb.....",
        "...cccccbbbbb...",
        "..ccbaaaaaaaab..",
        ".cbaa......bbba.",
        ".cba........bba.",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "cba..........bba",
        "bbb..........bba",
        ".bbb........bba.",
        ".bbbb......bbba.",
        "..bbbbbbbbbbba..",
        "...bbbbbbbbaa...",
        ".....aaaaaa.....",
    ],
];

/// A cargo freighter: three corrugated brown containers in a grey
/// hull, a lit bridge at its bow; running lights chase along its keel.
#[rustfmt::skip]
pub const FREIGHTER: [[&str; 20]; 4] = [
    [
        "................................",
        "................................",
        "................................",
        "................................",
        "...cccccccb.cccccccb.cccccccb...",
        "...cbcbcbca.cbcbcbca.cbcbcbca...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...bbbbbbba.bbbbbbba.bbbbbbba...",
        "...aaaaaaaa.aaaaaaaa.aaaaaaaa...",
        ".c.......c.......c.......c......",
        "................................",
        "................................",
        "................................",
        ".............cccc...............",
        "................................",
        "................................",
    ],
    [
        "................................",
        "................................",
        "................................",
        "................................",
        "...cccccccb.cccccccb.cccccccb...",
        "...cbcbcbca.cbcbcbca.cbcbcbca...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...bbbbbbba.bbbbbbba.bbbbbbba...",
        "...aaaaaaaa.aaaaaaaa.aaaaaaaa...",
        "...c.......c.......c.......c....",
        "................................",
        "................................",
        "................................",
        ".............cccc...............",
        "................................",
        "................................",
    ],
    [
        "................................",
        "................................",
        "................................",
        "................................",
        "...cccccccb.cccccccb.cccccccb...",
        "...cbcbcbca.cbcbcbca.cbcbcbca...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...bbbbbbba.bbbbbbba.bbbbbbba...",
        "...aaaaaaaa.aaaaaaaa.aaaaaaaa...",
        ".....c.......c.......c.......c..",
        "................................",
        "................................",
        "................................",
        ".............cccc...............",
        "................................",
        "................................",
    ],
    [
        "................................",
        "................................",
        "................................",
        "................................",
        "...cccccccb.cccccccb.cccccccb...",
        "...cbcbcbca.cbcbcbca.cbcbcbca...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...cbababaa.cbababaa.cbababaa...",
        "...bbbbbbba.bbbbbbba.bbbbbbba...",
        "...aaaaaaaa.aaaaaaaa.aaaaaaaa...",
        ".......c.......c.......c.......c",
        "................................",
        "................................",
        "................................",
        ".............cccc...............",
        "................................",
        "................................",
    ],
];

/// The freighter's grey hull ([`FREIGHTER`]'s second layer).
#[rustfmt::skip]
pub const FREIGHTER_HULL: [[&str; 20]; 4] = [
    [
        "....cbba................cbba....",
        "....caaa................caaa....",
        "..cccccccccccccccccccccccccccb..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "c.bbbbbbb.bbbbbbb.bbbbbbb.bbbbba",
        ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
        ".........cbbbbbbbbbbbba.........",
        "...........cb....bbba...........",
        ".............cbbba..............",
        "..............aaa...............",
    ],
    [
        "....cbba................cbba....",
        "....caaa................caaa....",
        "..cccccccccccccccccccccccccccb..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cbb.bbbbbbb.bbbbbbb.bbbbbbb.bbba",
        ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
        ".........cbbbbbbbbbbbba.........",
        "...........cb....bbba...........",
        ".............cbbba..............",
        "..............aaa...............",
    ],
    [
        "....cbba................cbba....",
        "....caaa................caaa....",
        "..cccccccccccccccccccccccccccb..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cbbbb.bbbbbbb.bbbbbbb.bbbbbbb.ba",
        ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
        ".........cbbbbbbbbbbbba.........",
        "...........cb....bbba...........",
        ".............cbbba..............",
        "..............aaa...............",
    ],
    [
        "....cbba................cbba....",
        "....caaa................caaa....",
        "..cccccccccccccccccccccccccccb..",
        ".cbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cba........b........b........aba",
        "cbbbbbb.bbbbbbb.bbbbbbb.bbbbbbb.",
        ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
        "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
        ".........cbbbbbbbbbbbba.........",
        "...........cb....bbba...........",
        ".............cbbba..............",
        "..............aaa...............",
    ],
];

/// A mine layer: a copper manta, its wings swept down either side of a
/// body with the mine bay's hatch open in it, the mine inside glowing
/// up and down.
#[rustfmt::skip]
pub const LAYER: [[&str; 14]; 4] = [
    [
        "................",
        "....cccccbbb....",
        "..ccbbbbbbbbba..",
        ".cbbbbbbbbbbbba.",
        "cbbbbbbbbbbbbbba",
        "cbbbaabbbbaabbba",
        "cbba.abbbba.abba",
        "cba..a....a..aba",
        "cb...a....a...ba",
        "c....a....a....a",
        ".....aa..aa.....",
        "......abba......",
        ".......aa.......",
        "................",
    ],
    [
        "................",
        "....cccccbbb....",
        "..ccbbbbbbbbba..",
        ".cbbbbbbbbbbbba.",
        "cbbbbbbbbbbbbbba",
        "cbbbaabbbbaabbba",
        "cbba.abbbba.abba",
        "cba..a....a..aba",
        "cb...a....a...ba",
        "c....a....a....a",
        ".....aa..aa.....",
        "......abba......",
        ".......aa.......",
        "................",
    ],
    [
        "................",
        "....cccccbbb....",
        "..ccbbbbbbbbba..",
        ".cbbbbbbbbbbbba.",
        "cbbbbbbbbbbbbbba",
        "cbbbaabbbbaabbba",
        "cbba.abbbba.abba",
        "cba..a....a..aba",
        "cb...a....a...ba",
        "c....a....a....a",
        ".....aa..aa.....",
        "......abba......",
        ".......aa.......",
        "................",
    ],
    [
        "................",
        "....cccccbbb....",
        "..ccbbbbbbbbba..",
        ".cbbbbbbbbbbbba.",
        "cbbbbbbbbbbbbbba",
        "cbbbaabbbbaabbba",
        "cbba.abbbba.abba",
        "cba..a....a..aba",
        "cb...a....a...ba",
        "c....a....a....a",
        ".....aa..aa.....",
        "......abba......",
        ".......aa.......",
        "................",
    ],
];

/// The layer's bay and mine ([`LAYER`]'s second layer).
#[rustfmt::skip]
pub const LAYER_BAY: [[&str; 4]; 4] = [
    [
        "aaaa",
        "abba",
        "abba",
        ".aa.",
    ],
    [
        "aaaa",
        "abca",
        "acba",
        ".aa.",
    ],
    [
        "aaaa",
        "acca",
        "acca",
        ".aa.",
    ],
    [
        "aaaa",
        "abca",
        "acba",
        ".aa.",
    ],
];

/// A stacker: a steel spine with three tiers of arms, each narrower
/// than the one above, a lens at its nose. Idle: a light runs down
/// the tiers to the lens, the stack it fires.
#[rustfmt::skip]
pub const STACKER: [[&str; 16]; 4] = [
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
];

/// The stacker's tier lights and lens ([`STACKER`]'s second layer).
#[rustfmt::skip]
pub const STACKER_LIGHTS: [[&str; 14]; 4] = [
    [
        "bb......bb",
        "..........",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "...aaaa...",
        "....aa....",
    ],
    [
        "aa......aa",
        "..........",
        "..........",
        "..........",
        "..........",
        "..bb..bb..",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "...aaaa...",
        "....aa....",
    ],
    [
        "aa......aa",
        "..........",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "..........",
        "..bb..bb..",
        "..........",
        "..........",
        "...aaaa...",
        "....aa....",
    ],
    [
        "aa......aa",
        "..........",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "...abba...",
        "....bb....",
    ],
];

/// A stacker leading its stack, by stage (`cast::lead_stage`): its
/// tiers light one by one and the lens heats to white, never a blink.
#[rustfmt::skip]
pub const STACKER_LEAD: [[&str; 16]; 3] = [
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
    [
        "......cbba......",
        ".cccccccbbbbbba.",
        "cbb..bbbbbb..bba",
        "cba...cbba...cba",
        ".a....cbba....a.",
        "......cbba......",
        "...ccccccbbba...",
        "...cb..bb..ba...",
        "...ca.cbba.ca...",
        "......cbba......",
        "....cccbbbba....",
        "....c..bb..a....",
        "....a.cbba.a....",
        "......cbba......",
        "................",
        "................",
    ],
];

/// The leading stacker's lights ([`STACKER_LEAD`]'s second layer).
#[rustfmt::skip]
pub const STACKER_LEAD_LIGHTS: [[&str; 14]; 3] = [
    [
        "bb......bb",
        "..........",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "...abba...",
        "....aa....",
    ],
    [
        "bb......bb",
        "..........",
        "..........",
        "..........",
        "..........",
        "..bb..bb..",
        "..........",
        "..........",
        "..........",
        "..aa..aa..",
        "..........",
        "..........",
        "...bbbb...",
        "....bb....",
    ],
    [
        "bb......bb",
        "..........",
        "..........",
        "..........",
        "..........",
        "..bb..bb..",
        "..........",
        "..........",
        "..........",
        "..bb..bb..",
        "..........",
        "..........",
        "...cccc...",
        "....cc....",
    ],
];

/// A waller: a moss-green beam between two pylons, four emitters under
/// it; a gold charge runs along the emitter tips.
#[rustfmt::skip]
pub const WALLER: [[&str; 16]; 4] = [
    [
        ".cccb......................cccb.",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbbacccccccccccccccccccccbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbaaaaaaaaaaaaaaaaaaaaaaacbbba",
        "cbbbaaa...aa...aa...aa...aacbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbaa......................cbbaa",
        "caaaa......................caaaa",
        ".aaa........................aaa.",
    ],
    [
        ".cccb......................cccb.",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbbacccccccccccccccccccccbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbaaaaaaaaaaaaaaaaaaaaaaacbbba",
        "cbbbaaa...aa...aa...aa...aacbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbaa......................cbbaa",
        "caaaa......................caaaa",
        ".aaa........................aaa.",
    ],
    [
        ".cccb......................cccb.",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbbacccccccccccccccccccccbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbaaaaaaaaaaaaaaaaaaaaaaacbbba",
        "cbbbaaa...aa...aa...aa...aacbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbaa......................cbbaa",
        "caaaa......................caaaa",
        ".aaa........................aaa.",
    ],
    [
        ".cccb......................cccb.",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbbacccccccccccccccccccccbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbabbbbabbbbabbbbabbbbabbcbbba",
        "cbbbaaaaaaaaaaaaaaaaaaaaaaacbbba",
        "cbbbaaa...aa...aa...aa...aacbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbba......................cbbba",
        "cbbaa......................cbbaa",
        "caaaa......................caaaa",
        ".aaa........................aaa.",
    ],
];

/// The waller's emitters ([`WALLER`]'s second layer).
#[rustfmt::skip]
pub const WALLER_GUNS: [[&str; 6]; 4] = [
    [
        "bbb..bbb..bbb..bbb",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "aba..aba..aba..aba",
        ".c....b....b....b.",
    ],
    [
        "bbb..bbb..bbb..bbb",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "aba..aba..aba..aba",
        ".b....c....b....b.",
    ],
    [
        "bbb..bbb..bbb..bbb",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "aba..aba..aba..aba",
        ".b....b....c....b.",
    ],
    [
        "bbb..bbb..bbb..bbb",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "bba..bba..bba..bba",
        "aba..aba..aba..aba",
        ".b....b....b....c.",
    ],
];

/// An escort drone: a silver orb in the ship's colours, blue fins either
/// side, its eye lit.
#[rustfmt::skip]
pub const DRONE: [&str; 8] = [
    "...cb...",
    "..cbbb..",
    "a.cccb.a",
    "acbccbba",
    "abbccbba",
    "a.bbba.a",
    "..abaa..",
    "...aa...",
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

/// A gun pod: a faceted diamond (the item pods are squared capsules) in
/// its family's colours, a glint running over its rim between the two
/// beats; its letter is drawn on top ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const GUN_POD: [[&str; 12]; 2] = [
    [
        ".....cb.....",
        "....ccbb....",
        "...cbbbbb...",
        "..cbbbbbba..",
        ".cbbbbbbbba.",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        ".bbbbbbbbba.",
        "..bbbbbbba..",
        "...abbbba...",
        "....abba....",
        ".....aa.....",
    ],
    [
        ".....cc.....",
        "....cccb....",
        "...ccbbbb...",
        "..cbbbbbba..",
        ".cbbbbbbbba.",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        ".bbbbbbbbba.",
        "..bbbbbbba..",
        "...abbbba...",
        "....abba....",
        ".....aa.....",
    ],
];

/// The S and B items' squared capsule (round and small is for bullets
/// only), its glint running between beats; its letter is drawn on top
/// ([`POD_LETTERS`]).
#[rustfmt::skip]
pub const ITEM_POD: [[&str; 12]; 2] = [
    [
        "..cccccbbb..",
        ".ccbbbbbbbb.",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "bbbbbbbbbbba",
        "bbbbbbbbbbaa",
        ".bbbbbbbbaa.",
        "..aaaaaaaa..",
    ],
    [
        "..cccccccb..",
        ".cccbbbbbbb.",
        "ccbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "cbbbbbbbbbba",
        "bbbbbbbbbbba",
        "bbbbbbbbbbaa",
        ".bbbbbbbbaa.",
        "..aaaaaaaa..",
    ],
];

/// A bit of scrap: a bent plate, its glint moving.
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

/// An item cradle: a grey dish on a foot, lights in its item's quality
/// colour; the item's icon bobs in it.
#[rustfmt::skip]
pub const CRADLE: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "cb............ba",
    "cbb..........bba",
    "ccbbbbbbbbbbbbba",
    ".cbcbbcbbcbbcba.",
    "..cbbbbbbbbbba..",
    "...aaaaaaaaaa...",
    ".....cbbbba.....",
    "....aaaaaaaa....",
];

/// An armoured elite's pip, at its top right: a riveted plate.
#[rustfmt::skip]
pub const PIP_ARMOURED: [&str; 5] = [
    "cccca",
    "cbbba",
    "cbcba",
    "cbbba",
    "aaaaa",
];

/// A warded elite's pip: a ring.
#[rustfmt::skip]
pub const PIP_SHIELDED: [&str; 5] = [
    ".ccb.",
    "c...a",
    "b...a",
    "b...a",
    ".aaa.",
];

/// A gunner elite's pip: a cross (the pips differ by shape as well as
/// by colour).
#[rustfmt::skip]
pub const PIP_GUNNER: [&str; 5] = [
    "..c..",
    "..b..",
    "cbcba",
    "..b..",
    "..a..",
];

/// A dock's exit beacon: a landing ring, its core blinking.
#[rustfmt::skip]
pub const EXIT_BEACON: [[&str; 16]; 2] = [
    [
        "................",
        ".....cccbbb.....",
        "...ccbbbbbbbb...",
        "..cbbb....bbba..",
        "..cbb......bba..",
        ".cbb..cccb..bba.",
        ".cb..cbbbbb..ba.",
        ".cb..cbbbbb..ba.",
        ".cb..cbbbba..ba.",
        ".bb..bbbbba..ba.",
        ".bbb..baaa..aba.",
        "..bba......aba..",
        "..abba....abaa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
        "................",
    ],
    [
        "................",
        ".....cccbbb.....",
        "...ccbbbbbbbb...",
        "..cbbb....bbba..",
        "..cbb......bba..",
        ".cbb..aaaa..bba.",
        ".cb..aaaaaa..ba.",
        ".cb..aaaaaa..ba.",
        ".cb..aaaaaa..ba.",
        ".bb..aaaaaa..ba.",
        ".bbb..aaaa..aba.",
        "..bba......aba..",
        "..abba....abaa..",
        "...aabbbbbbaa...",
        ".....aaaaaa.....",
        "................",
    ],
];

/// A turret's barrel in a 22 x 22 box about the turret's centre: five
/// headings from straight down to straight right, 22.5 degrees apart
/// (flips make the other eleven); dark root, lit middle, mid muzzle.
#[rustfmt::skip]
pub const TURRET_BARREL: [[&str; 22]; 5] = [
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "..........aa..........",
        "..........aa..........",
        "..........cc..........",
        "..........cc..........",
        "..........cc..........",
        "..........cc..........",
        "..........bb..........",
        "..........bb..........",
    ],
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "...........aa.........",
        "...........aa.........",
        "............cc........",
        "............cc........",
        ".............cc.......",
        ".............cc.......",
        "..............bb......",
        "......................",
    ],
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        ".............aa.......",
        "..............ac......",
        "...............cc.....",
        "................cc....",
        ".................cb...",
        "..................bb..",
        "......................",
        "......................",
        "......................",
    ],
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "..............aa......",
        "..............aacc....",
        "................cccc..",
        "..................ccb.",
        "....................b.",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
    ],
    [
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "..............aaccccbb",
        "..............aaccccbb",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
        "......................",
    ],
];

/// The pods' letters, the font's 5 x 7 capitals: F, R and H (in
/// `Family::ALL` order), then S and B. Drawn dark at `LETTER_AT` on the
/// pod's face, they are the pod's main shape.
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
/// 12 x 12 pod, on its flat face.
pub const LETTER_AT: (i32, i32) = (3, 3);

/// Where each second layer sits in its actor (art px from the top left).
pub const DART_LIT_AT: (i32, i32) = (0, 0);
pub const SWEEPER_DOME_AT: (i32, i32) = (4, 1);
pub const HUNTER_EYE_AT: (i32, i32) = (3, 3);
pub const GUNSHIP_GUNS_AT: (i32, i32) = (3, 0);
pub const TURRET_RING_AT: (i32, i32) = (0, 0);
pub const FREIGHTER_HULL_AT: (i32, i32) = (0, 0);
pub const LAYER_BAY_AT: (i32, i32) = (6, 7);
pub const STACKER_LIGHTS_AT: (i32, i32) = (3, 2);
pub const WALLER_GUNS_AT: (i32, i32) = (7, 7);

/// Beats of an enemy's idle (`frame(steps, IDLE_HOLD, IDLE_BEATS)`).
pub const IDLE_BEATS: usize = 4;
/// Steps each idle beat is held: a four-beat loop a little over half a
/// second long.
pub const IDLE_HOLD: u64 = 8;

/// The barrel's box: 22 x 22 art px about the turret's centre.
pub const BARREL_BOX: i32 = 22;

/// Which `TURRET_BARREL` heading points along `(dx, dy)` (field px from
/// the turret to its aim, +y down), and the flips that turn it there:
/// `(frame, flip_x, flip_y)`. Sixteen headings, 22.5 degrees apart.
pub fn barrel(dx: f32, dy: f32) -> (usize, bool, bool) {
    let angle = dx.abs().atan2(dy.abs()).to_degrees();
    let frame = ((angle / 22.5).round() as usize).min(TURRET_BARREL.len() - 1);
    (frame, dx < 0.0, dy < 0.0)
}

/// Frames of two layers: a body `rows[i]` in `palette` under its part
/// `part[i]` in `part_palette` at `at`, for each listed frame `i`.
macro_rules! two {
    ($palette:expr, $rows:ident; $part_palette:expr, $part:ident, $at:expr; $($i:literal),+ $(,)?) => {
        &[$(&[
            SpriteLayer::new(&$rows[$i], $palette, (0, 0)),
            SpriteLayer::new(&$part[$i], $part_palette, $at),
        ]),+]
    };
}

/// A kind's entry: four idle beats of two layers, standing for its
/// two hi-bit beats.
macro_rules! kind {
    ($name:expr, $class:expr, ($p0:expr, $rows:ident), ($p1:expr, $part:ident, $at:expr), $twin:expr) => {
        Entry {
            name: $name,
            class: $class,
            frames: two!($p0, $rows; $p1, $part, $at; 0, 1, 2, 3),
            twin: &[&$twin[0], &$twin[1]],
        }
    };
}

/// One-layer frames standing for hi-bit art frame for frame.
macro_rules! one {
    ($name:expr, $class:expr, $palette:expr, $rows:ident, $twin:expr) => {
        Entry {
            name: $name,
            class: $class,
            frames: sandbox_ui::layers!($palette; $rows[0], $rows[1]),
            twin: &[&$twin[0], &$twin[1]],
        }
    };
}

/// The cast family's registry.
pub const ALL: &[Entry] = &[
    kind!(
        "DART",
        Class::Small,
        (pal::DART, DART),
        (pal::DART_LIT, DART_LIT, DART_LIT_AT),
        hibit_cast::DART
    ),
    kind!(
        "SWEEPER",
        Class::Small,
        (pal::SWEEPER, SWEEPER),
        (pal::SWEEPER_DOME, SWEEPER_DOME, SWEEPER_DOME_AT),
        hibit_cast::SWEEPER
    ),
    kind!(
        "HUNTER",
        Class::Small,
        (pal::HUNTER, HUNTER),
        (pal::HUNTER_EYE, HUNTER_EYE, HUNTER_EYE_AT),
        hibit_cast::HUNTER
    ),
    kind!(
        "GUNSHIP",
        Class::Big,
        (pal::GUNSHIP, GUNSHIP),
        (pal::GUNSHIP_GUNS, GUNSHIP_GUNS, GUNSHIP_GUNS_AT),
        hibit_cast::GUNSHIP
    ),
    kind!(
        "TURRET",
        Class::Small,
        (pal::TURRET, TURRET),
        (pal::TURRET_RING, TURRET_RING, TURRET_RING_AT),
        hibit_cast::TURRET
    ),
    kind!(
        "FREIGHTER",
        Class::Big,
        (pal::FREIGHTER, FREIGHTER),
        (pal::FREIGHTER_HULL, FREIGHTER_HULL, FREIGHTER_HULL_AT),
        hibit_cast::FREIGHTER
    ),
    kind!(
        "LAYER",
        Class::Small,
        (pal::LAYER, LAYER),
        (pal::LAYER_BAY, LAYER_BAY, LAYER_BAY_AT),
        hibit_cast::LAYER
    ),
    kind!(
        "STACKER",
        Class::Small,
        (pal::STACKER, STACKER),
        (pal::STACKER_LIGHTS, STACKER_LIGHTS, STACKER_LIGHTS_AT),
        hibit_late::STACKER
    ),
    Entry {
        name: "STACKER_LEAD",
        class: Class::Small,
        frames: two!(
            pal::STACKER, STACKER_LEAD;
            pal::STACKER_LEAD, STACKER_LEAD_LIGHTS, STACKER_LIGHTS_AT;
            0, 1, 2
        ),
        twin: &[&hibit_late::STACKER_LEAD[0], &hibit_late::STACKER_LEAD[1]],
    },
    kind!(
        "WALLER",
        Class::Big,
        (pal::WALLER, WALLER),
        (pal::WALLER_GUNS, WALLER_GUNS, WALLER_GUNS_AT),
        hibit_late::WALLER
    ),
    Entry {
        name: "TURRET_BARREL",
        class: Class::Small,
        frames: sandbox_ui::layers!(pal::TURRET_RING; TURRET_BARREL[0], TURRET_BARREL[1], TURRET_BARREL[2], TURRET_BARREL[3], TURRET_BARREL[4]),
        twin: &[],
    },
    Entry {
        name: "DRONE",
        class: Class::Small,
        frames: sandbox_ui::layers!(pal::DRONE; DRONE),
        twin: &[&hibit_cast::DRONE],
    },
    Entry {
        name: "DECOY",
        class: Class::Small,
        frames: sandbox_ui::layers!(pal::DECOY; DECOY),
        twin: &[&hibit_cast::DECOY],
    },
    one!(
        "GUN_POD",
        Class::Pickup,
        pal::POD_FAN,
        GUN_POD,
        hibit_cast::GUN_POD
    ),
    one!(
        "ITEM_POD",
        Class::Pickup,
        pal::POD_SHIELD,
        ITEM_POD,
        hibit_cast::ITEM_POD
    ),
    one!("SCRAP", Class::Pickup, pal::SCRAP, SCRAP, hibit_cast::SCRAP),
    Entry {
        name: "POD_LETTERS",
        class: Class::Icon,
        frames: sandbox_ui::layers!(pal::POD_FAN; POD_LETTERS[0], POD_LETTERS[1], POD_LETTERS[2], POD_LETTERS[3], POD_LETTERS[4]),
        twin: &[
            &hibit_cast::POD_LETTERS[0],
            &hibit_cast::POD_LETTERS[1],
            &hibit_cast::POD_LETTERS[2],
            &hibit_cast::POD_LETTERS[3],
            &hibit_cast::POD_LETTERS[4],
        ],
    },
    Entry {
        name: "CRADLE",
        class: Class::Pickup,
        frames: sandbox_ui::layers!(pal::cradle(1); CRADLE),
        twin: &[],
    },
    Entry {
        name: "PIP_ARMOURED",
        class: Class::Icon,
        frames: sandbox_ui::layers!(pal::elite(Elite::Armoured); PIP_ARMOURED),
        twin: &[&hibit_scene::PIP_ARMOURED],
    },
    Entry {
        name: "PIP_SHIELDED",
        class: Class::Icon,
        frames: sandbox_ui::layers!(pal::elite(Elite::Shielded); PIP_SHIELDED),
        twin: &[&hibit_scene::PIP_SHIELDED],
    },
    Entry {
        name: "PIP_GUNNER",
        class: Class::Icon,
        frames: sandbox_ui::layers!(pal::elite(Elite::Gunner); PIP_GUNNER),
        twin: &[&hibit_scene::PIP_GUNNER],
    },
    one!(
        "EXIT_BEACON",
        Class::Pickup,
        pal::BEACON,
        EXIT_BEACON,
        hibit_scene::EXIT_BEACON
    ),
];

/// An enemy kind's entry: its idle beats.
pub fn enemy(kind: Kind) -> &'static Entry {
    let name = match kind {
        Kind::Dart => "DART",
        Kind::Sweeper => "SWEEPER",
        Kind::Hunter => "HUNTER",
        Kind::Gunship => "GUNSHIP",
        Kind::Turret => "TURRET",
        Kind::Freighter => "FREIGHTER",
        Kind::Layer => "LAYER",
        Kind::Stacker => "STACKER",
        Kind::Waller => "WALLER",
    };
    entry(name)
}

/// An elite's pip entry.
pub fn pip(elite: Elite) -> &'static Entry {
    entry(match elite {
        Elite::Armoured => "PIP_ARMOURED",
        Elite::Shielded => "PIP_SHIELDED",
        Elite::Gunner => "PIP_GUNNER",
    })
}

/// The entry called `name` in this family (a name the code knows; the
/// registry test walks them all).
pub fn entry(name: &str) -> &'static Entry {
    ALL.iter().find(|e| e.name == name).unwrap_or(&ALL[0])
}

/// Entries still holding a phase 0 script draft: none, every one is
/// drawn by hand.
pub const DRAFTS: &[&str] = &[];
