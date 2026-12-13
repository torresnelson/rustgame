//! The Runner art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` a layer's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! The robot, the flyers and the gems are two-layer actors (the
//! collection kit's budgets) with every pose drawn (`cast`): a six-frame
//! run, a breath while it waits, rising, falling and landing poses, a
//! two-step duck; flyers beat their wings through four held poses; gems
//! turn. Nothing is rotated or scaled at run time; the black keyline
//! comes from the blitter. Kept one row per line (no rustfmt) so they
//! read as pictures.

mod cast;

pub use cast::*;

use crate::palette;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// One layer at `(0, dy)` in the actor's box.
const fn layer(
    rows: &'static [&'static str],
    palette: palette::Palette,
    dy: i32,
) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, dy))
}

/// A frame of the robot standing: its shell, and the glass over it with
/// the shell's bob (rows the body sits lower).
const fn robot(shell: &'static [&'static str], bob: i32) -> [SpriteLayer<'static>; 2] {
    [
        layer(shell, palette::ROBOT, 0),
        layer(&ROBOT_GLASS, palette::GLASS, bob),
    ]
}

/// An actor's frames: each a stack of layers.
pub type Frames<const N: usize> = [[SpriteLayer<'static>; 2]; N];

/// The run, by distance: contact, down, passing, for each leg in turn.
pub const RUN: Frames<6> = [
    robot(&RUN_0, 0),
    robot(&RUN_1, 1),
    robot(&RUN_2, 0),
    robot(&RUN_3, 0),
    robot(&RUN_4, 1),
    robot(&RUN_5, 0),
];
/// Waiting on the ready screen: standing, then breathing out.
pub const STAND: Frames<2> = [robot(&STAND_0, 0), robot(&STAND_1, 1)];
/// In the air: going up, coming down.
pub const AIR: Frames<2> = [robot(&RISE, 0), robot(&FALL, 0)];
/// Just landed: knees bent, held a few steps.
pub const LANDED: [SpriteLayer<'static>; 2] = robot(&LAND, 2);
/// Ducking, stepping from foot to foot.
pub const DUCK: Frames<2> = [
    [
        layer(&DUCK_0, palette::ROBOT, 0),
        layer(&DUCK_GLASS, palette::GLASS, 0),
    ],
    [
        layer(&DUCK_1, palette::ROBOT, 0),
        layer(&DUCK_GLASS, palette::GLASS, 0),
    ],
];
/// The robot's box is drawn this far inside its art: the art is 16 px
/// wide on a 12 px box, so 2 px each side.
pub const ROBOT_INSET: i32 = 2;

/// A flyer: wings up, level, down, level, the eye over each.
pub const FLYER: Frames<4> = {
    const fn flyer(wings: &'static [&'static str]) -> [SpriteLayer<'static>; 2] {
        [
            layer(wings, palette::FLYER, 0),
            layer(&FLYER_EYE, palette::FLYER_EYE, 0),
        ]
    }
    [
        flyer(&FLYER_UP),
        flyer(&FLYER_MID),
        flyer(&FLYER_DOWN),
        flyer(&FLYER_MID),
    ]
};

/// A glint on a gem's face, smaller as it turns away.
#[rustfmt::skip]
const GLINT_FACE: [&str; 4] = [
    "..........",
    "...b......",
    "..bcb.....",
    "...b......",
];
#[rustfmt::skip]
const GLINT_TURN: [&str; 3] = [
    "..........",
    "..........",
    "...c......",
];
#[rustfmt::skip]
const GLINT_EDGE: [&str; 2] = [
    "..........",
    "....c.....",
];

/// A gem turning: face on, turning, edge on, turning back.
pub const GEM: [[SpriteLayer<'static>; 2]; 4] = {
    const fn gem(
        body: &'static [&'static str],
        glint: &'static [&'static str],
    ) -> [SpriteLayer<'static>; 2] {
        [
            layer(body, palette::GEM, 0),
            layer(glint, palette::GLINT, 0),
        ]
    }
    [
        gem(&GEM_FACE, &GLINT_FACE),
        gem(&GEM_TURN, &GLINT_TURN),
        gem(&GEM_EDGE, &GLINT_EDGE),
        gem(&GEM_TURN, &GLINT_TURN),
    ]
};

/// A puff of dust: rising, spread, thinning out.
pub const DUST: [&[&str]; 3] = [&DUST_0, &DUST_1, &DUST_2];

/// A cloud, lit on top, shaded underneath.
#[rustfmt::skip]
pub const CLOUD: [&str; 9] = [
    "..........bbbb..........",
    "........bbbbbbb.........",
    "...bbb.bbbbbbbbb..bb....",
    "..bbbbbbbbbbbbbbbbbbbb..",
    ".bbbbbbbbbbbbbbbbbbbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbb",
    "bbabbbbbbbaabbbbbbbbbabb",
    ".aaaabbbaaaaaabbbbaaaaa.",
    "...aaaaa....aaaaaaa.....",
];

/// A shrub on the hills: dark leaves with a sunlit top.
#[rustfmt::skip]
pub const BUSH: [&str; 5] = [
    "..bcb...",
    ".baabb..",
    "baaaaab.",
    "aaaaaaaa",
    ".aaaaaa.",
];

/// The grass along the top of the ground, one 16 px tile: sunlit tips,
/// blades, roots in shade.
#[rustfmt::skip]
pub const GRASS: [&str; 6] = [
    "c.c.....c.c...c.",
    "bcbc.c.cbcbc.cbc",
    "bbbbcbcbbbbbcbbb",
    "bbbbbbbbbbbbbbbb",
    "abbbabbbbbabbbab",
    "aaba.aabaa.aaba.",
];

/// The soil under the grass, one 16 x 8 tile: dark earth, clods and a
/// pebble or two.
#[rustfmt::skip]
pub const SOIL: [&str; 8] = [
    "aaaaaaaaaaaaaaaa",
    "aaabaaaaaaaaaaba",
    "aabcbaaaaaaaaaaa",
    "aaabaaaaaabbaaaa",
    "aaaaaaaaabccbaaa",
    "aaaaaaaaaabbaaaa",
    "abaaaaaaaaaaaaaa",
    "aaaaabaaaaaaabaa",
];

/// A stone block's courses, one 8 x 8 tile laid up from the block's
/// foot: staggered stones with a sunlit chip at each one's top left and
/// gunmetal joints.
#[rustfmt::skip]
pub const BRICK: [&str; 8] = [
    "cbbbbbba",
    "bbbbbbba",
    "bbbbbbba",
    "aaaaaaaa",
    "bbbacbbb",
    "bbbabbbb",
    "bbbabbbb",
    "aaaaaaaa",
];

/// Every piece of art, for the collection kit's checks and sheets.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    fn frames<const N: usize>(f: &'static Frames<N>) -> Vec<&'static [SpriteLayer<'static>]> {
        f.iter().map(|f| &f[..]).collect()
    }
    let mut robot = frames(&RUN);
    robot.extend(frames(&STAND));
    robot.extend(frames(&AIR));
    robot.push(&LANDED[..]);
    let gem: Vec<&[SpriteLayer]> = GEM.iter().map(|f| &f[..]).collect();
    vec![
        Art::new("robot", Budget::LARGE, &robot),
        Art::new("robot-duck", Budget::LARGE, &frames(&DUCK)),
        Art::new("flyer", Budget::SMALL, &frames(&FLYER)),
        Art::new("gem", Budget::SMALL, &gem),
        Art::plain("dust", &DUST, palette::DUST),
        Art::plain("cloud", &[&CLOUD], palette::CLOUD),
        Art::plain("bush", &[&BUSH], palette::HILL),
        Art::plain("grass", &[&GRASS], palette::GRASS),
        Art::plain("soil", &[&SOIL], palette::SOIL),
        Art::plain("brick", &[&BRICK], palette::STONE),
    ]
}
