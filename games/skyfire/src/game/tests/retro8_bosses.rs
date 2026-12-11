//! Tests of the bosses in the retro 8-bit look: hulls as tiles, parts in
//! their states, cracks, shards, crests, the wreck.
//!
//! Owner: F3, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (readable states at least 3 art px, tints as palette swaps,
//! hit flash at most 3 a second) go here; the registry rules every
//! family shares (`bosses_are_tiles` among them) are in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn bosses_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::bosses::ALL);
}
