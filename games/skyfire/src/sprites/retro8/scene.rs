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

// Hand-drawn for the retro8 look (F5), over the 15d6c57 base: light
// from the top left, so a raised edge is lit on its top and left faces
// and shaded on its bottom and right; a groove or a recess is the
// other way round (its top and left walls in shade, its bottom and
// right walls catching the light). `a` seam and shade, `b` plate, `c`
// lit lip, in the station's hull palette; glow tiles take `c` as their
// light (square, at most 2 x 2), lamp tiles `b` as the lip.

/// Hull edges, raised: the top edge's lit face, its rim with a bolt,
/// and the rim's shade falling on the deck.
#[rustfmt::skip]
pub const TILE_TOP: Tile = [
    "cccccccc",
    "bbbbcbbb",
    "bbbbbabb",
    "aaaaaaaa",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];

/// The bottom edge: the deck, the rim's lit inner wall, its top, then
/// the hull's ribbed side wall in shade, falling away to space.
#[rustfmt::skip]
pub const TILE_BOTTOM: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "cccccccc",
    "bbbbbbbb",
    "baaabaaa",
    "baaabaaa",
    "aaaaaaaa",
];

/// The left edge: its lit face, the rim with a bolt, the rim's shade.
#[rustfmt::skip]
pub const TILE_LEFT: Tile = [
    "cbbabbbb",
    "cbbabbbb",
    "cbbabbbb",
    "cbbabbbb",
    "cbbabbbb",
    "ccbabbbb",
    "cbaabbbb",
    "cbbabbbb",
];

/// The right edge: the rim's lit inner wall, its top, its outer face
/// in shade.
#[rustfmt::skip]
pub const TILE_RIGHT: Tile = [
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
];

#[rustfmt::skip]
pub const TILE_TOP_LEFT: Tile = [
    "cccccccc",
    "cbbbcbbb",
    "cbbbbabb",
    "cbbaaaaa",
    "cbbabbbb",
    "ccbabbbb",
    "cbaabbbb",
    "cbbabbbb",
];

#[rustfmt::skip]
pub const TILE_TOP_RIGHT: Tile = [
    "ccccccca",
    "bbbbcbba",
    "bbbbbaba",
    "aaaaacba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
];

#[rustfmt::skip]
pub const TILE_BOTTOM_LEFT: Tile = [
    "cbbabbbb",
    "cbbabbbb",
    "cbbabbbb",
    "cbbacccc",
    "cbbbbbbb",
    "caaabaaa",
    "caaabaaa",
    "aaaaaaaa",
];

#[rustfmt::skip]
pub const TILE_BOTTOM_RIGHT: Tile = [
    "bbbbbcba",
    "bbbbbcba",
    "bbbbbcba",
    "ccccccba",
    "bbbbbbba",
    "baaabaaa",
    "baaabaaa",
    "aaaaaaaa",
];

/// The quarters of a 16 px hull panel: a groove on its top and left
/// with the groove's far wall lit, a bolt in three quarters and an
/// access slot (shaded top, lit bottom) in the fourth.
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
    "cccccccc",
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
    "acbcbbbb",
    "acbbabbb",
    "acbbbbbb",
    "acbbbbbb",
    "acbbbbbb",
];

#[rustfmt::skip]
pub const TILE_PANEL_BR: Tile = [
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbaaaabb",
    "bbccccbb",
    "bbbbbbbb",
    "bbbbbbbb",
    "bbbbbbbb",
];

/// A strip of square lit windows, two a tile, each in a recess shaded
/// on its top and left (glow palette: `c` is the light, 2 x 2).
#[rustfmt::skip]
pub const TILE_WINDOW: Tile = [
    "aaaaaaaa",
    "bbbbbbbb",
    "baaabaaa",
    "baccbacc",
    "baccbacc",
    "bbbbbbbb",
    "bbbbbbbb",
    "aaaaaaaa",
];

/// Vent slats in a recess: its top and left walls shaded, its right
/// and bottom walls lit.
#[rustfmt::skip]
pub const TILE_VENT: Tile = [
    "bbbbbbbb",
    "baaaaaac",
    "babbbbbc",
    "baaaaaac",
    "babbbbbc",
    "baaaaaac",
    "bccccccc",
    "bbbbbbbb",
];

/// A round hatch sunk in the deck, a bolt at its middle.
#[rustfmt::skip]
pub const TILE_HATCH: Tile = [
    "bbbbbbbb",
    "bbaaaabb",
    "babbbbcb",
    "babcbbcb",
    "babbabcb",
    "babbbbcb",
    "bbccccbb",
    "bbbbbbbb",
];

/// A floor grate: the lower deck shows through its holes.
#[rustfmt::skip]
pub const TILE_GRATE: Tile = [
    "cccccccc",
    "b...b...",
    "b...b...",
    "a...a...",
    "cccccccc",
    "b...b...",
    "b...b...",
    "a...a...",
];

/// The outpost's radar dish: a bowl lit on its far inner wall, the
/// feed in the middle.
#[rustfmt::skip]
pub const TILE_DISH: Tile = [
    "bbccccbb",
    "bcaaaabb",
    "cabbbbcb",
    "cabcabca",
    "cabbbbca",
    "bbbbbcca",
    "bbcccaab",
    "bbaaaabb",
];

/// The refinery's tank top: a sunk cap, its gauge lit (glow palette).
#[rustfmt::skip]
pub const TILE_TANK: Tile = [
    "bbbbbbbb",
    "bbaaaabb",
    "babbbbab",
    "babccbab",
    "babccbab",
    "babbbbab",
    "bbaaaabb",
    "bbbbbbbb",
];

/// The fortress's core vent: a deep square well with its heart lit
/// (glow palette).
#[rustfmt::skip]
pub const TILE_CORE: Tile = [
    "aaaaaaaa",
    "abbbbbba",
    "abaaaaba",
    "abaccaba",
    "abaccaba",
    "abaaaaba",
    "abbbbbba",
    "aaaaaaaa",
];

/// A lattice girder out over space: lit top chord, a V of struts, the
/// bottom chord in shade.
#[rustfmt::skip]
pub const TILE_GIRDER: Tile = [
    "cccccccc",
    "bbbbbbbb",
    "b......b",
    ".b....b.",
    "..b..b..",
    "...bb...",
    "bbbbbbbb",
    "aaaaaaaa",
];

/// A docking clamp at the end of a girder: a ring, lit on its top
/// left, its hole's lower wall catching the light.
#[rustfmt::skip]
pub const TILE_DOCK: Tile = [
    "..cccc..",
    ".cbbbba.",
    "cbaaaaba",
    "cba..cba",
    "cba..cba",
    "cbbccbba",
    ".bbbbba.",
    "..aaaa..",
];

/// A pipe running down the course, with a collar.
#[rustfmt::skip]
pub const TILE_PIPE: Tile = [
    "..cbba..",
    "..cbba..",
    "..cbba..",
    ".cccbba.",
    ".cbbbaa.",
    ".aaaaaa.",
    "..cbba..",
    "..cbba..",
];

/// An antenna mast, with a cross bar.
#[rustfmt::skip]
pub const TILE_MAST: Tile = [
    "...ca...",
    "...ca...",
    "...ca...",
    "..ccca..",
    "..aaaa..",
    "...ca...",
    "...ca...",
    "...ca...",
];

/// A beacon on a mast (lamp palette: `b` the lip, `c` the light, 2 x 2,
/// slow-cycled).
#[rustfmt::skip]
pub const TILE_BEACON: Tile = [
    "........",
    "........",
    "..bbba..",
    "..bcca..",
    "..bcca..",
    "..aaaa..",
    "...ba...",
    "...ba...",
];

/// A distant planet, 40 x 40 (`backdrop::PLANET_R` 20): one layer in
/// its station's planet palette (`palette::retro8::scene::planet`), lit
/// from the top left. The disc keeps steady step lengths round its rim
/// (8, 4, 2, 2, then single steps); the lit cap's edge curves out and
/// back in, one dithered pixel wide, and the shade is a crescent on the
/// bottom right behind a one-pixel dithered terminator.
pub type Planet = [&'static str; 40];

/// The outpost's ice moon: craters, each shaded inside its top-left
/// rim and lit inside its bottom-right.
#[rustfmt::skip]
pub const PLANET_ICE: Planet = [
    "................cccbbbbb................",
    "............ccccccccbbbbbbbb............",
    "..........cccccccccccbbbbbbbbb..........",
    "........ccccccccccccccbbbbbbbbbb........",
    ".......ccccccccccccccbbbbbbbbbbbb.......",
    "......ccccccccccccccccbbbbbbbbbbba......",
    ".....cccccccccccbccccccbbbbbbbbbbba.....",
    "....cccccccccccbccccccbbbbbbbbbbbbba....",
    "...ccccccccccccccccccccbbbbbbbbbbbbba...",
    "...cccccccbbccccccccccbbbbbbbbbbbbbaa...",
    "..cccccccbcccccccccccccbbbbbbbbbbbbbaa..",
    "..cccccccbccccccccccccbbbbbbbbbbbbbaaa..",
    ".ccccccccccccccccccccbbbbbbbbbbbbbbbaaa.",
    ".cccccccccccccccccccbbaaaabbbbbbbbbaaaa.",
    ".ccccccccccccccccccccabbbbcbbbbbbbbbaaa.",
    ".cccccbcccccccccccccbabbbbcbbbbbbbbaaaa.",
    "cccccbcccccccccccccbbbccccbbbbbbbbbbaaaa",
    "ccccccccccccccccccbbbbbbbbbbbbbbbbbaaaaa",
    "cccccccccccccccccbbbbbbbbbbbbbbbbbbbaaaa",
    "ccccccccccccccbbbbbbbbbbbbbbbbbbbbbaaaaa",
    "cccccccccccccbbbbbbbbbbbbbbbbbbbbbbbaaaa",
    "ccccccccccbbbbbbbbbbbbbbbbbbabbbbbbaaaaa",
    "cccccccabbbbbbbbbbbbbbbbbbbacbbbbbaaaaaa",
    "ccccbbacbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaa",
    ".bbbbbbbbbbbaabbbbbbbbbbbbbbbbbbbbaaaaa.",
    ".bbbbbbbbbbabbcbbbbbbbbbbbbbbbbbbaaaaaa.",
    ".bbbbbbbbbbbccbbbbbbbbbbbbbbbbbbaaaaaaa.",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa.",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa..",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaaa..",
    "...bbbbbbbbbbbbbbbbabbbbbbbbaaaaaaaaa...",
    "...bbbbbbbbbbbbbbbacbbbbbbbaaaaaaaaaa...",
    "....bbbbbbbbbbbbbbbbbbbbbbaaaaaaaaaa....",
    ".....bbbbbbbbbbbbbbbbbbbbaaaaaaaaaa.....",
    "......bbbbbbbbbbbbbbbbaaaaaaaaaaaa......",
    ".......bbbbbbbbbbbbaaaaaaaaaaaaaa.......",
    "........bbbbbbbbaaaaaaaaaaaaaaaa........",
    "..........aaaaaaaaaaaaaaaaaaaa..........",
    "............aaaaaaaaaaaaaaaa............",
    "................aaaaaaaa................",
];

/// The refinery's red world: dark lowlands and a canyon.
#[rustfmt::skip]
pub const PLANET_RUST: Planet = [
    "................cccbbbbb................",
    "............ccccccccbbbbbbbb............",
    "..........cccccccccccbbbbbbbbb..........",
    "........ccccccccccccccbbbbbbbbbb........",
    ".......ccccccccccccccbbbbbbbbbbbb.......",
    "......ccccccccccccccccbbbbbbbbbbba......",
    ".....ccccccccccccccccccbbbbbbbbbbba.....",
    "....ccccccccccccccccccbbbbbbbbbbbbba....",
    "...ccccccccccccccccccccbbbbbbbbbbbbba...",
    "...cccccccccccccccccccbbbbaabbbbbbbaa...",
    "..cccccccccccccccccccccbaaaabbbbbbbbaa..",
    "..ccccccbbbcccccccccccbbbaaaabbbbbbaaa..",
    ".ccccccbbbbbbccccccccbbbbbabbbbbbbbbaaa.",
    ".cccccccbbbbbbccccccbbbbbbbbbbbbbbbaaaa.",
    ".cccccccccbbbccccccccbbbbbbbbbbbbbbbaaa.",
    ".cccccccccccccccccccbbbbbbbbbbbbbbbaaaa.",
    "cccccccccccccccccccbbbbbbbbbbbbbbbbbaaaa",
    "ccccccccccccccccccbbbbbbbbbbbbbbbbbaaaaa",
    "cccccccccccccccccbbbbbbbbbbbbbbbbbbbaaaa",
    "ccccccccccccccbbbbbbbbbbbbbbbbbbbbbaaaaa",
    "cccccccccccccbbbbbaaabbbbbbbbbbbbbbbaaaa",
    "ccccccccccbbbbbbaaaaaaabbbbbbbbbbbbaaaaa",
    "cccccccbbbbbbbbaaaaaaaaabbbbbbbbbbaaaaaa",
    "ccccbbbbbbbbbbaaaaabbaaabbbbbbbbbaaaaaaa",
    ".bbbbbbbbbbbbbbaaabbbbabbbbbbbbbbbaaaaa.",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaa.",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaa.",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa.",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa..",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaaa..",
    "...bbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaaa...",
    "...bbbbbbbaabbbbbbbbbbbbbbbaaaaaaaaaa...",
    "....bbbbaabbbbbbbbbbbbbbbbaaaaaaaaaa....",
    ".....baabbbbbbbbbbbbbbbbbaaaaaaaaaa.....",
    "......bbbbbbbbbbbbbbbbaaaaaaaaaaaa......",
    ".......bbbbbbbbbbbbaaaaaaaaaaaaaa.......",
    "........bbbbbbbbaaaaaaaaaaaaaaaa........",
    "..........aaaaaaaaaaaaaaaaaaaa..........",
    "............aaaaaaaaaaaaaaaa............",
    "................aaaaaaaa................",
];

/// The fortress's violet giant: cloud bands, dithered on one side,
/// and a storm.
#[rustfmt::skip]
pub const PLANET_GIANT: Planet = [
    "................cccbbbbb................",
    "............ccccccccbbbbbbbb............",
    "..........cccccccccccbbbbbbbbb..........",
    "........ccccccccccccccbbbbbbbbbb........",
    ".......ccccccccccccccbbbbbbbbbbbb.......",
    "......ccccccccccccccccbbbbbbbbbbba......",
    ".....ccccccccccccccccccbbbbbbbbbbba.....",
    "....cbcbcbcbcbcbcbcbcbbababababababa....",
    "...ccccccccccccccccccccbbbbbbbbbbbbba...",
    "...cccccccccccccccccccbbbbbbbbbbbbbaa...",
    "..cccccccccccccccccccccbbbbbbbbbbbbbaa..",
    "..bbbbbbbbbbbbbbbbbbbbaaaaaaaaaaaaaaaa..",
    ".bbbbbbbbbbbbbbbbbbbbaaaaaaaaaaaaaaaaaa.",
    ".bcbcbcbcbcbcbcbcbcbbabababababababaaaa.",
    ".ccccccccccccccccccccbbbbbbbbbbbbbbbaaa.",
    ".cccccccccccccccccccbbbbbbbbbbbbbbbaaaa.",
    "cccccccccccccccccccbbbbbbbbbbbbbbbbbaaaa",
    "ccccccccccccccccccbbbbbbbbbbbbbbbbbaaaaa",
    "bcbcbcbcbcbcbcbcbbabababababababababaaaa",
    "ccccccccccccccbbbbbbbbbaaaabbbbbbbbaaaaa",
    "cccccccccccccbbbbbbbbbaccccabbbbbbbbaaaa",
    "ccccccccccbbbbbbbbbbbbbaaaabbbbbbbbaaaaa",
    "cccccccbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaa",
    "bbbbaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ".aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    ".aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.",
    ".babababababababababababababababaaaaaaa.",
    ".bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa.",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaa..",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaaa..",
    "...bababababababababababababaaaaaaaaa...",
    "...bbbbbbbbbbbbbbbbbbbbbbbbaaaaaaaaaa...",
    "....bbbbbbbbbbbbbbbbbbbbbbaaaaaaaaaa....",
    ".....bbbbbbbbbbbbbbbbbbbbaaaaaaaaaa.....",
    "......aaaaaaaaaaaaaaaaaaaaaaaaaaaa......",
    ".......bbbbbbbbbbbbaaaaaaaaaaaaaa.......",
    "........bbbbbbbbaaaaaaaaaaaaaaaa........",
    "..........aaaaaaaaaaaaaaaaaaaa..........",
    "............aaaaaaaaaaaaaaaa............",
    "................aaaaaaaa................",
];

/// An 8 x 8 station tile.
pub type Tile = [&'static str; 8];

/// Which of its station's palettes a tile takes
/// (`palette::retro8::scene::Tiles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// Seam, plate, lip.
    Hull,
    /// Seam, plate and the light: steady (windows).
    Window,
    /// Seam, plate and the light, slow-cycled (a tank, a core).
    Glow,
    /// Seam, lip and the light, slow-cycled (the beacon on its mast).
    Lamp,
}

/// One tile in the outpost's hull palette (the game draws it in its
/// station's).
macro_rules! tile {
    ($name:expr, $art:ident) => {
        Entry {
            name: $name,
            class: Class::Tile,
            frames: sandbox_ui::layers!(OUTPOST_HULL; $art),
            twin: &[&hibit_scene::$art],
        }
    };
}

/// A planet in its station's planet palette (no hi-bit twin: the hi-bit
/// planet is generated).
macro_rules! planet {
    ($name:expr, $art:ident, $theme:expr) => {
        Entry {
            name: $name,
            class: Class::Tile,
            frames: sandbox_ui::layers!(pal::planet($theme); $art),
            twin: &[],
        }
    };
}

/// The outpost's hull palette, the registry's.
const OUTPOST_HULL: sandbox_ui::pixel::Palette = pal::tiles(Theme::Outpost).hull;

/// The scene family's registry: the 24 tiles, then the 3 planets.
pub const ALL: &[Entry] = &[
    tile!("TILE_TOP", TILE_TOP),
    tile!("TILE_BOTTOM", TILE_BOTTOM),
    tile!("TILE_LEFT", TILE_LEFT),
    tile!("TILE_RIGHT", TILE_RIGHT),
    tile!("TILE_TOP_LEFT", TILE_TOP_LEFT),
    tile!("TILE_TOP_RIGHT", TILE_TOP_RIGHT),
    tile!("TILE_BOTTOM_LEFT", TILE_BOTTOM_LEFT),
    tile!("TILE_BOTTOM_RIGHT", TILE_BOTTOM_RIGHT),
    tile!("TILE_PANEL_TL", TILE_PANEL_TL),
    tile!("TILE_PANEL_TR", TILE_PANEL_TR),
    tile!("TILE_PANEL_BL", TILE_PANEL_BL),
    tile!("TILE_PANEL_BR", TILE_PANEL_BR),
    tile!("TILE_WINDOW", TILE_WINDOW),
    tile!("TILE_VENT", TILE_VENT),
    tile!("TILE_HATCH", TILE_HATCH),
    tile!("TILE_GRATE", TILE_GRATE),
    tile!("TILE_DISH", TILE_DISH),
    tile!("TILE_TANK", TILE_TANK),
    tile!("TILE_CORE", TILE_CORE),
    tile!("TILE_GIRDER", TILE_GIRDER),
    tile!("TILE_DOCK", TILE_DOCK),
    tile!("TILE_PIPE", TILE_PIPE),
    tile!("TILE_MAST", TILE_MAST),
    tile!("TILE_BEACON", TILE_BEACON),
    planet!("PLANET_ICE", PLANET_ICE, Theme::Outpost),
    planet!("PLANET_RUST", PLANET_RUST, Theme::Refinery),
    planet!("PLANET_GIANT", PLANET_GIANT, Theme::Fortress),
];

/// A station cell's tile and the palette it takes.
pub fn tile_art(cell: Cell, theme: Theme) -> Option<(&'static Tile, Ink)> {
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
        Cell::Window => return Some((&TILE_WINDOW, Ink::Window)),
        Cell::Vent => &TILE_VENT,
        Cell::Hatch => &TILE_HATCH,
        Cell::Grate => &TILE_GRATE,
        Cell::Special => match theme {
            Theme::Outpost => &TILE_DISH,
            Theme::Refinery => return Some((&TILE_TANK, Ink::Glow)),
            Theme::Fortress => return Some((&TILE_CORE, Ink::Glow)),
        },
        Cell::Girder => &TILE_GIRDER,
        Cell::Dock => &TILE_DOCK,
        Cell::Pipe => &TILE_PIPE,
        Cell::Mast => &TILE_MAST,
        Cell::Beacon => return Some((&TILE_BEACON, Ink::Lamp)),
    };
    Some((art, Ink::Hull))
}

/// A tile's palette over `theme` (`dim` under a boss), its light at
/// `step` of its cycle where it cycles.
pub fn tile_palette(theme: Theme, ink: Ink, dim: bool, step: usize) -> sandbox_ui::pixel::Palette {
    let tiles = pal::tiles_lit(theme, dim);
    match ink {
        Ink::Hull => tiles.hull,
        Ink::Window => tiles.glow,
        Ink::Glow => tiles.lit(tiles.glow, step),
        Ink::Lamp => tiles.lit(tiles.lamp, step),
    }
}

/// The planet over each kind of station.
pub fn planet_art(theme: Theme) -> &'static Planet {
    match theme {
        Theme::Outpost => &PLANET_ICE,
        Theme::Refinery => &PLANET_RUST,
        Theme::Fortress => &PLANET_GIANT,
    }
}

/// Entries still holding a phase 0 script draft: none (every tile and
/// planet is hand-finished).
pub const DRAFTS: &[&str] = &[];
