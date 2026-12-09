//! The hi-bit field's inks (`plans/claude/ui/skyfire-hibit-look.md`):
//! the ramps the shots, the enemy bullets, the ship and the effects draw
//! with, each named for its role. A ramp sprite's digits take steps of
//! its first ramp, `a`-`h` of its second, `p`-`w` of its third
//! (`sandbox_ui::pixel::fine`).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Inks;
use sandbox_ui::pixel::ramp::{
    COPPER, FIRE as FIRE_RAMP, GLASS, GOLD, ROSE, Ramp, SKY, SMOKE, STEEL, VIOLET,
};

/// The fighter: a STEEL hull, a GLASS canopy, white glints.
pub const SHIP_INKS: Inks = [STEEL, GLASS, STEEL];
/// The engine flames, added as light: FIRE, or GOLD over the QUICK
/// line.
pub const FLAME_INKS: Inks = [FIRE_RAMP, FIRE_RAMP, FIRE_RAMP];
pub const FLAME_QUICK_INKS: Inks = [GOLD, GOLD, GOLD];
/// The shield bubble: a GLASS tint over the ship, a rim of added light.
pub const SHIELD_TINT: Rgb = GLASS[3];
pub const SHIELD_RIM: Rgb = GLASS[5];

/// An enemy pellet: a ROSE rim and body round a white core, the only
/// sprite in ROSE's light steps (rule B4). (VIOLET is the orbs', which
/// no rule fires yet.)
pub const PELLET_INKS: Inks = [ROSE, VIOLET, ROSE];
/// A mine: a COPPER spiked ball round a blinking white core.
pub const MINE_INKS: Inks = [COPPER, COPPER, COPPER];
/// The HOUND's darts: neutral STEEL chevrons.
pub const HOUND_INKS: Inks = [STEEL, STEEL, STEEL];

/// A player bolt's ramp by gun: the FAN (and every shot no gun fired)
/// GOLD, the RAY GLASS (cool reads "passes through"). Never ROSE or
/// VIOLET (rule B4).
pub const BOLT_RAMP: Ramp = GOLD;
pub const RAY_RAMP: Ramp = GLASS;

/// Whether `color` is one of the ROSE and VIOLET steps only enemy
/// bullets may wear (rule B4).
#[cfg(test)]
pub fn bullet_only(color: Rgb) -> bool {
    ROSE[4..].contains(&color) || VIOLET[4..].contains(&color)
}

/// The sky's row gradient, top to bottom: SKY steps 3 to 0, the
/// backdrop's ceiling for the sky (rule 3.5).
pub const SKY_ROWS: [Rgb; 4] = [SKY[3], SKY[2], SKY[1], SKY[0]];

/// The brightest a backdrop pixel may be, lights apart: DECK step 4.
#[cfg(test)]
pub const BACKDROP_CEILING: Rgb = sandbox_ui::pixel::ramp::DECK[4];

/// Explosions: the FIRE ramp's steps by heat, SMOKE as they cool.
pub const FIRE: Ramp = FIRE_RAMP;
pub const SMOKE_RAMP: Ramp = SMOKE;
