//! The space stations under the fighter. Each stage's course is open space
//! with station structures that come and go: hull decks with raised edges,
//! panels, window strips, vents and hatches, with girders, docking arms,
//! masts and pipes reaching out over space. A stage's plan is laid out
//! once, on a grid of `TILE` px tiles `COLUMNS` wide and `PLAN_ROWS` long
//! (it repeats after that), from the stage's [`Theme`], a seed, and where
//! the stage's ground turrets will be, so every turret sits on hull.
//!
//! Rows count up the course, as in [`Field::tile_at`](crate::Field::tile_at):
//! a higher row is further ahead, so it shows higher on the screen.

use crate::{TILE, WIDTH};
use fastrand::Rng;

/// Tiles across the field.
pub const COLUMNS: i32 = (WIDTH / TILE) as i32;
/// A plan is this many rows long (64 s of scrolling), then repeats.
pub const PLAN_ROWS: i64 = 240;
/// Open rows at the start of a plan, so a stage opens on open space
/// (short: the fortress sends turrets in at once).
pub const OPEN_START: i64 = 2;
/// Open rows at the end of a plan, so it repeats with a gap.
pub const OPEN_END: i64 = 8;
/// Open space between two structures, in rows: at least this...
pub const GAP_MIN: i64 = 5;
/// ...and, between random structures, at most this.
pub const GAP_MAX: i64 = 16;
/// A random structure's length in rows.
pub const LENGTH_MIN: i64 = 10;
pub const LENGTH_MAX: i64 = 28;
/// A turret's emplacement reaches this many tiles round its own tile.
pub const EMPLACEMENT: i32 = 2;

/// The three kinds of station, one per stage, in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    /// A grey and blue outpost with radar dishes.
    Outpost,
    /// A copper and amber refinery with tanks and grates.
    Refinery,
    /// A dark violet fortress with glowing core vents.
    Fortress,
}

impl Theme {
    /// The theme of stage `stage` (1 is the first); they loop.
    pub fn of_stage(stage: u32) -> Self {
        match (stage.max(1) - 1) % 3 {
            0 => Theme::Outpost,
            1 => Theme::Refinery,
            _ => Theme::Fortress,
        }
    }

    /// Its name for banners.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Outpost => "OUTPOST",
            Theme::Refinery => "REFINERY",
            Theme::Fortress => "FORTRESS",
        }
    }
}

/// One tile of a station, or open space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Space,
    /// Hull edges, raised: lit on the top and left, shaded bottom and right.
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// The four quarters of a 16 px hull panel (seams and corner rivets).
    PanelTopLeft,
    PanelTopRight,
    PanelBottomLeft,
    PanelBottomRight,
    /// A row of lit windows.
    Window,
    Vent,
    Hatch,
    /// A floor grate: space shows through its holes.
    Grate,
    /// The theme's own piece: a dish, a tank, a core vent.
    Special,
    /// A lattice girder out over space (a docking arm).
    Girder,
    /// The clamp at the end of a docking arm.
    Dock,
    /// A pipe running down the course, out over space.
    Pipe,
    /// An antenna mast and the beacon on its tip.
    Mast,
    Beacon,
}

impl Tile {
    /// Solid station hull (turrets are built into it).
    pub fn is_hull(self) -> bool {
        !matches!(
            self,
            Tile::Space | Tile::Girder | Tile::Dock | Tile::Pipe | Tile::Mast | Tile::Beacon
        )
    }
}

/// A stage's station plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub theme: Theme,
    /// `PLAN_ROWS` rows of `COLUMNS` tiles, row 0 first.
    tiles: Vec<Tile>,
}

impl Station {
    /// Lay out a plan. `emplacements` are where turrets will ride, in px:
    /// `x` across, `y` up the course from the bottom of row 0.
    pub fn new(theme: Theme, seed: u64, emplacements: &[(f32, f32)]) -> Self {
        let mut rng = Rng::with_seed(seed ^ (theme as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let guns: Vec<(i32, i64)> = emplacements
            .iter()
            .map(|&(x, y)| {
                let column = ((x / TILE).floor() as i32).clamp(0, COLUMNS - 1);
                (column, (y / TILE).floor() as i64)
            })
            .collect();
        let mut grid = Grid::new();
        for (r0, r1) in spans(&mut rng, &guns) {
            let inside: Vec<(i32, i64)> = guns
                .iter()
                .copied()
                .filter(|&(_, row)| (r0..r1).contains(&row))
                .collect();
            build(&mut grid, &mut rng, theme, (r0, r1), &inside);
        }
        let tiles = grid.resolve(theme, seed);
        Self { theme, tiles }
    }

    /// The tile at `column`, plan `row` (open space before the plan and
    /// off the sides; the plan repeats after `PLAN_ROWS`).
    pub fn tile(&self, column: i32, row: i64) -> Tile {
        if row < 0 || !(0..COLUMNS).contains(&column) {
            return Tile::Space;
        }
        let row = row.rem_euclid(PLAN_ROWS);
        self.tiles[(row * COLUMNS as i64 + column as i64) as usize]
    }
}

/// The row spans of the structures: one round each turret, random ones
/// between them, merged where they would leave less than `GAP_MIN` open.
fn spans(rng: &mut Rng, guns: &[(i32, i64)]) -> Vec<(i64, i64)> {
    let reach = EMPLACEMENT as i64 + 1;
    let mut spans: Vec<(i64, i64)> = guns
        .iter()
        .map(|&(_, row)| (row - reach, row + reach + 1))
        .collect();
    let mut cursor = OPEN_START;
    loop {
        let start = cursor + rng.i64(GAP_MIN..=GAP_MAX);
        let end = start + rng.i64(LENGTH_MIN..=LENGTH_MAX);
        if end > PLAN_ROWS - OPEN_END {
            break;
        }
        spans.push((start, end));
        cursor = end;
    }
    spans.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (start, end) in spans {
        let start = start.max(OPEN_START);
        let end = end.min(PLAN_ROWS - OPEN_END);
        match merged.last_mut() {
            Some(last) if start < last.1 + GAP_MIN => last.1 = last.1.max(end),
            _ if start < end => merged.push((start, end)),
            _ => {}
        }
    }
    merged
}

/// Hull and the pieces out over space, before the edges are worked out.
struct Grid {
    hull: Vec<bool>,
    extra: Vec<Option<Tile>>,
    /// Rows with lit windows and grate rows (by structure).
    windows: Vec<bool>,
    grates: Vec<bool>,
}

impl Grid {
    fn new() -> Self {
        let size = (PLAN_ROWS * COLUMNS as i64) as usize;
        Self {
            hull: vec![false; size],
            extra: vec![None; size],
            windows: vec![false; PLAN_ROWS as usize],
            grates: vec![false; PLAN_ROWS as usize],
        }
    }

    fn index(column: i32, row: i64) -> Option<usize> {
        let inside = (0..COLUMNS).contains(&column) && (0..PLAN_ROWS).contains(&row);
        inside.then(|| (row * COLUMNS as i64 + column as i64) as usize)
    }

    fn hull_at(&self, column: i32, row: i64) -> bool {
        Self::index(column, row).is_some_and(|i| self.hull[i])
    }

    /// Hull over columns `c0..c1`, rows `r0..r1` (clipped to the plan).
    fn fill(&mut self, (c0, c1): (i32, i32), (r0, r1): (i64, i64)) {
        for row in r0..r1 {
            for column in c0..c1 {
                if let Some(i) = Self::index(column, row) {
                    self.hull[i] = true;
                }
            }
        }
    }

    /// A piece out over space, where there is no hull or piece yet.
    fn put(&mut self, column: i32, row: i64, tile: Tile) {
        if let Some(i) = Self::index(column, row)
            && !self.hull[i]
            && self.extra[i].is_none()
        {
            self.extra[i] = Some(tile);
        }
    }

    /// The hull columns on `row`, if any.
    fn extent(&self, row: i64) -> Option<(i32, i32)> {
        let lit: Vec<i32> = (0..COLUMNS).filter(|&c| self.hull_at(c, row)).collect();
        Some((*lit.first()?, *lit.last()?))
    }

    /// Every tile: edges from the neighbours, insides by pattern.
    fn resolve(&self, theme: Theme, seed: u64) -> Vec<Tile> {
        let mut tiles = Vec::with_capacity(self.hull.len());
        for row in 0..PLAN_ROWS {
            for column in 0..COLUMNS {
                let i = Self::index(column, row).unwrap_or_default();
                let tile = if self.hull[i] {
                    self.hull_tile(theme, seed, column, row)
                } else {
                    self.extra[i].unwrap_or(Tile::Space)
                };
                tiles.push(tile);
            }
        }
        tiles
    }

    fn hull_tile(&self, theme: Theme, seed: u64, column: i32, row: i64) -> Tile {
        let up = self.hull_at(column, row + 1);
        let down = self.hull_at(column, row - 1);
        let left = self.hull_at(column - 1, row);
        let right = self.hull_at(column + 1, row);
        match (up, down, left, right) {
            (false, _, false, _) => return Tile::TopLeft,
            (false, _, _, false) => return Tile::TopRight,
            (_, false, false, _) => return Tile::BottomLeft,
            (_, false, _, false) => return Tile::BottomRight,
            (false, _, _, _) => return Tile::Top,
            (_, false, _, _) => return Tile::Bottom,
            (_, _, false, _) => return Tile::Left,
            (_, _, _, false) => return Tile::Right,
            _ => {}
        }
        if self.windows[row as usize] {
            return Tile::Window;
        }
        let pick = hash(column as i64, row, seed);
        let grate = self.grates[row as usize] && theme == Theme::Refinery;
        match pick {
            _ if grate => Tile::Grate,
            p if p < 0.03 => Tile::Vent,
            p if p < 0.06 => Tile::Hatch,
            p if p < 0.085 => Tile::Special,
            _ => match (row & 1 == 1, column & 1 == 0) {
                (true, true) => Tile::PanelTopLeft,
                (true, false) => Tile::PanelTopRight,
                (false, true) => Tile::PanelBottomLeft,
                (false, false) => Tile::PanelBottomRight,
            },
        }
    }
}

/// One structure over rows `r0..r1`: a deck in stepped sections, a wing
/// for each gun joined to the deck, then arms, masts and pipes.
fn build(grid: &mut Grid, rng: &mut Rng, theme: Theme, (r0, r1): (i64, i64), guns: &[(i32, i64)]) {
    let centre = rng.i32(9..=COLUMNS - 9);
    let half = rng.i32(4..=10);
    let mut row = r0;
    while row < r1 {
        let mut length = rng.i64(3..=6);
        if r1 - (row + length) < 3 {
            length = r1 - row;
        }
        // The first and last sections are narrower, for a tapered look.
        let taper = if row == r0 || row + length == r1 {
            2
        } else {
            0
        };
        let left = (centre - half + taper + rng.i32(-2..=2)).max(1);
        let right = (centre + half - taper + rng.i32(-2..=2)).min(COLUMNS - 1);
        let right = right.max(left + 4);
        grid.fill((left, right), (row, row + length));
        row += length;
    }
    // Lit windows on one row of each long enough structure, grates on
    // some rows of the refinery's.
    if r1 - r0 >= 8 {
        let at = r0 + rng.i64(3..=(r1 - r0 - 4));
        grid.windows[at as usize] = true;
    }
    if theme == Theme::Refinery && r1 - r0 >= 10 {
        let at = r0 + rng.i64(2..=(r1 - r0 - 5));
        grid.grates[at as usize] = true;
        grid.grates[at as usize + 1] = true;
    }
    for &(column, gun_row) in guns {
        let reach = EMPLACEMENT;
        grid.fill(
            (column - reach, column + reach + 1),
            (gun_row - reach as i64, gun_row + reach as i64 + 1),
        );
        // A bridge to the deck.
        let (c0, c1) = if column < centre {
            (column, centre)
        } else {
            (centre, column + 1)
        };
        grid.fill((c0, c1), (gun_row - 1, gun_row + 2));
    }
    arms(grid, rng, (r0, r1));
    if rng.f32() < 0.7 {
        // A mast and its beacon on the structure's top edge.
        if let Some((left, right)) = grid.extent(r1 - 1)
            && right - left >= 2
        {
            let column = rng.i32(left + 1..=right - 1);
            let height = rng.i64(1..=2);
            for k in 0..height {
                grid.put(column, r1 + k, Tile::Mast);
            }
            grid.put(column, r1 + height, Tile::Beacon);
        }
    }
    if rng.f32() < 0.6 {
        // Pipes trailing off the structure's bottom edge.
        if let Some((left, right)) = grid.extent(r0)
            && right - left >= 4
        {
            let column = rng.i32(left + 1..=right - 2);
            for k in 1..=rng.i64(1..=3) {
                grid.put(column, r0 - k, Tile::Pipe);
                grid.put(column + 1, r0 - k, Tile::Pipe);
            }
        }
    }
}

/// Docking arms: girders from the deck's side out over space, each ending
/// in a clamp.
fn arms(grid: &mut Grid, rng: &mut Rng, (r0, r1): (i64, i64)) {
    for _ in 0..rng.usize(0..=2) {
        if r1 - r0 < 6 {
            return;
        }
        let row = rng.i64(r0 + 2..=r1 - 3);
        let Some((left, right)) = grid.extent(row) else {
            continue;
        };
        let to_left = rng.bool();
        let (from, to, step) = if to_left {
            (left - 1, rng.i32(1..=3), -1)
        } else {
            (right + 1, COLUMNS - 1 - rng.i32(1..=3), 1)
        };
        if (to - from) * step < 2 {
            continue;
        }
        let mut column = from;
        while column != to {
            grid.put(column, row, Tile::Girder);
            column += step;
        }
        grid.put(to, row, Tile::Dock);
    }
}

/// A number in 0..1 from a tile and a seed, the same every time.
fn hash(x: i64, y: i64, seed: u64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}
