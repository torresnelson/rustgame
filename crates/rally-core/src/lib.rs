//! Rally rules with no engine code: a little rally car on a road that
//! scrolls down the screen, bending, narrowing and widening, splitting
//! round islands and crossing bridges. The car steers with some sideways
//! inertia, speeds up and brakes; off the asphalt it slows hard. A
//! barrier or another car is a crash and costs a car; fuel drains with
//! distance and speed and running dry ends the run. Each stage ends at a
//! checkpoint with a bonus, and the next has a new theme (countryside,
//! desert, night) and more traffic, up to a cap.
//!
//! All speeds are per 1/60 s step. `s` is the distance along the road
//! (up the screen) and `x` the field column, 0 to [`WIDTH`]; the car's
//! centre is always at screen row [`CAR_Y`]. The road comes from a seed
//! ([`Road`]); traffic, fuel cans and oil from the same seed, so a seed
//! and the same inputs always make the same race.

mod road;

pub use road::{
    DRIFT_ACCEL, ISLAND_GROW, ISLAND_HALF, ISLAND_ROAD_HALF, ISLAND_VERGE, MARGIN, MAX_DRIFT,
    MAX_HALF, MIN_HALF, Road, SEG, START_HALF, START_SEGS, Segment, Surface, VERGE, WIDEN,
    difficulty,
};

/// The field on screen.
pub const WIDTH: f32 = 240.0;
pub const HEIGHT: f32 = 320.0;
/// The screen row of the car's centre: this much road shows ahead of it,
/// the rest behind.
pub const CAR_Y: f32 = 256.0;
pub const AHEAD: f32 = CAR_Y;
pub const BEHIND: f32 = HEIGHT - CAR_Y;

/// The car's box (and every plain car's).
pub const CAR_W: f32 = 12.0;
pub const CAR_H: f32 = 16.0;
/// A truck's box.
pub const TRUCK_W: f32 = 14.0;
pub const TRUCK_H: f32 = 26.0;
/// Hit boxes are this much smaller on every side than drawn.
pub const HIT_INSET: f32 = 1.0;

/// Top speed, px per step (360 px/s).
pub const MAX_SPEED: f32 = 6.0;
/// Speed gained per step on the gas: top speed in 100 steps.
pub const ACCEL: f32 = 0.06;
/// Speed lost per step braking.
pub const BRAKE: f32 = 0.16;
/// Speed lost per step with neither pedal.
pub const COAST: f32 = 0.02;
/// Speed lost per step off the asphalt, down to [`OFFROAD_SPEED`].
pub const OFFROAD_DRAG: f32 = 0.25;
pub const OFFROAD_SPEED: f32 = 1.8;
/// Sideways speed gained per step of steering, up to [`MAX_STEER`].
pub const STEER_ACCEL: f32 = 0.3;
pub const MAX_STEER: f32 = 2.2;
/// Below this speed steering is weaker (none standing still).
pub const STEER_FULL: f32 = 1.5;
/// Share of the sideways speed kept each step with no steering.
pub const GRIP: f32 = 0.8;
/// Speeds where the engine changes gear (a sound going up).
pub const GEARS: [f32; 3] = [2.0, 3.5, 5.0];
/// Bends move the road under the car slower than it can steer.
const _: () = assert!(MAX_SPEED * MAX_DRIFT / SEG < MAX_STEER);

/// Plain cars, trucks, lane changers and racers, px per step.
pub const CAR_SPEED: f32 = 3.0;
pub const TRUCK_SPEED: f32 = 2.0;
pub const CHANGER_SPEED: f32 = 2.8;
pub const RACER_SPEED: f32 = 6.8;
/// No tunnelling: in a step nothing closes on another car by as much as
/// the shortest two hit boxes, nor sideways by the narrowest.
const _: () = assert!(RACER_SPEED < 2.0 * (CAR_H - 2.0 * HIT_INSET));
const _: () = assert!(MAX_SPEED < CAR_H + TRUCK_H - 4.0 * HIT_INSET);
const _: () = assert!(MAX_STEER + MAX_SPEED * MAX_DRIFT / SEG < CAR_W - 2.0 * HIT_INSET);

/// Lane positions across the road (see [`Segment::lane_x`]).
pub const LANES: usize = 4;
pub const LANE_U: [f32; LANES] = [-0.75, -0.25, 0.25, 0.75];
/// Cars whose centres are closer than this along the road are side by
/// side: there is always a lane free among them.
pub const WINDOW: f32 = 48.0;
/// Least gap kept between a car and the one ahead in its lane.
pub const TRAFFIC_GAP: f32 = 8.0;
/// A new car needs its lane clear this far each way.
pub const SPAWN_CLEAR: f32 = 56.0;
/// New cars appear this far past the top of the field.
pub const SPAWN_MARGIN: f32 = 32.0;
/// A racer starts this far below the bottom of the field.
pub const RACER_LEAD: f32 = 80.0;
/// A racer comes only if the car is slower than it by at least this.
pub const RACER_CLOSING: f32 = 1.5;
/// Steps between chances of a racer.
pub const RACER_EVERY: u64 = 240;
/// A changer blinks this long, then moves over this long.
pub const BLINK_STEPS: u32 = 45;
pub const CHANGE_STEPS: u32 = 40;
/// Steps a changer cruises before it thinks of changing lane.
pub const CRUISE_STEPS: (u32, u32) = (50, 160);

/// Fuel in a full tank.
pub const FUEL_MAX: f32 = 100.0;
/// Fuel per px driven, plus more the faster: a tank lasts 16 700 px at
/// top speed and 21 000 at half.
pub const FUEL_PER_PX: f32 = 0.0035;
pub const FUEL_FAST: f32 = 0.0025;
/// A fuel can's fuel.
pub const FUEL_CAN: f32 = 25.0;
/// Under this the low fuel warning beeps, every [`LOW_FUEL_EVERY`] steps.
pub const LOW_FUEL: f32 = 25.0;
pub const LOW_FUEL_EVERY: u64 = 90;
/// Pickup boxes.
pub const CAN_W: f32 = 10.0;
pub const CAN_H: f32 = 12.0;
pub const OIL_W: f32 = 16.0;
pub const OIL_H: f32 = 10.0;
/// Fuel cans: one every this many px, more apart each stage.
pub const CAN_GAP: (f32, f32) = (2400.0, 4200.0);
/// Oil: one every this many px, closer each stage.
pub const OIL_GAP: (f32, f32) = (3200.0, 1400.0);
/// Oil: steps of skid, sideways drift, speed kept per step.
pub const SKID_STEPS: u32 = 45;
pub const SKID_DRIFT: f32 = 1.2;
pub const SKID_SLOW: f32 = 0.985;

/// Cars at the start.
pub const LIVES: u32 = 3;
/// Steps of spin and fire after a crash.
pub const CRASH_STEPS: u32 = 72;
/// Steps the stopped, empty car waits before the run is over.
pub const DRY_STEPS: u32 = 60;
/// Speed of a new car after a crash.
pub const RESPAWN_SPEED: f32 = 2.0;
/// Steps a new car passes through traffic and oil.
pub const INVULNERABLE_STEPS: u32 = 120;
/// A new car starts left of an island this close ahead.
pub const RESPAWN_LOOK: f32 = 240.0;

/// Length of a stage: 40 s at top speed.
pub const STAGE_LENGTH: f32 = 14_400.0;
/// Steps from a checkpoint to the next stage's start.
pub const STAGE_DELAY: u32 = 90;
/// Difficulty stops growing here.
pub const HARDEST_STAGE: u32 = 9;
/// Distance per point.
pub const PX_PER_POINT: f32 = 10.0;
pub const OVERTAKE_POINTS: u32 = 50;
pub const CAN_POINTS: u32 = 100;
/// Checkpoint bonus times the stage just finished, and for no crash.
pub const CHECKPOINT_BONUS: u32 = 1000;
pub const CLEAN_BONUS: u32 = 2000;
/// An extra car every this many points.
pub const EXTRA_LIFE_EVERY: u32 = 20_000;
/// The engine hums once every this many steps.
pub const ENGINE_EVERY: u64 = 10;

/// The stage at `s`: 1 from the start, one more past each checkpoint.
pub fn stage_at(s: f32) -> u32 {
    1 + (s.max(0.0) / STAGE_LENGTH) as u32
}

/// A stage's look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Country,
    Desert,
    Night,
}

impl Theme {
    pub fn of_stage(stage: u32) -> Theme {
        [Theme::Country, Theme::Desert, Theme::Night][(stage.max(1) - 1) as usize % 3]
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Country => "COUNTRYSIDE",
            Theme::Desert => "DESERT",
            Theme::Night => "NIGHT RUN",
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// An axis-aligned box: left, bottom (`s`), right, top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x0: f32,
    pub s0: f32,
    pub x1: f32,
    pub s1: f32,
}

impl Bounds {
    pub fn around((x, s): (f32, f32), (w, h): (f32, f32), inset: f32) -> Self {
        Self {
            x0: x - w / 2.0 + inset,
            s0: s - h / 2.0 + inset,
            x1: x + w / 2.0 - inset,
            s1: s + h / 2.0 - inset,
        }
    }

    pub fn overlaps(&self, other: &Bounds) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.s0 < other.s1 && other.s0 < self.s1
    }
}

/// Kinds of traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Car,
    Truck,
    /// Changes lane now and then, after blinking.
    Changer,
    /// Comes fast from behind.
    Racer,
}

impl Kind {
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Truck => (TRUCK_W, TRUCK_H),
            _ => (CAR_W, CAR_H),
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Kind::Car => CAR_SPEED,
            Kind::Truck => TRUCK_SPEED,
            Kind::Changer => CHANGER_SPEED,
            Kind::Racer => RACER_SPEED,
        }
    }
}

/// What a changer is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Steps left before it thinks of changing.
    Cruise(u32),
    /// Blinking towards `to`: steps left.
    Blink(u32),
    /// Moving to `to`: steps done.
    Move(u32),
}

/// A car in the traffic, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traffic {
    pub kind: Kind,
    pub s: f32,
    pub lane: usize,
    /// The lane it is blinking or moving to (`lane` when neither).
    pub to: usize,
    pub change: Change,
    /// Scored as overtaken (or never to be: racers).
    pub passed: bool,
}

impl Traffic {
    fn new(kind: Kind, s: f32, lane: usize, cruise: u32) -> Self {
        Self {
            kind,
            s,
            lane,
            to: lane,
            change: Change::Cruise(cruise),
            passed: kind == Kind::Racer,
        }
    }

    /// Lane position, between lanes while moving.
    pub fn u(&self) -> f32 {
        match self.change {
            Change::Move(done) => {
                let t = done as f32 / CHANGE_STEPS as f32;
                let t = t * t * (3.0 - 2.0 * t);
                lerp(LANE_U[self.lane], LANE_U[self.to], t)
            }
            _ => LANE_U[self.lane],
        }
    }

    /// Whether it holds `lane` (both while blinking or moving).
    pub fn holds(&self, lane: usize) -> bool {
        lane == self.lane || lane == self.to
    }

    fn shares_lane(&self, other: &Traffic) -> bool {
        self.holds(other.lane) || self.holds(other.to)
    }

    pub fn blinking(&self) -> bool {
        matches!(self.change, Change::Blink(_))
    }

    pub fn x(&self, road: &Road) -> f32 {
        road.at(self.s).lane_x(self.u())
    }

    pub fn bounds(&self, road: &Road) -> Bounds {
        Bounds::around((self.x(road), self.s), self.kind.size(), HIT_INSET)
    }
}

/// Whether, with these cars, some car has cars holding every lane within
/// [`WINDOW`] of it.
pub fn every_lane_held(cars: &[Traffic]) -> bool {
    cars.iter().any(|anchor| {
        (0..LANES).all(|lane| {
            cars.iter()
                .any(|c| (c.s - anchor.s).abs() < WINDOW && c.holds(lane))
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Fuel,
    Oil,
}

/// A fuel can or an oil slick lying on the road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub kind: ItemKind,
    pub s: f32,
    pub u: f32,
    /// An oil slick already driven through.
    pub used: bool,
}

impl Item {
    pub fn size(&self) -> (f32, f32) {
        match self.kind {
            ItemKind::Fuel => (CAN_W, CAN_H),
            ItemKind::Oil => (OIL_W, OIL_H),
        }
    }

    pub fn x(&self, road: &Road) -> f32 {
        road.at(self.s).lane_x(self.u)
    }

    pub fn bounds(&self, road: &Road) -> Bounds {
        Bounds::around((self.x(road), self.s), self.size(), 0.0)
    }
}

/// What is held down this step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub gas: bool,
    pub brake: bool,
}

/// The player's car: its centre `x` (its `s` is the race's distance).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    pub x: f32,
    /// Sideways speed, px per step.
    pub vx: f32,
    pub speed: f32,
    /// Steps of skid left, and which way it drifts.
    pub skid: u32,
    pub skid_dir: f32,
    /// Steps left passing through traffic and oil.
    pub invulnerable: u32,
    /// On grass, sand or an island this step.
    pub offroad: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Hit a barrier or a car.
    Crash,
    /// Stopped with an empty tank.
    Dry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Running,
    /// Steps left of a crash or of the empty stop.
    Down(u32, Cause),
    Over,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    Crashed,
    /// A new car is on the road after a crash.
    Respawned,
    /// Passed a checkpoint: the bonus, and whether it had no crash.
    Checkpoint {
        bonus: u32,
        clean: bool,
    },
    /// The stage started.
    StageStart(u32),
    ExtraLife,
    /// The tank just ran dry (the car coasts).
    OutOfFuel,
    /// The run is over.
    Over,
}

/// Things worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The engine's hum, by speed band 0 to 3.
    Engine(u8),
    /// Up a gear.
    Gear,
    Skid,
    Crash,
    Fuel,
    LowFuel,
    Overtake,
    Checkpoint,
    Stage,
    ExtraLife,
    /// The tank ran dry.
    Dry,
}

/// One race: the car, the road, traffic and pickups, fuel, lives, score.
#[derive(Clone, Debug)]
pub struct Race {
    pub seed: u64,
    pub car: Car,
    pub road: Road,
    pub traffic: Vec<Traffic>,
    pub items: Vec<Item>,
    /// How far the car has driven: its `s`.
    pub distance: f32,
    pub fuel: f32,
    pub lives: u32,
    /// The stage being driven (the checkpoint just passed counts).
    pub stage: u32,
    pub state: State,
    /// Points other than distance.
    pub bonus: u32,
    pub overtakes: u32,
    pub cans: u32,
    /// Steps since the race began.
    pub steps: u64,
    /// Steps left before the next stage starts, after a checkpoint.
    pub stage_delay: u32,
    /// No crash this stage so far.
    pub clean: bool,
    /// Score for the next extra car.
    next_life: u32,
    rng: fastrand::Rng,
    next_traffic: f32,
    next_can: f32,
    next_oil: f32,
    sounds: Vec<Sound>,
    /// Whether new traffic and pickups appear (tests turn it off).
    spawning: bool,
    /// Events not yet returned by [`Race::step`], one a step.
    events: std::collections::VecDeque<Event>,
}

impl Race {
    pub fn new(seed: u64) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        let road = Road::new(rng.u64(..));
        let mut race = Self {
            seed,
            car: Car {
                x: road.at(0.0).centre,
                vx: 0.0,
                speed: 0.0,
                skid: 0,
                skid_dir: 1.0,
                invulnerable: 0,
                offroad: false,
            },
            road,
            traffic: Vec::new(),
            items: Vec::new(),
            distance: 0.0,
            fuel: FUEL_MAX,
            lives: LIVES,
            stage: 1,
            state: State::Running,
            bonus: 0,
            overtakes: 0,
            cans: 0,
            steps: 0,
            stage_delay: 0,
            clean: true,
            next_life: EXTRA_LIFE_EVERY,
            rng,
            next_traffic: 500.0,
            next_can: 1200.0,
            next_oil: 2400.0,
            sounds: Vec::new(),
            spawning: true,
            events: Default::default(),
        };
        race.road.extend_to(AHEAD + 600.0);
        race
    }

    pub fn score(&self) -> u32 {
        (self.distance / PX_PER_POINT) as u32 + self.bonus
    }

    pub fn theme(&self) -> Theme {
        Theme::of_stage(self.stage)
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// The car's hit box.
    pub fn car_bounds(&self) -> Bounds {
        Bounds::around((self.car.x, self.distance), (CAR_W, CAR_H), HIT_INSET)
    }

    /// Lanes where a racer is coming from below the field.
    pub fn warnings(&self) -> impl Iterator<Item = &Traffic> + '_ {
        let bottom = self.distance - BEHIND;
        self.traffic
            .iter()
            .filter(move |c| c.kind == Kind::Racer && c.s + CAR_H / 2.0 < bottom)
    }

    /// The car touches a barrier anywhere along its length.
    pub fn hits_barrier(&self) -> bool {
        let b = self.car_bounds();
        let mut s = b.s0;
        loop {
            if self.road.at(s).hits_barrier(b.x0, b.x1) {
                return true;
            }
            if s >= b.s1 {
                return false;
            }
            s = (s + 2.0).min(b.s1);
        }
    }

    /// One 1/60 s step: what happened (when several things happen in
    /// one step, the others come out on the next steps).
    pub fn step(&mut self, controls: Controls) -> Event {
        self.steps += 1;
        match self.state {
            State::Running => self.run(controls),
            State::Down(steps, cause) if steps > 1 => {
                self.state = State::Down(steps - 1, cause);
            }
            State::Down(_, Cause::Crash) if self.lives > 0 => self.respawn(),
            State::Down(..) => {
                self.state = State::Over;
                self.events.push_back(Event::Over);
            }
            State::Over => {}
        }
        self.events.pop_front().unwrap_or(Event::Nothing)
    }

    fn run(&mut self, controls: Controls) {
        self.drive(controls);
        let before = self.distance;
        self.distance += self.car.speed;
        if self.burn() {
            self.events.push_back(Event::OutOfFuel);
        }
        self.road.extend_to(self.distance + AHEAD + 600.0);
        self.road.prune(self.distance - BEHIND - 200.0);
        self.car.offroad = self.road.at(self.distance).surface(self.car.x) != Surface::Asphalt;
        if self.hits_barrier() {
            return self.crash();
        }
        self.move_traffic();
        if self.car.invulnerable == 0 && self.hits_traffic() {
            return self.crash();
        }
        self.car.invulnerable = self.car.invulnerable.saturating_sub(1);
        self.pick_up();
        self.count_overtakes();
        self.spawn();
        if !self.checkpoint(before) && self.stage_delay > 0 {
            self.stage_delay -= 1;
            if self.stage_delay == 0 {
                self.sounds.push(Sound::Stage);
                self.events.push_back(Event::StageStart(self.stage));
            }
        }
        if self.score() >= self.next_life {
            self.next_life += EXTRA_LIFE_EVERY;
            self.lives += 1;
            self.sounds.push(Sound::ExtraLife);
            self.events.push_back(Event::ExtraLife);
        }
        if self.steps.is_multiple_of(ENGINE_EVERY) && self.car.speed > 0.3 {
            let band = (self.car.speed / MAX_SPEED * 4.0).min(3.0) as u8;
            self.sounds.push(Sound::Engine(band));
        }
        if self.fuel == 0.0 && self.car.speed == 0.0 {
            self.state = State::Down(DRY_STEPS, Cause::Dry);
        }
    }

    /// Pedals and steering: the car's speeds for this step, then its
    /// sideways move.
    fn drive(&mut self, controls: Controls) {
        let car = &mut self.car;
        let old = car.speed;
        if controls.brake {
            car.speed -= BRAKE;
        } else if controls.gas && self.fuel > 0.0 {
            car.speed += ACCEL;
        } else {
            car.speed -= COAST;
        }
        if car.offroad && car.speed > OFFROAD_SPEED {
            car.speed = (old - OFFROAD_DRAG).max(OFFROAD_SPEED).min(car.speed);
        }
        if car.skid > 0 {
            car.speed *= SKID_SLOW;
        }
        car.speed = car.speed.clamp(0.0, MAX_SPEED);
        if GEARS.iter().any(|&g| old < g && car.speed >= g) {
            self.sounds.push(Sound::Gear);
        }

        let grip = (car.speed / STEER_FULL).min(1.0);
        if car.skid > 0 {
            car.skid -= 1;
            car.vx = car.skid_dir * SKID_DRIFT * grip;
        } else {
            let steer = controls.right as i32 - controls.left as i32;
            if steer == 0 {
                car.vx *= GRIP;
            } else {
                car.vx += steer as f32 * STEER_ACCEL;
            }
            let most = MAX_STEER * grip;
            car.vx = car.vx.clamp(-most, most);
        }
        car.x += car.vx;
    }

    /// Fuel for this step's driving; whether the tank just ran dry.
    fn burn(&mut self) -> bool {
        if self.fuel == 0.0 {
            return false;
        }
        let speed = self.car.speed;
        let before = self.fuel;
        self.fuel = (self.fuel - speed * (FUEL_PER_PX + FUEL_FAST * speed / MAX_SPEED)).max(0.0);
        if self.fuel < LOW_FUEL && self.fuel > 0.0 {
            let crossed = before >= LOW_FUEL;
            if crossed || self.steps.is_multiple_of(LOW_FUEL_EVERY) {
                self.sounds.push(Sound::LowFuel);
            }
        }
        if self.fuel == 0.0 {
            self.sounds.push(Sound::Dry);
            return true;
        }
        false
    }

    fn hits_traffic(&self) -> bool {
        let car = self.car_bounds();
        self.traffic
            .iter()
            .any(|c| c.bounds(&self.road).overlaps(&car))
    }

    fn crash(&mut self) {
        self.state = State::Down(CRASH_STEPS, Cause::Crash);
        self.lives = self.lives.saturating_sub(1);
        self.clean = false;
        self.car.speed = 0.0;
        self.car.vx = 0.0;
        self.car.skid = 0;
        self.sounds.push(Sound::Crash);
        self.events.push_back(Event::Crashed);
    }

    /// A new car on the road where the old one crashed: in the middle, or
    /// left of an island coming up.
    fn respawn(&mut self) {
        self.state = State::Running;
        let s = self.distance;
        let island = (0..=(RESPAWN_LOOK / SEG) as i32)
            .any(|i| self.road.at(s + i as f32 * SEG).island > 0.0);
        let u = if island { -0.5 } else { 0.0 };
        self.car = Car {
            x: self.road.at(s).lane_x(u),
            vx: 0.0,
            speed: RESPAWN_SPEED,
            skid: 0,
            skid_dir: 1.0,
            invulnerable: INVULNERABLE_STEPS,
            offroad: false,
        };
        self.events.push_back(Event::Respawned);
    }

    /// Traffic moves front first: none runs into a car ahead in a lane
    /// they share, and none moves where every lane would be held.
    fn move_traffic(&mut self) {
        let mut order: Vec<usize> = (0..self.traffic.len()).collect();
        order.sort_by(|&a, &b| self.traffic[b].s.total_cmp(&self.traffic[a].s));
        for (n, &i) in order.iter().enumerate() {
            let car = self.traffic[i];
            let mut target = car.s + car.kind.speed();
            for &j in &order[..n] {
                let ahead = &self.traffic[j];
                if ahead.shares_lane(&car) && ahead.s >= car.s {
                    let room = (car.kind.size().1 + ahead.kind.size().1) / 2.0 + TRAFFIC_GAP;
                    target = target.min(ahead.s - room);
                }
            }
            let target = target.max(car.s);
            self.traffic[i].s = target;
            if every_lane_held(&self.traffic) {
                self.traffic[i].s = car.s;
            }
            self.change_lane(i);
        }
    }

    /// A changer's blinker and lane change.
    fn change_lane(&mut self, i: usize) {
        let car = self.traffic[i];
        if car.kind != Kind::Changer {
            return;
        }
        let change = match car.change {
            Change::Cruise(left) if left > 1 => Change::Cruise(left - 1),
            Change::Cruise(_) => {
                // A neighbour on its own side of the middle.
                let to = car.lane ^ 1;
                let mut blinking = car;
                blinking.to = to;
                let clear = self.traffic.iter().enumerate().all(|(j, other)| {
                    j == i || !other.holds(to) || (other.s - car.s).abs() >= SPAWN_CLEAR
                });
                self.traffic[i] = blinking;
                if clear && !every_lane_held(&self.traffic) {
                    Change::Blink(BLINK_STEPS)
                } else {
                    self.traffic[i].to = car.lane;
                    Change::Cruise(20)
                }
            }
            Change::Blink(left) if left > 1 => Change::Blink(left - 1),
            Change::Blink(_) => Change::Move(0),
            Change::Move(done) if done + 1 < CHANGE_STEPS => Change::Move(done + 1),
            Change::Move(_) => {
                let car = &mut self.traffic[i];
                car.lane = car.to;
                let (lo, hi) = CRUISE_STEPS;
                Change::Cruise(lo + self.rng.u32(..hi - lo))
            }
        };
        self.traffic[i].change = change;
    }

    fn pick_up(&mut self) {
        let car = self.car_bounds();
        let road = &self.road;
        let mut fuel = 0;
        let mut oil = None;
        self.items.retain_mut(|item| {
            if item.used || !item.bounds(road).overlaps(&car) {
                return true;
            }
            match item.kind {
                ItemKind::Fuel => {
                    fuel += 1;
                    false
                }
                ItemKind::Oil => {
                    if self.car.invulnerable == 0 && self.car.skid == 0 {
                        item.used = true;
                        oil = Some(item.x(road));
                    }
                    true
                }
            }
        });
        for _ in 0..fuel {
            self.fuel = (self.fuel + FUEL_CAN).min(FUEL_MAX);
            self.cans += 1;
            self.bonus += CAN_POINTS;
            self.sounds.push(Sound::Fuel);
        }
        if let Some(x) = oil {
            self.car.skid = SKID_STEPS;
            self.car.skid_dir = if self.car.x >= x { 1.0 } else { -1.0 };
            self.sounds.push(Sound::Skid);
        }
    }

    fn count_overtakes(&mut self) {
        let tail = self.distance - CAR_H / 2.0;
        for car in &mut self.traffic {
            if !car.passed && car.s + car.kind.size().1 / 2.0 < tail {
                car.passed = true;
                self.overtakes += 1;
                self.bonus += OVERTAKE_POINTS;
                self.sounds.push(Sound::Overtake);
            }
        }
    }

    /// The most of each kind on the road at once, and in all.
    pub fn caps(stage: u32) -> (usize, [usize; 4]) {
        let total = (3 + stage as usize).min(8);
        let racers = if stage >= 4 { 2 } else { 1 };
        (total, [total, 2, 2, racers])
    }

    /// Traffic, cans and oil ahead as the car reaches them, a racer from
    /// behind now and then; what is far away is dropped.
    fn spawn(&mut self) {
        if !self.spawning {
            return;
        }
        let top = self.distance + AHEAD + SPAWN_MARGIN;
        let hard = difficulty(self.stage);
        if top >= self.next_traffic {
            // Lighter: more cars, trucks and changers each stage.
            let weights = [6.0, 2.0 + 2.0 * hard, 1.0 + 3.0 * hard];
            let total: f32 = weights.iter().sum();
            let mut roll = self.rng.f32() * total;
            let mut kind = Kind::Car;
            for (k, w) in [Kind::Car, Kind::Truck, Kind::Changer]
                .into_iter()
                .zip(weights)
            {
                if roll < w {
                    kind = k;
                    break;
                }
                roll -= w;
            }
            let s = top + kind.size().1 / 2.0;
            let lane = self.rng.usize(..LANES);
            self.add_traffic(kind, s, lane);
            self.next_traffic =
                top + lerp(150.0, 70.0, hard) + self.rng.f32() * lerp(220.0, 120.0, hard);
        }
        let racer_odds = lerp(0.25, 0.6, hard);
        if self.steps.is_multiple_of(RACER_EVERY)
            && self.car.speed < RACER_SPEED - RACER_CLOSING
            && self.rng.f32() < racer_odds
        {
            let s = self.distance - BEHIND - RACER_LEAD - CAR_H / 2.0;
            // The lane nearest the car: it must move.
            let at = self.road.at(s);
            let near = (0..LANES)
                .min_by(|&a, &b| {
                    let da = (at.lane_x(LANE_U[a]) - self.car.x).abs();
                    let db = (at.lane_x(LANE_U[b]) - self.car.x).abs();
                    da.total_cmp(&db)
                })
                .unwrap_or(0);
            self.add_traffic(Kind::Racer, s, near);
        }
        if top >= self.next_can {
            self.add_item(ItemKind::Fuel, top);
            self.next_can = top + lerp(CAN_GAP.0, CAN_GAP.1, hard) * (0.8 + 0.4 * self.rng.f32());
        }
        if top >= self.next_oil {
            self.add_item(ItemKind::Oil, top);
            self.next_oil = top + lerp(OIL_GAP.0, OIL_GAP.1, hard) * (0.8 + 0.4 * self.rng.f32());
        }
        let (low, high) = (self.distance - BEHIND - 2.0 * RACER_LEAD, top + 400.0);
        self.traffic.retain(|c| c.s > low && c.s < high);
        self.items.retain(|i| i.s > low);
    }

    /// A car of `kind` at `s`, in `lane` or the next one that has room,
    /// if any does and the caps allow.
    fn add_traffic(&mut self, kind: Kind, s: f32, lane: usize) {
        let (total, caps) = Self::caps(self.stage);
        let index = [Kind::Car, Kind::Truck, Kind::Changer, Kind::Racer]
            .iter()
            .position(|&k| k == kind)
            .unwrap_or(0);
        let count = self.traffic.iter().filter(|c| c.kind == kind).count();
        if self.traffic.len() >= total || count >= caps[index] {
            return;
        }
        let (lo, hi) = CRUISE_STEPS;
        let cruise = lo + self.rng.u32(..hi - lo);
        for k in 0..LANES {
            let lane = (lane + k) % LANES;
            let clear = self
                .traffic
                .iter()
                .all(|c| !c.holds(lane) || (c.s - s).abs() >= SPAWN_CLEAR);
            if !clear {
                continue;
            }
            self.traffic.push(Traffic::new(kind, s, lane, cruise));
            if every_lane_held(&self.traffic) {
                self.traffic.pop();
                continue;
            }
            return;
        }
    }

    fn add_item(&mut self, kind: ItemKind, s: f32) {
        let u = LANE_U[self.rng.usize(..LANES)];
        self.items.push(Item {
            kind,
            s,
            u,
            used: false,
        });
    }

    /// Whether a checkpoint was passed this step (`before` the distance
    /// at its start): the bonus, the next stage on its way.
    fn checkpoint(&mut self, before: f32) -> bool {
        if stage_at(self.distance) == stage_at(before) {
            return false;
        }
        let clean = self.clean;
        let bonus = CHECKPOINT_BONUS * self.stage + if clean { CLEAN_BONUS } else { 0 };
        self.bonus += bonus;
        self.stage += 1;
        self.clean = true;
        self.stage_delay = STAGE_DELAY;
        self.sounds.push(Sound::Checkpoint);
        self.events.push_back(Event::Checkpoint { bonus, clean });
        true
    }
}

#[cfg(test)]
mod tests;
