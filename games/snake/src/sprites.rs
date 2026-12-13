//! The Snake art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the layer's three colours (dark, mid,
//! light; see `palette`), one board pixel each, lit from the top left.
//! The snake itself is in [`snake`]; here are the fruits, the bump of a
//! crash, the garden floor, the tongue and the thumb pad's arrows, and
//! `art` (in tests), every actor for the collection kit's checks. Kept one row
//! per line (no rustfmt) so they read as pictures.

pub mod snake;

use crate::palette;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};
use snake::*;

/// The forked tongue, flicking out in front of a head facing right or up
/// (flipped for left and down: it is one colour, so the light holds).
#[rustfmt::skip]
pub const TONGUE_RIGHT: [&str; 3] = [
    "....b",
    "bbbb.",
    "....b",
];
#[rustfmt::skip]
pub const TONGUE_UP: [&str; 5] = [
    "b.b",
    ".b.",
    ".b.",
    ".b.",
    ".b.",
];

/// An apple: round, a dimple for its stalk, a glint top left.
#[rustfmt::skip]
const APPLE_BODY: [&str; 12] = [
    "............",
    "............",
    "..ccbb.bbba.",
    ".cccbbbbbbba",
    "cccbbbbbbbba",
    "cccbbbbbbbba",
    "cbbbbbbbbbba",
    "bbbbbbbbbbaa",
    "bbbbbbbbbbaa",
    ".bbbbbbbbaa.",
    "..aaaa.aaa..",
    "............",
];
#[rustfmt::skip]
const APPLE_STALK: [&str; 12] = [
    "......a..bb.",
    "......abbb..",
    "......a.....",
    "..c.........",
    ".cc.........",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// A pear: a narrow neck, a round bottom.
#[rustfmt::skip]
const PEAR_BODY: [&str; 12] = [
    "............",
    "............",
    "....cb.ba...",
    "...ccbbba...",
    "...ccbbba...",
    "..ccbbbbba..",
    ".ccbbbbbbba.",
    ".cbbbbbbbba.",
    ".bbbbbbbbaa.",
    ".bbbbbbbaaa.",
    "..aabbbaaa..",
    "....aaaa....",
];
#[rustfmt::skip]
const PEAR_STALK: [&str; 12] = [
    ".....a.bb...",
    ".....abb....",
    "......a.....",
    "....c.......",
    "....c.......",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// A plum: an oval with a bloom on its lit side.
#[rustfmt::skip]
const PLUM_BODY: [&str; 12] = [
    "............",
    "............",
    "...ccb.bba..",
    "..ccbbbbbba.",
    ".ccbbbbbbbba",
    ".ccbbbbbbbba",
    ".cbbbbbbbbba",
    ".bbbbbbbbbaa",
    ".bbbbbbbbbaa",
    "..bbbbbbbaa.",
    "...aabbaaa..",
    ".....aaa....",
];
#[rustfmt::skip]
const PLUM_STALK: [&str; 12] = [
    ".....a.bb...",
    ".....abbb...",
    "......a.....",
    "............",
    "..c.........",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
];

/// The three fruits, eaten in turn: apple, pear, plum.
pub const FRUITS: [[SpriteLayer<'static>; 2]; 3] = [
    [
        SpriteLayer::new(&APPLE_BODY, palette::APPLE, (0, 0)),
        SpriteLayer::new(&APPLE_STALK, palette::APPLE_TOP, (0, 0)),
    ],
    [
        SpriteLayer::new(&PEAR_BODY, palette::PEAR, (0, 0)),
        SpriteLayer::new(&PEAR_STALK, palette::PEAR_TOP, (0, 0)),
    ],
    [
        SpriteLayer::new(&PLUM_BODY, palette::PLUM, (0, 0)),
        SpriteLayer::new(&PLUM_STALK, palette::PLUM_TOP, (0, 0)),
    ],
];

/// The bump where the head hits: a burst, its rays flying apart, the
/// last points.
#[rustfmt::skip]
pub const BUMP: [[&str; 13]; 3] = [
    [
        "......c......",
        "......c......",
        "..c...b...c..",
        "...c..b..c...",
        "....b.b.b....",
        ".....bcb.....",
        "ccbbbcccbbbcc",
        ".....bcb.....",
        "....b.b.b....",
        "...c..b..c...",
        "..c...b...c..",
        "......c......",
        "......c......",
    ],
    [
        "......b......",
        "......a......",
        "..b.......b..",
        "...a.....a...",
        ".............",
        ".............",
        "ba.........ab",
        ".............",
        ".............",
        "...a.....a...",
        "..b.......b..",
        "......a......",
        "......b......",
    ],
    [
        "......a......",
        ".............",
        ".a.........a.",
        ".............",
        ".............",
        ".............",
        "a...........a",
        ".............",
        ".............",
        ".............",
        ".a.........a.",
        ".............",
        "......a......",
    ],
];

/// The thumb pad's arrows, drawn on the one grid at scale 1 (27 x 24
/// px, read at a glance in a thumb-sized pad): up and down; left and
/// right are their transposes. Lit on the top and left edges, dark on
/// the bottom and right.
#[rustfmt::skip]
pub const ARROW_UP: [&str; 24] = [
    ".............a.............",
    "............cca............",
    "...........ccbca...........",
    "..........ccbbbca..........",
    ".........ccbbbbbca.........",
    "........ccbbbbbbbca........",
    ".......ccbbbbbbbbbca.......",
    "......ccbbbbbbbbbbbca......",
    ".....ccbbbbbbbbbbbbbca.....",
    "....ccbbbbbbbbbbbbbbbca....",
    "...ccbbbbbbbbbbbbbbbbbca...",
    "..ccbbbbbbbbbbbbbbbbbbbca..",
    ".ccbbbbbbbbbbbbbbbbbbbbbca.",
    "aaaaaaaabbbbbbbbbbbaaaaaaaa",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........aaaaaaaaaaa........",
];
#[rustfmt::skip]
pub const ARROW_DOWN: [&str; 24] = [
    "........cccccccccca........",
    "........cccccccccca........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "........ccbbbbbbbba........",
    "accccccccbbbbbbbbbbccccccca",
    ".accccccbbbbbbbbbbbcccccca.",
    "..acbbbbbbbbbbbbbbbbbbbba..",
    "...acbbbbbbbbbbbbbbbbbba...",
    "....acbbbbbbbbbbbbbbbba....",
    ".....acbbbbbbbbbbbbbba.....",
    "......acbbbbbbbbbbbba......",
    ".......acbbbbbbbbbba.......",
    "........acbbbbbbbba........",
    ".........acbbbbbba.........",
    "..........acbbbba..........",
    "...........acbba...........",
    "............aca............",
    ".............a.............",
];
#[rustfmt::skip]
pub const ARROW_LEFT: [&str; 27] = [
    ".............a..........",
    "............ca..........",
    "...........cca..........",
    "..........ccba..........",
    ".........ccbba..........",
    "........ccbbba..........",
    ".......ccbbbba..........",
    "......ccbbbbba..........",
    ".....ccbbbbbbbccccccccca",
    "....ccbbbbbbbbccccccccca",
    "...ccbbbbbbbbbbbbbbbbbba",
    "..ccbbbbbbbbbbbbbbbbbbba",
    ".ccbbbbbbbbbbbbbbbbbbbba",
    "acbbbbbbbbbbbbbbbbbbbbba",
    ".acbbbbbbbbbbbbbbbbbbbba",
    "..acbbbbbbbbbbbbbbbbbbba",
    "...acbbbbbbbbbbbbbbbbbba",
    "....acbbbbbbbbbbbbbbbbba",
    ".....acbbbbbbbaaaaaaaaaa",
    "......acbbbbba..........",
    ".......acbbbba..........",
    "........acbbba..........",
    ".........acbba..........",
    "..........acba..........",
    "...........aca..........",
    "............aa..........",
    ".............a..........",
];
#[rustfmt::skip]
pub const ARROW_RIGHT: [&str; 27] = [
    "..........a.............",
    "..........ca............",
    "..........cca...........",
    "..........ccca..........",
    "..........ccbca.........",
    "..........ccbbca........",
    "..........ccbbbca.......",
    "..........ccbbbbca......",
    "cccccccccccbbbbbbca.....",
    "ccccccccccbbbbbbbbca....",
    "ccbbbbbbbbbbbbbbbbbca...",
    "ccbbbbbbbbbbbbbbbbbbca..",
    "ccbbbbbbbbbbbbbbbbbbbca.",
    "ccbbbbbbbbbbbbbbbbbbbbca",
    "ccbbbbbbbbbbbbbbbbbbbba.",
    "ccbbbbbbbbbbbbbbbbbbba..",
    "ccbbbbbbbbbbbbbbbbbba...",
    "ccbbbbbbbbbbbbbbbbba....",
    "aaaaaaaaaabbbbbbbba.....",
    "..........ccbbbbba......",
    "..........ccbbbba.......",
    "..........ccbbba........",
    "..........ccbba.........",
    "..........ccba..........",
    "..........cca...........",
    "..........ca............",
    "..........a.............",
];

/// The garden floor: a flagstone, the same one cracked, and one with
/// pebbles, each one board cell (16 x 16).
#[rustfmt::skip]
pub const STONE: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const STONE_CRACKED: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbabbbbbba",
    "cbbbbbbbabbbbbba",
    "cbbbbbbbbabbbbba",
    "cbbbbbbbbbaabbba",
    "cbbbbbbbbbbbabba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];
#[rustfmt::skip]
pub const STONE_PEBBLES: [&str; 16] = [
    "cccccccccccccccb",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbcbbbbbbbbbba",
    "cbbbabbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbcbbba",
    "cbbbbbbbbbbabbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbcbbbbbbbba",
    "cbbbbbabbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbba",
    "baaaaaaaaaaaaaaa",
];

/// A tuft of moss in the joints between flagstones.
#[rustfmt::skip]
pub const MOSS: [&str; 4] = [
    ".c..c.",
    ".bc.b.",
    "bbabbc",
    "aaaaab",
];

/// A body piece as its two layers in `scales` and `light`.
pub const fn piece<'a>(
    rows: (&'a [&'a str], &'a [&'a str]),
    scales: palette::Palette,
    light: palette::Palette,
) -> [SpriteLayer<'a>; 2] {
    [
        SpriteLayer::new(rows.0, scales, (0, 0)),
        SpriteLayer::new(rows.1, light, (0, 0)),
    ]
}

/// The body pieces by name, scales and lit band: straight, swollen,
/// bent and tail pieces (14 x 14).
#[cfg(test)]
pub const PIECES: [(&str, &[&str], &[&str]); 14] = [
    ("straight-h", &STRAIGHT_H_SCALES, &STRAIGHT_H_LIGHT),
    ("straight-v", &STRAIGHT_V_SCALES, &STRAIGHT_V_LIGHT),
    ("full-h", &FULL_H_SCALES, &FULL_H_LIGHT),
    ("full-v", &FULL_V_SCALES, &FULL_V_LIGHT),
    ("bend-rd", &BEND_RD_SCALES, &BEND_RD_LIGHT),
    ("bend-lu", &BEND_LU_SCALES, &BEND_LU_LIGHT),
    ("bend-dl", &BEND_DL_SCALES, &BEND_DL_LIGHT),
    ("bend-ur", &BEND_UR_SCALES, &BEND_UR_LIGHT),
    ("tail-l", &TAIL_L_SCALES, &TAIL_L_LIGHT),
    ("tail-r", &TAIL_R_SCALES, &TAIL_R_LIGHT),
    ("tail-u", &TAIL_U_SCALES, &TAIL_U_LIGHT),
    ("tail-d", &TAIL_D_SCALES, &TAIL_D_LIGHT),
    ("neck-h", &NECK_H_SCALES, &NECK_H_LIGHT),
    ("neck-v", &NECK_V_SCALES, &NECK_V_LIGHT),
];

/// The head facing `way` (0 right, 1 left, 2 up, 3 down), its mouth
/// open or shut, with face `face` (0 open, 1 blink, 2 pleased, 3 dead),
/// in `scales` with its face in `face_colors`.
pub fn head(
    way: usize,
    open: bool,
    face: usize,
    scales: palette::Palette,
    face_colors: palette::Palette,
) -> [SpriteLayer<'static>; 2] {
    [
        SpriteLayer::new(&HEAD[way][usize::from(open)], scales, (0, 0)),
        SpriteLayer::new(&FACE[way][face], face_colors, (0, 0)),
    ]
}

/// The head facing right, as the title legend shows it.
pub const HEAD_ICON: [SpriteLayer<'static>; 2] = [
    SpriteLayer::new(&HEAD[0][0], palette::SCALES, (0, 0)),
    SpriteLayer::new(&FACE[0][0], palette::FACE, (0, 0)),
];
/// A tail, as the title legend shows it.
pub const TAIL_ICON: [SpriteLayer<'static>; 2] = piece(
    (&TAIL_R_SCALES, &TAIL_R_LIGHT),
    palette::SCALES,
    palette::LIGHT,
);

/// Every actor for the collection kit's checks: the head in each way
/// (both mouths, every face), each body piece, the fruits, the bump,
/// the tongue, the arrows and the garden.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    let mut art = Vec::new();
    for (way, name) in ["head-right", "head-left", "head-up", "head-down"]
        .into_iter()
        .enumerate()
    {
        let frames: Vec<Vec<SpriteLayer>> = (0..2)
            .flat_map(|mouth| {
                (0..4).map(move |face| {
                    let (scales, colors) = if face == 3 {
                        (palette::HURT, palette::HURT_FACE)
                    } else {
                        (palette::SCALES, palette::FACE)
                    };
                    head(way, mouth == 1, face, scales, colors).to_vec()
                })
            })
            .collect();
        let frames: Vec<&[SpriteLayer]> = frames.iter().map(|f| &f[..]).collect();
        art.push(Art::new(name, Budget::LARGE, &frames));
    }
    for (name, scales, light) in PIECES {
        let live = piece((scales, light), palette::SCALES, palette::LIGHT);
        let band = piece((scales, light), palette::BAND_SCALES, palette::BAND_LIGHT);
        let stone = piece((scales, light), palette::STONE_SCALES, palette::STONE_LIGHT);
        art.push(Art::new(
            name,
            Budget::SMALL,
            &[&live[..], &band[..], &stone[..]],
        ));
    }
    let fruits: Vec<&[SpriteLayer]> = FRUITS.iter().map(|f| &f[..]).collect();
    art.push(Art::new("fruit", Budget::SMALL, &fruits));
    art.push(Art::plain(
        "bump",
        &[&BUMP[0], &BUMP[1], &BUMP[2]],
        palette::BUMP,
    ));
    art.push(Art::plain(
        "tongue-right",
        &[&TONGUE_RIGHT],
        palette::TONGUE,
    ));
    art.push(Art::plain("tongue-up", &[&TONGUE_UP], palette::TONGUE));
    art.push(Art::plain(
        "arrow-up",
        &[&ARROW_UP, &ARROW_DOWN],
        palette::ARROW,
    ));
    art.push(Art::plain(
        "arrow-left",
        &[&ARROW_LEFT, &ARROW_RIGHT],
        palette::ARROW,
    ));
    art.push(Art::plain(
        "stone",
        &[&STONE, &STONE_CRACKED, &STONE_PEBBLES],
        palette::STONE,
    ));
    art.push(Art::plain("moss", &[&MOSS], palette::MOSS));
    art
}
