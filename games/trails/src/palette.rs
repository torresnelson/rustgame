//! Trails' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Player one rides cool blue, player two warm
//! amber; the floor is a dark circuit grid; everything is lit from the
//! top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// Each player's bike, its trail, the trail's hot end near the head, and
/// its boost flame: player one blue, player two amber.
pub const BIKE: [Palette; 2] = [[NAVY, AZURE, ICE], [RUST, COPPER, GOLD]];
pub const TRAIL: [Palette; 2] = [[NAVY, BLUE, SKY], [RUST, COPPER, SAND]];
pub const HOT: [Palette; 2] = [[BLUE, SKY, WHITE], [COPPER, GOLD, WHITE]];
pub const FLAME: [Palette; 2] = [[BLUE, SKY, WHITE], [SCARLET, GOLD, WHITE]];
/// A crashed rider's trail, gone dark.
pub const DEAD: Palette = [DUSK, NIGHT, DIM];
/// The canopy over each rider: dark glass with a white glint.
pub const CANOPY: Palette = [BLACK, MIDNIGHT, WHITE];

/// The floor: its base, the fine grid, the bold trace every fifth cell
/// and the pads where bold traces cross.
pub const FLOOR: Rgb = SPACE;
pub const GRID: Rgb = DUSK;
pub const TRACE: Rgb = MIDNIGHT;
pub const PAD: Palette = [DUSK, INDIGO, LAVENDER];

/// A round pip in a score box: won, and still to win.
pub const PIP_EMPTY: Palette = [DUSK, NIGHT, DIM];

/// Banner plates: a round about to start, and a round's result.
pub const PLATE_ROUND: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE: [Palette; 2] = [[NAVY, BLUE, SKY], [RUST, COPPER, GOLD]];
pub const PLATE_DRAW: Palette = [DUSK, NIGHT, DIM];

/// The TRAILS logo: ice to blue from the top, a navy outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, SKY, SKY, AZURE, BLUE, BLUE],
    outline: NAVY,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 16] = [
    BIKE[0],
    BIKE[1],
    TRAIL[0],
    TRAIL[1],
    HOT[0],
    HOT[1],
    FLAME[0],
    FLAME[1],
    DEAD,
    CANOPY,
    PAD,
    PIP_EMPTY,
    PLATE_ROUND,
    PLATE[0],
    PLATE[1],
    PLATE_DRAW,
];

/// Every single colour, for tests.
#[cfg(test)]
pub const COLOURS: [Rgb; 3] = [FLOOR, GRID, TRACE];
