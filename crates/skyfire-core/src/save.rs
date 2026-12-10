//! The gate save (round sixteen, `plans/claude/skyfire-round16.md`, 2.5 and
//! section 3): a run written at each gate and on DIVE, as one line
//! of text, so a closed tab can resume it.
//!
//! - **At a gate** ([`Field::gate_save`]): the run as it waits, the boon
//!   taken if any. Resuming it costs nothing.
//! - **In flight** ([`Field::flight_save`]): just after DIVE, the boon and
//!   the fracture applied. Resuming flies the next zone from its start
//!   and costs a ship; with one ship left it resumes at the gate, the
//!   boon used and the fracture card back on offer.
//! - **Rebuilt.** The zone comes back from the seed (map, waves, pods,
//!   bosses); pools reset each zone, so the save holds the items held and
//!   the items ever taken, not the pools. The chain does not survive.
//!
//! The text is `key=value;` pairs, the version first; unknown keys are
//! ignored (the game adds `splits`), and a missing or bad value drops the
//! whole line ([`RunSave::parse`]).

use crate::fracture::Fractures;
use crate::help::{ASSIST_SPEEDS, Assist};
use crate::route::Unlocks;
use crate::zone::Boon;
use crate::{
    Event, FIRST_LIGHT, Family, Field, Fracture, Item, Leg, MAX_LEVEL, MAX_LIVES, Pace, SCRAP_MAX,
    Setup, ZONE_LEGS, zone_stage,
};

/// The save format's version: a save of another one is dropped. Round
/// seventeen's rules (rules round 11: fractures from gate 3) made it 2
/// with no new field, so a round sixteen save cannot resume under them.
pub const RUN_SAVE_VERSION: u32 = 2;
/// The most heat a save may hold (a bad line is dropped past it).
pub const SAVE_HEAT_MAX: u32 = 8;

/// A run at a gate (or just past it, in flight to the next zone), as
/// the game keeps it: `key=value;` pairs, the version first
/// ([`RunSave::to_text`], [`RunSave::parse`]). The zone is rebuilt from
/// the seed; the game adds the splits.
#[derive(Clone, Debug, PartialEq)]
pub struct RunSave {
    pub seed: u64,
    /// `Full` (NORMAL) or `Cadet`.
    pub pace: Pace,
    pub heat: u32,
    /// A DAILY run, a SEEDED run.
    pub daily: bool,
    pub seeded: bool,
    /// The gate reached, and whether the ship has dived on from it (the
    /// boon and any fracture taken).
    pub gate: u32,
    pub flight: bool,
    pub score: u64,
    pub lives: u32,
    pub bombs: u32,
    pub shield: bool,
    /// Ships the score has given, and the score of the next.
    pub earned: u32,
    pub next: u64,
    /// The gun and its level, the active and its charge, the items
    /// held (oldest first) and the scrap.
    pub gun: Family,
    pub level: u32,
    pub active: Option<Item>,
    pub charge: u32,
    pub items: Vec<Item>,
    pub scrap: u32,
    /// The fractures held, and the dives that raised the depth.
    pub fractures: Fractures,
    pub dives: u32,
    /// The pilot's help level as the run launched, and its assist.
    pub help: u32,
    pub assist: Assist,
    /// The docks the run flies with (from the progress as it launched).
    pub unlocks: Unlocks,
    /// The gate's boon taken (`None` before it), and the fracture card
    /// the dive took (in flight only).
    pub boon: Option<Boon>,
    pub card: Option<Fracture>,
    /// Every item taken this run ([`Item::bit`]): never offered again.
    pub claimed: u64,
    /// Combat steps flown (the danger's ramp) and ships lost.
    pub combat: u32,
    pub lost: u32,
    /// The next shop has its RE-STOCK shelves.
    pub restock: bool,
    /// The play generator's state, so a resumed zone plays as it would
    /// have.
    pub rng: u64,
    /// Items held when the gun last changed family (the field's `gun_at`),
    /// so the synergies keep their order. Key `gunat`, round sixteen
    /// phase 5: a save without it reads 0 (the gun held first), so the
    /// version stays.
    pub gun_at: u32,
}

/// A family's letter in the save.
fn gun_letter(family: Family) -> char {
    match family {
        Family::Fan => 'F',
        Family::Ray => 'R',
        Family::Hound => 'H',
    }
}

/// A fracture's letter in the save's `fr`.
fn fracture_letter(fracture: Fracture) -> char {
    match fracture {
        Fracture::Crowded => 'C',
        Fracture::HeavySky => 'H',
        Fracture::SecondWind => 'W',
        Fracture::ThinHull => 'T',
    }
}

/// Every boon, in the save's order.
const BOONS: [Boon; 4] = [Boon::ShieldRefit, Boon::Bombs, Boon::Restock, Boon::Ship];

/// An item's number in the save: its place in [`Item::ALL`].
fn item_number(item: Item) -> usize {
    Item::ALL.iter().position(|&i| i == item).unwrap_or(0)
}

fn item_of(text: &str) -> Option<Item> {
    Item::ALL.get(text.parse::<usize>().ok()?).copied()
}

fn flag(on: bool) -> u8 {
    u8::from(on)
}

impl RunSave {
    /// The save as one line of `key=value;` pairs, the version first.
    pub fn to_text(&self) -> String {
        let opt = |n: Option<usize>| n.map_or("-".to_string(), |n| n.to_string());
        let items: Vec<String> = self
            .items
            .iter()
            .map(|&i| item_number(i).to_string())
            .collect();
        let fr: String = Fracture::ALL
            .iter()
            .map(|&f| format!("{}{}", fracture_letter(f), self.fractures.rank(f)))
            .collect();
        let card = self.card.map_or('-', fracture_letter);
        let boon = self.boon.and_then(|b| BOONS.iter().position(|&x| x == b));
        let mode = if self.pace == Pace::Cadet { 'c' } else { 'n' };
        let docks = u8::from(self.unlocks.shop) | (u8::from(self.unlocks.derelict) << 1);
        format!(
            "v={RUN_SAVE_VERSION};seed={};mode={mode};heat={};daily={};code={};gate={};flight={};\
             score={};lives={};bombs={};shield={};earned={};next={};\
             gun={};level={};active={};charge={};items={};scrap={};fr={fr};dives={};help={};\
             assist={}.{};docks={docks};boon={};card={card};claimed={};combat={};lost={};\
             restock={};rng={};gunat={};",
            self.seed,
            self.heat,
            flag(self.daily),
            flag(self.seeded),
            self.gate,
            flag(self.flight),
            self.score,
            self.lives,
            self.bombs,
            flag(self.shield),
            self.earned,
            self.next,
            gun_letter(self.gun),
            self.level,
            opt(self.active.map(item_number)),
            self.charge,
            items.join("."),
            self.scrap,
            self.dives,
            self.help,
            self.assist.speed,
            flag(self.assist.shield),
            opt(boon),
            self.claimed,
            self.combat,
            self.lost,
            flag(self.restock),
            self.rng,
            self.gun_at,
        )
    }

    /// A save read back, or `None` for a bad line or another version
    /// (unknown keys are ignored; every known one must be there and in
    /// range).
    pub fn parse(text: &str) -> Option<RunSave> {
        let pairs: Vec<(&str, &str)> = text
            .split(';')
            .filter_map(|part| part.split_once('='))
            .map(|(k, v)| (k.trim(), v.trim()))
            .collect();
        let get = |key: &str| pairs.iter().find(|(k, _)| *k == key).map(|&(_, v)| v);
        let num = |key: &str| get(key)?.parse::<u64>().ok();
        let small = |key: &str| u32::try_from(num(key)?).ok();
        let bit = |key: &str| match get(key)? {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        if small("v")? != RUN_SAVE_VERSION {
            return None;
        }
        let pace = match get("mode")? {
            "n" => Pace::Full,
            "c" => Pace::Cadet,
            _ => None?,
        };
        let gun = match get("gun")? {
            "F" => Family::Fan,
            "R" => Family::Ray,
            "H" => Family::Hound,
            _ => None?,
        };
        let active = match get("active")? {
            "-" => None,
            n => Some(item_of(n)?),
        };
        let items = match get("items")? {
            "" => Vec::new(),
            list => list.split('.').map(item_of).collect::<Option<Vec<_>>>()?,
        };
        let fractures = parse_fractures(get("fr")?)?;
        let card = match get("card")? {
            "-" => None,
            c => Some(
                *Fracture::ALL
                    .iter()
                    .find(|&&f| c == fracture_letter(f).to_string())?,
            ),
        };
        let boon = match get("boon")? {
            "-" => None,
            n => Some(*BOONS.get(n.parse::<usize>().ok()?)?),
        };
        let (speed, shield) = get("assist")?.split_once('.')?;
        let assist = Assist {
            speed: speed.parse().ok()?,
            shield: match shield {
                "0" => false,
                "1" => true,
                _ => None?,
            },
        };
        let docks = small("docks")?;
        let save = RunSave {
            seed: num("seed")?,
            pace,
            heat: small("heat")?,
            daily: bit("daily")?,
            seeded: bit("code")?,
            gate: small("gate")?,
            flight: bit("flight")?,
            score: num("score")?,
            lives: small("lives")?,
            bombs: small("bombs")?,
            shield: bit("shield")?,
            earned: small("earned")?,
            next: num("next")?,
            gun,
            level: small("level")?,
            active,
            charge: small("charge")?,
            items,
            scrap: small("scrap")?,
            fractures,
            dives: small("dives")?,
            help: small("help")?,
            assist,
            unlocks: Unlocks {
                shop: docks & 1 != 0,
                derelict: docks & 2 != 0,
            },
            boon,
            card,
            claimed: num("claimed")?,
            combat: small("combat")?,
            lost: small("lost")?,
            restock: bit("restock")?,
            rng: num("rng")?,
            gun_at: match get("gunat") {
                None => 0,
                Some(n) => n.parse().ok()?,
            },
        };
        save.sane().then_some(save)
    }

    /// Every value in range: a save edited by hand or cut short never
    /// flies.
    fn sane(&self) -> bool {
        let card_held = self.card.is_none_or(|card| self.fractures.rank(card) > 0);
        self.gate >= 1
            && (1..=MAX_LIVES).contains(&self.lives)
            && self.level <= MAX_LEVEL
            && self.scrap <= SCRAP_MAX
            && self.heat <= SAVE_HEAT_MAX
            && self.dives < self.gate.max(1)
            && ASSIST_SPEEDS.contains(&self.assist.speed)
            && (!self.flight || self.boon.is_some())
            && (self.flight || self.card.is_none())
            && card_held
            && self.items.len() <= Item::ALL.len()
            && self.gun_at as usize <= self.items.len()
    }
}

/// `fr`: each fracture's letter and rank, in [`Fracture::ALL`]'s order
/// (`C2H0W1T1`).
fn parse_fractures(text: &str) -> Option<Fractures> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() != 2 * Fracture::ALL.len() {
        return None;
    }
    let mut fractures = Fractures::default();
    for (pair, &fracture) in chars.chunks(2).zip(Fracture::ALL.iter()) {
        let rank = pair[1].to_digit(10)?;
        if pair[0] != fracture_letter(fracture) || rank > u32::from(fracture.max_rank()) {
            return None;
        }
        fractures = fractures.with(fracture, rank as u8);
    }
    Some(fractures)
}

impl Field {
    /// The run as it waits at a gate where the pilot chooses (not
    /// banked, not one that banks itself), to save.
    pub fn gate_save(&self) -> Option<RunSave> {
        if self.leg != Leg::Gate {
            return None;
        }
        self.save_at_gate(false)
    }

    /// The run just after DIVE, in flight to the next zone (the jump not
    /// yet over), to save.
    pub fn flight_save(&self) -> Option<RunSave> {
        let jumping = matches!(self.leg, Leg::Clear(_)) && self.is_final();
        if !jumping || self.gate.as_ref().is_none_or(|g| !g.open()) {
            return None;
        }
        self.save_at_gate(true)
    }

    /// The save of the gate in hand (`flight`: dived from it).
    fn save_at_gate(&self, flight: bool) -> Option<RunSave> {
        let gate = self.gate.as_ref()?;
        if self.banked.is_some() || self.bank_at == Some(gate.number) {
            return None;
        }
        Some(RunSave {
            seed: self.seed,
            pace: self.pace,
            heat: self.heat,
            daily: self.bank_at == Some(FIRST_LIGHT) && self.pace == Pace::Full,
            seeded: self.seeded,
            gate: gate.number,
            flight,
            score: self.score,
            lives: self.lives,
            bombs: self.bombs,
            shield: self.ship.shield,
            earned: self.ships_earned,
            next: self.next_extra,
            gun: self.ship.family,
            level: self.ship.level,
            active: self.active,
            charge: self.charge,
            items: self.items.clone(),
            scrap: self.scrap,
            fractures: self.fractures,
            dives: (self.zone() - 1).saturating_sub(self.flat_dives),
            help: self.help,
            assist: self.assist,
            unlocks: self.unlocks,
            boon: gate.boon,
            card: if flight { self.dive_card } else { None },
            claimed: self.claimed,
            combat: self.combat,
            lost: self.ships_lost,
            restock: self.restock,
            rng: self.rng.get_seed(),
            gun_at: self.gun_at as u32,
        })
    }

    /// The run `save` holds, ready to fly: at its gate, or (in flight)
    /// jumping to the next zone less a ship. With one ship left an
    /// in-flight save resumes at the gate instead, the boon used and the
    /// dive's fracture card back on offer.
    pub fn resume(save: &RunSave) -> Field {
        let setup = Setup {
            unlocks: save.unlocks,
            heat: save.heat,
        };
        let mut field = Field::with(save.seed, setup);
        field.seeded = save.seeded;
        if save.pace == Pace::Cadet {
            field.set_pace(Pace::Cadet);
        }
        if save.daily {
            field.bank_at = Some(FIRST_LIGHT);
        }
        field.set_assist(save.assist);
        // At the gate: the zone's last leg, its map, the gate open.
        field.stage = zone_stage(save.gate, ZONE_LEGS);
        field.map = crate::Map::with(save.seed, save.gate, save.unlocks);
        field.flat_dives = (save.gate - 1).saturating_sub(save.dives);
        field.fractures = save.fractures;
        field.items = save.items.clone();
        field.restat();
        field.score = save.score;
        field.lives = save.lives;
        field.bombs = save.bombs.min(field.stats.bombs_max);
        field.ship.shield = save.shield && (!field.stats.no_shield || save.assist.shield);
        field.ships_earned = save.earned;
        field.next_extra = save.next;
        field.ship.family = save.gun;
        field.gun_at = (save.gun_at as usize).min(field.items.len());
        field.ship.level = save.level;
        field.active = save.active;
        field.charge = save.charge;
        field.scrap = save.scrap;
        field.claimed = save.claimed;
        field.seen = save.claimed;
        field.combat = save.combat;
        field.ships_lost = save.lost;
        field.restock = save.restock;
        // Act two's opening fight (zone 1, from `PLATE_FROM`) is past by
        // any gate: no later leg eases as it.
        field.act_two_fights = 2;
        field.help = save.help;
        // Help shields zone 1 only: none left to give.
        field.launched = u32::MAX;
        field.rng.seed(save.rng);
        field.enemies.clear();
        field.bullets.clear();
        field.drops.clear();
        field.boss = None;
        field.open_gate();
        if let Some(gate) = field.gate.as_mut() {
            gate.boon = save.boon;
        }
        // The arrival was heard and told when it happened.
        field.queued = Event::Nothing;
        field.sounds.clear();
        if save.flight {
            if field.lives > 1 {
                field.lives -= 1;
                field.next_node = Some(crate::Node::Normal);
                field.next_lane = Some(crate::MIDDLE);
                field.leg = Leg::Clear(crate::CLEAR_STEPS);
            } else if let Some(card) = save.card {
                // At the gate, the card back on offer.
                let rank = field.fractures.rank(card);
                field.fractures = field.fractures.with(card, rank - 1);
                field.restat();
            }
        }
        field
    }
}
