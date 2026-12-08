//! Palette ramps for the hi-bit look (Skyfire; the other games keep the
//! 8-bit [`palette`](super::palette)): named runs of eight 15-bit
//! colours, step 0 darkest to step 7 lightest, each with one role.
//!
//! Every step is a 15-bit colour (5 bits a channel, the low 3 bits copied
//! from the high, see [`q5`]), the master of the 1990s boards. The hue
//! shifts along a ramp, darker steps toward violet-blue and lighter ones
//! toward warm yellow (at most 20 degrees each way); saturation peaks
//! mid-ramp; luminance rises strictly step by step (a test pins it).
//! The values were generated once from those rules
//! (`plans/claude/ui/skyfire-hibit-look.md`, section 3) and are kept
//! as constants so the art does not depend on float maths at run time.
//!
//! Some ramps use only their lower steps by rule: [`SKY`] steps 0 to 3,
//! [`DECK`] steps 0 to 4 (the backdrop stays darker than what flies
//! over it). [`ROSE`] and [`VIOLET`] belong to enemy bullets alone;
//! [`NEBULA`] and [`MIST`] are for translucent clouds only.
//!
//! A [`RampSprite`](super::fine::RampSprite) names up to three ramps
//! ([`Inks`]) and picks a step of one per pixel.

use crate::canvas::Rgb;

/// Steps in a ramp.
pub const STEPS: usize = 8;

/// Eight colours of one hue family, darkest first.
pub type Ramp = [Rgb; STEPS];

/// The ramps a ramp sprite draws with: its digits `0`-`7` take steps of
/// the first, `a`-`h` of the second, `p`-`w` of the third.
pub type Inks = [Ramp; 3];

/// 15-bit white, the `W` of a ramp sprite and the top of a glow.
pub const WHITE: Rgb = (255, 255, 255);

/// A channel quantised to 5 bits, the low 3 bits copied from the high
/// (so 0 stays 0 and 255 stays 255): how every blend and glow leaves
/// the canvas, so screenshots stay deterministic and the period look
/// holds.
pub const fn q5(value: u8) -> u8 {
    let high = value & 0xF8;
    high | (high >> 5)
}

/// A colour quantised to 15 bits ([`q5`] on each channel).
pub const fn q15((r, g, b): Rgb) -> Rgb {
    (q5(r), q5(g), q5(b))
}

/// Whether `color` is already a 15-bit colour.
pub const fn is_15_bit(color: Rgb) -> bool {
    let q = q15(color);
    q.0 == color.0 && q.1 == color.1 && q.2 == color.2
}

/// The player hull, wing pods, drones.
pub const STEEL: Ramp = [
    (33, 33, 49),
    (49, 66, 82),
    (74, 90, 123),
    (90, 123, 165),
    (132, 156, 189),
    (173, 198, 206),
    (206, 222, 231),
    (247, 247, 247),
];
/// Canopy, shield, player-side accents.
pub const GLASS: Ramp = [
    (16, 41, 57),
    (24, 82, 115),
    (16, 132, 173),
    (16, 189, 239),
    (74, 231, 239),
    (132, 247, 239),
    (189, 247, 239),
    (239, 255, 247),
];
/// Pickups, FAN shots, the gold pod.
pub const GOLD: Ramp = [
    (57, 33, 16),
    (115, 57, 16),
    (173, 82, 8),
    (239, 156, 0),
    (255, 198, 41),
    (247, 214, 107),
    (247, 222, 165),
    (247, 239, 222),
];
/// Enemy pellets only.
pub const ROSE: Ramp = [
    (57, 16, 57),
    (115, 16, 99),
    (173, 16, 132),
    (231, 8, 148),
    (247, 49, 156),
    (247, 107, 173),
    (239, 165, 189),
    (247, 222, 222),
];
/// Enemy orbs only.
pub const VIOLET: Ramp = [
    (41, 16, 57),
    (66, 16, 115),
    (99, 16, 173),
    (140, 16, 231),
    (181, 57, 239),
    (214, 115, 239),
    (231, 173, 239),
    (239, 222, 247),
];
/// Darts.
pub const CRIMSON: Ramp = [
    (49, 16, 33),
    (99, 16, 57),
    (148, 16, 66),
    (206, 16, 57),
    (231, 41, 66),
    (231, 99, 107),
    (231, 148, 148),
    (239, 198, 198),
];
/// Sweepers.
pub const TOXIC: Ramp = [
    (16, 41, 16),
    (24, 90, 33),
    (24, 140, 24),
    (57, 189, 33),
    (99, 222, 57),
    (148, 222, 107),
    (189, 231, 156),
    (222, 239, 206),
];
/// Gunships.
pub const TEAL: Ramp = [
    (8, 16, 24),
    (24, 57, 66),
    (33, 107, 115),
    (41, 156, 156),
    (57, 198, 189),
    (107, 206, 181),
    (148, 214, 189),
    (198, 222, 214),
];
/// Layers, the bodies of mines.
pub const COPPER: Ramp = [
    (41, 16, 16),
    (90, 24, 16),
    (148, 41, 16),
    (198, 82, 16),
    (231, 123, 41),
    (231, 156, 90),
    (231, 189, 148),
    (239, 214, 198),
];
/// Boss hulls.
pub const PLATE: Ramp = [
    (24, 16, 24),
    (41, 41, 57),
    (66, 57, 90),
    (90, 82, 123),
    (115, 99, 148),
    (148, 132, 173),
    (181, 165, 189),
    (206, 198, 206),
];
/// Boss trim, turrets, sockets.
pub const BRONZE: Ramp = [
    (33, 16, 16),
    (74, 33, 24),
    (115, 57, 33),
    (156, 99, 41),
    (198, 132, 57),
    (206, 165, 99),
    (214, 189, 148),
    (222, 214, 189),
];
/// Boss cores (open).
pub const ORGAN: Ramp = [
    (41, 16, 41),
    (90, 16, 74),
    (148, 16, 99),
    (206, 16, 115),
    (239, 33, 132),
    (239, 90, 148),
    (239, 148, 173),
    (239, 198, 206),
];
/// Champion tint: warm red.
pub const EMBER: Ramp = [
    (41, 16, 16),
    (90, 16, 33),
    (148, 16, 24),
    (206, 24, 16),
    (239, 66, 33),
    (239, 115, 90),
    (239, 165, 148),
    (239, 206, 198),
];
/// Champion tint: gold.
pub const GILT: Ramp = [
    (74, 49, 24),
    (132, 74, 24),
    (198, 115, 16),
    (247, 189, 16),
    (247, 222, 74),
    (247, 231, 132),
    (247, 239, 181),
    (247, 247, 239),
];
/// Champion tint: silver.
pub const CHROME: Ramp = [
    (49, 49, 49),
    (74, 74, 82),
    (99, 107, 115),
    (123, 132, 148),
    (156, 165, 173),
    (189, 198, 198),
    (222, 222, 222),
    (247, 255, 255),
];
/// Champion tint: green.
pub const THORN: Ramp = [
    (16, 33, 24),
    (24, 74, 49),
    (33, 123, 66),
    (41, 165, 74),
    (57, 206, 74),
    (99, 214, 107),
    (156, 222, 148),
    (198, 231, 198),
];
/// Champion tint: near-white.
pub const QUICK: Ramp = [
    (66, 74, 82),
    (82, 99, 123),
    (99, 132, 156),
    (123, 156, 181),
    (156, 189, 198),
    (189, 214, 214),
    (222, 231, 231),
    (255, 255, 255),
];
/// Smoke and debris.
pub const SMOKE: Ramp = [
    (16, 16, 16),
    (41, 33, 41),
    (57, 49, 66),
    (82, 66, 82),
    (99, 82, 107),
    (123, 99, 132),
    (148, 123, 148),
    (165, 148, 165),
];
/// The backdrop gradient (steps 0 to 3).
pub const SKY: Ramp = [
    (0, 0, 8),
    (8, 8, 24),
    (16, 16, 41),
    (24, 16, 57),
    (41, 24, 74),
    (57, 33, 90),
    (74, 49, 99),
    (82, 66, 107),
];
/// Station plates (steps 0 to 4).
pub const DECK: Ramp = [
    (16, 24, 24),
    (33, 41, 49),
    (49, 57, 74),
    (66, 74, 90),
    (82, 99, 115),
    (107, 123, 140),
    (123, 148, 156),
    (148, 165, 165),
];
/// Translucent violet clouds only.
pub const NEBULA: Ramp = [
    (8, 8, 16),
    (33, 16, 41),
    (49, 24, 66),
    (66, 33, 90),
    (90, 41, 115),
    (123, 49, 140),
    (148, 66, 156),
    (156, 90, 165),
];
/// Translucent teal clouds only.
pub const MIST: Ramp = [
    (8, 16, 16),
    (16, 33, 41),
    (24, 57, 66),
    (33, 82, 90),
    (41, 107, 115),
    (49, 140, 132),
    (66, 156, 140),
    (90, 165, 148),
];
/// Explosions: red, orange, gold, white.
pub const FIRE: Ramp = [
    (74, 16, 24),
    (140, 24, 16),
    (206, 49, 16),
    (239, 99, 24),
    (255, 156, 41),
    (255, 206, 74),
    (255, 239, 140),
    (255, 255, 239),
];

/// Every named ramp.
pub const RAMPS: [(&str, Ramp); 23] = [
    ("STEEL", STEEL),
    ("GLASS", GLASS),
    ("GOLD", GOLD),
    ("ROSE", ROSE),
    ("VIOLET", VIOLET),
    ("CRIMSON", CRIMSON),
    ("TOXIC", TOXIC),
    ("TEAL", TEAL),
    ("COPPER", COPPER),
    ("PLATE", PLATE),
    ("BRONZE", BRONZE),
    ("ORGAN", ORGAN),
    ("EMBER", EMBER),
    ("GILT", GILT),
    ("CHROME", CHROME),
    ("THORN", THORN),
    ("QUICK", QUICK),
    ("SMOKE", SMOKE),
    ("SKY", SKY),
    ("DECK", DECK),
    ("NEBULA", NEBULA),
    ("MIST", MIST),
    ("FIRE", FIRE),
];

/// Whether `color` is a step of a named ramp or [`WHITE`].
pub fn is_ramp_step(color: Rgb) -> bool {
    color == WHITE || RAMPS.iter().any(|(_, ramp)| ramp.contains(&color))
}

/// The ramp called `name`, if there is one.
pub fn named(name: &str) -> Option<Ramp> {
    RAMPS
        .iter()
        .find(|(ramp, _)| *ramp == name)
        .map(|&(_, ramp)| ramp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::palette::relative_luminance;

    /// Hue in degrees and chroma (max - min channel) of a colour.
    fn hue((r, g, b): Rgb) -> (f32, i32) {
        let (r, g, b) = (r as f32, g as f32, b as f32);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let chroma = max - min;
        if chroma == 0.0 {
            return (0.0, 0);
        }
        let h = if max == r {
            ((g - b) / chroma).rem_euclid(6.0)
        } else if max == g {
            (b - r) / chroma + 2.0
        } else {
            (r - g) / chroma + 4.0
        };
        (h * 60.0, chroma as i32)
    }

    fn hue_gap(a: f32, b: f32) -> f32 {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d)
    }

    #[test]
    fn q5_copies_the_high_bits_down() {
        assert_eq!(q5(0), 0);
        assert_eq!(q5(255), 255);
        assert_eq!(q5(252), 255);
        assert_eq!(q5(8), 8);
        assert_eq!(q5(100), 99);
        assert!(is_15_bit(WHITE));
        assert!(!is_15_bit((252, 252, 252)));
        assert_eq!(q15((252, 100, 7)), (255, 99, 0));
    }

    #[test]
    fn every_ramp_is_15_bit_and_rises() {
        for (name, ramp) in RAMPS {
            for (step, &color) in ramp.iter().enumerate() {
                assert!(is_15_bit(color), "{name} step {step}: {color:?}");
            }
            for (step, pair) in ramp.windows(2).enumerate() {
                let (dark, light) = (relative_luminance(pair[0]), relative_luminance(pair[1]));
                assert!(
                    dark < light,
                    "{name}: step {} is not darker than {}",
                    step,
                    step + 1
                );
            }
        }
    }

    #[test]
    fn every_ramp_keeps_its_hue() {
        // Within 40 degrees of the ramp's step 4, wherever a step has
        // colour enough to have a hue; FIRE runs red to white by design.
        for (name, ramp) in RAMPS.iter().filter(|(name, _)| *name != "FIRE") {
            let (centre, _) = hue(ramp[4]);
            for (step, &color) in ramp.iter().enumerate() {
                let (h, chroma) = hue(color);
                if chroma >= 48 {
                    let gap = hue_gap(h, centre);
                    assert!(gap <= 40.0, "{name} step {step}: {gap} degrees off");
                }
            }
        }
    }

    #[test]
    fn ramps_have_unique_names_and_are_found_by_name() {
        for (i, (name, ramp)) in RAMPS.iter().enumerate() {
            assert!(
                RAMPS[i + 1..].iter().all(|(other, _)| other != name),
                "{name}"
            );
            assert_eq!(named(name), Some(*ramp));
        }
        assert_eq!(named("NOPE"), None);
        assert!(is_ramp_step(GOLD[3]));
        assert!(is_ramp_step(WHITE));
        assert!(!is_ramp_step((1, 2, 3)));
    }

    #[test]
    fn bullet_ramps_stay_apart_from_fire() {
        // ROSE and VIOLET steps 4 to 7 are bullet colours: no other ramp
        // has them, so nothing else can pass for a bullet.
        for (name, ramp) in RAMPS
            .iter()
            .filter(|(n, _)| !["ROSE", "VIOLET"].contains(n))
        {
            for color in ROSE[4..].iter().chain(&VIOLET[4..]) {
                assert!(!ramp.contains(color), "{name} has bullet colour {color:?}");
            }
        }
    }
}
