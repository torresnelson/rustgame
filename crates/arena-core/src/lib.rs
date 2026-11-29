//! Arena rules with no engine code: a small robot on a walled floor that
//! moves one way and fires another, waves of enemies that come in through
//! four gates after a warning flash, a score multiplier for kills without
//! being hit, pickups and lives. All speeds are per 1/60 s step; positions
//! are floor pixels, origin top-left, `y` growing downwards.
//!
//! Everything collides as circles, plus four box pillars. Bullets are the
//! fastest thing on the floor, so each one sweeps its whole step against
//! every enemy ([`sweep_hit`]) and every pillar ([`segment_box`]) and
//! cannot pass through either between two steps.
//!
//! On a touch screen the controls are two virtual thumbsticks; [`sticks`]
//! and [`Sticks::input`] turn the fingers into an [`Input`].

use std::f32::consts::TAU;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// The floor inside the walls.
pub const WIDTH: f32 = 336.0;
pub const HEIGHT: f32 = 256.0;

pub const PLAYER_RADIUS: f32 = 5.0;
/// The robot's top speed: 90 px a second, the floor's width in under 4 s.
/// Faster than every enemy, so it can always get away.
pub const PLAYER_SPEED: f32 = 1.5;
/// An enemy touches the robot this much closer than their radii add up
/// to, so a graze is not a hit.
pub const CONTACT_SLACK: f32 = 1.0;

/// A bullet's speed: the fastest thing on the floor.
pub const BULLET_SPEED: f32 = 5.0;
pub const BULLET_RADIUS: f32 = 1.5;
/// Bullets in the air at once.
pub const MAX_BULLETS: usize = 48;
/// Steps between shots while aiming: 6.7 shots a second.
pub const FIRE_COOLDOWN: u32 = 9;
/// Steps between shots with rapid fire: 15 a second.
pub const RAPID_COOLDOWN: u32 = 4;
/// The side bullets of a triple shot leave this many radians off the aim.
pub const TRIPLE_SPREAD: f32 = 0.2;
/// Steps a rapid fire or triple shot pickup lasts: 10 s.
pub const POWER_STEPS: u32 = 600;

pub const START_LIVES: u32 = 3;
pub const MAX_LIVES: u32 = 9;
/// Steps the robot cannot be hit after a hit (it blinks): 2 s.
pub const INVULNERABLE_STEPS: u32 = 120;
/// A hit pushes every enemy closer than this back to this distance.
pub const BLAST_RADIUS: f32 = 40.0;

/// Kills without a hit for each step up of the multiplier.
pub const MULTIPLIER_KILLS: u32 = 8;
pub const MAX_MULTIPLIER: u32 = 8;
/// Clearing a wave scores this times the wave number.
pub const WAVE_BONUS: u32 = 250;

/// Turret shots: slow enough to dodge.
pub const ENEMY_SHOT_SPEED: f32 = 1.6;
pub const ENEMY_SHOT_RADIUS: f32 = 2.0;
pub const MAX_ENEMY_SHOTS: usize = 12;
/// A turret backs off when the robot is closer than this, closes in when
/// it is farther than [`SHOOTER_FAR`], and circles in between.
pub const SHOOTER_NEAR: f32 = 70.0;
pub const SHOOTER_FAR: f32 = 120.0;
/// Steps between a turret's shots, at least and at most.
pub const SHOOTER_RELOAD: (u32, u32) = (100, 150);
/// A drone keeps a heading this many steps, at least and at most.
pub const WANDER_STEPS: (u32, u32) = (50, 130);
/// Hits a brute takes, and how far each knocks it back.
pub const BRUTE_HP: u32 = 12;
pub const BRUTE_KNOCKBACK: f32 = 1.5;
/// An enemy blocked by a pillar slides the way it is pulled when that
/// pull along the face is over this share of its speed; under it, it
/// slides its own way. Lower and a chaser square behind a pillar rocks at
/// a corner as the pull flips.
pub const SLIDE_FOLLOW: f32 = 0.5;
/// Steps an enemy shows white after a hit that does not kill it.
pub const FLASH_STEPS: u32 = 6;

/// Steps a gate flashes before an enemy comes through it.
pub const WARN_STEPS: u32 = 50;
/// Enemies appear this far inside their gate.
pub const SPAWN_INSET: f32 = 14.0;
/// No enemy appears closer than this to the robot. The gate farthest from
/// any point of the floor is over 150 px away, so one always fits.
pub const SPAWN_CLEARANCE: f32 = 64.0;
/// Steps between new warnings in the first wave, and the least it gets
/// to (two fewer each wave).
pub const SPAWN_INTERVAL: (u32, u32) = (40, 16);
/// Enemies and warnings on the floor at once.
pub const MAX_ALIVE: usize = 24;
/// Steps from the start of a game to the first wave.
pub const FIRST_DELAY: u32 = 45;
/// Steps between clearing a wave and the next one.
pub const WAVE_DELAY: u32 = 120;
/// A brute comes every this many waves.
pub const BRUTE_EVERY: u32 = 5;
/// The most enemies a wave can hold (the sum of every kind's cap).
pub const MAX_WAVE_SIZE: usize = 12 + 6 + 6 + 5 + 3;

/// The chance a kill drops a pickup, and the share of those that are an
/// extra life.
pub const PICKUP_CHANCE: f32 = 0.07;
pub const LIFE_SHARE: f32 = 0.2;
/// Steps a pickup stays on the floor.
pub const PICKUP_STEPS: u32 = 600;
pub const PICKUP_RADIUS: f32 = 6.0;
pub const MAX_PICKUPS: usize = 2;
/// Steps a spark of debris lives, at most.
pub const SPARK_LIFE: u32 = 24;

/// How far (canvas px) a thumb moves from where it landed to tilt a
/// virtual stick all the way.
pub const STICK_RADIUS: f32 = 32.0;
/// Tilts below this do nothing, so a resting thumb does not drift or fire.
pub const STICK_DEAD: f32 = 0.25;

/// The width of a gate in the wall (for drawing).
pub const GATE_WIDTH: f32 = 32.0;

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

    /// Turned a quarter turn clockwise on screen.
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

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, other: Vec2) {
        *self = *self - other;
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

/// An axis-aligned box: a pillar.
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

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// The point of the box closest to `p`.
    pub fn closest(&self, p: Vec2) -> Vec2 {
        Vec2::new(
            p.x.clamp(self.x, self.x + self.w),
            p.y.clamp(self.y, self.y + self.h),
        )
    }
}

/// Four stone pillars, one in each quarter of the floor, with lanes over
/// 70 px wide between them and the walls.
pub const PILLARS: [Block; 4] = [
    Block::new(72.0, 70.0, 24.0, 20.0),
    Block::new(240.0, 70.0, 24.0, 20.0),
    Block::new(72.0, 166.0, 24.0, 20.0),
    Block::new(240.0, 166.0, 24.0, 20.0),
];

/// Whether something at `start` moving `motion` this step comes within
/// `reach` of `centre`, and how far along the step (0 to 1) it first
/// does. A swept test: the closest approach along the whole path counts,
/// not just where the step ends.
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

/// Whether the path from `start` along `motion` this step enters `block`
/// grown by `pad` on every side, and how far along (0 to 1) it does.
pub fn segment_box(start: Vec2, motion: Vec2, block: Block, pad: f32) -> Option<f32> {
    let (mut enter, mut leave) = (0.0f32, 1.0f32);
    let axes = [
        (start.x, motion.x, block.x - pad, block.x + block.w + pad),
        (start.y, motion.y, block.y - pad, block.y + block.h + pad),
    ];
    for (p, d, low, high) in axes {
        if d.abs() < 1e-9 {
            if p < low || p > high {
                return None;
            }
        } else {
            let (a, b) = ((low - p) / d, (high - p) / d);
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
            if enter > leave {
                return None;
            }
        }
    }
    Some(enter)
}

/// A circle at `pos` moved out of `block` if it overlaps it, and the
/// direction it was pushed (`None` if it did not overlap).
pub fn push_out(pos: Vec2, radius: f32, block: Block) -> Option<(Vec2, Vec2)> {
    let closest = block.closest(pos);
    let away = pos - closest;
    let distance = away.length();
    if distance >= radius {
        return None;
    }
    if distance > 1e-4 {
        let normal = away * (1.0 / distance);
        return Some((closest + normal * radius, normal));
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
    Some((pos + normal * (depth + radius), normal))
}

/// `pos` kept on the floor for a circle of `radius`.
pub fn on_floor(pos: Vec2, radius: f32) -> Vec2 {
    Vec2::new(
        pos.x.clamp(radius, WIDTH - radius),
        pos.y.clamp(radius, HEIGHT - radius),
    )
}

/// Whether `pos` is on the floor (inside the walls).
pub fn inside(pos: Vec2) -> bool {
    (0.0..=WIDTH).contains(&pos.x) && (0.0..=HEIGHT).contains(&pos.y)
}

/// `pos` on the floor and out of every pillar, for a circle of `radius`;
/// the last push's direction, if any.
fn settle(pos: Vec2, radius: f32) -> (Vec2, Option<Vec2>) {
    let mut pos = on_floor(pos, radius);
    let mut pushed = None;
    for block in PILLARS {
        if let Some((out, normal)) = push_out(pos, radius, block) {
            pos = on_floor(out, radius);
            pushed = Some(normal);
        }
    }
    (pos, pushed)
}

/// A gap in the middle of a wall that enemies come through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Top,
    Bottom,
    Left,
    Right,
}

impl Gate {
    pub const ALL: [Gate; 4] = [Gate::Top, Gate::Bottom, Gate::Left, Gate::Right];

    /// Where the gate's enemies appear, [`SPAWN_INSET`] inside the wall.
    pub fn spawn_point(self) -> Vec2 {
        match self {
            Gate::Top => Vec2::new(WIDTH / 2.0, SPAWN_INSET),
            Gate::Bottom => Vec2::new(WIDTH / 2.0, HEIGHT - SPAWN_INSET),
            Gate::Left => Vec2::new(SPAWN_INSET, HEIGHT / 2.0),
            Gate::Right => Vec2::new(WIDTH - SPAWN_INSET, HEIGHT / 2.0),
        }
    }
}

/// The kinds of enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A slime that walks straight at the robot.
    Chaser,
    /// A drone that flies its own way and turns now and then.
    Wanderer,
    /// A big blob that breaks into two [`Kind::Bit`]s.
    Splitter,
    /// A small fast blob, from a broken splitter.
    Bit,
    /// A turret that keeps its distance and fires slow shots.
    Shooter,
    /// A big armoured brute that takes many hits.
    Brute,
}

impl Kind {
    /// Every kind a wave is made of (bits come from splitters).
    pub const WAVE: [Kind; 5] = [
        Kind::Chaser,
        Kind::Wanderer,
        Kind::Splitter,
        Kind::Shooter,
        Kind::Brute,
    ];

    pub fn radius(self) -> f32 {
        match self {
            Kind::Chaser => 6.0,
            Kind::Wanderer => 5.0,
            Kind::Splitter => 8.0,
            Kind::Bit => 4.0,
            Kind::Shooter => 6.0,
            Kind::Brute => 11.0,
        }
    }

    /// Px per step; every one is slower than [`PLAYER_SPEED`].
    pub fn speed(self) -> f32 {
        match self {
            Kind::Chaser => 0.8,
            Kind::Wanderer => 1.0,
            Kind::Splitter => 0.55,
            Kind::Bit => 1.25,
            Kind::Shooter => 0.75,
            Kind::Brute => 0.45,
        }
    }

    /// Hits it takes.
    pub fn hp(self) -> u32 {
        match self {
            Kind::Splitter | Kind::Shooter => 2,
            Kind::Brute => BRUTE_HP,
            _ => 1,
        }
    }

    /// Points for a kill, before the multiplier.
    pub fn points(self) -> u32 {
        match self {
            Kind::Chaser => 100,
            Kind::Wanderer | Kind::Bit => 50,
            Kind::Splitter => 150,
            Kind::Shooter => 200,
            Kind::Brute => 1000,
        }
    }

    /// The most of this kind in one wave.
    pub fn cap(self) -> usize {
        match self {
            Kind::Chaser => 12,
            Kind::Wanderer | Kind::Splitter => 6,
            Kind::Shooter => 5,
            Kind::Brute => 3,
            Kind::Bit => 0,
        }
    }
}

/// How many of each kind come in a wave (1 is the first), each at most
/// its [`Kind::cap`]: more every wave, splitters from wave 2, turrets from
/// wave 3, and brutes every [`BRUTE_EVERY`] waves.
pub fn wave_counts(wave: u32) -> [(Kind, usize); 5] {
    let w = wave.max(1) as usize;
    let counts = [
        3 + w,
        1 + w / 2,
        w - 1,
        if w >= 3 { (w - 1) / 2 } else { 0 },
        if wave.is_multiple_of(BRUTE_EVERY) {
            w / BRUTE_EVERY as usize
        } else {
            0
        },
    ];
    std::array::from_fn(|i| (Kind::WAVE[i], counts[i].min(Kind::WAVE[i].cap())))
}

/// Enemies in a wave.
pub fn wave_size(wave: u32) -> usize {
    wave_counts(wave).iter().map(|(_, count)| count).sum()
}

/// Steps between new warnings in a wave.
pub fn spawn_interval(wave: u32) -> u32 {
    let (first, least) = SPAWN_INTERVAL;
    first.saturating_sub(2 * wave.saturating_sub(1)).max(least)
}

/// What a pickup gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// Shots come twice as fast, for [`POWER_STEPS`].
    Rapid,
    /// Three bullets a shot, for [`POWER_STEPS`].
    Triple,
    /// One more life.
    Life,
}

/// Sounds the arena asks for, as they happen (see [`Arena::take_sounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The robot fired.
    Shot,
    /// An enemy was hit and lives on.
    Hit,
    /// An enemy was destroyed.
    Death,
    /// A splitter broke in two.
    Split,
    /// A turret fired.
    EnemyShot,
    /// Rapid fire or triple shot picked up.
    Pickup,
    /// An extra life picked up.
    Life,
    /// The robot was hit.
    PlayerHit,
    /// A wave begins.
    Wave,
    /// A wave is cleared.
    Clear,
}

/// What a step did that the screen shows; the most important if several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// Rapid fire or triple shot picked up.
    Power(Power),
    ExtraLife,
    /// A new wave began (`Arena::wave`).
    Wave,
    /// The wave was cleared, scoring its bonus.
    Clear,
    /// The robot was hit and has lives left.
    Hit,
    /// The last life is gone.
    GameOver,
}

impl Event {
    fn rank(self) -> u8 {
        match self {
            Event::Nothing => 0,
            Event::Power(_) => 1,
            Event::ExtraLife => 2,
            Event::Wave => 3,
            Event::Clear => 4,
            Event::Hit => 5,
            Event::GameOver => 6,
        }
    }
}

/// What the player asks for in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Which way to walk; clamped to length 1 (a tilt below 1 walks slower).
    pub mv: Vec2,
    /// Which way to aim; while set the robot fires.
    pub aim: Option<Vec2>,
}

impl Input {
    /// This input, with `other`'s movement and aim where this has none.
    pub fn or(self, other: Input) -> Input {
        Input {
            mv: if self.mv == Vec2::ZERO {
                other.mv
            } else {
                self.mv
            },
            aim: self.aim.or(other.aim),
        }
    }
}

/// One of 8 directions from four held keys (opposites cancel), as whole
/// steps on each axis: `(1, 1)` is down and right, not yet unit length.
pub fn dir8(up: bool, down: bool, left: bool, right: bool) -> Vec2 {
    let axis = |minus: bool, plus: bool| f32::from(i8::from(plus) - i8::from(minus));
    Vec2::new(axis(left, right), axis(up, down))
}

/// A finger on the screen: where it landed and where it is (canvas px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finger {
    pub start: Vec2,
    pub at: Vec2,
}

/// A virtual thumbstick: where the thumb landed, and how far it is tilted
/// (length 0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stick {
    pub origin: Vec2,
    pub tilt: Vec2,
}

/// The two thumbsticks: the move stick on the left, the aim stick on the
/// right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sticks {
    pub left: Option<Stick>,
    pub right: Option<Stick>,
}

/// How far a thumb that landed at `start` and is now `at` tilts its stick.
pub fn stick_tilt(start: Vec2, at: Vec2) -> Vec2 {
    ((at - start) * (1.0 / STICK_RADIUS)).clamped(1.0)
}

/// The sticks from the fingers on the screen, oldest first. A finger
/// belongs to the half it landed in (left of `split_x` moves, right of it
/// aims) wherever it slides, so the thumbs never take each other's stick;
/// if two land in one half the newest works it.
pub fn sticks(fingers: &[Finger], split_x: f32) -> Sticks {
    let mut sticks = Sticks::default();
    for finger in fingers {
        let stick = Some(Stick {
            origin: finger.start,
            tilt: stick_tilt(finger.start, finger.at),
        });
        if finger.start.x < split_x {
            sticks.left = stick;
        } else {
            sticks.right = stick;
        }
    }
    sticks
}

impl Sticks {
    /// The input the sticks give: the left one walks (as far as it is
    /// tilted), the right one aims and fires; a tilt under [`STICK_DEAD`]
    /// does nothing.
    pub fn input(self) -> Input {
        let live = |stick: Option<Stick>| {
            stick
                .map(|stick| stick.tilt)
                .filter(|tilt| tilt.length() >= STICK_DEAD)
        };
        Input {
            mv: live(self.left).unwrap_or(Vec2::ZERO),
            aim: live(self.right),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub pos: Vec2,
    /// The way it looks: the aim, or the way it last walked.
    pub facing: Vec2,
    /// Steps it cannot be hit (it blinks).
    pub invulnerable: u32,
    /// Steps until the next shot.
    pub cooldown: u32,
    /// Steps of rapid fire and of triple shot left.
    pub rapid: u32,
    pub triple: u32,
}

impl Player {
    /// A robot in the middle of the floor, looking up.
    pub fn new() -> Self {
        Self {
            pos: Vec2::new(WIDTH / 2.0, HEIGHT / 2.0),
            facing: Vec2::new(0.0, -1.0),
            invulnerable: 0,
            cooldown: 0,
            rapid: 0,
            triple: 0,
        }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    pub kind: Kind,
    pub pos: Vec2,
    /// This step's motion.
    pub vel: Vec2,
    /// Hits left.
    pub hp: u32,
    /// Steps it shows white after a hit.
    pub flash: u32,
    /// A turret's steps until it fires.
    pub reload: u32,
    /// A drone's steps until it turns.
    pub turn: u32,
    /// Which way it circles or slides round a pillar: 1 or -1.
    pub side: f32,
    /// Steps since it came in.
    pub age: u32,
}

impl Enemy {
    pub fn radius(&self) -> f32 {
        self.kind.radius()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pickup {
    pub pos: Vec2,
    pub power: Power,
    /// Steps left on the floor.
    pub life: u32,
}

/// A gate flashing before an enemy comes through it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warning {
    pub gate: Gate,
    pub kind: Kind,
    /// Steps left.
    pub timer: u32,
}

/// A bit of debris, only for show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: u32,
}

/// What a bullet's path meets first.
enum Target {
    Enemy(usize),
    Pillar,
}

pub struct Arena {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    /// Turret shots.
    pub shots: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub warnings: Vec<Warning>,
    pub sparks: Vec<Spark>,
    pub score: u32,
    /// Lives left, counting the one in play.
    pub lives: u32,
    pub wave: u32,
    /// Kills since the last hit.
    pub streak: u32,
    /// Enemies of this wave still to come, next last.
    pub pending: Vec<Kind>,
    /// Steps until the next wave, while between waves.
    pub between: u32,
    /// Steps until the next warning.
    pub spawn_timer: u32,
    event: Event,
    sounds: Vec<Sound>,
    rng: fastrand::Rng,
}

impl Arena {
    /// A new game: the robot in the middle and the first wave on its way.
    pub fn new(seed: u64) -> Self {
        Self {
            player: Player::new(),
            enemies: Vec::new(),
            bullets: Vec::new(),
            shots: Vec::new(),
            pickups: Vec::new(),
            warnings: Vec::new(),
            sparks: Vec::new(),
            score: 0,
            lives: START_LIVES,
            wave: 0,
            streak: 0,
            pending: Vec::new(),
            between: FIRST_DELAY,
            spawn_timer: 0,
            event: Event::Nothing,
            sounds: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// The sounds asked for since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// What a kill scores times now: one more for every
    /// [`MULTIPLIER_KILLS`] kills since the last hit, up to the most.
    pub fn multiplier(&self) -> u32 {
        (1 + self.streak / MULTIPLIER_KILLS).min(MAX_MULTIPLIER)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, input: Input) -> Event {
        self.event = Event::Nothing;
        self.walk(input.mv);
        self.fire(input.aim);
        self.steer();
        self.fly_bullets();
        self.move_enemies();
        self.turrets_fire();
        self.fly_shots();
        self.touch_enemies();
        self.collect();
        self.tick();
        self.spawn();
        self.waves();
        if self.lives == 0 {
            self.raise(Event::GameOver);
        }
        self.event
    }

    fn raise(&mut self, event: Event) {
        if event.rank() > self.event.rank() {
            self.event = event;
        }
    }

    fn walk(&mut self, mv: Vec2) {
        let player = &mut self.player;
        let mv = mv.clamped(1.0);
        (player.pos, _) = settle(player.pos + mv * PLAYER_SPEED, PLAYER_RADIUS);
        if mv.length() > 0.1 {
            player.facing = mv.normalized();
        }
    }

    /// Aim, and fire if the gun is ready.
    fn fire(&mut self, aim: Option<Vec2>) {
        let player = &mut self.player;
        player.cooldown = player.cooldown.saturating_sub(1);
        let Some(aim) = aim.map(Vec2::normalized).filter(|aim| *aim != Vec2::ZERO) else {
            return;
        };
        player.facing = aim;
        if player.cooldown > 0 || self.bullets.len() >= MAX_BULLETS {
            return;
        }
        player.cooldown = if player.rapid > 0 {
            RAPID_COOLDOWN
        } else {
            FIRE_COOLDOWN
        };
        let angles: &[f32] = if player.triple > 0 {
            &[0.0, -TRIPLE_SPREAD, TRIPLE_SPREAD]
        } else {
            &[0.0]
        };
        for &angle in angles {
            self.bullets.push(Bullet {
                pos: player.pos,
                vel: aim.rotated(angle) * BULLET_SPEED,
            });
        }
        self.sounds.push(Sound::Shot);
    }

    /// Each enemy picks this step's motion.
    fn steer(&mut self) {
        let target = self.player.pos;
        for enemy in &mut self.enemies {
            enemy.age += 1;
            enemy.flash = enemy.flash.saturating_sub(1);
            let to = target - enemy.pos;
            let toward = to.normalized();
            let speed = enemy.kind.speed();
            enemy.vel = match enemy.kind {
                Kind::Chaser | Kind::Splitter | Kind::Bit | Kind::Brute => toward * speed,
                Kind::Wanderer => {
                    enemy.turn = enemy.turn.saturating_sub(1);
                    if enemy.turn == 0 {
                        let (low, high) = WANDER_STEPS;
                        enemy.turn = self.rng.u32(low..=high);
                        let heading = if self.rng.bool() && toward != Vec2::ZERO {
                            toward.rotated((self.rng.f32() - 0.5) * 1.2)
                        } else {
                            Vec2::from_angle(self.rng.f32() * TAU)
                        };
                        heading * speed
                    } else {
                        enemy.vel
                    }
                }
                Kind::Shooter => {
                    let distance = to.length();
                    if distance > SHOOTER_FAR {
                        toward * speed
                    } else if distance < SHOOTER_NEAR {
                        -toward * speed
                    } else {
                        toward.perp() * (enemy.side * speed * 0.6)
                    }
                }
            };
        }
    }

    /// Each bullet hits the first enemy or pillar its path this step
    /// meets, or flies on; one leaving the floor is gone.
    fn fly_bullets(&mut self) {
        let mut i = 0;
        while i < self.bullets.len() {
            let bullet = self.bullets[i];
            let enemies = self
                .enemies
                .iter()
                .enumerate()
                .filter_map(|(index, enemy)| {
                    let motion = bullet.vel - enemy.vel;
                    let reach = enemy.radius() + BULLET_RADIUS;
                    sweep_hit(bullet.pos, motion, enemy.pos, reach)
                        .map(|t| (t, Target::Enemy(index)))
                });
            let pillars = PILLARS.iter().filter_map(|&block| {
                segment_box(bullet.pos, bullet.vel, block, BULLET_RADIUS)
                    .map(|t| (t, Target::Pillar))
            });
            let first = enemies.chain(pillars).min_by(|a, b| a.0.total_cmp(&b.0));
            match first {
                Some((_, Target::Enemy(index))) => {
                    self.bullets.swap_remove(i);
                    self.damage(index, bullet.vel.normalized());
                }
                Some((t, Target::Pillar)) => {
                    self.bullets.swap_remove(i);
                    let at = bullet.pos + bullet.vel * t;
                    self.burst(at, 2, 0.8);
                }
                None => {
                    let bullet = &mut self.bullets[i];
                    bullet.pos += bullet.vel;
                    if inside(bullet.pos) {
                        i += 1;
                    } else {
                        self.bullets.swap_remove(i);
                    }
                }
            }
        }
    }

    /// A hit on the enemy at `index` from a bullet going `dir`.
    fn damage(&mut self, index: usize, dir: Vec2) {
        let enemy = &mut self.enemies[index];
        enemy.hp = enemy.hp.saturating_sub(1);
        if enemy.hp > 0 {
            enemy.flash = FLASH_STEPS;
            if enemy.kind == Kind::Brute {
                (enemy.pos, _) = settle(enemy.pos + dir * BRUTE_KNOCKBACK, enemy.radius());
            }
            self.sounds.push(Sound::Hit);
            return;
        }
        let enemy = self.enemies.swap_remove(index);
        self.kill(enemy);
    }

    /// Score a destroyed enemy, break a splitter, maybe drop a pickup.
    fn kill(&mut self, enemy: Enemy) {
        self.score = self
            .score
            .saturating_add(enemy.kind.points() * self.multiplier());
        self.streak += 1;
        self.burst(enemy.pos, 8, 1.4);
        if enemy.kind == Kind::Splitter {
            self.sounds.push(Sound::Split);
            let across = if enemy.vel == Vec2::ZERO {
                Vec2::new(1.0, 0.0)
            } else {
                enemy.vel.normalized().perp()
            };
            for side in [-1.0, 1.0] {
                let mut bit = self.new_enemy(Kind::Bit, enemy.pos + across * (side * 5.0));
                bit.side = side;
                self.enemies.push(bit);
            }
        } else {
            self.sounds.push(Sound::Death);
        }
        if self.pickups.len() < MAX_PICKUPS && self.rng.f32() < PICKUP_CHANCE {
            let power = if self.rng.f32() < LIFE_SHARE {
                Power::Life
            } else if self.rng.bool() {
                Power::Rapid
            } else {
                Power::Triple
            };
            let (pos, _) = settle(enemy.pos, PICKUP_RADIUS);
            self.pickups.push(Pickup {
                pos,
                power,
                life: PICKUP_STEPS,
            });
        }
    }

    /// A new enemy of `kind` at `pos` (settled on the floor).
    fn new_enemy(&mut self, kind: Kind, pos: Vec2) -> Enemy {
        let (low, high) = SHOOTER_RELOAD;
        Enemy {
            kind,
            pos: settle(pos, kind.radius()).0,
            vel: Vec2::ZERO,
            hp: kind.hp(),
            flash: 0,
            reload: self.rng.u32(low / 2..=high / 2),
            turn: 0,
            side: if self.rng.bool() { 1.0 } else { -1.0 },
            age: 0,
        }
    }

    /// Move every enemy, keep it on the floor, round the pillars and out
    /// of the others.
    fn move_enemies(&mut self) {
        for enemy in &mut self.enemies {
            let radius = enemy.radius();
            let wanted = enemy.pos + enemy.vel;
            let (mut pos, pushed) = settle(wanted, radius);
            if enemy.kind == Kind::Wanderer {
                // Bounce off walls and pillars.
                if pos.x != wanted.x {
                    enemy.vel.x = -enemy.vel.x;
                }
                if pos.y != wanted.y {
                    enemy.vel.y = -enemy.vel.y;
                }
            } else if let Some(normal) = pushed {
                // Blocked by a pillar: slide along its face, towards the
                // robot if that is clearly one way, else the enemy's own way
                // (which walks it round the pillar without rocking back).
                let face = normal.perp();
                let along = enemy.vel.dot(face);
                let slide = if along.abs() > SLIDE_FOLLOW * enemy.kind.speed() {
                    face * along.signum()
                } else {
                    face * enemy.side
                };
                (pos, _) = settle(pos + slide * enemy.kind.speed(), radius);
            }
            enemy.pos = pos;
        }
        self.separate();
    }

    /// Push overlapping enemies apart.
    fn separate(&mut self) {
        let count = self.enemies.len();
        for i in 0..count {
            for j in i + 1..count {
                let (a, b) = (self.enemies[i], self.enemies[j]);
                let apart = b.pos - a.pos;
                let least = a.radius() + b.radius();
                let distance = apart.length();
                if distance >= least {
                    continue;
                }
                let normal = if distance > 1e-4 {
                    apart * (1.0 / distance)
                } else {
                    Vec2::new(a.side, 0.0)
                };
                let push = normal * ((least - distance) / 2.0);
                self.enemies[i].pos = settle(a.pos - push, a.radius()).0;
                self.enemies[j].pos = settle(b.pos + push, b.radius()).0;
            }
        }
    }

    fn turrets_fire(&mut self) {
        let target = self.player.pos;
        for i in 0..self.enemies.len() {
            let enemy = &mut self.enemies[i];
            if enemy.kind != Kind::Shooter {
                continue;
            }
            enemy.reload = enemy.reload.saturating_sub(1);
            if enemy.reload > 0 || self.shots.len() >= MAX_ENEMY_SHOTS {
                continue;
            }
            let (low, high) = SHOOTER_RELOAD;
            enemy.reload = self.rng.u32(low..=high);
            let aim = (target - enemy.pos).normalized();
            let pos = enemy.pos;
            self.shots.push(Bullet {
                pos,
                vel: aim * ENEMY_SHOT_SPEED,
            });
            self.sounds.push(Sound::EnemyShot);
        }
    }

    /// Turret shots fly; walls and pillars stop them; one reaching the
    /// robot hits it.
    fn fly_shots(&mut self) {
        let player = self.player.pos;
        let mut hit = false;
        self.shots.retain_mut(|shot| {
            let blocked = PILLARS
                .iter()
                .any(|&block| segment_box(shot.pos, shot.vel, block, ENEMY_SHOT_RADIUS).is_some());
            let reach = PLAYER_RADIUS + ENEMY_SHOT_RADIUS;
            if sweep_hit(shot.pos, shot.vel, player, reach).is_some() {
                hit = true;
                return false;
            }
            shot.pos += shot.vel;
            !blocked && inside(shot.pos)
        });
        if hit {
            self.hurt();
        }
    }

    fn touch_enemies(&mut self) {
        let player = self.player.pos;
        let touching = self.enemies.iter().any(|enemy| {
            (enemy.pos - player).length() < enemy.radius() + PLAYER_RADIUS - CONTACT_SLACK
        });
        if touching {
            self.hurt();
        }
    }

    /// The robot is hit, unless it is blinking.
    fn hurt(&mut self) {
        if self.player.invulnerable > 0 || self.lives == 0 {
            return;
        }
        self.lives -= 1;
        self.streak = 0;
        self.player.invulnerable = INVULNERABLE_STEPS;
        self.shots.clear();
        let centre = self.player.pos;
        for enemy in &mut self.enemies {
            let away = enemy.pos - centre;
            if away.length() < BLAST_RADIUS {
                let dir = if away == Vec2::ZERO {
                    Vec2::new(0.0, -1.0)
                } else {
                    away.normalized()
                };
                enemy.pos = settle(centre + dir * BLAST_RADIUS, enemy.radius()).0;
            }
        }
        self.sounds.push(Sound::PlayerHit);
        self.burst(centre, 14, 1.8);
        self.raise(Event::Hit);
    }

    fn collect(&mut self) {
        let player = self.player.pos;
        let mut taken = Vec::new();
        self.pickups.retain(|pickup| {
            let near = (pickup.pos - player).length() < PICKUP_RADIUS + PLAYER_RADIUS;
            if near {
                taken.push(pickup.power);
            }
            !near
        });
        for power in taken {
            match power {
                Power::Rapid => self.player.rapid = POWER_STEPS,
                Power::Triple => self.player.triple = POWER_STEPS,
                Power::Life => {
                    self.lives = (self.lives + 1).min(MAX_LIVES);
                    self.sounds.push(Sound::Life);
                    self.raise(Event::ExtraLife);
                    continue;
                }
            }
            self.sounds.push(Sound::Pickup);
            self.raise(Event::Power(power));
        }
    }

    /// Count down timers, fade pickups, move sparks.
    fn tick(&mut self) {
        let player = &mut self.player;
        player.invulnerable = player.invulnerable.saturating_sub(1);
        player.rapid = player.rapid.saturating_sub(1);
        player.triple = player.triple.saturating_sub(1);
        for pickup in &mut self.pickups {
            pickup.life = pickup.life.saturating_sub(1);
        }
        self.pickups.retain(|pickup| pickup.life > 0);
        for spark in &mut self.sparks {
            spark.pos += spark.vel;
            spark.life = spark.life.saturating_sub(1);
        }
        self.sparks.retain(|spark| spark.life > 0);
    }

    /// Warnings count down and bring their enemy in; the wave's next
    /// enemy gets a warning at a gate away from the robot.
    fn spawn(&mut self) {
        let player = self.player.pos;
        let mut arrived = Vec::new();
        for warning in &mut self.warnings {
            warning.timer = warning.timer.saturating_sub(1);
            if warning.timer > 0 {
                continue;
            }
            if (warning.gate.spawn_point() - player).length() < SPAWN_CLEARANCE {
                // The robot walked up to the gate: warn at the farthest one.
                warning.gate = farthest_gate(player);
                warning.timer = WARN_STEPS;
            } else {
                arrived.push(*warning);
            }
        }
        self.warnings.retain(|warning| warning.timer > 0);
        for warning in arrived {
            let enemy = self.new_enemy(warning.kind, warning.gate.spawn_point());
            self.enemies.push(enemy);
        }

        if self.pending.is_empty() {
            return;
        }
        self.spawn_timer = self.spawn_timer.saturating_sub(1);
        let room = self.enemies.len() + self.warnings.len() < MAX_ALIVE;
        if self.spawn_timer > 0 || !room {
            return;
        }
        let free: Vec<Gate> = Gate::ALL
            .into_iter()
            .filter(|gate| (gate.spawn_point() - player).length() >= SPAWN_CLEARANCE)
            .filter(|gate| self.warnings.iter().all(|w| w.gate != *gate))
            .collect();
        if free.is_empty() {
            return; // try again next step
        }
        let gate = free[self.rng.usize(..free.len())];
        if let Some(kind) = self.pending.pop() {
            self.warnings.push(Warning {
                gate,
                kind,
                timer: WARN_STEPS,
            });
            self.spawn_timer = spawn_interval(self.wave);
        }
    }

    /// Clear a finished wave and start the next one after a pause.
    fn waves(&mut self) {
        if self.between > 0 {
            self.between -= 1;
            if self.between == 0 {
                self.start_wave();
            }
            return;
        }
        let done = self.pending.is_empty() && self.warnings.is_empty() && self.enemies.is_empty();
        if done && self.lives > 0 {
            self.score = self.score.saturating_add(WAVE_BONUS * self.wave);
            self.between = WAVE_DELAY;
            self.sounds.push(Sound::Clear);
            self.raise(Event::Clear);
        }
    }

    fn start_wave(&mut self) {
        self.wave += 1;
        let mut plan: Vec<Kind> = Vec::new();
        let mut brutes = Vec::new();
        for (kind, count) in wave_counts(self.wave) {
            let into = if kind == Kind::Brute {
                &mut brutes
            } else {
                &mut plan
            };
            into.extend(std::iter::repeat_n(kind, count));
        }
        self.rng.shuffle(&mut plan);
        // `pending` is taken from the end: brutes come last.
        brutes.extend(plan);
        self.pending = brutes;
        self.spawn_timer = 1;
        self.sounds.push(Sound::Wave);
        self.raise(Event::Wave);
    }

    /// Debris flying out from `pos`.
    fn burst(&mut self, pos: Vec2, count: usize, speed: f32) {
        for _ in 0..count {
            let vel = Vec2::from_angle(self.rng.f32() * TAU) * (speed * (0.3 + self.rng.f32()));
            let life = SPARK_LIFE / 2 + self.rng.u32(..SPARK_LIFE / 2);
            self.sparks.push(Spark { pos, vel, life });
        }
    }
}

/// The gate whose spawn point is farthest from `pos`.
pub fn farthest_gate(pos: Vec2) -> Gate {
    Gate::ALL
        .into_iter()
        .max_by(|a, b| {
            let far = |gate: &Gate| (gate.spawn_point() - pos).length();
            far(a).total_cmp(&far(b))
        })
        .unwrap_or(Gate::Top)
}

#[cfg(test)]
mod tests;
