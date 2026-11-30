//! Trails rules with no engine code: two riders on a walled grid move one
//! cell at a time, turn a quarter turn left or right (never back) and
//! leave a solid trail. Running into a wall, any trail or the other rider
//! loses the round; both crashing on the same tick is a draw. The riders
//! speed up slowly during a round and each has a short boost. A [`Duel`]
//! plays rounds until a side has [`WIN_ROUNDS`], with the
//! [`computer`] riding player two in a one player match.
//!
//! Time runs in ticks of 1/60 s; speeds are thousandths of a cell per
//! tick ([`CELL`] is one cell).

pub mod computer;

use std::collections::VecDeque;

pub use computer::Level;

pub const COLUMNS: i32 = 40;
pub const ROWS: i32 = 30;
/// One cell of travel, in the units speeds are counted in.
pub const CELL: u32 = 1000;
/// Speed at the start of a round: 7.2 cells a second.
pub const START_SPEED: u32 = 120;
/// Top speed without boost: 12 cells a second, after about 53 s.
pub const MAX_SPEED: u32 = 200;
/// The speed goes up by one every this many ticks.
pub const SPEEDUP_TICKS: u32 = 40;
/// A boosting rider goes this many times as fast.
pub const BOOST_FACTOR: u32 = 2;
/// A full boost meter; a boosted tick drains [`BOOST_DRAIN`] (one second
/// of boost from full), any other tick refills [`BOOST_RECHARGE`] (three
/// seconds to refill).
pub const BOOST_FULL: u32 = 180;
pub const BOOST_DRAIN: u32 = 3;
pub const BOOST_RECHARGE: u32 = 1;
/// A boost starts only with this much in the meter, so holding the
/// button on an empty meter does not stutter.
pub const BOOST_MIN: u32 = 30;
// A rider moves at most one cell a tick, even boosted at top speed, so
// both riders' moves of a tick can be judged together.
const _: () = assert!(MAX_SPEED * BOOST_FACTOR < CELL);
/// Turns queued ahead of a rider, so two quick presses take a corner.
pub const MAX_QUEUED: usize = 2;
/// Rounds a side needs to win the match.
pub const WIN_ROUNDS: u32 = 5;
/// The start rows are at most this far from the middle (from the seed).
pub const START_SPREAD: i32 = 4;
/// The two players: 0 is player one (blue), 1 is player two (amber).
pub const PLAYERS: [usize; 2] = [0, 1];

/// A grid cell as (column, row).
pub type Cell = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    /// (columns, rows) moved by one step.
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    /// A quarter turn to the rider's left (anticlockwise on screen).
    pub fn left(self) -> Self {
        match self {
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Up,
        }
    }

    /// A quarter turn to the rider's right (clockwise on screen).
    pub fn right(self) -> Self {
        self.left().opposite()
    }
}

/// The cell next to `cell` going `way`.
pub fn next_cell((x, y): Cell, way: Direction) -> Cell {
    let (dx, dy) = way.delta();
    (x + dx, y + dy)
}

pub fn in_bounds((x, y): Cell) -> bool {
    (0..COLUMNS).contains(&x) && (0..ROWS).contains(&y)
}

/// Something to hear, for the game to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The player's rider took a turn.
    Turn(usize),
    /// The player's rider started a boost.
    Boost(usize),
    /// A rider (or both) crashed.
    Crash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rider {
    pub head: Cell,
    pub heading: Direction,
    queued: VecDeque<Direction>,
    /// Travel towards the next cell, in thousandths of a cell.
    pub progress: u32,
    /// The boost meter, 0 to [`BOOST_FULL`].
    pub boost: u32,
    pub boosting: bool,
    pub crashed: bool,
    /// Every cell of the trail in the order it was laid, the head last.
    pub path: Vec<Cell>,
}

impl Rider {
    fn new(head: Cell, heading: Direction) -> Self {
        Self {
            head,
            heading,
            queued: VecDeque::new(),
            progress: 0,
            boost: BOOST_FULL,
            boosting: false,
            crashed: false,
            path: vec![head],
        }
    }

    /// The way the rider will be heading after the queued turns.
    pub fn next_heading(&self) -> Direction {
        self.queued.back().copied().unwrap_or(self.heading)
    }

    /// The way the rider takes at its next move (the first queued turn).
    pub fn next_way(&self) -> Direction {
        self.queued.front().copied().unwrap_or(self.heading)
    }

    /// Whether a boost held now would go (or keep going).
    pub fn can_boost(&self) -> bool {
        let need = if self.boosting {
            BOOST_DRAIN
        } else {
            BOOST_MIN
        };
        self.boost >= need
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    /// The player won the round.
    Won(usize),
    Draw,
}

/// One round: the two riders and their trails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    pub riders: [Rider; 2],
    /// Who laid the trail in each cell: 0 empty, else player + 1.
    owners: Vec<u8>,
    /// Ticks since the round began.
    pub ticks: u32,
    pub status: Status,
    sounds: Vec<Sound>,
}

fn index((x, y): Cell) -> usize {
    (y * COLUMNS + x) as usize
}

impl Round {
    /// The start: player one a quarter in from the left heading right,
    /// player two a quarter in from the right heading left, on rows
    /// mirrored about the middle and `offset` rows off it (so the arena
    /// looks the same to both).
    pub fn new(offset: i32) -> Self {
        let offset = offset.clamp(-START_SPREAD, START_SPREAD);
        let one = (COLUMNS / 4 - 1, ROWS / 2 + offset);
        let two = (COLUMNS - 1 - one.0, ROWS - 1 - one.1);
        Self::with_riders([(one, Direction::Right), (two, Direction::Left)])
    }

    /// Riders at these cells heading these ways, with nothing else laid.
    pub fn with_riders(starts: [(Cell, Direction); 2]) -> Self {
        let mut round = Self {
            riders: starts.map(|(head, heading)| Rider::new(head, heading)),
            owners: vec![0; (COLUMNS * ROWS) as usize],
            ticks: 0,
            status: Status::Running,
            sounds: Vec::new(),
        };
        for (player, (head, _)) in starts.into_iter().enumerate() {
            round.lay(player, head);
        }
        round
    }

    /// Lay a trail cell for `player` (also a test helper for walls of
    /// trail).
    pub fn lay(&mut self, player: usize, cell: Cell) {
        if in_bounds(cell) {
            self.owners[index(cell)] = player as u8 + 1;
        }
    }

    /// Whose trail is in `cell`, if anyone's.
    pub fn owner(&self, cell: Cell) -> Option<usize> {
        if !in_bounds(cell) {
            return None;
        }
        match self.owners[index(cell)] {
            0 => None,
            n => Some(n as usize - 1),
        }
    }

    /// Inside the walls and without a trail.
    pub fn is_free(&self, cell: Cell) -> bool {
        in_bounds(cell) && self.owners[index(cell)] == 0
    }

    /// The riders' speed now, in thousandths of a cell per tick.
    pub fn speed(&self) -> u32 {
        (START_SPEED + self.ticks / SPEEDUP_TICKS).min(MAX_SPEED)
    }

    /// Queue a turn for `player`. Going the same way, reversing and turns
    /// beyond [`MAX_QUEUED`] are ignored; true if it was queued.
    pub fn turn(&mut self, player: usize, way: Direction) -> bool {
        let rider = &mut self.riders[player];
        let last = rider.next_heading();
        if way == last || way == last.opposite() || rider.queued.len() >= MAX_QUEUED {
            return false;
        }
        rider.queued.push_back(way);
        true
    }

    /// Replace `player`'s queued turns with going `way` at the next move
    /// (the computer's steering). Reversing is ignored.
    pub fn steer(&mut self, player: usize, way: Direction) {
        let rider = &mut self.riders[player];
        rider.queued.clear();
        if way != rider.heading && way != rider.heading.opposite() {
            rider.queued.push_back(way);
        }
    }

    /// Whether `player` moves a cell on the next tick, boosting or not.
    pub fn will_move(&self, player: usize, boost: bool) -> bool {
        let rider = &self.riders[player];
        let factor = if boost && rider.can_boost() {
            BOOST_FACTOR
        } else {
            1
        };
        rider.progress + self.speed() * factor >= CELL
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// One tick, with each player's boost held or not. Both riders' moves
    /// are judged against the board as it was before the tick, so two
    /// crashes on one tick (head on into one cell, swapping cells, or two
    /// walls) make a draw. Returns the status after the tick.
    pub fn step(&mut self, boost: [bool; 2]) -> Status {
        if self.status != Status::Running {
            return self.status;
        }
        self.ticks += 1;
        let speed = self.speed();
        let mut moves: [Option<Cell>; 2] = [None, None];
        for player in PLAYERS {
            let rider = &mut self.riders[player];
            let boosting = boost[player] && rider.can_boost();
            if boosting && !rider.boosting {
                self.sounds.push(Sound::Boost(player));
            }
            rider.boosting = boosting;
            rider.boost = if boosting {
                rider.boost - BOOST_DRAIN
            } else {
                (rider.boost + BOOST_RECHARGE).min(BOOST_FULL)
            };
            let factor = if boosting { BOOST_FACTOR } else { 1 };
            rider.progress += speed * factor;
            if rider.progress >= CELL {
                rider.progress -= CELL;
                if let Some(way) = rider.queued.pop_front() {
                    rider.heading = way;
                    self.sounds.push(Sound::Turn(player));
                }
                moves[player] = Some(next_cell(rider.head, rider.heading));
            }
        }
        let crashed = PLAYERS.map(|player| match moves[player] {
            Some(next) => !self.is_free(next) || moves[1 - player] == Some(next),
            None => false,
        });
        for player in PLAYERS {
            let Some(next) = moves[player] else {
                continue;
            };
            if crashed[player] {
                self.riders[player].crashed = true;
            } else {
                let rider = &mut self.riders[player];
                rider.head = next;
                rider.path.push(next);
                self.lay(player, next);
            }
        }
        self.status = match crashed {
            [false, false] => Status::Running,
            [true, true] => Status::Draw,
            [false, true] => Status::Won(0),
            [true, false] => Status::Won(1),
        };
        if self.status != Status::Running {
            self.sounds.push(Sound::Crash);
        }
        self.status
    }
}

/// A match: rounds until one side has [`WIN_ROUNDS`]; the computer rides
/// player two when it has a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duel {
    pub round: Round,
    /// Rounds won by each player.
    pub scores: [u32; 2],
    /// The round being played, from 1.
    pub round_number: u32,
    /// The computer's level when it rides player two.
    pub computer: Option<Level>,
    /// Whether the computer holds its boost.
    computer_boost: bool,
    rng: fastrand::Rng,
}

impl Duel {
    pub fn new(seed: u64, computer: Option<Level>) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        let round = Round::new(rng.i32(-START_SPREAD..=START_SPREAD));
        Self {
            round,
            scores: [0, 0],
            round_number: 1,
            computer,
            computer_boost: false,
            rng,
        }
    }

    /// Whether a person rides `player` (not the computer).
    pub fn is_human(&self, player: usize) -> bool {
        player == 0 || self.computer.is_none()
    }

    /// A turn from a person; the computer's rider ignores it.
    pub fn turn(&mut self, player: usize, way: Direction) {
        if self.is_human(player) {
            self.round.turn(player, way);
        }
    }

    /// One tick with the people's boosts held or not (the computer's is
    /// its own). The computer thinks just before each of its moves.
    /// Returns the round's result on the tick it ends.
    pub fn step(&mut self, boost: [bool; 2]) -> Option<Status> {
        if self.round.status != Status::Running {
            return None;
        }
        let mut boost = boost;
        if let Some(level) = self.computer {
            boost[1] = self.computer_boost;
            if self.round.will_move(1, boost[1]) {
                let choice = computer::choose(&self.round, 1, level, &mut self.rng);
                self.round.steer(1, choice.heading);
                self.computer_boost = choice.boost;
            }
        }
        match self.round.step(boost) {
            Status::Running => None,
            status => {
                if let Status::Won(player) = status {
                    self.scores[player] += 1;
                }
                Some(status)
            }
        }
    }

    /// The match winner, once a side has [`WIN_ROUNDS`].
    pub fn winner(&self) -> Option<usize> {
        PLAYERS
            .into_iter()
            .find(|&player| self.scores[player] >= WIN_ROUNDS)
    }

    /// Set up the next round on a fresh board.
    pub fn next_round(&mut self) {
        self.round = Round::new(self.rng.i32(-START_SPREAD..=START_SPREAD));
        self.round_number += 1;
        self.computer_boost = false;
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        self.round.take_sounds()
    }
}

#[cfg(test)]
mod tests;
