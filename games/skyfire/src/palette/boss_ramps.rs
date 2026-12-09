//! The bosses' inks in the hi-bit look (`plans/claude/ui/skyfire-hibit-look.md`,
//! sections 3 and 4): a hull ramp (digits), a trim ramp (`a`-`h`: rings,
//! sockets, rails) and a core ramp (`p`-`w`), for the art of
//! `sprites::hibit_bosses`.
//!
//! A boss's face is its hull ramp's step 6, light enough to stand 3:1
//! off every deck and sky tone, or its black keyline does, in normal
//! sight and as the three dichromats see it (a test pins this). Its
//! second form wears [`SCORCH`], the same values in a burnt warm metal,
//! so the form reads by hue where hue reads and by its new part where it
//! does not. Never the enemy bullets' ROSE or VIOLET (rule B4).

use super::cast_ramps::shifted;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::{
    BRONZE, CHROME, FIRE, GLASS, Inks, ORGAN, PLATE, Ramp, SMOKE, STEEL,
};
use skyfire_core::{SECOND_FORM_ZONE, Theme};

/// A second-form hull: plate scorched by its own guns, rust in the
/// shade, a hot orange where lit, its dark steps cool and violet.
pub const SCORCH: Ramp = [
    (33, 16, 33),
    (57, 24, 41),
    (90, 33, 41),
    (132, 49, 41),
    (181, 82, 57),
    (222, 123, 82),
    (239, 173, 123),
    (247, 214, 165),
];

/// The bosses' own ramps, by name.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 1] = [("SCORCH", SCORCH)];

/// The step of the hull ramp a boss's faces wear (its body).
#[cfg(test)]
pub const FACE: usize = 6;

/// A boss's trim over `theme` in zone `zone`: bronze, but chrome over
/// the refinery's bronze decks (so its rings do not melt into the plates
/// below) and on a second form's orange hull (so they do not melt into
/// it).
pub fn trim(theme: Theme, zone: u32) -> Ramp {
    match theme {
        _ if zone >= SECOND_FORM_ZONE => CHROME,
        Theme::Refinery => CHROME,
        Theme::Outpost | Theme::Fortress => BRONZE,
    }
}

/// The inks of a boss met over `theme` in zone `zone`: its hull ramp
/// (PLATE, or SCORCH from its second form), trim and the ORGAN core.
/// Every hull wears the same ramps: the kinds differ by shape (the
/// tints of the endless design will swap the hull ramp).
pub fn inks(theme: Theme, zone: u32) -> Inks {
    let hull = if zone >= SECOND_FORM_ZONE {
        SCORCH
    } else {
        PLATE
    };
    [hull, trim(theme, zone), ORGAN]
}

/// A wreck's inks: its own, two steps darker (burnt out).
pub fn wrecked(inks: Inks) -> Inks {
    [
        shifted(inks[0], -2),
        shifted(inks[1], -2),
        shifted(inks[2], -2),
    ]
}

/// The emitter's light (CORE II), added in the fire ramp.
pub const EMITTER: Inks = [FIRE, FIRE, FIRE];

/// Smoke from a broken socket: two light steps of SMOKE, mixed a
/// quarter over what is below.
pub const SMOKE_PUFF: [Rgb; 2] = [SMOKE[4], SMOKE[6]];

/// Sparks from a broken socket, added as light: white-hot, then gold.
pub const SPARK: [Rgb; 2] = [FIRE[7], FIRE[5]];

/// A hit on no part lights the hull's keyline near it (round sixteen,
/// 2.2): a glint on the rim in the player's glass, never the plate.
pub const RIM_LIT: Rgb = GLASS[5];

/// A capped hit's chips of steel glancing off the plate, fresh to
/// spent: grey and opaque, duller than a broken socket's fire sparks
/// and well under the bullets' white cores.
pub const ARMOUR_SPARK: [Rgb; 3] = [STEEL[6], STEEL[5], STEEL[4]];
