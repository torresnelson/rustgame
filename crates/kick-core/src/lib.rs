//! Kick rules with no engine code: 5-a-side indoor soccer on a pitch
//! walled by boards, so the ball never goes out of play. Each side has a
//! keeper and four outfield players; team 0 is the human's, team 1 the
//! computer's. The human works the team 0 player nearest the ball
//! ([`Match::controlled`], switched automatically); everyone else is
//! played by [`ai`].
//!
//! All speeds are per 1/60 s step; positions are pitch pixels, origin at
//! the top-left corner of the pitch, `x` along its length from goal line
//! to goal line, `y` across it, growing downwards. The ball also has a
//! height `z` above the grass.
//!
//! - **Dribbling**: the player with the ball ([`Match::owner`]) keeps it
//!   [`FOOT`] px in front of them, turning with them at once.
//! - **Pass / tackle**: with the ball, a ground pass to the teammate most
//!   nearly in the facing direction, hit just hard enough to reach them
//!   ([`pass_speed`]); without it, a slide tackle that pokes the ball away
//!   and knocks down whoever it hits.
//! - **Shoot**: held to charge ([`CHARGE_STEPS`]), released to shoot as
//!   hard as charged; for [`AFTERTOUCH_STEPS`] after the shot the stick
//!   curls it sideways ([`CURL`]) or, pulled back, lifts it ([`LIFT`]).
//! - **Goals** count when the ball's centre crosses the goal line between
//!   the posts under the crossbar ([`CROSSBAR`]); anything else rebounds
//!   off the boards or the posts.
//! - **Keepers** guard the line between ball and goal, dive at shots they
//!   cannot reach standing, catch slow ones and parry hard ones.
//! - **Time**: two halves of [`HALF_STEPS`]; ends change at half time and
//!   every goal is followed by a kick-off for the side that conceded.

pub mod ai;

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

pub use ai::{Intent, Skill, skill};

/// The pitch from goal line to goal line.
pub const LENGTH: f32 = 560.0;
/// The pitch from board to board.
pub const WIDTH: f32 = 336.0;
/// The goal mouth, post centre to post centre.
pub const GOAL_WIDTH: f32 = 72.0;
/// The `y` of the upper and lower posts.
pub const GOAL_TOP: f32 = (WIDTH - GOAL_WIDTH) / 2.0;
pub const GOAL_BOTTOM: f32 = (WIDTH + GOAL_WIDTH) / 2.0;
/// How deep the net goes behind the goal line.
pub const GOAL_DEPTH: f32 = 16.0;
/// A ball this high or higher goes over the bar.
pub const CROSSBAR: f32 = 18.0;
pub const POST_RADIUS: f32 = 2.0;
/// The keeper's area: a half circle of this radius round the goal's
/// middle. Keepers catch only inside it.
pub const AREA_RADIUS: f32 = 70.0;
/// The centre circle; at a kick-off the other side waits outside it.
pub const CENTER_RADIUS: f32 = 40.0;

/// Players per side, keeper first.
pub const TEAM_SIZE: usize = 5;
pub const PLAYERS: usize = 2 * TEAM_SIZE;
/// A player's body, a circle on the grass.
pub const PLAYER_RADIUS: f32 = 5.0;
/// A ball higher than this flies over an outfield player.
pub const PLAYER_HEIGHT: f32 = 14.0;
/// Top running speed: 90 px a second, the pitch in about six seconds.
pub const RUN_SPEED: f32 = 1.5;
/// With the ball at the feet, a little slower.
pub const DRIBBLE_SPEED: f32 = 1.35;
/// How fast a player's velocity turns to the one wanted: full speed from
/// standing in five steps.
pub const ACCEL: f32 = 0.3;

pub const BALL_RADIUS: f32 = 2.5;
/// The ball's speed kept each step it rolls on the grass: a ball rolls
/// `v / (1 - FRICTION)`, 40 times its speed, before it stops.
pub const FRICTION: f32 = 0.975;
/// The ball's speed kept each step in the air.
pub const AIR_DRAG: f32 = 0.995;
/// Pulls a lofted ball down, px per step squared.
pub const GRAVITY: f32 = 0.12;
/// A falling ball bounces up with this part of its speed.
pub const BOUNCE_Z: f32 = 0.45;
/// The ball comes off the boards and posts with this part of its speed.
pub const BOARD_BOUNCE: f32 = 0.6;
/// The net soaks up most of the ball's speed.
pub const NET_DAMP: f32 = 0.2;
/// Off the boards at this speed or more, the ball knocks audibly.
pub const KNOCK_SPEED: f32 = 2.0;
/// The ball moves at most this far between two contact checks.
pub const MAX_SUBSTEP: f32 = 2.0;

/// The ball at a dribbler's feet, this far in front of their centre.
pub const FOOT: f32 = PLAYER_RADIUS + BALL_RADIUS + 1.5;
/// A player whose centre comes this close to a low ball reaches it.
pub const CONTROL_RADIUS: f32 = PLAYER_RADIUS + BALL_RADIUS + 2.5;
/// Faster than this, a ball glances off an outfield player instead of
/// being trapped.
pub const TRAP_SPEED: f32 = 5.0;
/// A player who just kicked or lost the ball cannot touch it again for
/// this many steps.
pub const KICK_LOCK: u32 = 12;
/// A ball just won cannot be taken back for this many steps.
pub const PROTECT_STEPS: u32 = 30;

/// Slowest and hardest passes.
pub const PASS_MIN: f32 = 2.5;
pub const PASS_MAX: f32 = 6.0;
/// A pass is hit to arrive at about this speed.
pub const PASS_ARRIVE: f32 = 1.2;
/// The farthest teammate a pass looks for.
pub const PASS_RANGE: f32 = 200.0;
/// A pass goes to a teammate within this cosine of the facing direction
/// (about 50 degrees either side); with none, it is played into space.
pub const PASS_CONE: f32 = 0.64;
/// A pass into space.
pub const LOOSE_PASS: f32 = 4.0;
/// The weakest (a tap) and hardest (fully charged) shots.
pub const SHOT_MIN: f32 = 4.5;
pub const SHOT_MAX: f32 = 8.0;
/// Upward speed of a fully charged shot: it rises about 8 px, under the
/// bar unless lifted.
pub const SHOT_LIFT: f32 = 1.4;
/// Steps of holding shoot for a full charge (two thirds of a second).
pub const CHARGE_STEPS: u32 = 40;
/// Steps after a shot in which the stick bends it.
pub const AFTERTOUCH_STEPS: u32 = 30;
/// Sideways pull of a full push across the shot, px per step squared:
/// about 40 px of bend over the after-touch.
pub const CURL: f32 = 0.09;
/// Upward pull of a full pull back against the shot, per step.
pub const LIFT: f32 = 0.09;

/// A slide starts this fast, slows by [`SLIDE_DECAY`] a step and lasts
/// [`SLIDE_STEPS`]: about 40 px along the grass.
pub const SLIDE_SPEED: f32 = 2.8;
pub const SLIDE_DECAY: f32 = 0.95;
pub const SLIDE_STEPS: u32 = 24;
/// A slide pokes the ball away this fast.
pub const TACKLE_KICK: f32 = 3.5;
/// Getting up after a slide or a dive.
pub const GETUP_STEPS: u32 = 16;
/// On the grass after being slid into.
pub const DOWN_STEPS: u32 = 40;

/// A keeper standing reaches a ball this far from their centre; diving,
/// [`DIVE_REACH`] (both times the keeper's skill).
pub const KEEPER_REACH: f32 = 7.0;
pub const DIVE_REACH: f32 = 8.0;
/// A dive: at most this fast, for this many steps (at most 28 px).
/// A keeper dives only as fast as it takes to meet the ball's line.
pub const DIVE_SPEED: f32 = 2.0;
pub const DIVE_STEPS: u32 = 14;
/// Slower shots are caught; harder ones are parried.
pub const CATCH_SPEED: f32 = 6.0;
/// A keeper with the ball rolls it out after this many steps.
pub const KEEPER_HOLD: u32 = 45;
/// How far off the goal line a keeper stands.
pub const KEEPER_LINE: f32 = 12.0;

/// A half: 60 s of play.
pub const HALF_STEPS: u32 = 3600;
/// Players wait this long at a kick-off before the whistle.
pub const KICKOFF_STEPS: u32 = 60;
/// After a goal, the celebration lasts this long.
pub const GOAL_STEPS: u32 = 150;
/// Half time lasts this long.
pub const BREAK_STEPS: u32 = 120;
/// Control switches to a teammate only when they are this much nearer
/// the ball, so it does not flicker between two.
pub const SWITCH_MARGIN: f32 = 12.0;

/// How far (canvas px) a thumb moves from where it landed to push the
/// virtual stick all the way.
pub const STICK_RADIUS: f32 = 30.0;
/// Pushes below this part of the way do nothing.
pub const STICK_DEAD: f32 = 0.2;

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

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn distance(self, other: Vec2) -> f32 {
        (self - other).length()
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

    /// A quarter turn clockwise on screen.
    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    /// Turned `angle` radians clockwise on screen.
    pub fn rotated(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        Vec2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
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

/// A virtual thumbstick's push from where the thumb landed to where it
/// is: up to length 1, nothing under [`STICK_DEAD`].
pub fn stick_tilt(start: Vec2, at: Vec2) -> Vec2 {
    let tilt = ((at - start) * (1.0 / STICK_RADIUS)).clamped(1.0);
    if tilt.length() < STICK_DEAD {
        Vec2::ZERO
    } else {
        tilt
    }
}

/// The speed to roll the ball `distance` px so it arrives at about
/// [`PASS_ARRIVE`]: on the grass it loses `1 - FRICTION` of its speed a
/// step, so it covers `(v0 - v_end) / (1 - FRICTION)`.
pub fn pass_speed(distance: f32) -> f32 {
    (distance * (1.0 - FRICTION) + PASS_ARRIVE).clamp(PASS_MIN, PASS_MAX)
}

/// A steady pseudo-random number in `0..1` for step `steps` and player
/// `i`: the computer's small choices, the same every run.
pub fn noise(steps: u64, i: usize) -> f32 {
    let mut x = steps
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((i as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// The side of player `i`.
pub const fn team_of(i: usize) -> usize {
    i / TEAM_SIZE
}

/// Whether player `i` is a keeper.
pub const fn is_keeper(i: usize) -> bool {
    i.is_multiple_of(TEAM_SIZE)
}

/// What a player is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// On their feet, running where they like.
    Run,
    /// Sliding along `dir`, `left` steps to go.
    Slide { left: u32, dir: Vec2 },
    /// A keeper diving at `vel`.
    Dive { left: u32, vel: Vec2 },
    /// On the grass, getting up.
    Down { left: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    /// A unit vector the way they face.
    pub facing: Vec2,
    pub action: Action,
    /// Steps before they can touch the ball again.
    pub lock: u32,
    /// Distance run, for drawing their legs.
    pub run: f32,
}

impl Player {
    pub fn new(pos: Vec2, facing: Vec2) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            facing,
            action: Action::Run,
            lock: 0,
            run: 0.0,
        }
    }

    /// On their feet.
    pub fn up(&self) -> bool {
        self.action == Action::Run
    }

    /// Where the ball sits when they have it.
    pub fn foot(&self) -> Vec2 {
        self.pos + self.facing * FOOT
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Height above the grass.
    pub z: f32,
    pub vz: f32,
}

impl Ball {
    pub fn speed(&self) -> f32 {
        self.vel.length()
    }
}

/// Where the match is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Lined up, the ball at the centre spot with `team`'s forward.
    KickOff {
        left: u32,
        team: usize,
    },
    Play,
    /// `team` scored; the next kick-off is the other side's.
    Goal {
        left: u32,
        team: usize,
    },
    HalfTime {
        left: u32,
    },
    FullTime,
}

/// The human's input for one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// Where to run, up to length 1.
    pub stick: Vec2,
    /// Pass or tackle, pressed this step.
    pub pass: bool,
    /// Shoot, held.
    pub shoot: bool,
}

/// Something to hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A pass or a touch.
    Kick,
    /// A shot.
    Shot,
    /// A slide tackle or the ball won.
    Tackle,
    /// The keeper got to it.
    Save,
    /// The ball rang off a post.
    Post,
    /// The ball knocked hard off the boards.
    Board,
    /// A kick-off.
    Whistle,
    /// Half time or full time: a long whistle.
    LongWhistle,
    Goal,
}

/// What a step did, for the game to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The whistle went and play started.
    KickOff,
    /// That team scored.
    Goal(usize),
    HalfTime,
    FullTime,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub players: [Player; PLAYERS],
    pub ball: Ball,
    /// The player with the ball at their feet (or a keeper holding it).
    pub owner: Option<usize>,
    /// Steps the owner has had it.
    pub held: u32,
    /// The ball is in the net behind the goal line at this `x` side
    /// (0 or [`LENGTH`]).
    pub in_net: Option<f32>,
    /// The player a pass in flight is meant for.
    pub pass_target: Option<usize>,
    /// The team 0 player the human works.
    pub controlled: usize,
    /// Steps shoot has been held with the ball.
    pub charge: u32,
    /// Steps left in which the human's stick bends the last shot, and
    /// the shot's direction.
    pub aftertouch: u32,
    pub shot_dir: Vec2,
    pub score: [u32; 2],
    /// 1 or 2.
    pub half: u32,
    /// Steps played in this half.
    pub clock: u32,
    pub phase: Phase,
    /// The way each team attacks along `x`: +1 or -1.
    pub attack: [f32; 2],
    /// The computer side's level.
    pub level: u32,
    /// Steps since the match began.
    pub steps: u64,
    /// The step the ball was last kicked.
    pub kicked: u64,
    sounds: Vec<Sound>,
}

impl Match {
    /// A match against the computer at `level`, lined up for team 0's
    /// kick-off.
    pub fn new(level: u32) -> Self {
        let player = Player::new(Vec2::ZERO, Vec2::new(1.0, 0.0));
        let mut m = Self {
            players: [player; PLAYERS],
            ball: Ball::default(),
            owner: None,
            held: 0,
            in_net: None,
            pass_target: None,
            controlled: TEAM_SIZE - 1,
            charge: 0,
            aftertouch: 0,
            shot_dir: Vec2::ZERO,
            score: [0; 2],
            half: 1,
            clock: 0,
            phase: Phase::Play,
            attack: [1.0, -1.0],
            level: level.clamp(1, ai::MAX_LEVEL),
            steps: 0,
            kicked: 0,
            sounds: Vec::new(),
        };
        m.kick_off(0);
        m
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Steps of this half still to play.
    pub fn time_left(&self) -> u32 {
        HALF_STEPS.saturating_sub(self.clock)
    }

    /// The `x` of the goal line `team` attacks.
    pub fn goal_line(&self, team: usize) -> f32 {
        if self.attack[team] > 0.0 { LENGTH } else { 0.0 }
    }

    /// The middle of the goal `team` defends.
    pub fn own_goal(&self, team: usize) -> Vec2 {
        Vec2::new(self.goal_line(1 - team), WIDTH / 2.0)
    }

    /// A point given as parts of the pitch's length and width as seen by
    /// `team` attacking to the right.
    pub fn spot(&self, team: usize, (fx, fy): (f32, f32)) -> Vec2 {
        if self.attack[team] > 0.0 {
            Vec2::new(fx * LENGTH, fy * WIDTH)
        } else {
            Vec2::new((1.0 - fx) * LENGTH, (1.0 - fy) * WIDTH)
        }
    }

    /// The side with the ball at its feet, if any.
    pub fn possession(&self) -> Option<usize> {
        self.owner.map(team_of)
    }

    /// The computer's skill for `team`'s players (the human's teammates
    /// play at a fixed level).
    pub fn skill(&self, team: usize) -> Skill {
        if team == 0 {
            Skill {
                speed: 1.0,
                ..skill(ai::TEAMMATE_LEVEL)
            }
        } else {
            skill(self.level)
        }
    }

    /// Line both sides up in their halves, the ball on the centre spot at
    /// the feet of `team`'s forward.
    pub fn kick_off(&mut self, team: usize) {
        for i in 0..PLAYERS {
            let t = team_of(i);
            let mut at = ai::KICKOFF[i % TEAM_SIZE];
            if i % TEAM_SIZE == TEAM_SIZE - 1 && t == team {
                at = (0.5 - FOOT / LENGTH, 0.5);
            }
            let pos = self.spot(t, at);
            self.players[i] = Player::new(pos, Vec2::new(self.attack[t], 0.0));
        }
        let forward = team * TEAM_SIZE + TEAM_SIZE - 1;
        self.owner = Some(forward);
        self.held = PROTECT_STEPS;
        self.ball = Ball {
            pos: self.players[forward].foot(),
            ..Ball::default()
        };
        self.in_net = None;
        self.pass_target = None;
        self.controlled = TEAM_SIZE - 1;
        self.charge = 0;
        self.aftertouch = 0;
        self.phase = Phase::KickOff {
            left: KICKOFF_STEPS,
            team,
        };
    }

    /// One 1/60 s step with the human's `controls`.
    pub fn step(&mut self, controls: Controls) -> Event {
        self.steps += 1;
        match self.phase {
            Phase::KickOff { left, team } => {
                if left > 1 {
                    self.phase = Phase::KickOff {
                        left: left - 1,
                        team,
                    };
                    return Event::Nothing;
                }
                self.phase = Phase::Play;
                self.sounds.push(Sound::Whistle);
                Event::KickOff
            }
            Phase::Goal { left, team } => {
                self.coast();
                if left > 1 {
                    self.phase = Phase::Goal {
                        left: left - 1,
                        team,
                    };
                } else {
                    self.kick_off(1 - team);
                }
                Event::Nothing
            }
            Phase::HalfTime { left } => {
                if left > 1 {
                    self.phase = Phase::HalfTime { left: left - 1 };
                } else {
                    self.half = 2;
                    self.clock = 0;
                    self.attack = [-self.attack[0], -self.attack[1]];
                    self.kick_off(1);
                }
                Event::Nothing
            }
            Phase::FullTime => Event::Nothing,
            Phase::Play => self.play(controls),
        }
    }

    /// A step of open play.
    fn play(&mut self, controls: Controls) -> Event {
        self.clock += 1;
        if self.clock >= HALF_STEPS {
            self.sounds.push(Sound::LongWhistle);
            self.owner = None;
            self.charge = 0;
            self.aftertouch = 0;
            if self.half == 1 {
                self.phase = Phase::HalfTime { left: BREAK_STEPS };
                return Event::HalfTime;
            }
            self.phase = Phase::FullTime;
            return Event::FullTime;
        }
        self.switch_control();
        let mut intents = [Intent::default(); PLAYERS];
        for (i, intent) in intents.iter_mut().enumerate() {
            *intent = if i == self.controlled {
                self.human(controls)
            } else {
                ai::plan(self, i)
            };
        }
        for (i, intent) in intents.into_iter().enumerate() {
            self.act(i, intent);
        }
        self.move_players(&intents);
        self.bend(controls.stick);
        let scored = match self.owner {
            Some(o) => self.carry(o),
            None => self.roll(),
        };
        if let Some(team) = scored {
            return self.goal(team);
        }
        self.contacts();
        Event::Nothing
    }

    /// After a goal: the players slow to a stop and the ball settles in
    /// the net.
    fn coast(&mut self) {
        for p in &mut self.players {
            p.vel = p.vel * 0.9;
            p.pos += p.vel;
        }
        self.keep_on_pitch();
        self.roll();
    }

    fn keep_on_pitch(&mut self) {
        for p in &mut self.players {
            p.pos.x = p.pos.x.clamp(PLAYER_RADIUS, LENGTH - PLAYER_RADIUS);
            p.pos.y = p.pos.y.clamp(PLAYER_RADIUS, WIDTH - PLAYER_RADIUS);
        }
    }

    fn goal(&mut self, team: usize) -> Event {
        self.score[team] += 1;
        self.owner = None;
        self.pass_target = None;
        self.charge = 0;
        self.aftertouch = 0;
        self.phase = Phase::Goal {
            left: GOAL_STEPS,
            team,
        };
        self.sounds.push(Sound::Goal);
        Event::Goal(team)
    }

    /// Give the human the team 0 player with the ball, the one a pass is
    /// meant for, or the one nearest where the ball is going (not the
    /// keeper), with a margin so control does not flicker.
    fn switch_control(&mut self) {
        let current = self.controlled;
        if let Some(o) = self.owner {
            if team_of(o) == 0 && !is_keeper(o) {
                self.controlled = o;
            }
            if team_of(o) == 0 {
                return;
            }
        }
        if let Some(t) = self.pass_target.filter(|&t| team_of(t) == 0) {
            self.controlled = t;
            return;
        }
        if matches!(self.players[current].action, Action::Slide { .. }) {
            return;
        }
        let ahead = self.ball.pos + self.ball.vel * 8.0;
        let distance = |i: usize| self.players[i].pos.distance(ahead);
        let nearest = (1..TEAM_SIZE)
            .filter(|&i| self.players[i].up())
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .unwrap_or(current);
        let current_down = !self.players[current].up();
        if nearest != current
            && (current_down || distance(nearest) + SWITCH_MARGIN < distance(current))
        {
            self.controlled = nearest;
        }
    }

    /// The human's player's intent from the controls.
    fn human(&mut self, controls: Controls) -> Intent {
        let i = self.controlled;
        let player = self.players[i];
        let has = self.owner == Some(i);
        let stick = controls.stick.clamped(1.0);
        let speed = if has { DRIBBLE_SPEED } else { RUN_SPEED };
        let mut intent = Intent {
            vel: stick * speed,
            face: (stick.length() > 0.3).then(|| stick.normalized()),
            act: ai::Act::None,
        };
        // A pass coming to an idle stick: go and meet it.
        if self.pass_target == Some(i) && self.owner.is_none() && stick.length() < 0.3 {
            let meet = self.ball.pos + self.ball.vel * 4.0 - player.pos;
            intent.vel = meet.normalized() * RUN_SPEED;
        }
        let facing = intent.face.unwrap_or(player.facing);
        if controls.pass {
            intent.act = if has {
                ai::Act::Pass(None)
            } else if player.up() {
                ai::Act::Slide(facing)
            } else {
                ai::Act::None
            };
        }
        if has && controls.shoot {
            self.charge = (self.charge + 1).min(CHARGE_STEPS);
        } else if self.charge > 0 {
            if has {
                intent.act = ai::Act::Shoot {
                    dir: facing,
                    power: self.charge as f32 / CHARGE_STEPS as f32,
                };
            }
            self.charge = 0;
        }
        intent
    }

    /// Start whatever player `i` means to do with the ball.
    fn act(&mut self, i: usize, intent: Intent) {
        let up = self.players[i].up();
        match intent.act {
            ai::Act::None => {}
            ai::Act::Pass(to) if self.owner == Some(i) => {
                if let Some(face) = intent.face {
                    self.players[i].facing = face;
                }
                match to.or_else(|| self.receiver(i)) {
                    Some(j) => self.pass_to(i, j),
                    None => {
                        let dir = self.players[i].facing;
                        self.kick(i, dir, LOOSE_PASS, 0.0);
                        self.sounds.push(Sound::Kick);
                    }
                }
            }
            ai::Act::Shoot { dir, power } if self.owner == Some(i) => {
                let power = power.clamp(0.0, 1.0);
                let dir = dir.normalized();
                self.players[i].facing = dir;
                let speed = SHOT_MIN + (SHOT_MAX - SHOT_MIN) * power;
                self.kick(i, dir, speed, SHOT_LIFT * power);
                if i == self.controlled {
                    self.aftertouch = AFTERTOUCH_STEPS;
                    self.shot_dir = dir;
                }
                self.sounds.push(Sound::Shot);
            }
            ai::Act::Slide(dir) if up && self.owner != Some(i) => {
                let dir = dir.normalized();
                if dir != Vec2::ZERO {
                    self.players[i].facing = dir;
                    self.players[i].action = Action::Slide {
                        left: SLIDE_STEPS,
                        dir,
                    };
                }
            }
            ai::Act::Dive(vel) if up && self.owner != Some(i) => {
                self.players[i].action = Action::Dive {
                    left: DIVE_STEPS,
                    vel: vel.clamped(DIVE_SPEED),
                };
            }
            _ => {}
        }
    }

    /// The teammate a pass from `i` goes to: the one most nearly the way
    /// `i` faces, within [`PASS_CONE`] and [`PASS_RANGE`].
    pub fn receiver(&self, i: usize) -> Option<usize> {
        let from = self.players[i];
        let team = team_of(i);
        let mut best: Option<(f32, usize)> = None;
        for j in team * TEAM_SIZE + 1..(team + 1) * TEAM_SIZE {
            if j == i {
                continue;
            }
            let to = self.players[j].pos - self.ball.pos;
            let distance = to.length();
            if !(20.0..=PASS_RANGE).contains(&distance) {
                continue;
            }
            let cos = to.normalized().dot(from.facing);
            let score = cos - distance / 2000.0;
            if cos >= PASS_CONE && best.is_none_or(|(s, _)| score > s) {
                best = Some((score, j));
            }
        }
        best.map(|(_, j)| j)
    }

    /// A ground pass from `i` to teammate `j`, led a little ahead of
    /// where they run.
    pub fn pass_to(&mut self, i: usize, j: usize) {
        let target = self.players[j].pos + self.players[j].vel * 12.0;
        let to = target - self.ball.pos;
        let dir = to.normalized();
        self.players[i].facing = dir;
        self.kick(i, dir, pass_speed(to.length()), 0.0);
        self.pass_target = Some(j);
        if team_of(j) == 0 {
            self.controlled = j;
        }
        self.sounds.push(Sound::Kick);
    }

    /// The ball leaves player `i` along `dir`.
    fn kick(&mut self, i: usize, dir: Vec2, speed: f32, vz: f32) {
        self.owner = None;
        self.pass_target = None;
        self.players[i].lock = KICK_LOCK;
        self.kicked = self.steps;
        self.ball.vel = dir * speed;
        self.ball.vz = vz;
    }

    /// Run, slide, dive or lie for a step; then push apart players who
    /// overlap and keep everyone on the pitch.
    fn move_players(&mut self, intents: &[Intent; PLAYERS]) {
        for (p, intent) in self.players.iter_mut().zip(intents) {
            p.lock = p.lock.saturating_sub(1);
            match p.action {
                Action::Run => {
                    p.vel += (intent.vel - p.vel).clamped(ACCEL);
                    if let Some(face) = intent.face {
                        p.facing = face;
                    } else if p.vel.length() > 0.3 {
                        p.facing = p.vel.normalized();
                    }
                }
                Action::Slide { left, dir } => {
                    let done = SLIDE_STEPS - left;
                    p.vel = dir * (SLIDE_SPEED * SLIDE_DECAY.powi(done as i32));
                    p.action = if left > 1 {
                        Action::Slide {
                            left: left - 1,
                            dir,
                        }
                    } else {
                        Action::Down { left: GETUP_STEPS }
                    };
                }
                Action::Dive { left, vel } => {
                    p.vel = vel;
                    p.action = if left > 1 {
                        Action::Dive {
                            left: left - 1,
                            vel,
                        }
                    } else {
                        Action::Down { left: GETUP_STEPS }
                    };
                }
                Action::Down { left } => {
                    p.vel = Vec2::ZERO;
                    p.action = if left > 1 {
                        Action::Down { left: left - 1 }
                    } else {
                        Action::Run
                    };
                }
            }
            p.pos += p.vel;
            p.run += p.vel.length();
        }
        for a in 0..PLAYERS {
            for b in a + 1..PLAYERS {
                let d = self.players[b].pos - self.players[a].pos;
                let gap = d.length();
                let min = 2.0 * PLAYER_RADIUS;
                if gap < min {
                    let push = if gap > 1e-3 {
                        d * ((min - gap) / (2.0 * gap))
                    } else {
                        Vec2::new(0.0, min / 2.0)
                    };
                    self.players[a].pos = self.players[a].pos - push;
                    self.players[b].pos += push;
                }
            }
        }
        self.keep_on_pitch();
    }

    /// The human bends their shot: across it curls, back against it
    /// lifts.
    fn bend(&mut self, stick: Vec2) {
        if self.aftertouch == 0 {
            return;
        }
        self.aftertouch -= 1;
        if self.owner.is_some() || self.in_net.is_some() {
            self.aftertouch = 0;
            return;
        }
        let stick = stick.clamped(1.0);
        let side = stick.dot(self.shot_dir.perp());
        let back = -stick.dot(self.shot_dir);
        self.ball.vel += self.shot_dir.perp() * (side * CURL);
        if back > 0.0 {
            self.ball.vz += back * LIFT;
        }
    }

    /// The ball at the owner's feet. Walked over the goal line between
    /// the posts it is let go to roll in; elsewhere it stays on the
    /// pitch.
    fn carry(&mut self, o: usize) -> Option<usize> {
        let p = self.players[o];
        self.held += 1;
        let mut at = p.foot();
        at.y = at.y.clamp(BALL_RADIUS, WIDTH - BALL_RADIUS);
        let mouth = (GOAL_TOP..=GOAL_BOTTOM).contains(&at.y);
        if !mouth || is_keeper(o) {
            at.x = at.x.clamp(BALL_RADIUS, LENGTH - BALL_RADIUS);
        }
        self.ball = Ball {
            pos: at,
            vel: p.vel,
            z: 0.0,
            vz: 0.0,
        };
        if at.x < 0.0 || at.x > LENGTH {
            self.owner = None;
            self.players[o].lock = KICK_LOCK;
            return self.roll();
        }
        None
    }

    /// A step of the loose ball: up and down, drag, then moved in
    /// substeps against the posts, boards, goal line and net. Returns the
    /// team that scored, if any.
    fn roll(&mut self) -> Option<usize> {
        let ball = &mut self.ball;
        if ball.z > 0.0 || ball.vz > 0.0 {
            ball.vz -= GRAVITY;
            ball.z += ball.vz;
            if ball.z <= 0.0 {
                ball.z = 0.0;
                ball.vz = if ball.vz < -0.6 {
                    -ball.vz * BOUNCE_Z
                } else {
                    0.0
                };
            }
        }
        let drag = if ball.z > 0.0 { AIR_DRAG } else { FRICTION };
        ball.vel = ball.vel * drag;
        if ball.vel.length() < 0.03 {
            ball.vel = Vec2::ZERO;
        }
        let substeps = (ball.speed() / MAX_SUBSTEP).ceil().max(1.0) as u32;
        let mut scored = None;
        let mut knocked = false;
        let mut rang = false;
        for _ in 0..substeps {
            let step = self.ball.vel * (1.0 / substeps as f32);
            self.ball.pos += step;
            let (goal, knock, post) = self.collide();
            scored = scored.or(goal);
            knocked |= knock;
            rang |= post;
        }
        if knocked {
            self.sounds.push(Sound::Board);
        }
        if rang {
            self.sounds.push(Sound::Post);
        }
        scored
    }

    /// Keep the ball in the net, or bounce it off the posts and boards,
    /// or see it over the line: (the team that scored, a hard knock off
    /// the boards, a post hit).
    fn collide(&mut self) -> (Option<usize>, bool, bool) {
        let r = BALL_RADIUS;
        let ball = &mut self.ball;
        if let Some(side) = self.in_net {
            let (back, front) = if side > 0.0 {
                (LENGTH + GOAL_DEPTH - r, LENGTH)
            } else {
                (-GOAL_DEPTH + r, 0.0)
            };
            let (lo, hi) = (back.min(front), back.max(front));
            if ball.pos.x < lo || ball.pos.x > hi {
                ball.pos.x = ball.pos.x.clamp(lo, hi);
                ball.vel.x = -ball.vel.x * NET_DAMP;
            }
            let (top, bottom) = (GOAL_TOP + r, GOAL_BOTTOM - r);
            if ball.pos.y < top || ball.pos.y > bottom {
                ball.pos.y = ball.pos.y.clamp(top, bottom);
                ball.vel.y = -ball.vel.y * NET_DAMP;
            }
            ball.z = ball.z.min(CROSSBAR - r);
            return (None, false, false);
        }
        let mut post_hit = false;
        if ball.z < CROSSBAR {
            for x in [0.0, LENGTH] {
                for y in [GOAL_TOP, GOAL_BOTTOM] {
                    let post = Vec2::new(x, y);
                    let d = ball.pos - post;
                    let reach = POST_RADIUS + r;
                    if d.length() < reach {
                        let n = d.normalized();
                        let n = if n == Vec2::ZERO {
                            Vec2::new(if x > 0.0 { -1.0 } else { 1.0 }, 0.0)
                        } else {
                            n
                        };
                        ball.pos = post + n * reach;
                        let into = ball.vel.dot(n);
                        if into < 0.0 {
                            ball.vel = ball.vel - n * (into * (1.0 + BOARD_BOUNCE));
                            post_hit = true;
                        }
                    }
                }
            }
        }
        let mut knock = false;
        let mut bounce = |v: &mut f32, outward: bool| {
            let hit = if outward { *v < 0.0 } else { *v > 0.0 };
            if hit {
                knock |= v.abs() >= KNOCK_SPEED;
                *v = -*v * BOARD_BOUNCE;
            }
        };
        if ball.pos.y < r {
            ball.pos.y = r;
            bounce(&mut ball.vel.y, true);
        } else if ball.pos.y > WIDTH - r {
            ball.pos.y = WIDTH - r;
            bounce(&mut ball.vel.y, false);
        }
        let mouth = ball.pos.y > GOAL_TOP && ball.pos.y < GOAL_BOTTOM && ball.z < CROSSBAR;
        let mut scored = None;
        if ball.pos.x < r || ball.pos.x > LENGTH - r {
            let left = ball.pos.x < r;
            let line = if left { 0.0 } else { LENGTH };
            if mouth {
                let over = if left {
                    ball.pos.x < 0.0
                } else {
                    ball.pos.x > LENGTH
                };
                if over {
                    self.in_net = Some(line);
                    // The team attacking this end scored.
                    scored = (0..2).find(|&t| self.goal_line(t) == line);
                }
            } else {
                ball.pos.x = if left { r } else { LENGTH - r };
                bounce(&mut ball.vel.x, left);
            }
        }
        (scored, knock, post_hit)
    }

    /// Who gets the ball: keepers catch or parry, sliders poke it away
    /// and bring down who they hit, players trap a slow low ball and a
    /// fast one glances off them, and an opponent who reaches the
    /// dribbler's ball may take it.
    fn contacts(&mut self) {
        self.slides();
        let ball = self.ball;
        if let Some(o) = self.owner {
            if is_keeper(o) {
                return;
            }
            if self.held < PROTECT_STEPS {
                return;
            }
            let team = team_of(o);
            let chance = self.skill(1 - team).steal;
            for j in (1 - team) * TEAM_SIZE..(2 - team) * TEAM_SIZE {
                let p = self.players[j];
                if p.up()
                    && p.lock == 0
                    && p.pos.distance(ball.pos) < CONTROL_RADIUS
                    && noise(self.steps, j) < chance
                {
                    self.players[o].lock = KICK_LOCK;
                    self.take(j);
                    self.sounds.push(Sound::Tackle);
                    return;
                }
            }
            return;
        }
        let mut order: Vec<usize> = (0..PLAYERS).collect();
        order.sort_by(|&a, &b| {
            let da = self.players[a].pos.distance(ball.pos);
            let db = self.players[b].pos.distance(ball.pos);
            da.total_cmp(&db)
        });
        for i in order {
            let p = self.players[i];
            if p.lock > 0 || matches!(p.action, Action::Down { .. } | Action::Slide { .. }) {
                continue;
            }
            let distance = p.pos.distance(ball.pos);
            if is_keeper(i) && self.in_area(i) {
                let skill = self.skill(team_of(i)).keeper;
                let reach = if matches!(p.action, Action::Dive { .. }) {
                    DIVE_REACH
                } else {
                    KEEPER_REACH
                } * skill;
                if distance < reach + BALL_RADIUS && ball.z < CROSSBAR {
                    self.save(i);
                    return;
                }
                continue;
            }
            if !p.up() || distance >= CONTROL_RADIUS || ball.z >= PLAYER_HEIGHT {
                continue;
            }
            if ball.speed() < TRAP_SPEED {
                self.take(i);
            } else {
                // Off the body: back the way it came from them, slower.
                let n = (ball.pos - p.pos).normalized();
                let into = ball.vel.dot(n);
                if into < 0.0 {
                    self.ball.vel = (ball.vel - n * (2.0 * into)) * 0.5;
                }
                self.players[i].lock = KICK_LOCK / 2;
                self.aftertouch = 0;
                self.pass_target = None;
                self.sounds.push(Sound::Kick);
            }
            return;
        }
    }

    /// Whether keeper `i` stands in their own area.
    pub fn in_area(&self, i: usize) -> bool {
        let goal = self.own_goal(team_of(i));
        self.players[i].pos.distance(goal) <= AREA_RADIUS
    }

    /// Keeper `i` reaches the ball: catches a slow one, parries a hard
    /// one back out.
    fn save(&mut self, i: usize) {
        self.aftertouch = 0;
        self.pass_target = None;
        self.sounds.push(Sound::Save);
        if self.ball.speed() < CATCH_SPEED {
            self.take(i);
            self.held = 0;
            return;
        }
        let out = self.attack[team_of(i)];
        let side = if self.ball.pos.y < self.players[i].pos.y {
            -1.0
        } else {
            1.0
        };
        self.ball.vel = Vec2::new(out * self.ball.vel.x.abs() * 0.35, side * 1.5);
        self.ball.vz = 0.8;
        self.players[i].lock = KICK_LOCK;
    }

    /// Player `i` gets the ball at their feet.
    fn take(&mut self, i: usize) {
        self.owner = Some(i);
        self.held = 0;
        self.pass_target = None;
        self.aftertouch = 0;
        let p = &mut self.players[i];
        let to = self.ball.pos - p.pos;
        if to.length() > 0.5 && !is_keeper(i) {
            p.facing = to.normalized();
        }
        self.ball.z = 0.0;
        self.ball.vz = 0.0;
    }

    /// Sliding players poke away a ball they reach and bring down the
    /// opponents they run into.
    fn slides(&mut self) {
        for s in 0..PLAYERS {
            let Action::Slide { dir, .. } = self.players[s].action else {
                continue;
            };
            let at = self.players[s].pos + dir * 3.0;
            let team = team_of(s);
            let reach = self.ball.z < 6.0 && at.distance(self.ball.pos) < CONTROL_RADIUS + 2.0;
            let owner_team = self.owner.map(team_of);
            if reach && owner_team != Some(team) && self.players[s].lock == 0 {
                let keeper_holds = self.owner.is_some_and(is_keeper);
                if !keeper_holds {
                    if let Some(o) = self.owner {
                        self.players[o].lock = KICK_LOCK * 2;
                    }
                    self.owner = None;
                    self.pass_target = None;
                    self.aftertouch = 0;
                    let away = (self.ball.pos - self.players[s].pos).normalized();
                    self.ball.vel = (dir * TACKLE_KICK + away).clamped(TACKLE_KICK + 0.5);
                    self.ball.vz = 0.0;
                    self.players[s].lock = KICK_LOCK;
                    self.sounds.push(Sound::Tackle);
                }
            }
            for j in (1 - team) * TEAM_SIZE..(2 - team) * TEAM_SIZE {
                let p = self.players[j];
                if p.up() && p.pos.distance(at) < 2.0 * PLAYER_RADIUS + 2.0 {
                    self.players[j].action = Action::Down { left: DOWN_STEPS };
                    if self.owner == Some(j) {
                        self.owner = None;
                        self.players[j].lock = KICK_LOCK;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
