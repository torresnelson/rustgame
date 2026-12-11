//! Sizes on a phone: how big a canvas's text and touch targets come out
//! in CSS px on a [`PHONE`] held the layout's way, and the floors the
//! collection holds them to (`plans/claude/collection-kit.md`, section
//! 2.2; decisions 5 (a) and 6 (a)).
//!
//! Phase 0 lands the floors; phase 1 (agent K4) adds `css_per_px`,
//! `cap_css`, `target_css` and `check_targets`.

/// The phone the sizes are measured on, in CSS px (width, height): a
/// common 6.1 inch phone held upright.
pub const PHONE: (f32, f32) = (390.0, 844.0);

/// The smallest capital letter any line may show, in CSS px (decision
/// 5 (a)).
pub const CAP_FLOOR_CSS: f32 = 8.0;

/// The capital height text aims for where it fits, in CSS px (what
/// Skyfire's upright layout shows at scale 1).
pub const CAP_TARGET_CSS: f32 = 10.7;

/// The font scale of play-critical values (score, lives, timer) and of
/// decision text (start, restart and choice prompts; score and best on
/// the game over panel), whatever the canvas (decision 5 (a)).
pub const CRITICAL_SCALE: i32 = 2;

/// The smallest secondary button (sound, pause, menu items), in CSS px:
/// WCAG 2.5.8 (decision 6 (a)).
pub const TARGET_FLOOR_CSS: f32 = 24.0;

/// The smallest play control (pads, fire, flap, start), in CSS px:
/// WCAG 2.5.5 and Apple's guideline (decision 6 (a)).
pub const TARGET_CSS: f32 = 44.0;

#[cfg(test)]
mod tests;
