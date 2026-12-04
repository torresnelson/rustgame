//! The master palette: every colour the games draw with, NES-like values
//! (the 2C02's well-known RGB approximations) plus a few deep shades for
//! night skies and space that the console cannot show. Sprites take
//! three of them each ([`Palette`]: dark, mid, light, plus clear).
//!
//! The `widgets` colours and the landing page's `PALETTE` (in `xtask`,
//! which cannot depend on this bevy crate) are drawn from this list; an
//! xtask test reads this file and fails if a landing colour is missing.
//!
//! Roles, so the games agree:
//! - backgrounds: [`BLACK`], [`SPACE`], [`DUSK`], [`MIDNIGHT`], [`NIGHT`];
//!   skies that warm with danger: [`DEEP_VIOLET`], [`WINE`], [`EMBER`];
//! - text: [`WHITE`] for values, [`GOLD`] for headings, [`DIM`] for help,
//!   [`GREEN`] for good news, [`RED`] for danger;
//! - frames: [`WHITE`] outer line, [`BLUE`] inner line (`widgets::draw_box`);
//! - the player: blues and silvers; enemies: reds, greens, teals;
//!   pickups: golds with [`WHITE`] glints; fire: scarlet, gold, white.

use crate::canvas::Rgb;

pub const BLACK: Rgb = (0, 0, 0);
pub const GREY: Rgb = (124, 124, 124);
pub const SILVER: Rgb = (188, 188, 188);
pub const WHITE: Rgb = (252, 252, 252);
pub const NAVY: Rgb = (0, 0, 188);
pub const BLUE: Rgb = (0, 88, 248);
pub const AZURE: Rgb = (0, 120, 248);
pub const SKY: Rgb = (60, 188, 252);
pub const ICE: Rgb = (164, 228, 252);
pub const INDIGO: Rgb = (68, 40, 188);
pub const LAVENDER: Rgb = (152, 120, 248);
pub const PURPLE: Rgb = (148, 0, 132);
pub const MAGENTA: Rgb = (216, 0, 204);
pub const ORCHID: Rgb = (248, 120, 248);
pub const MAROON: Rgb = (168, 0, 32);
pub const RED: Rgb = (228, 0, 88);
pub const SCARLET: Rgb = (248, 56, 0);
pub const SALMON: Rgb = (248, 120, 88);
pub const RUST: Rgb = (136, 20, 0);
pub const COPPER: Rgb = (228, 92, 16);
pub const UMBER: Rgb = (80, 48, 0);
pub const BROWN: Rgb = (172, 124, 0);
pub const GOLD: Rgb = (248, 184, 0);
pub const SAND: Rgb = (252, 160, 68);
pub const CREAM: Rgb = (252, 224, 168);
pub const FOREST: Rgb = (0, 120, 0);
pub const GREEN: Rgb = (0, 184, 0);
pub const LEAF: Rgb = (88, 216, 84);
pub const LIME: Rgb = (184, 248, 24);
pub const SLATE: Rgb = (0, 64, 88);
pub const TEAL: Rgb = (0, 136, 136);
pub const MINT: Rgb = (184, 248, 216);
/// Deep shades for space and night (darker than the console goes).
pub const SPACE: Rgb = (8, 8, 24);
pub const DUSK: Rgb = (20, 16, 52);
pub const MIDNIGHT: Rgb = (32, 24, 76);
pub const DEEP_VIOLET: Rgb = (40, 16, 72);
/// Empty cells and unlit things on a dark ground.
pub const NIGHT: Rgb = (44, 44, 88);
/// Far stars.
pub const STAR_FAR: Rgb = (72, 72, 120);
/// Help text and things switched off: grey with a little blue.
pub const DIM: Rgb = (120, 120, 150);
/// A hot sky: dark and low in saturation, so bullets and sprites stay
/// brighter than it (no brighter than `MIDNIGHT`, the calm sky's
/// nebula, so nothing loses contrast as the sky warms).
pub const WINE: Rgb = (68, 16, 40);
/// The hottest sky.
pub const EMBER: Rgb = (56, 12, 20);

/// Every colour of the master palette.
pub const MASTER: [Rgb; 41] = [
    BLACK,
    GREY,
    SILVER,
    WHITE,
    NAVY,
    BLUE,
    AZURE,
    SKY,
    ICE,
    INDIGO,
    LAVENDER,
    PURPLE,
    MAGENTA,
    ORCHID,
    MAROON,
    RED,
    SCARLET,
    SALMON,
    RUST,
    COPPER,
    UMBER,
    BROWN,
    GOLD,
    SAND,
    CREAM,
    FOREST,
    GREEN,
    LEAF,
    LIME,
    SLATE,
    TEAL,
    MINT,
    SPACE,
    DUSK,
    MIDNIGHT,
    DEEP_VIOLET,
    NIGHT,
    STAR_FAR,
    DIM,
    WINE,
    EMBER,
];

/// How bright `color` looks, 0 to 255 (Rec. 709 weights on the stored
/// values): for contrast checks between a sprite and what it flies over.
pub fn luminance((r, g, b): Rgb) -> f32 {
    0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32
}

/// Whether `color` is in the master palette.
pub fn is_master(color: Rgb) -> bool {
    MASTER.contains(&color)
}

/// A sprite's colours for its letters `a` (dark), `b` (mid), `c` (light).
pub type Palette = [Rgb; 3];

/// Anything just hit: its own colours a step lighter, white highlights.
pub const fn flash(palette: Palette) -> Palette {
    [palette[1], palette[2], WHITE]
}

/// Every letter in one colour: a silhouette, for drop shadows.
pub const fn solid(color: Rgb) -> Palette {
    [color; 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_master_palette_has_no_repeats() {
        for (i, a) in MASTER.iter().enumerate() {
            assert!(!MASTER[i + 1..].contains(a), "{a:?} twice");
        }
    }

    #[test]
    fn the_sky_colours_are_dark() {
        // Each under twice the calm nebula core's luminance: skies stay
        // behind whatever flies over them.
        let calm = luminance(MIDNIGHT);
        for sky in [DEEP_VIOLET, WINE, EMBER] {
            assert!(luminance(sky) < 2.0 * calm, "{sky:?}");
        }
        assert!(luminance(EMBER) < luminance(WINE));
        assert!(luminance(WINE) <= luminance(MIDNIGHT));
    }

    #[test]
    fn a_flash_is_lighter_and_stays_in_the_palette() {
        let ship = [BLUE, SILVER, WHITE];
        assert_eq!(flash(ship), [SILVER, WHITE, WHITE]);
        assert!(flash([MAROON, RED, SALMON]).iter().all(|&c| is_master(c)));
        assert_eq!(solid(BLACK), [BLACK; 3]);
    }
}
