//! Measurements on a drawn [`Canvas`](crate::Canvas), shared by a
//! game's tests and its evidence report (`plans/claude/collection-kit.md`,
//! section 2.1): colours on screen and off the master palette, the hard
//! retro look (render scale 1, no blends), mean luminance and flash
//! counts, and contrast of threats on the ground they cross.
//!
//! Checks return the misses as a `Vec<String>` (empty when all is well),
//! so a test is one `assert!(misses.is_empty(), "{misses:#?}")`.
//! Colour-blind previews and pairs live next door in
//! [`cvd`](super::cvd).

/// The most general flashes allowed in any one second (WCAG 2.3.1, three
/// flashes or below threshold). A safety rule: no game passes its own.
pub const FLASH_LIMIT: usize = 3;

/// A flash is a pair of opposing changes in mean relative luminance of
/// at least this much (WCAG 2.3.1's general flash threshold, 10 %).
pub const FLASH_DELTA: f32 = 0.1;

/// Steps in one second: a flash window (the games step at 60 Hz).
pub const STEPS_PER_SECOND: usize = 60;

/// Contrast a graphic must keep against what it stands on (WCAG 1.4.11,
/// 3:1): a threat's body or keyline on every ground tone.
pub const GRAPHICS: f32 = 3.0;

/// Contrast text must keep against its background (WCAG 1.4.3, 4.5:1).
pub const TEXT: f32 = 4.5;

/// Distinct colours the field may show on most screens (Skyfire's
/// budget; a game may pass its own number).
pub const FIELD_COLOURS: usize = 32;

/// The share of the screenshot set that must keep within
/// [`FIELD_COLOURS`].
pub const FIELD_SHARE: f32 = 0.9;

/// Distinct colours no screen's field may go over.
pub const FIELD_MAX: usize = 40;

#[cfg(test)]
mod tests;
