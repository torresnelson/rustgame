//! Blast's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). A night quarry: dark gravel, cool granite,
//! warm sandstone, lantern light; the miners cool, the enemies toxic.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// Quarry gravel: seams, gravel, pebbles.
pub const FLOOR: Palette = [SPACE, DUSK, MIDNIGHT];
/// The wall round the grid and the pillars: cut granite.
pub const WALL: Palette = [BLACK, NIGHT, GREY];
pub const PILLAR: Palette = [NIGHT, GREY, SILVER];
/// Sandstone blocks, and a burst one glowing as it crumbles.
pub const BLOCK: Palette = [UMBER, BROWN, SAND];
pub const HOT_BLOCK: Palette = [RUST, COPPER, GOLD];
/// Squeeze boulders.
pub const STONE: Palette = [BLACK, GREY, SILVER];
/// The exit hatch shut, and open (pulsing between two).
pub const EXIT_SHUT: Palette = [BLACK, BROWN, GREY];
pub const EXIT_OPEN: Palette = [TEAL, GOLD, WHITE];
pub const EXIT_GLOW: Palette = [MINT, GOLD, WHITE];
/// A lantern-bomb's cage, its flame (hotter as the fuse runs out) and
/// the fizzing wick.
pub const CAGE: Palette = [BLACK, GREY, SILVER];
pub const GLOW: Palette = [MAROON, RED, GOLD];
pub const GLOW_HOT: Palette = [RED, GOLD, WHITE];
pub const SPARK: Palette = [SCARLET, GOLD, WHITE];
/// Flames, from fresh to dying.
pub const FLAME_HOT: Palette = [SCARLET, GOLD, WHITE];
pub const FLAME: Palette = [RUST, SCARLET, GOLD];
pub const FLAME_COOL: Palette = [MAROON, RUST, COPPER];
/// The miners' overalls: player 1 blue, player 2 lavender.
pub const MINER: [Palette; 2] = [[NAVY, AZURE, SKY], [INDIGO, LAVENDER, ICE]];
/// Their faces and helmets.
pub const HEAD: Palette = [RUST, SALMON, GOLD];
/// A caught miner, blackened.
pub const SOOT: Palette = [BLACK, GREY, SILVER];
/// Enemies.
pub const SLIME: Palette = [FOREST, GREEN, LIME];
pub const BAT: Palette = [PURPLE, MAGENTA, ORCHID];
pub const WISP: Palette = [SLATE, TEAL, MINT];
/// Pickups: a gold tablet with an icon.
pub const TABLET: Palette = [BROWN, GOLD, WHITE];
pub const ICON_BOMB: Palette = [BLACK, GREY, WHITE];
pub const ICON_RANGE: Palette = [MAROON, SCARLET, GOLD];
pub const ICON_SPEED: Palette = [NAVY, AZURE, SKY];
/// Banner plates: news, and warnings (with hazard stripes).
pub const PLATE: Palette = [UMBER, BROWN, SAND];
pub const WARNING: Palette = [MAROON, RED, GOLD];

/// The BLAST logo: white-hot at the top to scarlet below, a maroon
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, CREAM, GOLD, GOLD, SAND, COPPER, SCARLET],
    outline: MAROON,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 31] = [
    FLOOR,
    WALL,
    PILLAR,
    BLOCK,
    HOT_BLOCK,
    STONE,
    EXIT_SHUT,
    EXIT_OPEN,
    EXIT_GLOW,
    CAGE,
    GLOW,
    GLOW_HOT,
    SPARK,
    FLAME_HOT,
    FLAME,
    FLAME_COOL,
    MINER[0],
    MINER[1],
    HEAD,
    SOOT,
    SLIME,
    BAT,
    WISP,
    TABLET,
    ICON_BOMB,
    ICON_RANGE,
    ICON_SPEED,
    PLATE,
    WARNING,
    [LOGO.rows[0], LOGO.rows[2], LOGO.rows[6]],
    [LOGO.outline, LOGO.shadow, LOGO.rows[5]],
];
