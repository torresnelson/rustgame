//! Four in a Row rules with no engine code: two players take turns dropping
//! discs into a 7 x 6 board, each disc falls to the lowest free cell, and
//! four in a line (across, up or diagonal) wins; a full board is a draw.
//!
//! [`Board`] is a game with its move list (for undo) and [`Status`];
//! [`computer`] picks moves for the one-player mode; [`Record`] counts the
//! results against the computer and saves them as text.

pub mod computer;

/// Columns on the board.
pub const COLUMNS: usize = 7;
/// Rows on the board.
pub const ROWS: usize = 6;
/// Discs in a line that win.
pub const LINE: usize = 4;

/// A cell as `(column, row)`, column 0 on the left and row 0 at the bottom.
pub type Cell = (usize, usize);

/// The four directions a line can run in: across, up and both diagonals.
const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    /// Red, the human in the one-player mode.
    One,
    /// Yellow, the computer in the one-player mode.
    Two,
}

impl Player {
    pub fn other(self) -> Self {
        match self {
            Player::One => Player::Two,
            Player::Two => Player::One,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won(Player),
    Draw,
}

/// Why a disc cannot go into a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropError {
    /// There is no such column.
    NoColumn,
    /// The column is full to the top.
    Full,
    /// The game is already won or drawn.
    Over,
}

/// The discs on the board and nothing else: what the computer searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    cells: [[Option<Player>; ROWS]; COLUMNS],
    heights: [usize; COLUMNS],
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            cells: [[None; ROWS]; COLUMNS],
            heights: [0; COLUMNS],
        }
    }
}

impl Grid {
    /// The disc in `cell`, if any; cells off the board are empty.
    pub fn get(&self, (column, row): Cell) -> Option<Player> {
        self.cells.get(column)?.get(row).copied().flatten()
    }

    /// Discs in `column`, which is also the row the next one lands in.
    pub fn height(&self, column: usize) -> usize {
        self.heights[column]
    }

    pub fn can_drop(&self, column: usize) -> bool {
        column < COLUMNS && self.heights[column] < ROWS
    }

    pub fn is_full(&self) -> bool {
        self.heights.iter().all(|&h| h == ROWS)
    }

    /// Discs on the board.
    pub fn discs(&self) -> usize {
        self.heights.iter().sum()
    }

    /// Put `player`'s disc on top of `column` (which must have room) and
    /// return where it landed.
    pub fn place(&mut self, column: usize, player: Player) -> Cell {
        let row = self.heights[column];
        self.cells[column][row] = Some(player);
        self.heights[column] += 1;
        (column, row)
    }

    /// Take the top disc off `column` (which must have one).
    pub fn remove(&mut self, column: usize) -> Cell {
        self.heights[column] -= 1;
        let row = self.heights[column];
        self.cells[column][row] = None;
        (column, row)
    }

    /// The run of same-coloured discs through `cell` in direction `(dx, dy)`.
    fn run(&self, (column, row): Cell, (dx, dy): (isize, isize)) -> Vec<Cell> {
        let Some(player) = self.get((column, row)) else {
            return Vec::new();
        };
        let walk = |sign: isize| {
            (1..)
                .map(move |i| {
                    let x = column as isize + sign * dx * i;
                    let y = row as isize + sign * dy * i;
                    (x, y)
                })
                .take_while(|&(x, y)| {
                    x >= 0 && y >= 0 && self.get((x as usize, y as usize)) == Some(player)
                })
                .map(|(x, y)| (x as usize, y as usize))
        };
        let mut cells: Vec<Cell> = walk(-1).collect();
        cells.reverse();
        cells.push((column, row));
        cells.extend(walk(1));
        cells
    }

    /// Whether the disc in `cell` is part of a line of four or more.
    pub fn connects(&self, cell: Cell) -> bool {
        DIRECTIONS
            .iter()
            .any(|&direction| self.run(cell, direction).len() >= LINE)
    }

    /// Every disc in a line of four or more through `cell`, in board order
    /// along each line (one disc can complete two lines at once).
    pub fn lines_through(&self, cell: Cell) -> Vec<Cell> {
        let mut cells = Vec::new();
        for direction in DIRECTIONS {
            let run = self.run(cell, direction);
            if run.len() >= LINE {
                for c in run {
                    if !cells.contains(&c) {
                        cells.push(c);
                    }
                }
            }
        }
        cells
    }

    /// Whether dropping `player`'s disc into `column` would win at once.
    pub fn wins_with(&self, column: usize, player: Player) -> bool {
        if !self.can_drop(column) {
            return false;
        }
        let mut grid = *self;
        let cell = grid.place(column, player);
        grid.connects(cell)
    }
}

/// One game: the grid, whose turn it is, the moves so far and the result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    grid: Grid,
    turn: Player,
    /// Columns played, oldest first.
    moves: Vec<usize>,
    status: Status,
    /// The winning discs, empty unless won.
    winning: Vec<Cell>,
}

impl Board {
    /// An empty board with `first` to play.
    pub fn new(first: Player) -> Self {
        Self {
            grid: Grid::default(),
            turn: first,
            moves: Vec::new(),
            status: Status::Playing,
            winning: Vec::new(),
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn get(&self, cell: Cell) -> Option<Player> {
        self.grid.get(cell)
    }

    /// Whose turn it is (after the game, whoever would have been next).
    pub fn turn(&self) -> Player {
        self.turn
    }

    pub fn status(&self) -> Status {
        self.status
    }

    /// Columns played so far, oldest first.
    pub fn moves(&self) -> &[usize] {
        &self.moves
    }

    /// The discs of the winning line (or lines), empty unless won.
    pub fn winning(&self) -> &[Cell] {
        &self.winning
    }

    /// Whether the player to move may drop into `column`.
    pub fn can_drop(&self, column: usize) -> bool {
        self.status == Status::Playing && self.grid.can_drop(column)
    }

    /// Drop the current player's disc into `column`; it lands on the lowest
    /// free cell, which is returned. Then it is the other player's turn,
    /// unless that disc won or filled the board.
    pub fn drop(&mut self, column: usize) -> Result<Cell, DropError> {
        if self.status != Status::Playing {
            return Err(DropError::Over);
        }
        if column >= COLUMNS {
            return Err(DropError::NoColumn);
        }
        if !self.grid.can_drop(column) {
            return Err(DropError::Full);
        }
        let player = self.turn;
        let cell = self.grid.place(column, player);
        self.moves.push(column);
        self.turn = player.other();
        self.winning = self.grid.lines_through(cell);
        if !self.winning.is_empty() {
            self.status = Status::Won(player);
        } else if self.grid.is_full() {
            self.status = Status::Draw;
        }
        Ok(cell)
    }

    /// Take back the last disc (whatever the result was), giving the turn
    /// back to whoever dropped it; returns its cell.
    pub fn undo(&mut self) -> Option<Cell> {
        let column = self.moves.pop()?;
        let cell = self.grid.remove(column);
        self.turn = self.turn.other();
        self.status = Status::Playing;
        self.winning.clear();
        Some(cell)
    }
}

/// Results against the computer at one difficulty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
}

impl Record {
    /// Count the end of a game played as `human`.
    pub fn add(&mut self, status: Status, human: Player) {
        match status {
            Status::Playing => {}
            Status::Draw => self.draws += 1,
            Status::Won(player) if player == human => self.wins += 1,
            Status::Won(_) => self.losses += 1,
        }
    }
}

/// Records as saved text: one line of "wins losses draws" per difficulty.
pub fn record_text(records: &[Record]) -> String {
    records
        .iter()
        .map(|r| format!("{} {} {}\n", r.wins, r.losses, r.draws))
        .collect()
}

/// Records back from saved text; missing or broken numbers are 0.
pub fn parse_records<const N: usize>(text: Option<&str>) -> [Record; N] {
    let mut records = [Record::default(); N];
    for (record, line) in records.iter_mut().zip(text.unwrap_or("").lines()) {
        let mut numbers = line
            .split_whitespace()
            .map(|n| n.parse::<u32>().unwrap_or(0));
        let mut next = || numbers.next().unwrap_or(0);
        *record = Record {
            wins: next(),
            losses: next(),
            draws: next(),
        };
    }
    records
}

#[cfg(test)]
mod tests;
