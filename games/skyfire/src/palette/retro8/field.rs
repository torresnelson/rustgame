//! Retro8 field palettes: the ship, its flame and shield, the shots,
//! the enemy bullets and mines.
//!
//! Owner: F1 (field), `plans/claude/skyfire-retro8.md` phase 1. Every
//! colour is one of the 43 master colours. Roles:
//! - the player is cool: steel greys and silver with a blue trim, a sky
//!   canopy and a sky shield;
//! - the enemy pellet alone wears MAGENTA and ORCHID (rule B4: those
//!   and LAVENDER and INDIGO are kept for enemy bullets);
//! - the FAN's bolts are gold, the RAY's blue, the HOUND's silver.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::Family;

/// The fighter's hull layer: grey shade, silver plate, white lit edges.
pub const HULL: Palette = [GREY, SILVER, WHITE];
/// The fighter's trim layer: navy shadow and nozzles, blue wing plates,
/// a sky canopy and lit leading edges.
pub const TRIM: Palette = [NAVY, BLUE, SKY];
/// The engine flame: scarlet tail, gold body, white heart.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The flame over the QUICK line: gold tail, cream body (a palette swap
/// of [`FLAME`]: the tail's hue is the cue, and its value too).
pub const FLAME_QUICK: Palette = [GOLD, CREAM, WHITE];
/// An enemy pellet: magenta rim, orchid body, white core (rules B2 and
/// B4). The blitter's black keyline rings it.
pub const PELLET: Palette = [MAGENTA, ORCHID, WHITE];
/// A mine: rust shade, copper spikes, a white core that blinks (the
/// layer's metal: it is the layer's egg).
pub const MINE: Palette = [RUST, COPPER, WHITE];
/// The ship's shots: twin bolts, a white head, a gold body, a brown
/// tail. The FAN's, and every shot no gun family fired.
pub const BOLT: Palette = [BROWN, GOLD, WHITE];
/// The RAY's long bolts: a blue tail, a sky body, a white head, keyed
/// in black down their sides.
pub const RAY: Palette = [BLUE, SKY, WHITE];
/// The HOUND's darts: neutral silver.
pub const HOUND: Palette = [GREY, SILVER, WHITE];
/// The shield's ring and its shards: blue on the shaded side, sky, ice
/// on the lit arc.
pub const SHIELD: Palette = [BLUE, SKY, ICE];
/// The shield's glint, over the ring (its `c` only).
pub const GLINT: Palette = [BLUE, SKY, WHITE];
/// The respawn guard's rim outside the keyline, cycled one step every
/// `GUARD_HOLD` steps (palette cycling, no blend).
pub const GUARD: [Rgb; 4] = [BLUE, SKY, ICE, SKY];
/// The ship's drop shadow: black on every other field px.
pub const SHADOW: Rgb = BLACK;

/// The colours of a shot fired by `family` (`None`: not the gun's).
pub fn shot(family: Option<Family>) -> Palette {
    match family {
        Some(Family::Ray) => RAY,
        Some(Family::Hound) => HOUND,
        Some(Family::Fan) | None => BOLT,
    }
}
