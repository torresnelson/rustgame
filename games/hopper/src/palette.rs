//! Hopper's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The hopper: a dark green outline, leaf green body, lime highlights.
pub const HOPPER: Palette = [FOREST, LEAF, LIME];
/// Its eyes: pupils and whites.
pub const EYES: Palette = [BLACK, WHITE, WHITE];
/// The hedge along the top and its leaves.
pub const HEDGE: Palette = [BLACK, FOREST, GREEN];
/// A home slot in the hedge: deep water with a lily pad.
pub const SLOT: Palette = [SPACE, NAVY, BLUE];
/// The river: deep water, wave crests, glints.
pub const WATER: Palette = [NAVY, BLUE, SKY];
/// Logs: dark bark, bark, the cut ends.
pub const LOG: Palette = [UMBER, BROWN, SAND];
/// Lily pads, and the flowers on some of them.
pub const LILY: Palette = [FOREST, GREEN, LEAF];
pub const FLOWER: Palette = [PURPLE, ORCHID, WHITE];
/// The sandy banks.
pub const BANK: Palette = [BROWN, SAND, CREAM];
/// The road: dark specks, asphalt, light specks.
pub const ROAD: Palette = [BLACK, NIGHT, STAR_FAR];
/// Lane markings and kerbs.
pub const MARKING: Palette = [GREY, SILVER, WHITE];
/// Cars, one palette per road row from the top, and the truck.
pub const CARS: [Palette; 5] = [
    [MAROON, RED, SALMON],
    [UMBER, BROWN, GOLD],
    [SLATE, TEAL, MINT],
    [PURPLE, MAGENTA, ORCHID],
    [NAVY, AZURE, ICE],
];
/// Tyres, windows and headlights on every vehicle.
pub const GLASS: Palette = [BLACK, SKY, CREAM];
/// A splash in the river.
pub const SPLASH: Palette = [BLUE, SKY, WHITE];
/// A squashed hopper.
pub const SPLAT: Palette = [FOREST, GREEN, LIME];
/// Banner plates: good news, a lost hopper.
pub const PLATE: Palette = [FOREST, GREEN, LEAF];
pub const PLATE_LOST: Palette = [MAROON, RED, SALMON];

/// The HOPPER logo: letters graded white to green, a forest green
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, LIME, LIME, LEAF, LEAF, GREEN, GREEN],
    outline: FOREST,
    shadow: BLACK,
};
