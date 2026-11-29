//! Pong's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`), each sprite's three as `[dark, mid,
//! light]` ([`Palette`]). Everything is lit from the top left.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;
pub use sandbox_ui::pixel::palette::flash;

/// Player 1's bat (cool blue) and player 2's or the computer's (red).
pub const PLAYER1: Palette = [NAVY, BLUE, SKY];
pub const PLAYER2: Palette = [MAROON, RED, SALMON];
/// The bats' lamps, off and lit.
pub const LAMP_OFF: Palette = [BLACK, SLATE, TEAL];
pub const LAMP_ON: Palette = [GOLD, CREAM, WHITE];
/// The ball, gold with a cream shine, and its fiery trail.
pub const BALL: Palette = [COPPER, GOLD, CREAM];
pub const TRAIL: Palette = [RUST, COPPER, SAND];
/// The glowing net down the middle.
pub const NET: Palette = [SLATE, TEAL, MINT];
pub const SPARK: Palette = [GOLD, CREAM, WHITE];
pub const PIP_WON: Palette = [BROWN, GOLD, CREAM];
pub const PIP_OPEN: Palette = [SPACE, DUSK, NIGHT];
/// The court: two shades of mown stripes, chalk lines, the ends tinted
/// in each player's colour.
pub const COURT: [Rgb; 2] = [DUSK, MIDNIGHT];
pub const CHALK: Rgb = STAR_FAR;

/// The PONG logo: ice to deep blue from the top, a navy outline and a
/// black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [WHITE, ICE, ICE, SKY, SKY, AZURE, BLUE],
    outline: NAVY,
    shadow: BLACK,
};
/// The winner's name on the game over screen: gold.
pub const WINNER: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: RUST,
    shadow: BLACK,
};

/// Banner plates for a won match, in the winner's colours.
pub const PLATE1: Palette = [NAVY, BLUE, SKY];
pub const PLATE2: Palette = [MAROON, RED, SALMON];

/// Every sub-palette, for tests.
#[cfg(test)]
pub const ALL: [Palette; 13] = [
    PLAYER1,
    PLAYER2,
    LAMP_OFF,
    LAMP_ON,
    BALL,
    TRAIL,
    NET,
    SPARK,
    PIP_WON,
    PIP_OPEN,
    PLATE1,
    PLATE2,
    [COURT[0], COURT[1], CHALK],
];
