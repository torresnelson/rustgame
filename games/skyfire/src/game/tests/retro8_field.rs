//! Tests of the field in the retro 8-bit look: the ship, its flame and
//! shield, the shots, the bullets and mines.
//!
//! Owner: F1, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (bullets' keyline or core 4.5:1 on every backdrop and blast
//! colour, reserved hues, colour-blind distance, blink rate) go here;
//! the registry rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn field_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::field::ALL);
}
