//! Tanks rules with no engine code: two tracked tanks in a walled maze
//! that turn on the spot, drive forward and back, and fire shells that
//! bounce off the walls. A shell kills any tank it touches, its own tank
//! too once it has flown [`ARM_STEPS`]. A round ends when a tank is hit
//! (both in one step is a draw); the first to [`WINS_TO_MATCH`] rounds
//! takes the match, and every round is fought in a new maze ([`maze`]).
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, `y` growing downwards, angles in radians clockwise from the
//! right (as on screen).
//!
//! Shells are the fastest thing on the field, so each step a shell's
//! whole motion is swept against the walls, bouncing as often as it
//! meets one ([`bounce_path`]), and every leg of that path is swept
//! against the tanks ([`sweep_hit`]): neither a wall nor a tank can be
//! skipped at any speed.
//!
//! [`cpu`] plays a tank for one player games; [`steer`] turns a virtual
//! thumbstick into [`Controls`].

pub mod cpu;
pub mod maze;

use std::f32::consts::{PI, TAU};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

pub use maze::{Cell, Dir, Maze, cell_center, cell_of};

/// A cell's size, wall to wall centre.
pub const CELL: f32 = 32.0;
/// The maze's cells across and down.
pub const COLS: usize = 11;
pub const ROWS: usize = 7;
/// A wall's thickness: corridors are `CELL - WALL` = 26 px wide.
pub const WALL: f32 = 6.0;
/// The field, border walls included: 358 x 230.
pub const WIDTH: f32 = COLS as f32 * CELL + WALL;
pub const HEIGHT: f32 = ROWS as f32 * CELL + WALL;

/// A tank's hit circle: 14 px across, so it turns freely in a 26 px
/// corridor with 6 px to spare.
pub const TANK_RADIUS: f32 = 7.0;
/// Forward speed: 60 px a second, a cell in about half a second.
pub const TANK_SPEED: f32 = 1.0;
/// Backing up is slower.
pub const REVERSE_SPEED: f32 = 0.6;
/// Turning speed: a full turn in under 2 s (1.75 s).
pub const TURN_SPEED: f32 = 0.06;

/// A shell's speed: three times a tank's, 180 px a second.
pub const SHELL_SPEED: f32 = 3.0;
pub const SHELL_RADIUS: f32 = 1.5;
/// Steps a shell flies before it fizzles: 8 s.
pub const SHELL_LIFE: u32 = 480;
/// Bounces a shell survives; the next wall it meets stops it.
pub const SHELL_BOUNCES: u32 = 10;
/// Shells a tank can have in the air at once.
pub const MAX_SHELLS: usize = 5;
/// Steps between two shots of one tank.
pub const RELOAD: u32 = 10;
/// Steps a shell flies before it can hit its own tank (24 px), so it
/// never hits it at the muzzle.
pub const ARM_STEPS: u32 = 8;
/// Shells leave this far in front of the tank's centre.
pub const MUZZLE: f32 = 10.0;
/// The most legs one step of a shell's flight is split into by bounces.
const MAX_LEGS: usize = 8;

/// Round wins that take the match.
pub const WINS_TO_MATCH: u32 = 5;
/// Steps the tanks wait at the start of a round: 0.75 s.
pub const READY_STEPS: u32 = 45;
/// Steps from a hit to the next round: 2.5 s to watch it burn.
pub const END_STEPS: u32 = 150;
/// Steps left of [`END_STEPS`] when the round's tune plays, once the
/// blast has died down.
pub const FANFARE_AT: u32 = 100;

/// How far (canvas px) a thumb moves from where it landed to push a
/// virtual stick all the way.
pub const STICK_RADIUS: f32 = 32.0;
/// Pushes below this do nothing, so a resting thumb does not creep.
pub const STICK_DEAD: f32 = 0.25;
/// A stick drives the tank only once it faces within this angle of the
/// stick; further off it turns on the spot first.
pub const STEER_DRIVE: f32 = PI / 3.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// A unit vector `angle` radians clockwise (on screen) from the right.
    pub fn from_angle(angle: f32) -> Self {
        Vec2::new(angle.cos(), angle.sin())
    }

    /// The angle of this vector, clockwise from the right.
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The same direction with length 1, or zero for a zero vector.
    pub fn normalized(self) -> Vec2 {
        let length = self.length();
        if length > 1e-6 {
            self * (1.0 / length)
        } else {
            Vec2::ZERO
        }
    }

    /// No longer than `max`.
    pub fn clamped(self, max: f32) -> Vec2 {
        let length = self.length();
        if length > max {
            self * (max / length)
        } else {
            self
        }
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

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

/// `angle` wrapped into `-PI..=PI`.
pub fn wrap(angle: f32) -> f32 {
    let a = angle.rem_euclid(TAU);
    if a > PI { a - TAU } else { a }
}

/// The shortest turn from `from` to `to` (positive is clockwise).
pub fn angle_diff(from: f32, to: f32) -> f32 {
    wrap(to - from)
}

/// An axis-aligned box: a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Block {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The point of the box closest to `p`.
    pub fn closest(&self, p: Vec2) -> Vec2 {
        Vec2::new(
            p.x.clamp(self.x, self.x + self.w),
            p.y.clamp(self.y, self.y + self.h),
        )
    }

    /// Whether `p` is inside the box grown by `pad` on every side.
    pub fn holds(&self, p: Vec2, pad: f32) -> bool {
        p.x > self.x - pad
            && p.x < self.x + self.w + pad
            && p.y > self.y - pad
            && p.y < self.y + self.h + pad
    }
}

/// Whether something at `start` moving `motion` comes within `reach` of
/// `centre`, and how far along the motion (0 to 1) it first does. A
/// swept test: the closest approach along the whole path counts, not
/// just where it ends.
pub fn sweep_hit(start: Vec2, motion: Vec2, centre: Vec2, reach: f32) -> Option<f32> {
    let from = start - centre;
    let a = motion.dot(motion);
    let b = from.dot(motion);
    let c = from.dot(from) - reach * reach;
    if c <= 0.0 {
        return Some(0.0);
    }
    if a <= f32::EPSILON || b >= 0.0 {
        return None; // still, or moving away
    }
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / a;
    (t <= 1.0).then_some(t)
}

/// Which way a shell is turned back by a wall it meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// A left or right face: the shell's `x` turns back.
    Side,
    /// A top or bottom face: its `y` turns back.
    End,
    /// Square on a corner: both turn back.
    Corner,
}

/// Whether the path from `start` along `motion` enters `block` grown by
/// `pad` on every side: how far along (0 to 1) and through which face.
/// A path that starts inside, or only grazes an edge, does not count.
pub fn sweep_box(start: Vec2, motion: Vec2, block: Block, pad: f32) -> Option<(f32, Face)> {
    let mut enter = [f32::NEG_INFINITY; 2];
    let mut leave = [f32::INFINITY; 2];
    let axes = [
        (start.x, motion.x, block.x - pad, block.x + block.w + pad),
        (start.y, motion.y, block.y - pad, block.y + block.h + pad),
    ];
    for (i, (p, d, low, high)) in axes.into_iter().enumerate() {
        if d.abs() < 1e-9 {
            if p <= low || p >= high {
                return None;
            }
        } else {
            let (a, b) = ((low - p) / d, (high - p) / d);
            enter[i] = a.min(b);
            leave[i] = a.max(b);
        }
    }
    let first = enter[0].max(enter[1]);
    let last = leave[0].min(leave[1]);
    if first >= last || !(0.0..=1.0).contains(&first) {
        return None;
    }
    let face = if (enter[0] - enter[1]).abs() < 1e-6 {
        Face::Corner
    } else if enter[0] > enter[1] {
        Face::Side
    } else {
        Face::End
    };
    Some((first, face))
}

/// A shell's flight over one step's motion: the straight legs between
/// bounces, the velocity it ends with, and how many walls it met.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    /// Leg ends, the first being the start.
    pub points: Vec<Vec2>,
    pub vel: Vec2,
    pub bounces: u32,
    /// It met a wall when it had no bounces left: it stops there.
    pub spent: bool,
}

/// Fly from `start` by `vel` for one step through `maze`, turning back
/// off every wall it meets; after `bounces_left` bounces the next wall
/// stops it. Positions stay [`SHELL_RADIUS`] clear of every wall.
pub fn bounce_path(maze: &Maze, start: Vec2, vel: Vec2, bounces_left: u32) -> Flight {
    let mut flight = Flight {
        points: vec![start],
        vel,
        bounces: 0,
        spent: false,
    };
    let mut pos = start;
    let mut left = 1.0f32; // share of `vel` still to fly
    for _ in 0..MAX_LEGS {
        let motion = flight.vel * left;
        let hit = maze
            .walls()
            .iter()
            .filter_map(|&wall| sweep_box(pos, motion, wall, SHELL_RADIUS))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((t, face)) = hit else {
            pos += motion;
            flight.points.push(pos);
            return flight;
        };
        // Stop a hair short of the wall, so the next leg starts outside.
        let t = (t - 1e-3 / motion.length().max(1e-3)).max(0.0);
        pos += motion * t;
        flight.points.push(pos);
        left *= 1.0 - t;
        if flight.bounces == bounces_left {
            flight.spent = true;
            return flight;
        }
        flight.bounces += 1;
        let v = flight.vel;
        flight.vel = match face {
            Face::Side => Vec2::new(-v.x, v.y),
            Face::End => Vec2::new(v.x, -v.y),
            Face::Corner => -v,
        };
    }
    flight
}

/// What a player asks of a tank in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// Turn: -1 (anticlockwise, left) to 1 (clockwise, right).
    pub turn: f32,
    /// Drive: -1 (back) to 1 (forward).
    pub drive: f32,
    /// A press of fire this step.
    pub fire: bool,
}

impl Controls {
    /// From held keys: left/right turn, up/down drive.
    pub fn keys(up: bool, down: bool, left: bool, right: bool) -> Controls {
        let axis = |minus: bool, plus: bool| f32::from(i8::from(plus) - i8::from(minus));
        Controls {
            turn: axis(left, right),
            drive: axis(down, up),
            fire: false,
        }
    }

    /// Whether it turns or drives at all.
    pub fn moves(&self) -> bool {
        self.turn != 0.0 || self.drive != 0.0
    }
}

/// How far a thumb that landed at `start` and is now `at` pushes its
/// stick (length 0 to 1).
pub fn stick_tilt(start: Vec2, at: Vec2) -> Vec2 {
    ((at - start) * (1.0 / STICK_RADIUS)).clamped(1.0)
}

/// A virtual thumbstick's controls for a tank facing `angle`: turn
/// towards the way the stick is pushed, and drive once facing within
/// [`STEER_DRIVE`] of it, as fast as it is pushed (less while still
/// turning). A push under [`STICK_DEAD`] does nothing.
pub fn steer(angle: f32, tilt: Vec2) -> Controls {
    let push = tilt.length().min(1.0);
    if push < STICK_DEAD {
        return Controls::default();
    }
    let diff = angle_diff(angle, tilt.angle());
    let drive = if diff.abs() < STEER_DRIVE {
        push * diff.cos()
    } else {
        0.0
    };
    Controls {
        turn: (diff / TURN_SPEED).clamp(-1.0, 1.0),
        drive,
        fire: false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tank {
    pub pos: Vec2,
    /// Where the gun points, radians clockwise from the right.
    pub angle: f32,
    pub alive: bool,
    /// Steps until it can fire again.
    pub reload: u32,
    /// Distance its tracks have rolled (for drawing them turn).
    pub travel: f32,
}

impl Tank {
    pub fn new(pos: Vec2, angle: f32) -> Self {
        Tank {
            pos,
            angle,
            alive: true,
            reload: 0,
            travel: 0.0,
        }
    }

    /// The way it faces, as a unit vector.
    pub fn heading(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    pub pos: Vec2,
    pub vel: Vec2,
    /// The tank (0 or 1) that fired it.
    pub owner: usize,
    /// Steps flown.
    pub age: u32,
    pub bounces: u32,
}

impl Shell {
    /// Whether it can hit its own tank yet.
    pub fn armed(&self) -> bool {
        self.age >= ARM_STEPS
    }

    /// A shell fired by `tanks[owner]` along its gun: from the tank's
    /// centre to the muzzle, bouncing if a wall is closer than that.
    pub fn fired(maze: &Maze, tank: &Tank, owner: usize) -> Shell {
        let vel = tank.heading() * SHELL_SPEED;
        let flight = bounce_path(maze, tank.pos, tank.heading() * MUZZLE, SHELL_BOUNCES);
        let pos = *flight.points.last().unwrap_or(&tank.pos);
        let turned = flight.vel.normalized() * SHELL_SPEED;
        Shell {
            pos,
            vel: if flight.bounces > 0 { turned } else { vel },
            owner,
            age: 0,
            bounces: flight.bounces,
        }
    }

    /// Fly one step: through the maze, bouncing, and into the first tank
    /// on the way that it can hit. Returns that tank, if any, and how
    /// the flight went (`spent` means it is gone).
    pub fn fly(&mut self, maze: &Maze, tanks: &[Tank; 2]) -> (Option<usize>, Flight) {
        let flight = bounce_path(
            maze,
            self.pos,
            self.vel,
            SHELL_BOUNCES.saturating_sub(self.bounces),
        );
        let armed = self.armed();
        self.age += 1;
        for leg in flight.points.windows(2) {
            let motion = leg[1] - leg[0];
            let hit = tanks
                .iter()
                .enumerate()
                .filter(|&(i, tank)| tank.alive && (i != self.owner || armed))
                .filter_map(|(i, tank)| {
                    sweep_hit(leg[0], motion, tank.pos, TANK_RADIUS + SHELL_RADIUS).map(|t| (i, t))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, t)) = hit {
                self.pos = leg[0] + motion * t;
                return (Some(i), flight);
            }
        }
        self.pos = *flight.points.last().unwrap_or(&self.pos);
        self.vel = flight.vel;
        self.bounces += flight.bounces;
        (None, flight)
    }
}

/// A circle at `pos` moved out of `block` if it overlaps it.
pub fn push_out(pos: Vec2, radius: f32, block: Block) -> Option<Vec2> {
    let closest = block.closest(pos);
    let away = pos - closest;
    let distance = away.length();
    if distance >= radius {
        return None;
    }
    if distance > 1e-4 {
        return Some(closest + away * (radius / distance));
    }
    // The centre is inside: out through the nearest face.
    let faces = [
        (pos.x - block.x, Vec2::new(-1.0, 0.0)),
        (block.x + block.w - pos.x, Vec2::new(1.0, 0.0)),
        (pos.y - block.y, Vec2::new(0.0, -1.0)),
        (block.y + block.h - pos.y, Vec2::new(0.0, 1.0)),
    ];
    let (depth, normal) = faces
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((0.0, Vec2::new(0.0, -1.0)));
    Some(pos + normal * (depth + radius))
}

/// A tank at `pos` pushed out of every wall.
pub fn settle(maze: &Maze, pos: Vec2) -> Vec2 {
    let mut pos = pos;
    for _ in 0..3 {
        let mut moved = false;
        for &wall in maze.walls() {
            if let Some(out) = push_out(pos, TANK_RADIUS, wall) {
                pos = out;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    Vec2::new(
        pos.x.clamp(WALL + TANK_RADIUS, WIDTH - WALL - TANK_RADIUS),
        pos.y.clamp(WALL + TANK_RADIUS, HEIGHT - WALL - TANK_RADIUS),
    )
}

/// What the rules want heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Fire,
    /// A shell turned off a wall (once a step at most).
    Bounce,
    /// A tank was hit and blew up.
    Explode,
    /// Fire pressed with every shell in the air.
    Empty,
    /// After a round won, a draw, or the match won.
    RoundWin,
    Draw,
    MatchWin,
}

/// How a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// That tank (0 or 1) won it.
    Win(usize),
    /// Both were hit in the same step.
    Draw,
}

/// Where a battle is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The round is about to begin: steps left.
    Ready(u32),
    Fight,
    /// The round is over: steps left until the next.
    End {
        left: u32,
        outcome: Outcome,
    },
    /// The match is won by that tank.
    Over(usize),
}

/// Something that happened in a step, for banners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The waiting is over: fight.
    Fight,
    /// A round just ended this way.
    Round(Outcome),
    /// A new round has a new maze.
    NewRound,
    /// That tank has won the match.
    Match(usize),
}

/// A match between two tanks.
#[derive(Clone, Debug, PartialEq)]
pub struct Battle {
    pub maze: Maze,
    pub tanks: [Tank; 2],
    pub shells: Vec<Shell>,
    /// Rounds won by each tank.
    pub wins: [u32; 2],
    /// The round being fought, from 1.
    pub round: u32,
    pub phase: Phase,
    sounds: Vec<Sound>,
    rng: fastrand::Rng,
}

impl Battle {
    pub fn new(seed: u64) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        let maze = Maze::generate(&mut rng);
        let tanks = spawn(&maze, &mut rng);
        Battle {
            maze,
            tanks,
            shells: Vec::new(),
            wins: [0, 0],
            round: 1,
            phase: Phase::Ready(READY_STEPS),
            sounds: Vec::new(),
            rng,
        }
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Whether the tanks can move and fire.
    pub fn fighting(&self) -> bool {
        self.phase == Phase::Fight
    }

    /// Shells of `owner` in the air.
    pub fn shells_of(&self, owner: usize) -> usize {
        self.shells.iter().filter(|s| s.owner == owner).count()
    }

    /// One 1/60 s step, with each tank's controls.
    pub fn step(&mut self, controls: [Controls; 2]) -> Event {
        match self.phase {
            Phase::Ready(left) => {
                if left > 1 {
                    self.phase = Phase::Ready(left - 1);
                    return Event::Nothing;
                }
                self.phase = Phase::Fight;
                Event::Fight
            }
            Phase::Fight => self.fight(controls),
            Phase::End { left, outcome } => self.after(left, outcome),
            Phase::Over(_) => Event::Nothing,
        }
    }

    fn fight(&mut self, controls: [Controls; 2]) -> Event {
        for (i, c) in controls.into_iter().enumerate() {
            self.drive(i, c);
        }
        self.part_tanks();
        for (i, c) in controls.into_iter().enumerate() {
            if c.fire {
                self.fire(i);
            }
        }
        let hit = self.fly_shells(true);
        let outcome = match hit {
            [true, true] => Outcome::Draw,
            [true, false] => Outcome::Win(1),
            [false, true] => Outcome::Win(0),
            [false, false] => return Event::Nothing,
        };
        for (tank, hit) in self.tanks.iter_mut().zip(hit) {
            tank.alive &= !hit;
        }
        self.sounds.push(Sound::Explode);
        if let Outcome::Win(winner) = outcome {
            self.wins[winner] += 1;
        }
        self.phase = Phase::End {
            left: END_STEPS,
            outcome,
        };
        Event::Round(outcome)
    }

    /// A step after a round is decided: the shells fly on harmlessly,
    /// the tune plays, then the next round or the end of the match.
    fn after(&mut self, left: u32, outcome: Outcome) -> Event {
        self.fly_shells(false);
        let winner = self.match_winner();
        if left == FANFARE_AT {
            self.sounds.push(match (outcome, winner) {
                (_, Some(_)) => Sound::MatchWin,
                (Outcome::Win(_), None) => Sound::RoundWin,
                (Outcome::Draw, None) => Sound::Draw,
            });
        }
        if left > 1 {
            self.phase = Phase::End {
                left: left - 1,
                outcome,
            };
            return Event::Nothing;
        }
        if let Some(winner) = winner {
            self.phase = Phase::Over(winner);
            return Event::Match(winner);
        }
        self.next_round();
        Event::NewRound
    }

    /// The tank that has won the match, if one has.
    pub fn match_winner(&self) -> Option<usize> {
        (0..2).find(|&i| self.wins[i] >= WINS_TO_MATCH)
    }

    /// A new maze, the tanks back at their corners, the air cleared.
    fn next_round(&mut self) {
        self.maze = Maze::generate(&mut self.rng);
        self.tanks = spawn(&self.maze, &mut self.rng);
        self.shells.clear();
        self.round += 1;
        self.phase = Phase::Ready(READY_STEPS);
    }

    fn drive(&mut self, i: usize, c: Controls) {
        let maze = &self.maze;
        let tank = &mut self.tanks[i];
        tank.reload = tank.reload.saturating_sub(1);
        if !tank.alive {
            return;
        }
        tank.angle = wrap(tank.angle + c.turn.clamp(-1.0, 1.0) * TURN_SPEED);
        let drive = c.drive.clamp(-1.0, 1.0);
        let speed = if drive >= 0.0 {
            drive * TANK_SPEED
        } else {
            drive * REVERSE_SPEED
        };
        let before = tank.pos;
        tank.pos = settle(maze, tank.pos + tank.heading() * speed);
        let rolled = (tank.pos - before).length();
        // Tracks roll on the spot too while turning.
        tank.travel += rolled.max(c.turn.abs() * TURN_SPEED * TANK_RADIUS) * drive.signum();
    }

    /// Two tanks that overlap pushed apart, each half way, a few times
    /// over so one against a wall leaves the other to give way.
    fn part_tanks(&mut self) {
        let [a, b] = &mut self.tanks;
        if !a.alive || !b.alive {
            return;
        }
        for _ in 0..4 {
            let gap = b.pos - a.pos;
            let overlap = 2.0 * TANK_RADIUS - gap.length();
            if overlap <= 0.0 {
                return;
            }
            let away = if gap.length() > 1e-4 {
                gap.normalized()
            } else {
                Vec2::new(1.0, 0.0)
            };
            a.pos = settle(&self.maze, a.pos - away * (overlap / 2.0));
            b.pos = settle(&self.maze, b.pos + away * (overlap / 2.0));
        }
    }

    fn fire(&mut self, i: usize) {
        let tank = self.tanks[i];
        if !tank.alive || tank.reload > 0 {
            return;
        }
        if self.shells_of(i) >= MAX_SHELLS {
            self.sounds.push(Sound::Empty);
            return;
        }
        let shell = Shell::fired(&self.maze, &tank, i);
        if shell.bounces > 0 {
            self.sounds.push(Sound::Bounce);
        }
        self.shells.push(shell);
        self.tanks[i].reload = RELOAD;
        self.sounds.push(Sound::Fire);
    }

    /// Every shell's step; which tanks were hit (only when `hurts`).
    fn fly_shells(&mut self, hurts: bool) -> [bool; 2] {
        let mut hit = [false; 2];
        let mut bounced = false;
        let tanks = if hurts {
            self.tanks
        } else {
            self.tanks.map(|t| Tank { alive: false, ..t })
        };
        let maze = &self.maze;
        self.shells.retain_mut(|shell| {
            if shell.age >= SHELL_LIFE {
                return false;
            }
            let (target, flight) = shell.fly(maze, &tanks);
            bounced |= flight.bounces > 0;
            if let Some(i) = target {
                hit[i] = true;
                return false;
            }
            !flight.spent
        });
        if bounced && !self.sounds.contains(&Sound::Bounce) {
            self.sounds.push(Sound::Bounce);
        }
        hit
    }
}

/// The ways a tank starting in a corner of the maze prefers to face:
/// the first one open is taken.
const FACING: [[Dir; 4]; 2] = [
    [Dir::Right, Dir::Down, Dir::Up, Dir::Left],
    [Dir::Left, Dir::Up, Dir::Down, Dir::Right],
];

/// Columns at each side the tanks start in.
pub const SPAWN_COLUMNS: usize = 2;

/// Where the tanks start: tank 0 in one of the first [`SPAWN_COLUMNS`]
/// columns, tank 1 in the cell of the last ones farthest from it by
/// path; each faces an open way.
pub fn spawn(maze: &Maze, rng: &mut fastrand::Rng) -> [Tank; 2] {
    let a = (rng.usize(0..SPAWN_COLUMNS), rng.usize(0..ROWS));
    let distance = maze.distances(a);
    let mut far: Vec<(Cell, u32)> = Vec::new();
    for c in COLS - SPAWN_COLUMNS..COLS {
        for r in 0..ROWS {
            if let Some(d) = distance[maze::index((c, r))] {
                far.push(((c, r), d));
            }
        }
    }
    let most = far.iter().map(|&(_, d)| d).max().unwrap_or(0);
    far.retain(|&(_, d)| d == most);
    let b = far
        .get(rng.usize(0..far.len().max(1)))
        .map_or((COLS - 1, ROWS - 1), |&(cell, _)| cell);
    let tank = |cell: Cell, prefer: [Dir; 4]| {
        let dir = prefer
            .into_iter()
            .find(|&dir| maze.is_open(cell, dir))
            .unwrap_or(prefer[0]);
        Tank::new(cell_center(cell), dir.angle())
    };
    [tank(a, FACING[0]), tank(b, FACING[1])]
}

#[cfg(test)]
mod tests;
