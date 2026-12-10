//! Bots that play whole runs, for the balance probes and the tests that
//! need a player: `Greedy` hunts (sits under the lowest enemy, high up),
//! `Safe` hugs the bottom centre, `Aiming` lines up the toughest enemy,
//! `Random` holds a random way for a
//! while. All fire all the time, take the left route card and the first
//! pod they can afford; `Greedy` and `Safe` look a short horizon ahead
//! (about a human's reaction), drop a bomb when no way is clear and fire
//! the active once it is charged. A lapsing pilot is the greedy bot
//! with a bigger lapse ([`LAPSING`], [`bot_run_lapsing`]); the greedy
//! and safe bots can also steer by drag target instead of keys
//! ([`Steering`], [`bot_run_steered`]).

use super::*;

/// How a bot steers in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bot {
    Greedy,
    Safe,
    Random,
    /// The greedy bot that lines up the toughest enemy above it (most
    /// hit points, then the lowest) instead of the lowest: a pilot who
    /// aims (round eight's correction for the RAY).
    Aiming,
}

/// The gun family `SKYFIRE_PROBE_FAMILY` (`fan`, `ray` or `hound`)
/// forces on every bot run, for the probes: every gun pod carries it,
/// so the run holds it from its first pod (the ship starts with the
/// FAN, as in play; a HOUND from the first step is much stronger). `None`
/// (the run's own pods) when unset.
pub fn probe_family() -> Option<Family> {
    match std::env::var("SKYFIRE_PROBE_FAMILY").as_deref() {
        Ok("fan") => Some(Family::Fan),
        Ok("ray") => Some(Family::Ray),
        Ok("hound") => Some(Family::Hound),
        _ => None,
    }
}

/// The greedy and safe bots look this many steps ahead (about a
/// human's reaction) ...
pub const SHORT_HORIZON: u32 = 12;
/// ... the random bot holds a way this long.
pub const RANDOM_HOLD: u32 = 15;
/// The greedy bot keeps this high.
pub const HUNT_Y: f32 = PLAYER_TOP + 40.0;
/// At each replan the greedy and safe bots miss what is coming with
/// this chance and head for their goal unchecked: a human's lapses, so
/// that their runs end (a bot that always looks never gets hit).
pub const LAPSE: f32 = 0.2;
/// The lapsing pilot's lapse: a newcomer who does not yet see what is
/// coming on most replans (round five's second newcomer proxy).
pub const LAPSING: f32 = 0.6;
/// A run stops here if it has not ended (an hour).
pub const RUN_CAP: u32 = 216_000;
/// Steps a minute, for the probe's rates and run lengths.
pub const MINUTE: f32 = 3600.0;

/// What a run brought.
#[derive(Clone, Debug, Default)]
pub struct RunStats {
    pub steps: u32,
    /// Steps to the first ship lost.
    pub first_loss: Option<u32>,
    /// The sector reached, counted over laps (lap 2 sector 1 is 9).
    pub sector: u32,
    /// The lap 1 final fell.
    pub won: bool,
    /// The score when the lap 1 final fell.
    pub win_score: Option<u64>,
    /// The lap the run ended in.
    pub laps: u32,
    pub score: u64,
    /// Kills and the chain over the whole run, and in lap 1 alone.
    pub all: Kills,
    pub lap1: Kills,
    /// Steps and score at the lap 1 end (its win, or the run's end).
    pub lap1_steps: u32,
    pub lap1_score: u64,
    /// Per run sector (index 0 is sector 1, lap 2 sector 1 is index 8):
    /// hits taken and combat steps.
    pub sector_hits: Vec<(u32, u32)>,
    /// Ships lost per run sector.
    pub sector_losses: Vec<u32>,
    /// The ship's power as each run sector started.
    pub sector_power: Vec<u32>,
    /// Combat steps per run sector flown with the gun at level 0.
    pub sector_lvl0: Vec<u32>,
    /// The score at each fight sector's end: (run sector, score).
    pub splits: Vec<(u32, u64)>,
    pub extra_lives: u32,
    /// The run sector in which the score gave the first ship.
    pub first_ship: Option<u32>,
    /// Danger at the start, the boss and the end of each fight sector:
    /// (run sector, start, boss, end).
    pub danger: Vec<(u32, u32, u32, u32)>,
    /// At each boss: (run sector, lap, the table's danger, the shown
    /// danger).
    pub shown: Vec<(u32, u32, u32, u32)>,
    /// The step each lap started (lap 1 at 0) and the score then.
    pub lap_starts: Vec<u32>,
    pub lap_scores: Vec<u64>,
    /// Ships the score gave and ships lost, per lap (index 0 is lap 1).
    pub lap_ships: Vec<(u32, u32)>,
    /// The most steps spent in one salvage.
    pub longest_salvage: u32,
    /// Lap 1's score by source.
    pub sources: Sources,
    /// Per lap (index 0 is lap 1): shields taken from drops in a fight,
    /// from pods and docks, at a sector's start; hits a shield took.
    pub lap_shields: Vec<Shields>,
    /// The family held as each boss came in, counted by
    /// [`Family::ALL`]'s order (FAN, RAY, HOUND).
    pub boss_family: [u32; 3],
    /// Lap 1 bosses' steps from arrival to fall.
    pub boss_steps: Vec<u32>,
    /// The economy (round fourteen's `probe_economy`).
    pub economy: Economy,
    /// The step each run sector started (index 0 is sector 1).
    pub sector_starts: Vec<u32>,
    /// The step FIRST LIGHT (gate 2) was reached.
    pub win_steps: Option<u32>,
    /// The bank bonus, if the run banked.
    pub banked: Option<u64>,
    /// Each gate reached: (gate, step, score, ships).
    pub gates: Vec<(u32, u32, u64, u32)>,
    /// Every boss met (round fifteen's `probe_bosses`).
    pub bosses: Vec<BossFight>,
    /// The fractures held at the run's end, by [`Fracture::ALL`]'s
    /// order (round sixteen's `probe_wall`).
    pub fractures: [u8; 4],
    /// The run met a STACKER, a WALLER.
    pub met: [bool; 2],
    /// The synergies the run formed, by [`Synergy::ALL`]'s order, and the
    /// zone each first formed in (0: never).
    pub synergies: [u32; 6],
    /// Route picks that offered the boss challenge beacon, and those
    /// that took it (round sixteen, phase 4).
    pub beacons: (u32, u32),
    /// Every SURGE that ended, with its zone and leg (round
    /// seventeen).
    pub surges: Vec<(u32, u32, SurgeEnd)>,
    /// Steps a surge was up outside its leg's waves (none, by rule).
    pub stray_surge_steps: u32,
}

/// One boss met: where, how tough, and how it ended.
#[derive(Clone, Copy, Debug, Default)]
pub struct BossFight {
    /// The run sector and the lap it came in.
    pub sector: u32,
    pub lap: u32,
    /// Its hit points (tenths) as it came in, and the ship's power then.
    pub max_hp: u32,
    pub power: u32,
    /// Steps from its arrival to its fall or escape (or the run's end).
    pub steps: u32,
    /// It fell, it got away (neither: the run ended first).
    pub fell: bool,
    pub escaped: bool,
    /// The final of a lap.
    pub last: bool,
    /// A warden, a zone boss (leg D), a champion.
    pub warden: bool,
    pub zone_boss: bool,
    pub champion: bool,
    /// A champion's tint.
    pub tint: Option<Tint>,
    /// Its phases that ended, those that timed out and those cleared
    /// with NO-HIT ([`Field::take_phases`]).
    pub phases: u32,
    pub timeouts: u32,
    pub no_hits: u32,
    /// Damage dealt to it and damage its cap took, in tenths.
    pub dealt: u32,
    pub capped: u32,
    /// Round seventeen: the build rank ([`Field::build_rank`]) and the
    /// synergies held as it came in.
    pub rank: u32,
    pub synergies: u32,
    /// The ship's hits when it came in, and hits taken and ships lost
    /// in the fight.
    pub hits_at: u32,
    pub hits: u32,
    pub lost: u32,
    /// Hit points its timed-out phases shed ([`Boss::shed`]), in tenths,
    /// and the share of it the pilot destroyed at its end (shed hit
    /// points left out; 1 for a fall).
    pub shed: u32,
    pub share: f32,
    /// What its end paid as a time bonus and as a whole-fight NO-HIT
    /// ([`Field::take_boss_ends`]).
    pub time_bonus: u64,
    pub no_hit_bonus: u64,
}

/// What a run's items and scrap did.
#[derive(Clone, Debug, Default)]
pub struct Economy {
    /// Each shop visit: (lap, scrap on arrival, items bought).
    pub shops: Vec<(u32, u32, u32)>,
    /// Items offered from a pool, per lap (index 0 is lap 1), and items
    /// offered a second time in the same lap.
    pub offered: Vec<u32>,
    pub repeats: Vec<u32>,
    /// Each fallen boss but the final: (lap, pods it left, items among
    /// them; the rest are refits, and no pod at all is the gun pod
    /// fallback before round fourteen).
    pub bosses: Vec<(u32, u32, u32)>,
    /// Waves of two or more enemies that came in, and those wiped out;
    /// each wipe's steps from its last enemy coming in.
    pub waves: u32,
    pub wipes: u32,
    pub wipe_steps: Vec<u32>,
    /// Scrap gathered over the run.
    pub scrap: u32,
    /// What each sector held for the taking as it started: (lap, stage,
    /// its cargo, its boss's pods and a dock's pods).
    pub sectors: Vec<(u32, u32, Vec<Item>)>,
}

/// Where a lap's shields came from, and the hits they took.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shields {
    pub drops: u32,
    pub pods: u32,
    pub starts: u32,
    pub absorbed: u32,
}

/// Where lap 1's score came from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sources {
    /// Bosses' own points (times the chain) and their tallies' rows.
    pub bosses: u64,
    /// NO-HIT phases' pay (round sixteen; the time bonus is gone).
    pub no_hit: u64,
    pub no_miss: u64,
    pub no_bomb: u64,
    pub chain: u64,
    /// The lap's victory bonus.
    pub victory: u64,
}

/// Kills and the chain over part of a run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kills {
    pub kills: u32,
    /// Kills that were quick.
    pub quick: u32,
    /// Points from kills, and from kills at x2 or more and x3 or more.
    pub points: u64,
    pub points_x2: u64,
    pub points_x3: u64,
    /// Points from kills at the top tier's multiplier.
    pub points_x4: u64,
    pub best_chain: u32,
    /// The chain fell a tier but kept links, or broke to nothing.
    pub drops: u32,
    pub breaks: u32,
}

impl Kills {
    /// Count this step's new kills and chain changes.
    fn count(&mut self, field: &Field, links: u32) {
        for pop in field
            .pops
            .iter()
            .filter(|p| p.steps == POP_STEPS && p.points > 0)
        {
            self.kills += 1;
            self.quick += u32::from(pop.quick);
            self.points += pop.points;
            if pop.mul >= 2 {
                self.points_x2 += pop.points;
            }
            if pop.mul >= 3 {
                self.points_x3 += pop.points;
            }
            if pop.mul >= CHAIN_MAX_MUL {
                self.points_x4 += pop.points;
            }
        }
        if field.chain.links < links {
            if field.chain.links == 0 {
                self.breaks += 1;
            } else {
                self.drops += 1;
            }
        }
        self.best_chain = self.best_chain.max(field.chain.links);
    }
}

/// How the greedy and safe bots move in a fight (the random bot keeps
/// keys).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Steering {
    /// Hold the keys of the way chosen.
    Keys,
    /// At each replan, drag to a target this many px along the way
    /// chosen from the ship's place, and hold it to the next replan (a
    /// short stroke about 20, a long flick about 60).
    Drag(f32),
}

/// What to hold for `way` steering by `steering`, from the ship's place
/// now.
pub fn held_for(field: &Field, way: (i8, i8), steering: Steering) -> Held {
    match steering {
        Steering::Keys => keys(way),
        Steering::Drag(reach) => {
            let (x, y) = field.ship.pos();
            let target = (
                (x + f32::from(way.0) * reach).clamp(SHIP_LEFT, SHIP_RIGHT),
                (y + f32::from(way.1) * reach).clamp(PLAYER_TOP, SHIP_BOTTOM),
            );
            Held {
                target: Some(target),
                ..NOTHING
            }
        }
    }
}

/// Steps holding `held` before the ship is hit (`horizon` if never).
pub fn clear_by(field: &Field, held: Held, horizon: u32) -> u32 {
    let mut field = field.clone();
    let hits = field.hits;
    for step in 0..horizon {
        field.step(held);
        if field.hits != hits {
            return step;
        }
    }
    horizon
}

/// Where the greedy bot wants to be: under the lowest enemy above the
/// ship (or the boss), high up.
fn hunt_point(field: &Field, aim: bool) -> (f32, f32) {
    let ship = field.ship.pos();
    let above = field
        .enemies
        .iter()
        .filter(|e| e.on_screen() && e.y < ship.1);
    let lowest = if aim {
        // The aiming bot: the toughest, then the lowest.
        above
            .max_by(|a, b| a.hp.cmp(&b.hp).then(a.y.total_cmp(&b.y)))
            .map(|e| e.x)
    } else {
        above.max_by(|a, b| a.y.total_cmp(&b.y)).map(|e| e.x)
    };
    let x = lowest.or(field.boss.map(|b| b.x)).unwrap_or(WIDTH / 2.0);
    (x, HUNT_Y)
}

/// The way to hold for the next `REPLAN` steps, and whether none was
/// clear (time for a bomb); each way tried as `steering` would fly it.
fn steer(field: &Field, goal: (f32, f32), lapse: bool, steering: Steering) -> ((i8, i8), bool) {
    let clear = |w| clear_by(field, held_for(field, w, steering), SHORT_HORIZON);
    let ends = |(x, y): (i8, i8)| {
        let far = SHIP_SPEED * SHORT_HORIZON as f32;
        let end = (
            (field.ship.x + x as f32 * far).clamp(SHIP_LEFT, SHIP_RIGHT),
            (field.ship.y + y as f32 * far).clamp(PLAYER_TOP, SHIP_BOTTOM),
        );
        distance(end, goal)
    };
    let mut ways = WAYS;
    ways.sort_by(|a, b| ends(*a).total_cmp(&ends(*b)));
    if lapse {
        return (ways[0], false);
    }
    if let Some(way) = ways.into_iter().find(|&w| clear(w) == SHORT_HORIZON) {
        return (way, false);
    }
    let best = ways.into_iter().max_by_key(|&w| clear(w)).unwrap();
    (best, true)
}

/// How the bots pick route cards: `SKYFIRE_PROBE_ROUTE=value` picks by
/// [`value_card`], otherwise the left card.
fn route_by_value() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| std::env::var("SKYFIRE_PROBE_ROUTE").is_ok_and(|v| v == "value"))
}

/// The value bot's card: a shop with 40 scrap or more, a repair dock
/// with no shield, a treasure dock, otherwise the left card. In a dock
/// it also waits for the pods to come to rest before it leaves.
pub fn value_card(field: &Field) -> usize {
    let pair: Vec<Node> = field.choices().iter().map(|c| c.1).collect();
    let wants = [
        (Node::Shop, field.scrap >= 40),
        (Node::Repair, !field.ship.shield),
        (Node::Treasure, true),
    ];
    wants
        .iter()
        .filter(|(_, want)| *want)
        .find_map(|(node, _)| pair.iter().position(|n| n == node))
        .unwrap_or(0)
}

/// How the bots treat the boss challenge beacon on the route
/// (`SKYFIRE_PROBE_BEACON`): `left` (unset) as any card, `take` always
/// when offered, `avoid` never while another card is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeaconPolicy {
    Left,
    Take,
    Avoid,
}

/// The beacon policy `SKYFIRE_PROBE_BEACON` names.
pub fn beacon_policy() -> BeaconPolicy {
    static POLICY: std::sync::OnceLock<BeaconPolicy> = std::sync::OnceLock::new();
    *POLICY.get_or_init(|| match std::env::var("SKYFIRE_PROBE_BEACON").as_deref() {
        Ok("take") => BeaconPolicy::Take,
        Ok("avoid") => BeaconPolicy::Avoid,
        _ => BeaconPolicy::Left,
    })
}

/// The route card to take under `policy`, `card` being the one the
/// route policy picked.
pub fn beacon_card(field: &Field, card: usize, policy: BeaconPolicy) -> usize {
    let nodes: Vec<Node> = field.choices().iter().map(|c| c.1).collect();
    let beacon = nodes.iter().position(|&n| n == Node::Beacon);
    match (policy, beacon) {
        (BeaconPolicy::Take, Some(at)) => at,
        (BeaconPolicy::Avoid, Some(at)) if at == card && nodes.len() > 1 => usize::from(at == 0),
        _ => card,
    }
}

/// What the bots do at a gate: `SKYFIRE_PROBE_GATE=dive` (unset) always
/// dives, `rung` banks at a rung with one ship or fewer, `first` banks at
/// FIRST LIGHT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatePolicy {
    Dive,
    BankAtRung(u32),
    BankFirst,
}

/// The gate policy `SKYFIRE_PROBE_GATE` names.
pub fn gate_policy() -> GatePolicy {
    static POLICY: std::sync::OnceLock<GatePolicy> = std::sync::OnceLock::new();
    *POLICY.get_or_init(|| match std::env::var("SKYFIRE_PROBE_GATE").as_deref() {
        Ok("rung") => GatePolicy::BankAtRung(1),
        Ok("first") => GatePolicy::BankFirst,
        _ => GatePolicy::Dive,
    })
}

/// How the bots take fracture cards when they DIVE
/// (`SKYFIRE_PROBE_FRACTURE`): `first` (unset) the first card, `avoid`
/// any card but THIN HULL, `alternate` a clean dive and a card in turn
/// where a clean dive is open, `clean` a clean dive where open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FracturePolicy {
    First,
    Avoid,
    Alternate,
    Clean,
}

/// The fracture policy `SKYFIRE_PROBE_FRACTURE` names.
pub fn fracture_policy() -> FracturePolicy {
    static POLICY: std::sync::OnceLock<FracturePolicy> = std::sync::OnceLock::new();
    *POLICY.get_or_init(
        || match std::env::var("SKYFIRE_PROBE_FRACTURE").as_deref() {
            Ok("avoid") => FracturePolicy::Avoid,
            Ok("alternate") => FracturePolicy::Alternate,
            Ok("clean") => FracturePolicy::Clean,
            _ => FracturePolicy::First,
        },
    )
}

/// DIVE by `policy`: a card or a clean dive. With no card on offer it is
/// a plain dive.
pub fn dive_by(field: &mut Field, policy: FracturePolicy) {
    // The clean policies measure decision 2's counterfactual: a clean
    // dive past offered cards, with no fracture and no rise.
    field.clean_dive = matches!(policy, FracturePolicy::Alternate | FracturePolicy::Clean);
    let cards = field.fracture_cards();
    if cards.is_empty() {
        field.dive();
        return;
    }
    let clean = field.dive_clean_open();
    let gate = field.gate.as_ref().map_or(0, |g| g.number);
    let card = match policy {
        FracturePolicy::First => Some(0),
        FracturePolicy::Avoid => Some(
            cards
                .iter()
                .position(|&c| c != Fracture::ThinHull)
                .unwrap_or(0),
        ),
        FracturePolicy::Alternate if clean && gate.is_multiple_of(2) => None,
        FracturePolicy::Alternate => Some(0),
        FracturePolicy::Clean if clean => None,
        FracturePolicy::Clean => Some(0),
    };
    field.dive_with(card);
}

/// The bots' boon: a ship, a shield with none on, bombs, else the first.
pub fn boon_pick(field: &Field) -> usize {
    let Some(gate) = &field.gate else {
        return 0;
    };
    let wants = [
        (Boon::Ship, true),
        (Boon::ShieldRefit, !field.ship.shield),
        (Boon::Bombs, true),
    ];
    wants
        .iter()
        .filter(|(_, want)| *want)
        .find_map(|(boon, _)| gate.boons.iter().position(|b| b == boon))
        .unwrap_or(0)
}

/// At a gate: a boon, then BANK or DIVE by `policy` (decided on the
/// ships held as the gate opened, before a +1 SHIP boon).
pub fn at_gate(field: &mut Field, policy: GatePolicy) {
    let Some(gate) = field.gate.clone() else {
        return;
    };
    let lives = field.lives;
    if !gate.open() {
        field.pick_boon(boon_pick(field));
    }
    let bank = match policy {
        GatePolicy::Dive => false,
        GatePolicy::BankAtRung(ships) => gate.rung.is_some() && lives <= ships,
        GatePolicy::BankFirst => gate.rung == Some(Rung::FirstLight),
    };
    if bank {
        field.bank();
    } else {
        dive_by(field, fracture_policy());
    }
}

/// Out of a fight: take the route's left card (or the value bot's), fly to the first pod the
/// scrap pays for (and armed: a pod left under the ship waits for it to
/// move away), or to a dock's exit.
fn errand(field: &mut Field) -> Held {
    match field.leg {
        Leg::Route(_) => {
            let card = if route_by_value() {
                value_card(field)
            } else {
                0
            };
            field.choose(beacon_card(field, card, beacon_policy()));
            NOTHING
        }
        Leg::Gate => {
            at_gate(field, gate_policy());
            NOTHING
        }
        Leg::Salvage | Leg::Dock(_) => {
            let scrap = field.scrap;
            let pod = field
                .pedestals
                .iter()
                .find(|p| p.stopped() && p.armed && p.price <= scrap)
                .map(|p| (p.x, p.y));
            let dock = matches!(field.leg, Leg::Dock(_));
            // The value bot waits for a dock's pods to come to rest
            // before it heads for the exit (the plain bot does not, as
            // the probes before round fourteen measured it).
            let landing = field.pedestals.iter().any(|p| !p.stopped());
            if dock && landing && route_by_value() {
                return NOTHING;
            }
            let target = pod.or(dock.then_some(EXIT));
            Held { target, ..NOTHING }
        }
        _ => NOTHING,
    }
}

/// Whether the field is in a fight now (combat time counts).
pub fn fighting(field: &Field) -> bool {
    matches!(field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss) && field.ship.in_play()
}

/// The run's leg number over zones.
fn run_sector(field: &Field) -> u32 {
    field.run_sector()
}

/// The bots' lap: two zones, the legs to a rung (zones 1 and 2 are lap
/// 1), so their lap rows compare with the laps before round fifteen.
pub fn lap_of(field: &Field) -> u32 {
    field.zone().div_ceil(2)
}

/// Play one run with `bot` from `seed`, lap after lap, until game over,
/// `RUN_CAP`, or as sector `last + 1` starts.
pub fn bot_run_to(seed: u64, bot: Bot, last: u32) -> RunStats {
    bot_run_for(seed, bot, last, RUN_CAP)
}

/// [`bot_run_to`], stopping after `cap` steps at most.
pub fn bot_run_for(seed: u64, bot: Bot, last: u32, cap: u32) -> RunStats {
    bot_run_paced(seed, bot, last, cap, Pace::Full)
}

/// [`bot_run_for`] at `pace`.
pub fn bot_run_paced(seed: u64, bot: Bot, last: u32, cap: u32, pace: Pace) -> RunStats {
    bot_run_lapsing(seed, bot, LAPSE, last, cap, pace)
}

/// [`bot_run_paced`] with the greedy or safe bot's lapse at `lapse`
/// instead of [`LAPSE`] (the lapsing pilot: [`LAPSING`]).
pub fn bot_run_lapsing(
    seed: u64,
    bot: Bot,
    lapse: f32,
    last: u32,
    cap: u32,
    pace: Pace,
) -> RunStats {
    bot_run_steered(seed, bot, lapse, Steering::Keys, last, cap, pace)
}

/// [`bot_run_lapsing`] with the greedy and safe bots steering by
/// `steering`.
pub fn bot_run_steered(
    seed: u64,
    bot: Bot,
    lapse: f32,
    steering: Steering,
    last: u32,
    cap: u32,
    pace: Pace,
) -> RunStats {
    let mut field = Field::new(seed);
    field.set_pace(pace);
    bot_run_field(field, seed, bot, lapse, steering, last, cap)
}

/// [`bot_run_steered`] on `field`, set up by the caller (its pace, a
/// launch shield), from `seed`'s run.
pub fn bot_run_field(
    mut field: Field,
    seed: u64,
    bot: Bot,
    lapse: f32,
    steering: Steering,
    last: u32,
    cap: u32,
) -> RunStats {
    let mut rng = fastrand::Rng::with_seed(seed ^ 0xB07_5EED);
    let mut stats = RunStats {
        lap_starts: vec![0],
        lap_scores: vec![0],
        lap_ships: vec![(0, 0)],
        lap_shields: vec![Shields::default()],
        ..RunStats::default()
    };
    let mut way = (0, 0);
    let mut planned = keys(way);
    let mut salvage = 0;
    let forced = probe_family();
    // The economy's bookkeeping: pods seen (by set and item), items
    // offered this lap, items taken, and the shop visit under way.
    let mut books = Books::default();
    let mut boss_from: Option<u32> = None;
    stats.sector_starts.push(0);
    stats.economy.offered.push(0);
    stats.economy.repeats.push(0);
    for step in 0..cap {
        if let Some(family) = forced {
            for drop in &mut field.drops {
                if let Pickup::Gun(_) = drop.item {
                    drop.item = Pickup::Gun(family);
                }
            }
        }
        let sector = run_sector(&field);
        let fight = fighting(&field);
        let offer: Vec<Node> = match field.leg {
            Leg::Route(_) => field.choices().iter().map(|c| c.1).collect(),
            _ => Vec::new(),
        };
        let held = if matches!(
            field.leg,
            Leg::Route(_) | Leg::Salvage | Leg::Dock(_) | Leg::Gate
        ) {
            errand(&mut field)
        } else {
            match bot {
                Bot::Random => {
                    if step.is_multiple_of(RANDOM_HOLD) {
                        way = WAYS[rng.usize(..WAYS.len())];
                    }
                }
                Bot::Greedy | Bot::Safe | Bot::Aiming => {
                    if step.is_multiple_of(REPLAN) && field.ship.in_play() {
                        let goal = match bot {
                            Bot::Safe => HOME,
                            _ => hunt_point(&field, bot == Bot::Aiming),
                        };
                        let missed = rng.f32() < lapse;
                        let (best, cornered) = steer(&field, goal, missed, steering);
                        way = best;
                        planned = held_for(&field, way, steering);
                        if cornered {
                            field.bomb();
                        }
                    }
                    if field.full_charge().is_some_and(|f| field.charge >= f) {
                        field.use_active();
                    }
                }
            }
            let base = if bot == Bot::Random {
                keys(way)
            } else {
                planned
            };
            Held { fire: true, ..base }
        };
        if !offer.is_empty() && matches!(field.leg, Leg::Clear(_)) {
            let offered = offer.contains(&Node::Beacon);
            stats.beacons.0 += u32::from(offered);
            stats.beacons.1 += u32::from(offered && field.next_node == Some(Node::Beacon));
        }
        let hits = field.hits;
        let leg = field.leg;
        let links = field.chain.links;
        let lap = lap_of(&field);
        let score = field.score;
        let lives = field.lives;
        let shield = field.ship.shield;
        let scrap = field.scrap;
        let event = field.step(held);
        if field.surge().is_some() && field.leg != Leg::Waves {
            stats.stray_surge_steps += 1;
        }
        let (zone, zone_leg) = (field.zone(), field.zone_leg());
        stats.surges.extend(
            field
                .take_surge_ends()
                .into_iter()
                .map(|end| (zone, zone_leg, end)),
        );
        if run_sector(&field) != sector {
            stats.sector_starts.push(step + 1);
        }
        if leg != Leg::Boss
            && field.leg == Leg::Boss
            && let Some(boss) = field.boss
        {
            boss_from = Some(step + 1);
            stats.bosses.push(BossFight {
                sector: run_sector(&field),
                lap: lap_of(&field),
                max_hp: boss.max_hp,
                power: field.power(),
                last: field.is_final(),
                warden: boss.warden.is_some(),
                zone_boss: field.zone_leg() == ZONE_LEGS,
                champion: boss.champion.is_some(),
                tint: boss.champion,
                rank: field.build_rank(),
                synergies: field.synergies().len() as u32,
                hits_at: field.hits,
                ..BossFight::default()
            });
        }
        let phases = field.take_phases();
        let ends = field.take_boss_ends();
        if boss_from.is_some()
            && let Some(fight) = stats.bosses.last_mut()
        {
            fight.phases += phases.len() as u32;
            fight.timeouts += phases.iter().filter(|p| p.timed_out).count() as u32;
            fight.no_hits += phases.iter().filter(|p| p.no_hit).count() as u32;
            if let Some(boss) = field.boss {
                fight.dealt = boss.max_hp - boss.hp;
                fight.capped = boss.capped;
                fight.shed = boss.shed;
            }
            fight.hits = field.hits - fight.hits_at;
            fight.lost += u32::from(matches!(event, Event::ShipLost | Event::GameOver));
            for end in ends {
                fight.time_bonus += end.time_bonus;
                fight.no_hit_bonus += end.no_hit_bonus;
            }
        }
        for formed in field.take_synergies() {
            let k = Synergy::ALL.iter().position(|&s| s == formed).unwrap();
            if stats.synergies[k] == 0 {
                stats.synergies[k] = field.zone();
            }
        }
        for enemy in &field.enemies {
            match enemy.kind {
                Kind::Stacker => stats.met[0] = true,
                Kind::Waller => stats.met[1] = true,
                _ => {}
            }
        }
        if let Some(from) = boss_from {
            let fell = event == Event::StageClear || field.cleared();
            let escaped = event == Event::BossEscaped;
            let over = event == Event::GameOver;
            if fell || escaped || over {
                let fight = stats.bosses.last_mut().unwrap();
                fight.steps = step + 1 - from;
                fight.fell = fell;
                fight.escaped = escaped;
                if fell {
                    fight.dealt = fight.max_hp;
                }
                let destroyed = fight.dealt.saturating_sub(fight.shed);
                fight.share = if fell {
                    1.0
                } else {
                    destroyed as f32 / fight.max_hp.max(1) as f32
                };
                boss_from = None;
            }
        }
        books.step(&field, (leg, lap, scrap, event), &mut stats.economy);
        let wipes = field.take_wipes();
        stats
            .economy
            .wipe_steps
            .extend(wipes.iter().map(|w| w.steps));
        // A ship lost (a CADET clear ends the run with ships left).
        let lost = matches!(event, Event::ShipLost | Event::GameOver) && field.banked.is_none();
        let shields = &mut stats.lap_shields[lap as usize - 1];
        if !shield && field.ship.shield {
            match leg {
                Leg::Salvage | Leg::Dock(_) => shields.pods += 1,
                Leg::Waves | Leg::Warning(_) | Leg::Boss if leg == field.leg => shields.drops += 1,
                _ => shields.starts += 1,
            }
        }
        if shield && !field.ship.shield && field.hits > hits {
            shields.absorbed += 1;
        }
        match (leg, field.leg) {
            (Leg::Clear(_), Leg::Waves) | (_, Leg::Waves) if step == 0 => {
                let d = field.difficulty();
                stats.danger.push((run_sector(&field), d, d, d));
            }
            (Leg::Clear(_), Leg::Waves) => {
                let d = field.difficulty();
                stats.danger.push((run_sector(&field), d, d, d));
            }
            (Leg::Warning(_), Leg::Boss) => {
                if let Some(last) = stats.danger.last_mut() {
                    last.2 = field.difficulty();
                }
                let (d, shown) = (field.difficulty(), field.shown_danger());
                stats
                    .shown
                    .push((run_sector(&field), lap_of(&field), d, shown));
                let held = Family::ALL.iter().position(|&f| f == field.ship.family);
                stats.boss_family[held.unwrap_or(0)] += 1;
            }
            _ => {}
        }
        if event == Event::StageClear
            && let Some(last) = stats.danger.last_mut()
        {
            last.3 = field.difficulty();
        }
        if matches!(event, Event::StageClear | Event::BossEscaped) {
            stats.splits.push((field.run_sector(), field.score));
        }
        stats.steps = step + 1;
        // Kills: this step's new blasts of enemies, with their points and
        // multipliers. (A boss's first blast lasts twice as long, so it
        // counts here too, `POP_STEPS` after its fall: the shares of
        // rounds two and three include the bosses' own points.)
        stats.all.count(&field, links);
        if lap == 1 {
            stats.lap1.count(&field, links);
            stats.lap1_steps = step + 1;
            stats.lap1_score = field.score;
        }
        let index = sector as usize - 1;
        if stats.sector_hits.len() <= index {
            stats.sector_hits.resize(index + 1, (0, 0));
            stats.sector_losses.resize(index + 1, 0);
            stats.sector_power.resize(index + 1, field.power());
            stats.sector_lvl0.resize(index + 1, 0);
        }
        stats.sector_losses[index] += u32::from(lost);
        stats.sector_hits[index].0 += field.hits - hits;
        stats.sector_hits[index].1 += u32::from(fight);
        stats.sector_lvl0[index] += u32::from(fight && field.ship.level == 0);
        // Ships granted by the score (one a step; not with the stock
        // full, which pays points).
        let gained = event == Event::ExtraLife && field.lives > lives;
        stats.extra_lives += u32::from(gained);
        if gained {
            stats.first_ship.get_or_insert(sector);
        }
        let ships = &mut stats.lap_ships[lap as usize - 1];
        ships.0 += u32::from(gained);
        ships.1 += u32::from(lost);
        if event == Event::ZoneStart && lap_of(&field) > lap {
            stats.lap_starts.push(step + 1);
            stats.lap_scores.push(field.score);
            stats.lap_ships.push((0, 0));
            stats.lap_shields.push(Shields::default());
        }
        salvage = if field.leg == Leg::Salvage {
            salvage + 1
        } else {
            0
        };
        stats.longest_salvage = stats.longest_salvage.max(salvage);
        if lap == 1 {
            if field.cleared()
                && let Some(tally) = field.tally
            {
                let sources = &mut stats.sources;
                sources.bosses += tally.boss;
                sources.no_hit += tally.no_hit;
                sources.no_miss += tally.no_miss;
                sources.no_bomb += tally.no_bomb;
                sources.chain += tally.chain_bonus;
                stats.boss_steps.push(tally.steps);
            }
            if event == Event::GameOver
                && let Some(bonus) = field.banked
            {
                // The bank bonus (credited as the bot banked).
                stats.sources.victory += bonus;
            }
        }
        let _ = score;
        if lost {
            stats.first_loss.get_or_insert(step + 1);
        }
        // FIRST LIGHT reached (gate 2): the lap 1 win before round
        // fifteen.
        let first_light = field.leg == Leg::Gate && field.zone() == FIRST_LIGHT;
        if field.leg == Leg::Gate && leg != Leg::Gate {
            let gate = field.zone();
            stats.gates.push((gate, step + 1, field.score, field.lives));
        }
        if first_light && !stats.won {
            stats.win_steps = Some(step + 1);
            stats.won = true;
            stats.win_score = Some(field.score - field.banked.unwrap_or(0));
        }
        if event == Event::GameOver || run_sector(&field) > last {
            break;
        }
    }
    // The field counts the same ships the bot saw go.
    let lost: u32 = stats.lap_ships.iter().map(|s| s.1).sum();
    assert_eq!(field.ships_lost(), lost, "seed {seed}");
    stats.laps = lap_of(&field);
    stats.banked = field.banked;
    stats.economy.waves = field.waves;
    stats.economy.wipes = field.wipe_count;
    stats.sector = run_sector(&field);
    stats.score = field.score;
    stats.fractures = Fracture::ALL.map(|f| field.fractures.rank(f));
    stats
}

/// The economy's bookkeeping between steps.
#[derive(Default)]
struct Books {
    /// Pods seen, by set and item.
    pods: std::collections::HashSet<(u32, Item)>,
    /// Items offered this lap, and taken this run.
    lap_offers: u64,
    taken: u64,
    /// The shop visit under way: (lap, scrap on arrival, bought).
    shop: Option<(u32, u32, u32)>,
    /// The sector seen last: (lap, stage).
    sector: (u32, u32),
}

impl Books {
    /// One step: `before` is the leg, lap and scrap before it, and its
    /// event.
    fn step(
        &mut self,
        field: &Field,
        (leg, lap, scrap, event): (Leg, u32, u32, Event),
        economy: &mut Economy,
    ) {
        if lap_of(field) != lap {
            self.lap_offers = 0;
            economy.offered.push(0);
            economy.repeats.push(0);
        }
        if (lap_of(field), field.stage) != self.sector {
            self.sector = (lap_of(field), field.stage);
            let held = field
                .cargo
                .iter()
                .chain(field.boss_offer.iter().flat_map(|o| &o.1));
            let docked = field.pedestals.iter().filter(|_| !field.node.fights());
            let items = held.copied().chain(docked.map(|p| p.item)).collect();
            economy.sectors.push((field.zone(), field.stage, items));
        }
        let index = lap_of(field) as usize - 1;
        for p in &field.pedestals {
            // A pod counts on its first step; an active swapped out (taken
            // before) and a service are not offers.
            let fresh = self.pods.insert((p.set, p.item));
            if fresh && !p.item.is_service() && self.taken & p.item.bit() == 0 {
                economy.offered[index] += 1;
                if self.lap_offers & p.item.bit() != 0 {
                    economy.repeats[index] += 1;
                }
                self.lap_offers |= p.item.bit();
            }
        }
        if let Some(item) = field.taken
            && !item.is_service()
        {
            self.taken |= item.bit();
        }
        let in_shop = matches!(field.leg, Leg::Dock(_)) && field.node == Node::Shop;
        match (self.shop.as_mut(), in_shop) {
            (None, true) => self.shop = Some((lap_of(field), field.scrap, 0)),
            (Some(visit), true) => visit.2 += u32::from(field.scrap < scrap),
            (Some(_), false) => economy.shops.extend(self.shop.take()),
            (None, false) => {}
        }
        economy.scrap += field.scrap.saturating_sub(scrap);
        let fell = event == Event::StageClear || field.cleared();
        if fell && leg == Leg::Boss && field.node.fights() {
            let (mut pods, mut items) = (0, 0);
            if field.leg == Leg::Salvage {
                let newest = field.pedestals.iter().map(|p| p.set).max();
                for p in field.pedestals.iter().filter(|p| Some(p.set) == newest) {
                    pods += 1;
                    items += u32::from(!p.item.is_service());
                }
            }
            economy.bosses.push((lap_of(field), pods, items));
        }
    }
}

/// The median of `values` (0 for none).
pub fn median<T: Copy + Ord + Default>(values: &mut [T]) -> T {
    values.sort_unstable();
    values.get(values.len() / 2).copied().unwrap_or_default()
}
