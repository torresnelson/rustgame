//! The sand simulator's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each kind of thing a sub-palette of
//! three ([`Palette`]: dark, mid, light), lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The master `SAND` colour (the name `SAND` is the sub-palette here).
const GRAIN: Rgb = sandbox_ui::pixel::palette::SAND;

/// Sand grains, speckled in three tones.
pub const SAND: Palette = [BROWN, GRAIN, CREAM];
/// Water: the body, its dithered ripples and the lit surface.
pub const WATER: Palette = [BLUE, AZURE, SKY];
/// Glints running over the water's surface.
pub const GLINT: Rgb = ICE;
/// Stone: cracks and shadows, the rock, lit edges.
pub const STONE: Palette = [STAR_FAR, GREY, SILVER];
/// The empty sandbox: the dark back wall and its faint seams.
pub const BACK: Palette = [SPACE, DUSK, NIGHT];
/// The sandbox's metal frame: shadow, body, lit edge.
pub const FRAME: Palette = [STAR_FAR, GREY, SILVER];
/// The eraser icon: a pink rubber block.
pub const ERASER: Palette = [MAROON, SALMON, CREAM];
/// The water icon, outlined dark so it reads on the black buttons.
pub const DROP: Palette = [NAVY, AZURE, SKY];
/// The credit line on the title.
pub const CREDIT: Rgb = RED;
/// The tagline on the title.
pub const TAGLINE: Rgb = CREAM;

/// The title logo: sand tones from cream at the top to brown, with a
/// dark umber outline.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GRAIN, GRAIN, GOLD, BROWN, BROWN],
    outline: UMBER,
    shadow: BLACK,
};

/// Every sub-palette, for the palette test.
#[cfg(test)]
pub const ALL: [Palette; 8] = [
    SAND,
    WATER,
    STONE,
    BACK,
    FRAME,
    ERASER,
    DROP,
    [GLINT, CREDIT, TAGLINE],
];
