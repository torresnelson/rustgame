//! Hoops rules with no engine code: fast 2-on-2 arcade basketball on a
//! side-view court. Players 0 and 1 are team 0 (the player's, attacking
//! the right hoop), 2 and 3 team 1 (the computer's, attacking the left).
//! The person steers one player of team 0, always the one with the ball
//! when the team has it; [`ai`] plays the other three.
//!
//! Coordinates are court pixels: `x` along the court from the left
//! baseline, `z` across it from the far sideline towards the viewer,
//! `h` up from the floor. Every speed is per 1/60 s step.
//!
//! - Two actions: pass (or, on defence, steal) and shoot. Shoot jumps;
//!   with the ball, holding it rises into a jump shot that leaves the
//!   hand when the button is let go, best at the top of the jump
//!   ([`timing_quality`]). The odds ([`shot_chance`]) fall with
//!   distance, rise with good timing and a hot hand, and drop when a
//!   defender is close; the roll decides the arc, and [`ball`] flies it
//!   off rim and board. Beyond [`THREE_RANGE`] a basket counts 3.
//! - Close to the rim ([`DUNK_RANGE`], or [`TURBO_DUNK_RANGE`] on turbo)
//!   shoot is a dunk: a big leap, a slam that shakes the board and
//!   flashes the screen, 2 points unless blocked on the way up.
//! - Turbo ([`TURBO_MAX`]) burns while held for speed, higher jumps,
//!   better steals and long dunks, and fills again when let go.
//! - Three baskets in a row by one player make them hot
//!   ([`HOT_STREAK`]): better shots and a ball on fire until the other
//!   team scores.
//! - Four quarters of [`QUARTER_STEPS`], overtime on a tie, and a shot
//!   clock ([`SHOT_CLOCK_STEPS`]) that hands the ball over when it runs
//!   out. No fouls and no goaltending.

pub mod ai;
pub mod ball;

pub use ai::{Brain, Skill};
pub use ball::{Net, launch};

use std::ops::{Add, AddAssign, Mul, Sub};

/// The court: 640 px long and 280 px across.
pub const COURT_W: f32 = 640.0;
pub const COURT_D: f32 = 280.0;
/// Each rim's centre is this far in from its baseline, half-way across.
pub const HOOP_INSET: f32 = 48.0;
pub const HOOP_Z: f32 = COURT_D / 2.0;
/// The rim's height and radius: 18 px across, so a 6 px ball has room.
pub const RIM_H: f32 = 64.0;
pub const RIM_R: f32 = 9.0;
/// The rim's own thickness, added to the ball's radius for contacts.
pub const RIM_THICK: f32 = 1.0;
/// The board stands this far behind the back of the rim.
pub const BOARD_GAP: f32 = 4.0;
/// The board's height span and half its width across the court.
pub const BOARD_LOW: f32 = RIM_H - 4.0;
pub const BOARD_HIGH: f32 = RIM_H + 30.0;
pub const BOARD_HALF: f32 = 30.0;
pub const BALL_R: f32 = 3.0;

/// The ball's fall per step squared.
pub const BALL_GRAVITY: f32 = 0.2;
/// Speed kept off the rim, the board and the floor.
pub const RIM_BOUNCE: f32 = 0.55;
pub const BOARD_BOUNCE: f32 = 0.6;
pub const FLOOR_BOUNCE: f32 = 0.62;
/// Speed kept along the floor per bounce and per rolling substep.
pub const FLOOR_FRICTION: f32 = 0.97;

/// A basket from further than this (feet to the rim's floor point)
/// counts 3.
pub const THREE_RANGE: f32 = 130.0;
/// Inside this a shot is as good as it gets.
pub const CLOSE_RANGE: f32 = 56.0;
/// The far end of the odds curve: shots from here or further are long
/// heaves.
pub const LONG_RANGE: f32 = 300.0;
/// Shoot with the ball this close to the rim dunks...
pub const DUNK_RANGE: f32 = 34.0;
/// ...and this close with turbo held and enough in the meter.
pub const TURBO_DUNK_RANGE: f32 = 80.0;
/// A dunk's leap takes this many steps plus one per two px of run-up.
pub const DUNK_STEPS: u32 = 30;
/// Feet height at the slam: the hands are well over the rim.
pub const DUNK_FEET: f32 = RIM_H - HAND_H + 8.0;
/// The dunker slams from this far in front of the rim's centre.
pub const DUNK_REACH: f32 = 6.0;

/// Opponents on the floor keep this far apart (centre to centre): a
/// body in the way.
pub const BODY: f32 = 12.0;
/// Running speed; with the ball a little less.
pub const RUN_SPEED: f32 = 1.9;
pub const DRIBBLE_SLOW: f32 = 0.92;
/// Pushes on the stick below this do nothing.
pub const STICK_DEAD: f32 = 0.15;
/// Turbo: the meter, what holding it burns and what resting refills
/// (a full meter lasts about two seconds), and its speed boost.
pub const TURBO_MAX: f32 = 100.0;
pub const TURBO_DRAIN: f32 = 0.9;
pub const TURBO_REGEN: f32 = 0.3;
pub const TURBO_BOOST: f32 = 1.5;
/// A turbo jump goes this much higher and costs this much.
pub const TURBO_JUMP: f32 = 1.12;
pub const TURBO_JUMP_COST: f32 = 8.0;
/// A long turbo dunk costs this much of the meter.
pub const TURBO_DUNK_COST: f32 = 20.0;

/// A jump's take-off speed and the players' gravity: about 34 px high,
/// 40 steps in the air.
pub const JUMP_SPEED: f32 = 3.2;
pub const PLAYER_GRAVITY: f32 = 0.16;
/// [`Player::air`] at the top of a jump: the perfect moment to let go.
pub const PEAK_AIR: u32 = 21;
/// Let go this many steps either side of the peak and it is perfect.
pub const PERFECT_WINDOW: u32 = 2;
/// Horizontal speed kept on take-off: shooters go up nearly straight.
pub const JUMP_CARRY: f32 = 0.6;
pub const SHOT_CARRY: f32 = 0.25;
/// The hands' height over the feet, and how high a player can reach
/// for a ball over the feet.
pub const HAND_H: f32 = 30.0;
pub const REACH: f32 = 38.0;

/// Shot odds: the best base chance (close in), at the arc, and the most
/// a perfect release adds (times the base).
pub const CLOSE_CHANCE: f32 = 0.92;
pub const ARC_CHANCE: f32 = 0.5;
pub const DEEP_CHANCE: f32 = 0.42;
pub const HEAVE_CHANCE: f32 = 0.06;
pub const PERFECT_BONUS: f32 = 0.1;
/// How much a defender right on the shooter takes off, and from how far
/// a defender bothers a shot at all.
pub const CONTEST_PENALTY: f32 = 0.3;
pub const CONTEST_RANGE: f32 = 24.0;
/// Baskets in a row that make a player hot, and what it adds to a shot.
pub const HOT_STREAK: u32 = 3;
pub const HOT_BONUS: f32 = 0.2;

/// Passes fly about this fast, to chest height.
pub const PASS_SPEED: f32 = 6.0;
pub const PASS_H: f32 = 22.0;
/// A pass's receiver catches it this close; anyone else this close
/// picks it off; a loose ball is picked up this close.
pub const CATCH_RANGE: f32 = 14.0;
pub const INTERCEPT_RANGE: f32 = 9.0;
pub const PICK_RANGE: f32 = 11.0;
/// A pass cannot be picked off in its first steps out of the hand.
pub const PASS_SAFE: u32 = 6;
/// A steal is tried this close to the ball handler and works this often
/// (more on turbo); then the stealer waits before the next try.
pub const STEAL_RANGE: f32 = 18.0;
pub const STEAL_CHANCE: f32 = 0.2;
pub const TURBO_STEAL: f32 = 0.12;
pub const STEAL_WAIT: u32 = 30;
/// A player who lost the ball cannot pick it up again for this long.
pub const FUMBLE_STEPS: u32 = 18;
/// A blocker reaches a ball this close (flat) and up to this high over
/// their feet; a rising shot can be blocked in its first steps only.
pub const BLOCK_REACH: f32 = 14.0;
pub const BLOCK_HANDS: f32 = 42.0;
pub const BLOCK_WINDOW: u32 = 14;
/// The chance of stuffing a jump shooter before the release, or a dunk.
pub const HELD_BLOCK: f32 = 0.5;
pub const DUNK_BLOCK: f32 = 0.5;

/// A dribble bounces from this high every this many steps.
pub const DRIBBLE_TOP: f32 = 14.0;
pub const DRIBBLE_STEPS: u32 = 16;
/// A loose ball landing faster than this thumps.
pub const BOUNCE_SOUND: f32 = 1.0;

/// Four quarters of two minutes; overtime is one.
pub const QUARTERS: u32 = 4;
pub const QUARTER_STEPS: u32 = 120 * 60;
pub const OVERTIME_STEPS: u32 = 60 * 60;
/// The shot clock: 18 s to shoot.
pub const SHOT_CLOCK_STEPS: u32 = 18 * 60;
/// Players stand still this long before play starts after a line-up.
pub const INBOUND_STEPS: u32 = 50;
/// After a basket or a violation the ball is dead this long.
pub const DEAD_STEPS: u32 = 70;
/// Between quarters.
pub const BREAK_STEPS: u32 = 150;
/// The board shakes and the screen flashes this long after a dunk; a
/// net sways after a basket.
pub const SHAKE_STEPS: u32 = 20;
pub const FLASH_STEPS: u32 = 6;
pub const NET_STEPS: u32 = 24;

/// A point or a speed on the court: `x` along, `z` across, `h` up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub z: f32,
    pub h: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, z: f32, h: f32) -> Self {
        Self { x, z, h }
    }

    pub fn dot(self, other: Vec3) -> f32 {
        self.x * other.x + self.z * other.z + self.h * other.h
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Length along the floor, ignoring height.
    pub fn flat(self) -> f32 {
        self.x.hypot(self.z)
    }

    /// Distance along the floor between two points.
    pub fn flat_distance(self, other: Vec3) -> f32 {
        (self - other).flat()
    }

    /// The floor direction of this vector, length 1 (zero if none).
    pub fn flat_unit(self) -> Vec3 {
        let length = self.flat();
        if length > 1e-5 {
            Vec3::new(self.x / length, self.z / length, 0.0)
        } else {
            Vec3::ZERO
        }
    }

    /// The same point on the floor.
    pub fn floor(self) -> Vec3 {
        Vec3::new(self.x, self.z, 0.0)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.z + o.z, self.h + o.h)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.z - o.z, self.h - o.h)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        Vec3::new(self.x * k, self.z * k, self.h * k)
    }
}

/// The centre of hoop 0 (left) or 1 (right), at rim height.
pub fn hoop_at(hoop: usize) -> Vec3 {
    let x = if hoop == 0 {
        HOOP_INSET
    } else {
        COURT_W - HOOP_INSET
    };
    Vec3::new(x, HOOP_Z, RIM_H)
}

/// Where a hoop's backboard stands along the court.
pub fn board_x(hoop: usize) -> f32 {
    let back = HOOP_INSET - RIM_R - BOARD_GAP;
    if hoop == 0 { back } else { COURT_W - back }
}

/// Which way is into the court from a hoop: +1 from the left one.
pub fn inward(hoop: usize) -> f32 {
    if hoop == 0 { 1.0 } else { -1.0 }
}

/// A player's team.
pub fn team_of(player: usize) -> usize {
    player / 2
}

/// The hoop a team shoots at: team 0 the right one.
pub fn attack_hoop(team: usize) -> usize {
    1 - team
}

/// The hoop a team defends.
pub fn home_hoop(team: usize) -> usize {
    team
}

/// How good a release is, from 0 to 1, by the steps since the jump
/// began: 1 within [`PERFECT_WINDOW`] of the top, falling to 0 a whole
/// rise away from it.
pub fn timing_quality(air: u32) -> f32 {
    let off = air.abs_diff(PEAK_AIR);
    if off <= PERFECT_WINDOW {
        return 1.0;
    }
    (1.0 - (off - PERFECT_WINDOW) as f32 / (PEAK_AIR - PERFECT_WINDOW) as f32).max(0.0)
}

/// The base chance of a shot from `distance` (px on the floor).
pub fn distance_chance(distance: f32) -> f32 {
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t.clamp(0.0, 1.0);
    if distance <= CLOSE_RANGE {
        CLOSE_CHANCE
    } else if distance <= THREE_RANGE {
        let t = (distance - CLOSE_RANGE) / (THREE_RANGE - CLOSE_RANGE);
        lerp(CLOSE_CHANCE, ARC_CHANCE, t)
    } else {
        let t = (distance - THREE_RANGE) / (LONG_RANGE - THREE_RANGE);
        lerp(DEEP_CHANCE, HEAVE_CHANCE, t)
    }
}

/// The chance a jump shot goes in: from `distance` with a release of
/// `timing` quality ([`timing_quality`]), `contest` (0 open to 1 a
/// defender in the face), a hot hand, and `aim` (the shooter's skill,
/// added). A perfect release from close in, open, never misses.
pub fn shot_chance(distance: f32, timing: f32, contest: f32, hot: bool, aim: f32) -> f32 {
    let release = if timing >= 1.0 {
        1.0 + PERFECT_BONUS
    } else {
        0.3 + 0.7 * timing
    };
    let mut chance = distance_chance(distance) * release - contest * CONTEST_PENALTY + aim;
    if hot {
        chance += HOT_BONUS;
    }
    chance.clamp(0.02, 1.0)
}

/// Points for a basket from `distance`.
pub fn points_from(distance: f32) -> u32 {
    if distance > THREE_RANGE { 3 } else { 2 }
}

/// Steps a shot from `distance` flies: longer shots hang longer.
pub fn flight_steps(distance: f32) -> u32 {
    (22.0 + distance / 7.0).round().clamp(24.0, 60.0) as u32
}

/// A person's (or the computer's) controls for one player this step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Run direction: `x` along the court, `z` towards the viewer, each
    /// -1 to 1.
    pub stick: (f32, f32),
    pub turbo: bool,
    /// Pass (with the ball) or steal (without), pressed this step.
    pub pass: bool,
    /// The shoot button, held: pressing it jumps (or dunks), letting it
    /// go releases a jump shot.
    pub shoot: bool,
}

/// A scripted dunk: the leap from `from` to the slam at `to`, then the
/// drop from the rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dunk {
    pub from: Vec3,
    pub to: Vec3,
    pub step: u32,
    pub steps: u32,
    pub hoop: usize,
    pub slammed: bool,
}

impl Dunk {
    /// The step the ball goes down through the hoop.
    pub fn slam_step(&self) -> u32 {
        self.steps * 7 / 10
    }

    /// Where the dunker's feet are now.
    pub fn feet(&self) -> Vec3 {
        let slam = self.slam_step() as f32;
        let s = self.step as f32;
        if s <= slam {
            let t = s / slam;
            let across = self.from + (self.to - self.from) * t;
            Vec3::new(
                across.x,
                across.z,
                DUNK_FEET * (1.0 - (1.0 - t) * (1.0 - t)),
            )
        } else {
            let t = (s - slam) / (self.steps as f32 - slam);
            Vec3::new(self.to.x, self.to.z, DUNK_FEET * (1.0 - t * t))
        }
    }
}

/// One of the four players.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    /// Feet: `h` above the floor while in the air.
    pub pos: Vec3,
    pub vel: Vec3,
    /// 1 facing right, -1 left.
    pub facing: f32,
    pub turbo: f32,
    /// Burning turbo this step (for drawing).
    pub burning: bool,
    /// Steps since the jump began, 0 on the floor.
    pub air: u32,
    /// Went up with the ball for a jump shot.
    pub shooting: bool,
    /// Already tried to block in this jump.
    pub tried_block: bool,
    pub dunk: Option<Dunk>,
    pub steal_wait: u32,
    /// Lost the ball a moment ago: cannot pick it up yet.
    pub fumble: u32,
    /// Baskets in a row.
    pub streak: u32,
    pub hot: bool,
    /// Distance run, for the stride of the legs.
    pub stride: f32,
    /// The shoot button was held last step.
    pub held_shoot: bool,
}

impl Player {
    pub fn new(pos: Vec3, facing: f32) -> Self {
        Self {
            pos,
            vel: Vec3::ZERO,
            facing,
            turbo: TURBO_MAX,
            burning: false,
            air: 0,
            shooting: false,
            tried_block: false,
            dunk: None,
            steal_wait: 0,
            fumble: 0,
            streak: 0,
            hot: false,
            stride: 0.0,
            held_shoot: false,
        }
    }

    /// Off the floor: jumping or dunking.
    pub fn airborne(&self) -> bool {
        self.air > 0 || self.dunk.is_some()
    }

    /// Mid-dunk and not yet slammed.
    pub fn rising_dunk(&self) -> bool {
        self.dunk.is_some_and(|d| !d.slammed)
    }
}

/// A shot in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub shooter: usize,
    pub hoop: usize,
    pub points: u32,
    /// Rolled as a make: it will drop through.
    pub make: bool,
    /// Touched the rim or the board: anyone may rebound it.
    pub rim: bool,
    /// Thrown by a hot shooter: the ball is on fire.
    pub hot: bool,
}

/// Where the ball is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BallState {
    Held(usize),
    Shot(Shot),
    Pass {
        from: usize,
        to: usize,
    },
    Loose,
    /// Going down through the net after a basket.
    Through,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    /// The centre.
    pub pos: Vec3,
    pub vel: Vec3,
    pub state: BallState,
    /// Steps since it was last thrown or knocked.
    pub age: u32,
    /// Steps into the dribble.
    pub dribble: u32,
}

/// Something worth a banner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Basket {
        player: usize,
        points: u32,
        dunk: bool,
    },
    /// This player is hot.
    Hot(usize),
    /// This player took the ball off the other team.
    Steal(usize),
    /// This player blocked a shot or a dunk.
    Block(usize),
    /// This team ran out the shot clock.
    ShotClock(usize),
    /// This period ended.
    PeriodOver(u32),
    Overtime,
    Final,
}

/// Something to hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Dribble,
    Jump,
    Shoot,
    Pass,
    Swish,
    Rim,
    Board,
    Dunk,
    Steal,
    Block,
    Bounce,
    Buzzer,
    Whistle,
    Hot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Lined up, standing still before play.
    Inbound {
        left: u32,
    },
    Live,
    /// After a basket or a violation; then `next` takes the ball.
    Dead {
        left: u32,
        next: usize,
    },
    /// Between periods.
    Break {
        left: u32,
    },
    Over,
}

/// A game.
#[derive(Clone, Debug)]
pub struct Match {
    pub players: [Player; 4],
    pub ball: Ball,
    pub score: [u32; 2],
    /// 1 to 4, then overtimes.
    pub period: u32,
    /// Steps left in the period.
    pub clock: u32,
    pub shot_clock: u32,
    /// The team with (or last with) the ball.
    pub offense: usize,
    pub phase: Phase,
    /// The team 0 player the person steers.
    pub human: usize,
    /// The computer team's level, from 1.
    pub level: u32,
    pub shake: u32,
    pub flash: u32,
    /// Each net's sway after a basket.
    pub nets: [u32; 2],
    pub steps: u64,
    brains: [Brain; 4],
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
    events: Vec<Event>,
    /// Steps since the last rim clang, so a rattle clangs once.
    since_rim: u32,
}

impl Match {
    pub fn new(seed: u64, level: u32) -> Self {
        let mut m = Self {
            players: std::array::from_fn(|p| {
                Player::new(Vec3::ZERO, 1.0 - 2.0 * team_of(p) as f32)
            }),
            ball: Ball {
                pos: Vec3::ZERO,
                vel: Vec3::ZERO,
                state: BallState::Loose,
                age: 0,
                dribble: 0,
            },
            score: [0; 2],
            period: 0,
            clock: 0,
            shot_clock: SHOT_CLOCK_STEPS,
            offense: 0,
            phase: Phase::Over,
            human: 0,
            level: level.max(1),
            shake: 0,
            flash: 0,
            nets: [0; 2],
            steps: 0,
            brains: std::array::from_fn(|p| Brain::new(seed ^ ((p as u64 + 1) * 0x9E37_79B9))),
            rng: fastrand::Rng::with_seed(seed),
            sounds: Vec::new(),
            events: Vec::new(),
            since_rim: 99,
        };
        m.next_period();
        m
    }

    /// How the computer plays player `p`: its level for team 1, a steady
    /// partner for team 0.
    pub fn skill(&self, p: usize) -> Skill {
        if team_of(p) == 1 {
            Skill::level(self.level)
        } else {
            Skill::PARTNER
        }
    }

    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The player with the ball, if any.
    pub fn holder(&self) -> Option<usize> {
        match self.ball.state {
            BallState::Held(p) => Some(p),
            _ => None,
        }
    }

    /// The ball burns: held by a hot player or shot by one.
    pub fn on_fire(&self) -> bool {
        match self.ball.state {
            BallState::Held(p) => self.players[p].hot,
            BallState::Shot(shot) => shot.hot,
            _ => false,
        }
    }

    /// The winning team once the game is over.
    pub fn winner(&self) -> Option<usize> {
        (self.phase == Phase::Over && self.score[0] != self.score[1])
            .then(|| usize::from(self.score[1] > self.score[0]))
    }

    /// One 1/60 s step. `input` steers the person's player; `None` lets
    /// the computer play all four.
    pub fn step(&mut self, input: Option<Input>) {
        self.steps += 1;
        self.shake = self.shake.saturating_sub(1);
        self.flash = self.flash.saturating_sub(1);
        self.since_rim = self.since_rim.saturating_add(1);
        for net in &mut self.nets {
            *net = net.saturating_sub(1);
        }
        match self.phase {
            Phase::Over => {}
            Phase::Break { left } => {
                if left > 1 {
                    self.phase = Phase::Break { left: left - 1 };
                } else {
                    self.next_period();
                }
            }
            Phase::Inbound { left } => {
                if let Some(input) = input {
                    self.players[self.human].held_shoot = input.shoot;
                }
                self.place_ball();
                self.phase = if left > 1 {
                    Phase::Inbound { left: left - 1 }
                } else {
                    Phase::Live
                };
            }
            Phase::Dead { left, next } => {
                for p in 0..4 {
                    self.act(p, Input::default());
                }
                self.move_players();
                self.move_ball();
                self.place_ball();
                if left > 1 {
                    self.phase = Phase::Dead {
                        left: left - 1,
                        next,
                    };
                } else if self.clock == 0 {
                    self.end_period();
                } else {
                    self.line_up(next);
                }
            }
            Phase::Live => self.live(input),
        }
    }

    fn live(&mut self, input: Option<Input>) {
        let mut brains = std::mem::take(&mut self.brains);
        let inputs: [Input; 4] = std::array::from_fn(|p| match input {
            Some(input) if p == self.human => input,
            _ => ai::decide(self, p, &mut brains[p]),
        });
        self.brains = brains;
        for (p, input) in inputs.into_iter().enumerate() {
            self.act(p, input);
        }
        self.move_players();
        if self.phase == Phase::Live {
            self.blocks();
            self.move_ball();
        }
        if self.phase == Phase::Live {
            self.catch_ball();
            self.clocks();
        }
        self.place_ball();
    }

    /// Hand the ball to player `p`.
    pub fn give(&mut self, p: usize) {
        let team = team_of(p);
        if team != self.offense {
            self.offense = team;
            self.shot_clock = SHOT_CLOCK_STEPS;
        }
        self.ball.state = BallState::Held(p);
        self.ball.age = 0;
        self.players[p].shooting = false;
        if team == 0 {
            self.steer(p);
        } else {
            // On defence the person takes whoever is nearer the ball.
            let ball = self.players[p].pos;
            let nearest = (0..2)
                .min_by(|&a, &b| {
                    let da = self.players[a].pos.flat_distance(ball);
                    let db = self.players[b].pos.flat_distance(ball);
                    da.total_cmp(&db)
                })
                .unwrap_or(0);
            self.steer(nearest);
        }
    }

    /// The person takes player `p`, keeping the shoot button's state so a
    /// held button does not count as a new press.
    fn steer(&mut self, p: usize) {
        if p != self.human {
            let held = self.players[self.human].held_shoot;
            self.players[p].held_shoot = held;
            self.human = p;
        }
    }

    /// Line both teams up with `team` to take the ball from its own end.
    pub fn line_up(&mut self, team: usize) {
        let own = hoop_at(home_hoop(team)).x;
        let dir = inward(home_hoop(team));
        let spots = [
            (110.0, HOOP_Z + 50.0),
            (170.0, HOOP_Z - 70.0),
            (190.0, HOOP_Z + 40.0),
            (230.0, HOOP_Z - 60.0),
        ];
        let order = [team * 2, team * 2 + 1, (1 - team) * 2, (1 - team) * 2 + 1];
        for (k, &p) in order.iter().enumerate() {
            let (along, z) = spots[k];
            let facing = if k < 2 { dir } else { -dir };
            let turbo = self.players[p].turbo;
            let (streak, hot) = (self.players[p].streak, self.players[p].hot);
            self.players[p] = Player {
                turbo,
                streak,
                hot,
                ..Player::new(Vec3::new(own + dir * along, z, 0.0), facing)
            };
        }
        self.offense = team;
        self.shot_clock = SHOT_CLOCK_STEPS;
        self.give(team * 2);
        self.ball.vel = Vec3::ZERO;
        self.ball.dribble = 0;
        self.place_ball();
        self.phase = Phase::Inbound {
            left: INBOUND_STEPS,
        };
    }

    fn next_period(&mut self) {
        self.period += 1;
        self.clock = if self.period <= QUARTERS {
            QUARTER_STEPS
        } else {
            OVERTIME_STEPS
        };
        self.line_up(((self.period - 1) % 2) as usize);
    }

    fn end_period(&mut self) {
        self.sounds.push(Sound::Buzzer);
        self.events.push(Event::PeriodOver(self.period));
        if self.period >= QUARTERS && self.score[0] != self.score[1] {
            self.phase = Phase::Over;
            self.events.push(Event::Final);
        } else {
            if self.period >= QUARTERS {
                self.events.push(Event::Overtime);
            }
            self.phase = Phase::Break { left: BREAK_STEPS };
        }
    }

    /// Player `p`'s controls for this step: run, turbo, pass or steal,
    /// jump, shoot or dunk.
    fn act(&mut self, p: usize, input: Input) {
        let pressed = input.shoot && !self.players[p].held_shoot;
        let released = !input.shoot && self.players[p].held_shoot;
        let speed = RUN_SPEED
            * if team_of(p) == 1 {
                self.skill(p).speed
            } else {
                1.0
            };
        let holding = self.ball.state == BallState::Held(p);
        let player = &mut self.players[p];
        player.held_shoot = input.shoot;
        player.steal_wait = player.steal_wait.saturating_sub(1);
        player.fumble = player.fumble.saturating_sub(1);
        player.burning = false;
        if player.dunk.is_some() {
            return;
        }
        if player.air > 0 {
            if holding && player.shooting && released {
                self.release(p);
            } else if holding && input.pass {
                self.pass(p);
            }
            return;
        }
        let (mut sx, mut sz) = input.stick;
        let push = sx.hypot(sz);
        if push < STICK_DEAD {
            (sx, sz) = (0.0, 0.0);
        } else if push > 1.0 {
            (sx, sz) = (sx / push, sz / push);
        }
        let moving = sx != 0.0 || sz != 0.0;
        let burn = input.turbo && player.turbo > 0.0;
        player.burning = burn && moving;
        if player.burning {
            player.turbo = (player.turbo - TURBO_DRAIN).max(0.0);
        } else if !input.turbo {
            player.turbo = (player.turbo + TURBO_REGEN).min(TURBO_MAX);
        }
        let speed = speed
            * if player.burning { TURBO_BOOST } else { 1.0 }
            * if holding { DRIBBLE_SLOW } else { 1.0 };
        player.vel = Vec3::new(sx * speed, sz * speed, 0.0);
        if sx.abs() > 0.2 {
            player.facing = sx.signum();
        } else if holding {
            player.facing = inward(home_hoop(team_of(p)));
        }
        if input.pass {
            if holding {
                self.pass(p);
            } else {
                self.steal(p, burn);
            }
        }
        if pressed {
            if holding {
                self.shoot(p, burn);
            } else {
                self.jump(p, burn, JUMP_CARRY);
            }
        }
    }

    fn jump(&mut self, p: usize, turbo: bool, carry: f32) {
        let player = &mut self.players[p];
        let mut speed = JUMP_SPEED;
        if turbo && player.turbo >= TURBO_JUMP_COST {
            player.turbo -= TURBO_JUMP_COST;
            speed *= TURBO_JUMP;
        }
        player.vel = Vec3::new(player.vel.x * carry, player.vel.z * carry, speed);
        player.air = 1;
        player.tried_block = false;
        self.sounds.push(Sound::Jump);
    }

    /// Shoot pressed with the ball on the floor: a dunk in range, else up
    /// for a jump shot.
    fn shoot(&mut self, p: usize, turbo: bool) {
        let hoop = attack_hoop(team_of(p));
        let centre = hoop_at(hoop);
        let player = &self.players[p];
        let distance = player.pos.flat_distance(centre);
        let long = turbo && player.turbo >= TURBO_DUNK_COST && distance <= TURBO_DUNK_RANGE;
        if distance <= DUNK_RANGE || long {
            let toward = (centre - player.pos).flat_unit();
            let to = centre.floor() - toward * DUNK_REACH;
            let player = &mut self.players[p];
            if distance > DUNK_RANGE {
                player.turbo -= TURBO_DUNK_COST;
            }
            player.facing = if toward.x >= 0.0 { 1.0 } else { -1.0 };
            player.dunk = Some(Dunk {
                from: player.pos,
                to,
                step: 0,
                steps: DUNK_STEPS + (distance / 2.0) as u32,
                hoop,
                slammed: false,
            });
            player.tried_block = false;
            self.sounds.push(Sound::Jump);
        } else {
            self.jump(p, false, SHOT_CARRY);
            self.players[p].shooting = true;
        }
    }

    /// How much the nearest defender bothers player `p`'s shot, 0 to 1.
    pub fn contest(&self, p: usize) -> f32 {
        let me = &self.players[p];
        let other = 1 - team_of(p);
        (other * 2..other * 2 + 2)
            .map(|q| {
                let them = &self.players[q];
                let close = 1.0 - me.pos.flat_distance(them.pos) / CONTEST_RANGE;
                close.max(0.0) * if them.airborne() { 1.0 } else { 0.6 }
            })
            .fold(0.0, f32::max)
    }

    /// Let the jump shot go: roll it by the odds and send the ball on the
    /// arc of a make or a miss.
    fn release(&mut self, p: usize) {
        let team = team_of(p);
        let hoop = attack_hoop(team);
        let centre = hoop_at(hoop);
        let player = &self.players[p];
        let distance = player.pos.flat_distance(centre);
        let from = Vec3::new(player.pos.x, player.pos.z, player.pos.h + HAND_H + 2.0);
        let behind = (from.x - board_x(hoop)) * inward(hoop) < BALL_R + 2.0;
        let aim = if team == 1 { self.skill(p).aim } else { 0.0 };
        let chance = shot_chance(
            distance,
            timing_quality(player.air),
            self.contest(p),
            player.hot,
            aim,
        );
        let make = !behind && self.rng.f32() < chance;
        self.release_as(p, make);
    }

    /// Let player `p`'s jump shot go as a make or a miss.
    pub fn release_as(&mut self, p: usize, make: bool) {
        let hoop = attack_hoop(team_of(p));
        let centre = hoop_at(hoop);
        let player = &mut self.players[p];
        let distance = player.pos.flat_distance(centre);
        let from = Vec3::new(player.pos.x, player.pos.z, player.pos.h + HAND_H + 2.0);
        player.shooting = false;
        if !make {
            player.streak = 0;
        }
        let hot = player.hot;
        let to = if make {
            centre
        } else {
            self.miss_target(centre, from)
        };
        self.ball.pos = from;
        self.ball.vel = launch(from, to, flight_steps(distance));
        self.ball.age = 0;
        self.ball.state = BallState::Shot(Shot {
            shooter: p,
            hoop,
            points: points_from(distance),
            make,
            rim: false,
            hot,
        });
        self.sounds.push(Sound::Shoot);
    }

    /// Where a missed shot is aimed: the front, back or side of the rim.
    fn miss_target(&mut self, centre: Vec3, from: Vec3) -> Vec3 {
        let toward = (centre - from).flat_unit();
        let side = Vec3::new(-toward.z, toward.x, 0.0);
        let roll = self.rng.f32();
        if roll < 0.4 {
            centre - toward * RIM_R + Vec3::new(0.0, 0.0, 1.5)
        } else if roll < 0.75 {
            centre + toward * (RIM_R - 0.5) + Vec3::new(0.0, 0.0, BALL_R + 0.5)
        } else {
            let sign = if self.rng.bool() { 1.0 } else { -1.0 };
            centre + side * (RIM_R * sign) + Vec3::new(0.0, 0.0, 1.5)
        }
    }

    /// Throw the ball to the teammate's hands (they stop to take it).
    fn pass(&mut self, p: usize) {
        let q = p ^ 1;
        let from = self.ball.pos;
        let mate = self.players[q].pos;
        let steps = (from.flat_distance(mate) / PASS_SPEED).ceil().max(6.0);
        let to = Vec3::new(mate.x, mate.z, PASS_H);
        self.ball.vel = launch(from, to, steps as u32);
        self.ball.age = 0;
        self.ball.state = BallState::Pass { from: p, to: q };
        self.players[p].shooting = false;
        self.sounds.push(Sound::Pass);
    }

    /// Reach in for the ball: it pops loose some of the time.
    fn steal(&mut self, p: usize, turbo: bool) {
        let Some(h) = self.holder() else {
            return;
        };
        if team_of(h) == team_of(p) || self.players[p].steal_wait > 0 {
            return;
        }
        let gap = self.players[p].pos.flat_distance(self.players[h].pos);
        if gap > STEAL_RANGE || self.players[h].airborne() {
            return;
        }
        self.players[p].steal_wait = STEAL_WAIT;
        let chance = STEAL_CHANCE + if turbo { TURBO_STEAL } else { 0.0 };
        if self.rng.f32() >= chance {
            return;
        }
        let away = (self.players[p].pos - self.players[h].pos).flat_unit();
        let z = (self.rng.f32() - 0.5) * 1.2;
        self.ball.vel = Vec3::new(away.x * 1.6, away.z * 1.6 + z, 2.2);
        self.ball.state = BallState::Loose;
        self.ball.age = 0;
        self.players[h].fumble = FUMBLE_STEPS;
        self.sounds.push(Sound::Steal);
        self.events.push(Event::Steal(p));
    }

    fn move_players(&mut self) {
        let mut slam = None;
        let mut landed = None;
        for (p, player) in self.players.iter_mut().enumerate() {
            if let Some(mut dunk) = player.dunk {
                dunk.step += 1;
                let feet = dunk.feet();
                player.vel = feet - player.pos;
                player.pos = feet;
                if !dunk.slammed && dunk.step >= dunk.slam_step() {
                    dunk.slammed = true;
                    slam = Some(p);
                }
                player.dunk = (dunk.step < dunk.steps).then_some(dunk);
                if player.dunk.is_none() {
                    player.pos.h = 0.0;
                    player.vel = Vec3::ZERO;
                }
                continue;
            }
            if player.air > 0 {
                player.pos += player.vel;
                player.vel.h -= PLAYER_GRAVITY;
                player.air += 1;
                if player.pos.h <= 0.0 {
                    player.pos.h = 0.0;
                    player.vel = Vec3::ZERO;
                    player.air = 0;
                    if player.shooting {
                        landed = Some(p);
                    }
                }
            } else {
                player.pos += player.vel;
                player.stride += player.vel.flat();
            }
            player.pos.x = player.pos.x.clamp(10.0, COURT_W - 10.0);
            player.pos.z = player.pos.z.clamp(0.0, COURT_D);
        }
        self.bump();
        if let Some(p) = landed {
            if self.ball.state == BallState::Held(p) {
                // Held too long: it goes up anyway, badly.
                self.release(p);
            }
            self.players[p].shooting = false;
        }
        if let Some(p) = slam
            && self.ball.state == BallState::Held(p)
            && self.phase == Phase::Live
        {
            let hoop = attack_hoop(team_of(p));
            self.ball.pos = hoop_at(hoop) + Vec3::new(0.0, 0.0, 2.0);
            self.ball.vel = Vec3::new(0.0, 0.0, -2.5);
            self.shake = SHAKE_STEPS;
            self.flash = FLASH_STEPS;
            self.basket(p, 2, true, hoop);
        }
    }

    /// Players on the floor are bodies: opponents closer than [`BODY`]
    /// push each other apart, so a defender in the way stops a drive.
    fn bump(&mut self) {
        let (ours, theirs) = self.players.split_at_mut(2);
        for a in ours.iter_mut() {
            for b in theirs.iter_mut() {
                if a.airborne() || b.airborne() {
                    continue;
                }
                let gap = b.pos - a.pos;
                let distance = gap.flat();
                if distance >= BODY {
                    continue;
                }
                let away = if distance > 1e-3 {
                    gap.flat_unit()
                } else {
                    Vec3::new(1.0, 0.0, 0.0)
                };
                let push = away * ((BODY - distance) / 2.0);
                a.pos = a.pos - push;
                b.pos += push;
                for player in [&mut *a, &mut *b] {
                    player.pos.x = player.pos.x.clamp(10.0, COURT_W - 10.0);
                    player.pos.z = player.pos.z.clamp(0.0, COURT_D);
                }
            }
        }
    }

    /// Airborne defenders swat rising shots and stuff shooters and dunkers
    /// they reach.
    fn blocks(&mut self) {
        for b in 0..4 {
            let blocker = &self.players[b];
            if blocker.air == 0 || blocker.tried_block {
                continue;
            }
            let reach = |ball: Vec3| {
                blocker.pos.flat_distance(ball) <= BLOCK_REACH
                    && ball.h <= blocker.pos.h + BLOCK_HANDS
                    && ball.h >= blocker.pos.h + HAND_H * 0.5
            };
            let victim = match self.ball.state {
                BallState::Shot(shot)
                    if team_of(shot.shooter) != team_of(b)
                        && !shot.rim
                        && self.ball.vel.h > 0.0
                        && self.ball.age < BLOCK_WINDOW =>
                {
                    reach(self.ball.pos).then_some((shot.shooter, 1.0))
                }
                BallState::Held(h) if team_of(h) != team_of(b) => {
                    let them = &self.players[h];
                    let chance = if them.rising_dunk() {
                        DUNK_BLOCK
                    } else if them.shooting {
                        HELD_BLOCK
                    } else {
                        0.0
                    };
                    (chance > 0.0 && reach(self.ball.pos)).then_some((h, chance))
                }
                _ => None,
            };
            let Some((victim, chance)) = victim else {
                continue;
            };
            self.players[b].tried_block = true;
            if self.rng.f32() < chance {
                self.block(b, victim);
                return;
            }
        }
    }

    fn block(&mut self, b: usize, victim: usize) {
        let dir = inward(home_hoop(team_of(b)));
        let z = (self.rng.f32() - 0.5) * 1.6;
        self.ball.vel = Vec3::new(dir * 2.4, z, 1.0);
        self.ball.state = BallState::Loose;
        self.ball.age = 0;
        let them = &mut self.players[victim];
        them.shooting = false;
        them.streak = 0;
        them.fumble = FUMBLE_STEPS;
        if them.dunk.take().is_some() {
            // Knocked out of the dunk: drop from where they are.
            them.air = PEAK_AIR;
            them.vel = Vec3::ZERO;
        }
        self.sounds.push(Sound::Block);
        self.events.push(Event::Block(b));
    }

    fn move_ball(&mut self) {
        let net = match self.ball.state {
            BallState::Held(_) => return,
            BallState::Shot(shot) if shot.make => Net::Make(shot.hoop),
            BallState::Through => Net::Off,
            _ => Net::Miss,
        };
        let contacts = ball::fly(&mut self.ball.pos, &mut self.ball.vel, net);
        self.ball.age += 1;
        if contacts.rim || contacts.board {
            if let BallState::Shot(shot) = &mut self.ball.state {
                shot.rim = true;
            }
            if self.since_rim > 6 {
                self.sounds.push(if contacts.rim {
                    Sound::Rim
                } else {
                    Sound::Board
                });
            }
            self.since_rim = 0;
        }
        if let (Some(hoop), BallState::Shot(shot)) = (contacts.scored, self.ball.state) {
            self.basket(shot.shooter, shot.points, false, hoop);
            return;
        }
        if let Some(speed) = contacts.floor {
            if speed > BOUNCE_SOUND {
                self.sounds.push(Sound::Bounce);
            }
            if matches!(self.ball.state, BallState::Shot(_) | BallState::Pass { .. }) {
                self.ball.state = BallState::Loose;
            }
        }
    }

    /// The nearest player in reach takes a loose ball, a pass or a
    /// rebound.
    fn catch_ball(&mut self) {
        let ball = self.ball.pos;
        let rebound = match self.ball.state {
            BallState::Loose | BallState::Pass { .. } => false,
            BallState::Shot(shot) if shot.rim => true,
            BallState::Shot(_) if self.ball.vel.h < 0.0 && ball.h < RIM_H - 12.0 => false,
            _ => return,
        };
        let mut best: Option<(usize, f32)> = None;
        for (p, player) in self.players.iter().enumerate() {
            if player.dunk.is_some() || player.fumble > 0 {
                continue;
            }
            let range = match self.ball.state {
                BallState::Pass { from, .. } if p == from && self.ball.age < 10 => continue,
                BallState::Pass { from, .. } if team_of(p) == team_of(from) => CATCH_RANGE,
                BallState::Pass { .. } if self.ball.age < PASS_SAFE => continue,
                BallState::Pass { .. } => INTERCEPT_RANGE,
                _ => PICK_RANGE,
            };
            let gap = player.pos.flat_distance(ball);
            let reach = ball.h <= player.pos.h + REACH;
            if gap <= range && reach && best.is_none_or(|(_, g)| gap < g) {
                best = Some((p, gap));
            }
        }
        let Some((p, _)) = best else {
            return;
        };
        if let BallState::Pass { from, .. } = self.ball.state
            && team_of(from) != team_of(p)
        {
            self.sounds.push(Sound::Steal);
            self.events.push(Event::Steal(p));
        }
        if rebound && team_of(p) == self.offense {
            // An offensive rebound off the rim: a fresh shot clock.
            self.shot_clock = SHOT_CLOCK_STEPS;
        }
        self.give(p);
    }

    fn clocks(&mut self) {
        self.clock = self.clock.saturating_sub(1);
        let in_flight = matches!(self.ball.state, BallState::Shot(_))
            || self.players.iter().any(Player::rising_dunk);
        if self.clock == 0 && !in_flight {
            self.end_period();
            return;
        }
        if matches!(self.ball.state, BallState::Held(_) | BallState::Pass { .. }) {
            self.shot_clock = self.shot_clock.saturating_sub(1);
            if self.shot_clock == 0 {
                self.violation();
            }
        }
    }

    /// The shot clock ran out: the ball goes to the other team.
    fn violation(&mut self) {
        let team = self.offense;
        self.sounds.push(Sound::Whistle);
        self.events.push(Event::ShotClock(team));
        self.ball.state = BallState::Loose;
        self.ball.vel = Vec3::ZERO;
        self.phase = Phase::Dead {
            left: DEAD_STEPS,
            next: 1 - team,
        };
    }

    /// A basket by `shooter` at `hoop`.
    fn basket(&mut self, shooter: usize, points: u32, dunk: bool, hoop: usize) {
        let team = team_of(shooter);
        self.score[team] += points;
        for q in (1 - team) * 2..(1 - team) * 2 + 2 {
            self.players[q].streak = 0;
            self.players[q].hot = false;
        }
        let player = &mut self.players[shooter];
        player.streak += 1;
        let heated = player.streak >= HOT_STREAK && !player.hot;
        player.hot |= heated;
        self.events.push(Event::Basket {
            player: shooter,
            points,
            dunk,
        });
        self.sounds
            .push(if dunk { Sound::Dunk } else { Sound::Swish });
        if heated {
            self.events.push(Event::Hot(shooter));
            self.sounds.push(Sound::Hot);
        }
        self.nets[hoop] = NET_STEPS;
        self.ball.state = BallState::Through;
        self.ball.vel = Vec3::new(
            self.ball.vel.x * 0.15,
            self.ball.vel.z * 0.15,
            self.ball.vel.h.min(-1.0),
        );
        self.phase = Phase::Dead {
            left: DEAD_STEPS,
            next: 1 - team,
        };
    }

    /// Put a held ball in the hands: bouncing at the side on the floor,
    /// over the head in the air.
    fn place_ball(&mut self) {
        let BallState::Held(p) = self.ball.state else {
            return;
        };
        let player = &self.players[p];
        if player.airborne() {
            self.ball.dribble = 0;
            self.ball.pos = Vec3::new(
                player.pos.x + player.facing * 3.0,
                player.pos.z,
                player.pos.h + HAND_H + 2.0,
            );
        } else {
            let k = self.ball.dribble % DRIBBLE_STEPS;
            let down = 1.0 - 2.0 * k as f32 / DRIBBLE_STEPS as f32;
            self.ball.pos = Vec3::new(
                player.pos.x + player.facing * 7.0,
                player.pos.z + 3.0,
                BALL_R + DRIBBLE_TOP * down.abs(),
            );
            if k == DRIBBLE_STEPS / 2 {
                self.sounds.push(Sound::Dribble);
            }
            self.ball.dribble += 1;
        }
        self.ball.vel = player.vel;
    }
}

#[cfg(test)]
mod tests;
