//! Hi-bit art for round seventeen (`plans/claude/skyfire-round17.md`,
//! 5.2): the boss plate's NO-HIT lamp and armour pips, and the SURGE
//! warning's hazard band.
//!
//! Phase 0: placeholders of the right type, so the screens can be wired
//! before the art lands (track D draws them, track B places them).

// Phase 0 seam: nothing draws these until round seventeen's phase 1
// wires them into the boss plate and the surge warning; drop this then.
#![allow(dead_code)]

use sandbox_ui::pixel::fine::RampSprite;

/// A placeholder: a square of the first ramp's middle step.
#[rustfmt::skip]
const PLACEHOLDER: [&str; 4] = [
    "4444",
    "4444",
    "4444",
    "4444",
];

/// The same, dark: a lamp that is out.
#[rustfmt::skip]
const PLACEHOLDER_OUT: [&str; 4] = [
    "1111",
    "1111",
    "1111",
    "1111",
];

/// The NO-HIT lamp on the boss plate, lit or out.
pub fn no_hit_lamp(lit: bool) -> RampSprite<'static> {
    RampSprite::new(if lit { &PLACEHOLDER } else { &PLACEHOLDER_OUT })
}

/// One pip of the plate's armour gauge (`ARMOUR 14S`).
pub fn armour_pips() -> RampSprite<'static> {
    RampSprite::new(&PLACEHOLDER)
}

/// A tile of the SURGE warning's hazard band at the top edge.
pub fn surge_band() -> RampSprite<'static> {
    RampSprite::new(&PLACEHOLDER)
}
