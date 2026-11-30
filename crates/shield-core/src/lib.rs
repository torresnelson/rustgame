//! Shield rules with no engine code: six cities and three laser batteries
//! on the floor of a canyon, and waves of warheads falling on them along
//! straight lines, while bombers and satellites cross the sky dropping
//! more. The player picks a point; a battery fires a bolt that flies there
//! and opens a shield that grows, holds and shrinks. A threat whose path
//! crosses a shield is destroyed and opens a spark blast of its own, which
//! can catch more (chains). Only so many threats are in the sky at once.
//! A wave ends when its threats are gone: unused bolts and standing cities
//! score a bonus, the batteries are rebuilt and the next wave is faster
//! and denser, up to caps. The game is over when every city is gone.
//!
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left, `y` growing downwards. The sky's height is chosen when a
//! field is made (taller on an upright phone); falling speeds scale with
//! it so a fall takes as long either way. Waves are planned from a seed,
//! so a game repeats exactly for the same seed, height and inputs.

use std::ops::{Add, AddAssign, Mul, Sub};

/// The field's width.
pub const WIDTH: f32 = 320.0;
/// Falling speeds are tuned for a sky this tall and scaled to the drop to
/// the ground in others.
pub const BASE_HEIGHT: f32 = 240.0;
/// The ground's surface is this far above the bottom of the field.
pub const GROUND_DEPTH: f32 = 22.0;

/// Laser batteries, left, centre and right.
pub const BATTERY_X: [f32; 3] = [26.0, 160.0, 294.0];
/// Bolts leave this far above the ground.
pub const BATTERY_HEIGHT: f32 = 10.0;
/// Bolts per battery per wave.
pub const BATTERY_AMMO: u32 = 10;
/// A ground hit destroys a battery this close (horizontally) to it.
pub const BATTERY_REACH: f32 = 9.0;
/// Cities, three between each pair of batteries.
pub const CITY_X: [f32; 6] = [58.0, 88.0, 118.0, 202.0, 232.0, 262.0];
/// A city is this wide either side of its middle (and a ground hit that
/// close destroys it).
pub const CITY_HALF: f32 = 11.0;
/// Warheads aim this far above the ground.
pub const TARGET_HEIGHT: f32 = 2.0;
/// Aim points are kept this far above the ground (over the cities).
pub const AIM_CLEARANCE: f32 = 26.0;

/// A bolt's speed: it crosses the landscape sky in about 30 steps.
pub const BOLT_SPEED: f32 = 7.0;

/// A falling warhead's collision radius (its bright head).
pub const WARHEAD_RADIUS: f32 = 1.5;
/// A bomber's and a satellite's collision radii.
pub const BOMBER_RADIUS: f32 = 7.0;
pub const SATELLITE_RADIUS: f32 = 5.0;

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

/// A bolt's shield: 42 steps of danger, 36 px across at its widest.
pub const SHIELD: BlastShape = BlastShape {
    radius: 18.0,
    grow: 12,
    hold: 14,
    shrink: 16,
};
/// A destroyed threat's spark blast: smaller and shorter, so a chain
/// needs threats close together.
pub const SPARK: BlastShape = BlastShape {
    radius: 11.0,
    grow: 8,
    hold: 6,
    shrink: 10,
};
/// A warhead hitting the ground: only for show, it destroys nothing in
/// the sky.
pub const IMPACT: BlastShape = BlastShape {
    radius: 14.0,
    grow: 8,
    hold: 4,
    shrink: 16,
};

/// Warheads planned in the first wave, more each wave, up to the most
/// (bombers and satellites come on top).
pub const FIRST_WAVE_THREATS: u32 = 10;
pub const MORE_THREATS: u32 = 2;
pub const MAX_WAVE_THREATS: u32 = 30;
/// Threats in the sky at once in the first wave, one more each wave, up
/// to the most: arrivals, drops and forks wait for room.
pub const FIRST_ACTIVE: u32 = 4;
pub const MAX_ACTIVE: u32 = 10;
/// The first wave's falling speed in a [`BASE_HEIGHT`] sky, faster each
/// wave, up to the most: about 8.5 s to fall at first, 3 s at the cap.
pub const BASE_SPEED: f32 = 0.45;
pub const SPEEDUP: f32 = 0.07;
pub const MAX_SPEED: f32 = 1.3;
/// Fast warheads fall this many times the wave's speed, up to the most.
pub const FAST_FACTOR: f32 = 1.7;
pub const MAX_FAST_SPEED: f32 = 2.2;
/// Steps between arrivals in the first wave, fewer each wave, down to the
/// least.
pub const FIRST_INTERVAL: u32 = 60;
pub const FEWER_STEPS: u32 = 5;
pub const MIN_INTERVAL: u32 = 18;
/// The first wave with splitters, fast warheads, a bomber, a satellite
/// and two bombers.
pub const SPLITTER_WAVE: u32 = 2;
pub const FAST_WAVE: u32 = 3;
pub const BOMBER_WAVE: u32 = 4;
pub const SATELLITE_WAVE: u32 = 6;
pub const TWO_BOMBERS_WAVE: u32 = 8;
/// Chances of a warhead being a splitter or a fast one, once they come.
pub const SPLITTER_CHANCE: f32 = 0.25;
pub const FAST_CHANCE: f32 = 0.2;
/// A splitter forks into this many, one more from [`MORE_FORKS_WAVE`].
pub const FORKS: u32 = 2;
pub const MORE_FORKS_WAVE: u32 = 5;
/// Splitters fork between these fractions of the way down to the ground.
pub const SPLIT_AT: (f32, f32) = (0.3, 0.55);
/// Bombers cross at these fractions of the sky's height, this fast,
/// dropping a warhead every [`BOMBER_DROP_STEPS`], at most
/// [`BOMBER_DROPS`].
pub const BOMBER_AT: (f32, f32) = (0.22, 0.4);
pub const BOMBER_SPEED: f32 = 0.5;
pub const BOMBER_DROPS: u32 = 3;
pub const BOMBER_DROP_STEPS: u32 = 80;
/// Satellites cross higher and quicker and drop fast warheads.
pub const SATELLITE_AT: (f32, f32) = (0.08, 0.16);
pub const SATELLITE_SPEED: f32 = 0.9;
pub const SATELLITE_DROPS: u32 = 2;
pub const SATELLITE_DROP_STEPS: u32 = 60;
/// Crossers drop only this far inside the side edges.
pub const DROP_MARGIN: f32 = 30.0;

/// The wave multiplier grows by one every this many waves, up to the most.
pub const MULTIPLIER_WAVES: u32 = 2;
pub const MAX_MULTIPLIER: u32 = 6;
/// The wave bonus for each standing city and each unused bolt.
pub const CITY_BONUS: u32 = 100;
pub const AMMO_BONUS: u32 = 5;
/// Every multiple of this score banks a city, which rebuilds a lost one
/// after the wave's count (at most [`MAX_SPARES`] banked).
pub const BONUS_CITY_POINTS: u32 = 10_000;
pub const MAX_SPARES: u32 = 3;

/// Steps between bonus items as they are counted.
pub const TALLY_STEPS: u32 = 6;
/// Steps from the end of the count to the next wave.
pub const BREAK_STEPS: u32 = 90;
/// Steps from the last city falling to the game over.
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

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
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

/// How far `point` is from the segment `a`-`b`: the swept test that keeps
/// a fast threat from stepping over a blast.
pub fn segment_distance(a: Vec2, b: Vec2, point: Vec2) -> f32 {
    let along = b - a;
    let length = along.dot(along);
    let t = if length > 0.0 {
        ((point - a).dot(along) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a + along * t).distance(point)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Falls straight to its target.
    Warhead,
    /// Forks into several warheads part way down.
    Splitter,
    /// A faster warhead.
    Fast,
    /// Crosses the middle of the sky slowly, dropping warheads.
    Bomber,
    /// Crosses high and quicker, dropping fast warheads.
    Satellite,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Warhead,
        Kind::Splitter,
        Kind::Fast,
        Kind::Bomber,
        Kind::Satellite,
    ];

    /// Points for destroying one, before the multiplier.
    pub fn points(self) -> u32 {
        match self {
            Kind::Warhead => 25,
            Kind::Splitter => 50,
            Kind::Fast => 75,
            Kind::Bomber => 150,
            Kind::Satellite => 250,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Kind::Bomber => BOMBER_RADIUS,
            Kind::Satellite => SATELLITE_RADIUS,
            _ => WARHEAD_RADIUS,
        }
    }

    /// Whether it crosses the sky sideways instead of falling.
    pub fn crosses(self) -> bool {
        matches!(self, Kind::Bomber | Kind::Satellite)
    }
}

/// Something falling on the cities (or a craft crossing over them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threat {
    /// Unique within a field, so tests can follow one.
    pub id: u32,
    pub kind: Kind,
    /// Where its trail begins.
    pub start: Vec2,
    /// Where it was before this step's move (for the swept test).
    pub prev: Vec2,
    pub pos: Vec2,
    pub vel: Vec2,
    /// Where it hits the ground (a crosser: where it leaves).
    pub target: Vec2,
    /// Splitters: the height they fork at.
    pub split_y: f32,
    /// Splitters: how many they fork into. Crossers: drops left.
    pub children: u32,
    /// Crossers: steps to the next drop.
    pub timer: u32,
}

impl Threat {
    /// Whether it has reached its target (or, a crosser, left the field).
    pub fn arrived(&self) -> bool {
        if self.kind.crosses() {
            let edge = self.kind.radius() * 2.0;
            self.pos.x < -edge || self.pos.x > WIDTH + edge
        } else {
            self.pos.y >= self.target.y
        }
    }
}

/// A threat waiting to appear, `at` steps into its wave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub at: u32,
    pub threat: Threat,
}

/// A laser bolt on its way to open a shield.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    pub battery: usize,
    pub from: Vec2,
    pub pos: Vec2,
    pub target: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlastKind {
    /// A bolt's shield.
    Shield,
    /// A destroyed threat's.
    Spark,
    /// A warhead on the ground; harmless in the sky.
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
            BlastKind::Shield => SHIELD,
            BlastKind::Spark => SPARK,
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

    /// Whether a threat that moved from `from` to `to` this step touched
    /// it.
    pub fn touches(&self, from: Vec2, to: Vec2, radius: f32) -> bool {
        self.harms() && segment_distance(from, to, self.pos) <= self.radius() + radius
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    pub standing: bool,
    pub ammo: u32,
}

impl Battery {
    /// Built and stocked, as at the start of every wave.
    pub const FULL: Battery = Battery {
        standing: true,
        ammo: BATTERY_AMMO,
    };
    /// Destroyed, its bolts lost with it.
    pub const LOST: Battery = Battery {
        standing: false,
        ammo: 0,
    };

    pub fn ready(&self) -> bool {
        self.standing && self.ammo > 0
    }
}

/// An item of the wave bonus, counted one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bonus {
    /// An unused bolt of this battery.
    Ammo(usize),
    /// A standing city.
    City(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Threats are coming; the batteries can fire.
    Attack,
    /// The wave is over: the bonus is being counted.
    Tally,
    /// The pause before the next wave, this many steps left.
    Break(u32),
    /// The last city fell; the game ends in this many steps.
    Fallen(u32),
}

/// Sounds the field asks for, as they happen (see [`Field::take_sounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Launch,
    /// A bolt reached its point and its shield opens.
    Burst,
    /// A threat destroyed.
    Destroyed,
    CityLost,
    BatteryLost,
    /// A new wave (from the second on).
    Wave,
    /// One bonus item counted.
    Count,
    /// A banked city rebuilt a lost one.
    BonusCity,
    /// Fire with no battery ready.
    Empty,
}

/// What a step did that the screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The last threat of the wave is gone; the bonus count begins.
    Cleared,
    /// A bonus city rebuilt a lost one.
    BonusCity,
    /// A new wave began (`Field::wave`).
    Wave,
    GameOver,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// The sky's height, px: the field is `WIDTH` x `height`.
    pub height: f32,
    pub wave: u32,
    pub stage: Stage,
    pub score: u32,
    pub cities: [bool; 6],
    pub batteries: [Battery; 3],
    /// Cities banked by score, to rebuild lost ones after the wave.
    pub spares: u32,
    pub threats: Vec<Threat>,
    pub bolts: Vec<Bolt>,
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
    /// A new game in a sky `height` px tall: every city and battery
    /// standing, the first wave planned.
    pub fn new(seed: u64, height: f32) -> Self {
        let mut field = Self {
            height,
            wave: 0,
            stage: Stage::Attack,
            score: 0,
            cities: [true; 6],
            batteries: [Battery::FULL; 3],
            spares: 0,
            threats: Vec::new(),
            bolts: Vec::new(),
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

    /// The ground's surface.
    pub fn ground_y(&self) -> f32 {
        self.height - GROUND_DEPTH
    }

    /// The lowest point that can be aimed at, above the cities.
    pub fn max_aim_y(&self) -> f32 {
        self.ground_y() - AIM_CLEARANCE
    }

    /// An aim point brought onto the field and above the cities.
    pub fn clamp_aim(&self, aim: Vec2) -> Vec2 {
        Vec2::new(aim.x.clamp(0.0, WIDTH), aim.y.clamp(0.0, self.max_aim_y()))
    }

    /// Where a battery's bolts leave from.
    pub fn launch_point(&self, battery: usize) -> Vec2 {
        Vec2::new(BATTERY_X[battery], self.ground_y() - BATTERY_HEIGHT)
    }

    /// Falling speeds here, per [`BASE_HEIGHT`] speed: the drop to the
    /// ground takes as long in any sky.
    fn scale(&self) -> f32 {
        self.ground_y() / (BASE_HEIGHT - GROUND_DEPTH)
    }

    /// The sounds asked for since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Warheads planned in a wave (1 is the first), without crossers.
    pub fn wave_threats(wave: u32) -> u32 {
        (FIRST_WAVE_THREATS + MORE_THREATS * wave.saturating_sub(1)).min(MAX_WAVE_THREATS)
    }

    /// Threats allowed in the sky at once in a wave.
    pub fn active_cap(wave: u32) -> u32 {
        (FIRST_ACTIVE + wave.saturating_sub(1)).min(MAX_ACTIVE)
    }

    /// Bombers and satellites crossing in a wave.
    pub fn crossers(wave: u32) -> (u32, u32) {
        let bombers = u32::from(wave >= BOMBER_WAVE) + u32::from(wave >= TWO_BOMBERS_WAVE);
        (bombers, u32::from(wave >= SATELLITE_WAVE))
    }

    /// A wave's falling speed in a [`BASE_HEIGHT`] sky, px per step.
    pub fn wave_speed(wave: u32) -> f32 {
        (BASE_SPEED + SPEEDUP * wave.saturating_sub(1) as f32).min(MAX_SPEED)
    }

    /// A wave's fast warhead speed in a [`BASE_HEIGHT`] sky, px per step.
    pub fn fast_speed(wave: u32) -> f32 {
        (Self::wave_speed(wave) * FAST_FACTOR).min(MAX_FAST_SPEED)
    }

    /// Steps between arrivals in a wave.
    pub fn wave_interval(wave: u32) -> u32 {
        FIRST_INTERVAL
            .saturating_sub(FEWER_STEPS * wave.saturating_sub(1))
            .max(MIN_INTERVAL)
    }

    /// How many warheads a splitter forks into in a wave.
    pub fn forks(wave: u32) -> u32 {
        FORKS + u32::from(wave >= MORE_FORKS_WAVE)
    }

    /// The wave's score multiplier.
    pub fn multiplier(wave: u32) -> u32 {
        (1 + wave.saturating_sub(1) / MULTIPLIER_WAVES).min(MAX_MULTIPLIER)
    }

    /// The bonus for ending a wave with these cities and bolts left.
    pub fn wave_bonus(wave: u32, cities: u32, ammo: u32) -> u32 {
        (cities * CITY_BONUS + ammo * AMMO_BONUS) * Self::multiplier(wave)
    }

    /// Cities standing.
    pub fn cities_left(&self) -> u32 {
        self.cities.iter().filter(|&&standing| standing).count() as u32
    }

    /// Bolts left in standing batteries.
    pub fn ammo_left(&self) -> u32 {
        self.batteries
            .iter()
            .filter(|battery| battery.standing)
            .map(|battery| battery.ammo)
            .sum()
    }

    /// Begin wave `wave`: rebuild and restock the batteries and plan it.
    pub fn start_wave(&mut self, wave: u32) {
        self.wave = wave;
        self.stage = Stage::Attack;
        self.wave_steps = 0;
        self.bonus = 0;
        self.batteries.fill(Battery::FULL);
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
                let kind = if wave >= FAST_WAVE && roll < FAST_CHANCE {
                    Kind::Fast
                } else if wave >= SPLITTER_WAVE && roll < FAST_CHANCE + SPLITTER_CHANCE {
                    Kind::Splitter
                } else {
                    Kind::Warhead
                };
                let start = Vec2::new(self.rng.f32() * WIDTH, 0.0);
                let target = self.pick_target(&[]);
                let threat = self.aimed(kind, start, target, wave);
                Spawn { at, threat }
            })
            .collect();
        let (bombers, satellites) = Self::crossers(wave);
        let crossers = std::iter::repeat_n(Kind::Bomber, bombers as usize)
            .chain(std::iter::repeat_n(Kind::Satellite, satellites as usize));
        for kind in crossers {
            let at = self.rng.u32(1..count) * interval;
            let threat = self.crosser(kind);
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

    /// A falling threat from `start` to `target`.
    fn aimed(&mut self, kind: Kind, start: Vec2, target: Vec2, wave: u32) -> Threat {
        let speed = match kind {
            Kind::Fast => Self::fast_speed(wave),
            _ => Self::wave_speed(wave),
        } * self.scale();
        let (low, high) = SPLIT_AT;
        let ground = self.ground_y();
        Threat {
            id: self.id(),
            kind,
            start,
            prev: start,
            pos: start,
            vel: (target - start).normalized() * speed,
            target,
            split_y: ground * (low + (high - low) * self.rng.f32()),
            children: Self::forks(wave),
            timer: 0,
        }
    }

    /// A bomber or satellite entering from one side or the other.
    fn crosser(&mut self, kind: Kind) -> Threat {
        let ((top, bottom), speed, drops, gap) = match kind {
            Kind::Bomber => (BOMBER_AT, BOMBER_SPEED, BOMBER_DROPS, BOMBER_DROP_STEPS),
            _ => (
                SATELLITE_AT,
                SATELLITE_SPEED,
                SATELLITE_DROPS,
                SATELLITE_DROP_STEPS,
            ),
        };
        let y = self.height * (top + (bottom - top) * self.rng.f32());
        let edge = kind.radius() * 2.0;
        let (from, to) = if self.rng.bool() {
            (-edge, WIDTH + edge)
        } else {
            (WIDTH + edge, -edge)
        };
        let start = Vec2::new(from, y);
        Threat {
            id: self.id(),
            kind,
            start,
            prev: start,
            pos: start,
            vel: Vec2::new(speed * (to - from).signum(), 0.0),
            target: Vec2::new(to, y),
            split_y: 0.0,
            children: drops,
            timer: gap / 2,
        }
    }

    /// The ground point of a standing city or battery, at random, avoiding
    /// `taken` when it can; any of them when none stands.
    fn pick_target(&mut self, taken: &[f32]) -> Vec2 {
        let all: Vec<f32> = CITY_X
            .iter()
            .zip(self.cities)
            .chain(
                BATTERY_X
                    .iter()
                    .zip(self.batteries.map(|battery| battery.standing)),
            )
            .filter(|&(_, standing)| standing)
            .map(|(&x, _)| x)
            .collect();
        let all = if all.is_empty() {
            CITY_X.iter().chain(&BATTERY_X).copied().collect()
        } else {
            all
        };
        let free: Vec<f32> = all.iter().copied().filter(|x| !taken.contains(x)).collect();
        let from = if free.is_empty() { &all } else { &free };
        let x = from[self.rng.usize(..from.len())];
        Vec2::new(x, self.ground_y() - TARGET_HEIGHT)
    }

    /// Fire at `aim` from `battery`, or from the nearest ready battery
    /// when `None`. Returns the battery that fired, or `None` (with a
    /// click) when that battery (or every battery) is down or empty.
    /// Nothing fires between waves.
    pub fn fire(&mut self, aim: Vec2, battery: Option<usize>) -> Option<usize> {
        if self.stage != Stage::Attack {
            return None;
        }
        let aim = self.clamp_aim(aim);
        let chosen = match battery {
            Some(index) => self
                .batteries
                .get(index)
                .is_some_and(Battery::ready)
                .then_some(index),
            None => self.nearest_ready(aim),
        };
        let Some(index) = chosen else {
            self.sounds.push(Sound::Empty);
            return None;
        };
        self.batteries[index].ammo -= 1;
        let from = self.launch_point(index);
        self.bolts.push(Bolt {
            battery: index,
            from,
            pos: from,
            target: aim,
        });
        self.sounds.push(Sound::Launch);
        Some(index)
    }

    /// The ready battery closest to `aim`, if any.
    pub fn nearest_ready(&self, aim: Vec2) -> Option<usize> {
        (0..self.batteries.len())
            .filter(|&i| self.batteries[i].ready())
            .min_by(|&a, &b| {
                let da = self.launch_point(a).distance(aim);
                let db = self.launch_point(b).distance(aim);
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
            if self.cities_left() == 0 {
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
            && self.bolts.is_empty()
            && self.blasts.is_empty()
    }

    /// Room for this many more threats in the sky.
    fn room(&self) -> usize {
        (Self::active_cap(self.wave) as usize).saturating_sub(self.threats.len())
    }

    /// Bring in the threats whose time has come, while there is room.
    fn spawn(&mut self) {
        while self.room() > 0 && self.plan.last().is_some_and(|s| s.at <= self.wave_steps) {
            let spawn = self.plan.pop().expect("checked");
            self.threats.push(spawn.threat);
        }
        self.wave_steps += 1;
    }

    /// Move the bolts; those that reach their point open a shield.
    fn fly(&mut self) {
        let mut i = 0;
        while i < self.bolts.len() {
            let bolt = &mut self.bolts[i];
            let to_go = bolt.target - bolt.pos;
            if to_go.length() <= BOLT_SPEED {
                let pos = bolt.target;
                self.bolts.swap_remove(i);
                self.blasts.push(Blast::new(pos, BlastKind::Shield));
                self.sounds.push(Sound::Burst);
            } else {
                bolt.pos += to_go.normalized() * BOLT_SPEED;
                i += 1;
            }
        }
    }

    /// Move the threats: splitters fork and crossers drop as far as the
    /// cap allows, and warheads that arrive hit the ground.
    fn fall(&mut self) {
        let mut room = self.room();
        let mut born = Vec::new();
        for threat in &mut self.threats {
            threat.prev = threat.pos;
            threat.pos += threat.vel;
            if threat.kind.crosses() {
                threat.timer = threat.timer.saturating_sub(1);
                let over = (DROP_MARGIN..=WIDTH - DROP_MARGIN).contains(&threat.pos.x);
                if threat.timer == 0 && over && threat.children > 0 && room > 0 {
                    room -= 1;
                    threat.children -= 1;
                    let (kind, gap) = match threat.kind {
                        Kind::Bomber => (Kind::Warhead, BOMBER_DROP_STEPS),
                        _ => (Kind::Fast, SATELLITE_DROP_STEPS),
                    };
                    threat.timer = gap;
                    born.push((kind, threat.pos, 1));
                }
            } else if threat.kind == Kind::Splitter && threat.pos.y >= threat.split_y {
                // The splitter itself makes room for one of its forks.
                let forks = threat.children.min(room as u32 + 1);
                room -= forks as usize - 1;
                born.push((Kind::Warhead, threat.pos, forks));
                threat.children = 0;
            }
        }
        let mut landed = Vec::new();
        self.threats.retain(|threat| {
            let forked = threat.kind == Kind::Splitter && threat.children == 0;
            let arrived = threat.arrived();
            if arrived && !threat.kind.crosses() {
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

    /// A warhead hits the ground at `at`, destroying what stands there.
    fn impact(&mut self, at: Vec2) {
        self.blasts.push(Blast::new(at, BlastKind::Impact));
        for (i, &x) in CITY_X.iter().enumerate() {
            if self.cities[i] && (x - at.x).abs() <= CITY_HALF {
                self.cities[i] = false;
                self.sounds.push(Sound::CityLost);
            }
        }
        for (i, &x) in BATTERY_X.iter().enumerate() {
            if self.batteries[i].standing && (x - at.x).abs() <= BATTERY_REACH {
                self.batteries[i] = Battery::LOST;
                self.sounds.push(Sound::BatteryLost);
            }
        }
    }

    /// Age the blasts; threats whose path this step touched a harmful
    /// one are destroyed and open spark blasts of their own.
    fn burn(&mut self) {
        for blast in &mut self.blasts {
            blast.age += 1;
        }
        self.blasts.retain(|blast| !blast.done());
        let mut i = 0;
        while i < self.threats.len() {
            let threat = self.threats[i];
            let radius = threat.kind.radius();
            let hit = self
                .blasts
                .iter()
                .any(|blast| blast.touches(threat.prev, threat.pos, radius));
            if hit {
                self.threats.swap_remove(i);
                self.destroyed(threat);
            } else {
                i += 1;
            }
        }
    }

    /// Score a destroyed threat and open its spark blast.
    fn destroyed(&mut self, threat: Threat) {
        self.add_score(threat.kind.points() * Self::multiplier(self.wave));
        self.blasts.push(Blast::new(threat.pos, BlastKind::Spark));
        self.sounds.push(Sound::Destroyed);
    }

    /// Add points, banking a city for every [`BONUS_CITY_POINTS`] passed.
    pub fn add_score(&mut self, points: u32) {
        let before = self.score / BONUS_CITY_POINTS;
        self.score = self.score.saturating_add(points);
        let gained = self.score / BONUS_CITY_POINTS - before;
        self.spares = (self.spares + gained).min(MAX_SPARES);
    }

    /// The wave is over: line up the bonus, bolts first, then the cities.
    fn begin_tally(&mut self) {
        self.stage = Stage::Tally;
        self.tally_timer = TALLY_STEPS;
        self.bonus = 0;
        let mut tally = Vec::new();
        for (i, battery) in self.batteries.iter().enumerate() {
            if battery.standing {
                tally.extend((0..battery.ammo).map(|_| Bonus::Ammo(i)));
            }
        }
        tally.extend(
            (0..CITY_X.len())
                .filter(|&i| self.cities[i])
                .map(Bonus::City),
        );
        tally.reverse();
        self.tally = tally;
    }

    /// Count the next bonus item; after the last, rebuild cities from the
    /// bank and take a break.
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
                    Bonus::Ammo(battery) => {
                        self.batteries[battery].ammo -= 1;
                        AMMO_BONUS
                    }
                    Bonus::City(_) => CITY_BONUS,
                } * multiplier;
                self.bonus += points;
                self.add_score(points);
                self.sounds.push(Sound::Count);
                Event::Nothing
            }
            None => {
                self.stage = Stage::Break(BREAK_STEPS);
                self.rebuild()
            }
        }
    }

    /// Rebuild lost cities from the bank, one each.
    fn rebuild(&mut self) -> Event {
        let mut event = Event::Nothing;
        while self.spares > 0 {
            let Some(lost) = self.cities.iter().position(|&standing| !standing) else {
                break;
            };
            self.cities[lost] = true;
            self.spares -= 1;
            self.sounds.push(Sound::BonusCity);
            event = Event::BonusCity;
        }
        event
    }
}

#[cfg(test)]
mod tests;
