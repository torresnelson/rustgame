//! The computer opponent: negamax with alpha-beta pruning to a depth set by
//! the [`Difficulty`], scoring the positions it cannot see past by centre
//! discs and open twos and threes.
//!
//! Medium and hard always take a winning drop and block the other player's;
//! easy looks only two discs ahead and sometimes plays at random. Among
//! equally good columns it picks at random, so games differ.

use crate::{COLUMNS, Grid, LINE, Player, ROWS};

/// Columns from the centre out: the centre is usually best, so alpha-beta
/// prunes more when it is tried first.
const ORDER: [usize; COLUMNS] = [3, 2, 4, 1, 5, 0, 6];
/// A win; wins sooner score higher (`WIN - plies`), so the computer takes
/// the quickest one and puts off a loss as long as it can.
const WIN: i32 = 100_000;
/// Each own disc in the centre column.
const CENTRE: i32 = 3;
/// A line of four cells holding three of one player's discs and a gap.
const OPEN_THREE: i32 = 5;
/// A line of four cells holding two of one player's discs and two gaps.
const OPEN_TWO: i32 = 2;
/// The chance that easy plays a random column.
pub const EASY_RANDOM: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Medium => "MEDIUM",
            Difficulty::Hard => "HARD",
        }
    }

    /// Discs looked ahead (both players' drops count). Hard is bounded so a
    /// move takes milliseconds even in the browser (see the node count test).
    pub fn depth(self) -> u32 {
        match self {
            Difficulty::Easy => 2,
            Difficulty::Medium => 4,
            Difficulty::Hard => 7,
        }
    }

    /// Position in [`Difficulty::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// What a search found: a score per column (`None` where full) and the
/// positions it looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Search {
    pub scores: [Option<i32>; COLUMNS],
    pub nodes: u64,
}

impl Search {
    /// The columns sharing the best score.
    pub fn best(&self) -> Vec<usize> {
        let top = self.scores.iter().flatten().max();
        (0..COLUMNS)
            .filter(|&c| top.is_some() && self.scores[c].as_ref() == top)
            .collect()
    }
}

/// The column the computer drops into for `player`, or `None` if the
/// board is full.
pub fn choose(
    grid: &Grid,
    player: Player,
    difficulty: Difficulty,
    rng: &mut fastrand::Rng,
) -> Option<usize> {
    let legal: Vec<usize> = (0..COLUMNS).filter(|&c| grid.can_drop(c)).collect();
    if legal.is_empty() {
        return None;
    }
    if difficulty == Difficulty::Easy && rng.f64() < EASY_RANDOM {
        return Some(legal[rng.usize(..legal.len())]);
    }
    if difficulty != Difficulty::Easy {
        if let Some(&win) = legal.iter().find(|&&c| grid.wins_with(c, player)) {
            return Some(win);
        }
        if let Some(&block) = legal.iter().find(|&&c| grid.wins_with(c, player.other())) {
            return Some(block);
        }
    }
    let best = search(grid, player, difficulty.depth()).best();
    Some(best[rng.usize(..best.len())])
}

/// Score every column for `player` looking `depth` discs ahead.
pub fn search(grid: &Grid, player: Player, depth: u32) -> Search {
    let mut grid = *grid;
    let mut nodes = 0;
    let mut scores = [None; COLUMNS];
    let mut best = -WIN - 1;
    for column in ORDER {
        if !grid.can_drop(column) {
            continue;
        }
        let cell = grid.place(column, player);
        let score = if grid.connects(cell) {
            WIN - 1
        } else if depth <= 1 {
            nodes += 1;
            evaluate(&grid, player)
        } else {
            // A window just under the best so far: columns that tie with it
            // still get exact scores, worse ones are cut short.
            -negamax(
                &mut grid,
                player.other(),
                depth - 1,
                (-WIN - 1, -(best - 1)),
                1,
                &mut nodes,
            )
        };
        grid.remove(column);
        scores[column] = Some(score);
        best = best.max(score);
    }
    Search { scores, nodes }
}

/// The score for `player` to move, from `player`'s side, looking `depth`
/// discs ahead within the window `(alpha, beta)`; `ply` discs have been
/// dropped since the root.
fn negamax(
    grid: &mut Grid,
    player: Player,
    depth: u32,
    (mut alpha, beta): (i32, i32),
    ply: i32,
    nodes: &mut u64,
) -> i32 {
    *nodes += 1;
    if (0..COLUMNS).any(|c| grid.wins_with(c, player)) {
        return WIN - (ply + 1);
    }
    if grid.is_full() {
        return 0;
    }
    if depth == 0 {
        return evaluate(grid, player);
    }
    let mut best = -WIN - 1;
    for column in ORDER {
        if !grid.can_drop(column) {
            continue;
        }
        grid.place(column, player);
        let score = -negamax(
            grid,
            player.other(),
            depth - 1,
            (-beta, -alpha),
            ply + 1,
            nodes,
        );
        grid.remove(column);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    best
}

/// How good the position looks for `player`: centre discs, then open
/// twos and threes, minus the same for the other player.
pub fn evaluate(grid: &Grid, player: Player) -> i32 {
    let mut score = 0;
    for row in 0..ROWS {
        match grid.get((COLUMNS / 2, row)) {
            Some(p) if p == player => score += CENTRE,
            Some(_) => score -= CENTRE,
            None => {}
        }
    }
    for (dx, dy) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
        for column in 0..COLUMNS as isize {
            for row in 0..ROWS as isize {
                let end = (
                    column + dx * (LINE as isize - 1),
                    row + dy * (LINE as isize - 1),
                );
                if end.0 >= COLUMNS as isize || end.1 < 0 || end.1 >= ROWS as isize {
                    continue;
                }
                let (mut mine, mut theirs) = (0, 0);
                for i in 0..LINE as isize {
                    let cell = ((column + dx * i) as usize, (row + dy * i) as usize);
                    match grid.get(cell) {
                        Some(p) if p == player => mine += 1,
                        Some(_) => theirs += 1,
                        None => {}
                    }
                }
                score += window(mine, theirs) - window(theirs, mine);
            }
        }
    }
    score
}

/// One line of four cells for the player with `mine` discs in it.
fn window(mine: usize, theirs: usize) -> i32 {
    match (mine, theirs) {
        (3, 0) => OPEN_THREE,
        (2, 0) => OPEN_TWO,
        _ => 0,
    }
}
