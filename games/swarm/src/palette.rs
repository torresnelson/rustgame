//! Swarm's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from above. Each kind
//! of creature keeps its own colours; the cannon is cool blue.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::Blast;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

pub const CANNON: Palette = [BLUE, SKY, WHITE];
pub const MOTH: Palette = [PURPLE, MAGENTA, ORCHID];
pub const BEETLE: Palette = [FOREST, GREEN, LIME];
pub const BLOB: Palette = [MAROON, RED, SALMON];
/// The bonus flyer: gold, with a dark band of cream lights.
pub const FLYER: Palette = [BROWN, GOLD, CREAM];
/// The creatures' bombs: a white-hot drop in an orchid glow.
pub const BOMB: Palette = [MAGENTA, ORCHID, WHITE];
/// The cannon's shots: a white tip on a sky blue bolt.
pub const SHOT: Palette = [AZURE, SKY, WHITE];
/// Shelter bricks: mortar, brick, lit edges.
pub const BRICK: Palette = [RUST, COPPER, SAND];
/// The ground: grass on top, then soil and pebbles.
pub const GRASS: Palette = [FOREST, GREEN, LEAF];
pub const SOIL: Palette = [BLACK, UMBER, BROWN];
/// The far hills on the horizon, darker than anything you can hit.
pub const HILLS: [sandbox_ui::Rgb; 2] = [DUSK, MIDNIGHT];

/// A creature bursting: an acid splash, white hot, then teal.
pub const SPLAT: Blast = Blast {
    hot: [FOREST, LIME, WHITE],
    cool: [SLATE, TEAL, MINT],
    sparks: [LIME, TEAL],
    pieces: 6,
};

/// The SWARM logo: mint to green from the top, a dark green outline and
/// a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [MINT, MINT, LIME, LIME, LEAF, GREEN, GREEN],
    outline: FOREST,
    shadow: BLACK,
};

/// Banner plates: a new wave in teal, an extra life in green, a hit in red.
pub const PLATE_WAVE: Palette = [SLATE, TEAL, MINT];
pub const PLATE_LIFE: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];
