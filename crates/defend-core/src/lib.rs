//! Defend rules with no engine code: a moon colony of six domes and three
//! launch towers on the ground, and waves of threats falling on them along
//! straight lines. The player picks a point; a tower fires an interceptor
//! that flies there and bursts into a blast that grows, holds and shrinks.
//! A threat caught in a blast is destroyed and bursts too (a chain blast),
//! which can catch more. A wave ends when its threats are gone: unused
//! interceptors and standing domes score a bonus, the towers are rebuilt
//! and the next wave is faster and denser, up to caps. The game is over
//! when every dome is gone.
//!
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, `y` growing downwards. Waves are planned from a seed, so a
//! game repeats exactly for the same seed and inputs.

use std::ops::{Add, AddAssign, Mul, Sub};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 240.0;
/// The ground's surface; domes and towers stand on it.
pub const GROUND_Y: f32 = 224.0;

/// Launch towers, left, centre and right.
pub const TOWER_X: [f32; 3] = [24.0, 160.0, 296.0];
/// Interceptors leave this far above the ground.
pub const TOWER_HEIGHT: f32 = 12.0;
/// Interceptors per tower per wave.
pub const TOWER_AMMO: u32 = 10;
/// Domes, three between each pair of towers.
pub const DOME_X: [f32; 6] = [62.0, 94.0, 126.0, 194.0, 226.0, 258.0];
/// A dome is a half disc this wide either side of its centre.
pub const DOME_RADIUS: f32 = 10.0;
/// A ground burst destroys a tower this close (horizontally) to it.
pub const TOWER_REACH: f32 = 8.0;
/// Threats aim this far above the ground.
pub const TARGET_HEIGHT: f32 = 2.0;

/// An interceptor's speed: it crosses the field's height in 45 steps.
pub const INTERCEPTOR_SPEED: f32 = 5.0;
/// The lowest point that can be aimed at, above the domes' tops.
pub const MAX_AIM_Y: f32 = 196.0;

/// A falling threat's collision radius (its bright head).
pub const THREAT_RADIUS: f32 = 2.0;
/// A drone's collision radius.
pub const DRONE_RADIUS: f32 = 6.0;

/// How a blast grows, holds and shrinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlastShape {
    /// Widest radius, px.
    pub radius: f32,
    /// Steps to grow from nothing to `radius`.
    pub grow: u32,
    /// Steps at `radius`.
    pub hold: u32,
    /// Steps to shrink back to nothing.
    pub shrink: u32,
}

impl BlastShape {
    pub fn steps(self) -> u32 {
        self.grow + self.hold + self.shrink
    }
}

/// An interceptor's burst: 45 steps of danger, 40 px across at its widest.
pub const BURST: BlastShape = BlastShape {
    radius: 20.0,
    grow: 15,
    hold: 10,
    shrink: 20,
};
/// A destroyed threat's own blast: smaller and shorter, so a chain needs
/// threats close together.
pub const CHAIN: BlastShape = BlastShape {
    radius: 12.0,
    grow: 10,
    hold: 6,
    shrink: 12,
};
/// A threat hitting the ground: only for show, it destroys nothing in the
/// sky.
pub const IMPACT: BlastShape = BlastShape {
    radius: 14.0,
    grow: 8,
    hold: 4,
    shrink: 16,
};

/// Threats in the first wave, more each wave, up to the most.
pub const FIRST_WAVE_THREATS: u32 = 8;
pub const MORE_THREATS: u32 = 2;
pub const MAX_WAVE_THREATS: u32 = 22;
/// The first wave's falling speed, faster each wave, up to the most: the
/// first meteors take about 9 s to fall, the fastest about 3.7 s.
pub const BASE_SPEED: f32 = 0.4;
pub const SPEEDUP: f32 = 0.06;
pub const MAX_SPEED: f32 = 1.0;
/// Streaks fall this many times faster than the wave's speed, up to the
/// most.
pub const STREAK_FACTOR: f32 = 1.8;
pub const MAX_STREAK_SPEED: f32 = 1.8;
/// Steps between arrivals in the first wave, fewer each wave, down to the
/// least.
pub const FIRST_INTERVAL: u32 = 70;
pub const FEWER_STEPS: u32 = 6;
pub const MIN_INTERVAL: u32 = 22;
/// The first wave with splitters, with drones and with streaks.
pub const SPLITTER_WAVE: u32 = 2;
pub const DRONE_WAVE: u32 = 3;
pub const STREAK_WAVE: u32 = 4;
/// Chances of a threat being a splitter or a streak, once they come.
pub const SPLITTER_CHANCE: f32 = 0.25;
pub const STREAK_CHANCE: f32 = 0.2;
/// A splitter forks into this many, one more from [`MORE_FORKS_WAVE`].
pub const FORKS: u32 = 2;
pub const MORE_FORKS_WAVE: u32 = 5;
pub const MAX_FORKS: u32 = 3;
/// Splitters fork between these heights: low enough to be caught before,
/// high enough for the forks to be caught after.
pub const SPLIT_Y: (f32, f32) = (80.0, 130.0);
/// Drones cross at a height in this range, this fast, dropping a warhead
/// every [`DRONE_DROP_STEPS`] while over the field, at most
/// [`DRONE_DROPS`].
pub const DRONE_Y: (f32, f32) = (40.0, 80.0);
pub const DRONE_SPEED: f32 = 0.6;
pub const DRONE_DROPS: u32 = 3;
pub const DRONE_DROP_STEPS: u32 = 90;
/// Drones drop only this far inside the side edges.
pub const DRONE_MARGIN: f32 = 32.0;

/// Points, before the wave multiplier; a chain kill scores double.
pub const CHAIN_FACTOR: u32 = 2;
/// The wave multiplier grows by one every this many waves, up to the most.
pub const MULTIPLIER_WAVES: u32 = 2;
pub const MAX_MULTIPLIER: u32 = 6;
/// The wave bonus for each standing dome and each unused interceptor.
pub const DOME_BONUS: u32 = 100;
pub const AMMO_BONUS: u32 = 5;
/// A lost dome comes back at every multiple of this score (banked until a
/// dome is lost, at most [`MAX_SPARES`]).
pub const RESTORE_POINTS: u32 = 10_000;
pub const MAX_SPARES: u32 = 3;

/// Steps between bonus items as they are counted.
pub const TALLY_STEPS: u32 = 6;
/// Steps from the end of the count to the next wave.
pub const BREAK_STEPS: u32 = 90;
/// Steps from the last dome falling to the game over.
pub const FALL_STEPS: u32 = 90;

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

    pub fn distance(self, other: Vec2) -> f32 {
        (other - self).length()
    }

    /// The same direction, one long (or zero if it has none).
    pub fn normalized(self) -> Vec2 {
        let length = self.length();
        if length > 0.0 {
            self * (1.0 / length)
        } else {
            Vec2::default()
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

/// Where a tower's interceptors leave from.
pub fn launch_point(tower: usize) -> Vec2 {
    Vec2::new(TOWER_X[tower], GROUND_Y - TOWER_HEIGHT)
}

/// An aim point brought onto the field and above [`MAX_AIM_Y`].
pub fn clamp_aim(aim: Vec2) -> Vec2 {
    Vec2::new(aim.x.clamp(0.0, WIDTH), aim.y.clamp(0.0, MAX_AIM_Y))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Falls straight to its target.
    Warhead,
    /// Forks into several warheads at its split height.
    Splitter,
    /// A faster warhead.
    Streak,
    /// Crosses the sky sideways, dropping warheads.
    Drone,
}

impl Kind {
    /// Points for destroying one, before the multiplier.
    pub fn points(self) -> u32 {
        match self {
            Kind::Warhead => 25,
            Kind::Splitter => 50,
            Kind::Streak => 75,
            Kind::Drone => 150,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Kind::Drone => DRONE_RADIUS,
            _ => THREAT_RADIUS,
        }
    }
}

/// Something falling on the colony (or a drone crossing over it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threat {
    /// Unique within a field, so tests can follow one.
    pub id: u32,
    pub kind: Kind,
    /// Where its trail begins.
    pub start: Vec2,
    pub pos: Vec2,
    pub vel: Vec2,
    /// Where it bursts on the ground (a drone: where it leaves).
    pub target: Vec2,
    /// Splitters: the height they fork at.
    pub split_y: f32,
    /// Splitters: how many they fork into. Drones: warheads left to drop.
    pub children: u32,
    /// Drones: steps to the next drop.
    pub timer: u32,
}

impl Threat {
    /// Whether it has reached its target (or, a drone, left the field).
    pub fn arrived(&self) -> bool {
        match self.kind {
            Kind::Drone => {
                self.pos.x < -DRONE_RADIUS * 2.0 || self.pos.x > WIDTH + DRONE_RADIUS * 2.0
            }
            _ => self.pos.y >= self.target.y,
        }
    }
}

/// A threat waiting to appear, `at` steps into its wave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub at: u32,
    pub threat: Threat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interceptor {
    pub tower: usize,
    pub from: Vec2,
    pub pos: Vec2,
    pub target: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlastKind {
    /// An interceptor's.
    Burst,
    /// A destroyed threat's.
    Chain,
    /// A threat on the ground; harmless in the sky.
    Impact,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blast {
    pub pos: Vec2,
    pub kind: BlastKind,
    /// Steps since it began.
    pub age: u32,
}

impl Blast {
    pub fn new(pos: Vec2, kind: BlastKind) -> Self {
        Self { pos, kind, age: 0 }
    }

    pub fn shape(&self) -> BlastShape {
        match self.kind {
            BlastKind::Burst => BURST,
            BlastKind::Chain => CHAIN,
            BlastKind::Impact => IMPACT,
        }
    }

    /// The radius now: growing, holding, then shrinking.
    pub fn radius(&self) -> f32 {
        let shape = self.shape();
        let age = self.age as f32;
        let (grow, hold) = (shape.grow as f32, shape.hold as f32);
        if age < grow {
            shape.radius * age / grow
        } else if age < grow + hold {
            shape.radius
        } else {
            let shrunk = (age - grow - hold) / shape.shrink as f32;
            (shape.radius * (1.0 - shrunk)).max(0.0)
        }
    }

    pub fn done(&self) -> bool {
        self.age >= self.shape().steps()
    }

    /// Whether it destroys threats (an impact does not).
    pub fn harms(&self) -> bool {
        self.kind != BlastKind::Impact
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tower {
    pub standing: bool,
    pub ammo: u32,
}

impl Tower {
    /// Built and stocked, as at the start of every wave.
    pub const FULL: Tower = Tower {
        standing: true,
        ammo: TOWER_AMMO,
    };

    pub fn ready(&self) -> bool {
        self.standing && self.ammo > 0
    }
}

/// An item of the wave bonus, counted one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bonus {
    /// An unused interceptor of this tower.
    Ammo(usize),
    /// A standing dome.
    Dome(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Threats are coming; the towers can fire.
    Attack,
    /// The wave is over: the bonus is being counted.
    Tally,
    /// The pause before the next wave, this many steps left.
    Break(u32),
    /// The last dome fell; the game ends in this many steps.
    Fallen(u32),
}

/// Sounds the field asks for, as they happen (see [`Field::take_sounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Launch,
    /// An interceptor reached its point.
    Burst,
    /// A threat destroyed by an interceptor's blast.
    Destroyed,
    /// A threat destroyed by another threat's blast.
    Chain,
    DomeLost,
    TowerLost,
    /// A new wave (from the second on).
    Wave,
    /// One bonus item counted.
    Count,
    /// A lost dome came back.
    Restore,
    /// Fire with no tower ready.
    Empty,
}

/// What a step did that the screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The last threat of the wave is gone; the bonus count begins.
    Cleared,
    /// A dome came back.
    Restored,
    /// A new wave began (`Field::wave`).
    Wave,
    GameOver,
}

pub struct Field {
    pub wave: u32,
    pub stage: Stage,
    pub score: u32,
    pub domes: [bool; 6],
    pub towers: [Tower; 3],
    /// Domes banked by score, to come back after the wave.
    pub spares: u32,
    pub threats: Vec<Threat>,
    pub interceptors: Vec<Interceptor>,
    pub blasts: Vec<Blast>,
    /// The rest of this wave, soonest last.
    pub plan: Vec<Spawn>,
    /// Steps since the wave began.
    pub wave_steps: u32,
    /// The bonus still to count, next last.
    pub tally: Vec<Bonus>,
    /// The bonus counted so far this wave.
    pub bonus: u32,
    tally_timer: u32,
    next_id: u32,
    sounds: Vec<Sound>,
    rng: fastrand::Rng,
}

impl Field {
    /// A new game: every dome and tower standing, the first wave planned.
    pub fn new(seed: u64) -> Self {
        let mut field = Self {
            wave: 0,
            stage: Stage::Attack,
            score: 0,
            domes: [true; 6],
            towers: [Tower::FULL; 3],
            spares: 0,
            threats: Vec::new(),
            interceptors: Vec::new(),
            blasts: Vec::new(),
            plan: Vec::new(),
            wave_steps: 0,
            tally: Vec::new(),
            bonus: 0,
            tally_timer: 0,
            next_id: 0,
            sounds: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
        };
        field.start_wave(1);
        field.sounds.clear(); // the game's start sound stands in for it
        field
    }

    /// The sounds asked for since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Threats in a wave (1 is the first), not counting its drone.
    pub fn wave_threats(wave: u32) -> u32 {
        (FIRST_WAVE_THREATS + MORE_THREATS * wave.saturating_sub(1)).min(MAX_WAVE_THREATS)
    }

    /// A wave's falling speed, px per step.
    pub fn wave_speed(wave: u32) -> f32 {
        (BASE_SPEED + SPEEDUP * wave.saturating_sub(1) as f32).min(MAX_SPEED)
    }

    /// A wave's streak speed, px per step.
    pub fn streak_speed(wave: u32) -> f32 {
        (Self::wave_speed(wave) * STREAK_FACTOR).min(MAX_STREAK_SPEED)
    }

    /// Steps between arrivals in a wave.
    pub fn wave_interval(wave: u32) -> u32 {
        FIRST_INTERVAL
            .saturating_sub(FEWER_STEPS * wave.saturating_sub(1))
            .max(MIN_INTERVAL)
    }

    /// How many warheads a splitter forks into in a wave.
    pub fn forks(wave: u32) -> u32 {
        let more = u32::from(wave >= MORE_FORKS_WAVE);
        (FORKS + more).min(MAX_FORKS)
    }

    /// The wave's score multiplier.
    pub fn multiplier(wave: u32) -> u32 {
        (1 + wave.saturating_sub(1) / MULTIPLIER_WAVES).min(MAX_MULTIPLIER)
    }

    /// The bonus for ending a wave with these domes and interceptors left.
    pub fn wave_bonus(wave: u32, domes: u32, ammo: u32) -> u32 {
        (domes * DOME_BONUS + ammo * AMMO_BONUS) * Self::multiplier(wave)
    }

    /// Domes standing.
    pub fn domes_left(&self) -> u32 {
        self.domes.iter().filter(|&&standing| standing).count() as u32
    }

    /// Interceptors left in standing towers.
    pub fn ammo_left(&self) -> u32 {
        self.towers
            .iter()
            .filter(|tower| tower.standing)
            .map(|tower| tower.ammo)
            .sum()
    }

    /// Begin wave `wave`: rebuild and restock the towers and plan it.
    pub fn start_wave(&mut self, wave: u32) {
        self.wave = wave;
        self.stage = Stage::Attack;
        self.wave_steps = 0;
        self.bonus = 0;
        self.towers.fill(Tower::FULL);
        self.plan = self.plan_wave(wave);
        self.sounds.push(Sound::Wave);
    }

    /// The threats of wave `wave`, soonest last.
    fn plan_wave(&mut self, wave: u32) -> Vec<Spawn> {
        let interval = Self::wave_interval(wave);
        let count = Self::wave_threats(wave);
        let mut plan: Vec<Spawn> = (0..count)
            .map(|i| {
                let at = i * interval + self.rng.u32(0..interval / 2);
                let roll = self.rng.f32();
                let kind = if wave >= STREAK_WAVE && roll < STREAK_CHANCE {
                    Kind::Streak
                } else if wave >= SPLITTER_WAVE && roll < STREAK_CHANCE + SPLITTER_CHANCE {
                    Kind::Splitter
                } else {
                    Kind::Warhead
                };
                let start = Vec2::new(self.rng.f32() * WIDTH, 0.0);
                let threat = self.falling(kind, start, wave);
                Spawn { at, threat }
            })
            .collect();
        if wave >= DRONE_WAVE {
            let at = self.rng.u32(0..count) * interval;
            let threat = self.drone();
            plan.push(Spawn { at, threat });
        }
        plan.sort_by_key(|spawn| std::cmp::Reverse(spawn.at));
        plan
    }

    /// A new id for a threat.
    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// A falling threat from `start` to a standing dome or tower.
    fn falling(&mut self, kind: Kind, start: Vec2, wave: u32) -> Threat {
        let target = self.pick_target(&[]);
        self.aimed(kind, start, target, wave)
    }

    /// A falling threat from `start` to `target`.
    fn aimed(&mut self, kind: Kind, start: Vec2, target: Vec2, wave: u32) -> Threat {
        let speed = match kind {
            Kind::Streak => Self::streak_speed(wave),
            _ => Self::wave_speed(wave),
        };
        let (low, high) = SPLIT_Y;
        Threat {
            id: self.id(),
            kind,
            start,
            pos: start,
            vel: (target - start).normalized() * speed,
            target,
            split_y: low + (high - low) * self.rng.f32(),
            children: Self::forks(wave),
            timer: 0,
        }
    }

    /// A drone entering from one side or the other.
    fn drone(&mut self) -> Threat {
        let (top, bottom) = DRONE_Y;
        let y = top + (bottom - top) * self.rng.f32();
        let edge = DRONE_RADIUS * 2.0;
        let (from, to) = if self.rng.bool() {
            (-edge, WIDTH + edge)
        } else {
            (WIDTH + edge, -edge)
        };
        let start = Vec2::new(from, y);
        Threat {
            id: self.id(),
            kind: Kind::Drone,
            start,
            pos: start,
            vel: Vec2::new(DRONE_SPEED * (to - from).signum(), 0.0),
            target: Vec2::new(to, y),
            split_y: 0.0,
            children: DRONE_DROPS,
            timer: DRONE_DROP_STEPS / 2,
        }
    }

    /// The ground point of a standing dome or tower, at random, avoiding
    /// `taken` when it can; any of them when none stands.
    fn pick_target(&mut self, taken: &[f32]) -> Vec2 {
        let all: Vec<f32> = DOME_X
            .iter()
            .zip(self.domes)
            .map(|(&x, standing)| (x, standing))
            .chain(
                TOWER_X
                    .iter()
                    .zip(self.towers)
                    .map(|(&x, t)| (x, t.standing)),
            )
            .filter(|&(_, standing)| standing)
            .map(|(x, _)| x)
            .collect();
        let all = if all.is_empty() {
            DOME_X.iter().chain(&TOWER_X).copied().collect()
        } else {
            all
        };
        let free: Vec<f32> = all.iter().copied().filter(|x| !taken.contains(x)).collect();
        let from = if free.is_empty() { &all } else { &free };
        let x = from[self.rng.usize(..from.len())];
        Vec2::new(x, GROUND_Y - TARGET_HEIGHT)
    }

    /// Fire at `aim` from `tower`, or from the nearest ready tower when
    /// `None`. Returns the tower that fired, or `None` (with a click) when
    /// that tower (or every tower) is down or empty, or the wave is over.
    pub fn fire(&mut self, aim: Vec2, tower: Option<usize>) -> Option<usize> {
        if self.stage != Stage::Attack {
            return None;
        }
        let aim = clamp_aim(aim);
        let chosen = match tower {
            Some(index) => self
                .towers
                .get(index)
                .is_some_and(Tower::ready)
                .then_some(index),
            None => self.nearest_ready(aim),
        };
        let Some(index) = chosen else {
            self.sounds.push(Sound::Empty);
            return None;
        };
        self.towers[index].ammo -= 1;
        let from = launch_point(index);
        self.interceptors.push(Interceptor {
            tower: index,
            from,
            pos: from,
            target: aim,
        });
        self.sounds.push(Sound::Launch);
        Some(index)
    }

    /// The ready tower closest to `aim`, if any.
    pub fn nearest_ready(&self, aim: Vec2) -> Option<usize> {
        (0..self.towers.len())
            .filter(|&i| self.towers[i].ready())
            .min_by(|&a, &b| {
                let da = launch_point(a).distance(aim);
                let db = launch_point(b).distance(aim);
                da.total_cmp(&db)
            })
    }

    /// One 1/60 s step.
    pub fn step(&mut self) -> Event {
        let event = match self.stage {
            Stage::Attack => {
                self.spawn();
                Event::Nothing
            }
            Stage::Tally => self.count(),
            Stage::Break(0) => {
                self.start_wave(self.wave + 1);
                Event::Wave
            }
            Stage::Break(left) => {
                self.stage = Stage::Break(left - 1);
                Event::Nothing
            }
            Stage::Fallen(0) => return Event::GameOver,
            Stage::Fallen(left) => {
                self.stage = Stage::Fallen(left - 1);
                Event::Nothing
            }
        };
        self.fly();
        self.fall();
        self.burn();
        if self.stage == Stage::Attack {
            if self.domes_left() == 0 {
                self.stage = Stage::Fallen(FALL_STEPS);
                self.plan.clear();
            } else if self.quiet() {
                self.begin_tally();
                return Event::Cleared;
            }
        }
        event
    }

    /// Nothing left of the wave in the sky or still to come.
    fn quiet(&self) -> bool {
        self.plan.is_empty()
            && self.threats.is_empty()
            && self.interceptors.is_empty()
            && self.blasts.is_empty()
    }

    /// Bring in the threats whose time has come.
    fn spawn(&mut self) {
        while self.plan.last().is_some_and(|s| s.at <= self.wave_steps) {
            let spawn = self.plan.pop().expect("checked");
            self.threats.push(spawn.threat);
        }
        self.wave_steps += 1;
    }

    /// Move the interceptors; those that reach their point burst.
    fn fly(&mut self) {
        let mut i = 0;
        while i < self.interceptors.len() {
            let shot = &mut self.interceptors[i];
            let to_go = shot.target - shot.pos;
            if to_go.length() <= INTERCEPTOR_SPEED {
                let pos = shot.target;
                self.interceptors.swap_remove(i);
                self.blasts.push(Blast::new(pos, BlastKind::Burst));
                self.sounds.push(Sound::Burst);
            } else {
                shot.pos += to_go.normalized() * INTERCEPTOR_SPEED;
                i += 1;
            }
        }
    }

    /// Move the threats: splitters fork, drones drop, and those that
    /// arrive burst on the ground.
    fn fall(&mut self) {
        let mut born = Vec::new();
        let mut landed = Vec::new();
        for threat in &mut self.threats {
            threat.pos += threat.vel;
            if threat.kind == Kind::Drone {
                threat.timer = threat.timer.saturating_sub(1);
                let over = (DRONE_MARGIN..=WIDTH - DRONE_MARGIN).contains(&threat.pos.x);
                if threat.timer == 0 && over && threat.children > 0 {
                    threat.children -= 1;
                    threat.timer = DRONE_DROP_STEPS;
                    born.push((Kind::Warhead, threat.pos, 1));
                }
            } else if threat.kind == Kind::Splitter && threat.pos.y >= threat.split_y {
                born.push((Kind::Warhead, threat.pos, threat.children));
                threat.children = 0;
            }
        }
        self.threats.retain(|threat| {
            let forked = threat.kind == Kind::Splitter && threat.children == 0;
            let arrived = threat.arrived();
            if arrived && threat.kind != Kind::Drone {
                landed.push(threat.target);
            }
            !forked && !arrived
        });
        for (kind, pos, count) in born {
            let mut taken = Vec::new();
            for _ in 0..count {
                let target = self.pick_target(&taken);
                taken.push(target.x);
                let threat = self.aimed(kind, pos, target, self.wave);
                self.threats.push(threat);
            }
        }
        for target in landed {
            self.impact(target);
        }
    }

    /// A threat bursts on the ground at `at`, destroying what stands there.
    fn impact(&mut self, at: Vec2) {
        self.blasts.push(Blast::new(at, BlastKind::Impact));
        for (i, &x) in DOME_X.iter().enumerate() {
            if self.domes[i] && (x - at.x).abs() <= DOME_RADIUS {
                self.domes[i] = false;
                self.sounds.push(Sound::DomeLost);
            }
        }
        for (i, &x) in TOWER_X.iter().enumerate() {
            let tower = &mut self.towers[i];
            if tower.standing && (x - at.x).abs() <= TOWER_REACH {
                *tower = Tower {
                    standing: false,
                    ammo: 0,
                };
                self.sounds.push(Sound::TowerLost);
            }
        }
    }

    /// Age the blasts; threats inside a harmful one are destroyed and
    /// burst in chain blasts of their own.
    fn burn(&mut self) {
        for blast in &mut self.blasts {
            blast.age += 1;
        }
        self.blasts.retain(|blast| !blast.done());
        let mut i = 0;
        while i < self.threats.len() {
            let threat = self.threats[i];
            let reach = |blast: &&Blast| {
                blast.harms()
                    && blast.pos.distance(threat.pos) <= blast.radius() + threat.kind.radius()
            };
            let hits: Vec<BlastKind> = self.blasts.iter().filter(reach).map(|b| b.kind).collect();
            if hits.is_empty() {
                i += 1;
                continue;
            }
            self.threats.swap_remove(i);
            let chained = !hits.contains(&BlastKind::Burst);
            self.destroyed(threat, chained);
        }
    }

    /// Score a destroyed threat and set off its chain blast.
    fn destroyed(&mut self, threat: Threat, chained: bool) {
        let factor = if chained { CHAIN_FACTOR } else { 1 };
        self.add_score(threat.kind.points() * factor * Self::multiplier(self.wave));
        self.blasts.push(Blast::new(threat.pos, BlastKind::Chain));
        self.sounds.push(if chained {
            Sound::Chain
        } else {
            Sound::Destroyed
        });
    }

    fn add_score(&mut self, points: u32) {
        let before = self.score / RESTORE_POINTS;
        self.score = self.score.saturating_add(points);
        let gained = self.score / RESTORE_POINTS - before;
        self.spares = (self.spares + gained).min(MAX_SPARES);
    }

    /// The wave is over: line up the bonus, ammo first, then the domes.
    fn begin_tally(&mut self) {
        self.stage = Stage::Tally;
        self.tally_timer = TALLY_STEPS;
        self.bonus = 0;
        let mut tally = Vec::new();
        for (i, tower) in self.towers.iter().enumerate() {
            if tower.standing {
                tally.extend((0..tower.ammo).map(|_| Bonus::Ammo(i)));
            }
        }
        tally.extend(
            (0..DOME_X.len())
                .filter(|&i| self.domes[i])
                .map(Bonus::Dome),
        );
        tally.reverse();
        self.tally = tally;
    }

    /// Count the next bonus item; after the last, bring back domes and
    /// take a break.
    fn count(&mut self) -> Event {
        self.tally_timer = self.tally_timer.saturating_sub(1);
        if self.tally_timer > 0 {
            return Event::Nothing;
        }
        self.tally_timer = TALLY_STEPS;
        let multiplier = Self::multiplier(self.wave);
        match self.tally.pop() {
            Some(item) => {
                let points = match item {
                    Bonus::Ammo(tower) => {
                        self.towers[tower].ammo -= 1;
                        AMMO_BONUS
                    }
                    Bonus::Dome(_) => DOME_BONUS,
                } * multiplier;
                self.bonus += points;
                self.add_score(points);
                self.sounds.push(Sound::Count);
                Event::Nothing
            }
            None => {
                self.stage = Stage::Break(BREAK_STEPS);
                self.restore()
            }
        }
    }

    /// Bring back lost domes for banked spares.
    fn restore(&mut self) -> Event {
        let mut event = Event::Nothing;
        while self.spares > 0 {
            let Some(lost) = self.domes.iter().position(|&standing| !standing) else {
                break;
            };
            self.domes[lost] = true;
            self.spares -= 1;
            self.sounds.push(Sound::Restore);
            event = Event::Restored;
        }
        event
    }
}

#[cfg(test)]
mod tests;
