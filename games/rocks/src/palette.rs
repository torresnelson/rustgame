//! Rocks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite and rock takes three of
//! them ([`Palette`]: dark, mid, light, plus clear), lit from the top left.

use rocks_core::Size;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::Blast;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The ship: blue hull, sky panels, white edges.
pub const SHIP: Palette = [BLUE, SKY, WHITE];
/// The thrust flame.
pub const FLAME: Palette = [SCARLET, GOLD, WHITE];
/// The ship's shots: a white core with sky arms.
pub const SHOT: Palette = [AZURE, SKY, WHITE];
/// The shield ring while a new ship cannot be hit.
pub const SHIELD: Palette = [NAVY, AZURE, ICE];
/// A far planet behind the belt, dim so it stays behind.
pub const PLANET: Palette = [DUSK, MIDNIGHT, INDIGO];

/// A rock's colours: big ones dusty brown, medium ones grey stone, small
/// ones rusty red, so each size reads at a glance.
pub fn rock(size: Size) -> Palette {
    match size {
        Size::Large => [UMBER, BROWN, SAND],
        Size::Medium => [SLATE, GREY, SILVER],
        Size::Small => [RUST, COPPER, SALMON],
    }
}

/// A rock going to dust: hot grit, then brown smoke.
pub const DUST: Blast = Blast {
    hot: [BROWN, SAND, CREAM],
    cool: [UMBER, BROWN, SAND],
    sparks: [CREAM, BROWN],
    pieces: 6,
};

/// The ROCKS logo: cream to copper from the top, an umber outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, BROWN, COPPER, COPPER],
    outline: UMBER,
    shadow: BLACK,
};

/// Banner plates: a wave in deep blue, an extra ship in green.
pub const PLATE_WAVE: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE_LIFE: Palette = [FOREST, GREEN, LEAF];
