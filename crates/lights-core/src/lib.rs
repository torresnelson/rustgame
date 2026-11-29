//! Lights rules with no engine code: a 5x5 grid of lights, pressing a cell
//! toggles it and its four neighbours (fewer on the edges), and the puzzle
//! is solved when every light is off.
//!
//! Only a quarter of all 5x5 patterns can be turned off, so puzzles are made
//! by pressing random cells of a dark grid: undoing those presses always
//! works. [`solve`] finds the fewest presses for any grid by elimination
//! over GF(2), which gives each puzzle its par.

pub const SIZE: usize = 5;
/// Cells on the grid.
pub const CELLS: usize = SIZE * SIZE;
/// A new puzzle needs at least this many presses, so it is never trivial.
pub const MIN_PAR: u32 = 7;

/// `true` is a lit cell.
pub type Board = [[bool; SIZE]; SIZE];

/// Every light off: the goal.
pub const DARK: Board = [[false; SIZE]; SIZE];

/// The cells a press at `(row, column)` toggles: itself and its neighbours
/// up, down, left and right that are on the grid.
pub fn cross(row: usize, column: usize) -> impl Iterator<Item = (usize, usize)> {
    let (r, c) = (row as isize, column as isize);
    [(r, c), (r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)]
        .into_iter()
        .filter(|&(r, c)| (0..SIZE as isize).contains(&r) && (0..SIZE as isize).contains(&c))
        .map(|(r, c)| (r as usize, c as usize))
}

/// Toggle the cross at `(row, column)`; cells off the grid do nothing.
pub fn press(board: &mut Board, row: usize, column: usize) {
    if row >= SIZE || column >= SIZE {
        return;
    }
    for (r, c) in cross(row, column) {
        board[r][c] = !board[r][c];
    }
}

/// How many lights are on.
pub fn lit(board: &Board) -> usize {
    board.iter().flatten().filter(|&&on| on).count()
}

/// Bit `row * SIZE + column` of a cell.
fn bit(row: usize, column: usize) -> u32 {
    1 << (row * SIZE + column)
}

/// The board as bits, one per cell.
fn bits(board: &Board) -> u32 {
    (0..SIZE)
        .flat_map(|r| (0..SIZE).map(move |c| (r, c)))
        .filter(|&(r, c)| board[r][c])
        .fold(0, |bits, (r, c)| bits | bit(r, c))
}

/// The fewest presses that turn `board` dark, in reading order, or `None`
/// if no presses can.
///
/// One equation per cell: the presses whose cross covers it must add up
/// (mod 2) to its light. The cross is symmetric, so row `i` of the system is
/// the cross of cell `i`. Gauss-Jordan elimination leaves a few free presses
/// (two on 5x5); every choice of them is tried and the shortest kept.
pub fn solve(board: &Board) -> Option<Vec<(usize, usize)>> {
    // Bits 0..CELLS are the presses, bit CELLS the light to clear.
    let rhs = 1u64 << CELLS;
    let target = bits(board);
    let mut rows: Vec<u64> = (0..CELLS)
        .map(|i| {
            let presses =
                cross(i / SIZE, i % SIZE).fold(0u64, |row, (r, c)| row | bit(r, c) as u64);
            presses | if target & (1 << i) != 0 { rhs } else { 0 }
        })
        .collect();
    let mut pivots = Vec::new();
    for column in 0..CELLS {
        let Some(found) = (pivots.len()..CELLS).find(|&r| rows[r] & (1 << column) != 0) else {
            continue;
        };
        rows.swap(pivots.len(), found);
        let pivot = rows[pivots.len()];
        for (r, row) in rows.iter_mut().enumerate() {
            if r != pivots.len() && *row & (1 << column) != 0 {
                *row ^= pivot;
            }
        }
        pivots.push(column);
    }
    if rows[pivots.len()..].iter().any(|row| row & rhs != 0) {
        return None;
    }
    let free: Vec<usize> = (0..CELLS).filter(|c| !pivots.contains(c)).collect();
    let best = (0..1u64 << free.len())
        .map(|choice| {
            let free_bits = free
                .iter()
                .enumerate()
                .filter(|&(k, _)| choice & (1 << k) != 0)
                .fold(0u64, |bits, (_, &c)| bits | 1 << c);
            pivots
                .iter()
                .zip(&rows)
                .filter(|&(_, row)| ((row & free_bits).count_ones() % 2 == 1) != (row & rhs != 0))
                .fold(free_bits, |bits, (&p, _)| bits | 1 << p)
        })
        .min_by_key(|presses| presses.count_ones())?;
    Some(
        (0..CELLS)
            .filter(|i| best & (1 << i) != 0)
            .map(|i| (i / SIZE, i % SIZE))
            .collect(),
    )
}

/// The fewest presses that solve `board`, if it can be solved.
pub fn par(board: &Board) -> Option<u32> {
    solve(board).map(|presses| presses.len() as u32)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    /// The grid as dealt, for starting over.
    pub start: Board,
    pub board: Board,
    /// Presses since the deal (or the last reset).
    pub moves: u32,
    /// The fewest presses that solve `start`.
    pub par: u32,
}

impl Puzzle {
    /// A random solvable grid needing at least [`MIN_PAR`] presses.
    pub fn new(rng: &mut fastrand::Rng) -> Self {
        loop {
            let mut board = DARK;
            for r in 0..SIZE {
                for c in 0..SIZE {
                    if rng.bool() {
                        press(&mut board, r, c);
                    }
                }
            }
            if let Some(par) = par(&board).filter(|&par| par >= MIN_PAR) {
                return Self::from_board(board, par);
            }
        }
    }

    /// A puzzle starting from `board`; `None` if it cannot be solved.
    pub fn with_board(board: Board) -> Option<Self> {
        par(&board).map(|par| Self::from_board(board, par))
    }

    fn from_board(board: Board, par: u32) -> Self {
        Self {
            start: board,
            board,
            moves: 0,
            par,
        }
    }

    /// Press a cell and count the move. Does nothing (and returns false)
    /// once solved or off the grid.
    pub fn press(&mut self, row: usize, column: usize) -> bool {
        if self.solved() || row >= SIZE || column >= SIZE {
            return false;
        }
        press(&mut self.board, row, column);
        self.moves += 1;
        true
    }

    /// Back to the grid as dealt, with no moves.
    pub fn reset(&mut self) {
        self.board = self.start;
        self.moves = 0;
    }

    pub fn solved(&self) -> bool {
        self.board == DARK
    }
}

#[cfg(test)]
mod tests;
