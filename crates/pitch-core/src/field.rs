//! The ball in play: its flight, the nine fielders, the runners, throws,
//! and force and tag outs.
//!
//! The field frame is seen from above: home plate at the origin, `y`
//! feet out towards centre field, `x` feet towards first base (to the
//! right when drawn with home at the bottom), `z` feet up. Bases are 90
//! feet apart; the fence is [`FENCE`] feet from home all round.
//!
//! The fielders run themselves: the one who can reach the ball first
//! chases it (a human fielding team steers that one, [`Field::active`]),
//! the infielders and the catcher cover the bases, the rest go back to
//! their places. A fielder holding the ball puts out any runner heading
//! for the base he stands on (a force or a tag, the same here) or any
//! runner off a base he touches. Runners take the next base when they
//! can make it with time to spare, and must when the runner behind them
//! is coming; the batting side can send them all on, or call them all
//! back ([`Control::back`]).
//!
//! Ratings play here too ([`Field::set_skills`], [`Runner::speed`]): a
//! fielder's level sets how fast he runs, how hard he throws and how
//! seldom he boots a ball or throws it away ([`error_chance`]); a
//! runner's speed sets how fast he goes round. At most one error a play.
//!
//! A foul fly ([`Field::start_foul`]) is in play until it lands: caught,
//! the batter is out; dropped, it is just a foul.

use crate::V2;
use crate::roster::{LEVEL_AVG, LEVEL_MAX};

/// From one base to the next.
pub const BASE_DIST: f32 = 90.0;
/// Half a base's diagonal: first base is at (63.6, 63.6).
const HALF_DIAG: f32 = BASE_DIST * std::f32::consts::FRAC_1_SQRT_2;
/// The fence, all round, from home.
pub const FENCE: f32 = 330.0;
/// A ball must clear this height at the fence to be a home run.
pub const FENCE_HEIGHT: f32 = 10.0;
/// Pull of gravity, ft/step^2: about three and a half times the real
/// one, so a drive is in the air for about two seconds.
pub const GRAVITY: f32 = 0.03;
/// A ball in the air keeps this part of its speed each step: high
/// flies die short of the fence, only a ball met square leaves the park.
pub const AIR_KEEP: f32 = 0.997;
/// Bounces keep this part of the falling speed...
pub const BOUNCE: f32 = 0.4;
/// ...and this part of the ground speed on grass.
pub const BOUNCE_KEEP: f32 = 0.7;
/// On artificial turf a bounce keeps more of the ground speed.
pub const TURF_BOUNCE_KEEP: f32 = 0.85;
/// Falling slower than this, a bounce turns into a roll.
pub const ROLL_SPEED: f32 = 0.3;
/// A rolling ball loses this much speed a step on grass...
pub const ROLL_DRAG: f32 = 0.012;
/// ...and this much on turf: grounders run on further and faster.
pub const TURF_ROLL_DRAG: f32 = 0.006;
/// A ball meeting the fence comes back with this part of its speed.
pub const FENCE_BOUNCE: f32 = 0.3;
/// The bat meets the ball this high, this far in front of home.
pub const CONTACT_Z: f32 = 3.0;
pub const CONTACT_Y: f32 = 2.0;
/// A held ball is carried this high.
pub const HELD_Z: f32 = 4.0;

/// Fielders run this fast, ft/step (37 ft/s): slow enough that balls
/// find the gaps.
pub const FIELDER_SPEED: f32 = 0.62;
/// Runners run this fast: home to first in 100 steps (1.7 s).
pub const RUN_SPEED: f32 = 0.9;
/// Throws fly this fast, straight to the base.
pub const THROW_SPEED: f32 = 2.6;
/// A computer fielder holds the ball this long before throwing.
pub const THROW_DELAY: u32 = 8;
/// A fielder catches a ball passing this close...
pub const CATCH_REACH: f32 = 3.0;
/// ...and no higher than this.
pub const CATCH_HEIGHT: f32 = 9.0;
/// A fielder this close to a base stands on it.
pub const BASE_REACH: f32 = 4.0;
/// A fielder with the ball this close to a runner tags him.
pub const TAG_REACH: f32 = 4.0;
/// A runner takes an extra base only with this many steps to spare.
pub const RUN_MARGIN: f32 = 6.0;
/// Past this part of the way a runner decides whether to round the
/// base and keep going.
pub const ROUND_AT: f32 = 0.7;
/// A runner who sees he will be beaten turns back before this part of
/// the way.
pub const TURN_BACK: f32 = 0.5;
/// Steps of calm (ball held, nobody running) that end a play.
pub const SETTLE_STEPS: u32 = 30;
/// Steps of a ball's future path the fielders look at.
pub const PATH_STEPS: usize = 360;
/// A ball hit at this angle or higher is a fly: runners wait to see it
/// caught or dropped (22 degrees).
pub const FLY_ANGLE: f32 = 0.38;
/// A stealing runner has this part of the way done when the pitch is
/// thrown.
pub const STEAL_LEAD: f32 = 0.12;
/// A chaser keeps the ball unless another fielder is this many steps
/// quicker to it.
pub const SWITCH_MARGIN: f32 = 8.0;
/// The pitcher is still finishing his throw: he goes for a ball only
/// when he would beat everyone else to it by this many steps.
pub const PITCHER_LAG: f32 = 25.0;
/// Pushes below this on the stick do nothing.
pub const STICK_DEAD: f32 = 0.25;
/// Each fielding level above average makes a fielder this much faster
/// and his throws this much harder (0.84 to 1.16 times the average).
pub const RANGE_PER_LEVEL: f32 = 0.04;
/// Each speed level above average makes a runner this much faster (0.8
/// to 1.2 times [`RUN_SPEED`]).
pub const SPEED_PER_LEVEL: f32 = 0.05;
/// Chance a fielder of level 1 boots a ball he gets to; a level 9 one
/// boots a ninth as many ([`error_chance`]).
pub const ERROR_CHANCE: f32 = 0.03;
/// Chance a level 1 fielder throws the ball away, scaled the same way.
pub const THROW_ERROR_CHANCE: f32 = 0.02;
/// A booted ball rolls off at this speed, and the fielder who booted it
/// (or missed the bad throw) cannot pick it up for this many steps.
pub const BOBBLE_SPEED: f32 = 1.0;
pub const BOBBLE_STEPS: u32 = 30;
/// A bad throw rolls on past the base at this part of the throw's speed.
pub const WILD_THROW_KEEP: f32 = 0.35;

/// The chance (0 to 1) a fielder of `level` boots a ball, or with
/// `throw` throws one away. Every runner on his way when it happens is
/// safe at the base he runs to ([`Runner::safe`]).
pub fn error_chance(level: u8, throw: bool) -> f32 {
    let base = if throw {
        THROW_ERROR_CHANCE
    } else {
        ERROR_CHANCE
    };
    let level = level.clamp(1, LEVEL_MAX);
    base * f32::from(LEVEL_MAX + 1 - level) / f32::from(LEVEL_MAX)
}

/// How many times the average a rating of `level` makes something, with
/// `per_level` for each level away from the average.
pub fn skill(level: u8, per_level: f32) -> f32 {
    1.0 + (f32::from(level) - f32::from(LEVEL_AVG)) * per_level
}

/// The fielders, as indices into [`Field::fielders`].
pub const PITCHER: usize = 0;
pub const CATCHER: usize = 1;
pub const FIRST: usize = 2;
pub const SECOND: usize = 3;
pub const SHORT: usize = 4;
pub const THIRD: usize = 5;
pub const LEFT: usize = 6;
pub const CENTER: usize = 7;
pub const RIGHT: usize = 8;

/// Each fielder's place before the pitch.
pub const SPOTS: [V2; 9] = [
    V2::new(0.0, 60.5),
    V2::new(0.0, -6.0),
    V2::new(58.0, 82.0),
    V2::new(30.0, 134.0),
    V2::new(-30.0, 134.0),
    V2::new(-58.0, 82.0),
    V2::new(-150.0, 235.0),
    V2::new(0.0, 285.0),
    V2::new(150.0, 235.0),
];

/// Where base `b` is: 0 (and 4) home, 1 first, 2 second, 3 third.
pub fn base_pos(b: u8) -> V2 {
    match b % 4 {
        0 => V2::ZERO,
        1 => V2::new(HALF_DIAG, HALF_DIAG),
        2 => V2::new(0.0, 2.0 * HALF_DIAG),
        _ => V2::new(-HALF_DIAG, HALF_DIAG),
    }
}

/// The ball in the air or on the ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    pub pos: V2,
    pub z: f32,
    pub vel: V2,
    pub vz: f32,
    /// It has touched the ground since it was hit.
    pub bounced: bool,
}

/// What one step of flight met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flight {
    Air,
    /// It touched the ground.
    Ground,
    /// It hit the fence and came back.
    Fence,
    /// Over the fence on the fly: a home run.
    Gone,
}

impl Ball {
    /// The ball just off the bat.
    pub fn hit(speed: f32, launch: f32, spray: f32) -> Ball {
        let flat = speed * launch.cos();
        Ball {
            pos: V2::new(0.0, CONTACT_Y),
            z: CONTACT_Z,
            vel: V2::new(-spray.sin(), spray.cos()) * flat,
            vz: speed * launch.sin(),
            bounced: false,
        }
    }

    /// Whether it lies on the ground (rolling or still).
    pub fn rolling(&self) -> bool {
        self.z <= 0.0 && self.vz == 0.0
    }

    /// One step of flight, bounce or roll on grass or `turf`.
    pub fn fly(&mut self, turf: bool) -> Flight {
        if self.rolling() {
            let drag = if turf { TURF_ROLL_DRAG } else { ROLL_DRAG };
            let speed = self.vel.length();
            self.vel = self.vel.normalized() * (speed - drag).max(0.0);
        } else {
            self.vz = self.vz * AIR_KEEP - GRAVITY;
            self.vel = self.vel * AIR_KEEP;
        }
        self.pos += self.vel;
        self.z += self.vz;
        let mut flight = Flight::Air;
        if self.z <= 0.0 {
            self.z = 0.0;
            self.bounced = true;
            if self.vz < -ROLL_SPEED {
                let keep = if turf { TURF_BOUNCE_KEEP } else { BOUNCE_KEEP };
                self.vz = -self.vz * BOUNCE;
                self.vel = self.vel * keep;
            } else {
                self.vz = 0.0;
            }
            flight = Flight::Ground;
        }
        let r = self.pos.length();
        if r >= FENCE {
            if self.z > FENCE_HEIGHT && !self.bounced {
                return Flight::Gone;
            }
            let out = self.pos * (1.0 / r);
            let away = self.vel.dot(out);
            if away > 0.0 {
                self.vel = self.vel - out * (away * (1.0 + FENCE_BOUNCE));
            }
            self.pos = out * (FENCE - 0.5);
            flight = Flight::Fence;
        }
        flight
    }
}

/// Who has the ball.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Flying, bouncing or rolling free.
    Loose,
    /// In this fielder's glove.
    Held(usize),
    /// Thrown to a base.
    Thrown { to: u8 },
    /// Out of the park.
    Gone,
}

/// A runner on a base or between two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Runner {
    /// The base he left (or stands on).
    pub from: u8,
    /// The base he heads for (4 is home); the same as `from` standing.
    pub to: u8,
    /// Part of the way done, 0 to 1.
    pub t: f32,
    /// The base he was on when the ball was hit (he must go back to it
    /// if the ball is caught on the fly).
    pub start: u8,
    /// Must leave his base: the runner behind is coming.
    pub forced: bool,
    /// Waits on his base while a fly ball is in the air.
    pub hold: bool,
    /// The batter, running to first.
    pub batter: bool,
    /// Rounds the base he heads for and keeps going.
    pub round: bool,
    /// Safe at the base he heads for: he was running when a fielder
    /// erred.
    pub safe: bool,
    /// His running speed, ft/step.
    pub speed: f32,
}

impl Runner {
    /// An average runner standing on base `b`.
    pub fn on(b: u8) -> Runner {
        Runner::on_at(b, RUN_SPEED)
    }

    /// A runner of `speed` standing on base `b`.
    pub fn on_at(b: u8, speed: f32) -> Runner {
        Runner {
            from: b,
            to: b,
            t: 0.0,
            start: b,
            forced: false,
            hold: false,
            batter: false,
            round: false,
            safe: false,
            speed,
        }
    }

    /// Steps he takes from one base to the next.
    pub fn base_steps(&self) -> f32 {
        BASE_DIST / self.speed
    }

    pub fn running(&self) -> bool {
        self.from != self.to
    }

    pub fn pos(&self) -> V2 {
        base_pos(self.from).lerp(base_pos(self.to), self.t)
    }

    /// Steps to reach the base he heads for.
    pub fn left(&self) -> f32 {
        (1.0 - self.t) * self.base_steps()
    }

    /// Set off for base `to`.
    fn go(&mut self, to: u8) {
        self.to = to;
        self.t = 0.0;
        self.round = false;
    }

    /// Turn round to the base he came from.
    fn turn_back(&mut self) {
        std::mem::swap(&mut self.from, &mut self.to);
        self.t = 1.0 - self.t;
        self.round = false;
    }
}

/// What a step of play did, for the rules and the sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldEvent {
    /// A runner was put out; `forced` when he had to run (or was the
    /// batter heading for first).
    Out {
        batter: bool,
        forced: bool,
    },
    /// A runner crossed home.
    Run,
    /// A fielder caught the ball, on the fly or not.
    Caught {
        fly: bool,
    },
    Throw,
    /// The ball left the park on the fly.
    Gone,
    /// The ball hit the fence.
    Fence,
    /// A fielder booted the ball or threw it away.
    Error,
    /// A foul fly came down uncaught: a foul ball.
    FoulDrop,
}

/// What the human does with the fielding team or the runners this step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Control {
    /// The fielding team is the computer's.
    pub cpu_fields: bool,
    /// The human's stick for the active fielder (fielding), and the
    /// direction of a throw: right first, up second, left third, down
    /// home.
    pub stick: V2,
    /// The human throws.
    pub throw: bool,
    /// The human sends every runner on to the next base.
    pub go: bool,
    /// The human calls every runner back to the base he left.
    pub back: bool,
}

/// The base a stick points at: right first, up second, left third,
/// down home; `None` when it is not pushed.
pub fn base_toward(stick: V2) -> Option<u8> {
    if stick.length() < STICK_DEAD {
        return None;
    }
    Some(if stick.x.abs() >= stick.y.abs() {
        if stick.x > 0.0 { 1 } else { 3 }
    } else if stick.y > 0.0 {
        2
    } else {
        0
    })
}

/// The field during a play.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub ball: Ball,
    pub holding: Holding,
    pub fielders: [V2; 9],
    pub runners: Vec<Runner>,
    /// The fielder going for the loose ball.
    pub chaser: usize,
    /// Where and when (steps from now) the chaser meets the ball.
    pub meet: (V2, f32),
    /// A play is on.
    pub live: bool,
    /// The home park has artificial turf.
    pub turf: bool,
    /// Steps the ball has been in the holder's glove.
    pub held_for: u32,
    /// Steps of calm.
    pub quiet: u32,
    /// Each fielder's running speed and throwing speed, ft/step, and
    /// fielding level (for errors).
    pub range: [f32; 9],
    pub arm: [f32; 9],
    pub glove: [u8; 9],
    /// The batter's running speed, for the next ball in play.
    pub batter_speed: f32,
    /// Scales every error chance: 1 in a game (tests set 0 or raise it).
    pub error_odds: f32,
    /// Errors made this play.
    pub errors: u32,
    /// This play is a foul fly: caught it is an out, else a foul.
    pub foul: bool,
    /// The runners were called back: they take no base they are not
    /// forced to, until sent again.
    pub back: bool,
    /// The fielder who last threw.
    pub thrower: usize,
    /// A fielder who just booted the ball, and steps until he may pick
    /// it up.
    bobble: Option<(usize, u32)>,
    rng: fastrand::Rng,
}

impl Field {
    pub fn new(turf: bool) -> Field {
        Field {
            ball: Ball {
                pos: SPOTS[PITCHER],
                z: HELD_Z,
                ..Ball::default()
            },
            holding: Holding::Held(PITCHER),
            fielders: SPOTS,
            runners: Vec::new(),
            chaser: PITCHER,
            meet: (SPOTS[PITCHER], 0.0),
            live: false,
            turf,
            held_for: 0,
            quiet: 0,
            range: [FIELDER_SPEED; 9],
            arm: [THROW_SPEED; 9],
            glove: [LEVEL_AVG; 9],
            batter_speed: RUN_SPEED,
            error_odds: 1.0,
            errors: 0,
            foul: false,
            back: false,
            thrower: PITCHER,
            bobble: None,
            rng: fastrand::Rng::with_seed(0),
        }
    }

    /// Seed the lot that decides errors.
    pub fn seed(&mut self, seed: u64) {
        self.rng = fastrand::Rng::with_seed(seed);
    }

    /// Each fielder's fielding level (indexed like [`SPOTS`]): his
    /// range, arm and sure hands.
    pub fn set_skills(&mut self, gloves: [u8; 9]) {
        self.glove = gloves;
        for (i, &level) in gloves.iter().enumerate() {
            self.range[i] = FIELDER_SPEED * skill(level, RANGE_PER_LEVEL);
            self.arm[i] = THROW_SPEED * skill(level, RANGE_PER_LEVEL);
        }
    }

    /// Back to the places for the next pitch, the pitcher with the
    /// ball, runners kept on their bases; the skills and the lot stay.
    pub fn reset(&mut self) {
        let runners = std::mem::take(&mut self.runners);
        let mut fresh = Field::new(self.turf);
        fresh.range = self.range;
        fresh.arm = self.arm;
        fresh.glove = self.glove;
        fresh.batter_speed = self.batter_speed;
        fresh.error_odds = self.error_odds;
        fresh.rng = self.rng.clone();
        *self = fresh;
        self.runners = runners
            .into_iter()
            .filter(|r| !r.running())
            .map(|r| Runner::on_at(r.from, r.speed))
            .collect();
    }

    /// Whether a runner stands on base `b`.
    pub fn standing(&self, b: u8) -> bool {
        self.runners.iter().any(|r| !r.running() && r.from == b)
    }

    /// Whether someone stands on or heads for base `b`, other than
    /// runner `skip`.
    fn claimed(&self, b: u8, skip: usize) -> bool {
        self.runners
            .iter()
            .enumerate()
            .any(|(i, r)| i != skip && r.to == b)
    }

    /// The fielder the human steers: the one with the ball, else the
    /// chaser.
    pub fn active(&self) -> usize {
        match self.holding {
            Holding::Held(i) => i,
            _ => self.chaser,
        }
    }

    /// The ball is hit fair: runners set off (or wait on a fly), the
    /// batter runs for first.
    pub fn start_play(&mut self, ball: Ball, fly: bool) {
        self.ball = ball;
        self.holding = Holding::Loose;
        self.live = true;
        self.quiet = 0;
        self.held_for = 0;
        self.errors = 0;
        self.foul = false;
        self.back = false;
        // Forced: every runner with all the bases behind him filled.
        let mut forced = true;
        for b in 1..=3 {
            forced &= self.standing(b);
            for r in self.runners.iter_mut().filter(|r| r.from == b) {
                r.start = b;
                r.forced = forced;
                r.hold = fly;
                if !fly && r.forced && !r.running() {
                    r.go(b + 1);
                }
            }
        }
        self.runners.push(Runner {
            from: 0,
            to: 1,
            t: 0.0,
            start: 0,
            forced: true,
            hold: false,
            batter: true,
            round: false,
            safe: false,
            speed: self.batter_speed,
        });
        self.update_chaser(true);
    }

    /// A foul fly: the fielders go for it, the runners stay on their
    /// bases and the batter waits. Caught, he is out; once it lands
    /// (or leaves the park) it is a foul ball.
    pub fn start_foul(&mut self, ball: Ball) {
        self.ball = ball;
        self.holding = Holding::Loose;
        self.live = true;
        self.quiet = 0;
        self.held_for = 0;
        self.errors = 0;
        self.foul = true;
        self.back = false;
        for r in &mut self.runners {
            r.start = r.from;
            r.forced = false;
            r.hold = true;
        }
        self.update_chaser(true);
    }

    /// Runners told to steal set off as the pitch is thrown, with a lead.
    /// Runners whose next base is taken stay.
    pub fn start_steal(&mut self) {
        for i in (0..self.runners.len()).rev() {
            let r = self.runners[i];
            if r.running() {
                continue;
            }
            if !self.claimed(r.from + 1, i) {
                self.runners[i].go(r.from + 1);
                self.runners[i].t = STEAL_LEAD;
            }
        }
    }

    /// Stealing runners go back to their bases (a foul ball or a walk).
    pub fn cancel_steal(&mut self) {
        for r in &mut self.runners {
            if r.running() {
                *r = Runner::on_at(r.from, r.speed);
            }
        }
    }

    /// A steal play: the catcher has the ball and the runners are off.
    pub fn start_steal_play(&mut self) {
        self.holding = Holding::Held(CATCHER);
        self.live = true;
        self.quiet = 0;
        self.held_for = 0;
        self.errors = 0;
        self.foul = false;
        self.back = false;
        for r in &mut self.runners {
            r.start = r.from;
            r.forced = false;
            r.hold = false;
        }
    }

    pub fn someone_running(&self) -> bool {
        self.runners.iter().any(Runner::running)
    }

    /// The play is over: the ball is held or gone, nobody runs, and it
    /// has been calm a moment.
    pub fn done(&self) -> bool {
        match self.holding {
            Holding::Gone => true,
            Holding::Held(_) => !self.someone_running() && self.quiet >= SETTLE_STEPS,
            _ => false,
        }
    }

    /// Runners move along the base paths; one crossing home scores.
    pub fn move_runners(&mut self) -> Vec<FieldEvent> {
        let mut events = Vec::new();
        self.runners.retain_mut(|r| {
            if !r.running() {
                return true;
            }
            r.t += r.speed / BASE_DIST;
            if r.t < 1.0 {
                return true;
            }
            r.from = r.to;
            r.t = 0.0;
            r.forced = false;
            r.safe = false;
            if r.to >= 4 {
                events.push(FieldEvent::Run);
                return false;
            }
            if r.round {
                r.go(r.to + 1);
            }
            true
        });
        events
    }

    /// The ball's path from now on, if nobody touches it: (place,
    /// height) a step apart.
    pub fn path(&self) -> Vec<(V2, f32)> {
        let mut ghost = self.ball;
        let mut path = Vec::with_capacity(PATH_STEPS);
        for _ in 0..PATH_STEPS {
            if ghost.fly(self.turf) == Flight::Gone {
                break;
            }
            path.push((ghost.pos, ghost.z));
        }
        path
    }

    /// Where and how soon (steps) an average fielder at `from` can meet
    /// the ball on `path`: see [`Field::intercept_at`].
    pub fn intercept(path: &[(V2, f32)], from: V2) -> (V2, f32) {
        Field::intercept_at(path, from, FIELDER_SPEED)
    }

    /// Where and how soon (steps) a fielder at `from` running at `speed`
    /// can meet the ball on `path`: the first catchable point he can
    /// reach in time, else its end.
    pub fn intercept_at(path: &[(V2, f32)], from: V2, speed: f32) -> (V2, f32) {
        for (k, &(at, z)) in path.iter().enumerate() {
            let steps = (k + 1) as f32;
            let need = ((at - from).length() - CATCH_REACH + 1.0).max(0.0) / speed;
            if z <= CATCH_HEIGHT && need <= steps {
                return (at, steps);
            }
        }
        let end = path.last().map_or(from, |p| p.0);
        (end, path.len() as f32 + (end - from).length() / speed)
    }

    /// Pick the fielder who reaches the loose ball first (keeping the
    /// one going unless another is clearly quicker).
    fn update_chaser(&mut self, fresh: bool) {
        let mut path = self.path();
        if self.foul {
            // Only the flight counts: once down it is a foul ball.
            let landing = path.iter().position(|p| p.1 <= 0.0);
            path.truncate(landing.map_or(path.len(), |k| k + 1));
        }
        let meets: Vec<(V2, f32)> = self
            .fielders
            .iter()
            .enumerate()
            .map(|(i, &f)| {
                let (at, steps) = Field::intercept_at(&path, f, self.range[i]);
                (
                    at,
                    if i == PITCHER {
                        steps + PITCHER_LAG
                    } else {
                        steps
                    },
                )
            })
            .collect();
        let best = (0..9)
            .min_by(|&a, &b| meets[a].1.total_cmp(&meets[b].1))
            .unwrap_or(PITCHER);
        if fresh || meets[best].1 + SWITCH_MARGIN < meets[self.chaser].1 {
            self.chaser = best;
        }
        self.meet = meets[self.chaser];
    }

    /// The base each fielder covers, if any.
    pub fn cover(&self) -> [Option<u8>; 9] {
        let busy = match self.holding {
            Holding::Held(i) => Some(i),
            Holding::Loose => Some(self.chaser),
            _ => None,
        };
        let mut cover = [None; 9];
        let mut assign = |base: u8, first: usize, spare: [usize; 2]| {
            let who = [first, spare[0], spare[1]]
                .into_iter()
                .find(|&i| Some(i) != busy && cover[i].is_none());
            if let Some(i) = who {
                cover[i] = Some(base);
            }
        };
        assign(0, CATCHER, [PITCHER, FIRST]);
        assign(1, FIRST, [PITCHER, SECOND]);
        assign(2, SECOND, [SHORT, PITCHER]);
        assign(3, THIRD, [SHORT, PITCHER]);
        cover
    }

    /// The fielder who takes a throw at base `b`: its cover, else the
    /// nearest.
    fn receiver(&self, b: u8) -> usize {
        let cover = self.cover();
        (0..9)
            .find(|&i| cover[i] == Some(b % 4))
            .unwrap_or_else(|| self.nearest(base_pos(b)))
    }

    fn nearest(&self, at: V2) -> usize {
        (0..9)
            .min_by(|&a, &b| {
                let da = (self.fielders[a] - at).length();
                let db = (self.fielders[b] - at).length();
                da.total_cmp(&db)
            })
            .unwrap_or(PITCHER)
    }

    /// Steps until the ball can be at base `b`, as things stand.
    pub fn ball_time_to(&self, b: u8) -> f32 {
        let at = base_pos(b);
        match self.holding {
            Holding::Held(i) => {
                let wait = THROW_DELAY.saturating_sub(self.held_for) as f32;
                wait + (self.fielders[i] - at).length() / self.arm[i]
            }
            Holding::Thrown { to } => {
                let target = base_pos(to);
                let speed = self.arm[self.thrower];
                ((self.ball.pos - target).length() + (target - at).length()) / speed
            }
            Holding::Loose => {
                let arm = self.arm[self.chaser];
                self.meet.1 + THROW_DELAY as f32 + (self.meet.0 - at).length() / arm
            }
            Holding::Gone => f32::INFINITY,
        }
    }

    /// The base the computer throws to: the lead runner it can beat
    /// there; else, from deep, the lead runner's base to stop him.
    pub fn best_throw(&self) -> Option<u8> {
        let Holding::Held(i) = self.holding else {
            return None;
        };
        let from = self.fielders[i];
        let arm = self.arm[i];
        let mut running: Vec<&Runner> = self.runners.iter().filter(|r| r.running()).collect();
        running.sort_by_key(|r| std::cmp::Reverse(r.to));
        let beats = running.iter().find(|r| {
            let base = base_pos(r.to);
            let throw = (from - base).length() / arm;
            (from - base).length() > BASE_REACH && throw + 2.0 < r.left()
        });
        if let Some(r) = beats {
            return Some(r.to % 4);
        }
        let deep = from.length() > 150.0;
        running
            .first()
            .filter(|_| deep)
            .map(|r| r.to % 4)
            .or((deep && running.is_empty()).then_some(2))
    }

    /// The batter's team runs on their own: forced runners go, others
    /// take the next base when it is safe or when told (`go`), and a
    /// runner about to be beaten turns back. Called back, they take only
    /// the bases they are forced to.
    fn run_bases(&mut self, go: bool) {
        let back = self.back;
        for i in 0..self.runners.len() {
            let r = self.runners[i];
            if r.running() {
                let forward = r.to > r.from;
                let beaten = self.ball_time_to(r.to) + 4.0 < r.left();
                let back_free = !self.claimed(r.from, i);
                if !r.forced && forward && r.t < TURN_BACK && beaten && back_free && !go {
                    self.runners[i].turn_back();
                } else if forward && r.to < 4 && r.t >= ROUND_AT && !r.round && !r.hold && !back {
                    let next = r.to + 1;
                    let need = r.left() + r.base_steps() + RUN_MARGIN;
                    let free = !self.claimed(next, i);
                    self.runners[i].round = free && (go || need < self.ball_time_to(next));
                }
                continue;
            }
            if r.hold {
                continue;
            }
            let next = r.from + 1;
            let pushed = self
                .runners
                .iter()
                .enumerate()
                .any(|(j, o)| j != i && o.running() && o.to == r.from);
            let free = !self.claimed(next, i);
            let safe = r.base_steps() + RUN_MARGIN < self.ball_time_to(next);
            if pushed || free && !back && (go || safe) {
                self.runners[i].go(next);
            }
        }
    }

    /// Every runner heading on who is not forced turns back to the base
    /// he left, if it is free.
    fn retreat(&mut self) {
        self.back = true;
        for i in 0..self.runners.len() {
            let r = self.runners[i];
            if r.running() && r.to > r.from && !r.forced && !self.claimed(r.from, i) {
                self.runners[i].turn_back();
            }
        }
    }

    /// The ball was caught on the fly: the batter is out and every
    /// runner goes back to the base he started from.
    fn tag_up(&mut self) -> Vec<FieldEvent> {
        let mut events = Vec::new();
        self.runners.retain(|r| {
            if r.batter {
                events.push(FieldEvent::Out {
                    batter: true,
                    forced: false,
                });
            }
            !r.batter
        });
        for r in &mut self.runners {
            r.hold = false;
            r.forced = false;
            if r.running() && r.to > r.start && r.from == r.start {
                r.turn_back();
            }
        }
        events
    }

    /// Outs made by the fielder holding the ball: a runner heading for
    /// the base he stands on, or off a base and within his reach.
    fn put_outs(&mut self) -> Vec<FieldEvent> {
        let Holding::Held(i) = self.holding else {
            return Vec::new();
        };
        let glove = self.fielders[i];
        let mut events = Vec::new();
        self.runners.retain(|r| {
            if !r.running() || r.safe {
                return true;
            }
            let on_base = (glove - base_pos(r.to)).length() <= BASE_REACH;
            let tagged = (glove - r.pos()).length() <= TAG_REACH;
            if on_base || tagged {
                events.push(FieldEvent::Out {
                    batter: r.batter && r.from == 0,
                    forced: r.forced && r.to > r.from,
                });
                return false;
            }
            true
        });
        events
    }

    /// Move each fielder: the human's one by stick, the chaser to the
    /// ball, base covers to their bases, the rest to their places.
    fn move_fielders(&mut self, control: Control) {
        let cover = self.cover();
        let active = self.active();
        let human = !control.cpu_fields && control.stick.length() >= STICK_DEAD;
        for i in 0..9 {
            let at = self.fielders[i];
            let goal = if human && i == active {
                at + control.stick.clamped(1.0) * 100.0
            } else if self.holding == Holding::Held(i) {
                at
            } else if self.holding == Holding::Loose && i == self.chaser {
                self.meet.0
            } else if let Some(b) = cover[i] {
                base_pos(b)
            } else {
                SPOTS[i]
            };
            let way = goal - at;
            let pos = at + way.clamped(self.range[i]);
            let r = pos.length();
            self.fielders[i] = if r > FENCE - 2.0 {
                pos * ((FENCE - 2.0) / r)
            } else {
                pos
            };
        }
    }

    /// One step of a live play.
    pub fn step(&mut self, control: Control) -> Vec<FieldEvent> {
        let mut events = Vec::new();
        if !self.live {
            return events;
        }
        if let Some((i, left)) = self.bobble {
            self.bobble = (left > 1).then_some((i, left - 1));
        }
        if control.back {
            self.retreat();
        }
        if control.go {
            self.back = false;
        }
        match self.holding {
            Holding::Loose => {
                let before = self.ball;
                let flight = self.ball.fly(self.turf);
                if self.foul {
                    if let Some(i) = self.catcher_of(before) {
                        // Caught: from here it is an ordinary ball, and
                        // the runners may tag up and go.
                        self.foul = false;
                        for r in &mut self.runners {
                            r.hold = false;
                        }
                        self.holding = Holding::Held(i);
                        self.held_for = 0;
                        events.push(FieldEvent::Caught { fly: true });
                        events.push(FieldEvent::Out {
                            batter: true,
                            forced: false,
                        });
                    } else if flight != Flight::Air {
                        self.live = false;
                        events.push(FieldEvent::FoulDrop);
                        return events;
                    } else {
                        self.update_chaser(false);
                    }
                } else {
                    match flight {
                        Flight::Gone => {
                            self.holding = Holding::Gone;
                            self.live = false;
                            events.push(FieldEvent::Gone);
                            return events;
                        }
                        Flight::Fence => events.push(FieldEvent::Fence),
                        _ => {}
                    }
                    if self.ball.bounced {
                        for r in &mut self.runners {
                            r.hold = false;
                        }
                    }
                    if let Some(i) = self.catcher_of(before) {
                        if self.boots(i, false) {
                            events.push(self.bobble_ball(i, None));
                        } else {
                            self.holding = Holding::Held(i);
                            self.held_for = 0;
                            let fly = !self.ball.bounced;
                            events.push(FieldEvent::Caught { fly });
                            if fly {
                                events.extend(self.tag_up());
                            }
                        }
                    } else {
                        self.update_chaser(false);
                    }
                }
            }
            Holding::Thrown { to } => {
                let target = base_pos(to);
                let way = target - self.ball.pos;
                let speed = self.arm[self.thrower];
                if way.length() <= speed {
                    let i = self.receiver(to);
                    if self.boots(self.thrower, true) {
                        self.ball.pos = target;
                        let past = way.normalized() * (speed * WILD_THROW_KEEP);
                        events.push(self.bobble_ball(i, Some(past)));
                    } else {
                        self.fielders[i] = target;
                        self.holding = Holding::Held(i);
                        self.held_for = 0;
                        events.push(FieldEvent::Caught { fly: false });
                    }
                } else {
                    self.ball.pos += way.normalized() * speed;
                    self.ball.z = HELD_Z + 2.0;
                }
            }
            Holding::Held(_) | Holding::Gone => {}
        }
        self.move_fielders(control);
        if let Holding::Held(i) = self.holding {
            self.ball.pos = self.fielders[i];
            self.ball.z = HELD_Z;
            self.ball.vel = V2::ZERO;
            self.ball.vz = 0.0;
            self.held_for += 1;
        }
        self.run_bases(control.go);
        events.extend(self.move_runners());
        events.extend(self.put_outs());
        if let Holding::Held(i) = self.holding {
            let throw = if control.cpu_fields {
                (self.held_for >= THROW_DELAY)
                    .then(|| self.best_throw())
                    .flatten()
            } else if control.throw {
                base_toward(control.stick)
                    .or_else(|| self.best_throw())
                    .or(Some(1))
            } else {
                None
            };
            if let Some(b) = throw
                && (self.fielders[i] - base_pos(b)).length() > BASE_REACH
            {
                self.holding = Holding::Thrown { to: b };
                self.thrower = i;
                events.push(FieldEvent::Throw);
            }
        }
        let calm = matches!(self.holding, Holding::Held(_)) && !self.someone_running();
        self.quiet = if calm { self.quiet + 1 } else { 0 };
        events
    }

    /// Whether fielder `i` boots the ball (or with `throw` throws it
    /// away) this time: by lot, at most once a play.
    fn boots(&mut self, i: usize, throw: bool) -> bool {
        let chance = error_chance(self.glove[i], throw) * self.error_odds;
        self.errors == 0 && chance > 0.0 && self.rng.f32() < chance
    }

    /// An error: the ball gets away from fielder `i`, rolling on with
    /// `vel` (past a base) or off at random (booted), and every runner
    /// may go.
    fn bobble_ball(&mut self, i: usize, vel: Option<V2>) -> FieldEvent {
        self.errors += 1;
        self.bobble = Some((i, BOBBLE_STEPS));
        self.holding = Holding::Loose;
        let angle = self.rng.f32() * std::f32::consts::TAU;
        self.ball.vel = vel.unwrap_or(V2::new(angle.cos(), angle.sin()) * BOBBLE_SPEED);
        self.ball.z = 0.0;
        self.ball.vz = 0.0;
        self.ball.bounced = true;
        for r in &mut self.runners {
            r.hold = false;
            r.safe = r.running();
        }
        self.update_chaser(true);
        FieldEvent::Error
    }

    /// The fielder who catches the ball on its last step from `before`,
    /// if any: low enough and passing within reach (not one who just
    /// booted it).
    fn catcher_of(&self, before: Ball) -> Option<usize> {
        let motion = self.ball.pos - before.pos;
        let bobbled = self.bobble.map(|(i, _)| i);
        (0..9)
            .filter(|&i| Some(i) != bobbled)
            .filter_map(|i| {
                let f = self.fielders[i];
                let along = if motion.dot(motion) > 0.0 {
                    ((f - before.pos).dot(motion) / motion.dot(motion)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let at = before.pos + motion * along;
                let z = before.z + (self.ball.z - before.z) * along;
                let gap = (f - at).length();
                (gap <= CATCH_REACH && z <= CATCH_HEIGHT).then_some((i, gap))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}
