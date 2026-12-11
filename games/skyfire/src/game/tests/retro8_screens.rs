//! Tests of the screens in the retro 8-bit look: the logo, banners and
//! plates, panels, the hangar, the map, the text that stands for 1.5x.
//!
//! Owner: F7 (with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1: the family's own rules (every screen in both layouts, text
//! sizes in CSS px) go here; the registry rules every family shares are
//! in `retro8.rs`.

use super::retro8::family_draws;

#[test]
fn screens_entries_draw_in_their_boxes() {
    family_draws(crate::sprites::retro8::screens::ALL);
}
