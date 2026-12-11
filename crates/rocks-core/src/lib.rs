//! Rocks rules with no engine code: a ship that turns, thrusts and coasts
//! on a field that wraps at every edge, short-lived shots, and rocks that
//! split from large to medium to small and then break up. Clearing the
//! field brings a bigger wave; three ships a game and an extra one every
//! [`EXTRA_LIFE_POINTS`]. All speeds are per 1/60 s step; positions are
//! field pixels, origin top-left, `y` growing downwards.
//!
//! Everything collides as circles. Shots are the fastest thing on the field,
//! so each shot sweeps its whole step against each rock (see [`sweep_hit`])
//! and cannot pass through a small rock between two steps.

use std::f32::consts::TAU;

mod autopilot;
pub use autopilot::{AIM_TOLERANCE, DANGER_GAP, autopilot};
use std::ops::{Add, AddAssign, Mul, Sub};

pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 288.0;

/// The ship's collision circle (its sprite reaches [`SHIP_NOSE`] ahead).
pub const SHIP_RADIUS: f32 = 6.0;
/// How far the nose is ahead of the ship's centre; shots leave from it.
pub const SHIP_NOSE: f32 = 10.0;
/// Radians the ship turns per step: a full turn in about 1.4 s.
pub const TURN_SPEED: f32 = 0.075;
/// Speed gained per step of thrust: top speed in about 1 s.
pub const THRUST: f32 = 0.07;
/// Speed kept each step: a coasting ship loses half its speed in about
/// 70 steps, so it drifts but can be stopped by letting go.
pub const DRAG: f32 = 0.99;
/// The ship's top speed: crosses the field's width in about 1.7 s.
pub const SHIP_MAX_SPEED: f32 = 3.5;

/// A shot's speed relative to the ship.
pub const SHOT_SPEED: f32 = 6.0;
/// Steps a shot lives: at rest it flies 270 px, three quarters of the width.
pub const SHOT_LIFE: u32 = 45;
pub const SHOT_RADIUS: f32 = 1.0;
/// Shots on the field at once.
pub const MAX_SHOTS: usize = 4;
/// Steps between shots while fire is held.
pub const FIRE_COOLDOWN: u32 = 9;

/// Large rocks split into two medium ones, medium into two small.
pub const SPLIT_INTO: usize = 2;
/// Children leave at the parent's heading turned by this much (radians),
/// one to each side.
pub const SPLIT_SPREAD: (f32, f32) = (0.35, 0.9);
/// The most a rock spins per step (radians), either way.
pub const MAX_SPIN: f32 = 0.03;
/// A rock's outline: this many spokes, each between `SHAPE_MIN` and 1
/// times its radius.
pub const SHAPE_SPOKES: usize = 9;
pub const SHAPE_MIN: f32 = 0.6;

pub const START_LIVES: u32 = 3;
pub const MAX_LIVES: u32 = 9;
/// An extra ship at every multiple of this score.
pub const EXTRA_LIFE_POINTS: u32 = 10_000;
/// Steps after a loss before the next ship may appear.
pub const RESPAWN_STEPS: u32 = 90;
/// The next ship waits for the centre to be clear, but at most this many
/// steps more; then it appears anyway, shielded.
pub const RESPAWN_TIMEOUT: u32 = 240;
/// The centre is clear when no rock's edge is closer than this.
pub const SAFE_RADIUS: f32 = 48.0;
/// Steps a new ship cannot be hit (it blinks).
pub const SHIELD_STEPS: u32 = 120;

/// Large rocks in the first wave, one more each wave, up to the most.
pub const FIRST_WAVE_ROCKS: usize = 4;
pub const MAX_WAVE_ROCKS: usize = 11;
/// Steps between clearing the field and the next wave.
pub const WAVE_DELAY: u32 = 90;
/// New rocks appear at least this far from the ship (or the centre).
pub const SPAWN_CLEARANCE: f32 = 100.0;
/// Each wave's rocks are this much faster than the last's, up to the cap.
pub const WAVE_SPEEDUP: f32 = 0.06;
pub const MAX_WAVE_SPEEDUP: f32 = 1.6;

/// Steps between engine sounds while thrust is held.
pub const THRUST_SOUND_STEPS: u32 = 9;
/// Steps a spark of debris lives, at most.
pub const SPARK_LIFE: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Large,
    Medium,
    Small,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Large, Size::Medium, Size::Small];

    /// The collision radius, which the outline's tips reach.
    pub fn radius(self) -> f32 {
        match self {
            Size::Large => 18.0,
            Size::Medium => 11.0,
            Size::Small => 6.0,
        }
    }

    /// Smaller rocks are harder to hit, so they are worth more.
    pub fn points(self) -> u32 {
        match self {
            Size::Large => 20,
            Size::Medium => 50,
            Size::Small => 100,
        }
    }

    /// Slowest and fastest speed of a new rock of this size (before the
    /// wave speed-up). The ranges do not overlap, so the pieces of a
    /// broken rock always move faster than it did.
    pub fn speed(self) -> (f32, f32) {
        match self {
            Size::Large => (0.3, 0.6),
            Size::Medium => (0.65, 1.05),
            Size::Small => (1.1, 1.6),
        }
    }

    /// What a hit breaks it into, if anything.
    pub fn smaller(self) -> Option<Size> {
        match self {
            Size::Large => Some(Size::Medium),
            Size::Medium => Some(Size::Small),
            Size::Small => None,
        }
    }
}

/// Sounds the field asks for, as they happen (see [`Field::take_sounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Fire,
    /// A rock of this size broke.
    Break(Size),
    /// The engine, every [`THRUST_SOUND_STEPS`] while thrust is held.
    Thrust,
    /// The ship was hit.
    Explode,
    ExtraLife,
    /// A new wave (from the second on).
    Wave,
}

/// What a step did that the screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    ExtraLife,
    /// A new wave began (`Field::wave`).
    Wave,
    /// The last ship is gone.
    GameOver,
}

/// The controls held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub thrust: bool,
    pub fire: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// A unit vector at `angle` radians clockwise from straight up.
    pub fn from_angle(angle: f32) -> Self {
        Vec2::new(angle.sin(), -angle.cos())
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The angle clockwise from straight up, as in [`Vec2::from_angle`].
    pub fn angle(self) -> f32 {
        self.x.atan2(-self.y)
    }

    /// Turned `angle` radians clockwise on screen.
    pub fn rotated(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        Vec2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    /// Brought back onto the field across the edges.
    pub fn wrapped(self) -> Vec2 {
        Vec2::new(self.x.rem_euclid(WIDTH), self.y.rem_euclid(HEIGHT))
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

/// The shortest way from `from` to `to` on the wrapping field.
pub fn offset(from: Vec2, to: Vec2) -> Vec2 {
    let short = |d: f32, size: f32| d - size * (d / size).round();
    Vec2::new(short(to.x - from.x, WIDTH), short(to.y - from.y, HEIGHT))
}

/// The distance between two points on the wrapping field.
pub fn distance(a: Vec2, b: Vec2) -> f32 {
    offset(a, b).length()
}

/// Whether something at `start` moving `motion` this step comes within
/// `reach` of `centre` (all relative to the field, wrapped), and how far
/// along the step (0 to 1) it first does. A swept test: what matters is
/// the closest approach along the whole path, not just where the step ends.
pub fn sweep_hit(start: Vec2, motion: Vec2, centre: Vec2, reach: f32) -> Option<f32> {
    let from = offset(centre, start);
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Radians clockwise from straight up.
    pub angle: f32,
    /// Steps of shield left; a shielded ship cannot be hit.
    pub shield: u32,
    /// Thrust was held this step (for the flame).
    pub thrusting: bool,
}

impl Ship {
    /// A new ship at the centre, at rest, nose up, shielded.
    pub fn new() -> Self {
        Self {
            pos: Vec2::new(WIDTH / 2.0, HEIGHT / 2.0),
            vel: Vec2::default(),
            angle: 0.0,
            shield: SHIELD_STEPS,
            thrusting: false,
        }
    }

    pub fn heading(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }

    pub fn nose(&self) -> Vec2 {
        (self.pos + self.heading() * SHIP_NOSE).wrapped()
    }
}

impl Default for Ship {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Steps left.
    pub life: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rock {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Size,
    /// How far it has turned, and how fast it turns (radians per step).
    pub angle: f32,
    pub spin: f32,
    /// Picks the outline, so a rock keeps its shape as it turns.
    pub seed: u32,
}

impl Rock {
    pub fn radius(&self) -> f32 {
        self.size.radius()
    }

    /// The outline: each spoke's length as a fraction of the radius, from
    /// [`SHAPE_MIN`] to 1, the same for the same seed.
    pub fn outline(&self) -> [f32; SHAPE_SPOKES] {
        let mut state = u64::from(self.seed);
        std::array::from_fn(|_| {
            // splitmix64: well mixed even for neighbouring seeds.
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            let unit = (z >> 40) as f32 / (1u64 << 24) as f32;
            SHAPE_MIN + (1.0 - SHAPE_MIN) * unit
        })
    }

    /// How far the edge is from the centre at `angle` on screen, with the
    /// rock's turn taken into account: the spokes joined by straight-ish
    /// interpolation.
    pub fn edge(&self, angle: f32) -> f32 {
        let outline = self.outline();
        let at = (angle - self.angle).rem_euclid(TAU) / TAU * SHAPE_SPOKES as f32;
        let i = (at as usize).min(SHAPE_SPOKES - 1);
        let t = at - i as f32;
        let (a, b) = (outline[i], outline[(i + 1) % SHAPE_SPOKES]);
        (a + (b - a) * t) * self.radius()
    }

    /// Whether the point `from` the rock's centre is inside its outline.
    pub fn covers(&self, from: Vec2) -> bool {
        from.length() <= self.edge(from.angle())
    }
}

/// A bit of debris, only for show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: u32,
}

pub struct Field {
    /// `None` while the next ship is waiting.
    pub ship: Option<Ship>,
    pub shots: Vec<Shot>,
    pub rocks: Vec<Rock>,
    pub sparks: Vec<Spark>,
    pub score: u32,
    /// Ships left, counting the one in play.
    pub lives: u32,
    pub wave: u32,
    /// Steps since the ship was lost, while it is.
    pub lost_for: u32,
    /// Steps since the field was cleared, while it is.
    pub clear_for: u32,
    pub cooldown: u32,
    thrust_sound: u32,
    sounds: Vec<Sound>,
    rng: fastrand::Rng,
}

impl Field {
    /// A new game: a ship at the centre and the first wave around it.
    pub fn new(seed: u64) -> Self {
        let mut field = Self {
            ship: Some(Ship::new()),
            shots: Vec::new(),
            rocks: Vec::new(),
            sparks: Vec::new(),
            score: 0,
            lives: START_LIVES,
            wave: 0,
            lost_for: 0,
            clear_for: 0,
            cooldown: 0,
            thrust_sound: 0,
            sounds: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
        };
        field.next_wave();
        field.sounds.clear(); // the game's start sound stands in for it
        field
    }

    /// The sounds asked for since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Large rocks in the given wave (1 is the first).
    pub fn wave_rocks(wave: u32) -> usize {
        (FIRST_WAVE_ROCKS + wave.saturating_sub(1) as usize).min(MAX_WAVE_ROCKS)
    }

    /// The speed factor of a wave's rocks.
    pub fn wave_speed(wave: u32) -> f32 {
        (1.0 + WAVE_SPEEDUP * wave.saturating_sub(1) as f32).min(MAX_WAVE_SPEEDUP)
    }

    /// Where new rocks must keep away from: the ship, or the centre where
    /// the next one appears.
    fn guarded(&self) -> Vec2 {
        self.ship.map_or(Ship::new().pos, |ship| ship.pos)
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        self.clear_for = 0;
        let guarded = self.guarded();
        for _ in 0..Self::wave_rocks(self.wave) {
            let pos = self.spawn_point(guarded);
            let rock = self.new_rock(pos, Size::Large, None);
            self.rocks.push(rock);
        }
        self.sounds.push(Sound::Wave);
    }

    /// A random point at least [`SPAWN_CLEARANCE`] from `guarded`.
    fn spawn_point(&mut self, guarded: Vec2) -> Vec2 {
        for _ in 0..100 {
            let pos = Vec2::new(self.rng.f32() * WIDTH, self.rng.f32() * HEIGHT);
            if distance(pos, guarded) >= SPAWN_CLEARANCE {
                return pos;
            }
        }
        // The far corner of the wrapping field is always far enough.
        (guarded + Vec2::new(WIDTH / 2.0, HEIGHT / 2.0)).wrapped()
    }

    /// A rock of `size` at `pos`, heading at random or near `heading`.
    fn new_rock(&mut self, pos: Vec2, size: Size, heading: Option<f32>) -> Rock {
        let (slow, fast) = size.speed();
        let speed = (slow + (fast - slow) * self.rng.f32()) * Self::wave_speed(self.wave);
        let angle = heading.unwrap_or_else(|| self.rng.f32() * TAU);
        Rock {
            pos,
            vel: Vec2::from_angle(angle) * speed,
            size,
            angle: self.rng.f32() * TAU,
            spin: (self.rng.f32() * 2.0 - 1.0) * MAX_SPIN,
            seed: self.rng.u32(..),
        }
    }

    /// Break the rock at `index`: score it, and put its children (if any)
    /// in its place, heading off to either side of it.
    pub fn break_rock(&mut self, index: usize) {
        let rock = self.rocks.swap_remove(index);
        self.add_score(rock.size.points());
        self.sounds.push(Sound::Break(rock.size));
        self.burst(rock.pos, 6, 1.5);
        let Some(size) = rock.size.smaller() else {
            return;
        };
        let heading = if rock.vel.length() > 0.0 {
            rock.vel.angle()
        } else {
            self.rng.f32() * TAU
        };
        for side in [-1.0, 1.0].into_iter().take(SPLIT_INTO) {
            let (low, high) = SPLIT_SPREAD;
            let turn = side * (low + (high - low) * self.rng.f32());
            let child = self.new_rock(rock.pos, size, Some(heading + turn));
            self.rocks.push(child);
        }
    }

    fn add_score(&mut self, points: u32) {
        let before = self.score / EXTRA_LIFE_POINTS;
        self.score = self.score.saturating_add(points);
        if self.score / EXTRA_LIFE_POINTS > before && self.lives < MAX_LIVES {
            self.lives += 1;
            self.sounds.push(Sound::ExtraLife);
        }
    }

    /// Debris flying out from `pos`.
    fn burst(&mut self, pos: Vec2, count: usize, speed: f32) {
        for _ in 0..count {
            let vel = Vec2::from_angle(self.rng.f32() * TAU) * (speed * (0.3 + self.rng.f32()));
            let life = SPARK_LIFE / 2 + self.rng.u32(..SPARK_LIFE / 2);
            self.sparks.push(Spark { pos, vel, life });
        }
    }

    /// Whether no rock comes within [`SAFE_RADIUS`] of the centre.
    pub fn centre_clear(&self) -> bool {
        let centre = Ship::new().pos;
        self.rocks
            .iter()
            .all(|rock| distance(rock.pos, centre) >= SAFE_RADIUS + rock.radius())
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        let lives = self.lives;
        self.fly(held);
        self.shoot_rocks();
        self.move_things();
        self.crash();
        let event = self.after(lives);
        self.sparks.retain(|spark| spark.life > 0);
        event
    }

    /// Turn, thrust and fire.
    fn fly(&mut self, held: Held) {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.thrust_sound = self.thrust_sound.saturating_sub(1);
        let Some(ship) = self.ship.as_mut() else {
            return;
        };
        if held.left != held.right {
            let turn = if held.left { -TURN_SPEED } else { TURN_SPEED };
            ship.angle = (ship.angle + turn).rem_euclid(TAU);
        }
        ship.thrusting = held.thrust;
        if held.thrust {
            ship.vel += ship.heading() * THRUST;
        }
        ship.vel = ship.vel * DRAG;
        let speed = ship.vel.length();
        if speed > SHIP_MAX_SPEED {
            ship.vel = ship.vel * (SHIP_MAX_SPEED / speed);
        }
        ship.shield = ship.shield.saturating_sub(1);
        let ship = *ship;
        if held.thrust && self.thrust_sound == 0 {
            self.thrust_sound = THRUST_SOUND_STEPS;
            self.sounds.push(Sound::Thrust);
        }
        if held.fire && self.cooldown == 0 && self.shots.len() < MAX_SHOTS {
            self.cooldown = FIRE_COOLDOWN;
            self.shots.push(Shot {
                pos: ship.nose(),
                vel: ship.vel + ship.heading() * SHOT_SPEED,
                life: SHOT_LIFE,
            });
            self.sounds.push(Sound::Fire);
        }
    }

    /// Each shot breaks the first rock its path this step meets.
    fn shoot_rocks(&mut self) {
        let mut i = 0;
        while i < self.shots.len() {
            let shot = self.shots[i];
            let first = self
                .rocks
                .iter()
                .enumerate()
                .filter_map(|(index, rock)| {
                    let motion = shot.vel - rock.vel;
                    sweep_hit(shot.pos, motion, rock.pos, rock.radius() + SHOT_RADIUS)
                        .map(|t| (t, index))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            match first {
                Some((_, index)) => {
                    self.shots.remove(i);
                    self.break_rock(index);
                }
                None => i += 1,
            }
        }
    }

    fn move_things(&mut self) {
        if let Some(ship) = self.ship.as_mut() {
            ship.pos = (ship.pos + ship.vel).wrapped();
        }
        for shot in &mut self.shots {
            shot.pos = (shot.pos + shot.vel).wrapped();
            shot.life -= 1;
        }
        self.shots.retain(|shot| shot.life > 0);
        for rock in &mut self.rocks {
            rock.pos = (rock.pos + rock.vel).wrapped();
            rock.angle = (rock.angle + rock.spin).rem_euclid(TAU);
        }
        for spark in &mut self.sparks {
            spark.pos = (spark.pos + spark.vel).wrapped();
            spark.life -= 1;
        }
    }

    /// An unshielded ship touching a rock is lost, and breaks the rock.
    fn crash(&mut self) {
        let Some(ship) = self.ship.filter(|ship| ship.shield == 0) else {
            return;
        };
        let hit = self
            .rocks
            .iter()
            .position(|rock| distance(rock.pos, ship.pos) < rock.radius() + SHIP_RADIUS);
        if let Some(index) = hit {
            self.ship = None;
            self.lost_for = 0;
            self.lives -= 1;
            self.sounds.push(Sound::Explode);
            self.burst(ship.pos, 16, 2.0);
            self.break_rock(index);
        }
    }

    /// Respawn, the next wave and the end of the game.
    fn after(&mut self, lives_before: u32) -> Event {
        let mut event = if self.lives > lives_before {
            Event::ExtraLife
        } else {
            Event::Nothing
        };
        if self.ship.is_none() {
            self.lost_for += 1;
            if self.lost_for >= RESPAWN_STEPS {
                if self.lives == 0 {
                    return Event::GameOver;
                }
                let timed_out = self.lost_for >= RESPAWN_STEPS + RESPAWN_TIMEOUT;
                if self.centre_clear() || timed_out {
                    self.ship = Some(Ship::new());
                }
            }
        }
        if self.rocks.is_empty() {
            self.clear_for += 1;
            if self.clear_for >= WAVE_DELAY {
                self.next_wave();
                event = Event::Wave;
            }
        }
        event
    }
}

#[cfg(test)]
mod tests;
