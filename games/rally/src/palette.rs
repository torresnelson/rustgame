//! Rally's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! The player's car is red, plain traffic teal, trucks brown, lane
//! changers violet, racers toxic green, fuel cans gold.

use rally_core::Theme;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The little rally car: rust shade, scarlet body, salmon highlights.
pub const CAR: Palette = [RUST, SCARLET, SALMON];
/// Tyres, glass and its glint, on every car.
pub const GLASS: Palette = [BLACK, AZURE, ICE];
/// Plain traffic.
pub const SEDAN: Palette = [SLATE, TEAL, MINT];
/// Trucks: a wooden cargo box.
pub const TRUCK: Palette = [UMBER, BROWN, SAND];
/// Lane changers.
pub const CHANGER: Palette = [PURPLE, MAGENTA, ORCHID];
/// Racers from behind.
pub const RACER: Palette = [FOREST, GREEN, LIME];
/// Traffic in the dark, outside the headlights.
pub const SHADOW_CAR: Palette = [BLACK, DUSK, NIGHT];
/// Blinkers and the racer warning.
pub const BLINKER: Palette = [BROWN, GOLD, CREAM];
pub const WARNING: Palette = [MAROON, RED, WHITE];
/// Tail and brake lights.
pub const TAIL: Rgb = RED;
/// Fuel cans: gold with a white glint.
pub const CAN: Palette = [BROWN, GOLD, WHITE];
/// Oil: black with a violet sheen.
pub const OIL: Palette = [BLACK, DUSK, LAVENDER];
/// Dust thrown up off the road.
pub const DUST: Palette = [BROWN, SAND, CREAM];
/// The checkpoint's chequers.
pub const CHEQUER: [Rgb; 2] = [BLACK, WHITE];
/// Banner plates and a crash's hazard plate.
pub const HAZARD: Palette = [MAROON, RED, SALMON];
/// The RALLY logo: cream to scarlet, a rust outline, a black shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, GOLD, GOLD, SAND, COPPER, SCARLET, SCARLET],
    outline: RUST,
    shadow: BLACK,
};
/// A tiny car for the lives box.
pub const LIFE: Palette = CAR;

/// The colours of one stretch of road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenery {
    pub asphalt: Rgb,
    /// Dashes between lanes.
    pub line: Rgb,
    /// Rumble strips at the asphalt's edge, alternating.
    pub rumble: [Rgb; 2],
    /// The verge, in alternating bands.
    pub verge: [Rgb; 2],
    /// Beyond the barrier, and its dithered texture.
    pub wild: [Rgb; 2],
    /// Guard rail and its posts.
    pub rail: Palette,
    /// Under a bridge.
    pub water: Palette,
    /// Trees, cacti, bushes.
    pub plant: Palette,
    /// Rocks.
    pub rock: Palette,
    /// An island's barrier core.
    pub hedge: Rgb,
    /// Banner plates of the stage.
    pub plate: Palette,
}

pub const COUNTRY: Scenery = Scenery {
    asphalt: GREY,
    line: WHITE,
    rumble: [RED, WHITE],
    verge: [GREEN, FOREST],
    wild: [FOREST, SLATE],
    rail: [GREY, SILVER, WHITE],
    water: [NAVY, BLUE, SKY],
    plant: [FOREST, GREEN, LEAF],
    rock: [SLATE, GREY, SILVER],
    hedge: SLATE,
    plate: [FOREST, GREEN, LEAF],
};

pub const DESERT: Scenery = Scenery {
    asphalt: GREY,
    line: CREAM,
    rumble: [COPPER, WHITE],
    verge: [SAND, CREAM],
    wild: [BROWN, UMBER],
    rail: [UMBER, BROWN, SAND],
    water: [UMBER, BROWN, SAND],
    plant: [FOREST, GREEN, LIME],
    rock: [RUST, COPPER, SAND],
    hedge: RUST,
    plate: [RUST, COPPER, SAND],
};

/// Night, outside the headlights.
pub const NIGHT_DARK: Scenery = Scenery {
    asphalt: NIGHT,
    line: STAR_FAR,
    rumble: [DEEP_VIOLET, STAR_FAR],
    verge: [DUSK, MIDNIGHT],
    wild: [SPACE, BLACK],
    rail: [BLACK, NIGHT, WHITE],
    water: [SPACE, DUSK, NIGHT],
    plant: [BLACK, SLATE, TEAL],
    rock: [BLACK, DUSK, NIGHT],
    hedge: BLACK,
    plate: [NAVY, INDIGO, LAVENDER],
};

/// Night, in the headlights.
pub const NIGHT_LIT: Scenery = Scenery {
    asphalt: GREY,
    line: WHITE,
    rumble: [RED, WHITE],
    verge: [FOREST, SLATE],
    wild: [SLATE, BLACK],
    rail: [GREY, SILVER, WHITE],
    water: [NAVY, BLUE, SKY],
    plant: [SLATE, TEAL, MINT],
    rock: [SLATE, GREY, SILVER],
    hedge: BLACK,
    plate: [NAVY, INDIGO, LAVENDER],
};

/// A theme's scenery; at night, lit or not.
pub fn scenery(theme: Theme, lit: bool) -> Scenery {
    match theme {
        Theme::Country => COUNTRY,
        Theme::Desert => DESERT,
        Theme::Night if lit => NIGHT_LIT,
        Theme::Night => NIGHT_DARK,
    }
}
