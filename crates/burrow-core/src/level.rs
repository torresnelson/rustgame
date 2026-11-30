//! Seeded level generation and the rules that tighten level by level.
//!
//! A level is dirt everywhere, then (in this order) the spawn pocket, the
//! den and its tunnel, straight tunnels, crystal clusters in the dirt and
//! boulders resting on dirt. The rules that keep it fair:
//!
//! - the spawn is three tunnel cells in the middle, with no crystal in
//!   them and no boulder in its column, the columns beside it, or next to
//!   it, so nothing can fall on the player at the start;
//! - every boulder has dirt under it, so none moves until something digs;
//! - no boulder within two cells of the den, so enemies can always come out.

use crate::{COLS, Cell, Pos, ROWS};

/// What gets harder from level to level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Enemies that come out of the den over the level.
    pub enemies: u32,
    /// Most enemies out at once.
    pub alive: usize,
    /// Steps between two enemies coming out.
    pub spawn_every: u32,
    /// Steps a walker takes to cross a cell.
    pub walker_steps: u32,
    /// Steps a digger takes to dig through a cell.
    pub digger_steps: u32,
    /// Most diggers at once.
    pub diggers: usize,
    /// Steps a walker walks before it may turn digger.
    pub dig_after: u32,
    /// Straight tunnels dug before the start.
    pub tunnels: u32,
    /// Crystal clusters.
    pub clusters: u32,
    /// Boulders.
    pub boulders: u32,
}

/// The rules of level `level` (1 is the first).
pub fn rules(level: u32) -> Rules {
    let n = level.max(1) - 1;
    let walker_steps = 14u32.saturating_sub(n).max(9);
    Rules {
        enemies: (4 + 2 * n).min(16),
        alive: (3 + n as usize / 2).min(6),
        spawn_every: 240u32.saturating_sub(20 * n).max(120),
        walker_steps,
        digger_steps: walker_steps + 8,
        diggers: (1 + n as usize / 3).min(3),
        dig_after: 900u32.saturating_sub(60 * n).max(420),
        tunnels: (6 + n).min(11),
        clusters: (6 + n).min(11),
        boulders: (6 + n).min(14),
    }
}

/// A freshly generated level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    /// Row by row, [`COLS`] a row.
    pub cells: Vec<Cell>,
    /// Where the player starts (and comes back after a lost life).
    pub spawn: Pos,
    /// Where enemies come out: a top corner.
    pub den: Pos,
    pub boulders: Vec<Pos>,
}

/// The player's start, in the middle of the field.
pub const SPAWN: Pos = (COLS / 2, ROWS / 2);

/// The den's corner: top left on odd levels, top right on even ones.
pub fn den(level: u32) -> Pos {
    if level.is_multiple_of(2) {
        (COLS - 1, 0)
    } else {
        (0, 0)
    }
}

pub(crate) fn index((x, y): Pos) -> usize {
    (y * COLS + x) as usize
}

pub(crate) fn inside((x, y): Pos) -> bool {
    (0..COLS).contains(&x) && (0..ROWS).contains(&y)
}

/// Cells where nothing may be placed: the spawn pocket and its ring.
fn near_spawn((x, y): Pos) -> bool {
    (x - SPAWN.0).abs() <= 2 && (y - SPAWN.1).abs() <= 1
}

/// Cells a boulder may never rest on: over or beside the spawn, by it,
/// or by the den.
pub fn no_boulder(level: u32, (x, y): Pos) -> bool {
    let over_spawn = (x - SPAWN.0).abs() <= 1 && y <= SPAWN.1 + 1;
    let (dx, dy) = den(level);
    let by_den = (x - dx).abs() <= 2 && (y - dy).abs() <= 2;
    over_spawn || near_spawn((x, y)) || by_den
}

fn dig(cells: &mut [Cell], pos: Pos) {
    if inside(pos) {
        cells[index(pos)].dirt = false;
    }
}

/// Level `level` from `seed`: the same pair always gives the same map.
pub fn generate(level: u32, seed: u64) -> Map {
    let rules = rules(level);
    let mut rng = fastrand::Rng::with_seed(seed ^ u64::from(level).wrapping_mul(0x9E37_79B9));
    let mut cells = vec![
        Cell {
            dirt: true,
            crystal: false,
            gold: false,
        };
        (COLS * ROWS) as usize
    ];
    for dx in -1..=1 {
        dig(&mut cells, (SPAWN.0 + dx, SPAWN.1));
    }
    let den = den(level);
    let out = if den.0 == 0 { 1 } else { -1 };
    for k in 0..3 {
        dig(&mut cells, (den.0 + out * k, 0));
    }
    dig(&mut cells, (den.0 + out * 2, 1));
    for _ in 0..rules.tunnels {
        let start = (rng.i32(0..COLS), rng.i32(1..ROWS));
        let length = rng.i32(3..=6);
        let across = rng.bool();
        for k in 0..length {
            let pos = if across {
                (start.0 + k, start.1)
            } else {
                (start.0, start.1 + k)
            };
            dig(&mut cells, pos);
        }
    }
    const SHAPES: [&[Pos]; 3] = [
        &[(0, 0), (1, 0), (0, 1), (1, 1)],
        &[(0, 0), (1, 0), (2, 0)],
        &[(0, 0), (0, 1), (0, 2)],
    ];
    let mut placed = 0;
    let mut tries = 0;
    while placed < rules.clusters && tries < 200 {
        tries += 1;
        let anchor = (rng.i32(0..COLS - 1), rng.i32(1..ROWS - 1));
        let shape = SHAPES[rng.usize(0..SHAPES.len())];
        let spots: Vec<Pos> = shape
            .iter()
            .map(|&(dx, dy)| (anchor.0 + dx, anchor.1 + dy))
            .filter(|&pos| inside(pos) && cells[index(pos)].dirt && !near_spawn(pos))
            .collect();
        if spots.len() < 2 {
            continue;
        }
        for pos in spots {
            cells[index(pos)].crystal = true;
        }
        placed += 1;
    }
    let mut boulders = Vec::new();
    let mut tries = 0;
    while boulders.len() < rules.boulders as usize && tries < 400 {
        tries += 1;
        let pos = (rng.i32(0..COLS), rng.i32(1..ROWS - 1));
        let below = (pos.0, pos.1 + 1);
        let cell = cells[index(pos)];
        if !cell.dirt
            || cell.crystal
            || !cells[index(below)].dirt
            || no_boulder(level, pos)
            || boulders.contains(&pos)
        {
            continue;
        }
        // The boulder fills its cell: dug out under it once it falls.
        cells[index(pos)].dirt = false;
        boulders.push(pos);
    }
    Map {
        cells,
        spawn: SPAWN,
        den,
        boulders,
    }
}
