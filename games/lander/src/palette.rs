//! Lander's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The craft's cabin: blue shadows, silver plates, white highlights.
pub const CABIN: Palette = [BLUE, SILVER, WHITE];
/// Its window.
pub const WINDOW: Palette = [NAVY, SKY, WHITE];
/// The descent stage in gold foil.
pub const STAGE: Palette = [UMBER, BROWN, GOLD];
/// Landing legs, and the same legs once a touch would land.
pub const LEGS: Palette = [GREY, GREY, SILVER];
pub const LEGS_READY: Palette = [FOREST, GREEN, LIME];
/// The engine flame.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// Dust kicked up by the engine near the ground.
pub const DUST: Palette = [GREY, SILVER, WHITE];
/// The planet over the horizon: oceans (dark side, body, lit cap) and
/// its land and clouds.
pub const EARTH: Palette = [NAVY, AZURE, SKY];
pub const LAND: Palette = [FOREST, GREEN, WHITE];
/// The far mountains: their lit rim and their body.
pub const FAR: Palette = [MIDNIGHT, NIGHT, STAR_FAR];
/// The ground: shadowed rock, rock, lit rim.
pub const ROCK: Palette = [NIGHT, GREY, SILVER];
/// Craters: shadowed bowl, far wall, lit far rim.
pub const CRATER: Palette = [NIGHT, GREY, SILVER];
/// A landing pad's plate.
pub const PAD: Palette = [GREY, SILVER, WHITE];
/// Beacon lamps: off, red and lit; green over the pad below.
pub const BEACON: Palette = [MAROON, RED, SALMON];
pub const BEACON_LIT: Palette = [FOREST, GREEN, LIME];
/// Hull pieces flying from a wreck.
pub const PIECES: [Rgb; 4] = [WHITE, SILVER, GOLD, BLUE];
/// Banner plates: a new level, a landing, a crash.
pub const PLATE_LEVEL: Palette = [SLATE, TEAL, MINT];
pub const PLATE_LANDED: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_CRASH: Palette = [MAROON, RED, SALMON];

/// The LANDER logo: icy letters graded white to azure from the top, a
/// navy outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, ICE, SKY, SKY, AZURE, AZURE],
    outline: NAVY,
    shadow: BLACK,
};
