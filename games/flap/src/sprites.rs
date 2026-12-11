//! The Flap art, drawn for this game. Sprites are rows of palette
//! letters: `.` clear, `a` `b` `c` the layer's three colours (dark, mid,
//! light; see `palette`), one field pixel each, lit from the top left.
//! Actors stack up to two layers (`SpriteLayer`) and get one BLACK
//! keyline round the whole when drawn. Kept one row per line (no
//! rustfmt) so they read as pictures; `art` registers every piece for
//! the collection kit's checks.

use crate::palette;
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// The bat with its wings high: 18 x 14, the body 10 px across like its
/// hit circle, the wings reaching 4 px past it each side.
#[rustfmt::skip]
pub const BAT_UP: [&str; 14] = [
    "c................a",
    "bb..............ba",
    "cbb...a....a...bba",
    ".bbb..ca..ab..bba.",
    ".bbbb.cbbbbb.bbba.",
    "..abbbcbbbbbbbba..",
    "..abbbbbbbbbbbaa..",
    "...aabbbbbbbbaa...",
    "....a.abbbbaa.a...",
    "......abbbbaa.....",
    ".......abbaa......",
    "........a.a.......",
    "..................",
    "..................",
];

/// Wings level, mid beat.
#[rustfmt::skip]
pub const BAT_LEVEL: [&str; 14] = [
    "..................",
    "..................",
    "......a....a......",
    "......ca..ab......",
    "......cbbbbb......",
    "cbb...cbbbbb...bba",
    "bbbbbbcbbbbbbbbbba",
    ".abbbbbbbbbbbbbaa.",
    "..aba.abbbbaa.aba.",
    "......abbbbaa.....",
    ".......abbaa......",
    "........a.a.......",
    "..................",
    "..................",
];

/// Wings swept down: the push of a flap.
#[rustfmt::skip]
pub const BAT_DOWN: [&str; 14] = [
    "..................",
    "..................",
    "......a....a......",
    "......ca..ab......",
    "......cbbbbb......",
    "......cbbbbb......",
    "....cbbbbbbbba....",
    "...cbbbbbbbbbba...",
    "..cbbbbbbbbbbbba..",
    ".cbba.abbbbaa.aba.",
    ".bba..abbbbaa..aa.",
    "bba....abbaa....aa",
    "a.......a.a......a",
    "..................",
];

/// Wings spread a little low: the glide.
#[rustfmt::skip]
pub const BAT_GLIDE: [&str; 14] = [
    "..................",
    "..................",
    "......a....a......",
    "......ca..ab......",
    "......cbbbbb......",
    "......cbbbbb......",
    "cb...cbbbbbbb...ba",
    "bbbbbbbbbbbbbbbbba",
    ".abbbbbbbbbbbbbaa.",
    "..aba.abbbbaa.aa..",
    "......abbbbaa.....",
    ".......abbaa......",
    "........a.a.......",
    "..................",
];

/// The bat stunned after a hit, wings folded (drawn upside down).
#[rustfmt::skip]
pub const BAT_HIT: [&str; 14] = [
    "..................",
    "..................",
    "......a....a......",
    "......ca..ab......",
    "....a.cbbbbb.a....",
    "...cb.cbbbbb.ba...",
    "...cbbbbbbbbbba...",
    "...cbbbbbbbbbba...",
    "....bbbbbbbbbaa...",
    ".....abbbbbbaa....",
    "......abbbbaa.....",
    ".......abbaa......",
    "........a.a.......",
    "..................",
];

/// The face over the body: inner ears, red eyes, a fang; dazed, the
/// eyes go pale and the fang hides.
#[rustfmt::skip]
const FACE_AWAKE: [&str; 4] = [
    "a..a",
    "....",
    "b..b",
    "..c.",
];
#[rustfmt::skip]
const FACE_DAZED: [&str; 4] = [
    "a..a",
    "....",
    "c..c",
    "....",
];
/// Where the face sits on the bat.
const FACE_AT: (i32, i32) = (7, 3);

const fn bat(
    body: &'static [&'static str],
    face: &'static [&'static str],
) -> [SpriteLayer<'static>; 2] {
    [
        SpriteLayer::new(body, palette::BAT, (0, 0)),
        SpriteLayer::new(face, palette::FACE, FACE_AT),
    ]
}

/// The bat's wing beat, up to down: up, level, down, glide.
pub const BAT: [[SpriteLayer<'static>; 2]; 4] = [
    bat(&BAT_UP, &FACE_AWAKE),
    bat(&BAT_LEVEL, &FACE_AWAKE),
    bat(&BAT_DOWN, &FACE_AWAKE),
    bat(&BAT_GLIDE, &FACE_AWAKE),
];
/// The bat after a hit.
pub const BAT_STUNNED: [SpriteLayer<'static>; 2] = bat(&BAT_HIT, &FACE_DAZED);
/// Where the bat's centre (its hit circle's) is on its sprite.
pub const BAT_CENTER: (i32, i32) = (9, 7);

/// Stars circling a dazed bat, four frames of a loop: near stars a
/// cross, far ones a dot.
#[rustfmt::skip]
pub const DAZE: [[&str; 7]; 4] = [
    [
        "................",
        "................",
        "..ba.........ba.",
        "................",
        "........b.......",
        ".......bcb......",
        "........b.......",
    ],
    [
        "................",
        "....ba..........",
        "..............b.",
        ".............bcb",
        ".....b........b.",
        "....bcb.........",
        ".....b..........",
    ],
    [
        "................",
        ".......ba.......",
        "................",
        "..b..........b..",
        ".bcb........bcb.",
        "..b..........b..",
        "................",
    ],
    [
        "................",
        "..........ba....",
        "..b.............",
        ".bcb............",
        "..b.......b.....",
        ".........bcb....",
        "..........b.....",
    ],
];

/// Two courses of a column, 26 x 16 (its full width), tiled up from
/// the ground: staggered bricks lit on their top and left edges, the
/// right face in shadow behind a dithered edge.
#[rustfmt::skip]
pub const COLUMN: [&str; 16] = [
    "aaaaaaaaaaaaaaaaaaaaaaaaaa",
    "ccccccccacccccccccabaaaaaa",
    "ccbbbbbbacbbbbbbbbbaaaaaaa",
    "ccbbbbbbacbbbbbbbbabaaaaaa",
    "ccbbbbbbacbbbbbbbbbaaaaaaa",
    "ccbbbbbbacbbbbbbbbabaaaaaa",
    "ccbbbbbbacbbbbbbbbbaaaaaaa",
    "bcbbbbbbacbbbbbbbbabaaaaaa",
    "aaaaaaaaaaaaaaaaaaaaaaaaaa",
    "cccacccccccccaccccabaaaaaa",
    "ccbacbbbbbbbbacbbbbaaaaaaa",
    "ccbacbbbbbbbbacbbbabaaaaaa",
    "ccbacbbbbbbbbacbbbbaaaaaaa",
    "ccbacbbbbbbbbacbbbabaaaaaa",
    "ccbacbbbbbbbbacbbbbaaaaaaa",
    "bcbacbbbbbbbbacbbbabaaaaaa",
];

/// The capital over a gap, 32 x 6: 3 px wider than the column each
/// side, its underside in shadow.
#[rustfmt::skip]
pub const CAP_TOP: [&str; 6] = [
    "..cccccccccccccccccccccccccccb..",
    "cccbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa",
    "baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
];

/// The base under a gap: its top face in the light.
#[rustfmt::skip]
pub const CAP_BASE: [&str; 6] = [
    "..cccccccccccccccccccccccccccc..",
    "cccccccccccccccccccccccccccccccb",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaa",
    "baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
];

/// A loose brick for the title's legend, 12 x 9.
#[rustfmt::skip]
pub const BRICK: [&str; 9] = [
    "ccccaccccccb",
    "cbbbacbbbbba",
    "cbbbacbbbbba",
    "cbbbacbbbbba",
    "aaaaaaaaaaaa",
    "ccccccccacca",
    "cbbbbbbbacba",
    "cbbbbbbbacba",
    "abbbbbbbaaba",
];

/// The rock roof, one 16 x 6 tile.
#[rustfmt::skip]
pub const ROCK: [&str; 6] = [
    "bbbcbbbbbbbcbbbb",
    "bcbbbbabcbbbbabb",
    "bbbbcbbbbbbbcbbb",
    "abbbbbabbbbabbba",
    "aabbaaaabbaaabaa",
    "aaaaaaaaaaaaaaaa",
];

/// The grass along the ground, one 16 x 6 tile in two frames: the
/// blade tips sway in the evening air.
#[rustfmt::skip]
pub const GRASS: [[&str; 6]; 2] = [
    [
        "..c.....c...c...",
        ".cbc.c.cbc.cbc.c",
        "cbbbcbcbbbcbbbcb",
        "bbbbbbbbbbbbbbbb",
        "abbbabbbbabbbabb",
        "aaba.aaba.aabaa.",
    ],
    [
        "...c.....c...c..",
        ".cbc.c.cbc.cbc.c",
        "cbbbcbcbbbcbbbcb",
        "bbbbbbbbbbbbbbbb",
        "abbbabbbbabbbabb",
        "aaba.aaba.aabaa.",
    ],
];

/// The soil under the grass, one 16 x 8 tile.
#[rustfmt::skip]
pub const SOIL: [&str; 8] = [
    "bbbbbbbbbbbbbbbb",
    "bbbcbbbbbbbbabbb",
    "bbcbabbbbbbbbbbb",
    "bbbabbbbbbcbbbbb",
    "bbbbbbbbbcbabbbb",
    "abbbbbbbbbabbbbb",
    "bbbbbbabbbbbbbab",
    "bbbbbbbbbbbbbbbb",
];

/// Every piece of Flap's art with its budget, for the kit's checks and
/// sheets: the bat (the player, two layers), the daze mark, and the
/// scenery tiles at one layer each.
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    let bat: Vec<&[SpriteLayer]> = BAT
        .iter()
        .map(|f| &f[..])
        .chain([&BAT_STUNNED[..]])
        .collect();
    vec![
        Art::new("bat", Budget::LARGE, &bat),
        Art::plain(
            "daze",
            &[&DAZE[0], &DAZE[1], &DAZE[2], &DAZE[3]],
            palette::DAZE,
        )
        .with_budget(Budget::SMALL),
        Art::plain("column", &[&COLUMN], palette::STONE),
        Art::plain("cap-top", &[&CAP_TOP], palette::SLAB),
        Art::plain("cap-base", &[&CAP_BASE], palette::SLAB),
        Art::plain("brick", &[&BRICK], palette::STONE),
        Art::plain("rock", &[&ROCK], palette::ROCK),
        Art::plain("grass", &[&GRASS[0], &GRASS[1]], palette::GRASS),
        Art::plain("soil", &[&SOIL], palette::SOIL),
    ]
}
