//! Retro8 screen palettes: the logo, banners and plates, panel fills,
//! the hangar's signs and beacons.
//!
//! Owner: F7 (screens, with `ui-expert`), `plans/claude/skyfire-retro8.md`
//! phase 1.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::palette::*;
use sandbox_ui::pixel::{Logo, Palette};

/// The SKYFIRE logo: chunky letters graded cream to copper from the
/// top, a maroon outline and a black drop shadow (15d6c57).
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, GOLD, GOLD, SAND, COPPER, COPPER],
    outline: MAROON,
    shadow: BLACK,
};
/// The band behind an item's name when it is taken.
pub const ITEM_BANNER: Palette = [MIDNIGHT, BROWN, GOLD];
/// A lit bay's sign plate and a panel's head.
pub const SIGN_LIT: Palette = [NAVY, BLUE, SKY];
/// The bay with the keyboard's focus.
pub const SIGN_FOCUS: Palette = [BLUE, SKY, WHITE];
/// A shut bay's sign.
pub const SIGN_SHUT: Palette = [BLACK, DUSK, NIGHT];
/// A panel's fill: two flat bands, dithered at the seam.
pub const PANEL: [Rgb; 2] = [SPACE, DUSK];
