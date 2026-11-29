//! Lights' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each a [`Palette`] of dark, mid and
//! light: glass lamps set in a riveted steel panel, warm gold when lit.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// A lit lamp's glass.
pub const LIT: Palette = [BROWN, GOLD, CREAM];
/// A lamp switched on a moment ago: brighter still.
pub const FLARE: Palette = [GOLD, CREAM, WHITE];
/// An unlit lamp's dark glass.
pub const UNLIT: Palette = [BLACK, MIDNIGHT, NIGHT];
/// A lamp switched off a moment ago: a cooling ember.
pub const EMBER: Palette = [UMBER, RUST, COPPER];
/// The steel panel and lamp sockets.
pub const STEEL: Palette = [SLATE, GREY, SILVER];
/// Rivets on the panel.
pub const RIVET: Palette = [BLACK, SILVER, WHITE];
/// The perforated grille behind everything.
pub const GRILLE: Palette = [BLACK, SPACE, NIGHT];
/// The keyboard cursor round a lamp.
pub const CURSOR: Palette = [FOREST, GREEN, LIME];

/// The LIGHTS logo: white-hot at the top cooling to brown, an umber
/// outline.
pub const LOGO: Logo = Logo {
    rows: [WHITE, CREAM, CREAM, GOLD, GOLD, BROWN, BROWN],
    outline: UMBER,
    shadow: BLACK,
};

/// Every palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    vec![LIT, FLARE, UNLIT, EMBER, STEEL, RIVET, GRILLE, CURSOR]
}
