//! Snake screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the clock on (the snake moves a
//! cell every [`step_ms`]); key presses, taps and swipes act through
//! [`Game::handle`]; frames come out on a [`Canvas`] ([`Game::draw`]).

use pixelfont::Rect;
use sandbox_ui::attract::{Attract, Event as Demo};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{SOUND, sound_button};
use sandbox_ui::{BLACK, Canvas, InputKind, PointerId};
use snake_core::{
    COLUMNS, Cell, Direction, FASTEST_STEP_MS, ROWS, Snake, Status, autopilot, step_ms,
};
use std::collections::VecDeque;
use touch::{Button, SWIPE_DISTANCE, Swipe, TapGuard, button_at, swipe};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "snake.best";
/// A 1/60 s step in microseconds, the clock the snake's moves are owed in.
const STEP_US: u64 = 1_000_000 / 60;
/// A 1/60 s step in ms, for the tap guard's clock.
const STEP_MS: u64 = 1_000 / 60;
/// The game over screen ignores input this many steps (0.6 s), so a
/// late swipe does not start the next game straight away.
pub const RESTART_STEPS: u64 = 36;
/// The crash: the board freezes this many steps, then shakes this far
/// for this long (reduced motion keeps the freeze, drops the shake).
pub const CRASH_STOP: u32 = 8;
pub const CRASH_SHAKE: (i32, u32) = (2, 12);
/// After the freeze the snake turns to stone from head to tail over
/// this many steps, then the game over box opens.
pub const STONE_STEPS: u64 = 36;
/// The head looks pleased this many steps after a meal.
pub const PLEASED_STEPS: u64 = 20;
/// Every this many meals the clear jingle cheers.
pub const CLEAR_MEALS: u32 = 10;
/// Banners ("NEW BEST") show this many steps.
pub const BANNER_STEPS: u64 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Space,
    Pause,
    /// M: sound on or off.
    Sound,
    /// R: reduced motion on or off (also in the pause box).
    Motion,
    Escape,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    Press { id: PointerId, pos: (i32, i32) },
    Move { id: PointerId, pos: (i32, i32) },
    Release { id: PointerId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new best score: save `Game::best`.
    Save,
    /// The reduced-motion setting changed: save `Game::motion`.
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    pub cell: i32,
    /// Top-left of the board.
    pub board: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: [Rect; 2],
    /// Sound, pause and, in portrait, the thumb pad's four arrows.
    pub buttons: Vec<Button>,
    /// Where the scale-2 help lines start, if the layout has room.
    pub help_pos: Option<(i32, i32)>,
}

impl Layout {
    pub fn board_rect(&self) -> Rect {
        Rect::new(
            self.board.0,
            self.board.1,
            COLUMNS * self.cell,
            ROWS * self.cell,
        )
    }

    /// The box drawn round the board.
    pub fn frame(&self) -> Rect {
        let board = self.board_rect();
        Rect::new(board.x - 4, board.y - 4, board.w + 8, board.h + 8)
    }

    pub fn cell_rect(&self, (x, y): Cell) -> Rect {
        Rect::new(
            self.board.0 + x * self.cell,
            self.board.1 + y * self.cell,
            self.cell,
            self.cell,
        )
    }

    /// The pause box, its reduced-motion button and its END GAME button.
    pub fn pause_box(&self) -> (Rect, Rect, Rect) {
        let board = self.board_rect();
        let rect = Rect::new(board.x + 16, board.y + 64, board.w - 32, 186);
        let motion = Rect::new(rect.x + 16, rect.y + 76, rect.w - 32, 44);
        let end = Rect::new(rect.x + 16, rect.y + 128, rect.w - 32, 44);
        (rect, motion, end)
    }
}

/// Wide screens: the board on the left; the logo, the scores, the help
/// and the sound and pause buttons beside it. Swipes and keys turn.
pub fn landscape() -> Layout {
    Layout {
        size: (480, 360),
        cell: 16,
        board: (16, 20),
        title_pos: Some((412, 30)),
        stat_boxes: [Rect::new(356, 52, 112, 44), Rect::new(356, 104, 112, 44)],
        buttons: vec![
            sound_button(Rect::new(356, 300, 44, 44)),
            Button::new("pause", "II", Rect::new(404, 300, 64, 44)),
        ],
        help_pos: Some((358, 162)),
    }
}

/// Upright phones: the scores, sound and pause on top, the board, and a
/// thumb pad of four arrows under it.
pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        cell: 17,
        board: (10, 62),
        title_pos: None,
        stat_boxes: [Rect::new(6, 8, 124, 44), Rect::new(134, 8, 124, 44)],
        buttons: vec![
            sound_button(Rect::new(262, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(310, 8, 44, 44)),
            Button::new("up", "", Rect::new(120, 414, 120, 68)),
            Button::new("left", "", Rect::new(6, 488, 150, 72)),
            Button::new("right", "", Rect::new(204, 488, 150, 72)),
            Button::new("down", "", Rect::new(120, 566, 120, 68)),
        ],
        help_pos: None,
    }
}

fn direction(swipe: Swipe) -> Direction {
    match swipe {
        Swipe::Up => Direction::Up,
        Swipe::Down => Direction::Down,
        Swipe::Left => Direction::Left,
        Swipe::Right => Direction::Right,
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub snake: Snake,
    pub best: u32,
    /// The finished game set a new best.
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    pub sound_on: bool,
    /// The input in use, for the prompts' words (`main` sets it).
    pub input: InputKind,
    /// The reduced-motion setting (`main` loads and saves it).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Juice: the crash's freeze, shake and flash.
    pub stop: HitStop,
    pub shake: Shake,
    pub flash: FlashGate,
    /// A message over the board until the given step.
    pub banner: Option<(&'static str, u64)>,
    rng: fastrand::Rng,
    /// Time owed to the snake's next moves, in microseconds.
    owed_us: u64,
    over_step: u64,
    /// Where each pressed pointer last turned the snake (swipes re-arm there).
    anchors: Vec<(PointerId, (i32, i32))>,
    /// Moves made, so each body segment keeps its band and each meal its
    /// place as it travels down the body.
    pub moves: u64,
    /// The move each meal was swallowed on, newest first: the bulge it
    /// makes is that many segments down the body.
    pub meals: VecDeque<u64>,
    /// The last fruit eaten: where, its kind and the step.
    pub eaten: Option<(Cell, usize, u64)>,
    /// The crash: the step it happened and the way the head was going.
    pub crash: Option<(u64, Direction)>,
    /// Whether this game has already played the new best sting.
    cheered: bool,
    /// Sounds and music jingles due, oldest first.
    sounds: Vec<&'static str>,
    jingles: Vec<Jingle>,
    /// Every step, paused ones too: the tap guard's clock.
    clock: u64,
    guard: TapGuard,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            snake: Snake::new(&mut rng),
            best,
            new_best: false,
            steps: 0,
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            banner: None,
            rng,
            owed_us: 0,
            over_step: 0,
            anchors: Vec::new(),
            moves: 0,
            meals: VecDeque::new(),
            eaten: None,
            crash: None,
            cheered: false,
            sounds: Vec::new(),
            jingles: Vec::new(),
            clock: 0,
            guard: TapGuard::default(),
        }
    }

    /// The tracks Snake's cues play: the kit's names, with a best jingle.
    pub fn cue_names() -> CueNames {
        CueNames {
            best: Some("best"),
            ..CueNames::default()
        }
    }

    /// The music the screen wants: the title loop on the ready screen and
    /// in the demo, the stage while the snake moves (the hurry once it
    /// is at its fastest), silence from the crash on (the game over
    /// jingle plays over it).
    pub fn cue(&self) -> Cue {
        match self.phase {
            _ if self.attract.playing() => Cue::Title,
            Phase::Ready => Cue::Title,
            Phase::Playing | Phase::Paused if self.crash.is_none() => {
                if step_ms(self.snake.score) <= FASTEST_STEP_MS {
                    Cue::Hurry
                } else {
                    Cue::Stage(1)
                }
            }
            Phase::Playing | Phase::Paused | Phase::Over => Cue::Silent,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    fn now_ms(&self) -> u64 {
        self.clock * STEP_MS
    }

    /// The sound `name`, unless a demo is playing (it is silent but for
    /// the title music).
    fn sound(&mut self, name: &'static str) {
        if !self.attract.playing() {
            self.sounds.push(name);
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self) -> Outcome {
        self.clock += 1;
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        self.shake.tick();
        match self.phase {
            Phase::Ready => {
                if let Demo::Start(seed) = self.attract.step(false) {
                    self.rng = fastrand::Rng::with_seed(seed);
                    self.restart();
                }
            }
            Phase::Playing => {
                if self.attract.playing() && self.attract.step(false) == Demo::End {
                    self.back_to_ready();
                    return Outcome::Continue;
                }
                if self.stop.tick() {
                    return Outcome::Continue;
                }
                if let Some((at, _)) = self.crash {
                    let done = at + u64::from(CRASH_STOP) + STONE_STEPS;
                    return if self.steps >= done {
                        self.finish()
                    } else {
                        Outcome::Continue
                    };
                }
                self.owed_us += STEP_US;
                loop {
                    let interval = step_ms(self.snake.score) * 1_000;
                    if self.owed_us < interval {
                        break;
                    }
                    self.owed_us -= interval;
                    self.move_snake();
                    match self.snake.status {
                        Status::Running => {}
                        Status::Dead => break,
                        Status::Won => return self.finish(),
                    }
                }
            }
            Phase::Paused | Phase::Over => {}
        }
        Outcome::Continue
    }

    /// One cell on: the demo steers first; a meal, a crash or nothing.
    fn move_snake(&mut self) {
        if self.attract.playing()
            && let Some(way) = autopilot(&self.snake)
        {
            self.snake.turn(way);
        }
        let ahead = self.snake.food;
        let ate = self.snake.step(&mut self.rng);
        self.moves += 1;
        if ate {
            self.ate(ahead.unwrap_or_default());
        } else if self.snake.status == Status::Dead {
            self.crashed();
        }
        let length = self.snake.body.len() as u64;
        let moves = self.moves;
        self.meals.retain(|&at| moves - at < length);
    }

    /// A meal: the fruit's juice and a +1 over it (drawn from
    /// [`Game::eaten`]), a gulp travelling down the
    /// body; the first meal past a saved best cheers, every
    /// [`CLEAR_MEALS`]th the clear jingle.
    fn ate(&mut self, cell: Cell) {
        let kind = (self.snake.score as usize + 2) % 3;
        self.eaten = Some((cell, kind, self.steps));
        self.meals.push_front(self.moves);
        let score = self.snake.score;
        let beat_best = !self.cheered && self.best > 0 && score > self.best;
        if self.attract.playing() {
            return;
        }
        if beat_best {
            self.cheered = true;
            self.sounds.push("best");
            self.jingles.push(Jingle::Best);
            self.banner = Some(("NEW BEST", self.steps + BANNER_STEPS));
        } else {
            self.sounds.push("eat");
            if score.is_multiple_of(CLEAR_MEALS) {
                self.jingles.push(Jingle::Clear);
            }
        }
    }

    /// Into a wall or the body: a freeze, a shake, a flash (gated, so
    /// never more than three a second) and the thump.
    fn crashed(&mut self) {
        self.crash = Some((self.steps, self.snake.heading));
        self.stop.hit(CRASH_STOP);
        self.shake.kick(CRASH_SHAKE);
        self.flash.try_flash(self.steps);
        self.sound("crash");
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let acts = matches!(event, Event::Key(_) | Event::Press { .. });
        // Any key or tap ends a demo, and is swallowed.
        if acts && self.attract.input() == Demo::Swallow {
            self.back_to_ready();
            return Outcome::Continue;
        }
        match event {
            Event::Key(key) => self.key(key),
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight || !self.guard.allows(self.now_ms()) {
                    return Outcome::Continue;
                }
                self.anchors.retain(|&(known, _)| known != id);
                if self.phase == Phase::Paused {
                    let (_, motion, end) = layout.pause_box();
                    if Button::new("motion", "", motion).contains(pos) {
                        return self.toggle_motion();
                    }
                    if Button::new("end", "", end).contains(pos) {
                        return self.finish();
                    }
                }
                if let Some(action) = button_at(&layout.buttons, pos) {
                    return self.action(action);
                }
                self.anchors.push((id, pos));
                self.go();
                Outcome::Continue
            }
            Event::Move { id, pos } => {
                let turn = self
                    .anchors
                    .iter_mut()
                    .find(|(known, _)| *known == id)
                    .and_then(|(_, anchor)| {
                        let found = swipe(*anchor, pos, SWIPE_DISTANCE);
                        if found.is_some() {
                            *anchor = pos;
                        }
                        found
                    });
                if let Some(turn) = turn {
                    self.steer(direction(turn));
                }
                Outcome::Continue
            }
            Event::Release { id } => {
                self.anchors.retain(|&(known, _)| known != id);
                Outcome::Continue
            }
        }
    }

    fn key(&mut self, key: Key) -> Outcome {
        match key {
            Key::Up => self.steer(Direction::Up),
            Key::Down => self.steer(Direction::Down),
            Key::Left => self.steer(Direction::Left),
            Key::Right => self.steer(Direction::Right),
            Key::Enter => self.go(),
            Key::Space | Key::Pause => return self.action("pause"),
            Key::Sound => return self.action(SOUND),
            Key::Motion => return self.toggle_motion(),
            Key::Escape => {
                if matches!(self.phase, Phase::Playing | Phase::Paused) {
                    return self.finish();
                }
                if !self.web {
                    return Outcome::Quit;
                }
            }
        }
        Outcome::Continue
    }

    fn action(&mut self, action: &str) -> Outcome {
        match action {
            "up" => self.steer(Direction::Up),
            "down" => self.steer(Direction::Down),
            "left" => self.steer(Direction::Left),
            "right" => self.steer(Direction::Right),
            "pause" => match self.phase {
                Phase::Playing if self.crash.is_none() => {
                    self.phase = Phase::Paused;
                    self.sound("pause");
                }
                Phase::Playing => {}
                _ => self.go(),
            },
            SOUND => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sound("eat");
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// R or the pause box's button: reduced motion on or off.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::Motion
    }

    /// Start, continue or restart, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => {
                self.phase = Phase::Playing;
                self.sound("resume");
            }
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.restart();
                self.begin();
            }
            Phase::Playing | Phase::Over => {}
        }
    }

    /// The game starts: from the ready screen or again after a game over.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.sound("start");
        self.jingles.push(Jingle::Start);
    }

    /// Turn while playing (with a tick when the turn is taken); a turn
    /// on the ready screen also starts.
    fn steer(&mut self, direction: Direction) {
        match self.phase {
            Phase::Ready => {
                self.begin();
                self.snake.turn(direction);
            }
            Phase::Playing if self.crash.is_none() => {
                let before = self.snake.next_heading();
                self.snake.turn(direction);
                if self.snake.next_heading() != before {
                    self.sound("turn");
                }
            }
            Phase::Playing | Phase::Paused | Phase::Over => {}
        }
    }

    /// A new snake, playing (the demo's too).
    fn restart(&mut self) {
        self.snake = Snake::new(&mut self.rng);
        self.phase = Phase::Playing;
        self.owed_us = 0;
        self.new_best = false;
        self.cheered = false;
        self.eaten = None;
        self.crash = None;
        self.meals.clear();
        self.banner = None;
    }

    /// Back to the ready screen with a new snake, after a demo. A tap in
    /// the next moment is dropped, so the tap that ended the demo does
    /// not start a game.
    fn back_to_ready(&mut self) {
        self.attract.over();
        self.rng = fastrand::Rng::with_seed(self.rng.u64(..));
        self.restart();
        self.phase = Phase::Ready;
        self.guard.changed(self.now_ms());
    }

    fn finish(&mut self) -> Outcome {
        if self.attract.playing() {
            self.back_to_ready();
            return Outcome::Continue;
        }
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.owed_us = 0;
        self.banner = None;
        self.guard.changed(self.now_ms());
        self.sounds.push("over");
        self.jingles.push(Jingle::Over);
        if self.snake.score > self.best {
            self.best = self.snake.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
