//! Runner's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A bright morning: a blue sky, blue mountains, green hills.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sky, top to horizon.
pub const SKY_BANDS: [Rgb; 3] = [AZURE, SKY, ICE];
/// Clouds: shaded underside, body.
pub const CLOUD: Palette = [ICE, WHITE, WHITE];
/// Far mountains: shaded faces, lit faces, snow.
pub const MOUNTAIN: Palette = [AZURE, SKY, WHITE];
/// Near hills: bushes in shade, grass, lit rim.
pub const HILL: Palette = [FOREST, GREEN, LEAF];
/// The ground's grass edge.
pub const GRASS: Palette = [FOREST, GREEN, LEAF];
/// The soil under it: dark earth, clods, pebbles.
pub const SOIL: Palette = [UMBER, BROWN, SAND];
/// The robot: navy outline, silver plates, white highlights.
pub const ROBOT: Palette = [NAVY, SILVER, WHITE];
/// Its eye on the visor.
pub const EYE: Palette = [AZURE, SKY, WHITE];
/// Stone blocks.
pub const STONE: Palette = [SLATE, GREY, SILVER];
/// The flyers: violet bat wings.
pub const FLYER: Palette = [PURPLE, MAGENTA, ORCHID];
/// Gems: gold with a white glint.
pub const GEM: Palette = [BROWN, GOLD, WHITE];
/// The sparkle round a gem.
pub const SPARKLE: Palette = [GOLD, CREAM, WHITE];
/// Banner plates.
pub const PLATE: Palette = [NAVY, AZURE, ICE];

/// The RUNNER logo: letters graded cream to scarlet, a rust outline, a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SAND, SAND, COPPER, COPPER, SCARLET, SCARLET],
    outline: RUST,
    shadow: BLACK,
};
