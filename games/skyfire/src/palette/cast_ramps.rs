//! The hi-bit cast's ramps and inks: the enemies, pickups, icons and
//! screens of Skyfire's hi-bit look (`plans/claude/ui/skyfire-hibit-look.md`,
//! sections 3, 4 and 7). Most come from the shared ramps
//! (`sandbox_ui::pixel::ramp`); the ones only Skyfire needs live here,
//! under the same rules (8 steps, 15-bit, luminance rising strictly, dark
//! steps cooler, light steps warmer; a test pins them).
//!
//! Each sprite names its [`Inks`]: digits `0`-`7` take steps of the first
//! ramp, `a`-`h` the second, `p`-`w` the third.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::{CHROME, CRIMSON, GOLD, Inks, PLATE, QUICK, Ramp, TOXIC};

/// Skyfire's own ramps, by name (none yet: the cast draws with the
/// shared ramps so far).
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 0] = [];

/// A hit flash: every step of a sprite raised to the light end of the
/// near-white champion ramp, its shading kept. Not a ramp of its own (it
/// does not rise strictly): a swap for all three of a sprite's inks.
pub const FLASH: Ramp = [
    QUICK[4], QUICK[4], QUICK[5], QUICK[5], QUICK[6], QUICK[6], QUICK[7], QUICK[7],
];

/// A sprite's inks hit-flashed: all three ramps [`FLASH`].
pub const FLASHED: Inks = [FLASH, FLASH, FLASH];

/// An unused third ramp (a sprite of two ramps names one anyway).
const NONE: Ramp = CHROME;

/// Darts: crimson blades, a chrome canopy.
pub const DART: Inks = [CRIMSON, CHROME, NONE];

/// Sweepers: a toxic disc, a chrome dome.
pub const SWEEPER: Inks = [TOXIC, CHROME, NONE];

/// A marked enemy (it drops an item) wears gold for its first ramp.
pub fn marked(inks: Inks) -> Inks {
    [GOLD, inks[1], inks[2]]
}

/// An elite's rim, outside its keyline: a pale lavender steel.
pub const ELITE_RIM: Rgb = PLATE[6];

/// A plated heavy's rim along its underside, two fine pixels deep: a
/// cool light metal no plated kind wears.
pub const PLATE_RIM: Rgb = CHROME[6];
