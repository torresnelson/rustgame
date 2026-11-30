//! Pitch rules with no engine code: an arcade baseball game between two
//! clubs ([`roster::Club`]): the league's 15 original teams ([`teams`])
//! or custom ones, short enough for a phone: [`INNINGS`] innings by
//! default (3, 5 or 9, [`INNING_CHOICES`]), extra innings on a tie up
//! to [`EXTRA_INNINGS`] more.
//!
//! Each pitch is a duel seen from behind the pitcher ([`pitch`]): the
//! pitcher picks a fastball, curve or change-up and a spot, then steers
//! the ball with aftertouch while it flies; the batter moves the bat's
//! sweet spot in the box and times the swing. Timing and where the ball
//! meets the bat give a grounder, a liner, a fly or a home run. A ball
//! in play goes to the field ([`field`]): the fielder nearest the ball
//! chases it, throws go to a base by direction, runners run on their
//! own (or when sent, or called back), and a ball beating a runner to
//! his base, or a tag, puts him out. Balls, strikes, outs, sides and
//! innings are kept here, with a line score; also errors, wild pitches
//! and passed balls, and foul flies caught for an out.
//!
//! Every player has ratings ([`roster`]) that drive all of it; pitchers
//! tire with their pitch count, and each side can change pitchers or
//! send up a pinch hitter between batters. [`cpu`] manages the other
//! team; [`season`] is a short season with playoffs; [`league`] is a
//! league of up to six clubs, human or computer, whose computer games
//! are simulated ([`Ballgame::play_out`]).
//!
//! All speeds are per 1/60 s step and lengths in feet.

pub mod cpu;
pub mod field;
pub mod league;
pub mod pitch;
pub mod roster;
pub mod season;
pub mod teams;

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

use cpu::Manager;
use field::{
    Ball, CATCHER, CENTER, FIRST, FLY_ANGLE, Field, FieldEvent, Holding, LEFT, PITCHER, RIGHT,
    RUN_SPEED, Runner, SECOND, SHORT, SPEED_PER_LEVEL, THIRD, skill,
};
use pitch::{Arm, Bat, Batter, Pitch, PitchKind, contact_by, fatigue, in_zone};
use roster::{BENCH, Club, LEVEL_MAX, PITCHERS, Player, ROSTER, STARTER, Stats, pay};

/// Innings in a game, unless chosen otherwise.
pub const INNINGS: u32 = 3;
/// The game lengths on offer.
pub const INNING_CHOICES: [u32; 3] = [3, 5, 9];
/// A game still tied after this many extra innings ends tied.
pub const EXTRA_INNINGS: u32 = 6;
/// The last inning of a game of [`INNINGS`].
pub const MAX_INNINGS: u32 = INNINGS + EXTRA_INNINGS;
/// Strikes for an out, balls for a walk, outs for a side.
pub const STRIKES: u32 = 3;
pub const BALLS: u32 = 4;
pub const OUTS: u32 = 3;
/// Steps a call (ball, strike, foul) shows before the next pitch.
pub const CALL_STEPS: u32 = 50;
/// Steps the result of a play shows.
pub const RESULT_STEPS: u32 = 70;
/// Steps a home run is celebrated.
pub const HOME_RUN_STEPS: u32 = 150;
/// Steps a big play (strikeout, double or triple play, slam) shows.
pub const BIG_PLAY_STEPS: u32 = 110;
/// Batters in a lineup.
pub const LINEUP: u32 = roster::LINEUP as u32;
/// Chance a pitch not put in play gets away from a level 1 control
/// pitcher with runners on (a ninth of it at control 9): a wild pitch.
pub const WILD_PITCH_CHANCE: f32 = 0.035;
/// Chance a level 1 catcher lets one by (a ninth of it at level 9): a
/// passed ball.
pub const PASSED_BALL_CHANCE: f32 = 0.02;
/// A simulated game stops after this many steps whatever happens.
pub const SIM_STEPS: u32 = 1_000_000;
/// The fielder at each lineup place's position ([`roster::POSITIONS`]);
/// the designated hitter (the last place) does not field.
pub const FIELDER_OF: [usize; 8] = [CENTER, SHORT, FIRST, THIRD, LEFT, RIGHT, SECOND, CATCHER];

/// The last inning of a game of `innings` before it ends tied.
pub fn max_innings(innings: u32) -> u32 {
    innings + EXTRA_INNINGS
}

/// The running speed (ft/step) of a player with speed `level`.
pub fn runner_speed(level: u8) -> f32 {
    RUN_SPEED * skill(level, SPEED_PER_LEVEL)
}

/// A pitch that got by with runners on, for a pitcher of `control` and
/// a catcher of fielding `catcher`, decided by `roll` (0 to 1): a wild
/// pitch, a passed ball or neither.
pub fn loose_pitch(control: f32, catcher: u8, roll: f32) -> Option<Call> {
    let top = f32::from(LEVEL_MAX);
    let wild = WILD_PITCH_CHANCE * ((top + 1.0 - control) / top).clamp(0.0, 1.0);
    let passed = PASSED_BALL_CHANCE * f32::from(LEVEL_MAX + 1 - catcher.clamp(1, LEVEL_MAX)) / top;
    if roll < wild {
        Some(Call::WildPitch)
    } else if roll < wild + passed {
        Some(Call::PassedBall)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const ZERO: V2 = V2::new(0.0, 0.0);

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn dot(self, other: V2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The same direction with length 1, or zero for a zero vector.
    pub fn normalized(self) -> V2 {
        let length = self.length();
        if length > 1e-6 {
            self * (1.0 / length)
        } else {
            V2::ZERO
        }
    }

    /// No longer than `max`.
    pub fn clamped(self, max: f32) -> V2 {
        let length = self.length();
        if length > max {
            self * (max / length)
        } else {
            self
        }
    }

    /// The point `t` of the way to `other`.
    pub fn lerp(self, other: V2, t: f32) -> V2 {
        self + (other - self) * t
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, other: V2) -> V2 {
        V2::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for V2 {
    fn add_assign(&mut self, other: V2) {
        *self = *self + other;
    }
}

impl Sub for V2 {
    type Output = V2;
    fn sub(self, other: V2) -> V2 {
        V2::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}

impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2::new(-self.x, -self.y)
    }
}

/// The human's controls for one step: a stick (each part -1 to 1, `y`
/// up) and two buttons pressed this step, A (pitch, swing, throw; call
/// the runners back) and B (pitch type, run, throw). `kind` picks a
/// pitch directly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub stick: V2,
    pub a: bool,
    pub b: bool,
    pub kind: Option<PitchKind>,
}

/// What the umpire or the scoreboard says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Ball,
    Strike,
    Foul,
    StrikeOut,
    Walk,
    Out,
    DoublePlay,
    TriplePlay,
    Single,
    Double,
    Triple,
    HomeRun,
    /// A home run with the bases full.
    GrandSlam,
    /// The runners are safe (a stolen base, a fielder's choice).
    Safe,
    /// The batter reached on an error.
    Error,
    /// A pitch got away from the pitcher, or by the catcher: every
    /// runner moves up a base.
    WildPitch,
    PassedBall,
    /// A foul fly caught: the batter is out.
    FoulOut,
}

impl Call {
    pub const ALL: [Call; 18] = [
        Call::Ball,
        Call::Strike,
        Call::Foul,
        Call::StrikeOut,
        Call::Walk,
        Call::Out,
        Call::DoublePlay,
        Call::TriplePlay,
        Call::Single,
        Call::Double,
        Call::Triple,
        Call::HomeRun,
        Call::GrandSlam,
        Call::Safe,
        Call::Error,
        Call::WildPitch,
        Call::PassedBall,
        Call::FoulOut,
    ];

    /// A play worth a big banner and a sting.
    pub fn big(self) -> bool {
        matches!(
            self,
            Call::StrikeOut | Call::DoublePlay | Call::TriplePlay | Call::HomeRun | Call::GrandSlam
        )
    }
}

/// Something the game crate plays a sound for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The ball leaves the pitcher's hand.
    Pitch,
    /// The bat meets the ball square.
    Crack,
    /// A foul tip.
    Foul,
    /// The ball pops into a glove.
    Glove,
    /// The umpire's calls.
    Strike,
    Ball,
    Out,
    Safe,
    /// A fielder throws.
    Throw,
    /// The ball hits the fence.
    Fence,
    /// A run scores.
    Run,
    /// The crowd roars for a home run.
    HomeRun,
    /// A sting for a strikeout, double or triple play.
    BigPlay,
    /// A fielder boots it or throws it away.
    Error,
    /// A wild pitch or a passed ball rolls to the backstop.
    Wild,
    /// A new pitcher or a pinch hitter comes in.
    Change,
}

impl Sound {
    pub const ALL: [Sound; 16] = [
        Sound::Pitch,
        Sound::Crack,
        Sound::Foul,
        Sound::Glove,
        Sound::Strike,
        Sound::Ball,
        Sound::Out,
        Sound::Safe,
        Sound::Throw,
        Sound::Fence,
        Sound::Run,
        Sound::HomeRun,
        Sound::BigPlay,
        Sound::Error,
        Sound::Wild,
        Sound::Change,
    ];
}

/// What a step did, for banners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// A call to show.
    Call(Call),
    /// A new half inning begins.
    HalfInning,
    /// The game is over.
    Over,
}

/// Where the game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The pitcher picks a pitch and a spot.
    Windup,
    /// The pitch is on its way.
    Flight,
    /// A call shows for `left` steps.
    Called {
        left: u32,
    },
    /// The ball is in play (or a runner is stealing, or a foul fly is
    /// up).
    Play,
    /// The play's result shows for `left` steps.
    Result {
        left: u32,
    },
    Over,
}

/// One game.
#[derive(Clone, Debug)]
pub struct Ballgame {
    /// Away (bats first) and home clubs.
    pub clubs: [Club; 2],
    /// The sides a human plays. With both, each human bats for his side
    /// and the computer pitches and fields for both (hot seat).
    pub humans: [bool; 2],
    /// Innings in this game.
    pub innings: u32,
    pub inning: u32,
    /// 0 the top (away bats), 1 the bottom.
    pub half: usize,
    pub outs: u32,
    pub balls: u32,
    pub strikes: u32,
    /// Runs per inning per side: the line score.
    pub runs: [Vec<u32>; 2],
    pub hits: [u32; 2],
    /// Each side's place in its batting order, 0 to 8.
    pub order: [u32; 2],
    /// Who bats in each place (roster slots): pinch hitters change it.
    pub lineup: [[usize; roster::LINEUP]; 2],
    /// Bench players already sent up.
    pub bench_used: [[bool; BENCH]; 2],
    /// Each side's pitcher (roster slot), the pitchers used, and the
    /// pitch count of the one on the mound.
    pub pitcher: [usize; 2],
    pub pitched: [[bool; PITCHERS]; 2],
    pub pitches: [u32; 2],
    pub phase: Phase,
    /// The last call, while it shows.
    pub call: Option<Call>,
    /// The pitch picked and the spot aimed at (the human's cursor).
    pub kind: PitchKind,
    pub aim: V2,
    pub pitch: Option<Pitch>,
    pub batter: Batter,
    pub field: Field,
    /// A steal is on for the next pitch.
    pub steal: bool,
    /// The computer pitcher's aftertouch on the pitch in the air.
    pub steer: V2,
    /// A night game (the drawing's choice of sky).
    pub night: bool,
    /// The ball is in the field: the drawing shows the field view, else
    /// the view from behind the pitcher.
    pub in_field: bool,
    pub cpu: Manager,
    /// Steps in this phase.
    pub phase_steps: u32,
    /// Scales the wild pitch and passed ball chances: 1 in a game
    /// (tests set 0 or raise it).
    pub wild_odds: f32,
    /// Home runs, strikeouts, double plays and errors per side.
    tally: [Stats; 2],
    /// The batter's turn is over (strikeout or walk) after a steal play.
    batter_done: bool,
    /// Runs and outs of the play in progress.
    play_runs: u32,
    play_outs: u32,
    /// Runners on base when the ball was hit.
    play_on_base: usize,
    /// The play is a foul fly, and it came down uncaught.
    foul_play: bool,
    foul_dropped: bool,
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
}

impl Ballgame {
    /// A game of [`INNINGS`] between built-in teams `away` and `home`
    /// (indices into [`teams::TEAMS`]), the human playing side `human`
    /// (or nobody: computer against computer).
    pub fn new(away: usize, home: usize, human: Option<usize>, seed: u64) -> Self {
        Ballgame::with_clubs(
            [Club::builtin(away), Club::builtin(home)],
            [human == Some(0), human == Some(1)],
            INNINGS,
            seed,
        )
    }

    /// A game of `innings` between two clubs (away, home), humans on the
    /// sides marked in `humans`, in the home club's park.
    pub fn with_clubs(clubs: [Club; 2], humans: [bool; 2], innings: u32, seed: u64) -> Self {
        let turf = clubs[1].turf;
        let mut field = Field::new(turf);
        field.seed(seed ^ 0x00F1_E1D5);
        let mut game = Ballgame {
            clubs,
            humans,
            innings: innings.max(1),
            inning: 1,
            half: 0,
            outs: 0,
            balls: 0,
            strikes: 0,
            runs: [vec![0], Vec::new()],
            hits: [0; 2],
            order: [0; 2],
            lineup: [std::array::from_fn(|i| i); 2],
            bench_used: [[false; BENCH]; 2],
            pitcher: [STARTER; 2],
            pitched: [[true, false, false]; 2],
            pitches: [0; 2],
            phase: Phase::Windup,
            call: None,
            kind: PitchKind::Fast,
            aim: pitch::BAT_HOME,
            pitch: None,
            batter: Batter::default(),
            field,
            steal: false,
            steer: V2::ZERO,
            night: seed % 2 == 1,
            in_field: false,
            cpu: Manager::new(seed),
            phase_steps: 0,
            wild_odds: 1.0,
            tally: [Stats::default(); 2],
            batter_done: false,
            play_runs: 0,
            play_outs: 0,
            play_on_base: 0,
            foul_play: false,
            foul_dropped: false,
            rng: fastrand::Rng::with_seed(seed.wrapping_mul(31) ^ 0xBA11),
            sounds: Vec::new(),
        };
        game.begin_pitch();
        game
    }

    /// The side at bat.
    pub fn batting(&self) -> usize {
        self.half
    }

    /// The side in the field.
    pub fn fielding(&self) -> usize {
        1 - self.half
    }

    pub fn human_bats(&self) -> bool {
        self.humans[self.batting()]
    }

    /// The human pitches and fields (not when both sides are human: then
    /// the computer pitches to each).
    pub fn human_fields(&self) -> bool {
        self.humans[self.fielding()] && !self.humans[self.batting()]
    }

    /// The batter up.
    pub fn at_bat(&self) -> &Player {
        let side = self.batting();
        &self.clubs[side].players[self.lineup[side][self.order[side] as usize]]
    }

    /// The pitcher on the mound for `side`.
    pub fn on_mound(&self, side: usize) -> &Player {
        &self.clubs[side].players[self.pitcher[side]]
    }

    /// How tired `side`'s pitcher is, 0 to 1.
    pub fn fatigue(&self, side: usize) -> f32 {
        fatigue(self.on_mound(side).levels[3], self.pitches[side])
    }

    /// The fielding side's pitcher's arm as it is now.
    pub fn arm(&self) -> Arm {
        let side = self.fielding();
        Arm::of(self.on_mound(side).levels, self.fatigue(side))
    }

    /// The batter's bat.
    fn bat_skill(&self) -> Bat {
        let p = self.at_bat();
        Bat::of(p.contact(), p.power())
    }

    /// `side`'s fielding levels, indexed like [`field::SPOTS`].
    pub fn gloves(&self, side: usize) -> [u8; 9] {
        let club = &self.clubs[side];
        let mut gloves = [roster::LEVEL_AVG; 9];
        gloves[PITCHER] = club.players[self.pitcher[side]].fielding();
        for (place, &fielder) in FIELDER_OF.iter().enumerate() {
            gloves[fielder] = club.players[self.lineup[side][place]].fielding();
        }
        gloves
    }

    /// Runs so far for `side`.
    pub fn score(&self, side: usize) -> u32 {
        self.runs[side].iter().sum()
    }

    /// What `side` did: runs, hits, home runs, strikeouts, double plays
    /// and errors.
    pub fn stats(&self, side: usize) -> Stats {
        Stats {
            runs: self.score(side),
            hits: self.hits[side],
            ..self.tally[side]
        }
    }

    /// The money the game earned `side` (see [`roster::pay`]).
    pub fn earnings(&self, side: usize) -> u32 {
        pay(self.winner().map(|w| w == side), &self.stats(side))
    }

    /// The winning side once over; `None` while playing or for a tie.
    pub fn winner(&self) -> Option<usize> {
        if self.phase != Phase::Over {
            return None;
        }
        match self.score(0).cmp(&self.score(1)) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// The sounds since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Whether a side may change pitchers or send up a pinch hitter now:
    /// between batters, before the first pitch to the new one.
    pub fn can_substitute(&self) -> bool {
        self.phase == Phase::Windup && self.balls == 0 && self.strikes == 0
    }

    /// The pitchers `side` has not used yet (roster slots).
    pub fn relievers(&self, side: usize) -> Vec<usize> {
        (STARTER..ROSTER)
            .filter(|&s| !self.pitched[side][s - STARTER])
            .collect()
    }

    /// Bring pitcher `slot` in for `side`, if he has not pitched yet:
    /// a fresh arm with a pitch count of 0.
    pub fn bring_in(&mut self, side: usize, slot: usize) -> bool {
        if !self.relievers(side).contains(&slot) {
            return false;
        }
        self.pitcher[side] = slot;
        self.pitched[side][slot - STARTER] = true;
        self.pitches[side] = 0;
        if side == self.fielding() {
            self.field.set_skills(self.gloves(side));
        }
        self.sounds.push(Sound::Change);
        true
    }

    /// The bench players `side` has not sent up yet (roster slots).
    pub fn bench(&self, side: usize) -> Vec<usize> {
        (roster::LINEUP..STARTER)
            .filter(|&s| !self.bench_used[side][s - roster::LINEUP])
            .collect()
    }

    /// Send bench player `slot` up for the batter due: he takes that
    /// place in the order (and its position in the field) for the rest
    /// of the game.
    pub fn pinch_hit(&mut self, slot: usize) -> bool {
        let side = self.batting();
        if !self.bench(side).contains(&slot) {
            return false;
        }
        self.lineup[side][self.order[side] as usize] = slot;
        self.bench_used[side][slot - roster::LINEUP] = true;
        self.field.batter_speed = runner_speed(self.at_bat().speed());
        self.sounds.push(Sound::Change);
        true
    }

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_steps = 0;
    }

    /// Ready for a pitch: fielders in place, the bat set, the computer
    /// planning (and changing pitchers for a new batter if tired).
    fn begin_pitch(&mut self) {
        self.field.reset();
        let fielding = self.fielding();
        let new_batter = self.balls == 0 && self.strikes == 0;
        if !self.human_fields() {
            let tired = self.cpu.hook(self.fatigue(fielding));
            if let Some(&slot) = self.relievers(fielding).first()
                && new_batter
                && tired
            {
                self.bring_in(fielding, slot);
            }
        }
        self.field.set_skills(self.gloves(fielding));
        self.field.batter_speed = runner_speed(self.at_bat().speed());
        self.in_field = false;
        self.pitch = None;
        self.batter = Batter::default();
        self.aim = pitch::BAT_HOME;
        self.steal = false;
        self.foul_play = false;
        self.foul_dropped = false;
        self.set_phase(Phase::Windup);
        if !self.human_fields() {
            self.cpu.plan_pitch(self.balls, self.strikes);
        }
        if !self.human_bats() {
            let speed = self
                .field
                .runners
                .iter()
                .find(|r| r.from == 1)
                .map_or(1.0, |r| r.speed / RUN_SPEED);
            self.steal = self
                .cpu
                .steal(self.field.standing(1), self.field.standing(2), speed);
        }
    }

    /// One 1/60 s step with the human's `input`.
    pub fn step(&mut self, input: Input) -> Event {
        self.phase_steps += 1;
        match self.phase {
            Phase::Windup => self.windup(input),
            Phase::Flight => self.flight(input),
            Phase::Called { left } if left > 1 => {
                self.phase = Phase::Called { left: left - 1 };
                Event::Nothing
            }
            Phase::Called { .. } => self.after_call(),
            Phase::Play => self.play(input),
            Phase::Result { left } if left > 1 => {
                self.phase = Phase::Result { left: left - 1 };
                Event::Nothing
            }
            Phase::Result { .. } => self.after_result(),
            Phase::Over => Event::Nothing,
        }
    }

    /// Play the rest of the game with nobody at the controls (the
    /// computer runs both sides), at most [`SIM_STEPS`] steps; a game
    /// still going then is ended as it stands.
    pub fn play_out(&mut self) {
        self.humans = [false; 2];
        for _ in 0..SIM_STEPS {
            if self.phase == Phase::Over {
                return;
            }
            self.step(Input::default());
            self.sounds.clear();
        }
        self.finish();
    }

    /// Where a pitch aimed at `target` really goes: off by up to the
    /// arm's scatter (control, fatigue).
    fn scatter(&mut self, target: V2) -> V2 {
        let reach = self.arm().scatter() * self.rng.f32().sqrt();
        let angle = self.rng.f32() * std::f32::consts::TAU;
        target + V2::new(angle.cos(), angle.sin()) * reach
    }

    fn windup(&mut self, input: Input) -> Event {
        if self.human_bats() {
            self.batter.shift(input.stick);
            if input.b && (self.field.standing(1) || self.field.standing(2)) {
                self.steal = !self.steal;
            }
        }
        if self.human_fields() {
            if let Some(kind) = input.kind {
                self.kind = kind;
            }
            if input.b {
                self.kind = self.kind.next();
            }
            let aim = self.aim + input.stick.clamped(1.0) * pitch::AIM_SPEED;
            self.aim = V2::new(
                aim.x.clamp(-pitch::AIM_X, pitch::AIM_X),
                aim.y.clamp(pitch::AIM_LOW, pitch::AIM_HIGH),
            );
            if input.a {
                let target = self.scatter(self.aim);
                self.release(self.kind, target);
            }
        } else if let Some(plan) = self.cpu.pitch
            && self.phase_steps >= plan.wait
        {
            self.kind = plan.kind;
            let target = self.scatter(plan.target);
            self.release(plan.kind, target);
            self.steer = plan.steer;
        }
        Event::Nothing
    }

    /// The pitch leaves the hand, exactly at `target`: stealing runners
    /// go, and it counts on the pitcher's arm.
    pub fn release(&mut self, kind: PitchKind, target: V2) {
        let pitch = Pitch::thrown_by(kind, target, self.arm());
        self.pitches[self.fielding()] += 1;
        self.pitch = Some(pitch);
        self.steer = V2::ZERO;
        self.sounds.push(Sound::Pitch);
        if !self.human_bats() {
            self.cpu.plan_swing(&pitch, self.strikes);
        }
        if self.steal {
            self.field.start_steal();
        }
        self.set_phase(Phase::Flight);
    }

    fn flight(&mut self, input: Input) -> Event {
        let Some(mut pitch) = self.pitch else {
            return Event::Nothing;
        };
        let steer = if self.human_fields() {
            input.stick
        } else {
            self.steer
        };
        if self.human_bats() {
            self.batter.shift(input.stick);
            if input.a {
                self.batter.swing();
            }
            if input.b && !self.field.someone_running() {
                self.steal = true;
            }
        } else {
            self.cpu.bat(&mut self.batter, pitch.steps + 1);
        }
        self.batter.step();
        let arrived = pitch.step(steer);
        self.pitch = Some(pitch);
        for event in self.field.move_runners() {
            self.field_event(event);
        }
        if arrived {
            return self.resolve_pitch(pitch);
        }
        Event::Nothing
    }

    /// The pitch reaches the plate: a hit, a foul (perhaps a pop-up to
    /// catch), a ball or a strike, and perhaps a wild pitch.
    fn resolve_pitch(&mut self, pitch: Pitch) -> Event {
        let at = pitch.pos;
        if let Some(timing) = self.batter.timing()
            && let Some(hit) = contact_by(timing, at, self.batter.at, self.bat_skill())
        {
            let ball = Ball::hit(hit.speed, hit.launch, hit.spray);
            self.play_runs = 0;
            self.play_outs = 0;
            if hit.foul {
                self.field.cancel_steal();
                if hit.launch < FLY_ANGLE {
                    return self.foul_ball();
                }
                self.sounds.push(Sound::Foul);
                self.foul_play = true;
                self.field.start_foul(ball);
                self.in_field = true;
                self.set_phase(Phase::Play);
                return Event::Nothing;
            }
            self.sounds.push(Sound::Crack);
            self.play_on_base = self.field.runners.len();
            self.field.start_play(ball, hit.launch >= FLY_ANGLE);
            self.in_field = true;
            self.batter_done = true;
            self.set_phase(Phase::Play);
            return Event::Nothing;
        }
        self.sounds.push(Sound::Glove);
        let call = if self.batter.swing.is_some() || in_zone(at) {
            self.strikes += 1;
            if self.strikes >= STRIKES {
                self.outs += 1;
                self.batter_done = true;
                self.tally[self.fielding()].strikeouts += 1;
                self.sounds.push(Sound::Out);
                self.sounds.push(Sound::BigPlay);
                Call::StrikeOut
            } else {
                self.sounds.push(Sound::Strike);
                Call::Strike
            }
        } else {
            self.balls += 1;
            self.sounds.push(Sound::Ball);
            if self.balls >= BALLS {
                self.field.cancel_steal();
                self.walk();
                self.batter_done = true;
                Call::Walk
            } else {
                Call::Ball
            }
        };
        if self.field.someone_running() && self.outs < OUTS {
            self.play_runs = 0;
            self.play_outs = 0;
            self.field.start_steal_play();
            self.in_field = true;
            self.call = Some(call);
            self.set_phase(Phase::Play);
            return Event::Call(call);
        }
        self.field.cancel_steal();
        if !self.batter_done
            && !self.field.runners.is_empty()
            && let Some(loose) = self.roll_loose_pitch()
        {
            return self.loose_ball(loose);
        }
        self.show_call(call)
    }

    /// A foul ball: a strike unless it would be the third.
    fn foul_ball(&mut self) -> Event {
        self.sounds.push(Sound::Foul);
        if self.strikes < STRIKES - 1 {
            self.strikes += 1;
        }
        self.show_call(Call::Foul)
    }

    /// By lot: does this pitch get away (a wild pitch or passed ball)?
    fn roll_loose_pitch(&mut self) -> Option<Call> {
        if self.wild_odds <= 0.0 {
            return None;
        }
        let catcher = self.gloves(self.fielding())[CATCHER];
        let roll = self.rng.f32() / self.wild_odds;
        loose_pitch(self.arm().control, catcher, roll)
    }

    /// A wild pitch or passed ball (`call`): every runner moves up a
    /// base, the one on third scoring.
    pub fn loose_ball(&mut self, call: Call) -> Event {
        self.sounds.push(Sound::Wild);
        self.play_runs = 0;
        let mut scored = 0;
        for r in &mut self.field.runners {
            if r.from >= 3 {
                scored += 1;
            }
            *r = Runner::on_at(r.from + 1, r.speed);
        }
        self.field.runners.retain(|r| r.from < 4);
        for _ in 0..scored {
            self.score_run();
        }
        self.show_call(call)
    }

    fn show_call(&mut self, call: Call) -> Event {
        self.call = Some(call);
        let steps = if call.big() {
            BIG_PLAY_STEPS
        } else {
            CALL_STEPS
        };
        self.set_phase(Phase::Called { left: steps });
        Event::Call(call)
    }

    /// Ball four: the batter takes first, and each runner pushed by the
    /// one behind moves up a base.
    pub fn walk(&mut self) {
        let on = |b: u8| self.field.standing(b);
        let (first, second, third) = (on(1), on(2), on(3));
        let mut moves = Vec::new();
        if first && second && third {
            moves.push(3);
        }
        if first && second {
            moves.push(2);
        }
        if first {
            moves.push(1);
        }
        for b in moves {
            if let Some(r) = self.field.runners.iter_mut().find(|r| r.from == b) {
                *r = Runner::on_at(b + 1, r.speed);
            }
        }
        let scored = self.field.runners.iter().filter(|r| r.from >= 4).count();
        self.field.runners.retain(|r| r.from < 4);
        for _ in 0..scored {
            self.score_run();
        }
        let speed = self.field.batter_speed;
        self.field.runners.push(Runner::on_at(1, speed));
    }

    fn score_run(&mut self) {
        let side = self.batting();
        if let Some(inning) = self.runs[side].last_mut() {
            *inning += 1;
        }
        self.play_runs += 1;
        self.sounds.push(Sound::Run);
    }

    fn field_event(&mut self, event: FieldEvent) {
        match event {
            FieldEvent::Run if self.outs < OUTS => self.score_run(),
            FieldEvent::Run => {}
            FieldEvent::Out { batter, forced } => {
                if self.outs >= OUTS {
                    return;
                }
                self.outs += 1;
                self.play_outs += 1;
                self.batter_done |= batter;
                self.sounds.push(Sound::Out);
                // No run scores on a play ending with a force out or the
                // batter put out before reaching first.
                if self.outs == OUTS && (forced || batter) {
                    let side = self.batting();
                    if let Some(inning) = self.runs[side].last_mut() {
                        *inning = inning.saturating_sub(self.play_runs);
                    }
                    self.play_runs = 0;
                }
            }
            FieldEvent::Caught { .. } => self.sounds.push(Sound::Glove),
            FieldEvent::Throw => self.sounds.push(Sound::Throw),
            FieldEvent::Fence => self.sounds.push(Sound::Fence),
            FieldEvent::Error => {
                self.tally[self.fielding()].errors += 1;
                self.sounds.push(Sound::Error);
            }
            FieldEvent::FoulDrop => self.foul_dropped = true,
            FieldEvent::Gone => {}
        }
    }

    fn play(&mut self, input: Input) -> Event {
        let human_fields = self.human_fields();
        let control = field::Control {
            cpu_fields: !human_fields,
            stick: if human_fields { input.stick } else { V2::ZERO },
            throw: human_fields && (input.a || input.b),
            go: self.human_bats() && input.b,
            back: self.human_bats() && input.a,
        };
        for event in self.field.step(control) {
            self.field_event(event);
        }
        if std::mem::take(&mut self.foul_dropped) {
            return self.foul_ball();
        }
        if self.field.holding == Holding::Gone {
            return self.home_run();
        }
        if self.outs >= OUTS || self.field.done() {
            self.field.live = false;
            let call = self.play_call();
            if matches!(call, Call::Single | Call::Double | Call::Triple) {
                self.hits[self.batting()] += 1;
            }
            match call {
                Call::DoublePlay | Call::TriplePlay => {
                    self.tally[self.fielding()].double_plays += 1;
                    self.sounds.push(Sound::BigPlay);
                }
                Call::Safe => self.sounds.push(Sound::Safe),
                _ => {}
            }
            self.call = Some(call);
            let steps = if call.big() {
                BIG_PLAY_STEPS
            } else {
                RESULT_STEPS
            };
            self.set_phase(Phase::Result { left: steps });
            return Event::Call(call);
        }
        Event::Nothing
    }

    /// What the play was: outs made, else how far the batter got (on
    /// an error, or by a hit).
    fn play_call(&self) -> Call {
        match self.play_outs {
            3.. => return Call::TriplePlay,
            2 => return Call::DoublePlay,
            1 if self.foul_play => return Call::FoulOut,
            _ => {}
        }
        let erred = self.field.errors > 0;
        let batter = self.field.runners.iter().find(|r| r.batter);
        match (self.play_outs, batter) {
            (0, Some(r)) if !r.running() && erred => Call::Error,
            (0, Some(r)) if !r.running() => match r.from {
                1 => Call::Single,
                2 => Call::Double,
                _ => Call::Triple,
            },
            (0, _) if self.call == Some(Call::StrikeOut) => Call::StrikeOut,
            (0, _) if erred => Call::Error,
            (0, _) => Call::Safe,
            _ => Call::Out,
        }
    }

    /// Over the fence: everyone on base and the batter score.
    fn home_run(&mut self) -> Event {
        let on_base = self.field.runners.iter().filter(|r| !r.batter).count();
        let scoring = self.field.runners.len();
        self.field.runners.clear();
        for _ in 0..scoring {
            self.score_run();
        }
        self.hits[self.batting()] += 1;
        self.tally[self.batting()].home_runs += 1;
        self.sounds.push(Sound::HomeRun);
        let call = if on_base == 3 && self.play_on_base == 3 {
            Call::GrandSlam
        } else {
            Call::HomeRun
        };
        self.call = Some(call);
        self.set_phase(Phase::Result {
            left: HOME_RUN_STEPS,
        });
        Event::Call(call)
    }

    fn after_call(&mut self) -> Event {
        self.call = None;
        self.next_turn()
    }

    fn after_result(&mut self) -> Event {
        self.call = None;
        self.next_turn()
    }

    /// After a call or a play: the next batter if this one is done, the
    /// next half inning on three outs, or the end of the game.
    fn next_turn(&mut self) -> Event {
        if std::mem::take(&mut self.batter_done) {
            let side = self.batting();
            self.order[side] = (self.order[side] + 1) % LINEUP;
            self.balls = 0;
            self.strikes = 0;
        }
        if self.walk_off() {
            return self.finish();
        }
        if self.outs >= OUTS {
            return self.end_half();
        }
        self.begin_pitch();
        Event::Nothing
    }

    /// The home team took the lead in its last turn at bat.
    fn walk_off(&self) -> bool {
        self.half == 1 && self.inning >= self.innings && self.score(1) > self.score(0)
    }

    fn end_half(&mut self) -> Event {
        self.outs = 0;
        self.balls = 0;
        self.strikes = 0;
        self.field.runners.clear();
        if self.half == 0 {
            if self.inning >= self.innings && self.score(1) > self.score(0) {
                return self.finish();
            }
            self.half = 1;
        } else {
            if self.inning >= max_innings(self.innings)
                || self.inning >= self.innings && self.score(0) != self.score(1)
            {
                return self.finish();
            }
            self.inning += 1;
            self.half = 0;
        }
        self.runs[self.half].push(0);
        self.begin_pitch();
        Event::HalfInning
    }

    fn finish(&mut self) -> Event {
        self.field.live = false;
        self.set_phase(Phase::Over);
        Event::Over
    }
}

#[cfg(test)]
mod tests;
