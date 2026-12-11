//! Retro8 scene art: the 24 station tiles, 8 x 8, drawn in their
//! station's tile palette (`palette::retro8::scene::tiles`).
//!
//! Owner: F5 (backdrop and decks), `plans/claude/skyfire-retro8.md`
//! phase 1. Drawn by `game::draw::retro8::deck` (tiles) and
//! `game::draw::retro8::backdrop` (sky, stars, planet, nebula).

use super::{Class, Entry};
use crate::palette::retro8::scene as pal;
use crate::sprites::hibit_scene;
use skyfire_core::{Theme, Tile as Cell};

// Restored from 15d6c57, the last 8-bit set: the placeholder base.

/// Hull edges, raised: a lit lip on top...
#[rustfmt::skip]
pub const TILE_TOP: Tile = [
    "cccccccc",
    "bbbbbbbb",
    "aaaaaaaa",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];

/// ...and the shaded side wall below.
#[rustfmt::skip]
pub const TILE_BOTTOM: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "cccccccc",
    "abbbabbb",
    "abbbabbb",
    "aaaaaaaa",
    "aaaaaaaa",
];

#[rustfmt::skip]
pub const TILE_LEFT: Tile = [
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
];

#[rustfmt::skip]
pub const TILE_RIGHT: Tile = [
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
];

#[rustfmt::skip]
pub const TILE_TOP_LEFT: Tile = [
    "cccccccc",
    "cbbbbbbb",
    "cbaaaaaa",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
];

#[rustfmt::skip]
pub const TILE_TOP_RIGHT: Tile = [
    "cccccccb",
    "bbbbbbaa",
    "aaaaaaaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
];

#[rustfmt::skip]
pub const TILE_BOTTOM_LEFT: Tile = [
    "cbabbbbb",
    "cbabbbbb",
    "cbabbbbb",
    "cccccccc",
    "cabbabbb",
    "cabbabbb",
    "caaaaaaa",
    "aaaaaaaa",
];

#[rustfmt::skip]
pub const TILE_BOTTOM_RIGHT: Tile = [
    "bbbbbbaa",
    "bbbbbbaa",
    "bbbbbbaa",
    "cccccaaa",
    "abbbabaa",
    "abbbabaa",
    "aaaaaaaa",
    "aaaaaaaa",
];

/// The quarters of a 16 px hull panel: seams and a rivet each.
#[rustfmt::skip]
pub const TILE_PANEL_TL: Tile = [
    "aaaaaaaa",
    "accccccc",
    "acbbbbbb",
    "acbcbbbb",
    "acbbabbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
];

#[rustfmt::skip]
pub const TILE_PANEL_TR: Tile = [
    "aaaaaaaa",
    "cccccccb",
    "bbbbbbbb",
    "bbbbcbbb",
    "bbbbbabb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];

#[rustfmt::skip]
pub const TILE_PANEL_BL: Tile = [
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
    "abbbbbbb",
];

#[rustfmt::skip]
pub const TILE_PANEL_BR: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];

/// A strip of lit windows (glow palette).
#[rustfmt::skip]
pub const TILE_WINDOW: Tile = [
    "aaaaaaaa",
    "bbbbbbbb",
    "bccbbccb",
    "bccbbccb",
    "bcbbbcbb",
    "bbbbbbbb",
    "aaaaaaaa",
    "aaaaaaaa",
];

#[rustfmt::skip]
pub const TILE_VENT: Tile = [
    "bbbbbbbb",
    "baaaaaac",
    "bbbbbbbc",
    "baaaaaac",
    "bbbbbbbc",
    "baaaaaac",
    "bccccccc",
    "bbbbbbbb",
];

#[rustfmt::skip]
pub const TILE_HATCH: Tile = [
    "bbbbbbbb",
    "bbaaaabb",
    "babbbbcb",
    "bababbcb",
    "babbabcb",
    "babbbbcb",
    "bbccccbb",
    "bbbbbbbb",
];

/// A floor grate; space shows through.
#[rustfmt::skip]
pub const TILE_GRATE: Tile = [
    "cccccccc",
    "b..b..b.",
    "a..a..a.",
    "cccccccc",
    "b..b..b.",
    "a..a..a.",
    "cccccccc",
    "aaaaaaaa",
];

/// The outpost's radar dish.
#[rustfmt::skip]
pub const TILE_DISH: Tile = [
    "bbccccbb",
    "bccbbbab",
    "bcbbbbab",
    "bcbbcbab",
    "bcbbbbab",
    "bbbbbaab",
    "bbaaaabb",
    "bbbbbbbb",
];

/// The refinery's tank top (glow palette).
#[rustfmt::skip]
pub const TILE_TANK: Tile = [
    "abccccba",
    "bcbbbbab",
    "cbaaaabb",
    "cbbbbbba",
    "cbaaaabb",
    "cbbbbbba",
    "bbbbbbab",
    "abaaaaba",
];

/// The fortress's glowing core vent (glow palette).
#[rustfmt::skip]
pub const TILE_CORE: Tile = [
    "aaaaaaaa",
    "abbbbbba",
    "abccccba",
    "abcbbcba",
    "abcbbcba",
    "abccccba",
    "abbbbbba",
    "aaaaaaaa",
];

/// A lattice girder out over space.
#[rustfmt::skip]
pub const TILE_GIRDER: Tile = [
    "cccccccc",
    ".b....b.",
    "..b..b..",
    "...bb...",
    "...bb...",
    "..b..b..",
    ".b....b.",
    "aaaaaaaa",
];

/// A docking clamp at the end of a girder.
#[rustfmt::skip]
pub const TILE_DOCK: Tile = [
    "..cccc..",
    ".cbbbba.",
    "cbbaabba",
    "cba..aba",
    "cba..aba",
    "cbbaabba",
    ".abbbba.",
    "..aaaa..",
];

#[rustfmt::skip]
pub const TILE_PIPE: Tile = [
    "..cbba..",
    "..cbba..",
    "..cbba..",
    ".ccbbaa.",
    ".abbbaa.",
    "..cbba..",
    "..cbba..",
    "..cbba..",
];

#[rustfmt::skip]
pub const TILE_MAST: Tile = [
    "...cb...",
    "...ca...",
    "..cbba..",
    "...ca...",
    "...cb...",
    "...ca...",
    "..cbba..",
    "...ca...",
];

/// A beacon on a mast (glow palette, blinks).
#[rustfmt::skip]
pub const TILE_BEACON: Tile = [
    "........",
    "...cc...",
    "..cccc..",
    "..cccc..",
    "...cc...",
    "...bb...",
    "...ab...",
    "...ab...",
];

/// An 8 x 8 station tile.
pub type Tile = [&'static str; 8];

/// One tile in the outpost's hull palette (the game draws it in its
/// station's, lit tiles in the glow).
macro_rules! tile {
    ($name:expr, $art:ident, $twin:ident) => {
        Entry {
            name: $name,
            class: Class::Tile,
            frames: plain!(OUTPOST_HULL; $art),
            twin: &[&hibit_scene::$twin],
        }
    };
}

/// The outpost's hull palette, the registry's.
const OUTPOST_HULL: sandbox_ui::pixel::Palette = [
    sandbox_ui::pixel::palette::MIDNIGHT,
    sandbox_ui::pixel::palette::GUNMETAL,
    sandbox_ui::pixel::palette::GREY,
];

/// The scene family's registry.
pub const ALL: &[Entry] = &[
    tile!("TILE_TOP", TILE_TOP, TILE_TOP),
    tile!("TILE_BOTTOM", TILE_BOTTOM, TILE_BOTTOM),
    tile!("TILE_LEFT", TILE_LEFT, TILE_LEFT),
    tile!("TILE_RIGHT", TILE_RIGHT, TILE_RIGHT),
    tile!("TILE_TOP_LEFT", TILE_TOP_LEFT, TILE_TOP_LEFT),
    tile!("TILE_TOP_RIGHT", TILE_TOP_RIGHT, TILE_TOP_RIGHT),
    tile!("TILE_BOTTOM_LEFT", TILE_BOTTOM_LEFT, TILE_BOTTOM_LEFT),
    tile!("TILE_BOTTOM_RIGHT", TILE_BOTTOM_RIGHT, TILE_BOTTOM_RIGHT),
    tile!("TILE_PANEL_TL", TILE_PANEL_TL, TILE_PANEL_TL),
    tile!("TILE_PANEL_TR", TILE_PANEL_TR, TILE_PANEL_TR),
    tile!("TILE_PANEL_BL", TILE_PANEL_BL, TILE_PANEL_BL),
    tile!("TILE_PANEL_BR", TILE_PANEL_BR, TILE_PANEL_BR),
    tile!("TILE_WINDOW", TILE_WINDOW, TILE_WINDOW),
    tile!("TILE_VENT", TILE_VENT, TILE_VENT),
    tile!("TILE_HATCH", TILE_HATCH, TILE_HATCH),
    tile!("TILE_GRATE", TILE_GRATE, TILE_GRATE),
    tile!("TILE_DISH", TILE_DISH, TILE_DISH),
    tile!("TILE_TANK", TILE_TANK, TILE_TANK),
    tile!("TILE_CORE", TILE_CORE, TILE_CORE),
    tile!("TILE_GIRDER", TILE_GIRDER, TILE_GIRDER),
    tile!("TILE_DOCK", TILE_DOCK, TILE_DOCK),
    tile!("TILE_PIPE", TILE_PIPE, TILE_PIPE),
    tile!("TILE_MAST", TILE_MAST, TILE_MAST),
    tile!("TILE_BEACON", TILE_BEACON, TILE_BEACON),
];

/// A station cell's tile and whether it draws in the station's glow
/// (windows, beacons, a tank's and a core's light), as 15d6c57 did.
pub fn tile_art(cell: Cell, theme: Theme) -> Option<(&'static Tile, bool)> {
    let art = match cell {
        Cell::Space => return None,
        Cell::Top => &TILE_TOP,
        Cell::Bottom => &TILE_BOTTOM,
        Cell::Left => &TILE_LEFT,
        Cell::Right => &TILE_RIGHT,
        Cell::TopLeft => &TILE_TOP_LEFT,
        Cell::TopRight => &TILE_TOP_RIGHT,
        Cell::BottomLeft => &TILE_BOTTOM_LEFT,
        Cell::BottomRight => &TILE_BOTTOM_RIGHT,
        Cell::PanelTopLeft => &TILE_PANEL_TL,
        Cell::PanelTopRight => &TILE_PANEL_TR,
        Cell::PanelBottomLeft => &TILE_PANEL_BL,
        Cell::PanelBottomRight => &TILE_PANEL_BR,
        Cell::Window => return Some((&TILE_WINDOW, true)),
        Cell::Vent => &TILE_VENT,
        Cell::Hatch => &TILE_HATCH,
        Cell::Grate => &TILE_GRATE,
        Cell::Special => match theme {
            Theme::Outpost => &TILE_DISH,
            Theme::Refinery => return Some((&TILE_TANK, true)),
            Theme::Fortress => return Some((&TILE_CORE, true)),
        },
        Cell::Girder => &TILE_GIRDER,
        Cell::Dock => &TILE_DOCK,
        Cell::Pipe => &TILE_PIPE,
        Cell::Mast => &TILE_MAST,
        Cell::Beacon => return Some((&TILE_BEACON, true)),
    };
    Some((art, false))
}

/// A tile's palette over `theme`: its hull's, or its glow's.
pub fn tile_palette(theme: Theme, lit: bool) -> sandbox_ui::pixel::Palette {
    let tiles = pal::tiles(theme);
    if lit { tiles.glow } else { tiles.hull }
}

/// Entries still holding a phase 0 script draft (none: every tile has
/// its 8-bit base).
pub const DRAFTS: &[&str] = &[];
