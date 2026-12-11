//! Retro8 mark and icon palettes: the item icons, the HUD icons, the
//! route nodes, the hangar's bay icons and medals, the sigils, the
//! lamp, the crown, the pips and the SURGE band.
//!
//! Owner: F6 (marks and icons), `plans/claude/skyfire-retro8.md`
//! phase 1.

use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{Item, Node};

pub const FUSION: Palette = [UMBER, GOLD, CREAM];
pub const COOLANT: Palette = [NAVY, AZURE, ICE];
pub const HEAVY: Palette = [SLATE, GREY, SILVER];
pub const NEEDLE: Palette = [FOREST, LEAF, LIME];
pub const SHATTER: Palette = [MAROON, SCARLET, SALMON];
pub const SEEKER: Palette = [PURPLE, MAGENTA, ORCHID];
pub const PULSE: Palette = [BLUE, SKY, ICE];
pub const DILATOR: Palette = [INDIGO, LAVENDER, WHITE];
pub const LANCE: Palette = [NAVY, SKY, WHITE];
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
pub const MISSILE: Palette = [RUST, RED, WHITE];
pub const RAIL: Palette = [SLATE, TEAL, MINT];
pub const DEFLECTOR: Palette = [BLUE, AZURE, ICE];
pub const WING: Palette = [GREY, SILVER, WHITE];
pub const DRONE: Palette = [FOREST, GREEN, MINT];
pub const AFTERBURNER: Palette = [RUST, COPPER, GOLD];
pub const MICRO: Palette = [DEEP_VIOLET, INDIGO, LAVENDER];
pub const ARC: Palette = [NAVY, AZURE, WHITE];
pub const THERMITE: Palette = [RUST, SCARLET, GOLD];
pub const PLATING: Palette = [UMBER, BROWN, SAND];
pub const OVERCLOCK: Palette = [MAROON, MAGENTA, ORCHID];
pub const PHASE: Palette = [PURPLE, ORCHID, WHITE];
pub const SALVAGE: Palette = [UMBER, COPPER, SAND];
pub const SCANNER: Palette = [FOREST, TEAL, LIME];
pub const SPARE: Palette = [SLATE, GREY, GOLD];
pub const MAGNET: Palette = [MAROON, RED, SILVER];
pub const GLASS: Palette = [DEEP_VIOLET, LAVENDER, WHITE];
pub const HOT_CORE: Palette = [MAROON, MAGENTA, LIME];
pub const MARKET: Palette = [DEEP_VIOLET, PURPLE, LIME];
pub const REFIT: Palette = [TEAL, MINT, WHITE];
pub const REFILL: Palette = [RUST, GOLD, CREAM];

/// A ship left, for the LIVES box.
pub const LIFE: Palette = [BLUE, SILVER, WHITE];
/// A bomb left: bronze.
pub const BOMB: Palette = [UMBER, BRONZE, SAND];
/// A shield held, and the slot with none.
pub const SHIELD: Palette = [BLUE, SKY, WHITE];
pub const SHIELD_EMPTY: Palette = [MIDNIGHT, DUSK, DUSK];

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
/// A fracture sigil's plate and glyph (placeholder: F6 picks).
pub const FRACTURE: Palette = [BLACK, GUNMETAL, SCARLET];
/// A synergy sigil (placeholder).
pub const SYNERGY: Palette = [SLATE, TEAL, MINT];
/// The assist tag: a light label.
pub const ASSIST: Palette = [GREY, SILVER, WHITE];
/// The beacon card's icon.
pub const BEACON_ICON: Palette = [BROWN, GOLD, WHITE];
/// The NO-HIT lamp, lit and out.
pub const LAMP_LIT: Palette = [RUST, GOLD, WHITE];
pub const LAMP_OUT: Palette = [BLACK, NIGHT, DIM];
/// The boss plate's armour pip.
pub const ARMOUR: Palette = [GREY, SILVER, WHITE];
/// The SURGE warning band.
pub const SURGE: Palette = [BLACK, MAROON, GOLD];
/// The champion's crown.
pub const CROWN: Palette = [BROWN, GOLD, CREAM];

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
