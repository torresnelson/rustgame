//! Retro8 effect palettes: explosions, debris, sparks, smoke, the
//! wreck's burn and the bomb's screen flash. Master colours only.
//!
//! Reserved: MAGENTA, ORCHID, LAVENDER and INDIGO are the enemy
//! bullets' (rule B4), so no effect wears them, and a pellet keeps its
//! own colours over every blast (`game::tests::retro8_fx`).
//!
//! The blasts' colours are the kit's `RETRO_FIRE` (`pixel::blast`),
//! which `fx::draw_sized` draws them in, so the two never part.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::blast::RETRO_FIRE;
use sandbox_ui::pixel::palette::*;

/// A blast's first frame and the white heart of its fireball: gold,
/// cream, white.
pub const FLASH: Palette = RETRO_FIRE.flash;
/// A fireball still swelling: scarlet rim, gold, cream (the medium and
/// large blasts' second frame).
pub const BLAST_HOT: Palette = RETRO_FIRE.hot;
/// A fireball at its widest and cooling: rust rim, scarlet, gold. Its
/// last embers too.
pub const BLAST_COOL: Palette = RETRO_FIRE.cool;
/// Smoke: night in the shade (lower right), gunmetal, grey where the
/// light falls (upper left). Dissolves by an ordered dither, never a
/// blend.
pub const SMOKE: Palette = RETRO_FIRE.smoke;
/// Debris thrown hot: rust, copper, gold.
pub const DEBRIS: Palette = RETRO_FIRE.debris;
/// Debris cooled, its second half: umber, rust, copper.
pub const DEBRIS_COOL: Palette = RETRO_FIRE.debris_cool;
/// A plated hit's sparks (steel): grey, silver, white.
pub const SPARK: Palette = [GREY, SILVER, WHITE];
/// A wreck's burning tongues: rust edge, scarlet body, and a light
/// that cycles through [`BURN_CYCLE`] (the era's palette cycling).
pub const BURN: Palette = [RUST, SCARLET, GOLD];
/// The light of a wreck's burn, one step every [`BURN_CYCLE_HOLD`]
/// steps: a 3-step loop, as the era's background palettes allowed.
pub const BURN_CYCLE: [Rgb; 3] = [GOLD, SAND, CREAM];
/// Steps each [`BURN_CYCLE`] colour holds.
pub const BURN_CYCLE_HOLD: u64 = 5;
/// A bomb's screen flash: white over the whole field, then sky
/// dithered a half, then azure dithered a quarter, over the sky.
pub const BOMB_FLASH: [Rgb; 3] = [WHITE, SKY, AZURE];

/// [`BURN`] with its light at step `steps` of the cycle.
pub fn burn(steps: u64) -> Palette {
    let light = BURN_CYCLE[((steps / BURN_CYCLE_HOLD) % 3) as usize];
    [BURN[0], BURN[1], light]
}
