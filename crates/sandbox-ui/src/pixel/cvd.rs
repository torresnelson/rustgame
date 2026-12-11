//! Colour-blind previews and checks: greyscale and the deutan, protan and
//! tritan maps of Machado, Oliveira and Fernandes (2009) at severity 1,
//! applied to stored values (a preview, not a measurement), and named
//! colour pairs that must stay apart in luminance under each map
//! (`plans/claude/collection-kit.md`, section 2.1).
//!
//! Phase 0 holds the threshold; phase 1 (agent K2) adds the maps and the
//! checks.

/// The luminance ratio two colours that must be told apart (friend and
/// foe, pickup and hazard) keep under every colour-blind map: Skyfire's
/// rim-versus-ground rule.
pub const CVD_APART: f32 = 1.5;

#[cfg(test)]
mod tests;
