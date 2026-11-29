//! The pixel-art toolkit: what the games draw their 8-bit look with,
//! on the CPU [`Canvas`](crate::Canvas), always clipped to an area and in
//! single-colour runs (cheap in the browser).
//!
//! - [`palette`]: the master palette (NES-like named colours) and
//!   [`Palette`], a sprite's three colours plus clear, with
//!   [`palette::flash`] for hits.
//! - [`sprite`]: [`Sprite`] from rows of `.abc` letters, flips, scaling,
//!   [`frame`] for animation, and [`Sprite::check`] for tests.
//! - [`paint`]: clipped fills, rings, lit spheres, ordered [`Dither`]
//!   and dithered gradients, and a steady [`hash`] for placing things.
//! - [`stars`]: a seeded, flicker-free parallax [`Starfield`].
//! - [`blast`]: chunky five-frame explosions with debris.
//! - [`banner`]: banner bands opening from the middle and lit plates.
//! - [`text`]: a graded, outlined, shadowed title [`Logo`] and
//!   [`outlined`] text.
//! - [`shots`]: headless screenshots of any screen to PPM files.
//!
//! The style rules that go with it are in the `rustgame-pixel-art`
//! project skill (`.claude/skills/rustgame-pixel-art/SKILL.md`).

pub mod banner;
pub mod blast;
pub mod paint;
pub mod palette;
pub mod shots;
pub mod sprite;
pub mod stars;
pub mod text;

pub use blast::{Blast, Burst};
pub use paint::{Dither, dither, fill, gradient, hash, ring, sphere};
pub use palette::Palette;
pub use sprite::{Look, Sprite, frame};
pub use stars::{Drift, Layer, Starfield};
pub use text::{Logo, logo, outlined};
