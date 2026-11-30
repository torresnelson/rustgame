//! The maze: a grid of [`COLS`] x [`ROWS`] cells with thin walls between
//! them. A new one is carved for every round from the battle's seed: a
//! random depth-first spanning tree (so every cell reaches every other)
//! with [`LOOPS`] more walls knocked out, so there is always more than
//! one way round. Walls are boxes ([`Block`]) for collisions and drawing.

use crate::{Block, CELL, COLS, HEIGHT, ROWS, Vec2, WALL, WIDTH};

/// Walls knocked out after the spanning tree is carved: loops, so a tank
/// is never cornered with a single way out.
pub const LOOPS: usize = 9;

/// A cell as `(column, row)`.
pub type Cell = (usize, usize);

/// The four ways out of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// The neighbouring cell this way, if it is on the grid.
    pub fn step(self, (c, r): Cell) -> Option<Cell> {
        match self {
            Dir::Up => r.checked_sub(1).map(|r| (c, r)),
            Dir::Down => (r + 1 < ROWS).then_some((c, r + 1)),
            Dir::Left => c.checked_sub(1).map(|c| (c, r)),
            Dir::Right => (c + 1 < COLS).then_some((c + 1, r)),
        }
    }

    /// The heading of this way, in radians clockwise from the right.
    pub fn angle(self) -> f32 {
        use std::f32::consts::{FRAC_PI_2, PI};
        match self {
            Dir::Right => 0.0,
            Dir::Down => FRAC_PI_2,
            Dir::Left => PI,
            Dir::Up => -FRAC_PI_2,
        }
    }
}

/// The index of a cell in per-cell tables.
pub fn index((c, r): Cell) -> usize {
    r * COLS + c
}

/// The cell a field point is in (points on the walls go to the nearest).
pub fn cell_of(pos: Vec2) -> Cell {
    let pick =
        |v: f32, count: usize| (((v - WALL / 2.0) / CELL).floor().max(0.0) as usize).min(count - 1);
    (pick(pos.x, COLS), pick(pos.y, ROWS))
}

/// The middle of a cell, in field pixels.
pub fn cell_center((c, r): Cell) -> Vec2 {
    let middle = WALL / 2.0 + CELL / 2.0;
    Vec2::new(c as f32 * CELL + middle, r as f32 * CELL + middle)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Maze {
    /// `right[index(cell)]`: a wall between the cell and the one right of it.
    right: Vec<bool>,
    /// `down[index(cell)]`: a wall between the cell and the one under it.
    down: Vec<bool>,
    /// Every wall as a box: the border, then the walls between cells.
    walls: Vec<Block>,
}

impl Maze {
    /// A maze with the walls given (`right` and `down` per cell, in
    /// [`index`] order; the right column's `right` and the bottom row's
    /// `down` are the border and ignored).
    pub fn with_walls(right: Vec<bool>, down: Vec<bool>) -> Self {
        assert_eq!(right.len(), COLS * ROWS);
        assert_eq!(down.len(), COLS * ROWS);
        let mut maze = Maze {
            right,
            down,
            walls: Vec::new(),
        };
        maze.walls = maze.boxes();
        maze
    }

    /// No walls but the border.
    pub fn open() -> Self {
        Maze::with_walls(vec![false; COLS * ROWS], vec![false; COLS * ROWS])
    }

    /// A new maze: a random spanning tree carved depth first, then
    /// [`LOOPS`] of the walls left knocked out.
    pub fn generate(rng: &mut fastrand::Rng) -> Self {
        let mut right = vec![true; COLS * ROWS];
        let mut down = vec![true; COLS * ROWS];
        let mut seen = [false; COLS * ROWS];
        let start = (rng.usize(0..COLS), rng.usize(0..ROWS));
        let mut stack = vec![start];
        seen[index(start)] = true;
        while let Some(&cell) = stack.last() {
            let fresh: Vec<(Dir, Cell)> = Dir::ALL
                .into_iter()
                .filter_map(|dir| dir.step(cell).map(|next| (dir, next)))
                .filter(|&(_, next)| !seen[index(next)])
                .collect();
            if fresh.is_empty() {
                stack.pop();
                continue;
            }
            let (dir, next) = fresh[rng.usize(0..fresh.len())];
            knock(&mut right, &mut down, cell, dir);
            seen[index(next)] = true;
            stack.push(next);
        }
        // The walls still standing between cells, in a fixed order.
        let mut standing: Vec<(Cell, Dir)> = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                if c + 1 < COLS && right[index((c, r))] {
                    standing.push(((c, r), Dir::Right));
                }
                if r + 1 < ROWS && down[index((c, r))] {
                    standing.push(((c, r), Dir::Down));
                }
            }
        }
        for _ in 0..LOOPS.min(standing.len()) {
            let (cell, dir) = standing.swap_remove(rng.usize(0..standing.len()));
            knock(&mut right, &mut down, cell, dir);
        }
        Maze::with_walls(right, down)
    }

    /// Whether a tank can go from `cell` to its neighbour `dir` (false at
    /// the border).
    pub fn is_open(&self, cell: Cell, dir: Dir) -> bool {
        let Some(next) = dir.step(cell) else {
            return false;
        };
        match dir {
            Dir::Right => !self.right[index(cell)],
            Dir::Down => !self.down[index(cell)],
            Dir::Left => !self.right[index(next)],
            Dir::Up => !self.down[index(next)],
        }
    }

    /// The cells reachable in one move from `cell`.
    pub fn neighbours(&self, cell: Cell) -> impl Iterator<Item = Cell> + '_ {
        Dir::ALL
            .into_iter()
            .filter(move |&dir| self.is_open(cell, dir))
            .filter_map(move |dir| dir.step(cell))
    }

    /// How many openings join cells (a spanning tree has one fewer than
    /// there are cells).
    pub fn openings(&self) -> usize {
        let mut count = 0;
        for r in 0..ROWS {
            for c in 0..COLS {
                count += usize::from(self.is_open((c, r), Dir::Right));
                count += usize::from(self.is_open((c, r), Dir::Down));
            }
        }
        count
    }

    /// Moves from `from` to every cell, in [`index`] order (`None` where
    /// it cannot get to): a breadth-first search.
    pub fn distances(&self, from: Cell) -> Vec<Option<u32>> {
        let mut distance = vec![None; COLS * ROWS];
        distance[index(from)] = Some(0);
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some(cell) = queue.pop_front() {
            let next_distance = distance[index(cell)].map(|d| d + 1);
            for next in self.neighbours(cell) {
                if distance[index(next)].is_none() {
                    distance[index(next)] = next_distance;
                    queue.push_back(next);
                }
            }
        }
        distance
    }

    /// The first cell on a shortest path from `from` to `to` (`None` when
    /// already there or there is no way).
    pub fn next_step(&self, from: Cell, to: Cell) -> Option<Cell> {
        if from == to {
            return None;
        }
        let distance = self.distances(to);
        let here = distance[index(from)]?;
        self.neighbours(from)
            .find(|&next| distance[index(next)] == Some(here - 1))
    }

    /// Every wall as a box, the border first.
    pub fn walls(&self) -> &[Block] {
        &self.walls
    }

    fn boxes(&self) -> Vec<Block> {
        let mut walls = vec![
            Block::new(0.0, 0.0, WIDTH, WALL),
            Block::new(0.0, HEIGHT - WALL, WIDTH, WALL),
            Block::new(0.0, 0.0, WALL, HEIGHT),
            Block::new(WIDTH - WALL, 0.0, WALL, HEIGHT),
        ];
        for r in 0..ROWS {
            for c in 0..COLS {
                let (x, y) = (c as f32 * CELL, r as f32 * CELL);
                if c + 1 < COLS && self.right[index((c, r))] {
                    walls.push(Block::new(x + CELL, y, WALL, CELL + WALL));
                }
                if r + 1 < ROWS && self.down[index((c, r))] {
                    walls.push(Block::new(x, y + CELL, CELL + WALL, WALL));
                }
            }
        }
        walls
    }
}

/// Take down the wall on the `dir` side of `cell`.
fn knock(right: &mut [bool], down: &mut [bool], cell: Cell, dir: Dir) {
    let Some(next) = dir.step(cell) else {
        return;
    };
    match dir {
        Dir::Right => right[index(cell)] = false,
        Dir::Down => down[index(cell)] = false,
        Dir::Left => right[index(next)] = false,
        Dir::Up => down[index(next)] = false,
    }
}
