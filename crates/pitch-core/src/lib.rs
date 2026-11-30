//! Pitch rules with no engine code: an arcade baseball game between two
//! of the league's 15 original teams ([`teams`]), short enough for a
//! phone: [`INNINGS`] innings, extra innings on a tie up to
//! [`MAX_INNINGS`].
//!
//! Each pitch is a duel seen from behind the pitcher ([`pitch`]): the
//! pitcher picks a fastball, curve or change-up and a spot, then steers
//! the ball with aftertouch while it flies; the batter moves the bat's
//! sweet spot in the box and times the swing. Timing and where the ball
//! meets the bat give a grounder, a liner, a fly or a home run. A ball
//! in play goes to the field ([`field`]): the fielder nearest the ball
//! chases it, throws go to a base by direction, runners run on their
//! own (or when sent), and a ball beating a runner to his base, or a
//! tag, puts him out. Balls, strikes, outs, sides and innings are kept
//! here, with a line score. [`cpu`] manages the other team; [`season`]
//! is a short season with playoffs.
//!
//! All speeds are per 1/60 s step and lengths in feet.

pub mod cpu;
pub mod field;
pub mod pitch;
pub mod season;
pub mod teams;

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

use cpu::Manager;
use field::{Ball, FLY_ANGLE, Field, FieldEvent, Holding, Runner};
use pitch::{Batter, Pitch, PitchKind, contact, in_zone};

/// Innings in a game.
pub const INNINGS: u32 = 3;
/// A game still tied after this many innings ends tied.
pub const MAX_INNINGS: u32 = 9;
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
pub const LINEUP: u32 = 9;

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
/// up) and two buttons pressed this step, A (pitch, swing, throw) and B
/// (pitch type, run, throw). `kind` picks a pitch directly.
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
}

impl Call {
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
    /// The ball is in play (or a runner is stealing).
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
    /// Away (bats first) and home teams, indices into [`teams::TEAMS`].
    pub teams: [usize; 2],
    /// The side the human plays (0 away, 1 home), if any.
    pub human: Option<usize>,
    pub inning: u32,
    /// 0 the top (away bats), 1 the bottom.
    pub half: usize,
    pub outs: u32,
    pub balls: u32,
    pub strikes: u32,
    /// Runs per inning per side: the line score.
    pub runs: [Vec<u32>; 2],
    pub hits: [u32; 2],
    /// Each side's batter, 0 to 8.
    pub order: [u32; 2],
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
    /// The batter's turn is over (strikeout or walk) after a steal play.
    batter_done: bool,
    /// Runs and outs of the play in progress.
    play_runs: u32,
    play_outs: u32,
    /// Runners on base when the ball was hit.
    play_on_base: usize,
    sounds: Vec<Sound>,
}

impl Ballgame {
    /// A game between `away` and `home`, the human playing side `human`
    /// (or nobody: computer against computer).
    pub fn new(away: usize, home: usize, human: Option<usize>, seed: u64) -> Self {
        let mut game = Ballgame {
            teams: [away, home],
            human,
            inning: 1,
            half: 0,
            outs: 0,
            balls: 0,
            strikes: 0,
            runs: [vec![0], Vec::new()],
            hits: [0; 2],
            order: [0; 2],
            phase: Phase::Windup,
            call: None,
            kind: PitchKind::Fast,
            aim: pitch::BAT_HOME,
            pitch: None,
            batter: Batter::default(),
            field: Field::new(teams::TEAMS[home].turf),
            steal: false,
            steer: V2::ZERO,
            night: seed % 2 == 1,
            in_field: false,
            cpu: Manager::new(seed),
            phase_steps: 0,
            batter_done: false,
            play_runs: 0,
            play_outs: 0,
            play_on_base: 0,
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
        self.human == Some(self.batting())
    }

    pub fn human_fields(&self) -> bool {
        self.human == Some(self.fielding())
    }

    /// Runs so far for `side`.
    pub fn score(&self, side: usize) -> u32 {
        self.runs[side].iter().sum()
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

    fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_steps = 0;
    }

    /// Ready for a pitch: fielders in place, the bat set, the computer
    /// planning.
    fn begin_pitch(&mut self) {
        self.field.reset();
        self.in_field = false;
        self.pitch = None;
        self.batter = Batter::default();
        self.aim = pitch::BAT_HOME;
        self.steal = false;
        self.set_phase(Phase::Windup);
        if !self.human_fields() {
            self.cpu.plan_pitch(self.balls, self.strikes);
        }
        if !self.human_bats() {
            self.steal = self
                .cpu
                .steal(self.field.standing(1), self.field.standing(2));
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
                self.release(self.kind, self.aim);
            }
        } else if let Some(plan) = self.cpu.pitch
            && self.phase_steps >= plan.wait
        {
            self.kind = plan.kind;
            self.release(plan.kind, plan.target);
            self.steer = plan.steer;
        }
        Event::Nothing
    }

    /// The pitch leaves the hand: stealing runners go.
    pub fn release(&mut self, kind: PitchKind, target: V2) {
        let pitch = Pitch::thrown(kind, target);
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

    /// The pitch reaches the plate: a hit, a foul, a ball or a strike.
    fn resolve_pitch(&mut self, pitch: Pitch) -> Event {
        let at = pitch.pos;
        if let Some(timing) = self.batter.timing()
            && let Some(hit) = contact(timing, at, self.batter.at)
        {
            if hit.foul {
                self.sounds.push(Sound::Foul);
                if self.strikes < STRIKES - 1 {
                    self.strikes += 1;
                }
                self.field.cancel_steal();
                return self.show_call(Call::Foul);
            }
            self.sounds.push(Sound::Crack);
            self.play_runs = 0;
            self.play_outs = 0;
            self.play_on_base = self.field.runners.len();
            let ball = Ball::hit(hit.speed, hit.launch, hit.spray);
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
                *r = Runner::on(b + 1);
            }
        }
        let scored = self.field.runners.iter().filter(|r| r.from >= 4).count();
        self.field.runners.retain(|r| r.from < 4);
        for _ in 0..scored {
            self.score_run();
        }
        self.field.runners.push(Runner::on(1));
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
        };
        for event in self.field.step(control) {
            self.field_event(event);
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
                Call::DoublePlay | Call::TriplePlay => self.sounds.push(Sound::BigPlay),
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

    /// What the play was: outs made, else how far the batter got.
    fn play_call(&self) -> Call {
        match self.play_outs {
            3.. => return Call::TriplePlay,
            2 => return Call::DoublePlay,
            _ => {}
        }
        let batter = self.field.runners.iter().find(|r| r.batter);
        match (self.play_outs, batter) {
            (0, Some(r)) if !r.running() => match r.from {
                1 => Call::Single,
                2 => Call::Double,
                _ => Call::Triple,
            },
            (0, _) if self.call == Some(Call::StrikeOut) => Call::StrikeOut,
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
        self.half == 1 && self.inning >= INNINGS && self.score(1) > self.score(0)
    }

    fn end_half(&mut self) -> Event {
        self.outs = 0;
        self.balls = 0;
        self.strikes = 0;
        self.field.runners.clear();
        if self.half == 0 {
            if self.inning >= INNINGS && self.score(1) > self.score(0) {
                return self.finish();
            }
            self.half = 1;
        } else {
            if self.inning >= MAX_INNINGS
                || self.inning >= INNINGS && self.score(0) != self.score(1)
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
