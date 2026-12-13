//! Runner's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite layer takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left,
//! shadows leaning blue or purple and lights leaning yellow.
//!
//! A clear morning in the mountains, painted by depth: the far range is
//! pale haze barely off the sky, the middle range lavender and blue with
//! snow, the hills green, and the play layer (the ground, the stones,
//! the flyers and the robot, keyed in black) carries the darkest darks
//! and the most contrast. The robot is the one deep blue thing on the
//! field, so it reads apart from every hazard and ground in plain grey.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::blast::BlastTones;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The sky, top to horizon: blue fading to pale haze low down, behind
/// the middle range (the seam dithered, screen-fixed).
pub const SKY_BANDS: [Rgb; 5] = [SKY, SKY, SKY, SKY, ICE];
/// Clouds: shaded underside, body.
pub const CLOUD: Palette = [ICE, WHITE, WHITE];
/// The far range, a hazy silhouette: a checker of the sky and the
/// haze, with snow on its sunlit faces near the peaks, barely off the
/// sky.
pub const FAR_RANGE: Palette = [SKY, ICE, WHITE];
/// The middle range: lavender faces in shade, pale faces in the sun,
/// snow.
pub const MID_RANGE: Palette = [LAVENDER, ICE, WHITE];
/// The hills: a darker dither at their feet, grass, a sunlit rim.
pub const HILL: Palette = [GREEN, LEAF, LIME];
/// The ground's grass edge: roots in shade, blades, sunlit tips.
pub const GRASS: Palette = [FOREST, GREEN, LIME];
/// The soil under it: dark earth, clods, pebbles.
pub const SOIL: Palette = [EMBER, UMBER, BROWN];
/// The robot's shell: navy shade, blue plates, sky-blue sunlit edges.
pub const ROBOT: Palette = [NAVY, BLUE, SKY];
/// Its glass: the visor's rim, the glass, the glint (and the antenna
/// bulb and chest light).
pub const GLASS: Palette = [TEAL, MINT, WHITE];
/// Stone blocks: gunmetal joints and shade, pale stone, a warm sunlit
/// edge.
pub const STONE: Palette = [GUNMETAL, SILVER, CREAM];
/// The flyers: purple wings in shade, orchid body, cream sunlit edges.
pub const FLYER: Palette = [PURPLE, ORCHID, CREAM];
/// A flyer's eye and fang.
pub const FLYER_EYE: Palette = [MAROON, WHITE, WHITE];
/// Gems: rubies, maroon shade, red, salmon; a white glint over them
/// (red, not gold: gold sits too near the pale stone and the orchid
/// flyers under tritanopia).
pub const GEM: Palette = [MAROON, RED, SALMON];
pub const GLINT: Palette = [CREAM, WHITE, WHITE];
/// Dust kicked up on landing.
pub const DUST: Palette = [BRONZE, SAND, CREAM];
/// Banner plates.
pub const PLATE: Palette = [NAVY, AZURE, ICE];
/// The sparks of a gem picked up.
pub const GEM_SPARKS: Palette = [SALMON, CREAM, WHITE];

/// A crash into a stone or a flyer: a white star, a gold flare cooling
/// to copper, grey smoke, debris of the robot's blue shell.
pub const KNOCK: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [COPPER, GOLD, CREAM],
    cool: [RUST, COPPER, GOLD],
    smoke: [GUNMETAL, SILVER, WHITE],
    debris: [NAVY, BLUE, SKY],
    debris_cool: [NAVY, GUNMETAL, SILVER],
};
/// The crash's screen flash: white, then ice, then sky (gated by
/// `juice::FlashGate`).
pub const FLASH: [Rgb; 3] = [WHITE, ICE, SKY];

/// Every tone the stones and flyers are seen against: the sky, the
/// ranges, the hills and the grass.
#[cfg(test)]
pub const GROUNDS: [Rgb; 9] = [SKY, ICE, WHITE, LAVENDER, GREEN, LEAF, LIME, FOREST, UMBER];

/// The RUNNER logo: letters graded cream to scarlet, a rust outline, a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SAND, SAND, COPPER, COPPER, SCARLET, SCARLET],
    outline: RUST,
    shadow: BLACK,
};

/// A pair the player must tell apart in plain grey: names and colours.
#[cfg(test)]
pub type GreyPair = (&'static str, Rgb, &'static str, Rgb);

/// The robot's blue plates against everything that ends a run and
/// everything it runs and jumps across, for `cvd::check_grey_pairs`
/// (1.5:1 in plain grey): a stone's face and a flyer's body (the two
/// things to dodge), the pit of a gap and its earth walls (where a
/// fall goes), and as grounds the sky bands, the far and middle ranges'
/// faces and snow, the hills, the grass and the clouds it jumps across.
#[cfg(test)]
pub fn grey_pairs() -> Vec<GreyPair> {
    let robot = ROBOT[1];
    vec![
        ("robot", robot, "stone", STONE[1]),
        ("robot", robot, "stone lit", STONE[2]),
        ("robot", robot, "flyer", FLYER[1]),
        ("robot", robot, "flyer lit", FLYER[2]),
        ("robot", robot, "gap", BLACK),
        ("robot", robot, "soil", SOIL[1]),
        ("robot", robot, "sky", SKY_BANDS[0]),
        ("robot", robot, "haze", SKY_BANDS[4]),
        ("robot", robot, "cloud", CLOUD[1]),
        ("robot", robot, "far range lit", FAR_RANGE[2]),
        ("robot", robot, "range shade", MID_RANGE[0]),
        ("robot", robot, "range lit", MID_RANGE[1]),
        ("robot", robot, "hill foot", HILL[0]),
        ("robot", robot, "hill", HILL[1]),
        ("robot", robot, "hill rim", HILL[2]),
        ("robot", robot, "grass", GRASS[1]),
    ]
}
