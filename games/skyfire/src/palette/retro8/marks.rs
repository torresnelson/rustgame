//! Retro8 mark and icon palettes: the item icons, the HUD icons, the
//! route nodes, the hangar's bay icons and medals, the sigils, the
//! lamp, the crown, the pips and the SURGE band.
//!
//! Every palette is `[dark, mid, light]` in master colours. None wears
//! MAGENTA, ORCHID, LAVENDER or INDIGO: those are the enemy bullets'
//! alone (rule B4, `plans/claude/skyfire-retro8.md` option A), so the
//! violet items wear PURPLE and DEEP_VIOLET with a cool or warm light.
//!
//! Owner: F6 (marks and icons), `plans/claude/skyfire-retro8.md`
//! phase 1.

use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{Item, Node, Tint};

pub const FUSION: Palette = [UMBER, GOLD, CREAM];
pub const COOLANT: Palette = [NAVY, AZURE, ICE];
pub const HEAVY: Palette = [SLATE, GREY, SILVER];
pub const NEEDLE: Palette = [FOREST, LEAF, LIME];
pub const SHATTER: Palette = [MAROON, SCARLET, SALMON];
/// A violet chip, its target ring ice.
pub const SEEKER: Palette = [DEEP_VIOLET, PURPLE, ICE];
pub const PULSE: Palette = [BLUE, SKY, ICE];
/// An hourglass of sand.
pub const DILATOR: Palette = [UMBER, SAND, CREAM];
pub const LANCE: Palette = [NAVY, SKY, WHITE];
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
pub const MISSILE: Palette = [RUST, RED, WHITE];
pub const RAIL: Palette = [SLATE, TEAL, MINT];
pub const DEFLECTOR: Palette = [BLUE, AZURE, ICE];
pub const WING: Palette = [GREY, SILVER, WHITE];
pub const DRONE: Palette = [FOREST, GREEN, MINT];
pub const AFTERBURNER: Palette = [RUST, COPPER, GOLD];
pub const MICRO: Palette = [DEEP_VIOLET, PURPLE, SILVER];
pub const ARC: Palette = [NAVY, AZURE, WHITE];
pub const THERMITE: Palette = [RUST, SCARLET, GOLD];
pub const PLATING: Palette = [UMBER, BROWN, SAND];
/// A red clock, its hands cream.
pub const OVERCLOCK: Palette = [MAROON, RED, CREAM];
pub const PHASE: Palette = [DEEP_VIOLET, PURPLE, WHITE];
pub const SALVAGE: Palette = [UMBER, COPPER, SAND];
pub const SCANNER: Palette = [FOREST, TEAL, LIME];
pub const SPARE: Palette = [SLATE, GREY, GOLD];
pub const MAGNET: Palette = [MAROON, RED, SILVER];
/// Glass: a grey-blue crystal lit ice and white.
pub const GLASS: Palette = [GUNMETAL, ICE, WHITE];
/// A red core, its heat gold.
pub const HOT_CORE: Palette = [MAROON, RED, GOLD];
pub const MARKET: Palette = [DEEP_VIOLET, PURPLE, LIME];
pub const REFIT: Palette = [TEAL, MINT, WHITE];
pub const REFILL: Palette = [RUST, GOLD, CREAM];

/// A ship left, for the LIVES box.
pub const LIFE: Palette = [BLUE, SILVER, WHITE];
/// A bomb left: bronze.
pub const BOMB: Palette = [UMBER, BRONZE, SAND];
/// A shield held, and the slot with none (a hollow crest or pip in
/// the dim night steps: the slot reads by shape, not colour alone).
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
pub const SHIELD_EMPTY: Palette = [NIGHT, STAR_FAR, DIM];

/// Route cards: fights warm, docks cool or gold.
pub const fn node(node: Node) -> Palette {
    match node {
        Node::Normal => [MAROON, RED, SALMON],
        Node::Hard => [RUST, SCARLET, GOLD],
        Node::Nest => [FOREST, LEAF, LIME],
        Node::Treasure => [BROWN, GOLD, CREAM],
        Node::Shop => [NAVY, SKY, WHITE],
        Node::Derelict => [SLATE, GREY, SILVER],
        Node::Repair => [FOREST, GREEN, MINT],
        Node::Beacon => [BROWN, GOLD, WHITE],
        Node::Boss => [BLACK, RED, WHITE],
    }
}

/// CHART's and DAILY's icons, LOG's bars.
pub const ICON_COOL: Palette = [GREY, SKY, WHITE];
/// MEDALS' icon and SETUP's speaker.
pub const ICON_METAL: Palette = [GREY, SILVER, WHITE];
/// An earned medal, the full rack, the pinned goal's flag.
pub const MEDAL_GOLD: Palette = [BROWN, GOLD, CREAM];
/// The win marks on the launch deck.
pub const WIN_MARK: Palette = [NAVY, SKY, WHITE];

/// A fracture sigil's plate: a night-dark body, its shaded rim star
/// grey, its lit rim gunmetal (the boss hulls' plate, cooled).
pub const FRACTURE_PLATE: Palette = [NIGHT, STAR_FAR, GUNMETAL];
/// A fracture's glyph: a hot scarlet lit salmon, its drop shadow black.
pub const FAULT: Palette = [BLACK, SCARLET, SALMON];
/// A fracture's rank pip, in the glyph's heat.
pub const RANK: Palette = [RUST, SCARLET, SALMON];
/// A synergy sigil's hexagon: a slate well, a teal shaded rim, a mint
/// lit rim (an aqua no other mark wears).
pub const SYNERGY_PLATE: Palette = [SLATE, TEAL, MINT];
/// A synergy's glyph: mint lit white, its drop shadow black.
pub const LINK: Palette = [BLACK, MINT, WHITE];
/// The assist tag: a light steel label (never a fracture's dark plate
/// or a boon's gold).
pub const ASSIST: Palette = [GREY, SILVER, WHITE];
/// The assist tag's ink: its eyelet and letter, black.
pub const ASSIST_INK: Palette = [BLACK, GREY, WHITE];
/// The beacon card's icon.
pub const BEACON_ICON: Palette = [BROWN, GOLD, WHITE];
/// The NO-HIT lamp's bezel: boss-plate greys.
pub const LAMP_BEZEL: Palette = [BLACK, GUNMETAL, SILVER];
/// The lamp's lens, lit: the NO-HIT word's gold, a white glint.
pub const LAMP_LIT: Palette = [BROWN, GOLD, WHITE];
/// The lamp's lens, out: dead dark glass.
pub const LAMP_OUT: Palette = [BLACK, NIGHT, DIM];
/// The boss plate's armour pip: plate greys, the nearest lame white.
pub const ARMOUR: Palette = [GUNMETAL, SILVER, WHITE];
/// The SURGE warning band: the warning plate's bronze and brown, its
/// lightest (BROWN) darker than any bullet's body, never a bullet hue.
pub const SURGE: Palette = [UMBER, BRONZE, BROWN];
/// The champion's crown before a tint is known: boss-plate greys.
pub const CROWN: Palette = [NIGHT, GUNMETAL, SILVER];

/// The champion crown in its tint (a palette swap of one art), or the
/// plate greys of [`CROWN`] before a tint is known. The bodies stand
/// apart by value as well as hue: EMBER's maroon darkest, QUICK's
/// azure, GILT's gold lightest.
pub const fn crown(tint: Option<Tint>) -> Palette {
    match tint {
        Some(Tint::Ember) => [RUST, MAROON, SALMON],
        Some(Tint::Quick) => [NAVY, AZURE, ICE],
        Some(Tint::Gilt) => [BROWN, GOLD, CREAM],
        None => CROWN,
    }
}

/// An item's icon palette.
pub fn icon(item: Item) -> Palette {
    match item {
        Item::FusionCell => FUSION,
        Item::CoolantLoop => COOLANT,
        Item::HeavySlugs => HEAVY,
        Item::NeedleRounds => NEEDLE,
        Item::ShatterShells => SHATTER,
        Item::SeekerChip => SEEKER,
        Item::PulseWave => PULSE,
        Item::Dilator => DILATOR,
        Item::Lance => LANCE,
        Item::Decoy => DECOY,
        Item::MissileRack => MISSILE,
        Item::RailCoil => RAIL,
        Item::DeflectorRim => DEFLECTOR,
        Item::WingPods => WING,
        Item::EscortDrone => DRONE,
        Item::Afterburner => AFTERBURNER,
        Item::MicroHull => MICRO,
        Item::ArcEmitter => ARC,
        Item::ThermiteTips => THERMITE,
        Item::ReactivePlating => PLATING,
        Item::Overclock => OVERCLOCK,
        Item::PhaseShunt => PHASE,
        Item::SalvageRig => SALVAGE,
        Item::WreckScanner => SCANNER,
        Item::SpareParts => SPARE,
        Item::ScrapMagnet => MAGNET,
        Item::GlassReactor => GLASS,
        Item::HotCore => HOT_CORE,
        Item::BlackMarket => MARKET,
        Item::ShieldRefit => REFIT,
        Item::BombRefill => REFILL,
    }
}
