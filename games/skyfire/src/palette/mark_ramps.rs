//! The inks of round sixteen's HUD and card marks
//! (`sprites::hibit_marks`, `plans/claude/skyfire-round16.md` 5.2).
//!
//! A fracture's sigil is a hot fault glowing through a dark plate, the
//! trait sigil's shape (`plans/claude/ui/skyfire-hibit-look.md`,
//! section 4: a glyph on a dark plate): the plate in boss-hull
//! [`PLATE`], the glyph and its rank pips in [`FAULT`], a molten
//! vermilion of its own, apart from the boons' GOLD. Never the enemy
//! bullets' ROSE or VIOLET (rule B4).
//!
//! The assist tag is the ship's calm [`STEEL`] alone: a light label
//! with a dark engraved letter, apart from both the fracture's hot fault
//! on a dark plate and the boons' GOLD.
//!
//! A synergy's sigil (phase 5) is a hexagon in [`LINK`], an aqua of its
//! own: a lit rim round a dark well, the glyph embossed in light steps.
//! No FAULT, GOLD or STEEL, and never ROSE or VIOLET.
//!
//! The SURGE warning's band is the WARNING plate's [`BRONZE`]: hazard
//! bronze on its own dark, kept at or under step 4.
//!
//! A champion's crown mark (`sprites::hibit_r17::CROWN`, round
//! seventeen) is drawn in its tint's own ramp ([`crown_inks`]); its
//! name is written in a saturated step of the tint ([`crown`]), one the
//! crown wears, so the word carries the crown's colour, not white.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::{BRONZE, EMBER, GILT, GOLD, Inks, PLATE, QUICK, Ramp, STEEL};
use skyfire_core::Tint;

/// A fracture's glow: dark rust to a white-hot salmon, warm as it
/// lightens, cool as it darkens (hue about 16 at step 4).
pub const FAULT: Ramp = [
    (41, 16, 24),
    (90, 24, 24),
    (148, 33, 24),
    (206, 57, 24),
    (239, 99, 49),
    (247, 140, 90),
    (247, 181, 140),
    (255, 222, 198),
];

/// A synergy's aqua: two halves joined, a cool blue-green apart from the
/// fault's vermilion, the boons' gold and the tag's steel (hue about 170
/// at step 4).
pub const LINK: Ramp = [
    (8, 24, 33),
    (16, 49, 57),
    (16, 90, 90),
    (24, 132, 123),
    (41, 181, 156),
    (99, 214, 189),
    (165, 239, 222),
    (222, 255, 247),
];

/// The marks' own ramps, by name.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 2] = [("FAULT", FAULT), ("LINK", LINK)];

/// A fracture sigil's inks: the plate (digits), the fault (`a`-`h`).
pub const FRACTURE: Inks = [PLATE, FAULT, FAULT];

/// The plate's steps: its body, its shaded rim (bottom and right) and
/// its lit rim (top and left).
#[cfg(test)]
pub const PLATE_BODY: usize = 1;
#[cfg(test)]
pub const PLATE_SHADE: usize = 4;
#[cfg(test)]
pub const PLATE_LIT: usize = 6;
/// The glyph's body step (`g`): what carries its shape.
#[cfg(test)]
pub const GLYPH_BODY: usize = 6;

/// The assist tag's inks: STEEL for every symbol.
pub const ASSIST: Inks = [STEEL, STEEL, STEEL];

/// The assist tag's steps: its face, its lit rim (top and upper point),
/// its shaded rim (lower point, bottom and right) and its engraved
/// letter.
#[cfg(test)]
pub const TAG_FACE: usize = 5;
#[cfg(test)]
pub const TAG_LIT: usize = 6;
#[cfg(test)]
pub const TAG_SHADE: usize = 3;
#[cfg(test)]
pub const TAG_LETTER: usize = 1;

/// A synergy sigil's inks: LINK for every symbol.
pub const SYNERGY: Inks = [LINK, LINK, LINK];

/// The synergy sigil's steps: its well (the hexagon's inside), its lit
/// rim (top and left), its shaded rim (right and below, and the glyph's
/// shadow), and the glyph's body, left edge and lit top.
#[cfg(test)]
pub const WELL: usize = 1;
#[cfg(test)]
pub const RIM_LIT: usize = 6;
#[cfg(test)]
pub const RIM_SHADE: usize = 3;
#[cfg(test)]
pub const GLYPH: usize = 5;
#[cfg(test)]
pub const GLYPH_TOP: usize = 7;

/// The boss plate's NO-HIT lamp (`sprites::hibit_r17`, round
/// seventeen): a boss-hull PLATE bezel (digits) round a GOLD lens
/// (`a`-`h`), the NO-HIT word's gold. Out, the lens is dark PLATE glass.
pub const NO_HIT_LAMP: Inks = [PLATE, GOLD, GOLD];

/// The lamp's steps: the lit lens's body and the dead lens's body.
#[cfg(test)]
pub const LENS_LIT: usize = 5;
#[cfg(test)]
pub const LENS_OUT: usize = 1;

/// The boss plate's armour pip (`sprites::hibit_r17`, round
/// seventeen): stacked lames of boss-hull PLATE alone.
pub const ARMOUR_PIP: Inks = [PLATE, PLATE, PLATE];

/// The SURGE warning's hazard band (`sprites::hibit_r17`, round
/// seventeen): the WARNING plate's BRONZE alone, its steps 0 to 4, so
/// the band says "warning" in the game's own words and never outshines
/// a bullet.
pub const SURGE_BAND: Inks = [BRONZE, BRONZE, BRONZE];

/// The band's steps: its strip's dark, the chevron's body and the lit
/// top rail (its lightest).
#[cfg(test)]
pub const BAND_DARK: usize = 0;
#[cfg(test)]
pub const BAND_CHEVRON: usize = 3;
#[cfg(test)]
pub const BAND_LIT: usize = 4;

/// A champion's crown, for a known tint: a dark step and the light step
/// its name is written in (the plate's and the DIVE card's), saturated
/// steps of the tint's own ramp that the crown art wears ([`crown_inks`]:
/// EMBER's lit faces, QUICK's and GILT's body), never its near-white
/// top, so QUICK's reads a cold blue, GILT's gold and EMBER's red.
pub fn crown(tint: Tint) -> (Rgb, Rgb) {
    match tint {
        Tint::Ember => (EMBER[3], EMBER[5]),
        Tint::Quick => (QUICK[1], QUICK[3]),
        Tint::Gilt => (GILT[2], GILT[3]),
    }
}

/// The champion crown's inks (`sprites::hibit_r17::CROWN`): the tint's
/// own ramp for every symbol, or the boss hull's PLATE before a tint is
/// known. The art is one for all tints; only the ramp changes.
pub fn crown_inks(tint: Option<Tint>) -> Inks {
    let ramp = match tint {
        Some(Tint::Ember) => EMBER,
        Some(Tint::Quick) => QUICK,
        Some(Tint::Gilt) => GILT,
        None => PLATE,
    };
    [ramp, ramp, ramp]
}

/// The crown's steps: the body (most of it), the points' lit faces and
/// the lit edges and rim.
#[cfg(test)]
pub const CROWN_BODY: usize = 3;
#[cfg(test)]
pub const CROWN_FACE: usize = 5;
#[cfg(test)]
pub const CROWN_LIT: usize = 6;
