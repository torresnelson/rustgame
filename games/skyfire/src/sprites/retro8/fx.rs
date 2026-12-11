//! Retro8 effect art: explosions in three sizes, debris, sparks, smoke
//! puffs and a wreck's burning tongues. No blends (decision 3): every
//! effect is a hand-drawn frame, an ordered dither or a palette cycle.
//!
//! The blasts share one story, frame for frame, so a small one and a
//! large one read as the same fire: a white star (one frame), a
//! fireball swelling with its white heart high on the left (light from
//! the top left), the widest billows cooling to gold, a ring of fire
//! round the first smoke, the ring thinning and darkening, the smoke
//! with its last embers, and the smoke dithered away. Large (32 x 32)
//! has all eight; medium (24 x 24) skips the thinning ring, small
//! (16 x 16) the first swell too.
//!
//! Each frame is one or two `.abc` layers ([`SpriteLayer`]): the body,
//! and a heart, a ring or embers on top, at most five colours (the
//! `Effect` budget). Reserved bullet hues never appear.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1.
//! Palettes in `palette::retro8::fx`; drawn by `game::draw::retro8::fx`.

use super::{Class, Entry};
use crate::palette::retro8::fx as pal;
use sandbox_ui::pixel::SpriteLayer;

/// A blast's sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// 16 x 16, six frames: a dart, a sweeper, a drone.
    Small,
    /// 24 x 24, seven frames: a boss's wreck going up (drawn by the
    /// boss family through `burst`).
    Medium,
    /// 32 x 32, eight frames: a gunship, a freighter, the ship, a boss.
    Large,
}

impl Size {
    /// Every size, small first.
    pub const ALL: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

    /// Its art.
    pub const fn entry(self) -> &'static Entry {
        match self {
            Size::Small => &ALL[0],
            Size::Medium => &ALL[1],
            Size::Large => &ALL[2],
        }
    }

    /// How long each frame holds, in shares of the blast's life: the
    /// star is quick, the smoke lingers.
    pub const fn holds(self) -> &'static [u32] {
        match self {
            Size::Small => &[2, 3, 3, 3, 3, 4],
            Size::Medium => &[2, 3, 3, 4, 5, 5, 6],
            Size::Large => &[2, 3, 4, 5, 5, 5, 6, 6],
        }
    }

    /// Its frame `age` steps into a life of `steps` (`None` once gone).
    pub fn frame(self, age: u32, steps: u32) -> Option<usize> {
        if age >= steps {
            return None;
        }
        let holds = self.holds();
        let total: u32 = holds.iter().sum();
        // The share of its life gone, in hold units.
        let at = age * total / steps.max(1);
        let mut end = 0;
        holds.iter().position(|&h| {
            end += h;
            at < end
        })
    }
}

// The blasts. `BLAST_<size><frame>` is a frame's body, `_TOP` the
// layer over it (a heart, a ring of fire, embers).
#[rustfmt::skip]
const BLAST_S0: [&str; 16] = [
    "................",
    "................",
    ".......aa.......",
    ".......aa.......",
    ".......aa.......",
    ".......bb.......",
    "......bbbb......",
    "..aaabbccbbaaa..",
    "..aaabbccbbaaa..",
    "......bbbb......",
    ".......bb.......",
    ".......aa.......",
    ".......aa.......",
    ".......aa.......",
    "................",
    "................",
];

#[rustfmt::skip]
const BLAST_S1: [&str; 16] = [
    "................",
    "................",
    ".....bbb.bbb....",
    "...bbcccbbbbbb..",
    "...bcccccbbbbba.",
    "..bcccccccbbbba.",
    "..cccccccbbbbaa.",
    ".bcccccccbbbbba.",
    ".bbcccccbbbbbaa.",
    ".bbbcccbbbbbaaa.",
    "..bbbbbbbbbbaa..",
    "..bbbbbbbbbaaa..",
    "...abbbbbaaaa...",
    "....aaaaaaaa....",
    "......aa.aa.....",
    "................",
];

#[rustfmt::skip]
const BLAST_S1_TOP: [&str; 4] = [
    ".bbb.",
    "bccbb",
    "bccb.",
    ".bb..",
];

#[rustfmt::skip]
const BLAST_S2: [&str; 16] = [
    "....bbb..bbbb...",
    "..bbcccbbccccb..",
    ".bccccccccccbbb.",
    ".ccccccccccbbbb.",
    "..cccccccccbbba.",
    "..ccccccccbbbba.",
    ".bccccccccbbbba.",
    ".bccccccbbbbbba.",
    ".bbccccbbbbbbaa.",
    ".bbbbbbbbbbbba..",
    "..bbbbbbbbbbbaa.",
    ".abbbbbbbbbbaaa.",
    "..aabbbbbbbaaa..",
    "...aaabbbaaaa...",
    ".....aaa.aaa....",
    "................",
];

#[rustfmt::skip]
const BLAST_S2_TOP: [&str; 3] = [
    ".bb.",
    "bbbb",
    ".bb.",
];

#[rustfmt::skip]
const BLAST_S3: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "......cccb......",
    ".....ccccbb.....",
    "....cccccbbb....",
    "....ccccbbbb....",
    "....cccbbbbb....",
    ".....cbbbbbb....",
    ".....bbbbbb.....",
    "......bbbb......",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const BLAST_S3_TOP: [&str; 15] = [
    "....bbb..bbbb...",
    "..bbcccbbccccb..",
    ".bccccccccccbbb.",
    ".ccccccccccbbbb.",
    "..cccc....bbbba.",
    "..ccc......bbba.",
    ".bcc........bba.",
    ".bcc........bba.",
    ".bbc........baa.",
    ".bbbb.......ba..",
    "..bbb......bbaa.",
    ".abbbb....bbaaa.",
    "..aabbbbbbbaaa..",
    "...aaabbbaaaa...",
    ".....aaa.aaa....",
];

#[rustfmt::skip]
const BLAST_S4: [&str; 16] = [
    "................",
    "................",
    "......cccb......",
    ".....ccccbb.....",
    ".....ccccba.....",
    "...cccccbba.....",
    "..ccccbbbbccb...",
    "..ccccbaacccba..",
    "..cccbbacccbba..",
    "..bbbbaacbbbaa..",
    "...aaaaccbbaa...",
    "......cccba.....",
    "......bbbaa.....",
    ".......aaa......",
    "................",
    "................",
];

#[rustfmt::skip]
const BLAST_S4_TOP: [&str; 5] = [
    "......c",
    "bb....b",
    ".......",
    ".......",
    ".....b.",
];

#[rustfmt::skip]
const BLAST_S5: [&str; 16] = [
    "................",
    ".......c.b......",
    "......c.c.b.....",
    ".....c.c.b......",
    "..c.c.c.b.c.b...",
    "...c.c.b.c.c.b..",
    "..c.c.b.a.c.b...",
    "...b.b.a.c.b.a..",
    "..b.b.a...b.a...",
    ".....a.....a....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

#[rustfmt::skip]
const BLAST_M0: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "...........aa...........",
    "...........aa...........",
    "...........aa...........",
    "...........bb...........",
    "...........bb...........",
    ".........abbbba.........",
    ".........bccccb.........",
    "....aaabbbccccbbbaaa....",
    "....aaabbbccccbbbaaa....",
    ".........bccccb.........",
    ".........abbbba.........",
    "...........bb...........",
    "...........bb...........",
    "...........aa...........",
    "...........aa...........",
    "...........aa...........",
    "........................",
    "........................",
    "........................",
    "........................",
];

#[rustfmt::skip]
const BLAST_M1: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........bbbb...........",
    ".......bbccccbb.........",
    "......bccccccbbb........",
    "......cccccccbbba.......",
    ".....bcccccccbbbba......",
    ".....bccccccbbbbba......",
    ".....bbccccbbbbbaa......",
    "......bbbbbbbbbaaa......",
    "......abbbbbbbbaa.......",
    ".......aabbbbaaa........",
    ".........aaaaa..........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

#[rustfmt::skip]
const BLAST_M1_TOP: [&str; 3] = [
    ".cc",
    "ccc",
    "cc.",
];

#[rustfmt::skip]
const BLAST_M2: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "...........bbbb.........",
    "......bbbbbbbbbb........",
    ".....bbbccccbbbbbbb.....",
    ".....bcccccccbbbbbba....",
    "....bbccccccccbbbbba....",
    "....bcccccccccbbbbbaa...",
    "...bbccccccccccbbbba....",
    "..bbbccccccccccbbbbaa...",
    "..bbbcccccccccbbbbbaa...",
    "..bbbbccccccccbbbbbaaa..",
    "...bbbbbcccccbbbbbaaaa..",
    "....bbbbbccbbbbbbbaaa...",
    "....bbbbbbbbbbbbbaaa....",
    "...bbbbbbbbbbbbbaaaa....",
    "....bbbbbbbbbbbaaaaa....",
    "....aabbbbbbbaaaaaaa....",
    ".....aaaaaaaaaaaaaa.....",
    ".........aaaaa.aaa......",
    "..........aaa...........",
    "........................",
    "........................",
];

#[rustfmt::skip]
const BLAST_M2_TOP: [&str; 5] = [
    "..bbb",
    ".bccb",
    "bcccb",
    "bccb.",
    ".bb..",
];

#[rustfmt::skip]
const BLAST_M3: [&str; 24] = [
    "........................",
    "..........bbbbb.........",
    "......bbbbcbbbbbb.......",
    "....cccccccccbbbbbbb....",
    "....ccccccccccbbbbbba...",
    "...ccccccccccccbbbbbaa..",
    "...ccccccccccbbbbbbbba..",
    "..cccccccccccccbbbbbaa..",
    "..ccccccccccccccbbbbaa..",
    ".bccccccccccccccbbbaaa..",
    ".bbcccccccccccccbabbbaa.",
    "bbbccccccccccccbbabbbaa.",
    "bbbcccbccccccccbabbbaaaa",
    ".bbbccbcccccccbbabbbaaa.",
    ".bbbbbcccccccbbbabbbaaa.",
    "..bbbbbbcccbbbbbbbbaaaa.",
    "..bbbbbbbbbbaaabbbaaaa..",
    "..bbbbbbbbbbbbbbbaaaaa..",
    "..bbbbbbabbbbbbbaaaaaa..",
    "..bbbbbbabbbbbbaaaaaaa..",
    "...aaaaabbbbaaaaaaaaa...",
    "....aaaaaaaaaaaaaaaaa...",
    ".........aaaaaa.........",
    "..........aaaa..........",
];

#[rustfmt::skip]
const BLAST_M3_TOP: [&str; 5] = [
    "..bb.",
    ".bbbb",
    "bbbbb",
    "bbbb.",
    ".bb..",
];

#[rustfmt::skip]
const BLAST_M4: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........cccccb.........",
    ".......ccccccccbb.......",
    "......ccccccccbbbb......",
    "......cccccccbbbbbb.....",
    ".....ccccccccbbbbbb.....",
    ".....cccccccbbbbbbb.....",
    ".....ccccccbbbbbbbb.....",
    ".....cccccbbbbbbbbb.....",
    "......cccbbbbbbbbbb.....",
    "......bbbbbbbbbbbb......",
    ".......bbbbbbbbbb.......",
    ".........bbbbbb.........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

#[rustfmt::skip]
const BLAST_M4_TOP: [&str; 23] = [
    "........................",
    ".......bbbb...bbbbb.....",
    ".....bbccccbbbccccbbb...",
    "....bccccccccccccbbbbb..",
    "...bcccccccccccbbbbbbbb.",
    "...ccccccccccbbbbbbbbbb.",
    "..bccccccc....bbbbbbbba.",
    "...ccccc........bbbbbba.",
    "...cccc..........bbbbba.",
    "..bcccc...........bbbba.",
    ".bbccc............bbbaa.",
    ".bbccc............bbbaa.",
    ".bbbcc............bbaa..",
    ".bbbbc............bbaa..",
    "..bbbbb...........bbaa..",
    "..bbbbb..........bbbaa..",
    "..bbbbbb........bbbaa...",
    ".abbbbbbbb....bbbbbaaa..",
    "..abbbbbbbbbbbbbbbbaaa..",
    "...aabbbbbbbbbbbbaaaa...",
    "....aaabbbbbbbbaaaaa....",
    "......aaaaaaaaaaaaa.....",
    "........aaaa..aaaa......",
];

#[rustfmt::skip]
const BLAST_M5: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    ".........cccccb.........",
    "........ccccccbb........",
    "........ccccccbb........",
    ".......ccccccbbba.......",
    ".......cccccbbbaa.......",
    ".....ccccccbbbbaa.......",
    "....cccccbbbbbbcccb.....",
    "...ccccccbbbaaccccbb....",
    "...cccccbbbaacccccbba...",
    "...ccccbbbaacccccbbaa...",
    "...bbbbbbaaaccccbbbaa...",
    "....bbbbaaaccbbbbbaa....",
    ".....aaaaaccccbbbaaa....",
    ".........cccccbaaaa.....",
    ".........ccccbba........",
    "..........bbbbaa........",
    "...........aaaa.........",
    "........................",
    "........................",
    "........................",
    "........................",
];

#[rustfmt::skip]
const BLAST_M5_TOP: [&str; 6] = [
    "..........c",
    "bc........b",
    "...........",
    "...........",
    "...........",
    "......b....",
];

#[rustfmt::skip]
const BLAST_M6: [&str; 24] = [
    "........................",
    "...........c.c..........",
    "..........c.c.b.........",
    ".........c.c.c.b........",
    "........c.c.c.b.a.......",
    ".....c.c.c.c.b.a........",
    "....c.c.c.c.b.b.c.c.....",
    "...c.c.c.b.b.b.c.c.b....",
    "....c.c.b.b.b.c.c.b.a...",
    "...c.c.c.b.a.c.c.c.b....",
    "....c.c.b.a.c.c.c.b.a...",
    "...b.b.b.a.a.c.b.b.a....",
    "....b.b.a.a...b.b.a.a...",
    ".....a.a.a.....b.a.a....",
    "................a.......",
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

#[rustfmt::skip]
const BLAST_L0: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............bb...............",
    "...............bb...............",
    "...............bb...............",
    "............a.bbbb.a............",
    ".............bccccb.............",
    "............bccccccb............",
    ".....aaaabbbbccccccbbbbaaaa.....",
    ".....aaaabbbbccccccbbbbaaaa.....",
    "............bccccccb............",
    ".............bccccb.............",
    "............a.bbbb.a............",
    "...............bb...............",
    "...............bb...............",
    "...............bb...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L1: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...........bbbb.................",
    "..........bbccccbb..............",
    ".........bccccccccbbbb..........",
    ".........bccccccccbbbbb.........",
    ".........ccccccccccbbbb.........",
    ".........ccccccccccbbbba........",
    ".........ccccccccccbbbaa........",
    ".........ccccccccccbbbba........",
    ".........bccccccccbbbbba........",
    ".........bccccccccbbbbba........",
    "........bbbbccccbbbbbbaa........",
    ".........bbbbbbbbbbbbaa.........",
    ".........bbbbbbbbbbbbaa.........",
    "..........abbbbbbbbaaa..........",
    "...........aaabbbaaaa...........",
    ".............aaaaaa.............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L1_TOP: [&str; 5] = [
    "..bb..",
    ".cccb.",
    "bcccbb",
    "bcccb.",
    ".bbb..",
];

#[rustfmt::skip]
const BLAST_L2: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................bb..............",
    "..............bbbbbb............",
    "........bbbbbbbbbbbbb...........",
    ".......bbbbbbbbbbbbbbbbba.......",
    "......bbbbccccccbbbbbbbbaa......",
    "......bbccccccccccbbbbbbbaa.....",
    "......bbccccccccccbbbbbbbaa.....",
    "......bcccccccccccbbbbbbbaa.....",
    ".....bbccccccccccccbbbbbbba.....",
    "....bbbccccccccccccbbbbbbaa.....",
    "...bbbbccccccccccccbbbbbaaa.....",
    "...bbbbccccccccccccbbbbbbbaa....",
    "...bbbbccccccccccccbbbbbbaaaa...",
    "...bbbbbccccccccccbbbbbbbaaaa...",
    "...bbbbbccccccccccbbbbbbbaaaa...",
    "....bbbbbbccccccbbbbbbbbaaaaa...",
    ".....bbbbbbbbbbbbbbbbbbbaaaa....",
    ".....bbbbbbbbbbbbbbbbbbaaaa.....",
    ".....bbbbbbbbbbbbbbbbbaaaaa.....",
    ".....bbbbbbbbbbbbbbbbaaaaaa.....",
    ".....abbbbbbbbbbbbbbaaaaaaa.....",
    ".....aaabbbabbbbbbaaaaaaaaa.....",
    "......aaaaaabbbaaaaaaaaaaa......",
    ".......aaaaaaaaaaaaaaaaaa.......",
    "............aaaaaaa..aa.........",
    ".............aaaaa..............",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L2_TOP: [&str; 10] = [
    "....b.bbb.",
    "..bbbbbbbb",
    ".bccccbbbb",
    ".bccccbbba",
    "bbccccbbaa",
    ".bccccbaa.",
    "bbbbbbaa..",
    "bbbbaaa...",
    "bbbba.....",
    ".baa......",
];

#[rustfmt::skip]
const BLAST_L3: [&str; 32] = [
    "................................",
    "..............bbbbbb............",
    ".............bbbbbbbb...........",
    ".......bbccccccbbbbbbb..........",
    "......cccccccccccbbbbbbbbbb.....",
    ".....cccccccccccccbbabbbbbba....",
    "....cccccccccccccccbabbbbbbaa...",
    "....cccccccccccccccbbbbbbbbaa...",
    "...cccccccccccccccbbbbbbbbbbaa..",
    "...ccccccccccccccccccbbbbbbbaa..",
    "..bccccccccccccccccccbbbbbbaaa..",
    "..bccccccccccccccccccbbbbbbaa...",
    ".bbccccccccccccccccccbbbbbaaa...",
    ".bbccccccccccccccccccbbbbbbbaaa.",
    ".bbccccccccccccccccccbbbbbbbaaa.",
    "..bbccccccccccccccccbbbbbbbbaaa.",
    "..bbccccbcccccccccccbbabbbbaaa..",
    ".bbbbcccbccccccccccbbbabbbbaaaa.",
    ".bbbbbcbbcccccccccbbbaabbbbaaaa.",
    ".bbbbaabcccccccccbbbbaabbbaaaaa.",
    "..bbbbbbbccccccbbbbbaabbbbaaaaa.",
    "...bbbbbbbbbbbbbbbaaabbbbaaaa...",
    "...bbbbbbbbbbbbbaaaabbbbaaaaa...",
    "...bbbbbbbbbbbbbbbabbbbaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbbaaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbaaaaaaaaa..",
    "...aabbbbbabbbbbbbbaaaaaaaaaa...",
    "....aaaaaaabbbbbaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

#[rustfmt::skip]
const BLAST_L3_TOP: [&str; 7] = [
    "....bbbb",
    ".bbbbbbb",
    "bbccbbba",
    "bccccbaa",
    "bcccca..",
    "bbccaa..",
    ".bbaa...",
];

#[rustfmt::skip]
const BLAST_L4: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    ".............cccbbb.............",
    "...........ccccbbbccc...........",
    "..........ccccccbbcccb..........",
    ".........ccccccccbcccbb.........",
    "........ccccccccbccccbbb........",
    ".......cccccccccbcccccbbb.......",
    ".......ccccccccbcccccbbbb.......",
    ".......ccccccccccccccbbbb.......",
    ".......bcccccbccccccbbbbb.......",
    ".......bbcccbccccccbbbbbb.......",
    ".......bbbbbcccccbbbbbbbb.......",
    ".......bbccccccccbbbbbbbb.......",
    ".......ccccccccccbbbbbbbb.......",
    ".......cccccccccbbbbbbbbb.......",
    "........bbccccbbbbbbbbbb........",
    ".........bbbbbbbbbbbbbb.........",
    "..........bbbbbbbbbbbb..........",
    "...........bbbbbbbbbb...........",
    ".............bbbbbb.............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L4_TOP: [&str; 32] = [
    "................................",
    "..............bbbbbb............",
    ".............bbbbbbbb...........",
    ".......bbccccccbbbbbbb..........",
    "......cccccccccccbbbbbbbbbb.....",
    ".....cccccccccccccbbabbbbbba....",
    "....cccccccccccccccbabbbbbbaa...",
    "....cccccccccccccccbbbbbbbbaa...",
    "...ccccccccccc....bbbbbbbbbbaa..",
    "...ccccccccc........cbbbbbbbaa..",
    "..bccccccc............bbbbbaaa..",
    "..bccccccc............bbbbbaa...",
    ".bbcccccc..............bbbaaa...",
    ".bbccccc................bbbbaaa.",
    ".bbccccc................bbbbaaa.",
    "..bbcccc................bbbbaaa.",
    "..bbcccc................bbbaaa..",
    ".bbbbccc................bbbaaaa.",
    ".bbbbbcb................bbbaaaa.",
    ".bbbbaab................bbaaaaa.",
    "..bbbbbbb..............bbbaaaaa.",
    "...bbbbbbb............bbbaaaa...",
    "...bbbbbbb............bbaaaaa...",
    "...bbbbbbbbb........bbbaaaaaaa..",
    "...bbbbbbbbabb....bbbbaaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbaaaaaaaaa..",
    "...aabbbbbabbbbbbbbaaaaaaaaaa...",
    "....aaaaaaabbbbbaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

#[rustfmt::skip]
const BLAST_L5: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...........cccccbbbcc...........",
    "..........ccccccbbbccc..........",
    "........cccccccccbccccbb........",
    "........cccccccccbccccbb........",
    ".......cccccccccbbccccbbb.......",
    "......ccccccccccbccccccbbb......",
    "......ccccccccccbcccccbbbb......",
    ".....ccccccccccbccccccbbbbb.....",
    ".....cccccccccbcccccccbbbbb.....",
    ".....cbccccccbcccccccbbbbbb.....",
    ".....bbbcccbbcccccccbbbbbbb.....",
    ".....bbbbbbbcccccbcbbbbbbbb.....",
    ".....bbbccccccccbbbbbbbbbbb.....",
    ".....ccccccccccccbbbbbbbbbb.....",
    "......ccccccccccbbbbbbbbbb......",
    "......cccccccccbbbbbbbbbbb......",
    ".......bbccccbbbbbbbbbbbb.......",
    "........bbbbbbbbbbbbbbbb........",
    "........bbbbbbbbbbbbbbbb........",
    "..........bbbbbbbbbbbb..........",
    "...........bbbbbbbbbb...........",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L5_TOP: [&str; 32] = [
    "................................",
    "..............aaaaaa............",
    ".............aaaaaaaa...........",
    ".......aabbbbbbaaaaaaa..........",
    "......bbbbbbbbbbbaaaaaaaaaa.....",
    ".....bbbbbbbbbbbbbaaaaaaaaaa....",
    "....bbbbbbbbbbbbbbbaaaaaaaaaa...",
    "....bbbbbbbb........aaaaaaaaa...",
    "...bbbbbbb............aaaaaaaa..",
    "...bbbbbb..............aaaaaaa..",
    "..abbbbb................aaaaaa..",
    "..abbbbb................aaaaa...",
    ".aabbbb..................aaaa...",
    ".aabbbb..................aaaaaa.",
    ".aabbb....................aaaaa.",
    "..aabb....................aaaaa.",
    "..aabb....................aaaa..",
    ".aaaab....................aaaaa.",
    ".aaaaa....................aaaaa.",
    ".aaaaaa..................aaaaaa.",
    "..aaaaa..................aaaaaa.",
    "...aaaaa................aaaaa...",
    "...aaaaa................aaaaa...",
    "...aaaaaa..............aaaaaaa..",
    "...aaaaaaa............aaaaaaaa..",
    "...aaaaaaaaa........aaaaaaaaaa..",
    "...aaaaaaaaaaaaaaaaaaaaaaaaaa...",
    "....aaaaaaaaaaaaaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

#[rustfmt::skip]
const BLAST_L6: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "...............cc...............",
    "............ccccccbb............",
    "...........ccccccccbb...........",
    "..........ccccccccbbba..........",
    "..........ccccccccbbba..........",
    "..........ccccccccbbba..........",
    ".........ccccccccbbbbaa.........",
    "........ccccccccbbbbaaa.........",
    "......ccccccccbbbbbaaacc........",
    ".....cccccccbbbbbbbaacccbb......",
    ".....cccccccbbbbbaacccccbbb.....",
    "....ccccccccbbbbaaccccccbbb.....",
    "....cccccccbbbaaacccccccbbba....",
    "....ccccccbbbbaacccccccbbbaa....",
    "....ccccbbbbbaaaccccccbbbbaa....",
    ".....bbbbbbbaaaaccccbbbbbaaa....",
    ".....bbbbbbaaaccccbbbbbbaaa.....",
    "......bbaaaaaccccccbbbbaaaa.....",
    "........aaaaacccccbbaaaaaa......",
    "............ccccccbbaaaa........",
    "............cccccbbbaa..........",
    ".............bcbbbbaa...........",
    ".............bbbbbaaa...........",
    "..............aaaaaa............",
    "................aa..............",
    "................................",
    "................................",
    "................................",
    "................................",
];

#[rustfmt::skip]
const BLAST_L6_TOP: [&str; 15] = [
    "......b............",
    "...................",
    "..................b",
    "..................c",
    "b..................",
    "b..................",
    "............c......",
    "............b......",
    "...................",
    "...................",
    "...................",
    "...................",
    "..bc...............",
    "...................",
    "................bb.",
];

#[rustfmt::skip]
const BLAST_L7: [&str; 32] = [
    "................................",
    "...............c.c..............",
    "............c.c.c.b.............",
    "...........c.c.c.c.b............",
    "..........c.c.c.c.b.b...........",
    "...........c.c.c.c.b.a..........",
    "..........c.c.c.c.b.b...........",
    ".......c.c.c.c.c.b.b.a.c........",
    "......c.c.c.c.c.b.b.a.c.c.......",
    ".....c.c.c.c.b.b.b.a.c.c.b......",
    "....c.c.c.c.b.b.b.a.c.c.c.b.....",
    "...c.c.c.c.b.b.b.a.c.c.c.b.a....",
    "....c.c.c.b.b.a.a.c.c.c.b.b.a...",
    "...c.c.c.b.b.b.a.c.c.c.b.b.a....",
    "....c.c.b.b.b.a.b.c.c.b.b.a.a...",
    ".....b.b.b.b.a...b.b.b.b.a.a....",
    "....b.b.b.b.a.a...b.b.b.a.a.....",
    ".....b.b.a.a.a.....b.b.a.a......",
    "......a.a.a.a.......a.a.a.......",
    ".....................a.a........",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// A chunk of hull thrown by a blast, tumbling in four frames: flat,
/// tipped, on end, tipped back. Lit from the top left in every pose.
#[rustfmt::skip]
pub const DEBRIS: [[&str; 4]; 4] = [
    [
        "....",
        "cbbb",
        "bbaa",
        "....",
    ],
    [
        "..cb",
        ".cba",
        "cba.",
        "ba..",
    ],
    [
        ".cb.",
        ".bb.",
        ".ba.",
        ".aa.",
    ],
    [
        "cb..",
        "bbb.",
        ".bba",
        "..aa",
    ],
];

/// A spark: a cross as it is struck, a streak as it flies (drawn
/// flipped to its heading: the head leads, down and right unflipped),
/// a last point as it dies.
#[rustfmt::skip]
pub const SPARK: [[&str; 3]; 3] = [
    [
        ".b.",
        "bcb",
        ".b.",
    ],
    [
        "a..",
        ".b.",
        "..c",
    ],
    [
        "...",
        ".a.",
        "...",
    ],
];

/// A puff of smoke rising from a broken part: a knot, a puff, a double
/// billow, then the billow dithered away a pixel higher.
#[rustfmt::skip]
pub const PUFF: [[&str; 8]; 4] = [
    [
        "........",
        "........",
        "...cc...",
        "..ccbb..",
        "..cbba..",
        "...aa...",
        "........",
        "........",
    ],
    [
        "........",
        "..ccc...",
        ".cccbb..",
        ".ccbbba.",
        ".cbbbaa.",
        "..bbaa..",
        "...aa...",
        "........",
    ],
    [
        "..cc....",
        ".cccbcc.",
        "cccbcccb",
        "ccbbbbba",
        "cbbbbbaa",
        ".bbbbaaa",
        "..aaaa..",
        "........",
    ],
    [
        "..c.b.c.",
        ".c.b.c.b",
        "c.b.b.b.",
        ".b.b.b.a",
        "..b.b.a.",
        "...a.a..",
        "........",
        "........",
    ],
];

/// A tongue of fire licking up from a wreck, in four frames: tall,
/// leaning right, split, leaning left. Its light cycles
/// (`palette::retro8::fx::burn`).
#[rustfmt::skip]
pub const BURN: [[&str; 12]; 4] = [
    [
        "....a...",
        "...ab...",
        "...ab...",
        "..abba..",
        "..abca..",
        ".abcca..",
        ".abccba.",
        "abcccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        ".....a..",
        "....ab..",
        "...abb..",
        "...abca.",
        "..abcca.",
        "..abcca.",
        ".abccba.",
        ".abccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        "........",
        "..a..a..",
        "..ba.ab.",
        "..bbabb.",
        ".abccba.",
        ".abccba.",
        "abcccbba",
        "abccccba",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
    [
        "..a.....",
        "..ba....",
        "..bba...",
        ".acba...",
        ".accba..",
        ".accba..",
        ".abccba.",
        ".abccba.",
        "abccccba",
        "abccccba",
        ".abccba.",
        "..aaaa..",
    ],
];

/// The effects family's registry: the three blasts first (in
/// [`Size`] order), then debris, sparks, smoke and the burn.
pub const ALL: &[Entry] = &[
    Entry {
        name: "BLAST_S",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_S0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_S1, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_S1_TOP, pal::FLASH, (4, 4)),
            ],
            &[
                SpriteLayer::new(&BLAST_S2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_S2_TOP, pal::FLASH, (3, 2)),
            ],
            &[
                SpriteLayer::new(&BLAST_S3, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_S3_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_S4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_S4_TOP, pal::BLAST_COOL, (3, 8)),
            ],
            &[SpriteLayer::new(&BLAST_S5, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "BLAST_M",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_M0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_M1, pal::BLAST_HOT, (0, 0)),
                SpriteLayer::new(&BLAST_M1_TOP, pal::FLASH, (8, 8)),
            ],
            &[
                SpriteLayer::new(&BLAST_M2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_M2_TOP, pal::FLASH, (6, 6)),
            ],
            &[
                SpriteLayer::new(&BLAST_M3, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_M3_TOP, pal::FLASH, (6, 5)),
            ],
            &[
                SpriteLayer::new(&BLAST_M4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_M4_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_M5, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_M5_TOP, pal::BLAST_COOL, (5, 12)),
            ],
            &[SpriteLayer::new(&BLAST_M6, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "BLAST_L",
        class: Class::Effect,
        frames: &[
            &[SpriteLayer::new(&BLAST_L0, pal::FLASH, (0, 0))],
            &[
                SpriteLayer::new(&BLAST_L1, pal::BLAST_HOT, (0, 0)),
                SpriteLayer::new(&BLAST_L1_TOP, pal::FLASH, (10, 10)),
            ],
            &[
                SpriteLayer::new(&BLAST_L2, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_L2_TOP, pal::FLASH, (8, 8)),
            ],
            &[
                SpriteLayer::new(&BLAST_L3, pal::BLAST_COOL, (0, 0)),
                SpriteLayer::new(&BLAST_L3_TOP, pal::FLASH, (8, 7)),
            ],
            &[
                SpriteLayer::new(&BLAST_L4, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L4_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_L5, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L5_TOP, pal::BLAST_COOL, (0, 0)),
            ],
            &[
                SpriteLayer::new(&BLAST_L6, pal::SMOKE, (0, 0)),
                SpriteLayer::new(&BLAST_L6_TOP, pal::BLAST_COOL, (6, 10)),
            ],
            &[SpriteLayer::new(&BLAST_L7, pal::SMOKE, (0, 0))],
        ],
        twin: &[],
    },
    Entry {
        name: "DEBRIS",
        class: Class::Effect,
        frames: plain![pal::DEBRIS; DEBRIS[0], DEBRIS[1], DEBRIS[2], DEBRIS[3]],
        twin: &[],
    },
    Entry {
        name: "SPARK",
        class: Class::Effect,
        frames: plain![pal::SPARK; SPARK[0], SPARK[1], SPARK[2]],
        twin: &[],
    },
    Entry {
        name: "PUFF",
        class: Class::Effect,
        frames: plain![pal::SMOKE; PUFF[0], PUFF[1], PUFF[2], PUFF[3]],
        twin: &[],
    },
    Entry {
        name: "BURN",
        class: Class::Effect,
        frames: plain![pal::BURN; BURN[0], BURN[1], BURN[2], BURN[3]],
        twin: &[],
    },
];

/// Entries still holding a phase 0 script draft: none.
pub const DRAFTS: &[&str] = &[];
