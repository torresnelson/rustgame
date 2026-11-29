//! Bricks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

/// Brick colours per row, top first.
pub const ROWS: [Palette; 7] = [
    [MAROON, RED, SALMON],
    [RUST, COPPER, SAND],
    [BROWN, GOLD, CREAM],
    [FOREST, GREEN, LIME],
    [NAVY, BLUE, SKY],
    [PURPLE, MAGENTA, ORCHID],
    [SLATE, TEAL, MINT],
];
pub const STEEL: Palette = [GREY, SILVER, WHITE];
pub const STUD: Palette = [BROWN, GOLD, CREAM];
/// The paddle: a silver body, blue lamps at its ends (lit brighter in
/// turn), and the lights running along its groove.
pub const PADDLE: Palette = [GREY, SILVER, WHITE];
pub const CAP: Palette = [NAVY, BLUE, SKY];
pub const CAP_LIT: Palette = [BLUE, SKY, WHITE];
pub const LIGHTS: Palette = [AZURE, SKY, ICE];
/// The ball: white hot, a sky-blue rim and glow.
pub const BALL: Palette = [SKY, ICE, WHITE];
pub const GLOW: Palette = [NAVY, AZURE, SKY];

/// The backdrop of each level, darker than anything you can hit.
pub const BACKDROPS: [Palette; 4] = [
    [SPACE, DUSK, MIDNIGHT],
    [BLACK, SPACE, SLATE],
    [SPACE, DUSK, DEEP_VIOLET],
    [BLACK, SPACE, NIGHT],
];

/// Banner plates: good news gold, a lost ball red.
pub const PLATE_GOOD: Palette = [BROWN, GOLD, CREAM];
pub const PLATE_BAD: Palette = [MAROON, RED, SALMON];

/// The BRICKS logo: salmon to deep red from the top, a rust outline and
/// a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SALMON, SALMON, SCARLET, SCARLET, RED, RED],
    outline: RUST,
    shadow: BLACK,
};

/// Every sub-palette, for tests.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = vec![
        STEEL, STUD, PADDLE, CAP, CAP_LIT, LIGHTS, BALL, GLOW, PLATE_GOOD, PLATE_BAD,
    ];
    all.extend(ROWS);
    all.extend(BACKDROPS);
    all
}
