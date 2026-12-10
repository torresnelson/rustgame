//! The sector scripts: which waves come in at which step of a stage, and
//! which of them carry a pickup. A stage's script is generated from the
//! run's seed and the stage number alone ([`plan_rng`]), so it does not
//! depend on how the fight goes: blocks of waves from a catalogue
//! ([`BLOCKS`]), the harder ones only from a given difficulty on, picked
//! within a budget that grows with the difficulty and paced over the
//! stage, each mirrored and shifted. Some blocks are led by an elite
//! ([`Elite`]) on their last wave, more of them in a nest. Every stage
//! runs `STAGE_STEPS` steps of waves, then its boss. Each fight on the
//! run's route ([`crate::route`]) gets one (a hard node or a nest is
//! planned one difficulty up); docks have none.

use crate::Pickup::{self, Bomb, Gun, Shield};
use crate::{
    Elite, Family, LEVELS, PLAYER_TOP, STAGE_STEPS, SWEEP_DIP, WALL_GAP_STEPS, WALL_Y, WIDTH,
    difficulty, level,
};
use fastrand::Rng;

/// A group of enemies that comes in together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    /// Darts one after another, straight down at `x`.
    Column { x: f32, count: u32 },
    /// Darts in a V, point first, centred on `x`, `arm` darts each side of
    /// the leader.
    Vee { x: f32, arm: u32 },
    /// Sweepers one after another across from the left (or the right) at
    /// height `y`, dipping towards the ship's zone and back.
    Sweep { left: bool, y: f32, count: u32 },
    /// Turrets built into the station, coming down with it.
    Turrets(Guns),
    /// A gunship that comes down at `x`, hovers and fires, then leaves.
    Gunship { x: f32 },
    /// A cargo freighter that comes down at `x`, waits and leaves; shot
    /// down, it drops scrap and an item pod.
    Freighter { x: f32 },
    /// Mine layers one after another across from the left (or the right)
    /// at height `y`, leaving mines behind them.
    Layers { left: bool, y: f32, count: u32 },
    /// A pack of hunters one after another down from `x`, each steering
    /// towards the ship.
    Hunters { x: f32, count: u32 },
    /// STACKERs one after another, the first at `x` and the rest
    /// `STACK_DX` px either side in turn, each diving to fire its stack
    /// (round sixteen).
    Stackers { x: f32, count: u32 },
    /// A WALLER crossing from the left (or the right) at height `y`,
    /// dropping walls of bullets with one gap (round sixteen).
    Waller { left: bool, y: f32 },
}

/// The most turrets in one wave.
pub const MAX_GUNS: usize = 4;

/// Where a wave's turrets stand across the field (up to `MAX_GUNS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guns {
    pub xs: [f32; MAX_GUNS],
    pub len: u8,
}

impl Guns {
    /// Turrets at `xs`; any past `MAX_GUNS` are left out.
    pub fn new(xs: &[f32]) -> Self {
        let mut guns = Self {
            xs: [0.0; MAX_GUNS],
            len: xs.len().min(MAX_GUNS) as u8,
        };
        guns.xs[..guns.len as usize].copy_from_slice(&xs[..guns.len as usize]);
        guns
    }

    /// The turrets' x positions.
    pub fn xs(&self) -> &[f32] {
        &self.xs[..self.len as usize]
    }
}

/// One line of a script: at step `at` of the stage, `wave` comes in, and
/// its last enemy carries `drop` (drawn marked) if there is one, and is
/// an `elite` if there is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub at: u32,
    pub wave: Wave,
    pub drop: Option<Pickup>,
    pub elite: Option<Elite>,
}

/// A wave of a block, before the block is mirrored and shifted: as
/// [`Wave`], with `x` in px within `X_MIN..=X_MAX`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Column {
        x: f32,
        count: u32,
    },
    Vee {
        x: f32,
        arm: u32,
    },
    Sweep {
        left: bool,
        y: f32,
        count: u32,
    },
    Turrets(&'static [f32]),
    Gunship {
        x: f32,
    },
    Freighter {
        x: f32,
    },
    Layers {
        left: bool,
        y: f32,
        count: u32,
    },
    Hunters {
        x: f32,
        count: u32,
    },
    /// Stackers; `led`: the last is an armoured elite (the twist).
    Stackers {
        x: f32,
        count: u32,
        led: bool,
    },
    Waller {
        left: bool,
        y: f32,
    },
}

impl Shape {
    /// The x positions it covers.
    fn xs(&self) -> &[f32] {
        match self {
            Shape::Column { x, .. }
            | Shape::Vee { x, .. }
            | Shape::Gunship { x }
            | Shape::Freighter { x }
            | Shape::Hunters { x, .. }
            | Shape::Stackers { x, .. } => std::slice::from_ref(x),
            Shape::Turrets(xs) => xs,
            Shape::Sweep { .. } | Shape::Layers { .. } | Shape::Waller { .. } => &[],
        }
    }
}

/// A wave of a block, `at` steps after the block starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: u32,
    pub shape: Shape,
}

/// A few waves that make one move of a script, taken from the hand-made
/// scripts of the first version.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub name: &'static str,
    /// Steps from the block's start before the next block's gap starts.
    pub span: u32,
    /// What it spends of the stage's budget.
    pub cost: u32,
    /// The lowest difficulty it comes in at.
    pub from: u32,
    pub parts: &'static [Part],
}

impl Block {
    /// The step of its last wave, from its start.
    pub fn last(&self) -> u32 {
        self.parts.iter().map(|p| p.at).max().unwrap_or(0)
    }

    /// Whether it brings turrets (which need station hull under them).
    pub fn has_turrets(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p.shape, Shape::Turrets(_)))
    }

    /// Whether it brings a freighter (at most one a sector).
    pub fn has_freighter(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p.shape, Shape::Freighter { .. }))
    }

    /// The leftmost and rightmost x it covers, if any.
    fn extent(&self) -> Option<(f32, f32)> {
        let xs = self.parts.iter().flat_map(|p| p.shape.xs().iter().copied());
        xs.fold(None, |span, x| match span {
            None => Some((x, x)),
            Some((lo, hi)) => Some((x.min(lo), x.max(hi))),
        })
    }
}

/// The first wave of a stage comes in at this step ...
pub const FIRST_CUE: u32 = 60;
/// ... and the last at this step at the latest.
pub const LAST_CUE: u32 = STAGE_STEPS - 120;
/// Steps of quiet after a block's span, at least and at most.
pub const GAP_MIN: u32 = 40;
pub const GAP_MAX: u32 = 90;
/// A block is shifted across by up to this many px either way.
pub const SHIFT_MAX: f32 = 40.0;
/// Waves stand within these x.
pub const X_MIN: f32 = 8.0;
pub const X_MAX: f32 = WIDTH - 8.0;
/// Sweeps fly no lower than this, so their dip stays above the ship.
pub const SWEEP_Y_MAX: f32 = PLAYER_TOP - SWEEP_DIP - 6.0;
/// A stage's budget by its base danger: three more each level.
pub const BUDGETS: [u32; LEVELS] = [18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48];
/// Turret blocks start at least this many steps apart, so each has its
/// own stretch of station hull.
pub const TURRET_SPACING: u32 = 160;
/// The pickups a stage carries, in order through the stage, each on its
/// own wave. The gun pods' families here are placeholders: the field
/// letters them by sector.
pub const DROPS: [Pickup; 5] = [FAN, Shield, FAN, Bomb, FAN];
/// A FAN gun pod.
const FAN: Pickup = Gun(Family::Fan);
/// Salts the plan generator, apart from the fight's and the loot's.
pub const PLAN_SALT: u64 = 0x5EC7_0125_C819_7A11;
/// A block is led by an elite with this chance by base danger (none on
/// the first, `ELITE_FROM`), gunners from `GUNNER_FROM`, and at most
/// `ELITES` a stage.
pub const ELITE_CHANCES: [f32; LEVELS] =
    [0.0, 0.15, 0.2, 0.25, 0.3, 0.35, 0.35, 0.4, 0.45, 0.5, 0.5];
pub const ELITE_MAX: f32 = ELITE_CHANCES[LEVELS - 1];
pub const ELITE_FROM: u32 = 1;
pub const GUNNER_FROM: u32 = 2;
pub const ELITES: [usize; LEVELS] = [3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4];
pub const ELITES_MAX: usize = ELITES[LEVELS - 1];
/// A nest's elites: the chance times this, up to this cap, and at most
/// this many a stage.
pub const NEST_ELITE_MUL: f32 = 2.5;
pub const NEST_ELITE_MAX: f32 = 0.6;
pub const NEST_ELITES_MAX: usize = 6;

const fn part(at: u32, shape: Shape) -> Part {
    Part { at, shape }
}

const fn column(x: f32, count: u32) -> Shape {
    Shape::Column { x, count }
}

const fn vee(x: f32, arm: u32) -> Shape {
    Shape::Vee { x, arm }
}

const fn sweep(left: bool, y: f32, count: u32) -> Shape {
    Shape::Sweep { left, y, count }
}

const fn gunship(x: f32) -> Shape {
    Shape::Gunship { x }
}

const fn layers(left: bool, y: f32, count: u32) -> Shape {
    Shape::Layers { left, y, count }
}

const fn hunters(x: f32, count: u32) -> Shape {
    Shape::Hunters { x, count }
}

const fn stackers(x: f32, count: u32) -> Shape {
    Shape::Stackers {
        x,
        count,
        led: false,
    }
}

const fn waller(left: bool, y: f32) -> Shape {
    Shape::Waller { left, y }
}

const fn block(
    name: &'static str,
    span: u32,
    cost: u32,
    from: u32,
    parts: &'static [Part],
) -> Block {
    Block {
        name,
        span,
        cost,
        from,
        parts,
    }
}

/// Every block a script is made of.
pub const BLOCKS: [Block; 16] = [
    block("column", 60, 1, 0, &[part(0, column(80.0, 4))]),
    block(
        "twin columns",
        120,
        2,
        0,
        &[part(0, column(40.0, 5)), part(60, column(200.0, 5))],
    ),
    block(
        "triple columns",
        140,
        3,
        0,
        &[
            part(0, column(40.0, 5)),
            part(40, column(120.0, 5)),
            part(80, column(200.0, 5)),
        ],
    ),
    block(
        "dense columns",
        120,
        3,
        2,
        &[part(0, column(70.0, 6)), part(60, column(170.0, 6))],
    ),
    block("vee", 60, 1, 0, &[part(0, vee(120.0, 2))]),
    block(
        "vee pair",
        160,
        2,
        0,
        &[part(0, vee(80.0, 2)), part(100, vee(160.0, 2))],
    ),
    block("sweep", 90, 1, 0, &[part(0, sweep(true, 50.0, 5))]),
    block(
        "crossing sweeps",
        150,
        2,
        0,
        &[
            part(0, sweep(true, 70.0, 6)),
            part(60, sweep(false, 50.0, 6)),
        ],
    ),
    block(
        "turret pair",
        60,
        1,
        0,
        &[part(0, Shape::Turrets(&[60.0, 180.0]))],
    ),
    block(
        "turret row of 3",
        80,
        2,
        0,
        &[part(0, Shape::Turrets(&[40.0, 120.0, 200.0]))],
    ),
    block(
        "turret row of 4",
        80,
        3,
        2,
        &[part(0, Shape::Turrets(&[30.0, 90.0, 150.0, 210.0]))],
    ),
    block("gunship", 120, 2, 0, &[part(0, gunship(120.0))]),
    block(
        "gunship pair",
        180,
        3,
        1,
        &[part(0, gunship(60.0)), part(60, gunship(180.0))],
    ),
    block("hunter pack", 120, 2, 1, &[part(0, hunters(120.0, 3))]),
    block("minefield", 160, 2, 2, &[part(0, layers(true, 40.0, 2))]),
    // At most one a sector (see `plan`).
    block(
        "freighter",
        60,
        2,
        0,
        &[part(0, Shape::Freighter { x: 180.0 })],
    ),
];

/// Blocks only zone [`LAP_BLOCKS_ZONE`] and later bring, mixing the enemies a pilot
/// knows: a pincer of crossing sweeps over a dart column, a gunship with
/// a hunter escort, a curtain of mines from both sides.
pub const LAP_BLOCKS: [Block; 3] = [
    block(
        "pincer",
        160,
        3,
        3,
        &[
            part(0, sweep(true, 60.0, 5)),
            part(40, sweep(false, 80.0, 5)),
            part(80, column(120.0, 4)),
        ],
    ),
    block(
        "escort",
        180,
        3,
        3,
        &[
            part(0, gunship(120.0)),
            part(40, hunters(60.0, 2)),
            part(70, hunters(180.0, 2)),
        ],
    ),
    block(
        "mine curtain",
        180,
        3,
        4,
        &[
            part(0, layers(true, 40.0, 2)),
            part(90, layers(false, 70.0, 2)),
        ],
    ),
];

/// The zone each of round sixteen's late kinds is taught in, alone, as
/// leg A's first block ([`LATE_BLOCKS`]' teach blocks).
pub const STACKER_ZONE: u32 = 4;
pub const WALLER_ZONE: u32 = 6;

/// Round sixteen's late kinds (2.7), each taught alone, then tested,
/// then twisted, with the zone each joins the choices from:
/// - STACKER: alone in zone 4, with columns in zone 5, led by an
///   armoured elite in zone 7;
/// - WALLER: alone in zone 6, after a hunter pack in zone 7, two staggered (the
///   second's walls half a beat after the first's) in zone 8.
///
/// The teach blocks also open leg A of their zone ([`teach_block`]).
pub const LATE_BLOCKS: [(u32, Block); 6] = [
    (
        STACKER_ZONE,
        block("stackers", 160, 2, 0, &[part(0, stackers(120.0, 2))]),
    ),
    (
        5,
        block(
            "stacker columns",
            180,
            3,
            0,
            &[
                part(0, column(50.0, 4)),
                part(40, stackers(150.0, 2)),
                part(90, column(190.0, 4)),
            ],
        ),
    ),
    (
        7,
        block(
            "stacker lead",
            200,
            3,
            0,
            &[
                part(0, vee(120.0, 2)),
                part(
                    50,
                    Shape::Stackers {
                        x: 120.0,
                        count: 3,
                        led: true,
                    },
                ),
            ],
        ),
    ),
    (
        WALLER_ZONE,
        block("waller", 300, 3, 0, &[part(0, waller(true, WALL_Y))]),
    ),
    (
        7,
        block(
            "waller hunters",
            400,
            3,
            0,
            &[part(0, hunters(60.0, 3)), part(100, waller(true, WALL_Y))],
        ),
    ),
    (
        8,
        block(
            "waller pair",
            360,
            4,
            0,
            &[
                part(0, waller(true, WALL_Y)),
                part(WALL_GAP_STEPS / 2, waller(false, WALL_Y + 20.0)),
            ],
        ),
    ),
];

/// The teach block that opens leg A (`leg` 1) of `zone`, if any: the
/// late kind's first meeting, alone.
pub fn teach_block(zone: u32, leg: u32) -> Option<&'static Block> {
    let teach = match zone {
        STACKER_ZONE => 0,
        WALLER_ZONE => 3,
        _ => return None,
    };
    (leg == 1).then_some(&LATE_BLOCKS[teach].1)
}

/// A block placed in a script: from step `at`, mirrored left to right or
/// not, then shifted `shift` px across.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub at: u32,
    pub block: &'static Block,
    pub mirror: bool,
    pub shift: f32,
}

impl Placed {
    fn x(&self, x: f32) -> f32 {
        let x = if self.mirror { WIDTH - x } else { x };
        (x + self.shift).clamp(X_MIN, X_MAX)
    }

    fn wave(&self, shape: Shape) -> Wave {
        match shape {
            Shape::Column { x, count } => Wave::Column {
                x: self.x(x),
                count,
            },
            Shape::Vee { x, arm } => Wave::Vee { x: self.x(x), arm },
            Shape::Sweep { left, y, count } => Wave::Sweep {
                left: left != self.mirror,
                y: y.min(SWEEP_Y_MAX),
                count,
            },
            Shape::Turrets(xs) => {
                let mut guns = Guns::new(xs);
                for x in &mut guns.xs[..guns.len as usize] {
                    *x = self.x(*x);
                }
                Wave::Turrets(guns)
            }
            Shape::Gunship { x } => Wave::Gunship { x: self.x(x) },
            Shape::Freighter { x } => Wave::Freighter { x: self.x(x) },
            Shape::Layers { left, y, count } => Wave::Layers {
                left: left != self.mirror,
                y,
                count,
            },
            Shape::Hunters { x, count } => Wave::Hunters {
                x: self.x(x),
                count,
            },
            Shape::Stackers { x, count, .. } => Wave::Stackers {
                x: self.x(x),
                count,
            },
            Shape::Waller { left, y } => Wave::Waller {
                left: left != self.mirror,
                y,
            },
        }
    }

    /// Its waves as cues, with no drops yet.
    pub fn cues(&self) -> impl Iterator<Item = Cue> + '_ {
        self.block.parts.iter().map(|p| Cue {
            at: self.at + p.at,
            wave: self.wave(p.shape),
            drop: None,
            elite: match p.shape {
                Shape::Stackers { led: true, .. } => Some(Elite::Armoured),
                _ => None,
            },
        })
    }
}

/// The stage's budget at base danger `d`.
pub fn budget(d: u32) -> u32 {
    BUDGETS[level(d)]
}

/// The most elites a stage at base danger `d` brings.
pub fn elites_max(d: u32) -> usize {
    ELITES[level(d)]
}

/// The plan generator of stage `stage` of the run seeded `seed`: it
/// depends on nothing else, so neither the fight nor the loot moves it.
pub fn plan_rng(seed: u64, stage: u32) -> Rng {
    Rng::with_seed(seed ^ PLAN_SALT ^ (stage as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// The blocks of stage `stage`, in order. A block may go in once the
/// budget spent so far has come due (the budget is paced evenly from
/// `FIRST_CUE` to `LAST_CUE`), it fits the budget left and the stage, it
/// is not a turret block too close to the last one, and it is not a
/// second freighter.
pub fn plan(stage: u32, rng: &mut Rng) -> Vec<Placed> {
    plan_at(difficulty(stage), rng)
}

/// [`plan`] for a stage at base danger `d`.
pub fn plan_at(d: u32, rng: &mut Rng) -> Vec<Placed> {
    plan_from(d, rng, &BLOCKS, &[], budget(d), None)
}

/// The `LAP_BLOCKS` join the choices from this zone (the second lap's
/// before round fifteen).
pub const LAP_BLOCKS_ZONE: u32 = 3;

/// [`plan_at`] in zone `zone`: from [`LAP_BLOCKS_ZONE`] the
/// `LAP_BLOCKS` join the choices (zones before plan exactly as
/// [`plan_at`]).
pub fn plan_lap(d: u32, rng: &mut Rng, zone: u32) -> Vec<Placed> {
    plan_budget(d, rng, zone, budget(d))
}

/// [`plan_lap`] spending `budget` instead of [`budget`]`(d)`, paced over
/// the same cues (a smaller budget spaces its blocks further apart).
pub fn plan_budget(d: u32, rng: &mut Rng, zone: u32, budget: u32) -> Vec<Placed> {
    plan_leg(d, rng, zone, 0, budget)
}

/// [`plan_budget`] for leg `leg` (1 to 4; 0 for none) of `zone`: from
/// their zones the [`LATE_BLOCKS`] join the choices, and a late kind's
/// teach block ([`teach_block`]) opens leg A of its zone. Zones before
/// [`STACKER_ZONE`] plan exactly as before round sixteen.
pub fn plan_leg(d: u32, rng: &mut Rng, zone: u32, leg: u32, budget: u32) -> Vec<Placed> {
    let lap = if zone >= LAP_BLOCKS_ZONE {
        &LAP_BLOCKS[..]
    } else {
        &[]
    };
    let late = LATE_BLOCKS
        .iter()
        .filter(|(from, _)| zone >= *from)
        .map(|(_, block)| block);
    let extra: Vec<&'static Block> = lap.iter().chain(late).collect();
    plan_from(d, rng, &BLOCKS, &extra, budget, teach_block(zone, leg))
}

/// [`plan_at`] choosing from `blocks` and then `extra`, on `budget`,
/// opening with `first` if there is one.
fn plan_from(
    d: u32,
    rng: &mut Rng,
    blocks: &'static [Block],
    extra: &[&'static Block],
    budget: u32,
    first: Option<&'static Block>,
) -> Vec<Placed> {
    let pace = (LAST_CUE - FIRST_CUE) / budget.max(1);
    let mut placed: Vec<Placed> = Vec::new();
    let (mut at, mut spent) = (FIRST_CUE, 0);
    let mut last_guns: Option<u32> = None;
    let mut freighter = false;
    let mut first = first;
    loop {
        let choices: Vec<&'static Block> = blocks
            .iter()
            .chain(extra.iter().copied())
            .filter(|b| b.from <= d && spent + b.cost <= budget && at + b.last() <= LAST_CUE)
            .filter(|b| !b.has_turrets() || last_guns.is_none_or(|t| at >= t + TURRET_SPACING))
            .filter(|b| !(freighter && b.has_freighter()))
            .collect();
        let block = match first.take() {
            Some(block) => block,
            None => match choices.get(rng.usize(..choices.len().max(1))) {
                Some(&block) => block,
                None => break,
            },
        };
        let mirror = rng.bool();
        let mut shift = rng.i32(-(SHIFT_MAX as i32)..=SHIFT_MAX as i32) as f32;
        if let Some((lo, hi)) = block.extent() {
            let (lo, hi) = if mirror {
                (WIDTH - hi, WIDTH - lo)
            } else {
                (lo, hi)
            };
            shift = shift.clamp(X_MIN - lo, X_MAX - hi);
        }
        placed.push(Placed {
            at,
            block,
            mirror,
            shift,
        });
        if block.has_turrets() {
            last_guns = Some(at);
        }
        freighter |= block.has_freighter();
        spent += block.cost;
        at = (at + block.span + rng.u32(GAP_MIN..=GAP_MAX)).max(FIRST_CUE + spent * pace);
    }
    placed
}

/// The chance that a block at base danger `d` is led by an elite.
pub fn elite_chance(d: u32) -> f32 {
    ELITE_CHANCES[level(d)]
}

/// The chance in a nest: `elite_chance` times `NEST_ELITE_MUL`, up to
/// `NEST_ELITE_MAX`.
pub fn nest_elite_chance(d: u32) -> f32 {
    (elite_chance(d) * NEST_ELITE_MUL).min(NEST_ELITE_MAX)
}

/// The script of stage `stage`: its planned blocks' waves in order, some
/// blocks' last waves led by an elite (`elite_chance`, at most
/// `ELITES_MAX`), with the `DROPS` spread evenly over them, each on its
/// own wave.
pub fn generate(stage: u32, rng: &mut Rng) -> Vec<Cue> {
    generate_for(stage, rng, false)
}

/// Like [`generate`], for a nest when `nest` is set: elites come at
/// `nest_elite_chance`, up to `NEST_ELITES_MAX`. The draws are the same,
/// so the blocks are too.
pub fn generate_for(stage: u32, rng: &mut Rng, nest: bool) -> Vec<Cue> {
    generate_at(difficulty(stage), rng, nest)
}

/// [`generate_for`] for a stage at base danger `d` (its number, node,
/// lap and heat together).
pub fn generate_at(d: u32, rng: &mut Rng, nest: bool) -> Vec<Cue> {
    generate_lap(d, rng, nest, 1)
}

/// [`generate_at`] in zone `zone`: from [`LAP_BLOCKS_ZONE`] its plan
/// may hold `LAP_BLOCKS` ([`plan_lap`]); zone 1 is exactly
/// [`generate_at`].
pub fn generate_lap(d: u32, rng: &mut Rng, nest: bool, zone: u32) -> Vec<Cue> {
    generate_budget(d, rng, nest, zone, budget(d))
}

/// [`generate_lap`] on `budget` instead of [`budget`]`(d)` ([`plan_budget`]):
/// fewer blocks, the same elite rolls and the `DROPS` spread over the
/// waves there are.
pub fn generate_budget(d: u32, rng: &mut Rng, nest: bool, zone: u32, budget: u32) -> Vec<Cue> {
    generate_leg(d, rng, nest, zone, 0, budget)
}

/// [`generate_budget`] for leg `leg` of `zone` ([`plan_leg`]).
pub fn generate_leg(
    d: u32,
    rng: &mut Rng,
    nest: bool,
    zone: u32,
    leg: u32,
    budget: u32,
) -> Vec<Cue> {
    let (chance, most) = if nest {
        (nest_elite_chance(d), NEST_ELITES_MAX)
    } else {
        (elite_chance(d), elites_max(d))
    };
    let mut cues = Vec::new();
    let mut elites = 0;
    // A teach block comes plain.
    let mut teach = teach_block(zone, leg).is_some();
    for placed in plan_leg(d, rng, zone, leg, budget) {
        let start = cues.len();
        cues.extend(placed.cues());
        // One roll per block, so the elites do not shift the blocks.
        let roll = rng.f32();
        let kind = rng.u32(..if d >= GUNNER_FROM { 3 } else { 2 });
        let plain = std::mem::take(&mut teach);
        let last = cues[start..].iter_mut().max_by_key(|c| c.at);
        if let Some(cue) = last.filter(|_| !plain && roll < chance && elites < most) {
            cue.elite = Some([Elite::Armoured, Elite::Shielded, Elite::Gunner][kind as usize]);
            elites += 1;
        }
    }
    cues.sort_by_key(|c| c.at);
    let n = cues.len();
    for (k, &drop) in DROPS.iter().enumerate() {
        if let Some(cue) = cues.get_mut((2 * k + 1) * n / (2 * DROPS.len())) {
            cue.drop = Some(drop);
        }
    }
    cues
}
