//! Kick's colours, all from the shared master palette
//! (`sandbox_ui::pixel::palette`): each sprite takes three of them
//! ([`Palette`]: dark, mid, light, plus clear), lit from the top left.
//! A mown green pitch with white lines inside blue boards, a dark stand
//! of crowd around it; the human's side plays in blue, the computer's in
//! red, each keeper in their own colours.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Logo;
use sandbox_ui::pixel::palette::*;

pub use sandbox_ui::pixel::Palette;

/// The pitch: the two mown stripes and the lines.
pub const GRASS: Palette = [FOREST, GREEN, WHITE];
/// The boards round the pitch: shadow, panel, top rail.
pub const BOARDS: Palette = [NAVY, BLUE, ICE];
/// The second colour of the board panels, every other one.
pub const PANEL: Rgb = AZURE;
/// The stand behind the boards.
pub const STAND: Rgb = DUSK;
/// Heads in the crowd.
pub const CROWD: [Rgb; 5] = [NIGHT, DIM, SALMON, SKY, CREAM];
/// The nets: the dark inside, the mesh, the posts and bar.
pub const NET: Palette = [BLACK, GREY, WHITE];
/// Kits by side: shorts and socks, shirt, trim.
pub const KITS: [Palette; 2] = [[NAVY, BLUE, SKY], [MAROON, RED, SALMON]];
/// The keepers' kits by side.
pub const KEEPERS: [Palette; 2] = [[SLATE, TEAL, MINT], [PURPLE, MAGENTA, ORCHID]];
/// Heads: hair, skin, lit skin; one per outfield slot so players differ.
pub const HEADS: [Palette; 5] = [
    [UMBER, SAND, CREAM],
    [BLACK, COPPER, SAND],
    [BROWN, SAND, CREAM],
    [RUST, COPPER, SAND],
    [BLACK, SAND, CREAM],
];
/// The ball: seams, panels, shine.
pub const BALL: Palette = [BLACK, SILVER, WHITE];
/// The marker over the human's player.
pub const MARKER: Palette = [UMBER, GOLD, CREAM];
/// The shot power meter: empty, filling, full.
pub const POWER: Palette = [BLACK, GOLD, WHITE];
/// Banner plates: a violet band with a lavender edge.
pub const PLATE: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
/// A goal's plate: gold.
pub const GOAL_PLATE: Palette = [BROWN, GOLD, CREAM];
/// The screen flashes this colour at a goal, then this one.
pub const FLASH: [Rgb; 2] = [CREAM, GOLD];
/// The pads: PASS in blue, SHOOT in red.
pub const PASS_PAD: Palette = [NAVY, BLUE, SKY];
pub const SHOOT_PAD: Palette = [MAROON, RED, SALMON];
/// The KICK logo: lime letters, graded light to dark, a forest outline
/// and a black drop shadow.
pub const LOGO: Logo = Logo {
    rows: [MINT, LIME, LIME, LEAF, LEAF, GREEN, GREEN],
    outline: SLATE,
    shadow: BLACK,
};

/// Every sub-palette, for the test that they are master colours.
#[cfg(test)]
pub fn all() -> Vec<Palette> {
    let mut all = vec![
        GRASS, BOARDS, NET, BALL, MARKER, POWER, PLATE, GOAL_PLATE, PASS_PAD, SHOOT_PAD,
    ];
    all.extend(KITS);
    all.extend(KEEPERS);
    all.extend(HEADS);
    all.push([PANEL, STAND, FLASH[0]]);
    all.push([FLASH[1], CROWD[0], CROWD[1]]);
    all.push([CROWD[2], CROWD[3], CROWD[4]]);
    all.push([LOGO.rows[0], LOGO.rows[1], LOGO.rows[3]]);
    all.push([LOGO.rows[5], LOGO.outline, LOGO.shadow]);
    all
}
