//! The road, made ahead from a seed one [`SEG`] px segment at a time: a
//! centre that drifts smoothly (bends), a half width that eases between
//! [`MIN_HALF`] and [`MAX_HALF`], islands that split it on wide stretches
//! and straight bridges. Every limit is per segment, so the road is
//! continuous and its bends are gentle enough to follow at top speed.

use crate::{CAR_W, WIDTH, stage_at};

/// Length of a road segment along `s`, px.
pub const SEG: f32 = 8.0;
/// Narrowest and widest half width of the asphalt.
pub const MIN_HALF: f32 = 40.0;
pub const MAX_HALF: f32 = 72.0;
/// The half width at the start line.
pub const START_HALF: f32 = 56.0;
/// The asphalt stays this far inside the field's sides.
pub const MARGIN: f32 = 24.0;
/// Grass (or sand) between the asphalt and the barrier.
pub const VERGE: f32 = 12.0;
/// Most the half width changes in a segment.
pub const WIDEN: f32 = 0.5;
/// Most the centre moves in a segment (a slope of 0.25).
pub const MAX_DRIFT: f32 = 2.0;
/// Most the centre's drift changes in a segment: how sharp a bend gets.
pub const DRIFT_ACCEL: f32 = 0.1;
/// An island's half width, fully open.
pub const ISLAND_HALF: f32 = 16.0;
/// Grass round an island's barrier core.
pub const ISLAND_VERGE: f32 = 4.0;
/// Most an island's half width changes in a segment.
pub const ISLAND_GROW: f32 = 0.5;
/// Islands open only on a road at least this wide (half width): each side
/// keeps room for two lanes.
pub const ISLAND_ROAD_HALF: f32 = 66.0;
/// The road starts straight for this many segments (the start line).
pub const START_SEGS: u32 = 48;
/// Gap between a lane car's side and the asphalt edge, px.
const LANE_PAD: f32 = 1.0;
/// Segments a bridge waits at most for the road to settle straight.
const SETTLE_LIMIT: u32 = 120;
/// Bends stop this far from the narrowest the centre may go, so their
/// small overshoot never meets [`MARGIN`].
const BEND_ROOM: f32 = 8.0;

/// The road at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Middle of the road, field `x`.
    pub centre: f32,
    /// Half the asphalt's width.
    pub half: f32,
    /// Half width of the island in the middle (0 for none).
    pub island: f32,
    /// A bridge: railings at the asphalt's edge, no verge.
    pub bridge: bool,
}

/// What is under a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Asphalt,
    /// Grass or sand: slow.
    Verge,
    /// Fence, trees, rocks, railings: a crash.
    Barrier,
}

impl Segment {
    /// The verge's width here.
    pub fn verge(&self) -> f32 {
        if self.bridge { 0.0 } else { VERGE }
    }

    /// Where the barriers start, left and right.
    pub fn barriers(&self) -> (f32, f32) {
        let edge = self.half + self.verge();
        (self.centre - edge, self.centre + edge)
    }

    /// Half width of the island's barrier core (0 for none).
    pub fn core(&self) -> f32 {
        (self.island - ISLAND_VERGE).max(0.0)
    }

    pub fn surface(&self, x: f32) -> Surface {
        let off = (x - self.centre).abs();
        if off > self.half + self.verge() || off < self.core() {
            Surface::Barrier
        } else if off > self.half || off < self.island {
            Surface::Verge
        } else {
            Surface::Asphalt
        }
    }

    /// Whether the span `x0..x1` touches a barrier.
    pub fn hits_barrier(&self, x0: f32, x1: f32) -> bool {
        let (left, right) = self.barriers();
        let core = self.core();
        x0 < left
            || x1 > right
            || (core > 0.0 && x0 < self.centre + core && x1 > self.centre - core)
    }

    /// The `x` of a car's centre at lane position `u` (-1 the left edge,
    /// 1 the right edge, negative left of the island): the drivable part
    /// of each side, mapped so a car there is always on the asphalt.
    pub fn lane_x(&self, u: f32) -> f32 {
        let outer = self.half - CAR_W / 2.0 - LANE_PAD;
        // Grows with the island so lanes slide aside smoothly as it opens.
        let inner = self.island * (1.0 + (CAR_W / 2.0 + LANE_PAD) / ISLAND_HALF);
        self.centre + u.signum() * (inner + u.abs() * (outer - inner))
    }

    fn lerp(&self, next: &Segment, t: f32) -> Segment {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Segment {
            centre: mix(self.centre, next.centre),
            half: mix(self.half, next.half),
            island: mix(self.island, next.island),
            bridge: self.bridge,
        }
    }
}

/// What the road is doing for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    /// Bends and width changes towards the targets.
    Open,
    /// Widening for an island, which opens, holds, then closes.
    Split {
        opened: bool,
    },
    /// Straightening before a bridge, for at most [`SETTLE_LIMIT`].
    Settle,
    Bridge,
}

/// Makes segments one by one.
#[derive(Clone, Debug)]
struct Builder {
    rng: fastrand::Rng,
    centre: f32,
    drift: f32,
    half: f32,
    island: f32,
    section: Section,
    /// Segments left in this section (or this phase of it).
    left: u32,
    target_centre: f32,
    target_half: f32,
    target_island: f32,
}

impl Builder {
    fn new(seed: u64) -> Self {
        Self {
            rng: fastrand::Rng::with_seed(seed),
            centre: WIDTH / 2.0,
            drift: 0.0,
            half: START_HALF,
            island: 0.0,
            section: Section::Open,
            left: START_SEGS,
            target_centre: WIDTH / 2.0,
            target_half: START_HALF,
            target_island: 0.0,
        }
    }

    /// The centres a road `half` wide may aim at.
    fn centre_range(half: f32) -> (f32, f32) {
        (MARGIN + half + BEND_ROOM, WIDTH - MARGIN - half - BEND_ROOM)
    }

    /// A bend: a new centre for a road as wide as the wider of now and
    /// the target.
    fn aim_centre(&mut self, swing: f32) {
        let (lo, hi) = Self::centre_range(self.half.max(self.target_half));
        let from = self.centre.clamp(lo, hi);
        let reach = (hi - lo) * swing;
        let target = from + (self.rng.f32() * 2.0 - 1.0) * reach;
        self.target_centre = target.clamp(lo, hi);
    }

    /// Pick what comes next, the road at stage `stage`.
    fn next_section(&mut self, stage: u32) {
        let hard = difficulty(stage);
        let roll = self.rng.f32();
        let can_split = self.island == 0.0;
        if roll < 0.12 {
            self.section = Section::Settle;
            self.left = SETTLE_LIMIT;
            self.target_centre = self.centre;
            self.target_half = self.half.clamp(48.0, 64.0);
            self.target_island = 0.0;
        } else if roll < 0.26 && can_split {
            self.section = Section::Split { opened: false };
            self.target_half = ISLAND_ROAD_HALF + 2.0;
            self.target_island = 0.0;
            self.aim_centre(0.3);
            self.left = 400;
        } else {
            self.section = Section::Open;
            // Later stages: narrower roads, sharper and shorter bends.
            let narrow = self.rng.f32() * (1.0 - 0.5 * hard);
            self.target_half = MIN_HALF + (MAX_HALF - MIN_HALF) * narrow;
            self.target_island = 0.0;
            self.aim_centre(0.5 + 0.5 * hard);
            let longest = 60.0 - 30.0 * hard;
            self.left = (16.0 + self.rng.f32() * longest) as u32;
        }
    }

    /// Advance the section's phases; called once a segment.
    fn plan(&mut self, stage: u32) {
        self.left = self.left.saturating_sub(1);
        match self.section {
            Section::Open | Section::Bridge => {
                if self.left == 0 {
                    self.next_section(stage);
                }
            }
            Section::Split { opened: false } => {
                if self.half >= ISLAND_ROAD_HALF {
                    self.target_island = ISLAND_HALF;
                }
                if self.island >= ISLAND_HALF {
                    self.section = Section::Split { opened: true };
                    self.left = 40 + self.rng.u32(..48);
                } else if self.left == 0 {
                    self.target_island = 0.0;
                    self.section = Section::Split { opened: true };
                }
            }
            Section::Split { opened: true } => {
                if self.left == 0 {
                    self.target_island = 0.0;
                    if self.island == 0.0 {
                        self.next_section(stage);
                    }
                } else if self.left.is_multiple_of(24) {
                    self.aim_centre(0.3);
                }
            }
            Section::Settle => {
                let settled = self.drift.abs() < 1e-3
                    && (self.target_centre - self.centre).abs() < 1e-2
                    && self.half == self.target_half
                    && self.island == 0.0;
                if settled {
                    self.section = Section::Bridge;
                    self.drift = 0.0;
                    self.target_centre = self.centre;
                    self.left = 20 + self.rng.u32(..17);
                } else if self.left == 0 {
                    self.next_section(stage);
                }
            }
        }
    }

    /// The next segment, `index` segments from the start.
    fn next(&mut self, index: u64) -> Segment {
        let stage = stage_at(index as f32 * SEG);
        self.plan(stage);
        let bridge = self.section == Section::Bridge;

        // The island first: it opens only on a wide road.
        let step = (self.target_island - self.island).clamp(-ISLAND_GROW, ISLAND_GROW);
        if step < 0.0 || self.half >= ISLAND_ROAD_HALF {
            self.island += step;
        }
        // The width, never past the field's margins nor under an island's
        // minimum.
        let mut half = self.half + (self.target_half - self.half).clamp(-WIDEN, WIDEN);
        if self.island > 0.0 {
            half = half.max(ISLAND_ROAD_HALF.min(self.half));
        }
        let room = (self.centre - MARGIN).min(WIDTH - MARGIN - self.centre);
        self.half = half
            .min(room.max(self.half - WIDEN))
            .clamp(MIN_HALF, MAX_HALF);
        // The centre eases towards its target: the drift may change by
        // DRIFT_ACCEL a segment and slows in time not to overshoot.
        if !bridge {
            let error = self.target_centre - self.centre;
            let braking = (2.0 * DRIFT_ACCEL * error.abs()).sqrt() * 0.9;
            let want = error.signum() * MAX_DRIFT.min(braking).min(error.abs());
            self.drift += (want - self.drift).clamp(-DRIFT_ACCEL, DRIFT_ACCEL);
            self.centre += self.drift;
        }
        Segment {
            centre: self.centre,
            half: self.half,
            island: self.island,
            bridge,
        }
    }
}

/// How far up the difficulty ramp stage `stage` is, 0 to 1.
pub fn difficulty(stage: u32) -> f32 {
    (stage.saturating_sub(1) as f32 / (crate::HARDEST_STAGE - 1) as f32).min(1.0)
}

/// The road from the start, made as far as it is needed and dropped
/// behind the car.
#[derive(Clone, Debug)]
pub struct Road {
    segments: std::collections::VecDeque<Segment>,
    /// Index (from the start) of `segments[0]`.
    first: u64,
    builder: Builder,
}

impl Road {
    pub fn new(seed: u64) -> Self {
        let mut road = Self {
            segments: Default::default(),
            first: 0,
            builder: Builder::new(seed),
        };
        road.extend_to(0.0);
        road
    }

    /// Segment `index` from the start (made if needed, the first kept one
    /// for anything dropped).
    fn segment(&self, index: u64) -> Segment {
        let i = index.saturating_sub(self.first) as usize;
        self.segments[i.min(self.segments.len() - 1)]
    }

    /// The road at `s` (before the start, as at the start).
    pub fn at(&self, s: f32) -> Segment {
        let s = s.max(0.0) / SEG;
        let index = s.floor() as u64;
        let a = self.segment(index);
        let b = self.segment(index + 1);
        a.lerp(&b, s - index as f32)
    }

    /// Make the road up to `s`.
    pub fn extend_to(&mut self, s: f32) {
        let last = (s.max(0.0) / SEG).ceil() as u64 + 1;
        while self.first + (self.segments.len() as u64) <= last {
            let index = self.first + self.segments.len() as u64;
            let segment = self.builder.next(index);
            self.segments.push_back(segment);
        }
    }

    /// Drop the segments wholly before `s`.
    pub fn prune(&mut self, s: f32) {
        let keep = (s.max(0.0) / SEG).floor() as u64;
        while self.first < keep && self.segments.len() > 2 {
            self.segments.pop_front();
            self.first += 1;
        }
    }

    /// Every segment kept, with its `s`.
    pub fn segments(&self) -> impl Iterator<Item = (f32, Segment)> + '_ {
        let first = self.first;
        self.segments
            .iter()
            .enumerate()
            .map(move |(i, seg)| ((first + i as u64) as f32 * SEG, *seg))
    }
}
