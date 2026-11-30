//! Tanks' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A dark grass field in a maze of sandstone brick walls; the blue tank
//! is player one, the red one player two or the computer.

use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The grass between the walls: shade, grass, light blades.
pub const GRASS: Palette = [SLATE, FOREST, GREEN];
/// The brick walls: mortar, brick, lit edges.
pub const BRICK: Palette = [UMBER, BROWN, SAND];
/// Each tank's hull and tracks, by player.
pub const HULLS: [Palette; 2] = [[NAVY, BLUE, SKY], [MAROON, RED, SALMON]];
/// Each tank's turret, a step lighter than its hull.
pub const TURRETS: [Palette; 2] = [[NAVY, SKY, WHITE], [MAROON, SALMON, CREAM]];
/// The guns.
pub const GUN: Palette = [BLACK, GREY, SILVER];
/// The flash at a muzzle.
pub const MUZZLE: Palette = [SCARLET, GOLD, WHITE];
/// Each tank's shells: hot white in the middle.
pub const SHELLS: [Palette; 2] = [[BLUE, SKY, WHITE], [SCARLET, GOLD, WHITE]];
/// A burnt-out tank.
pub const WRECK: Palette = [BLACK, UMBER, GREY];
/// Round wins in the HUD: won and still to win.
pub const MEDAL: Palette = [BROWN, GOLD, CREAM];
pub const NO_MEDAL: Palette = [BLACK, DUSK, NIGHT];
/// Banner plates: a violet band with a lavender edge, unlike any wall.
pub const PLATE: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
/// The TANKS logo: brass letters, graded light to dark, an umber
/// outline and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, CREAM, SAND, SAND, GOLD, BROWN, BROWN],
    outline: UMBER,
    shadow: BLACK,
};

/// Every sub-palette, for the test that they are master colours.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = vec![GRASS, BRICK, GUN, MUZZLE, WRECK, MEDAL, NO_MEDAL, PLATE];
    all.extend(HULLS);
    all.extend(TURRETS);
    all.extend(SHELLS);
    all.push([LOGO.rows[0], LOGO.rows[2], LOGO.rows[4]]);
    all.push([LOGO.rows[5], LOGO.outline, LOGO.shadow]);
    all
}
