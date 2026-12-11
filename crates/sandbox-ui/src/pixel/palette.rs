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
//! - terrain under the action (decks, plates): [`GUNMETAL`], [`BRONZE`],
//!   kept out of the band where neither a sprite's body nor its black
//!   keyline reaches 3:1 ([`contrast`]);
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
/// Terrain plates under the action (station decks): mid-tone and low in
/// saturation, so a black keyline reads on them (4:1) and white on them
/// (over 5:1), and they sit below the sprites in brightness.
pub const GUNMETAL: Rgb = (100, 108, 124);
/// A warm terrain plate: muted copper (see [`GUNMETAL`]).
pub const BRONZE: Rgb = (152, 84, 40);

/// Every colour of the master palette.
pub const MASTER: [Rgb; 43] = [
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
    GUNMETAL,
    BRONZE,
];

/// How bright `color` looks, 0 to 255 (Rec. 709 weights on the stored
/// values): for contrast checks between a sprite and what it flies over.
pub fn luminance((r, g, b): Rgb) -> f32 {
    0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32
}

/// The WCAG 2 contrast ratio of two colours, 1.0 (the same) to 21.0
/// (black on white), in either order: their relative luminances on
/// linearised sRGB, `(lighter + 0.05) / (darker + 0.05)`. Graphics need
/// 3.0 against what they sit on, text 4.5 (WCAG 1.4.11 and 1.4.3).
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// WCAG relative luminance, 0.0 to 1.0.
pub(crate) fn relative_luminance((r, g, b): Rgb) -> f32 {
    let linear = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// Whether `color` is in the master palette, or a step of one of the
/// hi-bit ramps (see [`super::ramp`]; Skyfire only).
pub fn is_master(color: Rgb) -> bool {
    MASTER.contains(&color) || super::ramp::is_ramp_step(color)
}

/// The [`MASTER`] colour nearest `color` (least squared RGB distance;
/// the first in [`MASTER`] order on a tie): how a shade worked out at
/// run time (a drop shadow) stays on the master palette. Skyfire's
/// `to_master`.
pub fn nearest(color: Rgb) -> Rgb {
    let distance = |c: Rgb| {
        let d = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        d(c.0, color.0) + d(c.1, color.1) + d(c.2, color.2)
    };
    MASTER
        .into_iter()
        .min_by_key(|&c| distance(c))
        .unwrap_or(BLACK)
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

/// Palette cycling, the era's way of moving light without new art: the
/// colour of `colors` shown at `step`, each held for `hold` steps, then
/// round again (Skyfire's burn: three colours, a hold of 5). `colors`
/// must not be empty.
pub fn cycle(colors: &[Rgb], hold: u64, step: u64) -> Rgb {
    colors[((step / hold.max(1)) % colors.len() as u64) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_stays_small() {
        // The collection's 43 colours (Skyfire's decision 6 (b)): a new
        // colour is a decision, not a drive-by.
        assert_eq!(MASTER.len(), 43);
    }

    #[test]
    fn nearest_keeps_master_colours_and_maps_the_rest_onto_them() {
        for c in MASTER {
            assert_eq!(nearest(c), c);
        }
        assert_eq!(nearest((1, 1, 1)), BLACK);
        assert_eq!(nearest((254, 254, 254)), WHITE);
        // Any colour at all lands on the master palette.
        for v in (0..=255).step_by(15) {
            assert!(MASTER.contains(&nearest((v, 255 - v, v / 2))));
        }
    }

    #[test]
    fn cycle_holds_each_colour_then_wraps() {
        // Skyfire's burn: `BURN_CYCLE[((steps / BURN_CYCLE_HOLD) % 3)]`.
        let burn = [GOLD, SAND, CREAM];
        let lights: Vec<Rgb> = (0..30).map(|s| cycle(&burn, 5, s)).collect();
        for (s, &light) in lights.iter().enumerate() {
            assert_eq!(light, burn[(s / 5) % 3], "step {s}");
        }
        assert_eq!(lights[..6], [GOLD, GOLD, GOLD, GOLD, GOLD, SAND]);
        assert_eq!(cycle(&[RED], 3, 1_000_001), RED);
        // A hold of 0 is taken as 1.
        assert_eq!(cycle(&burn, 0, 4), SAND);
    }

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
    fn contrast_matches_the_wcag_figures() {
        let close = |a: Rgb, b: Rgb, want: f32| {
            let got = contrast(a, b);
            assert!(
                (got - want).abs() < 0.01,
                "{a:?} on {b:?}: {got}, not {want}"
            );
            assert_eq!(got, contrast(b, a), "order does not matter");
        };
        // Pure black on pure white is the top of the scale; a colour on
        // itself the bottom.
        close((0, 0, 0), (255, 255, 255), 21.0);
        close(GREY, GREY, 1.0);
        // Known pairs (WebAIM's checker): #777777 on white 4.48, and
        // pure red on black 5.25.
        close((119, 119, 119), (255, 255, 255), 4.48);
        close((255, 0, 0), (0, 0, 0), 5.25);
    }

    #[test]
    fn terrain_plates_take_a_keyline_and_white() {
        for plate in [GUNMETAL, BRONZE] {
            assert!(contrast(plate, BLACK) >= 3.5, "{plate:?}");
            assert!(contrast(plate, WHITE) >= 4.5, "{plate:?}");
        }
    }

    #[test]
    fn a_flash_is_lighter_and_stays_in_the_palette() {
        let ship = [BLUE, SILVER, WHITE];
        assert_eq!(flash(ship), [SILVER, WHITE, WHITE]);
        assert!(flash([MAROON, RED, SALMON]).iter().all(|&c| is_master(c)));
        assert_eq!(solid(BLACK), [BLACK; 3]);
    }
}
