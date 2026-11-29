//! Dive's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from above. The ship
//! is silver and blue; each kind of enemy keeps its own colours.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::Blast;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

pub const SHIP: Palette = [NAVY, SILVER, WHITE];
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// Moths glow: teal wings with mint spots.
pub const MOTH: Palette = [SLATE, TEAL, MINT];
/// Wasps: gold with umber stripes and cream wings.
pub const WASP: Palette = [UMBER, GOLD, CREAM];
/// Beetles, the commanders: green armour, then purple once hit.
pub const BEETLE: Palette = [FOREST, GREEN, LIME];
pub const HURT: Palette = [PURPLE, MAGENTA, ORCHID];
/// A gas giant far behind, drifting by.
pub const PLANET: Palette = [DUSK, DEEP_VIOLET, INDIGO];
/// Enemy bullets: round, pulsing, white at the core.
pub const BULLET: Palette = [MAROON, SALMON, WHITE];
/// The ship's shots: a white tip on a sky blue bolt.
pub const SHOT: Palette = [AZURE, SKY, WHITE];

/// The ship going up: a blue-white flash, then smoke.
pub const ION: Blast = Blast {
    hot: [BLUE, SKY, WHITE],
    cool: [NAVY, BLUE, SKY],
    sparks: [WHITE, SKY],
    pieces: 8,
};

/// The DIVE logo: ice to blue from the top, a navy outline and a black
/// drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, ICE, SKY, SKY, AZURE, BLUE],
    outline: NAVY,
    shadow: BLACK,
};

/// Banner plates: a stage in indigo, a bonus stage in gold, a hit in red,
/// an extra ship in green.
pub const PLATE_STAGE: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE_BONUS: Palette = [UMBER, BROWN, GOLD];
pub const PLATE_HIT: Palette = [MAROON, RED, SALMON];
pub const PLATE_LIFE: Palette = [FOREST, GREEN, LEAF];
