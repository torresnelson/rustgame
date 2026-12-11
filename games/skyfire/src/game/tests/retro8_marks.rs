//! Tests of the marks and icons in the retro 8-bit look: item and HUD
//! icons, nodes, hangar icons, sigils, the lamp, crown, pips and the
//! SURGE band.
//!
//! Owner: F6, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (sigil budget, readable at scale 1) go here; the registry
//! rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn marks_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::marks::ALL);
}
