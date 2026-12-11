//! Retro8 boss palettes: hull armour by kind and station, the second
//! form, champion tints, the steel fittings, the hot, organ and scorched
//! layers of the parts, gun ports, fire, smoke and the wreck.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1.
//!
//! A boss is built in two tile sub-palettes (decision 1): its armour,
//! swapped by kind, station, form and tint, and its steel fittings
//! ([`TRIM`]), which never change. The parts on its sockets add a
//! second layer in a sub-palette of their state ([`HOT`], [`ORGAN`],
//! [`SCORCH`], [`DOORS`]). No boss colour is a bullet hue (MAGENTA,
//! ORCHID, LAVENDER, INDIGO: B4).

use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{BossKind, Theme, Tint};

/// The armour every hull and part is registered in, and the one the
/// game swaps for its kind's, station's, form's and tint's
/// ([`worn`]): CORE's over an outpost.
pub const ARMOUR: Palette = [WINE, MAROON, SALMON];
/// Steel fittings: socket wells, machinery bands, keels, shutters,
/// barrels. Black for the wells.
pub const TRIM: Palette = [BLACK, GUNMETAL, SILVER];
/// A hot part: a turret's barrels and sight, a vent's light, the
/// emitter, a second form's mouths. No white: white is a bullet's core.
pub const HOT: Palette = [BLACK, SCARLET, GOLD];
/// The open core and an open visor: a dark organ round a slit of light.
pub const ORGAN: Palette = [NAVY, AZURE, ICE];
/// A broken part: a black socket, its torn edges glowing.
pub const SCORCH: Palette = [BLACK, RUST, SCARLET];
/// A dart bay's blast doors: steel with hazard chevrons.
pub const DOORS: Palette = [BLACK, GUNMETAL, GOLD];
/// A crack in the armour: the gap, then the armour's dark and light
/// ([`crack`] makes it from the armour worn).
pub const CRACK: Palette = crack(ARMOUR);
/// The armour of a part a hit lights, on the boss's flash beat (its
/// fittings take `flash` of theirs).
pub const STRUCK: Palette = [SILVER, WHITE, WHITE];
/// A gun port, glowing.
pub const PORT: Palette = [MAROON, SCARLET, CREAM];
/// A burning hole.
pub const FIRE: Palette = [BLACK, SCARLET, GOLD];
/// Smoke over a broken part.
pub const SMOKE: Palette = [NIGHT, DIM, GREY];
/// A capped hit's sparks off the plate, bright to dim.
pub const ARMOUR_SPARK: [sandbox_ui::Rgb; 3] = [WHITE, SILVER, GREY];
/// Sparks spat from a broken socket.
pub const SOCKET_SPARK: [sandbox_ui::Rgb; 2] = [GOLD, SCARLET];
/// A hit's glint on the hull's rim near it.
pub const RIM_LIT: sandbox_ui::Rgb = WHITE;
/// A wreck's burnt armour, and its burnt fittings.
pub const BURNT: Palette = [EMBER, UMBER, RUST];
pub const BURNT_TRIM: Palette = [BLACK, EMBER, UMBER];

/// A boss's armour by its kind, a colour apart from its station's hull.
pub fn boss(kind: BossKind, theme: Theme) -> Palette {
    match (kind, theme) {
        (BossKind::Core, Theme::Outpost) => ARMOUR,
        (BossKind::Core, Theme::Refinery) => [SLATE, TEAL, MINT],
        (BossKind::Core, Theme::Fortress) => [RUST, COPPER, SAND],
        (BossKind::Carrier, Theme::Outpost) => [SLATE, TEAL, MINT],
        (BossKind::Carrier, Theme::Refinery) => [FOREST, GREEN, LIME],
        (BossKind::Carrier, Theme::Fortress) => [WINE, MAROON, SALMON],
        (BossKind::Lancer, Theme::Outpost) => [RUST, COPPER, SAND],
        (BossKind::Lancer, Theme::Refinery) => [FOREST, GREEN, LIME],
        (BossKind::Lancer, Theme::Fortress) => [SLATE, TEAL, MINT],
    }
}

/// A boss's second form: angry warm armour by its kind.
pub fn boss_mk2(kind: BossKind) -> Palette {
    match kind {
        BossKind::Core => [RUST, SCARLET, SAND],
        BossKind::Carrier => [MAROON, RED, SALMON],
        BossKind::Lancer => [UMBER, BRONZE, GOLD],
    }
}

/// The armour of a boss of `kind` met over `theme` in zone `zone`.
pub fn armour(kind: BossKind, theme: Theme, zone: u32) -> Palette {
    if zone >= skyfire_core::SECOND_FORM_ZONE {
        boss_mk2(kind)
    } else {
        boss(kind, theme)
    }
}

/// A champion's tint: a palette swap of its armour, nothing else.
pub fn tinted(armour: Palette, tint: Option<Tint>) -> Palette {
    match tint {
        None => armour,
        Some(Tint::Ember) => [RUST, SCARLET, GOLD],
        Some(Tint::Quick) => [SLATE, SKY, ICE],
        Some(Tint::Gilt) => [UMBER, GOLD, CREAM],
    }
}

/// A crack's colours in `armour`: the gap black, the wall its dark, the
/// lip its light.
pub const fn crack(armour: Palette) -> Palette {
    [BLACK, armour[0], armour[2]]
}

/// The palette a registered layer wears on a boss in `armour`: the
/// armour layers swapped, the fittings and part states kept; a wreck
/// burns both armour and fittings.
pub fn worn(registered: Palette, armour: Palette, wreck: bool) -> Palette {
    match registered {
        ARMOUR if wreck => BURNT,
        ARMOUR => armour,
        CRACK if wreck => crack(BURNT),
        CRACK => crack(armour),
        TRIM if wreck => BURNT_TRIM,
        other => other,
    }
}
