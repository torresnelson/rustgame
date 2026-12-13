//! Hopper rules with no engine code: a clockwork frog crosses a steam
//! railway yard and a canal, one hop at a time, to the nests riding on
//! cargo lifts that slide along the top.
//!
//! The field is a grid of [`ROWS`] rows of [`CELL`] px, row 0 at the top.
//! Rows interleave ([`GROUNDS`]): the lift rail at the top, two canal
//! lanes, two rail tracks, two canal lanes, the signal platform (safe),
//! two tracks, one canal lane between tracks, a last track and the start
//! dock. Rail tracks carry carts and trains, which knock the frog over;
//! the canal carries barges and crates, which the frog rides (the water
//! sinks it). The frog sits in a whole row at a fractional `x` (its
//! centre, in px), because what it rides carries it. All speeds are px
//! per 1/60 s step.
//!
//! Each lane holds evenly spaced items of one length moving at one speed;
//! an item's left edge is `(offset + shift) mod period - len` with a period
//! of the field width plus the length plus a cell, so items leave the
//! field whole before they wrap. The lifts are such a lane too, [`NESTS`]
//! of them a cell wide; each carries a nest, and a filled nest turns the
//! lift chain round ([`Field::lifts`]). Phases come from a seed, so a
//! field is deterministic.

mod autopilot;

pub use autopilot::{AUTOPILOT_WAIT, autopilot};

/// Size of a grid cell, px.
pub const CELL: f32 = 20.0;
pub const COLUMNS: i32 = 13;
pub const ROWS: i32 = 13;
pub const WIDTH: f32 = CELL * COLUMNS as f32;
pub const HEIGHT: f32 = CELL * ROWS as f32;

/// The lift rail along the top, the signal platform in the yard and the
/// start dock.
pub const LIFT_ROW: i32 = 0;
pub const PLATFORM_ROW: i32 = 7;
pub const START_ROW: i32 = 12;
/// Where each frog starts: the middle of the start dock.
pub const START_X: f32 = WIDTH / 2.0;
/// Nests riding the lifts, one a lift.
pub const NESTS: usize = 4;
/// A hop into the lift row lands in a nest if the frog's centre is this
/// close to the nest's middle (the nest is one cell wide).
pub const NEST_REACH: f32 = 8.0;
/// The lifts slide this fast on level 1 (px per step), rightward at the
/// start of each level; each filled nest turns them round.
pub const LIFT_SPEED: f32 = 0.3;

/// Steps the frog rests after a hop before the next one: 7.5 hops a
/// second at most.
pub const HOP_STEPS: u32 = 8;
/// Half the frog's hit box against carts and trains (12 px wide).
pub const HIT_HALF: f32 = 6.0;
/// Steps a lost frog shows before the next one (or the end).
pub const DEATH_STEPS: u32 = 60;
/// Steps the mainspring runs for one crossing: 30 seconds.
pub const CROSSING_STEPS: u32 = 1800;
pub const START_LIVES: u32 = 3;

/// Points for each row nearer the lifts than any reached in this crossing.
pub const ROW_POINTS: u32 = 10;
/// Points for filling a nest.
pub const NEST_POINTS: u32 = 50;
/// Points per whole second left on the mainspring when a nest is filled.
pub const TIME_POINTS: u32 = 10;
/// Points for filling every nest.
pub const LEVEL_POINTS: u32 = 1000;

/// Lane and lift speeds grow by this share of level 1's for each level...
pub const SPEEDUP: f32 = 0.2;
/// ...up to this multiple of level 1's (level 6).
pub const MAX_SPEED_FACTOR: f32 = 2.0;

/// What a lane carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A rail cart, one cell long.
    Cart,
    /// A little engine with its tender, two cells long.
    Train,
    /// A canal barge, three to five cells long.
    Barge,
    /// A raft of floating crates, two or three cells long.
    Crates,
    /// A cargo lift with a nest on it.
    Lift,
}

impl Kind {
    /// Barges and crates float on the canal and carry the frog; carts
    /// and trains run on the rails and knock it over.
    pub fn floats(self) -> bool {
        matches!(self, Kind::Barge | Kind::Crates)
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

/// Every lane, top to bottom.
pub const LANES: [LaneSpec; 10] = [
    spec(1, Kind::Crates, 60.0, 3, -0.5),
    spec(2, Kind::Barge, 100.0, 2, 0.6),
    spec(3, Kind::Cart, 20.0, 3, -0.7),
    spec(4, Kind::Train, 40.0, 2, 0.4),
    spec(5, Kind::Barge, 80.0, 3, 0.5),
    spec(6, Kind::Crates, 40.0, 3, -0.6),
    spec(8, Kind::Cart, 20.0, 2, -1.1),
    spec(9, Kind::Cart, 20.0, 4, 0.8),
    spec(10, Kind::Barge, 60.0, 3, -0.4),
    spec(11, Kind::Cart, 20.0, 3, 0.5),
];

/// The lifts on level 1: a cell wide each, sliding along the top row.
pub const LIFTS: LaneSpec = spec(LIFT_ROW, Kind::Lift, CELL, NESTS, LIFT_SPEED);

/// The fastest lane at the speed cap moves less in a step than a cart
/// needs to pass over the frog's hit box, so no cart skips it.
const _: () = assert!(1.1 * MAX_SPEED_FACTOR < 20.0 + 2.0 * HIT_HALF);

/// What a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// The lift rail at the top.
    Lifts,
    Canal,
    /// The signal platform and the start dock.
    Platform,
    Rail,
}

/// Every row's ground, top to bottom.
pub const GROUNDS: [Ground; ROWS as usize] = {
    use Ground::{Canal as C, Lifts as L, Platform as P, Rail as R};
    [L, C, C, R, R, C, C, P, R, R, C, R, P]
};

pub fn ground(row: i32) -> Ground {
    GROUNDS[row.clamp(0, ROWS - 1) as usize]
}

/// How much faster than level 1 the lanes and lifts go on `level`.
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

/// How a frog was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Hit by a cart or a train.
    Hit,
    /// Hopped or fell into the canal.
    Sank,
    /// Carried off the field on a barge or crates.
    Swept,
    /// Hopped into the lift row away from an empty nest.
    Missed,
    /// The mainspring ran down.
    WoundDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Alive,
    /// Lost, with steps left before the next frog.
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
    /// Nest `lift` filled at `x` (px, its middle), for these points (nest
    /// and time).
    Nested {
        lift: usize,
        x: i32,
        points: u32,
    },
    /// The last nest filled (at `x`, for these points, the level bonus
    /// in them); the field is now on the next level.
    LevelClear {
        x: i32,
        points: u32,
    },
    Died(Cause),
    /// The next frog starts at the bottom.
    Respawn,
    GameOver,
}

/// Something to hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Hop,
    Splash,
    Clang,
    Nest,
    LevelClear,
}

/// A whole game: lanes, lifts, frog, nests, mainspring, score and lives.
#[derive(Clone, Debug)]
pub struct Field {
    pub seed: u64,
    pub level: u32,
    pub score: u32,
    pub lives: u32,
    pub lanes: Vec<Lane>,
    /// The lifts along the top, one nest each; the lane turns round (its
    /// speed changes sign) each time a nest is filled.
    pub lifts: Lane,
    pub hopper: Hopper,
    pub state: State,
    /// Which lifts' nests are filled.
    pub nests: [bool; NESTS],
    /// Steps left on the crossing's mainspring.
    pub time_left: u32,
    /// The nearest row to the lifts reached in this crossing.
    pub furthest: i32,
    /// Steps before the frog may hop again.
    pub cooldown: u32,
    /// A hop asked for during the cooldown.
    pub queued: Option<Dir>,
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
}

impl Field {
    pub fn new(seed: u64) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        let lifts = Lane::new(LIFTS, 1, rng.f32());
        let mut field = Self {
            seed,
            level: 1,
            score: 0,
            lives: START_LIVES,
            lanes: Vec::new(),
            lifts,
            hopper: Hopper::start(),
            state: State::Alive,
            nests: [false; NESTS],
            time_left: CROSSING_STEPS,
            furthest: START_ROW,
            cooldown: 0,
            queued: None,
            rng,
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

    /// The middle of lift `i` (px; off the field while it wraps round).
    pub fn lift_x(&self, i: usize) -> f32 {
        let (left, right) = self.lifts.spans().nth(i).unwrap_or_default();
        (left + right) / 2.0
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Ask for a hop: now if the frog is ready, otherwise at the end of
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
        // A frog on a barge or crates rides along with it.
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
        self.lifts.step();
    }

    /// What loses the frog where it is now, if anything.
    pub fn danger(&self) -> Option<Cause> {
        let hopper = self.hopper;
        if !(0.0..=WIDTH).contains(&hopper.x) {
            return Some(Cause::Swept);
        }
        let lane = self.lane(hopper.row);
        match ground(hopper.row) {
            Ground::Rail => {
                let lane = lane.expect("every rail row has a lane");
                if lane.overlaps(hopper.x - HIT_HALF, hopper.x + HIT_HALF) {
                    return Some(Cause::Hit);
                }
            }
            Ground::Canal => {
                let lane = lane.expect("every canal row has a lane");
                if !lane.under(hopper.x) {
                    return Some(Cause::Sank);
                }
            }
            Ground::Platform | Ground::Lifts => {}
        }
        (self.time_left == 0).then_some(Cause::WoundDown)
    }

    /// Move the frog one hop; a nest, a level or a loss if it lands in
    /// the lift row.
    fn apply_hop(&mut self, dir: Dir) -> Event {
        let hopper = &mut self.hopper;
        // Sideways near an edge the hop is cut short to keep the frog on
        // the field; at the edge (or past it, carried) and down from the
        // start dock there is no hop at all.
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
        if row == LIFT_ROW {
            return self.reach_nest();
        }
        self.sounds.push(Sound::Hop);
        if row < self.furthest {
            self.furthest = row;
            self.score += ROW_POINTS;
        }
        Event::Nothing
    }

    /// The frog hopped into the lift row: into an empty nest it fills it
    /// (and the lifts turn round); anywhere else it is lost.
    fn reach_nest(&mut self) -> Event {
        let x = self.hopper.x;
        let lift = (0..NESTS).find(|&i| (x - self.lift_x(i)).abs() <= NEST_REACH);
        let Some(lift) = lift.filter(|&i| !self.nests[i]) else {
            return self.die(Cause::Missed);
        };
        self.nests[lift] = true;
        let x = self.lift_x(lift);
        self.hopper.x = x;
        self.lifts.speed = -self.lifts.speed;
        let mut points = NEST_POINTS + self.time_left / 60 * TIME_POINTS;
        let x = x.round() as i32;
        if self.nests.iter().all(|&filled| filled) {
            points += LEVEL_POINTS;
            self.score += points;
            self.level += 1;
            self.nests = [false; NESTS];
            self.lanes = self.new_lanes();
            self.lifts = Lane::new(LIFTS, self.level, self.rng.f32());
            self.sounds.push(Sound::LevelClear);
            self.respawn();
            return Event::LevelClear { x, points };
        }
        self.score += points;
        self.sounds.push(Sound::Nest);
        self.respawn();
        Event::Nested { lift, x, points }
    }

    fn die(&mut self, cause: Cause) -> Event {
        self.lives = self.lives.saturating_sub(1);
        self.state = State::Dead {
            cause,
            left: DEATH_STEPS,
        };
        self.queued = None;
        let sound = match cause {
            Cause::Sank | Cause::Swept => Sound::Splash,
            Cause::Hit | Cause::Missed | Cause::WoundDown => Sound::Clang,
        };
        self.sounds.push(sound);
        Event::Died(cause)
    }

    /// A new frog at the bottom with a wound-up mainspring.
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
