//! Items. Passives stay for the rest of the run: each one changes the
//! gun's and the ship's numbers ([`Stats`]) or how its shots behave
//! ([`ShotMods`]); the behaviours ride on every shot, fragments included,
//! so they combine on their own (seeking shots that shatter throw seeking
//! shards). The fighter holds one active at a time ([`Slot::Active`]):
//! kills charge it, and a full charge fires it. Curses ([`Slot::Curse`])
//! are passives with a price, found on derelicts. Services (a repair
//! dock's refits, [`Slot::Service`]) are used at once and never held.
//! Items come from pools ([`Pool`]), drawn from each sector's own loot
//! streams ([`LOOT_SALT`]) so the offers depend on the seed and the
//! route picked alone: never twice in a lap, and an item taken never
//! again. Scrap drops are rolled without a generator ([`scrap_roll`]), so
//! they shift nothing.

use crate::{
    DRAG_SPEED, FIRE_COOLDOWN, HP_UNIT, MAX_BOMBS, SHIP_HIT, SHIP_SPEED, SHOT_H, SHOT_SPEED, SHOT_W,
};
use fastrand::Rng;

/// Mixed into the lap's seed for each sector's loot streams, so item
/// offers do not shift with what happened in the fights.
pub const LOOT_SALT: u64 = 0x51A7_7A6E_C0DE_1005;
/// The draw sites, each with its own stream in a sector: the boss's pods,
/// a freighter's cargo, a dock's items and a shop's service.
pub const LOOT_BOSS: u64 = 1;
pub const LOOT_CARGO: u64 = 2;
pub const LOOT_DOCK: u64 = 3;
pub const LOOT_SERVICE: u64 = 4;
/// Mixed into the run's seed and an enemy's id for its scrap roll.
pub const SCRAP_SALT: u64 = 0x5C4A_9D20_77E1_B0B5;
/// Mixed into the run's seed and a wave's number for its wipe award
/// roll, and for SALVAGE's second roll.
pub const WIPE_SALT: u64 = 0x3A9E_11F0_5D2C_7B47;
pub const SALVAGE_SALT: u64 = 0x6B04_C3E9_A871_2F5D;

/// A plain shot's damage (one hit point).
pub const SHOT_DAMAGE: u32 = HP_UNIT;
/// The gun's limits, whatever the items: damage in tenths of a hit point,
/// steps between volleys, shot speed and shot size in px.
pub const DAMAGE_MIN: u32 = 5;
pub const DAMAGE_MAX: u32 = 40;
pub const COOLDOWN_MIN: u32 = 3;
pub const COOLDOWN_MAX: u32 = 12;
pub const SHOT_SPEED_MIN: f32 = 5.0;
pub const SHOT_SPEED_MAX: f32 = 14.0;
pub const SHOT_W_MIN: f32 = 1.0;
pub const SHOT_W_MAX: f32 = 6.0;
pub const SHOT_H_MIN: f32 = 4.0;
pub const SHOT_H_MAX: f32 = 16.0;
/// Enemies a shot can pass through, fragments a hit can make, and how far
/// a seeking shot can turn in a step (radians).
pub const PIERCE_MAX: u32 = 3;
pub const SPLIT_MAX: u32 = 2;
pub const HOMING_MAX: f32 = 0.1;
/// The ship's limits: its hit core's radius, its key speed and its drag
/// speed (px, px per step).
pub const HIT_MIN: f32 = 2.0;
pub const HIT_MAX: f32 = 3.0;
pub const SPEED_MIN: f32 = 2.0;
pub const SPEED_MAX: f32 = 3.5;
pub const DRAG_MAX: f32 = 6.0;
/// At most this many shots in a volley, the gun's and the wing shots together.
pub const MAX_VOLLEY: u32 = 9;
/// Escort drones at most, charge a kill gives at most, and extra steps of
/// blinking after a hit at most.
pub const DRONES_MAX: u32 = 3;
pub const CHARGE_GAIN_MAX: u32 = 2;
pub const GRACE_MAX: u32 = 120;
/// SALVAGE at most: each point gives a wipe that rolled nothing a
/// [`SALVAGE_SHARE`] chance of scrap after all.
pub const SALVAGE_MAX: u32 = 3;
pub const SALVAGE_SHARE: f32 = 0.1;
/// GLASS REACTOR's damage factor.
pub const GLASS_DAMAGE_MUL: f32 = 2.0;
/// HOT CORE's factor on enemy bullet speed, and the most any items make
/// it: `BULLET_SPEED_MAX * 1.15 = 3.22` px per step, still well under the
/// contact distance per part (`per_part_motion`).
pub const HOT_BULLET_MUL: f32 = 1.15;
pub const BULLET_MUL_MAX: f32 = 1.15;
/// BLACK MARKET: scrap per drop, the bombs the ship can carry, and the
/// shop prices as a fraction (`MARKET_PRICE.0 / MARKET_PRICE.1`).
pub const MARKET_SCRAP: u32 = 2;
pub const MARKET_BOMBS: u32 = 2;
pub const MARKET_PRICE: (u32, u32) = (3, 5);

/// The items: passives first, then the actives, more passives, the
/// curses and the services.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// More damage.
    FusionCell,
    /// A faster gun.
    CoolantLoop,
    /// Big, hard shots from a slower gun.
    HeavySlugs,
    /// Thin shots that pass through one enemy.
    NeedleRounds,
    /// Shots that burst into two shards on a hit.
    ShatterShells,
    /// Shots that turn towards enemies, a little slower.
    SeekerChip,
    /// Active: a ring that wipes bullets and hurts what is near.
    PulseWave,
    /// Active: enemies and their bullets at half speed for a while.
    Dilator,
    /// Active: a beam straight up that hurts all in it for a while.
    Lance,
    /// Active: a dummy the enemy guns aim at instead of the ship.
    Decoy,
    /// Active: a fan of seeking missiles.
    MissileRack,
    /// Faster, harder shots.
    RailCoil,
    /// A fresh shield at the start of every sector (from `SHIELD_LAP`,
    /// while the lap has free shields left).
    DeflectorRim,
    /// Two more shots, straight up from the wings.
    WingPods,
    /// A drone that flies beside the ship and fires with it.
    EscortDrone,
    /// A faster ship.
    Afterburner,
    /// A smaller hit core, a slower ship.
    MicroHull,
    /// Hits jump to one more enemy nearby.
    ArcEmitter,
    /// Hits set enemies burning.
    ThermiteTips,
    /// A free pulse whenever the ship is hit.
    ReactivePlating,
    /// Kills charge the active twice as fast.
    Overclock,
    /// Longer blinking after a hit.
    PhaseShunt,
    /// Wiped-out waves pay more often (SALVAGE +1).
    SalvageRig,
    /// Two bombs and a shield, once.
    SpareParts,
    /// Pulls drops in to the ship.
    ScrapMagnet,
    /// Curse: double damage, but the ship can never hold a shield.
    GlassReactor,
    /// Curse: a faster gun, but faster enemy bullets.
    HotCore,
    /// Curse: double scrap and cheap shops, but only two bombs.
    BlackMarket,
    /// Service: the shield back on.
    ShieldRefit,
    /// Service: bombs back up to `START_BOMBS`.
    BombRefill,
    /// Wiped-out waves pay more often (SALVAGE +1).
    WreckScanner,
}

/// Where an item can come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    /// The pair left behind by a fallen boss.
    Boss,
    /// The pod a shot-down freighter drops, and a treasure dock's pair.
    Cargo,
    /// A shop dock's shelves: the plain and good passives and the actives.
    Shop,
    /// A derelict's curses.
    Derelict,
    /// A repair dock's services.
    Repair,
}

/// How an item is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Kept for the run in [`crate::Field::items`].
    Passive,
    /// The one active held ([`crate::Field::active`]), fired once kills
    /// have charged it this much.
    Active { charge: u32 },
    /// A passive with a price, kept like one.
    Curse,
    /// Used at once, never held and never marked seen.
    Service,
}

/// What the player is told about an item, and where it is found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemInfo {
    /// Shown in the pickup banner: at most `NAME_MAX` characters.
    pub name: &'static str,
    /// One line under the name: at most `FLAVOUR_MAX` characters.
    pub flavour: &'static str,
    /// 1 (plain) to 3 (rare): the colour of its pod.
    pub quality: u8,
    pub pools: &'static [Pool],
    pub slot: Slot,
}

/// The longest item name and flavour line that fit the banner.
pub const NAME_MAX: usize = 14;
pub const FLAVOUR_MAX: usize = 18;

impl Item {
    pub const ALL: [Item; 31] = [
        Item::FusionCell,
        Item::CoolantLoop,
        Item::HeavySlugs,
        Item::NeedleRounds,
        Item::ShatterShells,
        Item::SeekerChip,
        Item::PulseWave,
        Item::Dilator,
        Item::Lance,
        Item::Decoy,
        Item::MissileRack,
        Item::RailCoil,
        Item::DeflectorRim,
        Item::WingPods,
        Item::EscortDrone,
        Item::Afterburner,
        Item::MicroHull,
        Item::ArcEmitter,
        Item::ThermiteTips,
        Item::ReactivePlating,
        Item::Overclock,
        Item::PhaseShunt,
        Item::SalvageRig,
        Item::SpareParts,
        Item::ScrapMagnet,
        Item::GlassReactor,
        Item::HotCore,
        Item::BlackMarket,
        Item::ShieldRefit,
        Item::BombRefill,
        Item::WreckScanner,
    ];
    /// The items kept for the run.
    pub const PASSIVES: [Item; 21] = [
        Item::FusionCell,
        Item::CoolantLoop,
        Item::HeavySlugs,
        Item::NeedleRounds,
        Item::ShatterShells,
        Item::SeekerChip,
        Item::RailCoil,
        Item::DeflectorRim,
        Item::WingPods,
        Item::EscortDrone,
        Item::Afterburner,
        Item::MicroHull,
        Item::ArcEmitter,
        Item::ThermiteTips,
        Item::ReactivePlating,
        Item::Overclock,
        Item::PhaseShunt,
        Item::SalvageRig,
        Item::SpareParts,
        Item::ScrapMagnet,
        Item::WreckScanner,
    ];
    /// The items held one at a time and fired with a full charge.
    pub const ACTIVES: [Item; 5] = [
        Item::PulseWave,
        Item::Dilator,
        Item::Lance,
        Item::Decoy,
        Item::MissileRack,
    ];
    /// The passives with a price, found on derelicts.
    pub const CURSES: [Item; 3] = [Item::GlassReactor, Item::HotCore, Item::BlackMarket];
    /// The services, never held and never marked seen.
    pub const SERVICES: [Item; 2] = [Item::ShieldRefit, Item::BombRefill];

    pub fn info(self) -> ItemInfo {
        let (name, flavour, quality) = match self {
            Item::FusionCell => ("FUSION CELL", "DAMAGE UP", 1),
            Item::CoolantLoop => ("COOLANT LOOP", "FIRE RATE UP", 1),
            Item::HeavySlugs => ("HEAVY SLUGS", "BIGGER, SLOWER GUN", 2),
            Item::NeedleRounds => ("NEEDLE ROUNDS", "PIERCES ONE ENEMY", 2),
            Item::ShatterShells => ("SHATTER SHELLS", "SHOTS SPLIT ON HIT", 2),
            Item::SeekerChip => ("SEEKER CHIP", "SHOTS SEEK ENEMIES", 3),
            Item::PulseWave => ("PULSE WAVE", "WIPES NEAR BULLETS", 2),
            Item::Dilator => ("DILATOR", "ENEMIES HALF SPEED", 3),
            Item::Lance => ("LANCE", "A BEAM BURNS AHEAD", 2),
            Item::Decoy => ("DECOY", "GUNS AIM AT DUMMY", 1),
            Item::MissileRack => ("MISSILE RACK", "SEEKING MISSILES", 2),
            Item::RailCoil => ("RAIL COIL", "FAST, HARD SHOTS", 2),
            Item::DeflectorRim => ("DEFLECTOR RIM", "SHIELD EACH SECTOR", 3),
            Item::WingPods => ("WING PODS", "TWO WING GUNS", 2),
            Item::EscortDrone => ("ESCORT DRONE", "A DRONE FIRES TOO", 2),
            Item::Afterburner => ("AFTERBURNER", "A FASTER SHIP", 1),
            Item::MicroHull => ("MICRO HULL", "SMALL CORE. SLOWER", 2),
            Item::ArcEmitter => ("ARC EMITTER", "HITS JUMP TO NEXT", 2),
            Item::ThermiteTips => ("THERMITE TIPS", "HITS BURN ENEMIES", 2),
            Item::ReactivePlating => ("REACTIVE PLATE", "FREE PULSE IF HIT", 2),
            Item::Overclock => ("OVERCLOCK", "FASTER CHARGE", 1),
            Item::PhaseShunt => ("PHASE SHUNT", "LONGER GRACE", 1),
            Item::SalvageRig => ("SALVAGE RIG", "SALVAGE +1", 1),
            Item::WreckScanner => ("WRECK SCANNER", "WIPES PAY MORE", 2),
            Item::SpareParts => ("SPARE PARTS", "TWO BOMBS, SHIELD", 1),
            Item::ScrapMagnet => ("SCRAP MAGNET", "PULLS IN DROPS", 1),
            Item::GlassReactor => ("GLASS REACTOR", "HITS X2. NO SHIELD", 3),
            Item::HotCore => ("HOT CORE", "FASTER GUN+BULLETS", 3),
            Item::BlackMarket => ("BLACK MARKET", "SCRAP X2. 2 BOMBS", 3),
            Item::ShieldRefit => ("SHIELD REFIT", "A FRESH SHIELD", 1),
            Item::BombRefill => ("BOMB REFILL", "BOMBS RESTOCKED", 1),
        };
        let slot = match self {
            Item::PulseWave => Slot::Active { charge: 6 },
            Item::Dilator | Item::Decoy => Slot::Active { charge: 10 },
            Item::Lance => Slot::Active { charge: 8 },
            Item::MissileRack => Slot::Active { charge: 5 },
            Item::GlassReactor | Item::HotCore | Item::BlackMarket => Slot::Curse,
            Item::ShieldRefit | Item::BombRefill => Slot::Service,
            _ => Slot::Passive,
        };
        // Actives and the plainer passives come in cargo and shops too;
        // the rare passives only from a boss; curses only on derelicts and
        // services only at repair docks.
        let pools: &'static [Pool] = match slot {
            Slot::Curse => &[Pool::Derelict],
            Slot::Service => &[Pool::Repair],
            Slot::Passive if quality >= 3 => &[Pool::Boss],
            _ => &[Pool::Boss, Pool::Cargo, Pool::Shop],
        };
        ItemInfo {
            name,
            flavour,
            quality,
            pools,
            slot,
        }
    }

    /// A service, used at once rather than held.
    pub fn is_service(self) -> bool {
        self.info().slot == Slot::Service
    }

    /// Its bit in a set of items (`Field::seen`).
    pub fn bit(self) -> u64 {
        1 << self as u32
    }

    /// Whether it is kept in [`crate::Field::items`] and changes the
    /// [`Stats`].
    pub fn kept(self) -> bool {
        matches!(self.info().slot, Slot::Passive | Slot::Curse)
    }

    /// What it changes: amounts added, then factors multiplied. Actives,
    /// services and spare parts (which act once, when taken) change
    /// nothing.
    fn change(self) -> Change {
        let none = Change::default();
        match self {
            Item::FusionCell => Change {
                damage: 5.0,
                ..none
            },
            Item::CoolantLoop => Change {
                cooldown: -1,
                ..none
            },
            Item::HeavySlugs => Change {
                cooldown: 2,
                damage_mul: 1.6,
                shot_w_mul: 2.0,
                shot_h_mul: 1.5,
                ..none
            },
            Item::NeedleRounds => Change {
                shot_w: -1.0,
                pierce: 1,
                ..none
            },
            Item::ShatterShells => Change { split: 2, ..none },
            Item::SeekerChip => Change {
                shot_speed: -1.0,
                homing: 0.07,
                ..none
            },
            Item::RailCoil => Change {
                shot_speed: 4.0,
                damage: 2.0,
                ..none
            },
            Item::DeflectorRim => Change {
                mantle: true,
                ..none
            },
            Item::WingPods => Change { wings: 2, ..none },
            Item::EscortDrone => Change { drones: 1, ..none },
            Item::Afterburner => Change {
                speed: 0.5,
                drag: 1.0,
                ..none
            },
            Item::MicroHull => Change {
                hit: -1.0,
                speed: -0.5,
                ..none
            },
            Item::ArcEmitter => Change { arc: true, ..none },
            Item::ThermiteTips => Change { burn: true, ..none },
            Item::ReactivePlating => Change {
                plating: true,
                ..none
            },
            Item::Overclock => Change {
                charge_gain: 1,
                ..none
            },
            Item::PhaseShunt => Change { grace: 60, ..none },
            Item::SalvageRig | Item::WreckScanner => Change { salvage: 1, ..none },
            Item::ScrapMagnet => Change {
                magnet: true,
                ..none
            },
            Item::GlassReactor => Change {
                damage_mul: GLASS_DAMAGE_MUL,
                no_shield: true,
                ..none
            },
            Item::HotCore => Change {
                cooldown: -2,
                bullet_mul: HOT_BULLET_MUL,
                ..none
            },
            Item::BlackMarket => Change {
                market: true,
                salvage: 1,
                ..none
            },
            Item::SpareParts
            | Item::ShieldRefit
            | Item::BombRefill
            | Item::PulseWave
            | Item::Dilator
            | Item::Lance
            | Item::Decoy
            | Item::MissileRack => none,
        }
    }
}

/// One item's effect on the gun and the ship.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Change {
    damage: f32,
    cooldown: i32,
    shot_speed: f32,
    shot_w: f32,
    damage_mul: f32,
    shot_w_mul: f32,
    shot_h_mul: f32,
    pierce: u32,
    split: u32,
    homing: f32,
    hit: f32,
    speed: f32,
    drag: f32,
    wings: u32,
    drones: u32,
    arc: bool,
    burn: bool,
    charge_gain: u32,
    grace: u32,
    salvage: u32,
    magnet: bool,
    mantle: bool,
    plating: bool,
    no_shield: bool,
    bullet_mul: f32,
    market: bool,
}

impl Default for Change {
    fn default() -> Self {
        Self {
            damage: 0.0,
            cooldown: 0,
            shot_speed: 0.0,
            shot_w: 0.0,
            damage_mul: 1.0,
            shot_w_mul: 1.0,
            shot_h_mul: 1.0,
            pierce: 0,
            split: 0,
            homing: 0.0,
            hit: 0.0,
            speed: 0.0,
            drag: 0.0,
            wings: 0,
            drones: 0,
            arc: false,
            burn: false,
            charge_gain: 0,
            grace: 0,
            salvage: 0,
            magnet: false,
            mantle: false,
            plating: false,
            no_shield: false,
            bullet_mul: 1.0,
            market: false,
        }
    }
}

/// How a shot behaves, carried by every shot the gun fires and passed on
/// to its fragments.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShotMods {
    /// Enemies it still passes through.
    pub pierce: u32,
    /// Fragments it bursts into on a hit (fragments do not burst again).
    pub split: u32,
    /// How far it turns towards the nearest enemy each step (radians).
    pub homing: f32,
    /// A hit jumps to the nearest other enemy (`ARC_RANGE`, `ARC_SHARE`).
    pub arc: bool,
    /// A hit sets the target burning (`BURN_STEPS`).
    pub burn: bool,
    /// Its hits pass plating (`PLATE`): a RAY bolt's, not its shards'.
    /// No item sets it.
    pub keen: bool,
}

/// The gun and the ship as the held items make them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    /// A shot's damage in tenths of a hit point (`HP_UNIT`).
    pub damage: u32,
    /// Steps between volleys.
    pub cooldown: u32,
    /// Px per step.
    pub shot_speed: f32,
    /// A shot's hit box.
    pub shot_w: f32,
    pub shot_h: f32,
    pub mods: ShotMods,
    /// The ship's hit core's radius.
    pub hit: f32,
    /// The ship's key speed and drag speed, px per step.
    pub speed: f32,
    pub drag: f32,
    /// Extra shots from the wings in each volley.
    pub wings: u32,
    /// Escort drones.
    pub drones: u32,
    /// Charge each kill gives the active.
    pub charge_gain: u32,
    /// Extra steps of blinking after a hit.
    pub grace: u32,
    /// SALVAGE, 0 to [`SALVAGE_MAX`]: what a wiped-out wave's roll
    /// ([`wipe_award`]) gets on top.
    pub salvage: u32,
    /// Drops are pulled in to the ship.
    pub magnet: bool,
    /// A fresh shield at every sector's start.
    pub mantle: bool,
    /// A free pulse when the ship is hit.
    pub plating: bool,
    /// The ship can never hold a shield (GLASS REACTOR).
    pub no_shield: bool,
    /// Enemy bullets' speed factor (HOT CORE), at most `BULLET_MUL_MAX`.
    pub bullet_mul: f32,
    /// Scrap each scrap drop gives (BLACK MARKET doubles it).
    pub scrap_per_drop: u32,
    /// Shop prices cut (BLACK MARKET).
    pub market: bool,
    /// The most bombs the ship can carry.
    pub bombs_max: u32,
}

impl Default for Stats {
    fn default() -> Self {
        Self::from_items(&[])
    }
}

impl Stats {
    /// The gun with these items: every amount added to the plain gun's,
    /// then every factor multiplied in, then each number kept inside its
    /// limits. Sums and products do not care about order, and the items
    /// are sorted first, so the same items always make the same gun.
    /// Actives and services are left out.
    pub fn from_items(items: &[Item]) -> Self {
        let mut items: Vec<Item> = items.iter().copied().filter(|i| i.kept()).collect();
        items.sort();
        let mut sum = Change::default();
        for change in items.iter().map(|item| item.change()) {
            sum.damage += change.damage;
            sum.cooldown += change.cooldown;
            sum.shot_speed += change.shot_speed;
            sum.shot_w += change.shot_w;
            sum.pierce += change.pierce;
            sum.split += change.split;
            sum.homing += change.homing;
            sum.hit += change.hit;
            sum.speed += change.speed;
            sum.drag += change.drag;
            sum.wings += change.wings;
            sum.drones += change.drones;
            sum.arc |= change.arc;
            sum.burn |= change.burn;
            sum.charge_gain += change.charge_gain;
            sum.grace += change.grace;
            sum.salvage += change.salvage;
            sum.magnet |= change.magnet;
            sum.mantle |= change.mantle;
            sum.plating |= change.plating;
            sum.no_shield |= change.no_shield;
            sum.market |= change.market;
        }
        for change in items.iter().map(|item| item.change()) {
            sum.damage_mul *= change.damage_mul;
            sum.shot_w_mul *= change.shot_w_mul;
            sum.shot_h_mul *= change.shot_h_mul;
            sum.bullet_mul *= change.bullet_mul;
        }
        let damage = (SHOT_DAMAGE as f32 + sum.damage) * sum.damage_mul;
        Self {
            damage: (damage.round() as u32).clamp(DAMAGE_MIN, DAMAGE_MAX),
            cooldown: (FIRE_COOLDOWN as i32 + sum.cooldown)
                .clamp(COOLDOWN_MIN as i32, COOLDOWN_MAX as i32) as u32,
            shot_speed: (SHOT_SPEED + sum.shot_speed).clamp(SHOT_SPEED_MIN, SHOT_SPEED_MAX),
            shot_w: ((SHOT_W + sum.shot_w) * sum.shot_w_mul).clamp(SHOT_W_MIN, SHOT_W_MAX),
            shot_h: (SHOT_H * sum.shot_h_mul).clamp(SHOT_H_MIN, SHOT_H_MAX),
            mods: ShotMods {
                pierce: sum.pierce.min(PIERCE_MAX),
                split: sum.split.min(SPLIT_MAX),
                homing: sum.homing.min(HOMING_MAX),
                arc: sum.arc,
                burn: sum.burn,
                keen: false,
            },
            hit: (SHIP_HIT + sum.hit).clamp(HIT_MIN, HIT_MAX),
            speed: (SHIP_SPEED + sum.speed).clamp(SPEED_MIN, SPEED_MAX),
            drag: (DRAG_SPEED + sum.drag).min(DRAG_MAX),
            wings: sum.wings.min(MAX_VOLLEY - 1),
            drones: sum.drones.min(DRONES_MAX),
            charge_gain: (1 + sum.charge_gain).min(CHARGE_GAIN_MAX),
            grace: sum.grace.min(GRACE_MAX),
            salvage: sum.salvage.min(SALVAGE_MAX),
            magnet: sum.magnet,
            mantle: sum.mantle,
            plating: sum.plating,
            no_shield: sum.no_shield,
            bullet_mul: sum.bullet_mul.clamp(1.0, BULLET_MUL_MAX),
            scrap_per_drop: if sum.market { MARKET_SCRAP } else { 1 },
            market: sum.market,
            bombs_max: if sum.market { MARKET_BOMBS } else { MAX_BOMBS },
        }
    }
}

/// An item from `pool` not in `seen` (offered this lap, or taken), marked
/// seen; `None` when the pool is used up.
pub fn roll(rng: &mut Rng, seen: &mut u64, pool: Pool) -> Option<Item> {
    roll_where(rng, seen, pool, |_| true)
}

/// Like [`roll`], among the items `keep` lets through.
pub fn roll_where(
    rng: &mut Rng,
    seen: &mut u64,
    pool: Pool,
    keep: impl Fn(Item) -> bool,
) -> Option<Item> {
    let open: Vec<Item> = Item::ALL
        .into_iter()
        .filter(|&item| item.info().pools.contains(&pool) && *seen & item.bit() == 0 && keep(item))
        .collect();
    if open.is_empty() {
        return None;
    }
    let item = open[rng.usize(..open.len())];
    *seen |= item.bit();
    Some(item)
}

/// Where the scrap roll of enemy `id` falls in `0..1`: a hash of the run's
/// seed and the id, so drops are the same for the same seed and draw
/// nothing from the generators.
pub fn scrap_roll(seed: u64, id: u32) -> f32 {
    // splitmix64.
    let mut z = (seed ^ SCRAP_SALT ^ id as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// What a wave shot down whole brings ([`wipe_award`]); never power (no
/// gun pod, no item).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Award {
    Nothing,
    /// Scrap drops where the wave's last enemy fell.
    Scrap(u32),
    /// Charge for the active, at once.
    Charge(u32),
    /// A bomb pickup.
    Bomb,
    /// A shield pickup (scrap once a late lap's free shields are gone).
    Shield,
}

/// The wipe award's table: each award up to its bound of the roll
/// (`0..1`). Nothing 45 %, 2 scrap 30 %, 4 scrap 13 %, 2 charge 7 %, a
/// bomb 4 %, a shield 1 %.
pub const WIPE_TABLE: [(f32, Award); 6] = [
    (0.45, Award::Nothing),
    (0.75, Award::Scrap(2)),
    (0.88, Award::Scrap(4)),
    (0.95, Award::Charge(2)),
    (0.99, Award::Bomb),
    (1.0, Award::Shield),
];
/// What SALVAGE turns a roll of nothing into.
pub const SALVAGE_AWARD: Award = Award::Scrap(2);

/// The award for wiping out wave `wave` of the run of `seed` with
/// `salvage` SALVAGE: [`WIPE_TABLE`]'s, or on a roll of nothing a second
/// roll under `SALVAGE_SHARE * salvage` gives [`SALVAGE_AWARD`]. Hashes,
/// like [`scrap_roll`], so they shift nothing.
pub fn wipe_award(seed: u64, wave: u32, salvage: u32) -> Award {
    let roll = scrap_roll(seed ^ WIPE_SALT, wave);
    let award = WIPE_TABLE
        .iter()
        .find(|(bound, _)| roll < *bound)
        .map_or(Award::Shield, |&(_, award)| award);
    let second = scrap_roll(seed ^ SALVAGE_SALT, wave);
    if award == Award::Nothing && second < SALVAGE_SHARE * salvage.min(SALVAGE_MAX) as f32 {
        SALVAGE_AWARD
    } else {
        award
    }
}

/// The pods a fallen boss leaves: a pod's size, where they stop, how fast
/// they come down, how far apart they are, and how close the ship must be
/// to take one.
pub const PEDESTAL_SIZE: f32 = 16.0;
pub const PEDESTAL_Y: f32 = 170.0;
pub const PEDESTAL_SPEED: f32 = 0.8;
pub const PEDESTAL_GAP: f32 = 50.0;
pub const PEDESTAL_REACH: f32 = 12.0;
/// A pod arms once the ship is further than this from it.
pub const PEDESTAL_ARM: f32 = PEDESTAL_REACH + 8.0;

/// A shop's prices in scrap: a service, then items of quality 1, 2, 3.
pub const SERVICE_PRICE: u32 = 15;
pub const PRICES: [u32; 3] = [25, 40, 60];

/// What `item` costs in a shop; a black market (`market`) cuts it to
/// three fifths.
pub fn price(item: Item, market: bool) -> u32 {
    let full = if item.is_service() {
        SERVICE_PRICE
    } else {
        PRICES[(item.info().quality.clamp(1, 3) - 1) as usize]
    };
    if market {
        full * MARKET_PRICE.0 / MARKET_PRICE.1
    } else {
        full
    }
}

/// An item on offer in its pod, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pedestal {
    pub item: Item,
    pub x: f32,
    pub y: f32,
    /// Scrap it costs (0: free).
    pub price: u32,
    /// Pods offered together share a set: taking one takes the others
    /// away.
    pub set: u32,
    /// It can be taken only once the ship has been more than
    /// `PEDESTAL_ARM` px away, so a pod left where the ship is is not
    /// taken straight back.
    pub armed: bool,
}

impl Pedestal {
    /// A free pod of `set`, not armed yet.
    pub fn new(item: Item, x: f32, y: f32, set: u32) -> Self {
        Self {
            item,
            x,
            y,
            price: 0,
            set,
            armed: false,
        }
    }

    /// Come to rest: only then can it be taken, so no pod is taken by
    /// accident as it comes down.
    pub fn stopped(&self) -> bool {
        self.y >= PEDESTAL_Y
    }
}
