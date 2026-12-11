//! Retro8 boss palettes: hull armour by kind and station, the second
//! form, gun ports and fire, parts, champion tints.
//!
//! Owner: F3 (bosses), `plans/claude/skyfire-retro8.md` phase 1.

use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{BossKind, Theme, Tint};

/// A gun port, glowing.
pub const PORT: Palette = [MAROON, SCARLET, CREAM];
/// A burning hole and the open emitter.
pub const FIRE: Palette = [BLACK, SCARLET, GOLD];
/// A part struck this step.
pub const STRUCK: Palette = [SILVER, WHITE, WHITE];
/// A wreck's burnt armour.
pub const BURNT: Palette = [BLACK, UMBER, RUST];

/// A boss's armour by its kind, a colour apart from its station's hull.
pub fn boss(kind: BossKind, theme: Theme) -> Palette {
    match (kind, theme) {
        (BossKind::Core, Theme::Outpost) => [BLACK, MAROON, SALMON],
        (BossKind::Core, Theme::Refinery) => [BLACK, BLUE, ICE],
        (BossKind::Core, Theme::Fortress) => [BLACK, PURPLE, ORCHID],
        (BossKind::Carrier, Theme::Outpost) => [BLACK, TEAL, MINT],
        (BossKind::Carrier, Theme::Refinery) => [BLACK, FOREST, LIME],
        (BossKind::Carrier, Theme::Fortress) => [BLACK, RUST, SAND],
        (BossKind::Lancer, Theme::Outpost) => [BLACK, PURPLE, LAVENDER],
        (BossKind::Lancer, Theme::Refinery) => [BLACK, MAROON, SALMON],
        (BossKind::Lancer, Theme::Fortress) => [BLACK, TEAL, MINT],
    }
}

/// A boss's second form: angry warm armour by its kind.
pub fn boss_mk2(kind: BossKind) -> Palette {
    match kind {
        BossKind::Core => [RUST, SCARLET, SALMON],
        BossKind::Carrier => [MAROON, RED, SALMON],
        BossKind::Lancer => [UMBER, COPPER, SAND],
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

/// A champion's tint: a palette swap of its armour.
pub fn tinted(armour: Palette, tint: Option<Tint>) -> Palette {
    match tint {
        None => armour,
        Some(Tint::Ember) => [BLACK, SCARLET, GOLD],
        Some(Tint::Quick) => [BLACK, TEAL, ICE],
        Some(Tint::Gilt) => [BLACK, BROWN, CREAM],
    }
}
