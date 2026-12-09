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
//!
//! A champion (round sixteen, 2.7) swaps its hull ramp for its tint's
//! ([`tinted`]): EMBER red, QUICK near-white, GILT gold, each held to
//! the same 3:1 rule; its crests carry the tint by shape. Fallen, it
//! burns in its tint's wreck ramp, as dark as a plain wreck ([`burnt`]).

use super::cast_ramps::shifted;
use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::{
    BRONZE, CHROME, EMBER, FIRE, GILT, GLASS, Inks, ORGAN, PLATE, QUICK, Ramp, SMOKE, STEEL,
};
use skyfire_core::{SECOND_FORM_ZONE, Theme, Tint};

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

/// `ramp` one step deeper, `darkest` under it: the art's face step 6
/// wears the ramp's step 5, so a pale tint ramp reads as a strong
/// colour on a hull.
const fn deeper(ramp: Ramp, darkest: Rgb) -> Ramp {
    [
        darkest, ramp[0], ramp[1], ramp[2], ramp[3], ramp[4], ramp[5], ramp[6],
    ]
}

/// An EMBER champion's hull: EMBER's deep crimson shade under a hot
/// coral face and a light glowing toward gold. EMBER's own face step is
/// a salmon too close to [`SCORCH`]; its step 5, a step deeper, goes too
/// dark for protanopes on the mid decks (2.4:1).
pub const EMBER_HULL: Ramp = [
    EMBER[0],
    EMBER[1],
    EMBER[2],
    EMBER[3],
    EMBER[4],
    (239, 99, 66),
    (247, 140, 107),
    (247, 198, 173),
];
/// A GILT champion's hull: the tint a step deeper, a rich gold face
/// (its own is a cream too close to QUICK's near-white).
pub const GILT_HULL: Ramp = deeper(GILT, (41, 24, 16));

/// A fallen champion's hull, burnt out: its tint's hue kept in the
/// shade, its face no lighter than a plain wreck's (two steps down
/// PLATE), so every wreck burns dark. A shift down the tint's own ramp
/// would not: GILT and QUICK are light ramps, two steps down still a
/// bright gold or a pale steel. EMBER: charred crimson.
pub const EMBER_WRECK: Ramp = [
    (24, 8, 16),
    (49, 16, 24),
    (74, 16, 33),
    (99, 24, 41),
    (123, 33, 41),
    (148, 41, 49),
    (173, 57, 57),
    (206, 90, 82),
];
/// GILT burnt: a scorched brown-gold.
pub const GILT_WRECK: Ramp = [
    (24, 16, 16),
    (41, 24, 16),
    (57, 33, 16),
    (74, 49, 24),
    (99, 66, 24),
    (123, 82, 33),
    (140, 99, 41),
    (173, 132, 57),
];
/// QUICK burnt: a sooted blue steel.
pub const QUICK_WRECK: Ramp = [
    (16, 16, 24),
    (24, 24, 41),
    (33, 41, 57),
    (49, 57, 82),
    (66, 74, 99),
    (82, 90, 115),
    (99, 107, 132),
    (132, 140, 165),
];

/// The bosses' own ramps, by name.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 6] = [
    ("SCORCH", SCORCH),
    ("EMBER_HULL", EMBER_HULL),
    ("GILT_HULL", GILT_HULL),
    ("EMBER_WRECK", EMBER_WRECK),
    ("GILT_WRECK", GILT_WRECK),
    ("QUICK_WRECK", QUICK_WRECK),
];

/// The champion tints, for the tests.
#[cfg(test)]
pub const TINTS: [Tint; 3] = [Tint::Ember, Tint::Quick, Tint::Gilt];

/// A champion's hull ramp (round sixteen, 2.7; look spec, section 3: a
/// hull ramp swap, never new art): EMBER red, QUICK a cold near-white,
/// GILT gold.
pub fn champion(tint: Tint) -> Ramp {
    match tint {
        Tint::Ember => EMBER_HULL,
        Tint::Quick => QUICK,
        Tint::Gilt => GILT_HULL,
    }
}

/// `inks` worn by a champion of `tint`: its hull ramp swapped for the
/// tint's, its trim and core kept (no tint: `inks` as they are). The
/// crest (`hibit_bosses::*_CREST`) carries the tint by shape.
pub fn tinted(inks: Inks, tint: Option<Tint>) -> Inks {
    match tint {
        Some(tint) => [champion(tint), inks[1], inks[2]],
        None => inks,
    }
}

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

/// A wreck's inks: its own, two steps darker (burnt out); a champion's
/// hull burns in its tint's wreck ramp instead ([`burnt`]).
pub fn wrecked(inks: Inks) -> Inks {
    [burnt(inks[0]), shifted(inks[1], -2), shifted(inks[2], -2)]
}

/// A hull ramp burnt out: a champion's tint becomes its wreck ramp
/// ([`EMBER_WRECK`], [`GILT_WRECK`], [`QUICK_WRECK`]), any other hull
/// goes two steps darker.
pub fn burnt(hull: Ramp) -> Ramp {
    if hull == EMBER_HULL {
        EMBER_WRECK
    } else if hull == GILT_HULL {
        GILT_WRECK
    } else if hull == QUICK {
        QUICK_WRECK
    } else {
        shifted(hull, -2)
    }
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
