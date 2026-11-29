//! Pinball's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left; the
//! printed playfield stays darker than anything the ball can touch.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The playfield, the plunger lane's floor, and the cabinet plastics
/// (apron and top corners) with their trim.
pub const PLAYFIELD: Rgb = MIDNIGHT;
pub const LANE_FLOOR: Rgb = SPACE;
pub const APRON: Palette = [BLACK, DEEP_VIOLET, INDIGO];
/// Printed art: the rings round the bumpers and the stars.
pub const PRINT: Palette = [DUSK, DEEP_VIOLET, STAR_FAR];
/// Chrome rails, the plunger and the ball.
pub const CHROME: Palette = [GREY, SILVER, WHITE];
/// Rubber posts and the flippers' rubber.
pub const RUBBER: Palette = [MAROON, RED, SALMON];
pub const BUMPER: Palette = [NAVY, BLUE, SKY];
pub const BUMPER_LIT: Palette = [BLUE, SKY, WHITE];
pub const SKIRT: Palette = [UMBER, BROWN, GOLD];
pub const SKIRT_LIT: Palette = [BROWN, GOLD, CREAM];
pub const SHUTTLE: Palette = [FOREST, GREEN, LIME];
pub const SHUTTLE_LIT: Palette = [GREEN, LIME, WHITE];
pub const SLING: Palette = [MAROON, RED, SALMON];
pub const SLING_LIT: Palette = [GOLD, CREAM, WHITE];
pub const TARGET: Palette = [RUST, COPPER, SAND];
/// Lamps and inserts: off, and lit in each one's colour.
pub const OFF: Palette = [BLACK, DUSK, DEEP_VIOLET];
pub const LAMP_OFF: Palette = [BLACK, UMBER, RUST];
pub const LAMP_LIT: Palette = [BROWN, GOLD, CREAM];
pub const MULTIPLIER_LIT: Palette = [PURPLE, MAGENTA, ORCHID];
pub const TARGET_LIT: Palette = [RUST, COPPER, SAND];
pub const SAVE_LIT: Palette = [FOREST, GREEN, LIME];
pub const CHASE: Palette = [NAVY, AZURE, SKY];

/// Banner plates: a bonus gold, targets copper, a saved ball green, a
/// new ball blue.
pub const PLATE_BONUS: Palette = [BROWN, GOLD, CREAM];
pub const PLATE_TARGETS: Palette = [RUST, COPPER, SAND];
pub const PLATE_SAVED: Palette = [FOREST, GREEN, LIME];
pub const PLATE_BALL: Palette = [NAVY, BLUE, SKY];

/// The PINBALL logo: neon pink to purple from the top, a deep violet
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ORCHID, ORCHID, MAGENTA, MAGENTA, PURPLE, PURPLE],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 26] = [
    [PLAYFIELD, LANE_FLOOR, PLAYFIELD],
    APRON,
    PRINT,
    CHROME,
    RUBBER,
    BUMPER,
    BUMPER_LIT,
    SKIRT,
    SKIRT_LIT,
    SHUTTLE,
    SHUTTLE_LIT,
    SLING,
    SLING_LIT,
    TARGET,
    OFF,
    LAMP_OFF,
    LAMP_LIT,
    MULTIPLIER_LIT,
    TARGET_LIT,
    SAVE_LIT,
    CHASE,
    PLATE_BONUS,
    PLATE_TARGETS,
    PLATE_SAVED,
    PLATE_BALL,
    [LOGO.outline, LOGO.shadow, LOGO.rows[6]],
];
