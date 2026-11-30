//! Hoops' colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A night arena: a dark crowd, a warm wooden floor with cream lines; the
//! person's team in blue, the computer's in red, the ball orange, and a
//! hot ball in gold fire.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// Each team's kit (jersey, shorts, shoes): the person's, the computer's.
pub const KITS: [Palette; 2] = [[NAVY, BLUE, SKY], [MAROON, RED, SALMON]];
/// Skin and hair, two tones so teammates differ.
pub const SKINS: [Palette; 2] = [[UMBER, SAND, CREAM], [BLACK, BROWN, SAND]];
/// The ball: seams, leather, shine.
pub const BALL: Palette = [RUST, COPPER, SAND];
/// The flames round a hot ball.
pub const FLAME: Palette = [SCARLET, GOLD, CREAM];
/// The marker over the person's player.
pub const MARKER: Palette = [BROWN, GOLD, CREAM];
/// The floor: plank joints, wood, the paint's tint.
pub const WOOD: Palette = [UMBER, BROWN, SAND];
pub const PAINT: Rgb = RUST;
/// The court lines.
pub const LINE: Rgb = CREAM;
/// The rim and its lit edge; the net.
pub const RIM: Palette = [RUST, SCARLET, SAND];
pub const NET: Palette = [GREY, SILVER, WHITE];
/// The backboard: frame, glass, the square over the rim.
pub const BOARD: Palette = [GREY, ICE, WHITE];
/// The pole and its pad.
pub const POLE: Palette = [BLACK, SLATE, TEAL];
/// The arena: roof, stands, and the barrier round the court.
pub const ROOF: Rgb = SPACE;
pub const STANDS: Rgb = DUSK;
pub const BARRIER: Palette = [NAVY, INDIGO, LAVENDER];
/// Crowd shirts and heads, dim so the court stands out.
pub const SHIRTS: [Rgb; 5] = [NIGHT, MIDNIGHT, DEEP_VIOLET, SLATE, UMBER];
pub const HEADS: [Rgb; 3] = [STAR_FAR, DIM, UMBER];
/// The arena lights along the roof.
pub const LIGHTS: Rgb = GOLD;
/// Banner plates: violet, unlike the floor or the kits.
pub const PLATE: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
/// The turbo meter: empty, full, burning.
pub const TURBO: Palette = [NIGHT, LEAF, LIME];
/// The HOOPS logo: a ball-orange gradient, a rust outline, a black drop
/// shadow.
pub const LOGO: Logo = Logo {
    rows: [CREAM, SAND, SAND, COPPER, COPPER, SCARLET, RUST],
    outline: MAROON,
    shadow: BLACK,
};

/// Every sub-palette, for the test that they are master colours.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = vec![
        BALL, FLAME, MARKER, WOOD, RIM, NET, BOARD, POLE, BARRIER, PLATE, TURBO,
    ];
    all.extend(KITS);
    all.extend(SKINS);
    all.push([PAINT, LINE, ROOF]);
    all.push([STANDS, LIGHTS, LOGO.outline]);
    all.push([SHIRTS[0], SHIRTS[1], SHIRTS[2]]);
    all.push([SHIRTS[3], SHIRTS[4], HEADS[0]]);
    all.push([HEADS[1], HEADS[2], LOGO.shadow]);
    all.push([LOGO.rows[0], LOGO.rows[3], LOGO.rows[6]]);
    all
}
