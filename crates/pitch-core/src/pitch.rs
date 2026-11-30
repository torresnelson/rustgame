//! The duel at the plate: a pitch flying from the pitcher's hand to the
//! plate with its own speed and break, steered a little by aftertouch,
//! and the batter's swing that meets it or not.
//!
//! The pitch frame is seen from behind the pitcher: `d` is feet from
//! the release point towards the plate, `x` feet across (positive to
//! the screen's right, the third-base side) and `y` feet above the
//! ground. A pitch is aimed at a point over the plate and arrives there
//! after exactly [`Pitch::total`] steps unless aftertouch moves it.
//!
//! Ratings shape the duel ([`Arm`], [`Bat`]): velocity shortens a
//! pitch's flight, break bends it more, control keeps it near the spot
//! aimed at; contact widens the batter's timing window and power sends
//! the ball further. A pitcher tires with his pitch count ([`fatigue`]),
//! losing velocity, break and control.

use crate::V2;
use crate::roster::{LEVEL_AVG, LEVEL_MAX, LEVEL_MIN};

/// From the release point to the front of the plate.
pub const PLATE_D: f32 = 55.0;
/// Where the ball leaves the pitcher's hand (x, y).
pub const RELEASE: V2 = V2::new(0.7, 5.6);
/// Half the strike zone's width: half the plate plus the ball.
pub const ZONE_HALF_W: f32 = 0.85;
/// The strike zone's bottom and top.
pub const ZONE_LOW: f32 = 1.6;
pub const ZONE_HIGH: f32 = 3.6;
/// How far from the plate's middle a pitch can be aimed.
pub const AIM_X: f32 = 2.0;
pub const AIM_LOW: f32 = 0.8;
pub const AIM_HIGH: f32 = 4.6;
/// The aim moves this far per step with the stick pushed all the way.
pub const AIM_SPEED: f32 = 0.06;
/// Aftertouch: sideways push in ft/step^2 with the stick all the way
/// over, about half a foot of extra break on a fastball.
pub const AFTERTOUCH: f32 = 0.0014;
/// Up and down aftertouch is this much of the sideways push.
pub const AFTERTOUCH_DROP: f32 = 0.5;
/// Aftertouch works until the ball has flown this part of the way.
pub const AFTERTOUCH_UNTIL: f32 = 0.8;

/// Steps from pressing swing to the bat reaching the plate.
pub const SWING_TO_CONTACT: i32 = 8;
/// A swing lasts this many steps.
pub const SWING_STEPS: u32 = 20;
/// The bat meets the ball when it is at most this many steps early or
/// late, for an average contact hitter ([`Bat::of`]: 3 to 7 steps from
/// contact 1 to 9).
pub const CONTACT_WINDOW: i32 = 5;
/// Each power level above or below average adds or takes this part of
/// the exit speed above [`MIN_EXIT`].
pub const POWER_PER_LEVEL: f32 = 0.03;
/// Each velocity level above average cuts this part of a pitch's flight
/// time (a level 9 fastball arrives in 35 steps, a level 1 one in 45).
pub const VELOCITY_PER_LEVEL: f32 = 0.03;
/// Each break level above average adds this part of the pitch's bend.
pub const BREAK_PER_LEVEL: f32 = 0.1;
/// A pitch misses the spot aimed at by up to this many feet at control
/// 1, nothing at control 9.
pub const WILD_SCATTER: f32 = 0.6;
/// A pitcher throws this many pitches fresh, plus [`FRESH_PER_LEVEL`]
/// per stamina level (40 at stamina 5), then tires over [`TIRE_SPAN`]
/// more pitches.
pub const FRESH_PITCHES: u32 = 10;
pub const FRESH_PER_LEVEL: u32 = 6;
pub const TIRE_SPAN: u32 = 30;
/// Fully tired, a pitcher loses this many levels of velocity, break and
/// control.
pub const TIRED_VELOCITY: f32 = 4.0;
pub const TIRED_BREAK: f32 = 2.0;
pub const TIRED_CONTROL: f32 = 5.0;
/// The bat meets balls this far either side of its sweet spot.
pub const REACH_X: f32 = 0.9;
/// And this far above or below it.
pub const REACH_Y: f32 = 1.1;
/// Where the batter can put the bat's sweet spot (x range, y range).
pub const BAT_X: (f32, f32) = (-1.0, 1.0);
pub const BAT_Y: (f32, f32) = (1.8, 3.4);
/// The sweet spot's place at the start of each pitch.
pub const BAT_HOME: V2 = V2::new(0.0, 2.6);
/// The batter shifts the bat this far per step.
pub const BAT_SPEED: f32 = 0.045;

/// Exit speed of the weakest and of a perfect contact, ft/step; in
/// between it grows with the square of how square the ball was met.
pub const MIN_EXIT: f32 = 1.6;
pub const MAX_EXIT: f32 = 4.2;
/// Launch angle of a ball met square on the sweet spot (radians, 26
/// degrees): a deep drive.
pub const LAUNCH_BASE: f32 = 0.454;
/// Extra launch for the ball met at the top of the reach (35 degrees):
/// under the ball pops it up, over it beats it into the ground.
pub const LAUNCH_SPREAD: f32 = 0.61;
/// Sideways angle of a ball met at the edge of the timing window
/// (55 degrees: just foul); early pulls it, late pushes it.
pub const SPRAY_TIMING: f32 = 0.96;
/// Extra sideways angle from meeting it off the sweet spot (12 degrees).
pub const SPRAY_REACH: f32 = 0.21;
/// Fair territory is this far either side of straight away (45
/// degrees).
pub const FAIR_ANGLE: f32 = std::f32::consts::FRAC_PI_4;

/// The three pitches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PitchKind {
    /// Fast and nearly straight.
    Fast,
    /// Slower, bending away from the batter and dropping.
    Curve,
    /// Slowest, sinking late with a little fade.
    Change,
}

impl PitchKind {
    pub const ALL: [PitchKind; 3] = [PitchKind::Fast, PitchKind::Curve, PitchKind::Change];

    pub fn name(self) -> &'static str {
        match self {
            PitchKind::Fast => "FASTBALL",
            PitchKind::Curve => "CURVE",
            PitchKind::Change => "CHANGE-UP",
        }
    }

    /// Steps from the hand to the plate for an average arm: 0.67, 0.83
    /// and 1 s.
    pub fn steps(self) -> u32 {
        match self {
            PitchKind::Fast => 40,
            PitchKind::Curve => 50,
            PitchKind::Change => 60,
        }
    }

    /// The pitch's own pull (x, y) in ft/step^2: its break.
    pub fn accel(self) -> V2 {
        match self {
            PitchKind::Fast => V2::new(0.0, -0.001),
            PitchKind::Curve => V2::new(-0.001, -0.0025),
            PitchKind::Change => V2::new(0.0004, -0.0035),
        }
    }

    /// The next pitch on the picker.
    pub fn next(self) -> PitchKind {
        match self {
            PitchKind::Fast => PitchKind::Curve,
            PitchKind::Curve => PitchKind::Change,
            PitchKind::Change => PitchKind::Fast,
        }
    }
}

/// Whether a ball crossing the plate at `at` is a strike.
pub fn in_zone(at: V2) -> bool {
    at.x.abs() <= ZONE_HALF_W && (ZONE_LOW..=ZONE_HIGH).contains(&at.y)
}

/// A pitcher's arm as it is now: velocity, break and control levels
/// (fractions, after fatigue).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub velocity: f32,
    pub bend: f32,
    pub control: f32,
}

impl Arm {
    /// An average, fresh arm.
    pub const AVERAGE: Arm = Arm {
        velocity: LEVEL_AVG as f32,
        bend: LEVEL_AVG as f32,
        control: LEVEL_AVG as f32,
    };

    /// A pitcher with ratings `levels` (velocity, break, control,
    /// stamina) and `fatigue` from 0 (fresh) to 1 (spent).
    pub fn of(levels: [u8; 4], fatigue: f32) -> Arm {
        let low = f32::from(LEVEL_MIN);
        let f = fatigue.clamp(0.0, 1.0);
        Arm {
            velocity: (f32::from(levels[0]) - TIRED_VELOCITY * f).max(low),
            bend: (f32::from(levels[1]) - TIRED_BREAK * f).max(low),
            control: (f32::from(levels[2]) - TIRED_CONTROL * f).max(low),
        }
    }

    /// Steps a `kind` pitch takes to the plate from this arm.
    pub fn steps(&self, kind: PitchKind) -> u32 {
        let scale = 1.0 - (self.velocity - f32::from(LEVEL_AVG)) * VELOCITY_PER_LEVEL;
        (kind.steps() as f32 * scale).round().max(1.0) as u32
    }

    /// How far (feet) a pitch may miss the spot aimed at.
    pub fn scatter(&self) -> f32 {
        let span = f32::from(LEVEL_MAX - LEVEL_MIN);
        WILD_SCATTER * ((f32::from(LEVEL_MAX) - self.control) / span).clamp(0.0, 1.0)
    }
}

/// How tired a pitcher with `stamina` is after `pitches`: 0 fresh, 1
/// spent.
pub fn fatigue(stamina: u8, pitches: u32) -> f32 {
    let fresh = FRESH_PITCHES + FRESH_PER_LEVEL * u32::from(stamina);
    (pitches.saturating_sub(fresh) as f32 / TIRE_SPAN as f32).min(1.0)
}

/// A pitch on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pitch {
    pub kind: PitchKind,
    /// Steps from the hand to the plate (the arm's velocity).
    pub total: u32,
    /// Its pull (x, y) in ft/step^2: the kind's break times the arm's.
    pub accel: V2,
    /// Where it was aimed over the plate.
    pub target: V2,
    /// Feet flown towards the plate.
    pub d: f32,
    /// Across and up.
    pub pos: V2,
    pub vel: V2,
    /// Steps flown.
    pub steps: u32,
}

impl Pitch {
    /// A pitch from an average arm, aimed to cross the plate at `target`.
    pub fn thrown(kind: PitchKind, target: V2) -> Pitch {
        Pitch::thrown_by(kind, target, Arm::AVERAGE)
    }

    /// A pitch by `arm` leaving the hand aimed to cross the plate at
    /// `target`: the starting speed allows for the pitch's break over
    /// its steps (`p_n = p_0 + n v_0 + a n (n + 1) / 2` for the step used
    /// here).
    pub fn thrown_by(kind: PitchKind, target: V2, arm: Arm) -> Pitch {
        let total = arm.steps(kind);
        let n = total as f32;
        let bend = (1.0 + (arm.bend - f32::from(LEVEL_AVG)) * BREAK_PER_LEVEL).max(0.2);
        let accel = kind.accel() * bend;
        let pull = accel * (n * (n + 1.0) / 2.0);
        let vel = (target - RELEASE - pull) * (1.0 / n);
        Pitch {
            kind,
            total,
            accel,
            target,
            d: 0.0,
            pos: RELEASE,
            vel,
            steps: 0,
        }
    }

    /// How far it has flown, 0 at the hand and 1 at the plate.
    pub fn progress(&self) -> f32 {
        self.steps as f32 / self.total as f32
    }

    /// Whether it has reached the plate.
    pub fn arrived(&self) -> bool {
        self.steps >= self.total
    }

    /// One step, with the pitcher's stick `steer` (each part -1 to 1)
    /// as aftertouch while it still works. True when it reaches the plate.
    pub fn step(&mut self, steer: V2) -> bool {
        let mut accel = self.accel;
        if self.progress() < AFTERTOUCH_UNTIL {
            let steer = steer.clamped(1.0);
            accel += V2::new(steer.x, steer.y * AFTERTOUCH_DROP) * AFTERTOUCH;
        }
        self.vel += accel;
        self.pos += self.vel;
        self.steps += 1;
        self.d = PLATE_D * self.progress();
        self.arrived()
    }

    /// Where it will cross the plate with no more aftertouch.
    pub fn crossing(&self) -> V2 {
        let mut ghost = *self;
        while !ghost.arrived() {
            ghost.step(V2::ZERO);
        }
        ghost.pos
    }
}

/// The batter: where the bat's sweet spot is set and the swing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batter {
    /// The sweet spot over the plate (x, y).
    pub at: V2,
    /// Steps since swing was pressed, counting the step it was pressed.
    pub swing: Option<u32>,
}

impl Default for Batter {
    fn default() -> Self {
        Batter {
            at: BAT_HOME,
            swing: None,
        }
    }
}

impl Batter {
    /// Move the sweet spot with a stick (each part -1 to 1), staying in
    /// the box. Not once the swing has started.
    pub fn shift(&mut self, stick: V2) {
        if self.swing.is_some() {
            return;
        }
        let moved = self.at + stick.clamped(1.0) * BAT_SPEED;
        self.at = V2::new(
            moved.x.clamp(BAT_X.0, BAT_X.1),
            moved.y.clamp(BAT_Y.0, BAT_Y.1),
        );
    }

    /// Start a swing, if not swinging already.
    pub fn swing(&mut self) {
        self.swing.get_or_insert(0);
    }

    /// One step of the swing.
    pub fn step(&mut self) {
        if let Some(age) = &mut self.swing {
            *age += 1;
        }
    }

    /// Steps early (positive) or late (negative) against the ball
    /// arriving now.
    pub fn timing(&self) -> Option<i32> {
        self.swing.map(|age| age as i32 - SWING_TO_CONTACT)
    }
}

/// A ball met by the bat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Exit speed, ft/step.
    pub speed: f32,
    /// Up from the ground, radians.
    pub launch: f32,
    /// Sideways from straight away to centre field, radians: positive
    /// pulls it to the left field (third-base) side.
    pub spray: f32,
    /// Outside fair territory.
    pub foul: bool,
    /// How square it was met, 0 to 1.
    pub power: f32,
}

/// A batter's skill with the bat, from his contact and power ratings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bat {
    /// Steps early or late the bat still meets the ball.
    pub window: i32,
    /// Scales the exit speed above [`MIN_EXIT`].
    pub power: f32,
}

impl Bat {
    /// An average batter.
    pub const AVERAGE: Bat = Bat {
        window: CONTACT_WINDOW,
        power: 1.0,
    };

    /// A batter with `contact` and `power` levels: the window grows a
    /// step every two contact levels (3 at 1, 7 at 9).
    pub fn of(contact: u8, power: u8) -> Bat {
        Bat {
            window: CONTACT_WINDOW + (i32::from(contact) - i32::from(LEVEL_AVG)) / 2,
            power: 1.0 + (f32::from(power) - f32::from(LEVEL_AVG)) * POWER_PER_LEVEL,
        }
    }
}

/// What an average batter's swing does: see [`contact_by`].
pub fn contact(timing: i32, ball: V2, bat: V2) -> Option<Hit> {
    contact_by(timing, ball, bat, Bat::AVERAGE)
}

/// What a swing `timing` steps early (late if negative) by a batter
/// with `skill` does to a ball crossing at `ball` with the sweet spot at
/// `bat`: nothing (a miss) or a hit. Timing sets the direction and much
/// of the power; where the ball meets the bat sets the rest of the power
/// and the launch angle.
pub fn contact_by(timing: i32, ball: V2, bat: V2, skill: Bat) -> Option<Hit> {
    let off = ball - bat;
    if timing.abs() > skill.window || off.x.abs() > REACH_X || off.y.abs() > REACH_Y {
        return None;
    }
    let t = timing as f32 / skill.window as f32;
    let l = off.x / REACH_X;
    let v = off.y / REACH_Y;
    let power = (1.0 - 0.55 * t * t) * (1.0 - 0.8 * l * l) * (1.0 - 0.4 * v * v);
    let speed = MIN_EXIT + (MAX_EXIT - MIN_EXIT) * power * power * skill.power;
    let launch = LAUNCH_BASE + v * LAUNCH_SPREAD - l.abs() * 0.1;
    let spray = t * SPRAY_TIMING + l * SPRAY_REACH;
    Some(Hit {
        speed,
        launch,
        spray,
        foul: spray.abs() > FAIR_ANGLE,
        power,
    })
}
