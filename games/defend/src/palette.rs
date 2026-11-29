//! Defend's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): every sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! The colony is cool blue and steel; each kind of threat keeps its own
//! fire colours.

use defend_core::Kind;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// Domes: navy ribs on azure glass, ice highlights.
pub const DOME: Palette = [NAVY, AZURE, ICE];
/// Lit windows in the domes.
pub const WINDOW: Palette = [BROWN, GOLD, CREAM];
/// Launch towers and their racks of interceptors.
pub const TOWER: Palette = [SLATE, GREY, SILVER];
pub const AMMO: Palette = [GREY, SILVER, WHITE];
/// Broken glass and steel.
pub const RUBBLE: Palette = [UMBER, GREY, SILVER];
/// Smoke over rubble.
pub const SMOKE: [Rgb; 2] = [DIM, NIGHT];
/// The moon: grey dust lit on top, dark craters.
pub const MOON: Palette = [NIGHT, GREY, SILVER];
/// The far ridge on the horizon and the glow behind it, top to bottom.
pub const RIDGE: Rgb = SPACE;
pub const GLOW: [Rgb; 3] = [SPACE, DUSK, DEEP_VIOLET];
/// The planet in the sky, dim so the threats stand out on it.
pub const PLANET: Palette = [DUSK, MIDNIGHT, SLATE];
/// An interceptor's trail and head, and the aim marks.
pub const TRAIL: Palette = [NAVY, AZURE, WHITE];
/// The player's bursts: blue-white rings.
pub const BURST: Palette = [BLUE, SKY, WHITE];
/// A destroyed threat's blast: fire.
pub const CHAIN: Palette = [SCARLET, GOLD, WHITE];

/// A threat's colours: its trail runs dark to light into its head.
pub fn threat(kind: Kind) -> Palette {
    match kind {
        Kind::Warhead => [RUST, SCARLET, GOLD],
        Kind::Splitter => [BROWN, GOLD, CREAM],
        Kind::Streak => [MAROON, RED, SALMON],
        Kind::Drone => [PURPLE, MAGENTA, ORCHID],
    }
}

/// A threat's glowing head: its two light colours round a white core.
pub fn head(kind: Kind) -> Palette {
    let [_, mid, light] = threat(kind);
    [mid, light, WHITE]
}

/// The DEFEND logo: moon steel, white to grey from the top, a navy
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, WHITE, ICE, SILVER, SILVER, GREY, GREY],
    outline: NAVY,
    shadow: BLACK,
};

/// Banner plates: a wave in indigo, a restored dome in green.
pub const PLATE_WAVE: Palette = [MIDNIGHT, INDIGO, LAVENDER];
pub const PLATE_RESTORE: Palette = [FOREST, GREEN, LEAF];
