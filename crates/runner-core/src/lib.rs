//! Runner rules with no engine code: a small runner that keeps running
//! right while the world scrolls, a little faster the further it gets. It
//! jumps over ground blocks and across gaps (holding the jump goes higher,
//! up to a cap) and ducks under low flyers (ducking in the air drops
//! faster). Touching a block or a flyer, or falling into a gap, ends the
//! run. The score is the distance in metres plus the gems picked up.
//!
//! All speeds are per 1/60 s step; positions are world pixels, `x` growing
//! to the right from the start, `y` growing downwards with the ground's
//! top at [`GROUND_Y`]. The field on screen shows [`WIDTH`] px of the
//! world, the runner [`VIEW_BEHIND`] px from its left edge.
//!
//! The speed depends only on the distance ([`speed_at`]), so the course,
//! made ahead from a seed ([`Course`]), knows how fast the runner will be
//! at each obstacle and spaces and sizes them so every one can be
//! cleared: a full jump flies over the widest gap and the tallest block
//! at any speed, and there is always room for a full jump and a landing
//! between two obstacles (see the tests).

/// The field on screen.
pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 200.0;
/// The top of the ground.
pub const GROUND_Y: f32 = 168.0;
/// The runner's left edge is this far from the field's left edge.
pub const VIEW_BEHIND: f32 = 56.0;

/// The runner's box: 12 px wide, 18 px tall standing, 10 px ducking.
pub const RUNNER_W: f32 = 12.0;
pub const STAND_H: f32 = 18.0;
pub const DUCK_H: f32 = 10.0;
/// Hit boxes of the runner are this much smaller on every side than
/// drawn, so a graze by a pixel does not end a run.
pub const HIT_INSET: f32 = 1.0;

/// Pull per step squared. A tapped jump rises 30 px and is back down in
/// 23 steps (0.4 s).
pub const GRAVITY: f32 = 0.45;
/// Upward speed when a jump starts.
pub const JUMP_SPEED: f32 = 5.4;
/// Taken off the pull while the jump is held and the runner rises, for
/// at most [`HOLD_STEPS`] steps: a full hold rises to 65 px and stays up
/// 37 steps (0.62 s).
pub const HOLD_BOOST: f32 = 0.27;
pub const HOLD_STEPS: u32 = 14;
/// Added to the pull while duck is held in the air: a dive.
pub const DIVE_GRAVITY: f32 = 0.9;
/// Fastest fall, px per step: under a flyer's height plus a ducking
/// runner's, so no flyer is skipped between two steps.
pub const MAX_FALL: f32 = 9.0;
/// A jump pressed this many steps before landing still happens, on the
/// landing.
pub const JUMP_BUFFER: u32 = 6;

/// Speed at the start, px per step (180 px/s).
pub const START_SPEED: f32 = 3.0;
/// Top speed (360 px/s): under a block's width plus the runner's, so
/// nothing is passed through between two steps.
pub const MAX_SPEED: f32 = 6.0;
/// Speed gained per px run: the top speed comes at 36 000 px (3000 m),
/// about 2.3 minutes in.
pub const SPEED_RAMP: f32 = (MAX_SPEED - START_SPEED) / RAMP_DISTANCE;
/// Where the speed, the spacing and the gaps stop getting harder.
pub const RAMP_DISTANCE: f32 = 36_000.0;
const _: () = assert!(MAX_SPEED < BLOCKS[0].0 + RUNNER_W - 2.0 * HIT_INSET);
const _: () = assert!(MAX_FALL < FLYER_H + DUCK_H - 2.0 * HIT_INSET);

/// Metres for the score: 15 m/s at the start, 30 at the top.
pub const PX_PER_METRE: f32 = 12.0;
/// A tick sounds every this many metres.
pub const TICK_METRES: u32 = 100;
/// Points per gem (worth that many metres).
pub const GEM_POINTS: u32 = 10;
/// A gem's box, centred on its position.
pub const GEM_SIZE: f32 = 8.0;
/// Steps the crash shows before the run is over.
pub const DOWN_STEPS: u32 = 60;

/// Ground blocks, `(width, height)`: two low ones (the only ones early
/// on), a taller one and a tall thin one that needs a held jump.
pub const BLOCKS: [(f32, f32); 4] = [(12.0, 14.0), (26.0, 14.0), (16.0, 22.0), (14.0, 30.0)];
/// A flyer's size and how high its bottom is over the ground: a standing
/// runner (18) hits it, a ducking one (10) passes 3 px under.
pub const FLYER_W: f32 = 16.0;
pub const FLYER_H: f32 = 9.0;
pub const FLYER_BOTTOM: f32 = 13.0;

/// The first pattern starts here, a couple of seconds in.
pub const FIRST_X: f32 = 480.0;
/// Before this only the low blocks and short gaps come, no flyers.
pub const EASY_UNTIL: f32 = 1800.0;
/// Steps of running from the end of one pattern to the next: at least a
/// full jump's airtime plus [`LAND_STEPS`].
pub const MIN_SPACING_STEPS: f32 = 48.0;
/// Steps to find one's feet after a landing before the next jump.
pub const LAND_STEPS: f32 = 8.0;
/// The most steps between patterns, at the start and from
/// [`RAMP_DISTANCE`] on.
pub const MAX_SPACING_START: f32 = 110.0;
pub const MAX_SPACING_END: f32 = 64.0;
/// A gap is as wide as the runner goes in this many steps: 9 to 12 early,
/// up to 16 at first and 26 from [`RAMP_DISTANCE`] on. A tapped jump
/// flies 23 steps, a full one 37.
pub const MIN_GAP_FLIGHT: f32 = 9.0;
pub const EASY_GAP_FLIGHT: f32 = 12.0;
pub const MAX_GAP_FLIGHT_START: f32 = 16.0;
pub const MAX_GAP_FLIGHT_END: f32 = 26.0;
/// The course is made this far past the right edge of the field.
const AHEAD: f32 = 120.0;
/// Things this far behind the left edge of the field are dropped.
const BEHIND: f32 = 40.0;

/// The speed, px per step, with the runner at `x`.
pub fn speed_at(x: f32) -> f32 {
    (START_SPEED + x.max(0.0) * SPEED_RAMP).min(MAX_SPEED)
}

/// How far along the ramp `x` is, 0 to 1.
pub fn difficulty(x: f32) -> f32 {
    (x / RAMP_DISTANCE).clamp(0.0, 1.0)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// An axis-aligned box: left, top, right, bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Bounds {
    pub fn overlaps(&self, other: &Bounds) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// On the ground, to jump over.
    Block,
    /// No ground, to jump across.
    Gap,
    /// Low in the air, to duck under.
    Flyer,
}

/// Something in the way, from `x` to `x + w` in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: Kind,
    pub x: f32,
    pub w: f32,
    /// A block's or a flyer's height (0 for a gap).
    pub h: f32,
}

impl Obstacle {
    pub fn end(&self) -> f32 {
        self.x + self.w
    }

    /// What touching ends the run; a gap has none (it is fallen into).
    pub fn bounds(&self) -> Option<Bounds> {
        let bottom = match self.kind {
            Kind::Block => GROUND_Y,
            Kind::Flyer => GROUND_Y - FLYER_BOTTOM,
            Kind::Gap => return None,
        };
        Some(Bounds {
            x0: self.x,
            y0: bottom - self.h,
            x1: self.end(),
            y1: bottom,
        })
    }
}

/// A gem, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gem {
    pub x: f32,
    pub y: f32,
}

impl Gem {
    pub fn bounds(&self) -> Bounds {
        let half = GEM_SIZE / 2.0;
        Bounds {
            x0: self.x - half,
            y0: self.y - half,
            x1: self.x + half,
            y1: self.y + half,
        }
    }
}

/// The world ahead, made from a seed as the runner gets there: the same
/// seed always makes the same course.
#[derive(Clone, Debug)]
pub struct Course {
    pub obstacles: Vec<Obstacle>,
    pub gems: Vec<Gem>,
    rng: fastrand::Rng,
    /// Where the next pattern starts.
    next_x: f32,
}

impl Course {
    pub fn new(seed: u64) -> Self {
        Self {
            obstacles: Vec::new(),
            gems: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
            next_x: FIRST_X,
        }
    }

    /// Make patterns until the course reaches `x`.
    pub fn extend_to(&mut self, x: f32) {
        while self.next_x < x {
            self.place();
        }
    }

    /// Drop what ends before `x`.
    pub fn prune(&mut self, x: f32) {
        self.obstacles.retain(|o| o.end() >= x);
        self.gems.retain(|g| g.x >= x);
    }

    /// Whether ground is under any part of `x0..x1`: only a span wholly
    /// over a gap has none.
    pub fn ground_under(&self, x0: f32, x1: f32) -> bool {
        !self
            .obstacles
            .iter()
            .any(|o| o.kind == Kind::Gap && o.x <= x0 && x1 <= o.end())
    }

    /// One pattern at `next_x` (a block, a gap or a flyer, maybe with
    /// gems), then the run-up to the next.
    fn place(&mut self) {
        let x = self.next_x;
        let speed = speed_at(x);
        let hard = difficulty(x);
        let easy = x < EASY_UNTIL;
        let roll = self.rng.f32();
        let obstacle = if easy || roll < 0.45 {
            let kinds = if easy { &BLOCKS[..2] } else { &BLOCKS[..] };
            let (w, h) = kinds[self.rng.usize(..kinds.len())];
            Obstacle {
                kind: Kind::Block,
                x,
                w,
                h,
            }
        } else if roll < 0.75 {
            let longest = lerp(MAX_GAP_FLIGHT_START, MAX_GAP_FLIGHT_END, hard);
            let flight = lerp(MIN_GAP_FLIGHT, longest, self.rng.f32());
            Obstacle {
                kind: Kind::Gap,
                x,
                w: (speed * flight).round(),
                h: 0.0,
            }
        } else {
            Obstacle {
                kind: Kind::Flyer,
                x,
                w: FLYER_W,
                h: FLYER_H,
            }
        };
        // Early on, every other pattern is a short gap.
        let obstacle = if easy && self.rng.bool() {
            let flight = lerp(MIN_GAP_FLIGHT, EASY_GAP_FLIGHT, self.rng.f32());
            Obstacle {
                kind: Kind::Gap,
                x,
                w: (speed * flight).round(),
                h: 0.0,
            }
        } else {
            obstacle
        };
        self.obstacles.push(obstacle);
        if self.rng.bool() {
            self.gems_over(obstacle);
        }

        let most = lerp(MAX_SPACING_START, MAX_SPACING_END, hard);
        let run_up = speed_at(obstacle.end()) * lerp(MIN_SPACING_STEPS, most, self.rng.f32());
        // Sometimes a row of gems on the ground halfway along.
        if self.rng.f32() < 0.3 {
            let middle = obstacle.end() + run_up / 2.0;
            for i in -1..=1 {
                self.gems.push(Gem {
                    x: middle + i as f32 * 16.0,
                    y: GROUND_Y - 6.0,
                });
            }
        }
        self.next_x = obstacle.end() + run_up;
    }

    /// Gems for clearing `obstacle`: an arc over a block or a gap, a pair
    /// low under a flyer (picked up ducking).
    fn gems_over(&mut self, obstacle: Obstacle) {
        let middle = obstacle.x + obstacle.w / 2.0;
        match obstacle.kind {
            Kind::Block | Kind::Gap => {
                let top = GROUND_Y - obstacle.h - 22.0;
                for (dx, dy) in [(-16.0, 8.0), (0.0, 0.0), (16.0, 8.0)] {
                    self.gems.push(Gem {
                        x: middle + dx,
                        y: top + dy,
                    });
                }
            }
            Kind::Flyer => {
                for dx in [-5.0, 5.0] {
                    self.gems.push(Gem {
                        x: middle + dx,
                        y: GROUND_Y - 5.0,
                    });
                }
            }
        }
    }
}

/// What is held down this step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub jump: bool,
    pub duck: bool,
}

/// The runner: its left edge `x` and feet `y` in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Runner {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub on_ground: bool,
    pub ducking: bool,
    /// Boosted steps left in this jump.
    hold: u32,
    /// Steps a pressed jump waits for the ground.
    buffer: u32,
}

impl Runner {
    fn new() -> Self {
        Self {
            x: 0.0,
            y: GROUND_Y,
            vy: 0.0,
            on_ground: true,
            ducking: false,
            hold: 0,
            buffer: 0,
        }
    }

    pub fn height(&self) -> f32 {
        if self.ducking { DUCK_H } else { STAND_H }
    }

    /// The box that hits things, [`HIT_INSET`] inside the drawn one.
    pub fn bounds(&self) -> Bounds {
        Bounds {
            x0: self.x + HIT_INSET,
            y0: self.y - self.height() + HIT_INSET,
            x1: self.x + RUNNER_W - HIT_INSET,
            y1: self.y - HIT_INSET,
        }
    }

    fn take_off(&mut self) {
        self.on_ground = false;
        self.vy = -JUMP_SPEED;
        self.hold = HOLD_STEPS;
        self.buffer = 0;
    }

    /// One step in the air: lighter while the jump is held on the way up
    /// (letting go ends that for this jump), heavier while ducking.
    fn fly(&mut self, controls: Controls) {
        let mut pull = GRAVITY;
        if controls.jump && !controls.duck && self.hold > 0 && self.vy < 0.0 {
            pull -= HOLD_BOOST;
            self.hold -= 1;
        } else {
            self.hold = 0;
        }
        if controls.duck {
            pull += DIVE_GRAVITY;
        }
        self.vy = (self.vy + pull).min(MAX_FALL);
        self.y += self.vy;
    }
}

/// The feet's height over the ground after each step of a jump on flat
/// ground, the jump held for `held` steps, until it lands (the last entry
/// is the first at or under the ground, as 0). Its length is the airtime.
pub fn jump_path(held: u32) -> Vec<f32> {
    let mut runner = Runner::new();
    runner.take_off();
    let mut path = Vec::new();
    for step in 0.. {
        let controls = Controls {
            jump: step < held,
            duck: false,
        };
        runner.fly(controls);
        if runner.y >= GROUND_Y {
            path.push(0.0);
            break;
        }
        path.push(GROUND_Y - runner.y);
    }
    path
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Ran or jumped into a block or a flyer.
    Hit,
    /// Fell into a gap.
    Fell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Running,
    /// Crashed; steps left before the run is over.
    Down(u32, Cause),
    Over,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    Crashed(Cause),
    /// The crash has been shown; the run is over.
    Over,
}

/// Things worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Jump,
    /// Back on the ground after a jump.
    Land,
    /// Duck went down.
    Duck,
    Gem,
    /// Another [`TICK_METRES`] metres.
    Tick,
    Hit,
    Fall,
}

/// One run: the runner, the course and the score.
#[derive(Clone, Debug)]
pub struct Run {
    pub seed: u64,
    pub runner: Runner,
    pub course: Course,
    pub gems: u32,
    pub state: State,
    /// Steps since the run began.
    pub steps: u64,
    sounds: Vec<Sound>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        let mut run = Self {
            seed,
            runner: Runner::new(),
            course: Course::new(seed),
            gems: 0,
            state: State::Running,
            steps: 0,
            sounds: Vec::new(),
        };
        run.course.extend_to(run.view_left() + WIDTH + AHEAD);
        run
    }

    /// The world `x` at the field's left edge.
    pub fn view_left(&self) -> f32 {
        self.runner.x - VIEW_BEHIND
    }

    pub fn speed(&self) -> f32 {
        speed_at(self.runner.x)
    }

    pub fn metres(&self) -> u32 {
        (self.runner.x / PX_PER_METRE) as u32
    }

    pub fn score(&self) -> u32 {
        self.metres() + self.gems * GEM_POINTS
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// The jump went down: jump now if on the ground, or on landing if
    /// that comes within [`JUMP_BUFFER`] steps.
    pub fn press_jump(&mut self) {
        if self.state == State::Running {
            self.runner.buffer = JUMP_BUFFER;
        }
    }

    /// Whether ground is under the runner's feet.
    pub fn supported(&self) -> bool {
        let x = self.runner.x;
        self.course.ground_under(x, x + RUNNER_W)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, controls: Controls) -> Event {
        self.steps += 1;
        match self.state {
            State::Running => self.run(controls),
            State::Down(steps, cause) if steps > 1 => {
                self.state = State::Down(steps - 1, cause);
                if cause == Cause::Fell {
                    self.runner.fly(Controls::default());
                }
                Event::Nothing
            }
            State::Down(..) => {
                self.state = State::Over;
                Event::Over
            }
            State::Over => Event::Nothing,
        }
    }

    fn run(&mut self, controls: Controls) -> Event {
        let metres = self.metres();
        self.runner.x += self.speed();
        if self.metres() / TICK_METRES > metres / TICK_METRES {
            self.sounds.push(Sound::Tick);
        }
        let supported = self.supported();
        let runner = &mut self.runner;
        if controls.duck && !runner.ducking {
            self.sounds.push(Sound::Duck);
        }
        runner.ducking = controls.duck;
        if runner.on_ground && !supported {
            runner.on_ground = false;
        }
        if runner.on_ground && runner.buffer > 0 {
            runner.take_off();
            self.sounds.push(Sound::Jump);
        }
        runner.buffer = runner.buffer.saturating_sub(1);
        if !runner.on_ground {
            runner.fly(controls);
            if runner.y >= GROUND_Y && runner.vy >= 0.0 {
                if supported {
                    runner.y = GROUND_Y;
                    runner.vy = 0.0;
                    runner.on_ground = true;
                    self.sounds.push(Sound::Land);
                } else if runner.y > GROUND_Y {
                    return self.crash(Cause::Fell);
                }
            }
        }
        let body = self.runner.bounds();
        let hit = self
            .course
            .obstacles
            .iter()
            .filter_map(Obstacle::bounds)
            .any(|b| b.overlaps(&body));
        if hit {
            return self.crash(Cause::Hit);
        }
        self.pick_up_gems();
        let left = self.view_left();
        self.course.extend_to(left + WIDTH + AHEAD);
        self.course.prune(left - BEHIND);
        Event::Nothing
    }

    fn pick_up_gems(&mut self) {
        let runner = &self.runner;
        let body = Bounds {
            x0: runner.x,
            y0: runner.y - runner.height(),
            x1: runner.x + RUNNER_W,
            y1: runner.y,
        };
        let before = self.course.gems.len();
        self.course.gems.retain(|g| !g.bounds().overlaps(&body));
        let taken = (before - self.course.gems.len()) as u32;
        if taken > 0 {
            self.gems += taken;
            self.sounds.push(Sound::Gem);
        }
    }

    fn crash(&mut self, cause: Cause) -> Event {
        self.state = State::Down(DOWN_STEPS, cause);
        self.runner.ducking = false;
        self.sounds.push(match cause {
            Cause::Hit => Sound::Hit,
            Cause::Fell => Sound::Fall,
        });
        Event::Crashed(cause)
    }
}

/// What a player who only looks ahead does this step (the attract demo's
/// pilot, and the tests' proof that every course can be cleared).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pilot {
    /// What to hold.
    pub controls: Controls,
    /// Press jump now ([`Run::press_jump`]).
    pub press: bool,
}

/// Steps from take-off to the highest point of a full jump.
pub fn full_apex_steps() -> usize {
    let path = jump_path(HOLD_STEPS);
    let top = path.iter().copied().fold(0.0, f32::max);
    path.iter().position(|&h| h == top).map_or(0, |i| i + 1)
}

/// The pilot for `run`, given [`full_apex_steps`]: duck when a flyer is
/// near, and jump with a full hold when the next block or gap is half a
/// jump away. Pure: the run is not changed.
pub fn autopilot(run: &Run, apex_steps: f32) -> Pilot {
    const HOLD: Controls = Controls {
        jump: true,
        duck: false,
    };
    let runner = run.runner;
    let next = run.course.obstacles.iter().find(|o| o.end() > runner.x);
    let Some(next) = next else {
        return Pilot {
            controls: HOLD,
            press: false,
        };
    };
    let ahead = next.x + next.w / 2.0 - (runner.x + RUNNER_W / 2.0);
    match next.kind {
        Kind::Flyer => Pilot {
            controls: Controls {
                jump: false,
                duck: next.x - (runner.x + RUNNER_W) < run.speed() * 30.0,
            },
            press: false,
        },
        _ => Pilot {
            controls: HOLD,
            press: runner.on_ground && ahead <= run.speed() * apex_steps,
        },
    }
}

#[cfg(test)]
mod tests;
