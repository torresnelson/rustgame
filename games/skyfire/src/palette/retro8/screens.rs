//! Retro8 screen palettes: the logo, banners and plates, panel fills,
//! the hangar's signs, the boss plate and the map.
//!
//! Owner: F7 (screens, with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1. Every colour is one of the 43 master colours (decision 6):
//! the hi-bit ramps the shared screen code names are mapped onto these
//! by role in `game::draw::retro8::screens`.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Logo, Palette};

/// The logo's SKY: ice on top, sky blue, blue below the slit.
pub const SKY_WORD: Palette = [BLUE, SKY, ICE];
/// SKY's extrusion.
pub const SKY_DEPTH: Palette = [NAVY, NAVY, NAVY];
/// The logo's FIRE: cream on top, gold, copper below the slit.
pub const FIRE_WORD: Palette = [COPPER, GOLD, CREAM];
/// FIRE's extrusion.
pub const FIRE_DEPTH: Palette = [RUST, RUST, RUST];
/// The logo's sheen: a white bar that sweeps the letters now and then.
pub const SHEEN: Rgb = WHITE;

/// The font logo the art logo falls back to at a scale it is not drawn
/// for (not a multiple of 3): FIRE's grade, a maroon outline, a black
/// drop shadow (15d6c57).
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: MAROON,
    shadow: BLACK,
};

/// The band behind an item's name when it is taken.
pub const ITEM_BANNER: Palette = [MIDNIGHT, BROWN, GOLD];
/// A lit bay's sign plate and a panel's head: `[body, mid line, rim]`.
pub const SIGN_LIT: Palette = [NAVY, BLUE, SKY];
/// The bay with the keyboard's focus.
pub const SIGN_FOCUS: Palette = [BLUE, AZURE, ICE];
/// A shut bay's sign.
pub const SIGN_SHUT: Palette = [DUSK, NIGHT, STAR_FAR];

/// A banner's plate in master colours: two flat body bands (the upper
/// half and the lower, a dithered row between), the lit rim along its
/// top and over its foot, the mid line under the top rim, and the
/// hazard stripes of a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plate {
    pub top: Rgb,
    pub bottom: Rgb,
    pub rim: Rgb,
    pub mid: Rgb,
    pub stripes: Option<Rgb>,
}

/// News, sector titles, records: night steel, a silver rim. GOLD and
/// WHITE titles read on both bands (at least 6.4:1).
pub const PLATE_PLAIN: Plate = Plate {
    top: NIGHT,
    bottom: MIDNIGHT,
    rim: SILVER,
    mid: GUNMETAL,
    stripes: None,
};
/// An item's or a synergy's name: dark umber, the pods' gold rim.
pub const PLATE_ITEM: Plate = Plate {
    top: UMBER,
    bottom: EMBER,
    rim: GOLD,
    mid: BROWN,
    stripes: None,
};
/// WARNING and SURGE: rust under black hazard stripes, a sand rim
/// (never the bullets' magenta and orchid: rule B4).
pub const PLATE_WARNING: Plate = Plate {
    top: RUST,
    bottom: WINE,
    rim: SAND,
    mid: COPPER,
    stripes: Some(BLACK),
};

/// A champion tint's colours in words and marks, dark and light: the
/// tint's name is drawn in the light one.
pub fn tint_inks(tint: skyfire_core::Tint) -> (Rgb, Rgb) {
    match tint {
        skyfire_core::Tint::Ember => (SCARLET, SALMON),
        skyfire_core::Tint::Quick => (TEAL, ICE),
        skyfire_core::Tint::Gilt => (BROWN, GOLD),
    }
}

/// The lower glyph rows of a big white value (`draw::graded`): silver
/// under white, a metal value in two flat steps.
pub const VALUE_FOOT: Rgb = SILVER;

/// A panel's fill: two flat bands, the lighter one at the top, with a
/// 2 x 2 dithered seam (the raster-band trick, decision 4).
pub const PANEL: [Rgb; 2] = [MIDNIGHT, DUSK];
