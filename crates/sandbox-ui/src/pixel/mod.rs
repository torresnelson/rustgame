//! The pixel-art toolkit: what the games draw their 8-bit look with,
//! on the CPU [`Canvas`](crate::Canvas), always clipped to an area and in
//! single-colour runs (cheap in the browser).
//!
//! - [`palette`]: the master palette (NES-like named colours) and
//!   [`Palette`], a sprite's three colours plus clear, with
//!   [`palette::flash`] for hits.
//! - [`sprite`]: [`Sprite`] from rows of `.abc` letters, flips, scaling,
//!   [`frame`] for animation, and [`Sprite::check`] for tests;
//!   [`Layers`], a stack of such sprites drawn as one actor (one
//!   keyline round them all, flipped and flashed together).
//! - [`paint`]: clipped fills, rings, lit spheres, ordered [`Dither`]
//!   and dithered gradients, and a steady [`hash`] for placing things.
//! - [`stars`]: a seeded, flicker-free parallax [`Starfield`].
//! - [`blast`]: chunky five-frame explosions with debris.
//! - [`banner`]: banner bands opening from the middle and lit plates.
//! - [`text`]: a graded, outlined, shadowed title [`Logo`] and
//!   [`outlined`] text.
//! - [`shots`]: headless screenshots of any screen to PPM files.
//!
//! The collection kit (`plans/claude/collection-kit.md`) adds what every
//! game's checks and evidence share:
//!
//! - [`registry`]: a game's art as one list of [`registry::Art`] with
//!   layer and colour [`registry::Budget`]s, and the checks over it.
//! - [`measure`]: colours, flashes and contrast measured on a canvas.
//! - [`cvd`]: colour-blind previews and pairs that must stay apart.
//! - [`sheet`]: preview sheets of the art and frame strips.
//! - [`evidence`]: a game's screenshots, sheets and measurements as one
//!   report.
//!
//! The hi-bit look (Skyfire, on a canvas at render scale 2) adds:
//!
//! - [`ramp`]: named 15-bit palette ramps of eight steps.
//! - [`fine`]: art on the fine grid: [`RampSprite`] (up to 15 ramp
//!   colours plus clear, keylined by the blitter) and generated
//!   [`Frame`]s, placed at half-logical-pixel positions.
//! - [`rotate`]: RotSprite-style pre-rotated frames, made at start-up.
//! - [`paint::add`], [`paint::mix`] (four levels) and
//!   [`paint::row_gradient`].
//!
//! The style rules that go with it are in the `rustgame-pixel-art`
//! project skill (`.claude/skills/rustgame-pixel-art/SKILL.md`).

pub mod banner;
pub mod blast;
pub mod cvd;
pub mod evidence;
pub mod fine;
pub mod measure;
pub mod paint;
pub mod palette;
pub mod ramp;
pub mod registry;
pub mod rotate;
pub mod sheet;
pub mod shots;
pub mod sprite;
pub mod stars;
pub mod text;

pub use crate::canvas::{Blend, Level};
pub use blast::{Blast, Burst};
pub use fine::{Art, Frame, RampSprite};
pub use paint::{
    Dither, add, dither, dither_at, fill, gradient, hash, mix, ring, row_gradient, sphere,
};
pub use palette::Palette;
pub use ramp::{Inks, Ramp};
pub use rotate::Rotations;
pub use sprite::{Layers, Look, Sprite, SpriteLayer, beat, frame};
pub use stars::{Drift, Layer, Starfield};
pub use text::{Logo, logo, outlined};
