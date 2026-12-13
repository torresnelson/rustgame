//! The Bricks art, drawn for this game: a wall of glazed tiles in a
//! brass workshop at night. Sprites are rows of palette letters: `.`
//! clear, `a` `b` `c` a layer's three colours (dark, mid, light; see
//! `palette`), one field pixel each, lit from the top left. An actor
//! stacks up to two layers (the collection kit's budgets):
//!
//! - a tile is its glazed body in its row's enamel and a detail layer
//!   (`[BLACK, GUNMETAL, WHITE]`): the glaze's white spark, the iron
//!   straps of a tough tile (one strap along it: two hits, strapped
//!   both ways: three) and
//!   the cracks of the hits it has taken;
//! - the cast-iron block that never breaks is its plate and its rivets;
//! - the paddle is a brass sled (64 x 12: its hit box, and an
//!   undercarriage below it) with copper bumpers, a firebox window that
//!   flickers and two exhaust jets, plus a dented pose for a bounce;
//! - the ball is a white-hot 8 x 8 bead round its 6 x 6 box, drawn with
//!   the blitter's black keyline.
//!
//! A tile that breaks shows white, then its shattered pose, then its
//! shards tumble away (three shapes, two poses each). Nothing is rotated
//! or scaled at run time. Kept one row per line (no rustfmt) so they
//! read as pictures; drafted by a script (bevels, cut lines) and
//! corrected by hand on the preview sheet.

use crate::palette::{self, Palette};
use sandbox_ui::pixel::SpriteLayer;
#[cfg(test)]
use sandbox_ui::pixel::registry::{Art, Budget};

/// A glazed tile (36 x 14 with the mortar gap right and below): lit
/// top and left, a glaze streak in the top-left corner.
#[rustfmt::skip]
pub const TILE: [&str; 14] = [
    ".ccccccccccccccccccccccccccccccccb..",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.",
    "cbccccccccccbbbbbbbbbbbbbbbbbbbbbba.",
    "cbcccbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "bbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    ".aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
    "....................................",
];

/// A plain tile's detail: the glaze's white spark.
#[rustfmt::skip]
pub const SPARK: [&str; 14] = [
    "....................................",
    "....................................",
    "...cc...............................",
    "...c................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

/// A two-hit tile: one iron strap along its middle, riveted.
#[rustfmt::skip]
pub const STRAP: [&str; 14] = [
    "....................................",
    "....................................",
    "...cc...............................",
    "...c................................",
    "....................................",
    "bbbbcbbbbbbbbbbbbbbbbbbbbbbbbbcbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

/// The two-hit tile hit once: a crack runs down from its top edge.
#[rustfmt::skip]
pub const STRAP_CRACKED: [&str; 14] = [
    "...........................a........",
    "...........................a........",
    "...cc.....................a.........",
    "...c......................aa........",
    ".........................a..aa......",
    "bbbbcbbbbbbbbbbbbbbbbbbbabbbbbcbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbbabbbbbbbbbb.",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];

/// A three-hit tile: strapped both ways, riveted where they cross and
/// at its ends.
#[rustfmt::skip]
pub const STRAPS: [&str; 14] = [
    "................bba.................",
    "................bba.................",
    "...cc...........bca.................",
    "...c............bba.................",
    "................bba.................",
    "bbbbcbbbbbbbbbbbbcbbbbbbbbbbbbcbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.",
    "aaaaaaaaaaaaaaaabbaaaaaaaaaaaaaaaaa.",
    "................bba.................",
    "................bba.................",
    "................bca.................",
    "................bba.................",
    "................bba.................",
    "....................................",
];

/// The three-hit tile hit once: the first crack.
#[rustfmt::skip]
pub const STRAPS_CRACKED: [&str; 14] = [
    "................bba........a........",
    "................bba........a........",
    "...cc...........bca.......a.........",
    "...c............bba.......aa........",
    "................bba......a..aa......",
    "bbbbcbbbbbbbbbbbbcbbbbbbabbbbbcbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbbabbbbbbbbbb.",
    "aaaaaaaaaaaaaaaabbaaaaaaaaaaaaaaaaa.",
    "................bba.................",
    "................bba.................",
    "................bca.................",
    "................bba.................",
    "................bba.................",
    "....................................",
];

/// The three-hit tile hit twice: the crack runs through, a second one
/// runs up from the bottom left, the top-right corner is chipped away.
#[rustfmt::skip]
pub const STRAPS_BROKEN: [&str; 14] = [
    "................bba........a....aa..",
    "................bba........a.....a..",
    "...cc...........bca.......a.........",
    "...c............bba.......aa........",
    "................bba......a..aa......",
    "bbbbcbbbbbbbbbbbbcbbbbbbabbbbbcbbbb.",
    "bbbbbbbbbbbbbbbbbbbbbbbbabbbbbbbbbb.",
    "aaaaaaaaaaaaaaaabbaaaaaaaaaaaaaaaaa.",
    "........a.......bba....a............",
    ".......aa.......bba...a.............",
    ".......a........bca...a.............",
    "......a.........bba..a..............",
    "......a.........bba.................",
    "....................................",
];

/// A tile the moment it breaks: cut into five pieces along its cracks,
/// each lit on its new top and left edges.
#[rustfmt::skip]
pub const SHATTER: [&str; 14] = [
    ".cccccccccc.ccccccccccc.cccccccccb..",
    "cbbbbbbbbba.cbbbbbbbbba.cbbbbbbbbbb.",
    "cbccccccccca.cbbbbbbba.cbbbbbbbbbba.",
    "cbcccbbbbbba.cbbbbbbba.cbbbbbbbbbba.",
    "cbbbbbbbbba.cbbbbbbbbba.cbbbbbbbbba.",
    "caaaaaaaaaa.cbbbbbbbbbba.cbbbbbbbba.",
    ".............cbbbbbbbbba.caaaaaaaaa.",
    "cccccccccccc.cbbbbbbbba.............",
    "cbbbbbbbbbbba.cbbbbbbba.cccccccccca.",
    "cbbbbbbbbbbba.cbbbbbba.cbbbbbbbbbba.",
    "cbbbbbbbbbba.cbbbbbbba.cbbbbbbbbbba.",
    "bbaaaaaaaaaa.aaaaaaaaaa.aaaaaaaaaaa.",
    ".aaaaaaaaaaa.aaaaaaaaaa.aaaaaaaaaa..",
    "....................................",
];

/// The cast-iron block that never breaks: square, a recessed plate
/// crossed by four bars.
#[rustfmt::skip]
pub const IRON: [&str; 14] = [
    "ccccccccccccccccccccccccccccccccccb.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbaaaaaaaaaaaaaaaaaaaaaaaaaaabbba.",
    "cbbbabbbacbbbbacbbbbacbbbbacbbcbbba.",
    "cbbbabbbacbbbbacbbbbacbbbbacbbcbbba.",
    "cbbbabbbacbbbbacbbbbacbbbbacbbcbbba.",
    "cbbbabbbacbbbbacbbbbacbbbbacbbcbbba.",
    "cbbbabbbacbbbbacbbbbacbbbbacbbcbbba.",
    "cbbbaccccccccccccccccccccccccccbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba.",
    "baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    "....................................",
];

/// The iron block's four rivets.
#[rustfmt::skip]
pub const RIVETS: [&str; 14] = [
    "....................................",
    ".cb.............................cb..",
    ".ba.............................ba..",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
    ".cb.............................cb..",
    ".ba.............................ba..",
    "....................................",
    "....................................",
];

/// The sled's brass hull: its deck (the hit box's 8 rows) and the belly
/// and jet housings under it. Riveted, lit from the top left.
#[rustfmt::skip]
pub const HULL: [&str; 12] = [
    ".....cccccccccccccccccccccccccccccccccccccccccccccccccccccc.....",
    "...cccccccccccccccccccccccccccccbbbbbbbbbbbbbbbbbbbbbbbbbbbbb...",
    "..cbbbbbbcbbbbbbbcbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbbbbbbbcbbbbba..",
    "..cbbbbbbbabbbbbbbabbbbbbbbbbbbbbbbbbbbbbbbbbbbbabbbbbbbabbbba..",
    "..cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba..",
    "..cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba..",
    "..baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
    "...aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa...",
    "......aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa......",
    "..........aaaaaaaaaaaa....................aaaaaaaaaaaa..........",
    "............aaaaaaaa........................aaaaaaaa............",
    "................................................................",
];

/// The hull dented by a bounce: the middle of the deck gives a pixel.
#[rustfmt::skip]
pub const HULL_DENT: [&str; 12] = [
    ".....ccccccccccccccccccc................ccccccccccccccccccc.....",
    "...cccccccccccccccccccccccccccccccccccccbbbbbbbbbbbbbbbbbbbbb...",
    "..cbbbbbbcbbbbbbbcbbbbbbbbbbbbbbbbbbbbbbbbbbbbbcbbbbbbbcbbbbba..",
    "..cbbbbbbbabbbbbbbabbbbbbbbbbbbbbbbbbbbbbbbbbbbbabbbbbbbabbbba..",
    "..cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba..",
    "..cbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbba..",
    "..baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
    "...aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa...",
    "......aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa......",
    "..........aaaaaaaaaaaa....................aaaaaaaaaaaa..........",
    "............aaaaaaaa........................aaaaaaaa............",
    "................................................................",
];

/// The sled's copper: the bumpers at both ends, the firebox window in
/// the middle and the exhaust jets glowing under it, in two poses held
/// in turn (the embers and the jets flicker).
#[rustfmt::skip]
pub const TRIM: [[&str; 12]; 2] = [
    [
        "...ccbb..................................................cccb...",
        ".cccbbb...................aaaaaaaaaaaa...................cbbbba.",
        "ccbbbba...................accbccbccbca...................cbbbbaa",
        "cbbbbba...................abccbbcbccba...................bbbbbaa",
        "cbbbbba...................aabbabbabbaa...................bbbbbaa",
        "bbbbbaa...................aaaaaaaaaaaa...................bbbbaaa",
        ".bbbaaa..................................................bbbaaa.",
        "..aaaa...................................................aaaa...",
        "................................................................",
        "................................................................",
        "................................................................",
        ".............bccccb..........................bccccb.............",
    ],
    [
        "...ccbb..................................................cccb...",
        ".cccbbb...................aaaaaaaaaaaa...................cbbbba.",
        "ccbbbba...................acbccbccbcca...................cbbbbaa",
        "cbbbbba...................accbcbccbcba...................bbbbbaa",
        "cbbbbba...................abaabbabbaba...................bbbbbaa",
        "bbbbbaa...................aaaaaaaaaaaa...................bbbbaaa",
        ".bbbaaa..................................................bbbaaa.",
        "..aaaa...................................................aaaa...",
        "................................................................",
        "................................................................",
        "................................................................",
        "..............bccb............................bccb..............",
    ],
];

/// The ball: a white-hot bead, cooler on its shaded side.
#[rustfmt::skip]
pub const BALL: [&str; 8] = [
    "..cccc..",
    ".cccccb.",
    "cccccccb",
    "ccccccbb",
    "cccccbba",
    "ccccbbba",
    ".cbbbaa.",
    "..aaaa..",
];

/// A sled left, in the LIVES box.
#[rustfmt::skip]
pub const LIFE: [&str; 6] = [
    "..cccccccccc..",
    ".cccccccbbbbb.",
    "cbbbbbbbbbbbba",
    "cbbbbbbbbbbbba",
    ".aaaaaaaaaaaa.",
    "...aa....aa...",
];

/// Shards of a broken tile: three shapes, two tumbling poses each.
#[rustfmt::skip]
pub const SHARDS: [[&str; 5]; 6] = [
    [".cc..", "cbbc.", "bbbba", ".abba", "...a."],
    ["..c..", ".cbb.", "cbbba", ".bba.", "..a.."],
    ["cc...", "cbb..", ".bba.", "..a..", "....."],
    ["..cc.", ".cbb.", "cbba.", "aa...", "....."],
    [".....", "ccbb.", "cbbba", ".aaa.", "....."],
    [".c...", ".cb..", ".bb..", ".ba..", ".a..."],
];

/// One layer at the actor's top-left.
const fn layer(rows: &'static [&'static str], palette: Palette) -> SpriteLayer<'static> {
    SpriteLayer::new(rows, palette, (0, 0))
}

/// A tile's detail for its hits: `full` hits to break when new, `left`
/// still needed.
pub fn tile_detail(full: u8, left: u8) -> &'static [&'static str] {
    match (full, full.saturating_sub(left)) {
        (2, 0) => &STRAP,
        (2, _) => &STRAP_CRACKED,
        (3, 0) => &STRAPS,
        (3, 1) => &STRAPS_CRACKED,
        (3, _) => &STRAPS_BROKEN,
        _ => &SPARK,
    }
}

/// A tile in its row's enamel with its detail on top.
pub fn tile(detail: &'static [&'static str], row: usize) -> [SpriteLayer<'static>; 2] {
    let (body, trim) = palette::tile(row);
    [layer(&TILE, body), layer(detail, trim)]
}

/// The iron block.
pub const IRON_BLOCK: [SpriteLayer<'static>; 2] = [
    layer(&IRON, palette::IRON),
    layer(&RIVETS, palette::IRON_TRIM),
];

/// The sled, its firebox in pose `pose` (0 or 1), dented if `dent`.
pub fn sled(pose: usize, dent: bool) -> [SpriteLayer<'static>; 2] {
    let hull: &'static [&'static str] = if dent { &HULL_DENT } else { &HULL };
    [
        layer(hull, palette::HULL),
        layer(&TRIM[pose % 2], palette::COPPER_TRIM),
    ]
}

/// Every piece of art with its budget, for the kit's checks and sheets
/// (tiles in the top row's enamel; the other rows are palette swaps).
#[cfg(test)]
pub fn art() -> Vec<Art<'static>> {
    use std::sync::LazyLock;
    static TILES: LazyLock<Vec<[SpriteLayer<'static>; 2]>> = LazyLock::new(|| {
        let details: [&'static [&'static str]; 6] = [
            &SPARK,
            &STRAP,
            &STRAP_CRACKED,
            &STRAPS,
            &STRAPS_CRACKED,
            &STRAPS_BROKEN,
        ];
        details.iter().map(|d| tile(d, 0)).collect()
    });
    static SLEDS: LazyLock<[[SpriteLayer<'static>; 2]; 3]> =
        LazyLock::new(|| [sled(0, false), sled(1, false), sled(0, true)]);
    let tiles: Vec<&[SpriteLayer]> = TILES.iter().map(|t| &t[..]).collect();
    let sleds: Vec<&[SpriteLayer]> = SLEDS.iter().map(|t| &t[..]).collect();
    let (body, _) = palette::tile(0);
    let shards: Vec<&[&str]> = SHARDS.iter().map(|s| &s[..]).collect();
    vec![
        Art::new("tile", Budget::SMALL, &tiles),
        Art::new("iron", Budget::SMALL, &[&IRON_BLOCK]),
        Art::new("sled", Budget::LARGE, &sleds),
        Art::plain("ball", &[&BALL], palette::BALL),
        Art::plain("shatter", &[&SHATTER], body),
        Art::plain("shard", &shards, body),
        Art::plain("life", &[&LIFE], palette::HULL),
    ]
}

/// The hit box (px) a piece of art stands for, if it has one.
#[cfg(test)]
pub fn hit_box(name: &str) -> Option<(i32, i32)> {
    use bricks_core::{BALL, BRICK_H, BRICK_W, PADDLE_H, PADDLE_W};
    let size = |w: f32, h: f32| Some((w as i32, h as i32));
    match name {
        "tile" | "iron" | "shatter" => size(BRICK_W, BRICK_H),
        "sled" => size(PADDLE_W, PADDLE_H),
        "ball" => size(BALL, BALL),
        _ => None,
    }
}

/// Backdrop of level 1: raised diamonds.
#[rustfmt::skip]
pub const TILE_DIAMOND: [&str; 16] = [
    "aaaaaaabaaaaaaaa",
    "aaaaaabcbaaaaaaa",
    "aaaaabcbbbaaaaaa",
    "aaaabcbbbbbaaaaa",
    "aaabcbbbbbbbaaaa",
    "aabcbbbbbbbbbaaa",
    "abcbbbbbbbbbbbaa",
    "bcbbbbbbbbbbbbba",
    "abbbbbbbbbbbbbaa",
    "aabbbbbbbbbbbaaa",
    "aaabbbbbbbbbaaaa",
    "aaaabbbbbbbaaaaa",
    "aaaaabbbbbaaaaaa",
    "aaaaaabbbaaaaaaa",
    "aaaaaaabaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 2: circuit traces and pads.
#[rustfmt::skip]
pub const TILE_CIRCUIT: [&str; 16] = [
    "aaaaaaaaaaaaaaaa",
    "abbbbbbbaaaaaaaa",
    "abaaaaabaaaaaaaa",
    "abaccaabaaaaaaaa",
    "abaccaabbbbbbbaa",
    "abaaaaabaaaaabaa",
    "abbbbbbbaaaaabaa",
    "aaaabaaaaaaaabaa",
    "aaaabaaaaaaaabaa",
    "aaaabaaaaacaabaa",
    "aaaabbbbbbbbbbaa",
    "aaaaaaaaaacaaaaa",
    "aacaaaaaaaaaaaaa",
    "aabaaaaaaaaaaaaa",
    "bbbbbbbbbbbbbbbb",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 3: rolling waves.
#[rustfmt::skip]
pub const TILE_WAVES: [&str; 16] = [
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaabbbbaaaaaaaa",
    "aabbccccbbaaaaaa",
    "abccbbbbccbaaaab",
    "bcbbaaaabbcbaabc",
    "cbaaaaaaaabcbbcb",
    "baaaaaaaaaabccba",
    "aaaaaaaaaaaabbaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaa",
];

/// Backdrop of level 4: a honeycomb.
#[rustfmt::skip]
pub const TILE_HEX: [&str; 16] = [
    "aaabcccccbaaaaaa",
    "aabcaaaaabcaaaaa",
    "abcaaaaaaabcaaaa",
    "bcaaaaaaaaabcccc",
    "baaaaaaaaaaabaaa",
    "baaaaaaaaaaabaaa",
    "abaaaaaaaaabaaaa",
    "aabaaaaaaabaaaaa",
    "aaabbbbbbbaaaaaa",
    "aabaaaaaaabaaaaa",
    "abaaaaaaaaabaaaa",
    "baaaaaaaaaaabaaa",
    "baaaaaaaaaaabaaa",
    "bcaaaaaaaaabcccc",
    "abcaaaaaaabcaaaa",
    "aabcaaaaabcaaaaa",
];
