//! Dive rules with no engine code: each stage, enemies fly in along curved
//! paths in groups and settle into a formation at the top that sways from
//! side to side. From there they peel off alone or in small groups and dive
//! at the ship along swooping curves, firing, then loop back to their slot
//! or leave off the bottom and come back in from the top. Beetle
//! commanders take two hits and dive with wasp escorts. Clearing a stage
//! brings the next, with more and faster divers up to fixed caps; every
//! fourth stage is a bonus stage whose enemies fly past without firing.
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, and enemies and the ship are placed by their centre.

mod autopilot;
pub use autopilot::{
    AIM_TOLERANCE, BULLET_CLEAR, BULLET_LOOKAHEAD, DIVER_ABOVE, DIVER_CLEAR, autopilot,
};

use fastrand::Rng;
use std::f32::consts::TAU;

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 400.0;
/// Sprites are made of square pixels this big.
pub const PX: f32 = 2.0;
/// Enemies and the ship are 8 x 8 sprite pixels.
pub const SIZE: f32 = 16.0;
pub const HALF: f32 = SIZE / 2.0;
/// Paths keep enemy centres at least this far from the side walls.
pub const EDGE: f32 = 12.0;
/// Enemies come in from this line just above the field ...
pub const ABOVE: f32 = -SIZE;
/// ... and divers that leave go off below this one.
pub const BELOW: f32 = HEIGHT + SIZE;

/// Formation slots: columns across, rows down.
pub const COLUMNS: usize = 10;
pub const ROWS: usize = 4;
/// Centre to centre of neighbouring columns and rows.
pub const COLUMN_GAP: f32 = 24.0;
pub const ROW_GAP: f32 = 22.0;
/// The centre of column 0 and of row 0 before any sway.
pub const FORMATION_LEFT: f32 = 52.0;
pub const FORMATION_TOP: f32 = 48.0;
/// The formation sways this far either way ...
pub const SWAY: f32 = 20.0;
/// ... once there and back in this many steps (4 s).
pub const SWAY_STEPS: u32 = 240;

/// The ship's centre line.
pub const SHIP_Y: f32 = 364.0;
/// Held left or right: 180 px a second, the field in under 2 s.
pub const SHIP_SPEED: f32 = 3.0;
/// The ship's hit box is smaller than its sprite, to be fair.
pub const SHIP_HIT: f32 = 12.0;
pub const SHOT_W: f32 = 2.0;
pub const SHOT_H: f32 = 8.0;
/// From the ship to the formation in about 32 steps.
pub const SHOT_SPEED: f32 = 8.0;
/// Shots on screen at once.
pub const MAX_SHOTS: usize = 2;
/// Steps between two shots; a held fire key refires as soon as a shot
/// lands.
pub const FIRE_COOLDOWN: u32 = 8;
pub const BULLET_W: f32 = 2.0;
pub const BULLET_H: f32 = 6.0;
/// Enemy bullets lean towards the ship by at most this much a step.
pub const BULLET_DX_MAX: f32 = 1.0;
/// Enemy bullets in the air at once.
pub const MAX_BULLETS: usize = 6;
/// Divers fire only while at least this far above the ship.
pub const FIRE_ABOVE_SHIP: f32 = 90.0;

/// Entering and settling enemies fly this fast.
pub const ENTRY_SPEED: f32 = 3.0;
/// Bonus stage enemies fly this fast.
pub const BONUS_SPEED: f32 = 3.2;
/// A new stage waits this many steps (under its banner) before the
/// first enemies come in.
pub const STAGE_HOLD: u32 = 90;
/// Steps between the waves of a stage's entry ...
pub const WAVE_GAP: u32 = 110;
/// ... and between enemies in one line of a wave.
pub const ENTRY_SPACING: u32 = 10;
/// Enemies per line; each wave is a line from the left and its mirror.
pub const LINE: usize = 4;
/// A cleared stage waits this many steps before the next.
pub const CLEAR_STEPS: u32 = 90;
/// After a hit a new ship comes in this many steps later.
pub const RESPAWN_STEPS: u32 = 120;
pub const START_LIVES: u32 = 3;
/// The first extra ship comes at this score ...
pub const EXTRA_LIFE_FIRST: u32 = 10_000;
/// ... and another every this many points after it.
pub const EXTRA_LIFE_EVERY: u32 = 30_000;

/// Every fourth stage is a bonus stage.
pub const BONUS_EVERY: u32 = 4;
/// Waves in a bonus stage, each a line from the left and its mirror.
pub const BONUS_WAVES: usize = 5;
pub const BONUS_ENEMIES: u32 = (BONUS_WAVES * LINE * 2) as u32;
/// Steps between the waves of a bonus stage.
pub const BONUS_WAVE_GAP: u32 = 100;
/// Points for each bonus enemy hit, and more for all of them.
pub const BONUS_HIT: u32 = 100;
pub const BONUS_ALL: u32 = 5_000;

/// One dive in this many is led by a commander (while one is in the
/// formation) ...
pub const COMMANDER_ONE_IN: u32 = 3;
/// ... with up to this many wasp escorts from the row under it, at most
/// `ESCORT_COLUMNS` columns away.
pub const MAX_ESCORTS: usize = 2;
pub const ESCORT_COLUMNS: usize = 2;
/// One dive in this many leaves off the bottom instead of looping back.
pub const EXIT_ONE_IN: u32 = 3;
/// Divers aim this far either side of the ship, at random.
pub const AIM_SPREAD: f32 = 40.0;
/// Dives aim between these columns so their loops stay on the field.
pub const AIM_MIN: f32 = 48.0;
pub const AIM_MAX: f32 = WIDTH - AIM_MIN;

/// Dive speed in the first stage, the rise per stage and the cap.
pub const DIVE_SPEED_START: f32 = 2.2;
pub const DIVE_SPEED_PER_STAGE: f32 = 0.15;
pub const DIVE_SPEED_MAX: f32 = 3.4;
/// Enemies diving at once: this many in the first stage, one more every
/// two stages, up to the cap.
pub const DIVERS_START: u32 = 2;
pub const DIVERS_MAX: u32 = 6;
/// Steps between dives in the first stage (plus up to half again at
/// random), fewer each stage, down to the floor.
pub const DIVE_GAP_START: u32 = 90;
pub const DIVE_GAP_PER_STAGE: u32 = 8;
pub const DIVE_GAP_FLOOR: u32 = 30;
/// Bullet speed in the first stage, the rise per stage and the cap.
pub const BULLET_SPEED_START: f32 = 2.6;
pub const BULLET_SPEED_PER_STAGE: f32 = 0.1;
pub const BULLET_SPEED_MAX: f32 = 3.6;
/// Shots a diver fires: one, one more every three stages, up to the cap.
pub const DIVER_SHOTS_MAX: u32 = 3;

/// The sharpest turn any path makes in one step at the fastest flight
/// speed, in radians (tests hold every path to it).
pub const MAX_TURN: f32 = 0.3;
/// A burst shows where something was hit this many steps.
pub const POP_STEPS: u32 = 18;
/// Curve samples per path segment.
const SAMPLES: usize = 24;

type Point = (f32, f32);

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn scale(a: Point, k: f32) -> Point {
    (a.0 * k, a.1 * k)
}

fn distance(a: Point, b: Point) -> f32 {
    let (dx, dy) = sub(b, a);
    dx.hypot(dy)
}

/// Where a cubic Bezier curve is at `t` (0 to 1).
fn bezier_at(c: [Point; 4], t: f32) -> Point {
    let u = 1.0 - t;
    let terms = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    c.iter()
        .zip(terms)
        .fold((0.0, 0.0), |sum, (&p, k)| add(sum, scale(p, k)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl FRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// A `size` square around `(x, y)`.
    pub fn around((x, y): Point, size: f32) -> Self {
        Self::new(x - size / 2.0, y - size / 2.0, size, size)
    }

    pub fn overlaps(&self, other: &FRect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// A flight path: a polyline sampled from smooth curves, walked by
/// distance so an enemy on it moves evenly.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    points: Vec<Point>,
    /// The distance along the path to each point.
    ends: Vec<f32>,
}

impl Path {
    pub fn polyline(points: Vec<Point>) -> Self {
        let mut total = 0.0;
        let ends = points
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                if i > 0 {
                    total += distance(points[i - 1], p);
                }
                total
            })
            .collect();
        Self { points, ends }
    }

    /// One cubic Bezier curve.
    pub fn bezier(c: [Point; 4]) -> Self {
        Self::polyline(sample(c).collect())
    }

    /// A smooth curve through every waypoint (Catmull-Rom), leaving the
    /// first towards the second and arriving at the last from the one
    /// before.
    pub fn through(waypoints: &[Point]) -> Self {
        let n = waypoints.len();
        assert!(n >= 2, "a path needs two waypoints");
        let at = |i: isize| -> Point {
            if i < 0 {
                sub(scale(waypoints[0], 2.0), waypoints[1])
            } else if i as usize >= n {
                sub(scale(waypoints[n - 1], 2.0), waypoints[n - 2])
            } else {
                waypoints[i as usize]
            }
        };
        // Centripetal knots (square root of the chord lengths), so uneven
        // waypoint spacing never makes cusps or loops.
        let knot = |a: Point, b: Point| distance(a, b).sqrt().max(1e-3);
        let mut points = vec![waypoints[0]];
        for i in 0..n as isize - 1 {
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let (d0, d1, d2) = (knot(p0, p1), knot(p1, p2), knot(p2, p3));
            let tangent = |a: Point, b: Point, c: Point, da: f32, db: f32| {
                let first = scale(sub(b, a), 1.0 / da);
                let across = scale(sub(c, a), 1.0 / (da + db));
                let second = scale(sub(c, b), 1.0 / db);
                scale(add(sub(first, across), second), d1)
            };
            let m1 = tangent(p0, p1, p2, d0, d1);
            let m2 = tangent(p1, p2, p3, d1, d2);
            let c = [
                p1,
                add(p1, scale(m1, 1.0 / 3.0)),
                sub(p2, scale(m2, 1.0 / 3.0)),
                p2,
            ];
            points.extend(sample(c).skip(1));
        }
        Self::polyline(points)
    }

    /// The same path reflected across the field's middle.
    pub fn mirrored(&self) -> Self {
        Self::polyline(self.points.iter().map(|&(x, y)| (WIDTH - x, y)).collect())
    }

    pub fn length(&self) -> f32 {
        *self.ends.last().expect("a path has points")
    }

    pub fn points(&self) -> &[Point] {
        &self.points
    }

    pub fn start(&self) -> Point {
        self.points[0]
    }

    pub fn end(&self) -> Point {
        *self.points.last().expect("a path has points")
    }

    /// The point `dist` along the path (clamped to its ends).
    pub fn at(&self, dist: f32) -> Point {
        let dist = dist.clamp(0.0, self.length());
        let last = self.points.len() - 1;
        if last == 0 {
            return self.points[0];
        }
        let i = self.ends.partition_point(|&e| e < dist).clamp(1, last);
        let (a, b) = (self.ends[i - 1], self.ends[i]);
        let t = if b > a { (dist - a) / (b - a) } else { 1.0 };
        add(
            self.points[i - 1],
            scale(sub(self.points[i], self.points[i - 1]), t),
        )
    }

    /// The unit direction the path ends in.
    pub fn end_heading(&self) -> Point {
        let n = self.points.len();
        let d = sub(self.points[n - 1], self.points[n.saturating_sub(2)]);
        let len = d.0.hypot(d.1);
        if len > 0.0 {
            scale(d, 1.0 / len)
        } else {
            (0.0, 1.0)
        }
    }
}

/// `SAMPLES + 1` points along a Bezier curve, both ends included.
fn sample(c: [Point; 4]) -> impl Iterator<Item = Point> {
    (0..=SAMPLES).map(move |i| bezier_at(c, i as f32 / SAMPLES as f32))
}

/// The four entry shapes for the left line of a wave (the right line
/// flies their mirror): a hook, a swing, a wide sweep and a corkscrew.
pub const ENTRY_PATHS: [&[Point]; 4] = [
    &[
        (90.0, ABOVE),
        (90.0, 40.0),
        (110.0, 120.0),
        (160.0, 180.0),
        (210.0, 190.0),
        (230.0, 150.0),
        (200.0, 110.0),
        (150.0, 110.0),
    ],
    &[
        (150.0, ABOVE),
        (130.0, 60.0),
        (70.0, 130.0),
        (50.0, 200.0),
        (90.0, 250.0),
        (150.0, 240.0),
        (170.0, 190.0),
        (140.0, 150.0),
    ],
    &[
        (40.0, ABOVE),
        (40.0, 90.0),
        (70.0, 190.0),
        (130.0, 240.0),
        (190.0, 230.0),
        (210.0, 180.0),
        (180.0, 140.0),
    ],
    &[
        (120.0, ABOVE),
        (120.0, 60.0),
        (80.0, 110.0),
        (50.0, 170.0),
        (80.0, 220.0),
        (130.0, 210.0),
        (140.0, 160.0),
        (110.0, 130.0),
    ],
];

/// The bonus stage shapes for the left line (the right flies the
/// mirror): curves that cross the field and leave off the bottom.
pub const BONUS_PATHS: [&[Point]; 3] = [
    &[
        (70.0, ABOVE),
        (70.0, 60.0),
        (110.0, 150.0),
        (200.0, 200.0),
        (260.0, 170.0),
        (250.0, 110.0),
        (190.0, 110.0),
        (150.0, 180.0),
        (130.0, 300.0),
        (120.0, BELOW),
    ],
    &[
        (150.0, ABOVE),
        (140.0, 70.0),
        (80.0, 140.0),
        (50.0, 220.0),
        (90.0, 280.0),
        (160.0, 270.0),
        (210.0, 220.0),
        (250.0, 250.0),
        (260.0, 330.0),
        (250.0, BELOW),
    ],
    &[
        (40.0, ABOVE),
        (40.0, 120.0),
        (80.0, 220.0),
        (150.0, 250.0),
        (200.0, 210.0),
        (190.0, 150.0),
        (140.0, 140.0),
        (110.0, 200.0),
        (90.0, BELOW),
    ],
];

/// The slots `(column, row)` of each wave of a normal stage: the first
/// `LINE` come in from the left, the rest from the right.
pub const WAVES: [[(usize, usize); 2 * LINE]; 4] = [
    [
        (4, 2),
        (3, 2),
        (4, 3),
        (3, 3),
        (5, 2),
        (6, 2),
        (5, 3),
        (6, 3),
    ],
    [
        (4, 0),
        (3, 0),
        (4, 1),
        (3, 1),
        (5, 0),
        (6, 0),
        (5, 1),
        (6, 1),
    ],
    [
        (2, 1),
        (1, 1),
        (2, 2),
        (1, 2),
        (7, 1),
        (8, 1),
        (7, 2),
        (8, 2),
    ],
    [
        (0, 2),
        (2, 3),
        (1, 3),
        (0, 3),
        (9, 2),
        (7, 3),
        (8, 3),
        (9, 3),
    ],
];

/// The kinds of enemy, by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The two bottom rows: glowing moths.
    Moth,
    /// The second row.
    Wasp,
    /// The top row: commanders that take two hits.
    Beetle,
}

impl Kind {
    pub fn for_row(row: usize) -> Kind {
        match row {
            0 => Kind::Beetle,
            1 => Kind::Wasp,
            _ => Kind::Moth,
        }
    }

    /// What one is worth, more while diving.
    pub fn points(self, diving: bool) -> u32 {
        match (self, diving) {
            (Kind::Moth, false) => 50,
            (Kind::Moth, true) => 100,
            (Kind::Wasp, false) => 80,
            (Kind::Wasp, true) => 160,
            (Kind::Beetle, false) => 150,
            (Kind::Beetle, true) => 400,
        }
    }

    /// Hits it takes to bring one down.
    pub fn toughness(self) -> u32 {
        match self {
            Kind::Beetle => 2,
            _ => 1,
        }
    }
}

/// A slot's centre before the sway.
pub fn slot(column: usize, row: usize) -> Point {
    (
        FORMATION_LEFT + column as f32 * COLUMN_GAP,
        FORMATION_TOP + row as f32 * ROW_GAP,
    )
}

/// What a flight is for, and so what comes after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// Coming in at the start of a stage; a settle follows.
    Entry,
    /// From the end of the entry to the slot.
    Settle,
    /// At the ship; `exit` leaves off the bottom, otherwise it loops back.
    Dive { exit: bool },
    /// From the end of a dive (or the top of the field) to the slot.
    Return,
    /// Across the field in a bonus stage, and away.
    Bonus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub path: Path,
    /// How far along the path.
    pub dist: f32,
    pub speed: f32,
    pub leg: Leg,
    /// Distances along the path where it fires, nearest first.
    fire_at: Vec<f32>,
}

impl Flight {
    pub fn new(path: Path, speed: f32, leg: Leg) -> Self {
        Self {
            path,
            dist: 0.0,
            speed,
            leg,
            fire_at: Vec::new(),
        }
    }

    /// Settling and returning flights blend the sway in, so they land on
    /// the moving slot.
    fn homing(&self) -> bool {
        matches!(self.leg, Leg::Settle | Leg::Return)
    }

    fn pos(&self, sway: f32) -> Point {
        let (x, y) = self.path.at(self.dist);
        if self.homing() {
            let blend = (self.dist / self.path.length().max(1.0)).min(1.0);
            (x + sway * blend, y)
        } else {
            (x, y)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// Off the field until its turn to fly in.
    Waiting {
        delay: u32,
        flight: Flight,
    },
    Flying(Flight),
    /// In its slot, swaying with the others.
    Formation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub kind: Kind,
    pub column: usize,
    pub row: usize,
    /// Hits taken so far.
    pub hits: u32,
    /// The centre.
    pub pos: Point,
    pub state: State,
}

impl Enemy {
    /// On the field (not waiting to come in).
    pub fn present(&self) -> bool {
        !matches!(self.state, State::Waiting { .. })
    }

    pub fn leg(&self) -> Option<Leg> {
        match &self.state {
            State::Flying(flight) => Some(flight.leg),
            _ => None,
        }
    }

    /// Diving or on its way back from a dive: worth more.
    pub fn diving(&self) -> bool {
        matches!(self.leg(), Some(Leg::Dive { .. } | Leg::Return))
    }

    pub fn rect(&self) -> FRect {
        FRect::around(self.pos, SIZE)
    }
}

/// The path of a dive from `start` at the ship's column `target`:
/// a peel up and out towards `peel` (+1 right, -1 left), a swoop down
/// across the field, past the ship, then off the bottom if `exit`, or a
/// loop up towards `swing` to come back.
pub fn dive_path(start: Point, target: f32, peel: f32, swing: f32, exit: bool) -> Path {
    let (sx, sy) = start;
    let t = target.clamp(AIM_MIN, AIM_MAX);
    let mut waypoints = vec![
        start,
        (sx + peel * 14.0, sy - 22.0),
        (sx + peel * 38.0, sy - 30.0),
        (sx + peel * 60.0, sy - 10.0),
        ((sx + peel * 60.0 + t) / 2.0, 200.0),
        (t - swing * 30.0, 290.0),
        (t, 345.0),
    ];
    if exit {
        waypoints.push((t + swing * 24.0, BELOW));
    } else {
        waypoints.extend([
            (t + swing * 46.0, 338.0),
            (t + swing * 62.0, 280.0),
            (t + swing * 48.0, 215.0),
        ]);
    }
    Path::through(&waypoints)
}

/// Which way a dive from `start` at column `target` peels off (towards
/// the middle) and loops back after passing the ship (towards the
/// middle again), each +1 for right and -1 for left.
pub fn dive_sides(start: Point, target: f32) -> (f32, f32) {
    let toward_middle = |x: f32| if x < WIDTH / 2.0 { 1.0 } else { -1.0 };
    (
        toward_middle(start.0),
        toward_middle(target.clamp(AIM_MIN, AIM_MAX)),
    )
}

/// A curve from `from`, leaving along `heading`, to the slot centre `to`,
/// arriving from above. Its middle control points are kept on the field,
/// so the whole curve is.
pub fn home_path(from: Point, heading: Point, to: Point) -> Path {
    let d = distance(from, to);
    let reach = (d * 0.5).clamp(24.0, 90.0);
    let (x, y) = add(from, scale(heading, reach));
    let out = (x.clamp(EDGE, WIDTH - EDGE), y.clamp(ABOVE, SHIP_Y - 60.0));
    let over = (to.0, to.1 - (d * 0.3).clamp(12.0, 60.0));
    Path::bezier([from, out, over, to])
}

/// Is the stage (counted from 0) a bonus stage?
pub fn is_bonus(stage: u32) -> bool {
    (stage + 1).is_multiple_of(BONUS_EVERY)
}

pub fn dive_speed(stage: u32) -> f32 {
    (DIVE_SPEED_START + DIVE_SPEED_PER_STAGE * stage as f32).min(DIVE_SPEED_MAX)
}

pub fn max_divers(stage: u32) -> usize {
    (DIVERS_START + stage / 2).min(DIVERS_MAX) as usize
}

/// Steps between dives before the random part.
pub fn dive_gap(stage: u32) -> u32 {
    DIVE_GAP_START
        .saturating_sub(DIVE_GAP_PER_STAGE.saturating_mul(stage))
        .max(DIVE_GAP_FLOOR)
}

pub fn bullet_speed(stage: u32) -> f32 {
    (BULLET_SPEED_START + BULLET_SPEED_PER_STAGE * stage as f32).min(BULLET_SPEED_MAX)
}

pub fn diver_shots(stage: u32) -> u32 {
    (1 + stage / 3).min(DIVER_SHOTS_MAX)
}

/// A shot (going up) by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
}

impl Shot {
    pub fn rect(&self) -> FRect {
        FRect::new(self.x, self.y, SHOT_W, SHOT_H)
    }
}

/// An enemy bullet by its top-left corner and its motion per step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Bullet {
    pub fn rect(&self) -> FRect {
        FRect::new(self.x, self.y, BULLET_W, BULLET_H)
    }
}

/// A burst where something was hit, shown for `POP_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub steps: u32,
    /// Big scores show their points.
    pub points: Option<u32>,
}

/// Things to hear, drained by [`Field::take_sounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Shot,
    /// An enemy was shot down.
    EnemyHit,
    /// A commander took its first hit.
    CommanderHit,
    /// The ship was hit.
    ShipHit,
    /// A dive begins.
    Dive,
    /// A new stage comes in (not the first: the game plays its start).
    Stage,
    /// A bonus stage is over.
    Bonus,
    ExtraLife,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The ship was hit; a new one comes after `RESPAWN_STEPS`.
    ShipHit,
    /// Every enemy of a normal stage is down.
    StageCleared,
    /// A bonus stage is over: enemies hit, and whether that was all.
    BonusDone {
        hits: u32,
        perfect: bool,
    },
    /// The next stage begins (`Field::stage` is its number from 0).
    StageStart,
    ExtraLife,
    /// The last ship was hit.
    GameOver,
}

/// What is held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub fire: bool,
    /// A finger's column: the ship flies towards it (the keys are ignored
    /// while it is set).
    pub target: Option<f32>,
}

/// What an enemy's move asks of the field.
enum Moved {
    Stay,
    Fire,
    /// A bonus enemy flew away.
    Gone,
}

#[derive(Clone, Debug)]
pub struct Field {
    rng: Rng,
    /// Stages played so far (the stage shown is `stage + 1`).
    pub stage: u32,
    pub score: u32,
    pub lives: u32,
    /// The score that brings the next ship.
    pub next_extra: u32,
    pub enemies: Vec<Enemy>,
    /// The ship's centre.
    pub ship_x: f32,
    pub shots: Vec<Shot>,
    pub bullets: Vec<Bullet>,
    /// Steps since the stage began, for the sway and the wing beats.
    pub clock: u32,
    /// Steps until the new ship comes in (0 while it is in play).
    pub respawn: u32,
    /// Steps until the next stage, once this one is cleared.
    pub clear: u32,
    /// Bonus stage enemies hit so far.
    pub bonus_hits: u32,
    pub pops: Vec<Pop>,
    dive_timer: u32,
    cooldown: u32,
    sounds: Vec<Sound>,
}

impl Field {
    pub fn new(seed: u64) -> Self {
        let mut field = Self {
            rng: Rng::with_seed(seed),
            stage: 0,
            score: 0,
            lives: START_LIVES,
            next_extra: EXTRA_LIFE_FIRST,
            enemies: Vec::new(),
            ship_x: WIDTH / 2.0,
            shots: Vec::new(),
            bullets: Vec::new(),
            clock: 0,
            respawn: 0,
            clear: 0,
            bonus_hits: 0,
            pops: Vec::new(),
            dive_timer: 0,
            cooldown: 0,
            sounds: Vec::new(),
        };
        field.lay_out();
        field
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// How far the formation is swayed now.
    pub fn sway(&self) -> f32 {
        SWAY * (self.clock as f32 * TAU / SWAY_STEPS as f32).sin()
    }

    pub fn ship(&self) -> FRect {
        FRect::around((self.ship_x, SHIP_Y), SHIP_HIT)
    }

    pub fn bonus(&self) -> bool {
        is_bonus(self.stage)
    }

    /// Enemies diving or coming back from a dive.
    pub fn divers(&self) -> usize {
        self.enemies.iter().filter(|e| e.diving()).count()
    }

    /// The enemies of the current stage, waiting in their lines.
    fn lay_out(&mut self) {
        self.clock = 0;
        self.bonus_hits = 0;
        self.dive_timer = dive_gap(self.stage);
        self.enemies.clear();
        let line = |template: &[Point], right: bool| {
            let path = Path::through(template);
            if right { path.mirrored() } else { path }
        };
        if self.bonus() {
            for wave in 0..BONUS_WAVES {
                let template = BONUS_PATHS[wave % BONUS_PATHS.len()];
                let kind = [Kind::Moth, Kind::Wasp, Kind::Beetle][wave % 3];
                for i in 0..2 * LINE {
                    let path = line(template, i >= LINE);
                    let delay = STAGE_HOLD
                        + wave as u32 * BONUS_WAVE_GAP
                        + (i % LINE) as u32 * ENTRY_SPACING;
                    self.enemies.push(Enemy {
                        kind,
                        column: 0,
                        row: 0,
                        hits: 0,
                        pos: path.start(),
                        state: State::Waiting {
                            delay,
                            flight: Flight::new(path, BONUS_SPEED, Leg::Bonus),
                        },
                    });
                }
            }
            return;
        }
        for (wave, slots) in WAVES.iter().enumerate() {
            let template = ENTRY_PATHS[(wave + self.stage as usize) % ENTRY_PATHS.len()];
            for (i, &(column, row)) in slots.iter().enumerate() {
                let path = line(template, i >= LINE);
                let delay = STAGE_HOLD + wave as u32 * WAVE_GAP + (i % LINE) as u32 * ENTRY_SPACING;
                self.enemies.push(Enemy {
                    kind: Kind::for_row(row),
                    column,
                    row,
                    hits: 0,
                    pos: path.start(),
                    state: State::Waiting {
                        delay,
                        flight: Flight::new(path, ENTRY_SPEED, Leg::Entry),
                    },
                });
            }
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        for pop in &mut self.pops {
            pop.steps -= 1;
        }
        self.pops.retain(|p| p.steps > 0);
        self.clock += 1;
        if self.clear > 0 {
            self.clear -= 1;
            if self.clear == 0 {
                self.stage += 1;
                self.lay_out();
                self.sounds.push(Sound::Stage);
                return Event::StageStart;
            }
        }

        if self.respawn > 0 {
            self.respawn -= 1;
            if self.respawn == 0 {
                self.ship_x = WIDTH / 2.0;
            }
        } else {
            self.move_ship(held);
            self.fire(held.fire);
        }
        self.move_shots();
        self.fly();
        self.shoot_down();
        self.move_bullets();
        let hit = self.ship_hit();
        self.launch_dives();
        let extra = self.check_extra_life();

        if hit {
            return self.lose_ship();
        }
        if self.enemies.is_empty() && self.clear == 0 {
            return self.finish_stage();
        }
        if extra {
            return Event::ExtraLife;
        }
        Event::Nothing
    }

    fn move_ship(&mut self, held: Held) {
        let dx = match (held.target, held.left, held.right) {
            (Some(target), _, _) => (target - self.ship_x).clamp(-SHIP_SPEED, SHIP_SPEED),
            (None, true, false) => -SHIP_SPEED,
            (None, false, true) => SHIP_SPEED,
            _ => 0.0,
        };
        self.ship_x = (self.ship_x + dx).clamp(EDGE, WIDTH - EDGE);
    }

    fn fire(&mut self, fire: bool) {
        self.cooldown = self.cooldown.saturating_sub(1);
        if !fire || self.cooldown > 0 || self.shots.len() >= MAX_SHOTS {
            return;
        }
        self.cooldown = FIRE_COOLDOWN;
        self.shots.push(Shot {
            x: self.ship_x - SHOT_W / 2.0,
            y: SHIP_Y - HALF - SHOT_H,
        });
        self.sounds.push(Sound::Shot);
    }

    fn move_shots(&mut self) {
        for shot in &mut self.shots {
            shot.y -= SHOT_SPEED;
        }
        self.shots.retain(|s| s.y + SHOT_H > 0.0);
    }

    /// Move every enemy one step; divers fire where their dive says.
    fn fly(&mut self) {
        let sway = self.sway();
        let mut fire = Vec::new();
        let mut i = 0;
        while i < self.enemies.len() {
            match advance(&mut self.enemies[i], sway) {
                Moved::Stay => i += 1,
                Moved::Fire => {
                    fire.push(self.enemies[i].pos);
                    i += 1;
                }
                Moved::Gone => {
                    self.enemies.remove(i);
                }
            }
        }
        for from in fire {
            self.enemy_fire(from);
        }
    }

    /// A bullet from `(x, y)` leaning towards the ship, if one may fire.
    fn enemy_fire(&mut self, (x, y): Point) {
        if self.respawn > 0 || self.bullets.len() >= MAX_BULLETS || y > SHIP_Y - FIRE_ABOVE_SHIP {
            return;
        }
        let dy = bullet_speed(self.stage);
        let dx = ((self.ship_x - x) / (SHIP_Y - y) * dy).clamp(-BULLET_DX_MAX, BULLET_DX_MAX);
        self.bullets.push(Bullet {
            x: x - BULLET_W / 2.0,
            y: y + HALF,
            dx,
            dy,
        });
    }

    /// Shots that meet an enemy on the field hit it.
    fn shoot_down(&mut self) {
        let mut s = 0;
        while s < self.shots.len() {
            let rect = self.shots[s].rect();
            let target = self
                .enemies
                .iter()
                .position(|e| e.present() && e.rect().overlaps(&rect));
            match target {
                Some(index) => {
                    self.shots.remove(s);
                    self.hit(index);
                }
                None => s += 1,
            }
        }
    }

    /// The enemy at `index` takes a shot (one is enough in a bonus
    /// stage).
    fn hit(&mut self, index: usize) {
        let enemy = &mut self.enemies[index];
        let bonus = enemy.leg() == Some(Leg::Bonus);
        enemy.hits += 1;
        if !bonus && enemy.hits < enemy.kind.toughness() {
            self.sounds.push(Sound::CommanderHit);
            return;
        }
        let enemy = self.enemies.remove(index);
        let points = if bonus {
            self.bonus_hits += 1;
            BONUS_HIT
        } else {
            enemy.kind.points(enemy.diving())
        };
        self.score += points;
        let show = enemy.diving() && enemy.kind != Kind::Moth;
        self.pop(enemy.pos, show.then_some(points));
        self.sounds.push(Sound::EnemyHit);
    }

    fn move_bullets(&mut self) {
        for bullet in &mut self.bullets {
            bullet.x += bullet.dx;
            bullet.y += bullet.dy;
        }
        self.bullets.retain(|b| b.y < HEIGHT);
    }

    /// Does a bullet or a flying enemy meet the ship? A rammer goes down
    /// too (for its points).
    fn ship_hit(&mut self) -> bool {
        if self.respawn > 0 {
            return false;
        }
        let ship = self.ship();
        if let Some(i) = self.bullets.iter().position(|b| b.rect().overlaps(&ship)) {
            self.bullets.remove(i);
            return true;
        }
        let rammer = self.enemies.iter().position(|e| {
            matches!(e.state, State::Flying(_))
                && e.leg() != Some(Leg::Bonus)
                && e.rect().overlaps(&ship)
        });
        if let Some(i) = rammer {
            let enemy = self.enemies.remove(i);
            self.score += enemy.kind.points(enemy.diving());
            self.pop(enemy.pos, None);
            return true;
        }
        false
    }

    /// Count down to the next dive and send it when due.
    fn launch_dives(&mut self) {
        let entering = self
            .enemies
            .iter()
            .any(|e| matches!(e.leg(), Some(Leg::Entry)) || !e.present());
        if self.respawn > 0 || self.bonus() || entering {
            return;
        }
        self.dive_timer = self.dive_timer.saturating_sub(1);
        if self.dive_timer > 0 {
            return;
        }
        let gap = dive_gap(self.stage);
        self.dive_timer = gap + self.rng.u32(0..=gap / 2);
        if self.divers() >= max_divers(self.stage) {
            return;
        }
        let ready: Vec<usize> = (0..self.enemies.len())
            .filter(|&i| self.enemies[i].state == State::Formation)
            .collect();
        if ready.is_empty() {
            return;
        }
        let commanders: Vec<usize> = ready
            .iter()
            .copied()
            .filter(|&i| self.enemies[i].kind == Kind::Beetle)
            .collect();
        if !commanders.is_empty() && self.rng.u32(0..COMMANDER_ONE_IN) == 0 {
            let lead = commanders[self.rng.usize(0..commanders.len())];
            let column = self.enemies[lead].column;
            let mut escorts: Vec<usize> = ready
                .iter()
                .copied()
                .filter(|&i| {
                    let e = &self.enemies[i];
                    e.kind == Kind::Wasp && e.column.abs_diff(column) <= ESCORT_COLUMNS
                })
                .collect();
            escorts.sort_by_key(|&i| self.enemies[i].column.abs_diff(column));
            escorts.truncate(MAX_ESCORTS);
            self.dive(lead, &escorts);
        } else {
            let lead = ready[self.rng.usize(0..ready.len())];
            self.dive(lead, &[]);
        }
    }

    /// Send the enemy at `lead` diving at the ship, the `escorts` flying
    /// the same shape beside it.
    pub fn dive(&mut self, lead: usize, escorts: &[usize]) {
        let start = self.enemies[lead].pos;
        let spread = (self.rng.f32() * 2.0 - 1.0) * AIM_SPREAD;
        let target = (self.ship_x + spread).clamp(AIM_MIN, AIM_MAX);
        let (peel, swing) = dive_sides(start, target);
        let exit = self.rng.u32(0..EXIT_ONE_IN) == 0;
        let speed = dive_speed(self.stage);
        let shots = diver_shots(self.stage);
        for &index in std::iter::once(&lead).chain(escorts) {
            let from = self.enemies[index].pos;
            let path = dive_path(from, target + from.0 - start.0, peel, swing, exit);
            let mut fire_at: Vec<f32> = (0..shots)
                .map(|_| path.length() * (0.15 + 0.35 * self.rng.f32()))
                .collect();
            fire_at.sort_by(f32::total_cmp);
            let flight = Flight {
                fire_at,
                ..Flight::new(path, speed, Leg::Dive { exit })
            };
            self.enemies[index].state = State::Flying(flight);
        }
        self.sounds.push(Sound::Dive);
    }

    fn check_extra_life(&mut self) -> bool {
        if self.score < self.next_extra {
            return false;
        }
        self.next_extra += EXTRA_LIFE_EVERY;
        self.lives += 1;
        self.sounds.push(Sound::ExtraLife);
        true
    }

    fn lose_ship(&mut self) -> Event {
        self.lives = self.lives.saturating_sub(1);
        self.pop((self.ship_x, SHIP_Y), None);
        self.sounds.push(Sound::ShipHit);
        self.bullets.clear();
        self.shots.clear();
        if self.lives == 0 {
            return Event::GameOver;
        }
        self.respawn = RESPAWN_STEPS;
        Event::ShipHit
    }

    /// Every enemy is down (or, in a bonus stage, gone by): score a bonus
    /// stage and wait for the next.
    fn finish_stage(&mut self) -> Event {
        self.clear = CLEAR_STEPS;
        if !self.bonus() {
            return Event::StageCleared;
        }
        let hits = self.bonus_hits;
        let perfect = hits == BONUS_ENEMIES;
        if perfect {
            self.score += BONUS_ALL;
        }
        self.sounds.push(Sound::Bonus);
        Event::BonusDone { hits, perfect }
    }

    fn pop(&mut self, (x, y): Point, points: Option<u32>) {
        self.pops.push(Pop {
            x,
            y,
            steps: POP_STEPS,
            points,
        });
    }
}

/// Move one enemy one step: wait, sway in its slot, or fly on, starting
/// the next leg (with the step's leftover distance) when a flight ends.
fn advance(enemy: &mut Enemy, sway: f32) -> Moved {
    let home = slot(enemy.column, enemy.row);
    match &mut enemy.state {
        State::Waiting { delay, flight } => {
            if *delay > 0 {
                *delay -= 1;
            } else {
                enemy.pos = flight.path.start();
                let flight = flight.clone();
                enemy.state = State::Flying(flight);
            }
            Moved::Stay
        }
        State::Formation => {
            enemy.pos = (home.0 + sway, home.1);
            Moved::Stay
        }
        State::Flying(flight) => {
            flight.dist += flight.speed;
            enemy.pos = flight.pos(sway);
            let mut moved = Moved::Stay;
            if flight.fire_at.first().is_some_and(|&at| flight.dist >= at) {
                flight.fire_at.remove(0);
                moved = Moved::Fire;
            }
            let over = flight.dist - flight.path.length();
            if over < 0.0 {
                return moved;
            }
            let (end, heading) = (flight.path.end(), flight.path.end_heading());
            let next = match flight.leg {
                Leg::Bonus => return Moved::Gone,
                Leg::Settle | Leg::Return => {
                    enemy.state = State::Formation;
                    enemy.pos = (home.0 + sway, home.1);
                    return moved;
                }
                Leg::Entry => Flight::new(home_path(end, heading, home), ENTRY_SPEED, Leg::Settle),
                Leg::Dive { exit: false } => {
                    Flight::new(home_path(end, heading, home), flight.speed, Leg::Return)
                }
                Leg::Dive { exit: true } => {
                    let top = (home.0, ABOVE);
                    Flight::new(home_path(top, (0.0, 1.0), home), flight.speed, Leg::Return)
                }
            };
            let flight = Flight { dist: over, ..next };
            enemy.pos = flight.pos(sway);
            enemy.state = State::Flying(flight);
            moved
        }
    }
}

#[cfg(test)]
mod tests;
