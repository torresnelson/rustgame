//! The computer rider. Just before each of its moves it looks at going
//! straight, left and right; only free cells are choices, so it never
//! turns into a crash while a way out exists. Each choice is worth the
//! free room it can still reach (a flood fill, capped per [`Level`]);
//! choices close to the best room are then split by a small wish to go
//! straight, a seeded jitter and, for the hard level, a lean towards
//! cutting across the other rider's path.

use std::collections::VecDeque;

use crate::{COLUMNS, Cell, Direction, ROWS, Round, in_bounds, next_cell};

/// How well the computer rides, picked on the ready screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

/// A room within this share of the best room (1/16) counts as as good.
const NEAR: usize = 16;
/// The wish to keep going straight, in tie-break points.
const STRAIGHT: u32 = 2;
/// Hard: a choice that closes in on the other rider's path scores this.
const CUT: u32 = 4;
/// Hard: it chases a point this many cells ahead of the other rider...
const LEAD: i32 = 4;
/// ...while it is at most this far (in steps along the grid).
const CHASE: i32 = 14;
/// A choice the other rider could move into too risks a draw: it counts
/// this many cells less room.
const RISK: usize = 10;

impl Level {
    pub const ALL: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "EASY",
            Level::Medium => "MEDIUM",
            Level::Hard => "HARD",
        }
    }

    /// The most room it counts: easy only sees the next few cells, hard
    /// the whole arena.
    pub fn room_cap(self) -> usize {
        match self {
            Level::Easy => 12,
            Level::Medium => 80,
            Level::Hard => (COLUMNS * ROWS) as usize,
        }
    }

    /// Random tie-break points, 0 to this.
    fn jitter(self) -> u32 {
        match self {
            Level::Easy => 3,
            Level::Medium => 1,
            Level::Hard => 0,
        }
    }

    /// One move in this many takes any free way at random (0: never).
    fn wander(self) -> u32 {
        match self {
            Level::Easy => 10,
            Level::Medium => 40,
            Level::Hard => 0,
        }
    }

    /// Boost on a straight free run at least this long (0: never).
    fn boost_run(self) -> i32 {
        match self {
            Level::Easy => 0,
            Level::Medium => 12,
            Level::Hard => 6,
        }
    }

    /// One move in this many starts a boost on such a run.
    fn boost_odds(self) -> u32 {
        match self {
            Level::Easy => 1,
            Level::Medium => 30,
            Level::Hard => 6,
        }
    }
}

/// What the computer does at its next move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub heading: Direction,
    pub boost: bool,
}

/// Free cells reachable from `from` (counting it), up to `cap`; zero
/// when `from` itself is not free.
pub fn room(round: &Round, from: Cell, cap: usize) -> usize {
    if !round.is_free(from) {
        return 0;
    }
    let mut seen = vec![false; (COLUMNS * ROWS) as usize];
    let at = |(x, y): Cell| (y * COLUMNS + x) as usize;
    seen[at(from)] = true;
    let mut queue = VecDeque::from([from]);
    let mut count = 0;
    while let Some(cell) = queue.pop_front() {
        count += 1;
        if count >= cap {
            return cap;
        }
        for way in Direction::ALL {
            let next = next_cell(cell, way);
            if round.is_free(next) && !seen[at(next)] {
                seen[at(next)] = true;
                queue.push_back(next);
            }
        }
    }
    count
}

/// Free cells straight ahead of `from` going `way`, up to `limit`.
pub fn run(round: &Round, from: Cell, way: Direction, limit: i32) -> i32 {
    let mut cell = from;
    for length in 0..limit {
        cell = next_cell(cell, way);
        if !round.is_free(cell) {
            return length;
        }
    }
    limit
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// Where `player`'s rider goes at its next move.
pub fn choose(round: &Round, player: usize, level: Level, rng: &mut fastrand::Rng) -> Choice {
    let me = &round.riders[player];
    let other = &round.riders[1 - player];
    let ways = [me.heading, me.heading.left(), me.heading.right()];
    let free: Vec<(usize, Direction, Cell)> = ways
        .into_iter()
        .enumerate()
        .map(|(i, way)| (i, way, next_cell(me.head, way)))
        .filter(|&(_, _, cell)| round.is_free(cell))
        .collect();
    let boost = |heading: Direction, rng: &mut fastrand::Rng| {
        let long = level.boost_run();
        long > 0 && run(round, me.head, heading, long) >= long && rng.u32(..level.boost_odds()) == 0
    };
    if free.is_empty() {
        return Choice {
            heading: me.heading,
            boost: false,
        };
    }
    if level.wander() > 0 && rng.u32(..level.wander()) == 0 {
        let (_, heading, _) = free[rng.usize(..free.len())];
        return Choice {
            heading,
            boost: false,
        };
    }
    // The cells the other rider could take next: a head-on there is a draw.
    let threats: Vec<Cell> = [other.heading, other.heading.left(), other.heading.right()]
        .into_iter()
        .map(|way| next_cell(other.head, way))
        .filter(|&cell| round.is_free(cell))
        .collect();
    let rooms: Vec<usize> = free
        .iter()
        .map(|&(_, _, cell)| {
            let space = room(round, cell, level.room_cap());
            if threats.contains(&cell) {
                space.saturating_sub(RISK)
            } else {
                space
            }
        })
        .collect();
    let best = rooms.iter().copied().max().unwrap_or(0);
    let (lead_x, lead_y) = other.heading.delta();
    let target = (
        (other.head.0 + lead_x * LEAD).clamp(0, COLUMNS - 1),
        (other.head.1 + lead_y * LEAD).clamp(0, ROWS - 1),
    );
    let chasing = level == Level::Hard && distance(me.head, target) <= CHASE;
    let mut pick = None;
    let mut pick_score = 0;
    for (&(i, way, cell), &space) in free.iter().zip(&rooms) {
        if space * NEAR < best * (NEAR - 1) {
            continue;
        }
        let mut score = if i == 0 { STRAIGHT } else { 0 };
        score += rng.u32(..=level.jitter());
        if chasing && distance(cell, target) < distance(me.head, target) {
            score += CUT;
        }
        if pick.is_none() || score > pick_score {
            pick = Some(way);
            pick_score = score;
        }
    }
    let heading = pick.unwrap_or(free[0].1);
    debug_assert!(in_bounds(next_cell(me.head, heading)));
    Choice {
        heading,
        boost: boost(heading, rng),
    }
}
