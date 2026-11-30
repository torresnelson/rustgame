//! Burrow's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]), lit from the top left. Soil darkens and cools
//! with depth; the mole is cool violet under a gold helmet, the beetles
//! warm red (walkers) or toxic magenta (diggers), crystals sea green.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Blast, Logo};

pub use sandbox_ui::pixel::Palette;

/// The soil's layers from the surface down: sandy topsoil, orange clay,
/// red earth and deep violet rock.
pub const SOIL: [Palette; 4] = [
    [UMBER, BROWN, SAND],
    [RUST, COPPER, SAND],
    [UMBER, RUST, COPPER],
    [DEEP_VIOLET, NIGHT, STAR_FAR],
];
/// Inside a tunnel.
pub const TUNNEL: Rgb = BLACK;
/// Grass on the surface.
pub const GRASS: Palette = [FOREST, GREEN, LEAF];
/// The night sky over the field, top to bottom.
pub const NIGHT_SKY: [Rgb; 3] = [SPACE, DUSK, MIDNIGHT];
/// The frame round the field: bedrock.
pub const ROCK: Palette = [BLACK, GREY, SILVER];
/// The mole: fur, helmet with its lamp, snout and paws.
pub const MOLE: Palette = [INDIGO, LAVENDER, ICE];
pub const HELMET: Palette = [UMBER, GOLD, WHITE];
pub const SNOUT: Palette = [BLACK, SALMON, CREAM];
/// Beetles: walkers and diggers, their eyes and a digger's pincers.
pub const WALKER: Palette = [MAROON, RED, SALMON];
pub const DIGGER: Palette = [PURPLE, MAGENTA, ORCHID];
pub const EYE: Palette = [BLACK, WHITE, WHITE];
pub const PINCERS: Palette = [GREY, SILVER, WHITE];
pub const BOULDER: Palette = [BLACK, GREY, SILVER];
pub const CRYSTAL: Palette = [TEAL, MINT, WHITE];
pub const GOLD_PILE: Palette = [BROWN, GOLD, WHITE];
/// The lamp's bolt.
pub const SHOT: Palette = [AZURE, SKY, WHITE];
/// The den's timber frame round its dark hole.
pub const DEN: Palette = [BLACK, UMBER, BROWN];
/// A life in the HUD.
pub const ICON: Palette = [INDIGO, GOLD, LAVENDER];
/// Banner plates.
pub const PLATE: Palette = [UMBER, BROWN, SAND];

/// A beetle bursting.
pub const POP: Blast = sandbox_ui::pixel::blast::FIRE;
/// The mole caught.
pub const CAUGHT: Blast = Blast {
    hot: [NAVY, SKY, WHITE],
    cool: [INDIGO, LAVENDER, ICE],
    sparks: [SKY, LAVENDER],
    pieces: 6,
};
/// A boulder breaking into gold.
pub const RUBBLE: Blast = Blast {
    hot: [UMBER, GOLD, CREAM],
    cool: [UMBER, BROWN, SAND],
    sparks: [GOLD, BROWN],
    pieces: 6,
};

/// The BURROW logo: cream to rust from the top like lit earth, a deep
/// violet outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SAND, SAND, COPPER, COPPER, RUST, RUST],
    outline: DEEP_VIOLET,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = SOIL.to_vec();
    all.extend([
        GRASS, ROCK, MOLE, HELMET, SNOUT, WALKER, DIGGER, EYE, PINCERS, BOULDER, CRYSTAL,
        GOLD_PILE, SHOT, DEN, ICON, PLATE, NIGHT_SKY,
    ]);
    for blast in [POP, CAUGHT, RUBBLE] {
        all.extend([blast.hot, blast.cool]);
    }
    all
}
