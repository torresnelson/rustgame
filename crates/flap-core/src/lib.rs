//! Flap rules with no engine code: a small bat that gravity pulls down and
//! each flap sends up, flying through the gaps between stone columns that
//! scroll in from the right. Touching a column, the ceiling or the ground
//! ends the run; each column passed scores a point, and the gaps narrow and
//! the columns speed up a little with the score, within fair limits.
//!
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, `y` growing downwards. The bat stays at [`FLYER_X`] and only
//! moves up and down; the columns move.
//!
//! Gap centres come from a seeded [`Course`], so a seed always gives the
//! same run, and each centre is at most [`MAX_SHIFT`] from the last: with
//! the physics below a player who flaps at most every few steps can always
//! get from one gap to the next (the tests prove it).

pub const WIDTH: f32 = 240.0;
pub const HEIGHT: f32 = 320.0;
/// The rock ceiling ends here; the bat touching it ends the run.
pub const CEILING: f32 = 6.0;
/// The ground starts here.
pub const GROUND: f32 = 296.0;

/// The bat's centre, fixed across the field.
pub const FLYER_X: f32 = 72.0;
/// The bat's body for collisions: a circle this wide (its wing tips reach
/// a little further, a small mercy).
pub const FLYER_RADIUS: f32 = 5.0;
/// Where the bat waits for the first flap.
pub const START_Y: f32 = 150.0;
/// How far the bat bobs up and down while it waits, and the steps of one
/// bob.
pub const BOB_HEIGHT: f32 = 4.0;
pub const BOB_STEPS: u32 = 60;

/// Pull per step squared. With [`FLAP_SPEED`], one flap rises
/// `2.8^2 / (2 * 0.15)` = 26 px in 19 steps (0.31 s).
pub const GRAVITY: f32 = 0.15;
/// A flap sets the upward speed to this (it does not add to it), so every
/// flap gives the same rise whatever the bat was doing.
pub const FLAP_SPEED: f32 = 2.8;
/// The fastest fall, reached after 30 steps (67 px) of free fall.
pub const MAX_FALL: f32 = 4.5;
/// The bat moves at most this far between collision tests, under its
/// radius, so it cannot skip the corner of a column.
pub const MAX_SUBSTEP: f32 = 2.0;

/// Columns are this wide, their left edges this far apart.
pub const COLUMN_WIDTH: f32 = 26.0;
pub const SPACING: f32 = 120.0;
/// The first column starts here, so it reaches the bat after about two
/// seconds.
pub const FIRST_COLUMN_X: f32 = WIDTH + 48.0;

/// Column speed, px per step: 90 px/s at the start, then a little more for
/// each point up to [`MAX_SPEED`] (126 px/s, 30 points).
pub const START_SPEED: f32 = 1.5;
pub const SPEED_STEP: f32 = 0.02;
pub const MAX_SPEED: f32 = 2.1;

/// Gap height, px: 96 at the start, a pixel less per point down to
/// [`MIN_GAP`] (24 points). 72 px is still 7 bat bodies and almost three
/// flap rises.
pub const START_GAP: f32 = 96.0;
pub const GAP_STEP: f32 = 1.0;
pub const MIN_GAP: f32 = 72.0;
/// A gap's centre moves at most this far from one column to the next.
pub const MAX_SHIFT: f32 = 60.0;
/// A gap's edges stay at least this far from the ceiling and the ground.
pub const EDGE_MARGIN: f32 = 24.0;

/// Steps the bat lies on the ground before the run is over.
pub const DOWN_STEPS: u32 = 30;

const _: () = assert!(MIN_GAP > 4.0 * FLYER_RADIUS, "a gap fits the bat");
const _: () = assert!(
    SPACING - COLUMN_WIDTH > 4.0 * FLYER_RADIUS,
    "there is air between columns"
);
const _: () = assert!(MAX_SUBSTEP < FLYER_RADIUS, "no skipped corners");

/// Column speed at `score`.
pub fn speed(score: u32) -> f32 {
    (START_SPEED + SPEED_STEP * score as f32).min(MAX_SPEED)
}

/// Gap height for a column made at `score`.
pub fn gap(score: u32) -> f32 {
    (START_GAP - GAP_STEP * score as f32).max(MIN_GAP)
}

/// The lowest and highest centre a gap of height `gap` may have.
pub fn gap_bounds(gap: f32) -> (f32, f32) {
    (
        CEILING + EDGE_MARGIN + gap / 2.0,
        GROUND - EDGE_MARGIN - gap / 2.0,
    )
}

/// The bat's height for the bob, `ticks` steps into the wait.
pub fn bob(ticks: u32) -> f32 {
    let phase = (ticks % BOB_STEPS) as f32 / BOB_STEPS as f32;
    START_Y + BOB_HEIGHT * (phase * std::f32::consts::TAU).sin()
}

/// The seeded gap centres of a run.
#[derive(Clone, Debug)]
pub struct Course {
    rng: fastrand::Rng,
    last: f32,
}

impl Course {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: fastrand::Rng::with_seed(seed),
            last: START_Y,
        }
    }

    /// The centre of the next gap of height `gap`: the last one plus a
    /// shift of at most [`MAX_SHIFT`], kept inside [`gap_bounds`].
    /// Clamping only moves it towards the band, which the last centre is
    /// inside (or within half a step of [`GAP_STEP`]), so the shift stays
    /// at most [`MAX_SHIFT`].
    pub fn next(&mut self, gap: f32) -> f32 {
        let (low, high) = gap_bounds(gap);
        let shift = (self.rng.f32() * 2.0 - 1.0) * MAX_SHIFT;
        self.last = (self.last + shift).clamp(low, high);
        self.last
    }
}

/// A stone column from the ceiling to the ground, with a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// The left edge.
    pub x: f32,
    /// The gap's centre and height.
    pub gap_y: f32,
    pub gap: f32,
    /// Whether it has scored.
    pub passed: bool,
}

impl Column {
    /// The bottom of the upper part (the gap's top edge).
    pub fn gap_top(&self) -> f32 {
        self.gap_y - self.gap / 2.0
    }

    /// The top of the lower part (the gap's bottom edge).
    pub fn gap_bottom(&self) -> f32 {
        self.gap_y + self.gap / 2.0
    }

    /// Whether a circle at `(x, y)` with `radius` touches the stone.
    pub fn touches(&self, x: f32, y: f32, radius: f32) -> bool {
        let near_x = x.clamp(self.x, self.x + COLUMN_WIDTH);
        let dx = x - near_x;
        // The nearest stone point: inside the gap it is the nearer edge.
        let dy = if y < self.gap_top() || y > self.gap_bottom() {
            0.0
        } else {
            (y - self.gap_top()).min(self.gap_bottom() - y)
        };
        dx * dx + dy * dy < radius * radius
    }
}

/// The bat: its height and vertical speed (it does not move sideways).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flyer {
    pub y: f32,
    pub vy: f32,
}

impl Flyer {
    /// One flap: straight to the full upward speed.
    pub fn flap(&mut self) {
        self.vy = -FLAP_SPEED;
    }

    /// One step of gravity: the speed grows, capped at [`MAX_FALL`]; the
    /// distance to move this step.
    pub fn fall(&mut self) -> f32 {
        self.vy = (self.vy + GRAVITY).min(MAX_FALL);
        self.vy
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Bobbing in place until the first flap.
    Ready,
    Flying,
    /// Hit a column or the ceiling: dropping to the ground.
    Falling,
    /// On the ground; steps left before the run is over.
    Down(u32),
    Over,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// A column passed: a point.
    Point,
    /// The bat hit something; the run is ending.
    Hit,
    Over,
}

/// Things worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Flap,
    Point,
    Hit,
}

/// One run: the bat, the columns, the score.
#[derive(Clone, Debug)]
pub struct Run {
    pub seed: u64,
    pub flyer: Flyer,
    /// Left to right.
    pub columns: Vec<Column>,
    pub score: u32,
    pub state: State,
    /// How far the ground has scrolled, px.
    pub scroll: f32,
    /// Steps since the last flap, for the wings.
    pub since_flap: u32,
    /// Steps of bobbing so far.
    ticks: u32,
    course: Course,
    sounds: Vec<Sound>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        let mut course = Course::new(seed);
        let gap = gap(0);
        let first = Column {
            x: FIRST_COLUMN_X,
            gap_y: course.next(gap),
            gap,
            passed: false,
        };
        Self {
            seed,
            flyer: Flyer {
                y: START_Y,
                vy: 0.0,
            },
            columns: vec![first],
            score: 0,
            state: State::Ready,
            scroll: 0.0,
            since_flap: u32::MAX,
            ticks: 0,
            course,
            sounds: Vec::new(),
        }
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Flap: the first one starts the flight; once hit, nothing.
    pub fn flap(&mut self) {
        match self.state {
            State::Ready => self.state = State::Flying,
            State::Flying => {}
            _ => return,
        }
        self.flyer.flap();
        self.since_flap = 0;
        self.sounds.push(Sound::Flap);
    }

    /// One 1/60 s step.
    pub fn step(&mut self) -> Event {
        self.since_flap = self.since_flap.saturating_add(1);
        match self.state {
            State::Ready => {
                self.ticks += 1;
                self.flyer.y = bob(self.ticks);
                self.scroll += START_SPEED;
                Event::Nothing
            }
            State::Flying => self.fly(),
            State::Falling => {
                self.flyer.y += self.flyer.fall();
                if self.flyer.y + FLYER_RADIUS >= GROUND {
                    self.land();
                }
                Event::Nothing
            }
            State::Down(steps) if steps > 1 => {
                self.state = State::Down(steps - 1);
                Event::Nothing
            }
            State::Down(_) => {
                self.state = State::Over;
                Event::Over
            }
            State::Over => Event::Nothing,
        }
    }

    fn fly(&mut self) -> Event {
        let speed = speed(self.score);
        self.scroll += speed;
        for column in &mut self.columns {
            column.x -= speed;
        }
        self.columns.retain(|c| c.x + COLUMN_WIDTH > 0.0);
        self.add_columns();

        let dy = self.flyer.fall();
        let substeps = (dy.abs() / MAX_SUBSTEP).ceil().max(1.0);
        for _ in 0..substeps as u32 {
            self.flyer.y += dy / substeps;
            if self.flyer.y + FLYER_RADIUS >= GROUND {
                self.land();
                self.sounds.push(Sound::Hit);
                return Event::Hit;
            }
            if self.flyer.y - FLYER_RADIUS <= CEILING || self.hits_column() {
                self.state = State::Falling;
                self.flyer.vy = self.flyer.vy.max(0.0);
                self.sounds.push(Sound::Hit);
                return Event::Hit;
            }
        }

        let mut event = Event::Nothing;
        for column in &mut self.columns {
            if !column.passed && column.x + COLUMN_WIDTH < FLYER_X {
                column.passed = true;
                self.score += 1;
                self.sounds.push(Sound::Point);
                event = Event::Point;
            }
        }
        event
    }

    /// New columns off the right edge, [`SPACING`] apart, with the gap for
    /// the current score.
    fn add_columns(&mut self) {
        let mut last = self.columns.last().map_or(FIRST_COLUMN_X, |c| c.x);
        while last < WIDTH + COLUMN_WIDTH {
            last += SPACING;
            let gap = gap(self.score);
            self.columns.push(Column {
                x: last,
                gap_y: self.course.next(gap),
                gap,
                passed: false,
            });
        }
    }

    /// Whether the bat touches any column.
    pub fn hits_column(&self) -> bool {
        self.columns
            .iter()
            .any(|c| c.touches(FLYER_X, self.flyer.y, FLYER_RADIUS))
    }

    /// The column the bat is in or flying towards: the first whose right
    /// edge the bat's back has not cleared.
    pub fn next_column(&self) -> Option<&Column> {
        self.columns
            .iter()
            .find(|c| c.x + COLUMN_WIDTH > FLYER_X - FLYER_RADIUS)
    }

    /// The bat on the ground, still, for [`DOWN_STEPS`].
    fn land(&mut self) {
        self.flyer.y = GROUND - FLYER_RADIUS;
        self.flyer.vy = 0.0;
        self.state = State::Down(DOWN_STEPS);
    }
}

/// The fastest a player is assumed to tap: one flap every this many steps
/// (7.5 a second). Every reachability proof in the tests holds at this
/// pace, and [`autopilot`] never taps faster.
pub const FLAP_PACE: u32 = 8;

/// Whether a player who taps at most every [`FLAP_PACE`] steps flaps now:
/// it aims a little under the centre of the gap ahead (a flap rises 26 px,
/// so it swings around the centre), leaning towards the gap after it, and
/// flaps whenever it sinks below that. On the ready screen it flaps to
/// start; once hit, never. The attract demo plays with it, and the tests
/// prove it passes every gap at the start and at the hardest.
pub fn autopilot(run: &Run) -> bool {
    match run.state {
        State::Ready => return true,
        State::Flying => {}
        _ => return false,
    }
    let Some(column) = run.next_column() else {
        return false;
    };
    let after = run
        .columns
        .iter()
        .find(|c| c.x > column.x)
        .map_or(column.gap_y, |c| c.gap_y);
    let lean = (after - column.gap_y) / MAX_SHIFT * column.gap / 5.0;
    let target = column.gap_y + column.gap / 6.0 + lean;
    run.since_flap >= FLAP_PACE && run.flyer.y > target
}

#[cfg(test)]
mod tests;
