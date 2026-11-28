//! Crates rules: a worker walks a grid of walls and floor and pushes crates,
//! one at a time and never pulling, until every crate stands on a goal.
//!
//! Levels are plain text ([`LEVELS`], from `levels.txt`), one block per
//! level, blocks separated by a blank line. A block starts with a header
//! line `; NAME MOVES`, where `MOVES` is the fewest moves that solve it (a
//! test proves it with a search), then one line per row:
//!
//! ```text
//! #  wall          .  goal
//! space or -  floor   $  crate          *  crate on a goal
//! @  worker        +  worker on a goal
//! ```
//!
//! Floor that the worker cannot reach is outside the level. Moves can be
//! undone one at a time; the best (fewest) moves per level are kept as a
//! line of numbers ([`best_text`], [`parse_bests`]).

/// A cell as (column, row).
pub type Pos = (i32, i32);

/// The levels, easiest first (format in the crate docs).
pub const LEVELS: &str = include_str!("levels.txt");
/// Biggest level, in cells, so a level fits the screen with chunky cells.
pub const MAX_SIZE: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// One cell this way as (columns, rows down).
    pub fn delta(self) -> Pos {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
}

/// `pos` moved one cell `dir`.
pub fn next(pos: Pos, dir: Dir) -> Pos {
    let (dx, dy) = dir.delta();
    (pos.0 + dx, pos.1 + dy)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// Not part of the level (beyond the walls).
    Outside,
    Wall,
    Floor,
    Goal,
}

/// A level as loaded: the fixed grid and where things start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    pub name: String,
    /// The fewest moves that solve it.
    pub par: u32,
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    pub crates: Vec<Pos>,
    pub worker: Pos,
}

impl Level {
    pub fn tile(&self, (x, y): Pos) -> Tile {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return Tile::Outside;
        }
        self.tiles[(y * self.width + x) as usize]
    }

    /// Where crates and the worker may stand.
    pub fn open(&self, pos: Pos) -> bool {
        matches!(self.tile(pos), Tile::Floor | Tile::Goal)
    }

    pub fn goals(&self) -> Vec<Pos> {
        self.cells()
            .filter(|&pos| self.tile(pos) == Tile::Goal)
            .collect()
    }

    /// Every cell, row by row.
    pub fn cells(&self) -> impl Iterator<Item = Pos> + '_ {
        (0..self.height).flat_map(move |y| (0..self.width).map(move |x| (x, y)))
    }
}

/// Read one level block (header line and rows).
pub fn parse_level(text: &str) -> Result<Level, String> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header = lines.next().ok_or("empty level")?;
    let header = header.strip_prefix(';').ok_or("no `; NAME MOVES` header")?;
    let (name, par) = header.trim().rsplit_once(' ').ok_or("no moves in header")?;
    let par: u32 = par.parse().map_err(|_| format!("bad moves {par:?}"))?;
    let rows: Vec<&str> = lines.map(|line| line.trim_end()).collect();
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0) as i32;
    let height = rows.len() as i32;
    if width == 0 || width > MAX_SIZE || height > MAX_SIZE {
        return Err(format!(
            "{width}x{height} is not 1 to {MAX_SIZE} cells a side"
        ));
    }
    let mut tiles = vec![Tile::Floor; (width * height) as usize];
    let mut crates = Vec::new();
    let mut workers = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, char) in row.chars().enumerate() {
            let pos = (x as i32, y as i32);
            let tile = &mut tiles[y * width as usize + x];
            match char {
                '#' => *tile = Tile::Wall,
                ' ' | '-' => {}
                '.' => *tile = Tile::Goal,
                '$' => crates.push(pos),
                '*' => {
                    *tile = Tile::Goal;
                    crates.push(pos);
                }
                '@' => workers.push(pos),
                '+' => {
                    *tile = Tile::Goal;
                    workers.push(pos);
                }
                other => return Err(format!("unknown cell {other:?}")),
            }
        }
    }
    let [worker] = workers[..] else {
        return Err(format!("{} workers, not one", workers.len()));
    };
    let mut level = Level {
        name: name.trim().to_owned(),
        par,
        width,
        height,
        tiles,
        crates,
        worker,
    };
    mark_outside(&mut level)?;
    let goals = level.goals().len();
    if level.crates.is_empty() || goals != level.crates.len() {
        return Err(format!("{} crates for {goals} goals", level.crates.len()));
    }
    if let Some(pos) = level.crates.iter().find(|&&pos| !level.open(pos)) {
        return Err(format!("crate at {pos:?} is outside"));
    }
    Ok(level)
}

/// Turn floor the worker cannot reach into [`Tile::Outside`]; fails when the
/// reachable floor touches the edge (the walls do not close the level).
fn mark_outside(level: &mut Level) -> Result<(), String> {
    let mut inside = vec![false; level.tiles.len()];
    let mut todo = vec![level.worker];
    while let Some(pos) = todo.pop() {
        let (x, y) = pos;
        if x < 0 || y < 0 || x >= level.width || y >= level.height {
            return Err("the walls do not close the level".into());
        }
        let index = (y * level.width + x) as usize;
        if inside[index] || level.tiles[index] == Tile::Wall {
            continue;
        }
        inside[index] = true;
        todo.extend(Dir::ALL.map(|dir| next(pos, dir)));
    }
    for (tile, inside) in level.tiles.iter_mut().zip(inside) {
        if !inside && *tile != Tile::Wall {
            *tile = Tile::Outside;
        }
    }
    Ok(())
}

/// Every level in [`LEVELS`]; they are checked by the tests, so this does
/// not fail.
pub fn levels() -> Vec<Level> {
    LEVELS
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| parse_level(block).unwrap_or_else(|error| panic!("{error}:\n{block}")))
        .collect()
}

/// Something worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The worker took a step.
    Step,
    /// The worker pushed a crate (not onto a goal).
    Push,
    /// A crate was pushed onto a goal.
    OnGoal,
    /// The worker walked into a wall or a stuck crate.
    Bump,
    Undo,
    /// The last crate reached its goal.
    Solved,
}

/// One move, as kept for undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub dir: Dir,
    pub pushed: bool,
}

/// A level being played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    pub level: Level,
    pub worker: Pos,
    /// Whether a crate stands on each cell, row by row.
    crates: Vec<bool>,
    pub moves: u32,
    pub pushes: u32,
    /// Every move made, oldest first.
    pub history: Vec<Move>,
    sounds: Vec<Sound>,
}

impl Puzzle {
    pub fn new(level: Level) -> Self {
        let mut crates = vec![false; (level.width * level.height) as usize];
        for &(x, y) in &level.crates {
            crates[(y * level.width + x) as usize] = true;
        }
        Self {
            worker: level.worker,
            crates,
            level,
            moves: 0,
            pushes: 0,
            history: Vec::new(),
            sounds: Vec::new(),
        }
    }

    fn index(&self, (x, y): Pos) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && x < self.level.width && y < self.level.height;
        inside.then_some((y * self.level.width + x) as usize)
    }

    pub fn crate_at(&self, pos: Pos) -> bool {
        self.index(pos).is_some_and(|index| self.crates[index])
    }

    fn set_crate(&mut self, pos: Pos, there: bool) {
        if let Some(index) = self.index(pos) {
            self.crates[index] = there;
        }
    }

    /// Where the crates are, row by row.
    pub fn crates(&self) -> Vec<Pos> {
        self.level
            .cells()
            .filter(|&pos| self.crate_at(pos))
            .collect()
    }

    /// Free for a crate or the worker to move into.
    fn free(&self, pos: Pos) -> bool {
        self.level.open(pos) && !self.crate_at(pos)
    }

    /// Every crate is on a goal.
    pub fn solved(&self) -> bool {
        self.level
            .cells()
            .all(|pos| self.crate_at(pos) == (self.level.tile(pos) == Tile::Goal))
    }

    /// Crates on goals so far.
    pub fn placed(&self) -> usize {
        self.crates()
            .into_iter()
            .filter(|&pos| self.level.tile(pos) == Tile::Goal)
            .count()
    }

    /// Step `dir`, pushing a crate there if the cell beyond it is free.
    /// Returns the move, or `None` when blocked or already solved.
    pub fn step(&mut self, dir: Dir) -> Option<Move> {
        if self.solved() {
            return None;
        }
        let to = next(self.worker, dir);
        let pushed = self.crate_at(to);
        if pushed {
            let beyond = next(to, dir);
            if !self.free(beyond) {
                self.sounds.push(Sound::Bump);
                return None;
            }
            self.set_crate(to, false);
            self.set_crate(beyond, true);
            self.pushes += 1;
        } else if !self.free(to) {
            self.sounds.push(Sound::Bump);
            return None;
        }
        self.worker = to;
        self.moves += 1;
        let step = Move { dir, pushed };
        self.history.push(step);
        let on_goal = pushed && self.level.tile(next(to, dir)) == Tile::Goal;
        self.sounds.push(if self.solved() {
            Sound::Solved
        } else if on_goal {
            Sound::OnGoal
        } else if pushed {
            Sound::Push
        } else {
            Sound::Step
        });
        Some(step)
    }

    /// Take back the last move; false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(Move { dir, pushed }) = self.history.pop() else {
            return false;
        };
        let (dx, dy) = dir.delta();
        let from = (self.worker.0 - dx, self.worker.1 - dy);
        if pushed {
            let crate_pos = next(self.worker, dir);
            self.set_crate(crate_pos, false);
            self.set_crate(self.worker, true);
            self.pushes -= 1;
        }
        self.worker = from;
        self.moves -= 1;
        self.sounds.push(Sound::Undo);
        true
    }

    /// Back to the start of the level.
    pub fn restart(&mut self) {
        let sounds = std::mem::take(&mut self.sounds);
        *self = Self::new(self.level.clone());
        self.sounds = sounds;
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }
}

/// Best moves per level as saved text: numbers separated by spaces, 0 for
/// a level not solved yet.
pub fn best_text(bests: &[u32]) -> String {
    let numbers: Vec<String> = bests.iter().map(u32::to_string).collect();
    format!("{}\n", numbers.join(" "))
}

/// Best moves for `count` levels from saved text; missing or broken
/// entries are 0 (not solved).
pub fn parse_bests(text: Option<&str>, count: usize) -> Vec<u32> {
    let mut bests = vec![0; count];
    let numbers = text.unwrap_or("").split_whitespace();
    for (best, number) in bests.iter_mut().zip(numbers) {
        *best = number.parse().unwrap_or(0);
    }
    bests
}

/// Keep `moves` as the best for level `index` if it is the first solve or
/// fewer than before; true when it was kept.
pub fn record(bests: &mut [u32], index: usize, moves: u32) -> bool {
    match bests.get_mut(index) {
        Some(best) if *best == 0 || moves < *best => {
            *best = moves;
            true
        }
        _ => false,
    }
}

/// A level can be played once it or the one before it is solved (the
/// first always can).
pub fn unlocked(bests: &[u32], index: usize) -> bool {
    index == 0
        || bests.get(index).is_some_and(|&b| b > 0)
        || bests.get(index - 1).is_some_and(|&b| b > 0)
}

#[cfg(test)]
mod tests;
