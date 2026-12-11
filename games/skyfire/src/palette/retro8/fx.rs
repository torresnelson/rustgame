//! Retro8 effect palettes: explosions, sparks, smoke, screen flashes.
//!
//! Owner: F4 (effects), `plans/claude/skyfire-retro8.md` phase 1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;

/// An explosion's hot frames: white heart, gold and scarlet flames.
pub const BLAST_HOT: Palette = [SCARLET, GOLD, WHITE];
/// Its cooling frames: rust smoke.
pub const BLAST_COOL: Palette = [RUST, SCARLET, GOLD];
/// Its debris: gold for the first half, then scarlet.
pub const DEBRIS: [Rgb; 2] = [GOLD, SCARLET];
/// A plated hit's sparks: white, then silver and grey as they fade.
pub const SPARK: Palette = [GREY, SILVER, WHITE];
/// Smoke over a broken boss part: two greys, dithered.
pub const SMOKE: [Rgb; 2] = [GREY, DIM];
/// A bomb's screen flash: white, then sky, then azure.
pub const BOMB_FLASH: [Rgb; 3] = [WHITE, SKY, AZURE];
