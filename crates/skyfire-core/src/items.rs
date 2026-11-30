//! Items: passive upgrades that stay for the rest of the run. Each one
//! changes the gun's numbers ([`Stats`]) or how its shots behave
//! ([`ShotMods`]); the behaviours ride on every shot, fragments included,
//! so they combine on their own (seeking shots that shatter throw seeking
//! shards). Items come from pools ([`Pool`]), drawn with the run's own
//! loot generator so the offers depend on the seed alone, and never twice
//! in a run.

use crate::{FIRE_COOLDOWN, HP_UNIT, SHOT_H, SHOT_SPEED, SHOT_W};
use fastrand::Rng;

/// Mixed into the run's seed for the loot generator, so item offers do
/// not shift with what happened in the fights.
pub const LOOT_SALT: u64 = 0x51A7_7A6E_C0DE_1005;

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

/// The passive items.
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
}

/// Where an item can come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    /// The pair left behind by a fallen boss.
    Boss,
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
}

/// The longest item name and flavour line that fit the banner.
pub const NAME_MAX: usize = 14;
pub const FLAVOUR_MAX: usize = 34;

impl Item {
    pub const ALL: [Item; 6] = [
        Item::FusionCell,
        Item::CoolantLoop,
        Item::HeavySlugs,
        Item::NeedleRounds,
        Item::ShatterShells,
        Item::SeekerChip,
    ];

    pub fn info(self) -> ItemInfo {
        let (name, flavour, quality) = match self {
            Item::FusionCell => ("FUSION CELL", "HOTTER BOLTS. DAMAGE UP", 1),
            Item::CoolantLoop => ("COOLANT LOOP", "COLD BARRELS. FIRE RATE UP", 1),
            Item::HeavySlugs => ("HEAVY SLUGS", "BIG HARD SHOTS. SLOWER GUN", 2),
            Item::NeedleRounds => ("NEEDLE ROUNDS", "THIN SHOTS PIERCE ONE ENEMY", 2),
            Item::ShatterShells => ("SHATTER SHELLS", "SHOTS BURST INTO SHARDS", 2),
            Item::SeekerChip => ("SEEKER CHIP", "SHOTS TURN TOWARDS ENEMIES", 3),
        };
        ItemInfo {
            name,
            flavour,
            quality,
            pools: &[Pool::Boss],
        }
    }

    /// Its bit in a set of items (`Field::seen`).
    pub fn bit(self) -> u64 {
        1 << self as u32
    }

    /// What it changes: amounts added, then factors multiplied.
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
        }
    }
}

/// One item's effect on the gun.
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
}

/// The gun as the held items make it.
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
    pub fn from_items(items: &[Item]) -> Self {
        let mut items = items.to_vec();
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
        }
        for change in items.iter().map(|item| item.change()) {
            sum.damage_mul *= change.damage_mul;
            sum.shot_w_mul *= change.shot_w_mul;
            sum.shot_h_mul *= change.shot_h_mul;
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
            },
        }
    }
}

/// An item from `pool` that this run has not seen, marked seen; `None`
/// when the pool is used up.
pub fn roll(rng: &mut Rng, seen: &mut u64, pool: Pool) -> Option<Item> {
    let open: Vec<Item> = Item::ALL
        .into_iter()
        .filter(|item| item.info().pools.contains(&pool) && *seen & item.bit() == 0)
        .collect();
    if open.is_empty() {
        return None;
    }
    let item = open[rng.usize(..open.len())];
    *seen |= item.bit();
    Some(item)
}

/// The pods a fallen boss leaves: a pod's size, where they stop, how fast
/// they come down, how far apart they are, and how close the ship must be
/// to take one.
pub const PEDESTAL_SIZE: f32 = 16.0;
pub const PEDESTAL_Y: f32 = 170.0;
pub const PEDESTAL_SPEED: f32 = 0.8;
pub const PEDESTAL_GAP: f32 = 50.0;
pub const PEDESTAL_REACH: f32 = 12.0;

/// An item on offer in its pod, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pedestal {
    pub item: Item,
    pub x: f32,
    pub y: f32,
}

impl Pedestal {
    /// Come to rest: only then can it be taken, so no pod is taken by
    /// accident as it comes down.
    pub fn stopped(&self) -> bool {
        self.y >= PEDESTAL_Y
    }
}
