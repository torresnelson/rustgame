//! The stage scripts: which waves come in at which step of a stage, and
//! which of them carry an item. Every stage runs `STAGE_STEPS` steps of
//! waves, then its boss; after the last script the first comes round
//! again, harder.

use crate::Pickup::{self, Bomb, Shield, Spread};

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
    /// Turrets built into the station, coming down with it at these `x`.
    Turrets(&'static [f32]),
    /// A gunship that comes down at `x`, hovers and fires, then leaves.
    Gunship { x: f32 },
}

/// One line of a script: at step `at` of the stage, `wave` comes in, and
/// its last enemy carries `drop` (drawn marked) if there is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub at: u32,
    pub wave: Wave,
    pub drop: Option<Pickup>,
}

const fn cue(at: u32, wave: Wave, drop: Option<Pickup>) -> Cue {
    Cue { at, wave, drop }
}

const fn column(x: f32, count: u32) -> Wave {
    Wave::Column { x, count }
}

const fn vee(x: f32, arm: u32) -> Wave {
    Wave::Vee { x, arm }
}

const fn sweep(left: bool, y: f32, count: u32) -> Wave {
    Wave::Sweep { left, y, count }
}

const fn gunship(x: f32) -> Wave {
    Wave::Gunship { x }
}

/// Stage 1, over the outpost: darts and sweeps, a few turrets.
const OUTPOST: &[Cue] = &[
    cue(60, column(60.0, 4), None),
    cue(180, column(180.0, 4), None),
    cue(300, vee(120.0, 2), Some(Spread)),
    cue(450, sweep(true, 50.0, 5), None),
    cue(600, Wave::Turrets(&[60.0, 180.0]), None),
    cue(720, sweep(false, 70.0, 5), Some(Shield)),
    cue(880, column(40.0, 5), None),
    cue(940, column(200.0, 5), None),
    cue(1080, gunship(120.0), Some(Spread)),
    cue(1300, vee(80.0, 2), None),
    cue(1400, vee(160.0, 2), None),
    cue(1520, Wave::Turrets(&[40.0, 120.0, 200.0]), Some(Bomb)),
    cue(1680, sweep(true, 40.0, 6), None),
    cue(1800, sweep(false, 70.0, 6), None),
    cue(1940, gunship(70.0), None),
    cue(2040, column(180.0, 5), Some(Spread)),
    cue(2180, vee(120.0, 3), None),
    cue(2280, Wave::Turrets(&[80.0, 160.0]), None),
];

/// Stage 2, over the refinery: more turrets and crossing sweeps.
const REFINERY: &[Cue] = &[
    cue(60, sweep(true, 60.0, 5), None),
    cue(160, sweep(false, 40.0, 5), None),
    cue(280, Wave::Turrets(&[50.0, 120.0, 190.0]), Some(Spread)),
    cue(440, vee(120.0, 3), None),
    cue(580, column(40.0, 5), None),
    cue(620, column(120.0, 5), None),
    cue(660, column(200.0, 5), Some(Shield)),
    cue(820, gunship(60.0), None),
    cue(900, gunship(180.0), Some(Spread)),
    cue(1140, Wave::Turrets(&[30.0, 90.0, 150.0, 210.0]), None),
    cue(1300, sweep(true, 70.0, 6), None),
    cue(1360, sweep(false, 50.0, 6), Some(Bomb)),
    cue(1520, vee(70.0, 2), None),
    cue(1580, vee(170.0, 2), None),
    cue(1720, gunship(120.0), Some(Spread)),
    cue(1940, Wave::Turrets(&[60.0, 180.0]), None),
    cue(2040, column(80.0, 6), None),
    cue(2100, column(160.0, 6), None),
    cue(2240, sweep(true, 40.0, 6), Some(Shield)),
];

/// Stage 3, over the fortress core: gunships, turret rows and dense
/// columns.
const FORTRESS: &[Cue] = &[
    cue(60, Wave::Turrets(&[40.0, 100.0, 140.0, 200.0]), None),
    cue(220, vee(120.0, 3), Some(Spread)),
    cue(360, gunship(60.0), None),
    cue(420, gunship(180.0), None),
    cue(660, sweep(true, 50.0, 6), None),
    cue(740, sweep(false, 70.0, 6), Some(Shield)),
    cue(900, Wave::Turrets(&[30.0, 120.0, 210.0]), None),
    cue(980, column(70.0, 6), None),
    cue(1040, column(170.0, 6), Some(Bomb)),
    cue(1200, gunship(120.0), Some(Spread)),
    cue(1440, vee(80.0, 3), None),
    cue(1540, vee(160.0, 3), None),
    cue(
        1660,
        Wave::Turrets(&[50.0, 110.0, 130.0, 190.0]),
        Some(Spread),
    ),
    cue(1820, sweep(true, 40.0, 7), None),
    cue(1880, sweep(false, 70.0, 7), None),
    cue(2020, gunship(60.0), None),
    cue(2080, gunship(180.0), Some(Shield)),
    cue(2300, column(120.0, 6), None),
];

/// Every stage's script, in order; they loop.
pub const STAGES: [&[Cue]; 3] = [OUTPOST, REFINERY, FORTRESS];

/// The script for stage `stage` (1 is the first).
pub fn script(stage: u32) -> &'static [Cue] {
    STAGES[(stage.max(1) as usize - 1) % STAGES.len()]
}
