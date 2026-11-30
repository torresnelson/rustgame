//! The computer's tank. Each step it does the first of these that
//! applies:
//!
//! 1. **Dodge**: a shell that will pass close within the level's look-ahead
//!    sends it driving away from the shell's path for a moment.
//! 2. **Aim and fire**: every few steps it looks for a shot, straight at
//!    the other tank or (above Easy) off one wall, by flying a pretend
//!    shell ([`shot_hits`]); with one it turns to it, and fires once it
//!    has held the line for its reaction time.
//! 3. **Hunt**: it drives along the shortest way through the maze's cells
//!    to the other tank (a breadth-first search, [`waypoint`]).
//!
//! It is seeded, so a game with the same seed and inputs plays the same.

use crate::maze::{cell_center, cell_of};
use crate::{
    Battle, Controls, Maze, SHELL_RADIUS, SHELL_SPEED, Shell, TANK_RADIUS, TURN_SPEED, Vec2,
    angle_diff, bounce_path,
};
use std::f32::consts::TAU;

/// Steps a pretend shell is flown to see what it hits: 1.5 s, 270 px.
pub const SHOT_STEPS: u32 = 90;
/// Directions tried when looking for a shot off a wall.
pub const SCAN: usize = 32;
/// It fires when its gun is this close to the planned line.
pub const AIM_TOLERANCE: f32 = 0.05;
/// A shell passing closer than this to its edge is dodged.
pub const DODGE_MARGIN: f32 = 6.0;
/// Steps a dodge keeps going once started.
pub const DODGE_HOLD: u32 = 12;
/// Off a waypoint's line by more than this, it first goes back to the
/// middle of its cell, so it never snags a wall's corner.
pub const LANE_SLACK: f32 = 3.0;
/// Driving but moved less than this in [`STUCK_STEPS`]: it backs up.
pub const STUCK_DISTANCE: f32 = 2.0;
pub const STUCK_STEPS: u32 = 40;
/// Steps it backs up when stuck.
pub const BACK_STEPS: u32 = 20;

/// How well the computer plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Normal,
    Hard,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Easy, Level::Normal, Level::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "EASY",
            Level::Normal => "NORMAL",
            Level::Hard => "HARD",
        }
    }

    /// Steps between looks for a shot.
    pub fn think(self) -> u32 {
        match self {
            Level::Easy => 20,
            Level::Normal => 10,
            Level::Hard => 5,
        }
    }

    /// Steps it holds a line before firing.
    pub fn reaction(self) -> u32 {
        match self {
            Level::Easy => 30,
            Level::Normal => 14,
            Level::Hard => 5,
        }
    }

    /// Steps between its shots, at least.
    pub fn gap(self) -> u32 {
        match self {
            Level::Easy => 70,
            Level::Normal => 35,
            Level::Hard => 18,
        }
    }

    /// Walls a planned shot may bounce off.
    pub fn bounces(self) -> u32 {
        match self {
            Level::Easy => 0,
            Level::Normal | Level::Hard => 1,
        }
    }

    /// Steps ahead it watches shells for (0: it does not dodge).
    pub fn look_ahead(self) -> u32 {
        match self {
            Level::Easy => 0,
            Level::Normal => 24,
            Level::Hard => 45,
        }
    }

    /// The most its aim is off, in radians.
    pub fn aim_error(self) -> f32 {
        match self {
            Level::Easy => 0.15,
            Level::Normal => 0.03,
            Level::Hard => 0.0,
        }
    }
}

/// The computer's state between steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Cpu {
    pub level: Level,
    rng: fastrand::Rng,
    /// Steps to the next look for a shot.
    think: u32,
    /// The angle it means to fire along.
    aim: Option<f32>,
    /// Steps it has held its aim.
    held: u32,
    /// Steps until it may fire again.
    gap: u32,
    /// A dodge under way: its controls and steps left.
    dodge: Option<(Controls, u32)>,
    /// Where it was [`STUCK_STEPS`] ago, and steps since.
    mark: (Vec2, u32),
    /// Steps left backing up.
    backing: u32,
}

impl Cpu {
    pub fn new(level: Level, seed: u64) -> Self {
        Cpu {
            level,
            rng: fastrand::Rng::with_seed(seed),
            think: 0,
            aim: None,
            held: 0,
            gap: 0,
            dodge: None,
            mark: (Vec2::ZERO, 0),
            backing: 0,
        }
    }

    /// The controls for tank `me` this step.
    pub fn controls(&mut self, battle: &Battle, me: usize) -> Controls {
        if !battle.fighting() || !battle.tanks[me].alive {
            self.aim = None;
            self.dodge = None;
            self.held = 0;
            return Controls::default();
        }
        self.gap = self.gap.saturating_sub(1);
        if let Some((controls, left)) = self.dodge {
            self.dodge = (left > 1).then_some((controls, left - 1));
            return controls;
        }
        if let Some(away) = threat(battle, me, self.level.look_ahead()) {
            let controls = flee(battle.tanks[me].angle, away);
            self.dodge = Some((controls, DODGE_HOLD));
            return controls;
        }
        if self.backing > 0 {
            self.backing -= 1;
            return Controls {
                turn: 0.5,
                drive: -1.0,
                fire: false,
            };
        }
        if self.think == 0 {
            self.think = self.level.think();
            self.aim = self.plan(battle, me);
        } else {
            self.think -= 1;
        }
        let tank = battle.tanks[me];
        if let Some(aim) = self.aim {
            let diff = angle_diff(tank.angle, aim);
            let lined = diff.abs() < AIM_TOLERANCE;
            self.held = if lined { self.held + 1 } else { 0 };
            let sure = match self.level {
                // Easy fires down its line, true or not.
                Level::Easy => true,
                _ => shot_hits(battle, me, tank.angle, self.level.bounces()) == Some(1 - me),
            };
            let fire = lined && sure && self.held >= self.level.reaction() && self.gap == 0;
            if fire {
                self.gap = self.level.gap();
                self.held = 0;
            }
            return Controls {
                turn: (diff / TURN_SPEED).clamp(-1.0, 1.0),
                drive: 0.0,
                fire,
            };
        }
        let target = waypoint(&battle.maze, tank.pos, battle.tanks[1 - me].pos);
        let controls = drive_to(tank.angle, target - tank.pos);
        self.watch_stuck(tank.pos, controls);
        controls
    }

    /// The angle to fire along now, if there is a shot: straight at the
    /// other tank when nothing is in the way, else (above Easy) the
    /// shot off one wall closest to where the gun points.
    fn plan(&mut self, battle: &Battle, me: usize) -> Option<f32> {
        let tank = battle.tanks[me];
        let foe = 1 - me;
        let error = self.level.aim_error();
        let miss = if error > 0.0 {
            (self.rng.f32() * 2.0 - 1.0) * error
        } else {
            0.0
        };
        let straight = (battle.tanks[foe].pos - tank.pos).angle();
        if shot_hits(battle, me, straight, 0) == Some(foe) {
            return Some(straight + miss);
        }
        if self.level.bounces() == 0 {
            return None;
        }
        (0..SCAN)
            .map(|k| k as f32 * TAU / SCAN as f32)
            .filter(|&angle| shot_hits(battle, me, angle, self.level.bounces()) == Some(foe))
            .min_by(|a, b| {
                let turn = |angle: f32| angle_diff(tank.angle, angle).abs();
                turn(*a).total_cmp(&turn(*b))
            })
            .map(|angle| angle + miss)
    }

    /// Back up for a while if it has hardly moved while driving.
    fn watch_stuck(&mut self, pos: Vec2, controls: Controls) {
        if controls.drive <= 0.0 {
            self.mark = (pos, 0);
            return;
        }
        let (start, steps) = self.mark;
        if (pos - start).length() > STUCK_DISTANCE {
            self.mark = (pos, 0);
        } else if steps >= STUCK_STEPS {
            self.backing = BACK_STEPS;
            self.mark = (pos, 0);
        } else {
            self.mark = (start, steps + 1);
        }
    }
}

/// What a shell fired now by tank `me` along `angle` would hit first
/// within [`SHOT_STEPS`] and `bounces` bounces, the tanks staying put
/// (its own tank too, once the shell is armed).
pub fn shot_hits(battle: &Battle, me: usize, angle: f32, bounces: u32) -> Option<usize> {
    let mut tank = battle.tanks[me];
    tank.angle = angle;
    let mut shell = Shell::fired(&battle.maze, &tank, me);
    let start = shell.bounces;
    for _ in 0..SHOT_STEPS {
        let (hit, flight) = shell.fly(&battle.maze, &battle.tanks);
        if hit.is_some() {
            return hit;
        }
        if flight.spent || shell.bounces - start > bounces {
            return None;
        }
    }
    None
}

/// The way out of the path of the first shell that would pass within
/// [`DODGE_MARGIN`] of tank `me` in the next `steps` steps (from the
/// shell's path towards the tank), if any.
pub fn threat(battle: &Battle, me: usize, steps: u32) -> Option<Vec2> {
    let tank = battle.tanks[me];
    let reach = TANK_RADIUS + SHELL_RADIUS + DODGE_MARGIN;
    for shell in &battle.shells {
        let mut pos = shell.pos;
        let mut vel = shell.vel;
        for step in 0..steps {
            let flight = bounce_path(&battle.maze, pos, vel, 2);
            // Its own shell cannot hurt it until it is armed.
            let harmless = shell.owner == me && shell.age + step < crate::ARM_STEPS;
            for leg in flight.points.windows(2).filter(|_| !harmless) {
                let motion = leg[1] - leg[0];
                if sweep_closest(leg[0], motion, tank.pos) < reach {
                    // Square off the shell's line, whichever side it is on.
                    let from = tank.pos - leg[0];
                    let along = motion * (from.dot(motion) / motion.dot(motion).max(1e-9));
                    let away = from - along;
                    return Some(if away.length() > 0.5 {
                        away
                    } else {
                        // Head on: either side will do.
                        Vec2::new(-motion.y, motion.x)
                    });
                }
            }
            if flight.spent {
                break;
            }
            pos = *flight.points.last().unwrap_or(&pos);
            vel = flight.vel.normalized() * SHELL_SPEED;
        }
    }
    None
}

/// The point of the segment from `start` along `motion` closest to `p`.
fn closest_on(start: Vec2, motion: Vec2, p: Vec2) -> Vec2 {
    let length = motion.dot(motion);
    if length < 1e-9 {
        return start;
    }
    let t = ((p - start).dot(motion) / length).clamp(0.0, 1.0);
    start + motion * t
}

fn sweep_closest(start: Vec2, motion: Vec2, p: Vec2) -> f32 {
    (p - closest_on(start, motion, p)).length()
}

/// Controls that move a tank facing `angle` along `away` (or straight
/// back, if that is closer to where it faces).
pub fn flee(angle: f32, away: Vec2) -> Controls {
    let ahead = away.angle();
    let forward = angle_diff(angle, ahead);
    let backward = angle_diff(angle, ahead + std::f32::consts::PI);
    let (diff, drive) = if forward.abs() <= backward.abs() {
        (forward, 1.0)
    } else {
        (backward, -1.0)
    };
    Controls {
        turn: (diff / TURN_SPEED).clamp(-1.0, 1.0),
        drive: if diff.abs() < 1.2 { drive } else { 0.0 },
        fire: false,
    }
}

/// Controls that turn a tank facing `angle` towards `to` and drive there
/// once facing it.
pub fn drive_to(angle: f32, to: Vec2) -> Controls {
    let diff = angle_diff(angle, to.angle());
    Controls {
        turn: (diff / TURN_SPEED).clamp(-1.0, 1.0),
        drive: if diff.abs() < 0.5 { diff.cos() } else { 0.0 },
        fire: false,
    }
}

/// The next point to drive to from `pos` on the way to `goal`: the
/// middle of the next cell on a shortest path, or first the middle of
/// its own cell when off the line to it; `goal` itself once in its cell.
pub fn waypoint(maze: &Maze, pos: Vec2, goal: Vec2) -> Vec2 {
    let here = cell_of(pos);
    let Some(next) = maze.next_step(here, cell_of(goal)) else {
        return goal;
    };
    let middle = cell_center(here);
    let off = if next.0 != here.0 {
        (pos.y - middle.y).abs()
    } else {
        (pos.x - middle.x).abs()
    };
    if off > LANE_SLACK {
        middle
    } else {
        cell_center(next)
    }
}
