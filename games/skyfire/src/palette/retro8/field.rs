//! Retro8 field palettes: the ship, its flame and shield, the shots,
//! the enemy bullets and mines.
//!
//! Owner: F1 (field), `plans/claude/skyfire-retro8.md` phase 1.

use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::Family;

/// The fighter: cool blue and silver, white lit edges.
pub const SHIP: Palette = [BLUE, SILVER, WHITE];
/// The engine flame.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The flame over the QUICK line: gold.
pub const FLAME_QUICK: Palette = [GOLD, CREAM, WHITE];
/// An enemy pellet: red rim, salmon body, white core (the 15d6c57
/// pellet; rule B2 and B4 ask F1 for the reserved MAGENTA, ORCHID set).
pub const PELLET: Palette = [RED, SALMON, WHITE];
/// A mine: dark red spikes, a white core that blinks.
pub const MINE: Palette = [MAROON, SCARLET, WHITE];
/// The ship's shots: twin bolts, gold edges round a white core. The
/// FAN's, and every shot no gun family fired.
pub const BOLT: Palette = [SAND, GOLD, WHITE];
/// The RAY's long bolts: a blue tail, a sky body, a white tip.
pub const RAY: Palette = [BLUE, SKY, WHITE];
/// The HOUND's darts: neutral silver.
pub const HOUND: Palette = [GREY, SILVER, WHITE];
/// The shield ring and its shards.
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
/// The respawn guard's ring, on its beat: ice, then sky.
pub const GUARD: [sandbox_ui::Rgb; 2] = [ICE, SKY];

/// The colours of a shot fired by `family` (`None`: not the gun's).
pub fn shot(family: Option<Family>) -> Palette {
    match family {
        Some(Family::Ray) => RAY,
        Some(Family::Hound) => HOUND,
        Some(Family::Fan) | None => BOLT,
    }
}
