//! Lander rules with no engine code: a small craft under gravity that
//! turns and fires its engine along its heading, a fuel tank the engine
//! drains, and a jagged ground with flat landing pads, made per level from
//! a seed. Touch a pad slowly and nearly upright to land; touch anything
//! else, or touch down too fast or too tilted, and the craft crashes.
//!
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, `y` growing downwards. Angles are radians, 0 upright and
//! growing clockwise on screen.
//!
//! The craft is a convex hull and the ground a polyline over `x`. The
//! craft moves in substeps of at most [`MAX_SUBSTEP`] px and after each
//! one the overlap test is exact: a hull corner at or under the ground, or
//! a ground corner inside the hull. So it cannot pass through the ground
//! at any speed.

use std::f32::consts::PI;
use std::ops::{Add, AddAssign, Mul, Sub};

pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 270.0;

/// Pull per step squared on level 1: falling from rest, the craft is at
/// 29 px/s after a second and the unsafe 36 px/s after 1.25 s.
pub const GRAVITY: f32 = 0.008;
/// Extra pull for each level after the first.
pub const GRAVITY_STEP: f32 = 0.001;
/// The pull stops growing here (level 7), well under [`THRUST`].
pub const MAX_GRAVITY: f32 = 0.014;
/// The engine's push per step squared: three times level 1's gravity, 1.7
/// times the heaviest.
pub const THRUST: f32 = 0.024;
const _: () = assert!(THRUST > 1.5 * MAX_GRAVITY, "the engine always lifts");
/// Radians turned per step while a turn key is held: a quarter turn in
/// 0.6 s.
pub const ROTATE_SPEED: f32 = 0.045;
/// Speed cap, px per step. A free fall from the top reaches 2.6 at the
/// heaviest gravity; only a dive under power is capped.
pub const MAX_SPEED: f32 = 3.0;
/// The craft moves at most this far between overlap tests.
pub const MAX_SUBSTEP: f32 = 1.0;

/// A full tank: steps of thrust (one unit each), ten seconds of burn.
pub const FUEL: u32 = 600;
/// Under this the low fuel warning sounds (two seconds of burn left).
pub const LOW_FUEL: u32 = 120;
/// Steps between thrust sounds while the engine burns.
pub const THRUST_SOUND_STEPS: u32 = 8;

/// Landing limits: speeds in px per step, tilt in radians. 0.6 and 0.4 px
/// per step are 36 and 24 px/s; 0.2 rad is about 11 degrees.
pub const SAFE_VY: f32 = 0.6;
pub const SAFE_VX: f32 = 0.4;
pub const SAFE_TILT: f32 = 0.2;

/// The craft's corners around its centre when upright, clockwise from the
/// nose: the nose, the right shoulder, the right foot, the left foot and
/// the left shoulder. The feet are the bottom corners.
pub const HULL: [(f32, f32); 5] = [
    (0.0, -7.0),
    (5.0, -2.0),
    (6.0, 6.0),
    (-6.0, 6.0),
    (-5.0, -2.0),
];
/// Indices of the feet in [`HULL`].
pub const FEET: [usize; 2] = [3, 2];
/// How far a ground corner must be inside the hull to count, so the ends
/// of a pad under a foot that has just touched down do not.
const INSET: f32 = 1.5;
/// The craft's centre stays this far from the sides and the top.
pub const SIDE_MARGIN: f32 = 9.0;
pub const CEILING: f32 = 9.0;

/// Where each level starts: high up, near one side, drifting inwards at
/// [`SPAWN_VX`] (faster than [`SAFE_VX`], so it has to be corrected).
pub const SPAWN_Y: f32 = 24.0;
pub const SPAWN_X: f32 = 40.0;
pub const SPAWN_VX: f32 = 0.5;

/// The ground stays between these heights; the craft starts well above it.
pub const GROUND_TOP: f32 = 120.0;
pub const GROUND_BOTTOM: f32 = 262.0;
/// Horizontal distance between ground corners.
pub const MIN_DX: f32 = 8.0;
pub const MAX_DX: f32 = 22.0;
/// Steepest slope (`dy / dx`) of the ground on level 1, the growth per
/// level, and the cap.
pub const ROUGHNESS: f32 = 0.8;
pub const ROUGHNESS_STEP: f32 = 0.2;
pub const MAX_ROUGHNESS: f32 = 2.2;
/// Pads sit one to a slot, the field split in six, at least this far from
/// the slot's edges, so pads never touch.
pub const SLOTS: usize = 6;
pub const SLOT_MARGIN: f32 = 4.0;

/// Points for a landing on level 1 with multiplier 1; times the pad's
/// multiplier and the level.
pub const PAD_POINTS: u32 = 50;
/// Each unit of fuel left on landing is worth `1 / FUEL_PER_POINT`
/// points.
pub const FUEL_PER_POINT: u32 = 2;
/// Craft per game.
pub const START_CRAFT: u32 = 3;
/// Steps the craft rests on the pad, or burns, before the next try.
pub const LANDED_STEPS: u32 = 120;
pub const CRASH_STEPS: u32 = 90;

/// A pad's width and multiplier: the narrower, the more points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadKind {
    pub width: f32,
    pub multiplier: u32,
}

/// Wide, medium and narrow. The feet are 12 px apart, so the narrow pad
/// leaves 5 px either side.
pub const PAD_KINDS: [PadKind; 3] = [
    PadKind {
        width: 48.0,
        multiplier: 1,
    },
    PadKind {
        width: 32.0,
        multiplier: 2,
    },
    PadKind {
        width: 22.0,
        multiplier: 4,
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The z component of the 3D cross product: positive when `other`
    /// turns clockwise from `self` on screen (`y` down).
    pub fn cross(self, other: Vec2) -> f32 {
        self.x * other.y - self.y * other.x
    }

    /// Turned clockwise on screen by `angle` radians.
    pub fn rotated(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        Vec2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }
}

impl From<(f32, f32)> for Vec2 {
    fn from((x, y): (f32, f32)) -> Self {
        Vec2::new(x, y)
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Vec2) {
        *self = *self + other;
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        Vec2::new(self.x * k, self.y * k)
    }
}

/// Gravity on `level` (from 1).
pub fn gravity(level: u32) -> f32 {
    (GRAVITY + GRAVITY_STEP * level.saturating_sub(1) as f32).min(MAX_GRAVITY)
}

/// The steepest ground slope on `level`.
pub fn roughness(level: u32) -> f32 {
    (ROUGHNESS + ROUGHNESS_STEP * level.saturating_sub(1) as f32).min(MAX_ROUGHNESS)
}

/// The pads of `level`: all three on the first, then only the medium and
/// narrow ones.
pub fn pad_kinds(level: u32) -> &'static [PadKind] {
    if level <= 1 {
        &PAD_KINDS
    } else {
        &PAD_KINDS[1..]
    }
}

/// An angle brought into `-PI..=PI`.
pub fn wrap_angle(angle: f32) -> f32 {
    let wrapped = (angle + PI).rem_euclid(2.0 * PI) - PI;
    if wrapped == -PI { PI } else { wrapped }
}

/// A flat stretch of ground to land on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub multiplier: u32,
}

impl Pad {
    pub fn contains(&self, x: f32) -> bool {
        self.x0 <= x && x <= self.x1
    }
}

/// The ground: corners left to right with `x` growing, from `x = 0` to
/// [`WIDTH`], and the pads, which are some of its segments.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub points: Vec<Vec2>,
    pub pads: Vec<Pad>,
}

impl Terrain {
    /// The ground of `level` for `seed`: the same pair gives the same
    /// ground, so a crash retries the same level.
    pub fn new(level: u32, seed: u64) -> Self {
        let mut rng =
            fastrand::Rng::with_seed(seed ^ u64::from(level).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let slot_width = WIDTH / SLOTS as f32;
        let mut slots: Vec<usize> = (0..SLOTS).collect();
        rng.shuffle(&mut slots);
        let mut pads: Vec<Pad> = pad_kinds(level)
            .iter()
            .zip(&slots)
            .map(|(kind, &slot)| {
                let room = slot_width - kind.width - 2.0 * SLOT_MARGIN;
                let x0 = slot as f32 * slot_width + SLOT_MARGIN + rng.f32() * room;
                Pad {
                    x0,
                    x1: x0 + kind.width,
                    y: 0.0,
                    multiplier: kind.multiplier,
                }
            })
            .collect();
        pads.sort_by(|a, b| a.x0.total_cmp(&b.x0));

        let slope = roughness(level);
        let mut points = vec![Vec2::new(0.0, (GROUND_TOP + GROUND_BOTTOM) / 2.0)];
        for pad in &mut pads {
            jagged(&mut rng, &mut points, pad.x0, slope);
            pad.y = points.last().unwrap().y;
            points.push(Vec2::new(pad.x1, pad.y));
        }
        jagged(&mut rng, &mut points, WIDTH, slope);
        Terrain { points, pads }
    }

    /// The ground's height at `x` (clamped to the field).
    pub fn ground_y(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, WIDTH);
        let i = self.points.partition_point(|p| p.x < x).max(1);
        let (a, b) = (
            self.points[i - 1],
            self.points[i.min(self.points.len() - 1)],
        );
        if b.x <= a.x {
            return b.y;
        }
        a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x)
    }

    /// The pad under both `x0` and `x1`, if one is.
    pub fn pad_under(&self, x0: f32, x1: f32) -> Option<&Pad> {
        self.pads
            .iter()
            .find(|pad| pad.contains(x0) && pad.contains(x1))
    }
}

/// Jagged corners after the last of `points` up to one at `until`: each
/// [`MIN_DX`] to [`MAX_DX`] after the one before, rising or falling at
/// most `slope` times that, kept between [`GROUND_TOP`] and
/// [`GROUND_BOTTOM`].
fn jagged(rng: &mut fastrand::Rng, points: &mut Vec<Vec2>, until: f32, slope: f32) {
    loop {
        let last = *points.last().unwrap();
        let x = (last.x + MIN_DX + rng.f32() * (MAX_DX - MIN_DX)).min(until);
        if x > until - MIN_DX {
            break;
        }
        points.push(corner(rng, last, x, slope));
    }
    let last = *points.last().unwrap();
    points.push(corner(rng, last, until, slope));
}

/// A corner at `x`, a random rise or fall from `from` no steeper than
/// `slope`, inside the ground band. Clamping only brings it closer to
/// `from`, which is inside the band, so the slope limit holds.
fn corner(rng: &mut fastrand::Rng, from: Vec2, x: f32, slope: f32) -> Vec2 {
    let dy = (rng.f32() * 2.0 - 1.0) * slope * (x - from.x);
    Vec2::new(x, (from.y + dy).clamp(GROUND_TOP, GROUND_BOTTOM))
}

/// The craft's position (its centre), velocity and heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Craft {
    pub pos: Vec2,
    pub vel: Vec2,
    pub angle: f32,
}

impl Craft {
    /// The hull's corners on the field, in [`HULL`] order.
    pub fn hull(&self) -> [Vec2; 5] {
        HULL.map(|corner| self.pos + Vec2::from(corner).rotated(self.angle))
    }

    /// The unit vector the engine pushes along (the nose's direction).
    pub fn heading(&self) -> Vec2 {
        Vec2::new(0.0, -1.0).rotated(self.angle)
    }

    /// The ground corners inside the hull, more than [`INSET`] from every
    /// edge.
    fn enclosed<'a>(&self, terrain: &'a Terrain) -> impl Iterator<Item = Vec2> + 'a {
        let hull = self.hull();
        let reach = HULL_REACH;
        let x = self.pos.x;
        terrain
            .points
            .iter()
            .copied()
            .filter(move |p| (p.x - x).abs() <= reach && depth_inside(&hull, *p) > INSET)
    }
}

/// No hull corner is further than this from the craft's centre.
const HULL_REACH: f32 = 9.0;

/// How far `point` is inside a clockwise convex `hull`: its distance to
/// the nearest edge, negative when outside.
fn depth_inside(hull: &[Vec2], point: Vec2) -> f32 {
    (0..hull.len())
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            (b - a).cross(point - a) / (b - a).length()
        })
        .fold(f32::MAX, f32::min)
}

/// What is held down this step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub thrust: bool,
}

/// Which landing limits the craft is inside right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Safety {
    pub horizontal: bool,
    pub vertical: bool,
    pub tilt: bool,
}

impl Safety {
    pub fn all(self) -> bool {
        self.horizontal && self.vertical && self.tilt
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Flying,
    /// On a pad; steps left before the next level.
    Landed(u32),
    /// Wrecked; steps left before the next craft (or the end).
    Crashed(u32),
    Over,
}

/// What a step did, for banners and the end of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// A safe landing, with the points for the pad and for the fuel left.
    Landed {
        pad_points: u32,
        fuel_bonus: u32,
    },
    Crashed,
    /// The next level began.
    Level,
    /// The next craft began the same level.
    Retry,
    GameOver,
}

/// Things worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The engine, every [`THRUST_SOUND_STEPS`] steps while it burns.
    Thrust,
    Landed,
    Crash,
    /// The fuel fell under [`LOW_FUEL`].
    LowFuel,
    /// A level or a new craft began.
    LevelStart,
}

/// One game: the level, its ground, the craft and the score.
#[derive(Clone, Debug)]
pub struct Mission {
    pub seed: u64,
    pub level: u32,
    pub terrain: Terrain,
    pub craft: Craft,
    pub fuel: u32,
    pub score: u32,
    /// Craft left, counting the one flying.
    pub lives: u32,
    pub state: State,
    /// Whether the engine burned on the last step (for the flame).
    pub thrusting: bool,
    /// Steps the engine has burned without a break.
    burn: u32,
    sounds: Vec<Sound>,
}

impl Mission {
    pub fn new(seed: u64) -> Self {
        let mut mission = Self {
            seed,
            level: 1,
            terrain: Terrain::new(1, seed),
            craft: spawn(1),
            fuel: FUEL,
            score: 0,
            lives: START_CRAFT,
            state: State::Flying,
            thrusting: false,
            burn: 0,
            sounds: Vec::new(),
        };
        mission.start_level(1);
        mission
    }

    /// Start `level` (again, after a crash) with a full tank.
    pub fn start_level(&mut self, level: u32) {
        if level != self.level {
            self.terrain = Terrain::new(level, self.seed);
        }
        self.level = level;
        self.craft = spawn(level);
        self.fuel = FUEL;
        self.state = State::Flying;
        self.thrusting = false;
        self.burn = 0;
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, controls: Controls) -> Event {
        match self.state {
            State::Flying => self.fly(controls),
            State::Landed(steps) if steps > 1 => {
                self.state = State::Landed(steps - 1);
                Event::Nothing
            }
            State::Landed(_) => {
                self.start_level(self.level + 1);
                self.sounds.push(Sound::LevelStart);
                Event::Level
            }
            State::Crashed(steps) if steps > 1 => {
                self.state = State::Crashed(steps - 1);
                Event::Nothing
            }
            State::Crashed(_) if self.lives > 0 => {
                self.start_level(self.level);
                self.sounds.push(Sound::LevelStart);
                Event::Retry
            }
            State::Crashed(_) => {
                self.state = State::Over;
                Event::GameOver
            }
            State::Over => Event::Nothing,
        }
    }

    fn fly(&mut self, controls: Controls) -> Event {
        let turn = f32::from(i8::from(controls.right) - i8::from(controls.left));
        self.craft.angle = wrap_angle(self.craft.angle + turn * ROTATE_SPEED);
        self.thrusting = controls.thrust && self.fuel > 0;
        if self.thrusting {
            if self.burn.is_multiple_of(THRUST_SOUND_STEPS) {
                self.sounds.push(Sound::Thrust);
            }
            self.burn += 1;
            self.fuel -= 1;
            if self.fuel == LOW_FUEL - 1 {
                self.sounds.push(Sound::LowFuel);
            }
            self.craft.vel += self.craft.heading() * THRUST;
        } else {
            self.burn = 0;
        }
        self.craft.vel.y += gravity(self.level);
        let speed = self.craft.vel.length();
        if speed > MAX_SPEED {
            self.craft.vel = self.craft.vel * (MAX_SPEED / speed);
        }

        let substeps = (speed.min(MAX_SPEED) / MAX_SUBSTEP).ceil().max(1.0);
        let delta = self.craft.vel * (1.0 / substeps);
        for _ in 0..substeps as u32 {
            self.craft.pos += delta;
            self.keep_in_field();
            if self.overlaps() {
                return self.touch_down();
            }
        }
        Event::Nothing
    }

    /// The sides stop the craft; so does the top.
    fn keep_in_field(&mut self) {
        let craft = &mut self.craft;
        let x = craft.pos.x.clamp(SIDE_MARGIN, WIDTH - SIDE_MARGIN);
        if x != craft.pos.x {
            craft.pos.x = x;
            craft.vel.x = 0.0;
        }
        if craft.pos.y < CEILING {
            craft.pos.y = CEILING;
            craft.vel.y = craft.vel.y.max(0.0);
        }
    }

    /// Whether the craft touches the ground: a hull corner at or under it,
    /// or a ground corner inside the hull.
    pub fn overlaps(&self) -> bool {
        let under = |p: &Vec2| p.y >= self.terrain.ground_y(p.x);
        self.craft.hull().iter().any(under) || self.craft.enclosed(&self.terrain).next().is_some()
    }

    /// The craft touched the ground: a landing if only the feet touch,
    /// both over one pad, within every limit; a crash otherwise.
    fn touch_down(&mut self) -> Event {
        let hull = self.craft.hull();
        let under = |p: Vec2| p.y >= self.terrain.ground_y(p.x);
        let body_hit = (0..hull.len())
            .filter(|i| !FEET.contains(i))
            .any(|i| under(hull[i]))
            || self.craft.enclosed(&self.terrain).next().is_some();
        let [left, right] = FEET.map(|i| hull[i].x);
        let pad = self.terrain.pad_under(left, right).copied();
        match pad {
            Some(pad) if !body_hit && self.safety().all() => self.land(pad),
            _ => self.crash(),
        }
    }

    fn land(&mut self, pad: Pad) -> Event {
        self.craft.vel = Vec2::default();
        self.thrusting = false;
        let pad_points = PAD_POINTS * pad.multiplier * self.level;
        let fuel_bonus = self.fuel / FUEL_PER_POINT;
        self.score += pad_points + fuel_bonus;
        self.state = State::Landed(LANDED_STEPS);
        self.sounds.push(Sound::Landed);
        Event::Landed {
            pad_points,
            fuel_bonus,
        }
    }

    fn crash(&mut self) -> Event {
        self.craft.vel = Vec2::default();
        self.thrusting = false;
        self.lives = self.lives.saturating_sub(1);
        self.state = State::Crashed(CRASH_STEPS);
        self.sounds.push(Sound::Crash);
        Event::Crashed
    }

    /// Which landing limits the craft is inside.
    pub fn safety(&self) -> Safety {
        let vel = self.craft.vel;
        Safety {
            horizontal: vel.x.abs() <= SAFE_VX,
            vertical: vel.y.abs() <= SAFE_VY,
            tilt: self.craft.angle.abs() <= SAFE_TILT,
        }
    }

    /// Height of the lowest hull corner over the ground straight below the
    /// craft's centre, never negative.
    pub fn altitude(&self) -> f32 {
        let lowest = self
            .craft
            .hull()
            .iter()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max);
        (self.terrain.ground_y(self.craft.pos.x) - lowest).max(0.0)
    }

    /// The pad straight under both feet, if one is.
    pub fn pad_below(&self) -> Option<&Pad> {
        let hull = self.craft.hull();
        let [left, right] = FEET.map(|i| hull[i].x);
        self.terrain.pad_under(left, right)
    }
}

/// The craft at the start of `level`: odd levels from the left, even ones
/// from the right, drifting inwards, upright.
pub fn spawn(level: u32) -> Craft {
    let (x, vx) = if level.is_multiple_of(2) {
        (WIDTH - SPAWN_X, -SPAWN_VX)
    } else {
        (SPAWN_X, SPAWN_VX)
    };
    Craft {
        pos: Vec2::new(x, SPAWN_Y),
        vel: Vec2::new(vx, 0.0),
        angle: 0.0,
    }
}

#[cfg(test)]
mod tests;
