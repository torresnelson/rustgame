//! Tests of the cast in the retro 8-bit look: the enemies, the escort
//! and decoy, the pods, letters and scrap, the elite and plate marks.
//!
//! Owner: F2, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (threats 3:1 on every deck tone, kinds apart in greyscale) go
//! here; the registry rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn cast_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::cast::ALL);
}
