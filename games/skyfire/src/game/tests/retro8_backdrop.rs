//! Tests of the backdrop and decks in the retro 8-bit look: the sky's
//! bands, stars, planet, nebula, the station tiles.
//!
//! Owner: F5, `plans/claude/skyfire-retro8.md` phase 1: the family's own
//! rules (`backdrop_stays_in_its_set`, lights square, 2 x 2 and steady)
//! go here; the registry rules every family shares are in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn scene_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::scene::ALL);
}
