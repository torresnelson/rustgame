//! The hi-bit cast's ramps and inks: the enemies, pickups, icons and
//! screens of Skyfire's hi-bit look (`plans/claude/ui/skyfire-hibit-look.md`,
//! sections 3, 4 and 7). Most come from the shared ramps
//! (`sandbox_ui::pixel::ramp`); the ones only Skyfire needs live here,
//! under the same rules (8 steps, 15-bit, luminance rising strictly, dark
//! steps cooler, light steps warmer; a test pins them).
//!
//! Each sprite names its [`Inks`]: digits `0`-`7` take steps of the first
//! ramp, `a`-`h` the second, `p`-`w` the third.

use sandbox_ui::Rgb;
use sandbox_ui::pixel::ramp::{
    BRONZE, CHROME, COPPER, CRIMSON, EMBER, FIRE, GLASS, GOLD, Inks, PLATE, QUICK, Ramp, SKY,
    SMOKE, STEEL, TEAL, THORN, TOXIC,
};
use skyfire_core::{Family, Item, Pickup};

/// Hunters: an acid lime, off the enemy bullets' magenta (rule B4) and
/// apart from the sweepers' green and the pickups' gold.
pub const VENOM: Ramp = [
    (24, 24, 33),
    (49, 57, 24),
    (90, 99, 16),
    (140, 148, 16),
    (181, 189, 24),
    (214, 222, 66),
    (231, 239, 132),
    (247, 247, 198),
];

/// Stackers (round sixteen, 2.7): a cool jade, between the sweepers'
/// toxic green and the gunships' teal, off the pods' gold.
pub const JADE: Ramp = [
    (8, 24, 24),
    (16, 57, 49),
    (16, 99, 74),
    (24, 140, 99),
    (41, 189, 115),
    (90, 214, 148),
    (148, 231, 189),
    (206, 247, 222),
];

/// Wallers (round sixteen, 2.7): an olive armour plate, duller and
/// greener than the hunters' venom, its face light enough to stand off
/// the mid deck steps (its keyline cannot there).
pub const MOSS: Ramp = [
    (16, 24, 24),
    (33, 49, 33),
    (57, 74, 41),
    (90, 107, 49),
    (123, 140, 66),
    (156, 173, 90),
    (189, 206, 132),
    (222, 231, 181),
];

/// Skyfire's own ramps, by name.
#[cfg(test)]
pub const RAMPS: [(&str, Ramp); 3] = [("VENOM", VENOM), ("JADE", JADE), ("MOSS", MOSS)];

/// A hit flash: every step of a sprite raised to the light end of the
/// near-white champion ramp, its shading kept. Not a ramp of its own (it
/// does not rise strictly): a swap for all three of a sprite's inks.
pub const FLASH: Ramp = [
    QUICK[4], QUICK[4], QUICK[5], QUICK[5], QUICK[6], QUICK[6], QUICK[7], QUICK[7],
];

/// A sprite's inks hit-flashed: all three ramps [`FLASH`].
pub const FLASHED: Inks = [FLASH, FLASH, FLASH];

/// An unused third ramp (a sprite of two ramps names one anyway).
const NONE: Ramp = CHROME;

/// Darts: crimson blades, a chrome canopy. The art keeps its blades on
/// steps 3 to 5 and step 1 for the shadow rim (steps 1 and 2 fall under
/// 3:1 on the sky under deuteranopia).
pub const DART: Inks = [CRIMSON, CHROME, NONE];

/// Sweepers: a toxic disc, a chrome dome.
pub const SWEEPER: Inks = [TOXIC, CHROME, NONE];

/// Hunters: venom prongs, an ember eye.
pub const HUNTER: Inks = [VENOM, EMBER, NONE];

/// Gunships: teal hull, chrome armour.
pub const GUNSHIP: Inks = [TEAL, CHROME, NONE];

/// Turrets: a bronze emplacement round an ember core.
pub const TURRET: Inks = [BRONZE, EMBER, NONE];

/// Freighters: bronze crates on a chrome frame.
pub const FREIGHTER: Inks = [BRONZE, CHROME, NONE];

/// Mine layers: copper, their mine bay ember.
pub const LAYER: Inks = [COPPER, EMBER, NONE];

/// Stackers: a jade stack of plates, an ember nose (it glows before a
/// stack of shots).
pub const STACKER: Inks = [JADE, EMBER, NONE];

/// A STACKER's lead glare (added light at its nose before a stack):
/// a cross of muzzle fire, orange gold, its core warming to white over
/// the stacker's jade. FIRE light (the gun about to go off), never the
/// enemy bullets' ROSE or VIOLET, nor the pinks of the EMBER lens.
pub const LEAD_ARM: Rgb = FIRE[4];
pub const LEAD_CORE: Rgb = FIRE[7];

/// An elite's ward while it holds: a ring of added sky-blue light (the
/// shield's colour) round a dark mixed keyline ring, both on the fine
/// grid.
pub const WARD_RIM: Rgb = GLASS[6];

/// Wallers: a moss slab between chrome towers, its ports lit chrome.
pub const WALLER: Inks = [MOSS, CHROME, NONE];

/// The escort drones: the fighter's steel, a glass eye.
pub const DRONE: Inks = [STEEL, GLASS, NONE];

/// The decoy: a gold ghost of the fighter.
pub const DECOY: Inks = [GOLD, CHROME, NONE];

/// `ramp` moved `by` steps (up lighter, down darker), held at its
/// ends: a palette swap that keeps a sprite's shading but sets its face
/// a step or two off another sprite's of the same ramp.
pub const fn shifted(ramp: Ramp, by: i32) -> Ramp {
    let mut out = ramp;
    let mut i = 0;
    while i < 8 {
        let step = i as i32 + by;
        let step = if step < 0 {
            0
        } else if step > 7 {
            7
        } else {
            step
        };
        out[i] = ramp[step as usize];
        i += 1;
    }
    out
}

/// The pods, by what they hold. The face (step 5 in the art) of each is
/// a colour apart from the others' under deuteranopia and protanopia
/// too, and light enough that the pod's darkest step, its letter, reads
/// on it at 4.5:1: the FAN gold, the RAY glass blue, the HOUND chrome
/// (each its gun's colour), the shield a pale green, the bomb bronze.
pub const POD_FAN: Inks = [shifted(GOLD, -1), NONE, NONE];
pub const POD_RAY: Inks = [shifted(GLASS, -2), NONE, NONE];
pub const POD_HOUND: Inks = [CHROME, NONE, NONE];
pub const POD_SHIELD: Inks = [shifted(THORN, 1), NONE, NONE];
pub const POD_BOMB: Inks = [shifted(BRONZE, -1), NONE, NONE];
/// Scrap: a bronze plate with a white glint.
pub const SCRAP: Inks = [BRONZE, NONE, NONE];

/// A pickup's inks.
pub fn pod(item: Pickup) -> Inks {
    match item {
        Pickup::Gun(Family::Fan) => POD_FAN,
        Pickup::Gun(Family::Ray) => POD_RAY,
        Pickup::Gun(Family::Hound) => POD_HOUND,
        Pickup::Shield => POD_SHIELD,
        Pickup::Bomb => POD_BOMB,
        Pickup::Scrap => SCRAP,
    }
}

/// A pod's face: the colour it reads as.
#[cfg(test)]
pub fn pod_body(item: Pickup) -> Rgb {
    pod(item)[0][5]
}

/// A pod's letter: its darkest step.
#[cfg(test)]
pub fn pod_letter(item: Pickup) -> Rgb {
    pod(item)[0][0]
}

/// An item's icon's inks: its own ramp (a second for an accent, a
/// spark or a cursed glow). Icons of one ramp differ by their shape.
pub fn icon(item: Item) -> Inks {
    match item {
        Item::FusionCell => [GOLD, NONE, NONE],
        Item::CoolantLoop => [GLASS, NONE, NONE],
        Item::HeavySlugs => [CHROME, NONE, NONE],
        Item::NeedleRounds => [THORN, NONE, NONE],
        Item::ShatterShells => [EMBER, NONE, NONE],
        Item::SeekerChip => [CRIMSON, NONE, NONE],
        Item::PulseWave => [GLASS, NONE, NONE],
        Item::Dilator => [PLATE, NONE, NONE],
        Item::Lance => [GLASS, NONE, NONE],
        Item::Decoy => [GOLD, NONE, NONE],
        Item::MissileRack => [EMBER, NONE, NONE],
        Item::RailCoil => [TEAL, NONE, NONE],
        Item::DeflectorRim => [STEEL, NONE, NONE],
        Item::WingPods => [CHROME, NONE, NONE],
        Item::EscortDrone => [THORN, NONE, NONE],
        Item::Afterburner => [COPPER, GOLD, NONE],
        Item::MicroHull => [PLATE, NONE, NONE],
        Item::ArcEmitter => [GLASS, NONE, NONE],
        Item::ThermiteTips => [EMBER, GOLD, NONE],
        Item::ReactivePlating => [BRONZE, NONE, NONE],
        Item::Overclock => [EMBER, NONE, NONE],
        Item::PhaseShunt => [PLATE, NONE, NONE],
        Item::SalvageRig => [COPPER, NONE, NONE],
        Item::WreckScanner => [TEAL, THORN, NONE],
        Item::SpareParts => [CHROME, GOLD, NONE],
        Item::ScrapMagnet => [CRIMSON, CHROME, NONE],
        Item::GlassReactor => [PLATE, NONE, NONE],
        Item::HotCore => [COPPER, THORN, NONE],
        Item::BlackMarket => [SMOKE, THORN, NONE],
        Item::ShieldRefit => [TEAL, NONE, NONE],
        Item::BombRefill => [GOLD, NONE, NONE],
    }
}

/// A ship left: the fighter's steel and glass.
pub const LIFE: Inks = [STEEL, GLASS, NONE];
/// The shield's slot with none held, on a late lap: the sky's dark.
pub const SHIELD_EMPTY: Inks = [SKY, NONE, NONE];

/// A panel's frame (spec section 7): lit steel on its top and left
/// edges, shaded steel on its bottom and right, a glass line inside.
pub const FRAME_LIT: Rgb = STEEL[6];
pub const FRAME_SHADE: Rgb = STEEL[3];
pub const FRAME_INNER: Rgb = GLASS[3];

/// The lower rows of white values at scale 2 and up: a two-row
/// metal gradient, white above, light steel below (spec section 7).
pub const VALUE_FOOT: Rgb = STEEL[6];

/// A banner's plate (spec section 7): a two-step body (lighter at the
/// top), its light rim and the mid line under it, and hazard stripes
/// for a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plate {
    pub body: [Rgb; 2],
    pub rim: Rgb,
    pub mid: Rgb,
    pub stripes: Option<Rgb>,
}

/// News, sector titles, records: dark steel, a lit steel rim.
pub const PLATE_PLAIN: Plate = Plate {
    body: [STEEL[1], STEEL[0]],
    rim: STEEL[6],
    mid: STEEL[4],
    stripes: None,
};
/// An item's name: deep gold, the pods' gold rim.
pub const PLATE_ITEM: Plate = Plate {
    body: [GOLD[1], GOLD[0]],
    rim: GOLD[5],
    mid: GOLD[3],
    stripes: None,
};
/// WARNING: bronze and black hazard stripes (never the bullets' rose:
/// rule B4), a lit bronze rim.
pub const PLATE_WARNING: Plate = Plate {
    body: [BRONZE[3], BRONZE[2]],
    rim: BRONZE[6],
    mid: BRONZE[4],
    stripes: Some((0, 0, 0)),
};

/// A marked enemy (it drops an item) wears gold for its first ramp.
pub fn marked(inks: Inks) -> Inks {
    [GOLD, inks[1], inks[2]]
}

/// An elite's rim, outside its keyline: a pale lavender steel.
pub const ELITE_RIM: Rgb = PLATE[6];

/// A plated heavy's rim along its underside, two fine pixels deep: a
/// cool light metal no plated kind wears.
pub const PLATE_RIM: Rgb = CHROME[6];
