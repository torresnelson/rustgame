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
use sandbox_ui::pixel::ramp::{
    BRONZE, CHROME, COPPER, CRIMSON, EMBER, GLASS, GOLD, Inks, PLATE, QUICK, Ramp, STEEL, TEAL,
    TOXIC,
};

/// Hunters: an acid lime, off the enemy bullets' magenta (rule B4) and
/// apart from the sweepers' green and the pickups' gold.
pub const VENOM: Ramp = [
    (24, 24, 33),
    (49, 57, 24),
    (90, 99, 16),
    (140, 148, 16),
    (181, 189, 24),
    (214, 222, 66),
    (231, 239, 132),
    (247, 247, 198),
];

/// Skyfire's own ramps, by name.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 1] = [("VENOM", VENOM)];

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

/// Hunters: venom prongs, an ember eye.
pub const HUNTER: Inks = [VENOM, EMBER, NONE];

/// Gunships: teal hull, chrome armour.
pub const GUNSHIP: Inks = [TEAL, CHROME, NONE];

/// Turrets: a bronze emplacement round an ember core.
pub const TURRET: Inks = [BRONZE, EMBER, NONE];

/// Freighters: bronze crates on a chrome frame.
pub const FREIGHTER: Inks = [BRONZE, CHROME, NONE];

/// Mine layers: copper, their mine bay ember.
pub const LAYER: Inks = [COPPER, EMBER, NONE];

/// Mines: copper spikes, an ember core.
pub const MINE: Inks = [COPPER, EMBER, NONE];

/// The escort drones: the fighter's steel, a glass eye.
pub const DRONE: Inks = [STEEL, GLASS, NONE];

/// The decoy: a gold ghost of the fighter.
pub const DECOY: Inks = [GOLD, CHROME, NONE];

/// A marked enemy (it drops an item) wears gold for its first ramp.
pub fn marked(inks: Inks) -> Inks {
    [GOLD, inks[1], inks[2]]
}

/// An elite's rim, outside its keyline: a pale lavender steel.
pub const ELITE_RIM: Rgb = PLATE[6];

/// A plated heavy's rim along its underside, two fine pixels deep: a
/// cool light metal no plated kind wears.
pub const PLATE_RIM: Rgb = CHROME[6];
