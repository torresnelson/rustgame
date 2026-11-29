//! Arena's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A dark slab floor in a ring of warm brick walls.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The floor slabs: cracks, slab, worn highlights.
pub const FLOOR: Palette = [SPACE, DUSK, MIDNIGHT];
/// Brick faces of the walls and pillars: mortar, brick, lit edges.
pub const BRICK: Palette = [UMBER, RUST, COPPER];
/// The tops of walls and pillars, seen from above.
pub const CAP: Palette = [RUST, COPPER, SAND];
/// A gate's frame, and its glow while something is coming through.
pub const GATE: Palette = [BLACK, GREY, SILVER];
pub const GLOW: Palette = [MAROON, RED, GOLD];
/// The robot: navy outline, silver plates, white highlights.
pub const ROBOT: Palette = [NAVY, SILVER, WHITE];
/// Its visor.
pub const VISOR: Palette = [NAVY, SKY, WHITE];
/// Its gun.
pub const GUN: Palette = [BLACK, GREY, SILVER];
/// The flash at the muzzle, and the robot's bolts.
pub const MUZZLE: Palette = [SCARLET, GOLD, WHITE];
pub const BOLT: Palette = [SAND, GOLD, WHITE];
/// Enemies, by kind.
pub const SLIME: Palette = [FOREST, GREEN, LIME];
pub const DRONE: Palette = [NAVY, AZURE, SKY];
pub const BLOB: Palette = [PURPLE, MAGENTA, ORCHID];
pub const TURRET: Palette = [RUST, SCARLET, SAND];
pub const BRUTE: Palette = [BLACK, GREY, SILVER];
/// The brute's glowing core.
pub const CORE: Palette = [MAROON, RED, SALMON];
/// Eyes on the slimes and blobs.
pub const EYES: Palette = [BLACK, WHITE, WHITE];
/// Turret shots: round, pulsing, white hot in the middle.
pub const PELLET: Palette = [RED, ORCHID, WHITE];
/// Pickups: rapid fire, triple shot, an extra life.
pub const RAPID: Palette = [NAVY, SKY, WHITE];
pub const TRIPLE: Palette = [BROWN, GOLD, WHITE];
pub const LIFE: Palette = [MAROON, RED, WHITE];
/// Banner plates.
pub const PLATE: Palette = [SLATE, TEAL, MINT];

/// The ARENA logo: letters graded cream to red, a deep violet outline
/// and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SALMON, SALMON, SCARLET, SCARLET, RED, RED],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};
