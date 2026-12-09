//! The hi-bit field's inks (`plans/claude/ui/skyfire-hibit-look.md`):
//! the ramps the shots, the enemy bullets, the ship and the effects draw
//! with, each named for its role. A ramp sprite's digits take steps of
//! its first ramp, `a`-`h` of its second, `p`-`w` of its third
//! (`sandbox_ui::pixel::fine`).

use sandbox_ui::pixel::Inks;
use sandbox_ui::pixel::ramp::{COPPER, GLASS, GOLD, ROSE, Ramp, STEEL, VIOLET};

#[cfg(test)]
use sandbox_ui::Rgb;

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
