//! Hopper rules with no engine code: a small hopper crosses a road of
//! traffic and a river of floating logs and lily pads to reach the goal
//! slots at the top, one hop at a time.
//!
//! The field is a grid of [`ROWS`] rows of [`CELL`] px, row 0 at the top.
//! Row 0 is the goal bank, rows 1 to 5 the river, row 6 a safe strip, rows
//! 7 to 11 the road and row 12 the start strip. The hopper sits in a whole
//! row at a fractional `x` (its centre, in px), because platforms carry
//! it. All speeds are px per 1/60 s step.
//!
//! Each lane holds evenly spaced items of one length moving at one speed;
//! an item's left edge is `(offset + shift) mod period - len` with a period
//! of the field width plus the length plus a cell, so items leave the
//! field whole before they wrap. Phases come from a seed, so a field is
//! deterministic.

/// Size of a grid cell, px.
pub const CELL: f32 = 20.0;
pub const COLUMNS: i32 = 13;
pub const ROWS: i32 = 13;
pub const WIDTH: f32 = CELL * COLUMNS as f32;
pub const HEIGHT: f32 = CELL * ROWS as f32;

/// The goal bank, the safe strip in the middle and the start strip.
pub const GOAL_ROW: i32 = 0;
pub const SAFE_ROW: i32 = 6;
pub const START_ROW: i32 = 12;
/// Where each hopper starts: the middle of the start strip.
pub const START_X: f32 = WIDTH / 2.0;
/// Columns of the goal slots in the hedge.
pub const GOAL_COLUMNS: [i32; 5] = [2, 4, 6, 8, 10];
pub const GOALS: usize = GOAL_COLUMNS.len();
/// A hop into the goal bank lands in a slot if the hopper's centre is
/// this close to the slot's middle (the slot is one cell wide).
pub const GOAL_REACH: f32 = 8.0;

/// Steps the hopper rests after a hop before the next one: 7.5 hops a
/// second at most.
pub const HOP_STEPS: u32 = 8;
/// Half the hopper's hit box against cars (the sprite is 14 px wide).
pub const HIT_HALF: f32 = 6.0;
/// Steps a dead hopper shows before the next one (or the end).
pub const DEATH_STEPS: u32 = 60;
/// Steps allowed for one crossing: 30 seconds.
pub const CROSSING_STEPS: u32 = 1800;
pub const START_LIVES: u32 = 3;

/// Points for each row nearer the goal than any reached in this crossing.
pub const ROW_POINTS: u32 = 10;
/// Points for filling a slot.
pub const GOAL_POINTS: u32 = 50;
/// Points per whole second left on the timer when a slot is filled.
pub const TIME_POINTS: u32 = 10;
/// Points for filling every slot.
pub const LEVEL_POINTS: u32 = 1000;

/// Lane speeds grow by this share of level 1's for each level...
pub const SPEEDUP: f32 = 0.2;
/// ...up to this multiple of level 1's (level 6).
pub const MAX_SPEED_FACTOR: f32 = 2.0;

/// What a lane carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Car,
    Truck,
    Log,
    Pads,
}

impl Kind {
    /// Logs and lily pads float on the river and carry the hopper; cars
    /// and trucks drive on the road and squash it.
    pub fn floats(self) -> bool {
        matches!(self, Kind::Log | Kind::Pads)
    }
}

/// A lane on level 1: its row, what it carries, how long each item is,
/// how many there are and how fast they go (px per step, + is rightward).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneSpec {
    pub row: i32,
    pub kind: Kind,
    pub len: f32,
    pub count: usize,
    pub speed: f32,
}

const fn spec(row: i32, kind: Kind, len: f32, count: usize, speed: f32) -> LaneSpec {
    LaneSpec {
        row,
        kind,
        len,
        count,
        speed,
    }
}

/// Every lane, top to bottom: the river, then the road.
pub const LANES: [LaneSpec; 10] = [
    spec(1, Kind::Log, 80.0, 3, 0.5),
    spec(2, Kind::Pads, 40.0, 3, -0.6),
    spec(3, Kind::Log, 100.0, 2, 0.7),
    spec(4, Kind::Log, 60.0, 3, 0.4),
    spec(5, Kind::Pads, 60.0, 3, -0.5),
    spec(7, Kind::Car, 20.0, 2, -1.1),
    spec(8, Kind::Truck, 40.0, 2, 0.4),
    spec(9, Kind::Car, 20.0, 4, -0.8),
    spec(10, Kind::Car, 20.0, 3, 0.6),
    spec(11, Kind::Car, 20.0, 3, -0.5),
];

/// The fastest lane at the speed cap moves less in a step than a car
/// needs to pass over the hopper's hit box, so no car skips it.
const _: () = assert!(1.1 * MAX_SPEED_FACTOR < 20.0 + 2.0 * HIT_HALF);

/// What a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Goal,
    River,
    /// The safe strip and the start strip.
    Bank,
    Road,
}

pub fn ground(row: i32) -> Ground {
    match row {
        GOAL_ROW => Ground::Goal,
        SAFE_ROW | START_ROW => Ground::Bank,
        row if row < SAFE_ROW => Ground::River,
        _ => Ground::Road,
    }
}

/// The middle of a goal slot, px.
pub fn goal_x(slot: usize) -> f32 {
    (GOAL_COLUMNS[slot] as f32 + 0.5) * CELL
}

/// How much faster than level 1 the lanes go on `level`.
pub fn speed_factor(level: u32) -> f32 {
    (1.0 + SPEEDUP * level.saturating_sub(1) as f32).min(MAX_SPEED_FACTOR)
}

/// One lane of moving items.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub row: i32,
    pub kind: Kind,
    pub len: f32,
    /// Px per step, + is rightward.
    pub speed: f32,
    /// The items wrap after this distance.
    pub period: f32,
    /// Each item's place in the period.
    pub offsets: Vec<f32>,
    /// How far the lane has moved, kept within the period.
    pub shift: f32,
}

impl Lane {
    /// `spec`'s lane on `level`, its phase `phase` (0 to 1) of the period.
    pub fn new(spec: LaneSpec, level: u32, phase: f32) -> Self {
        let period = WIDTH + spec.len + CELL;
        let spacing = period / spec.count as f32;
        Self {
            row: spec.row,
            kind: spec.kind,
            len: spec.len,
            speed: spec.speed * speed_factor(level),
            period,
            offsets: (0..spec.count).map(|i| i as f32 * spacing).collect(),
            shift: phase * period,
        }
    }

    /// Every item's (left, right) edges, px.
    pub fn spans(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.offsets.iter().map(|offset| {
            let left = (offset + self.shift).rem_euclid(self.period) - self.len;
            (left, left + self.len)
        })
    }

    /// Whether an item covers `x`.
    pub fn under(&self, x: f32) -> bool {
        self.spans().any(|(left, right)| left <= x && x <= right)
    }

    /// Whether an item overlaps the open span `lo..hi`.
    pub fn overlaps(&self, lo: f32, hi: f32) -> bool {
        self.spans().any(|(left, right)| left < hi && lo < right)
    }

    pub fn step(&mut self) {
        self.shift = (self.shift + self.speed).rem_euclid(self.period);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hopper {
    /// Centre, px.
    pub x: f32,
    pub row: i32,
    /// The way it last hopped (it faces that way).
    pub facing: Dir,
}

impl Hopper {
    pub fn start() -> Self {
        Self {
            x: START_X,
            row: START_ROW,
            facing: Dir::Up,
        }
    }
}

/// How a hopper was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Hit by a car or truck.
    Hit,
    /// Hopped or fell into the water.
    Drowned,
    /// Carried off the field on a platform.
    Swept,
    /// Hopped into the hedge or a filled slot.
    Blocked,
    /// The crossing timer ran out.
    TimeUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Alive,
    /// Lost, with steps left before the next hopper.
    Dead {
        cause: Cause,
        left: u32,
    },
    Over,
}

/// What a step did that the screen may show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// A slot filled, for these points (goal and time).
    Goal {
        points: u32,
    },
    /// Every slot filled; the field is now on the next level.
    LevelClear,
    Died(Cause),
    /// The next hopper starts at the bottom.
    Respawn,
    GameOver,
}

/// Something to hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Hop,
    Splash,
    Squash,
    Goal,
    LevelClear,
}

/// A whole game: lanes, hopper, slots, timer, score and lives.
#[derive(Clone, Debug)]
pub struct Field {
    pub seed: u64,
    pub level: u32,
    pub score: u32,
    pub lives: u32,
    pub lanes: Vec<Lane>,
    pub hopper: Hopper,
    pub state: State,
    /// Which goal slots are filled.
    pub slots: [bool; GOALS],
    /// Steps left on the crossing timer.
    pub time_left: u32,
    /// The nearest row to the goal reached in this crossing.
    pub furthest: i32,
    /// Steps before the hopper may hop again.
    pub cooldown: u32,
    /// A hop asked for during the cooldown.
    pub queued: Option<Dir>,
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
}

impl Field {
    pub fn new(seed: u64) -> Self {
        let mut field = Self {
            seed,
            level: 1,
            score: 0,
            lives: START_LIVES,
            lanes: Vec::new(),
            hopper: Hopper::start(),
            state: State::Alive,
            slots: [false; GOALS],
            time_left: CROSSING_STEPS,
            furthest: START_ROW,
            cooldown: 0,
            queued: None,
            rng: fastrand::Rng::with_seed(seed),
            sounds: Vec::new(),
        };
        field.lanes = field.new_lanes();
        field
    }

    /// The lanes of the current level, with new phases.
    fn new_lanes(&mut self) -> Vec<Lane> {
        LANES
            .iter()
            .map(|&spec| Lane::new(spec, self.level, self.rng.f32()))
            .collect()
    }

    pub fn lane(&self, row: i32) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.row == row)
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Ask for a hop: now if the hopper is ready, otherwise at the end of
    /// its rest (only one waits; more are dropped).
    pub fn hop(&mut self, dir: Dir) {
        if self.state == State::Alive && self.queued.is_none() {
            self.queued = Some(dir);
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self) -> Event {
        match self.state {
            State::Over => return Event::Nothing,
            State::Dead { cause, left } => {
                self.move_lanes();
                if left > 1 {
                    self.state = State::Dead {
                        cause,
                        left: left - 1,
                    };
                    return Event::Nothing;
                }
                if self.lives == 0 {
                    self.state = State::Over;
                    return Event::GameOver;
                }
                self.respawn();
                return Event::Respawn;
            }
            State::Alive => {}
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.cooldown == 0
            && let Some(dir) = self.queued.take()
        {
            let event = self.apply_hop(dir);
            if event != Event::Nothing {
                self.move_lanes();
                return event;
            }
        }
        // A hopper on a platform rides along with it.
        if let Some(lane) = self.lane(self.hopper.row)
            && lane.kind.floats()
            && lane.under(self.hopper.x)
        {
            self.hopper.x += lane.speed;
        }
        self.move_lanes();
        self.time_left = self.time_left.saturating_sub(1);
        match self.danger() {
            Some(cause) => self.die(cause),
            None => Event::Nothing,
        }
    }

    fn move_lanes(&mut self) {
        for lane in &mut self.lanes {
            lane.step();
        }
    }

    /// What kills the hopper where it is now, if anything.
    pub fn danger(&self) -> Option<Cause> {
        let hopper = self.hopper;
        if !(0.0..=WIDTH).contains(&hopper.x) {
            return Some(Cause::Swept);
        }
        let lane = self.lane(hopper.row);
        match ground(hopper.row) {
            Ground::Road => {
                let lane = lane.expect("every road row has a lane");
                if lane.overlaps(hopper.x - HIT_HALF, hopper.x + HIT_HALF) {
                    return Some(Cause::Hit);
                }
            }
            Ground::River => {
                let lane = lane.expect("every river row has a lane");
                if !lane.under(hopper.x) {
                    return Some(Cause::Drowned);
                }
            }
            Ground::Bank | Ground::Goal => {}
        }
        (self.time_left == 0).then_some(Cause::TimeUp)
    }

    /// Move the hopper one hop; a goal, a level or a death if it lands in
    /// the goal bank.
    fn apply_hop(&mut self, dir: Dir) -> Event {
        let hopper = &mut self.hopper;
        // Sideways near an edge the hop is cut short to keep the hopper on
        // the field; at the edge (or past it, on a platform) and down from
        // the start strip there is no hop at all.
        let (x, row) = match dir {
            Dir::Up => (hopper.x, hopper.row - 1),
            Dir::Down if hopper.row == START_ROW => return Event::Nothing,
            Dir::Down => (hopper.x, hopper.row + 1),
            Dir::Left => {
                let x = (hopper.x - CELL).max(CELL / 2.0);
                if x >= hopper.x {
                    return Event::Nothing;
                }
                (x, hopper.row)
            }
            Dir::Right => {
                let x = (hopper.x + CELL).min(WIDTH - CELL / 2.0);
                if x <= hopper.x {
                    return Event::Nothing;
                }
                (x, hopper.row)
            }
        };
        hopper.facing = dir;
        (hopper.x, hopper.row) = (x, row);
        self.cooldown = HOP_STEPS;
        if row == GOAL_ROW {
            return self.reach_goal();
        }
        self.sounds.push(Sound::Hop);
        if row < self.furthest {
            self.furthest = row;
            self.score += ROW_POINTS;
        }
        Event::Nothing
    }

    /// The hopper hopped into the goal bank.
    fn reach_goal(&mut self) -> Event {
        let x = self.hopper.x;
        let slot = (0..GOALS).find(|&i| (x - goal_x(i)).abs() <= GOAL_REACH);
        let Some(slot) = slot.filter(|&i| !self.slots[i]) else {
            return self.die(Cause::Blocked);
        };
        self.slots[slot] = true;
        self.hopper.x = goal_x(slot);
        let points = GOAL_POINTS + self.time_left / 60 * TIME_POINTS;
        self.score += points;
        if self.slots.iter().all(|&filled| filled) {
            self.score += LEVEL_POINTS;
            self.level += 1;
            self.slots = [false; GOALS];
            self.lanes = self.new_lanes();
            self.sounds.push(Sound::LevelClear);
            self.respawn();
            return Event::LevelClear;
        }
        self.sounds.push(Sound::Goal);
        self.respawn();
        Event::Goal { points }
    }

    fn die(&mut self, cause: Cause) -> Event {
        self.lives = self.lives.saturating_sub(1);
        self.state = State::Dead {
            cause,
            left: DEATH_STEPS,
        };
        self.queued = None;
        let sound = match cause {
            Cause::Drowned | Cause::Swept => Sound::Splash,
            Cause::Hit | Cause::Blocked | Cause::TimeUp => Sound::Squash,
        };
        self.sounds.push(sound);
        Event::Died(cause)
    }

    /// A new hopper at the bottom with a full timer.
    fn respawn(&mut self) {
        self.hopper = Hopper::start();
        self.state = State::Alive;
        self.time_left = CROSSING_STEPS;
        self.furthest = START_ROW;
        self.cooldown = 0;
        self.queued = None;
    }
}

#[cfg(test)]
mod tests;
