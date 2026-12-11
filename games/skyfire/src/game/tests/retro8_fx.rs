//! Tests of the effects in the retro 8-bit look: explosions, debris,
//! sparks, smoke, screen flashes.
//!
//! Owner: F4, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (no blends, flash rate, bullets readable over every blast
//! frame) go here; the registry rules every family shares are in
//! `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn fx_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::fx::ALL);
}
