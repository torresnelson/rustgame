//! Retro8 screen art: the logo, banners and plates, panel fills and
//! frames, the boss plate, the hangar's wall, door and bays, the map's
//! art. In phase 0 the screens draw with the shared 8-bit widgets, the
//! logo from `palette::retro8::screens::LOGO`, and no sprites of their
//! own yet: F7 adds them here.
//!
//! Owner: F7 (screens, with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1. Palettes in `palette::retro8::screens`; drawn by
//! `game::draw::retro8::screens`.

use super::Entry;

/// The screens family's registry (empty until F7 draws its art).
pub const ALL: &[Entry] = &[];

/// Entries still holding a phase 0 script draft.
pub const DRAFTS: &[&str] = &[];
