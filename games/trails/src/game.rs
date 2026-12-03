//! Trails screens with no engine code: the mode menu, the rounds of a
//! match, pause and the match result. Each 1/60 s [`Game::step`] moves
//! the duel on with what is [`Held`]; key presses and fingers act
//! through [`Game::handle`]; frames come out on a [`Canvas`] through
//! [`Game::draw`].

use crate::fingers::{Fingers, board_way, owner};
use pixelfont::Rect;
use sandbox_ui::widgets::{SOUND, sound_button};
use sandbox_ui::{Canvas, PointerId};
use touch::{Button, Swipe, button_at};
use trails_core::{COLUMNS, Duel, Level, ROWS, Sound, Status};

/// Where the best streak is saved.
pub const STORAGE_KEY: &str = "trails.best";
/// Steps from a round's set-up to the riders moving ("ROUND n", "GO").
pub const READY_STEPS: u64 = 70;
/// Steps the board stays after a crash before the next round.
pub const AFTER_STEPS: u64 = 110;
/// The result jingle plays this many steps after the crash.
pub const JINGLE_STEPS: u64 = 30;
/// The match over screen ignores taps this long, so a late swipe does
/// not start a rematch straight away.
pub const RESTART_STEPS: u64 = 45;

/// The modes on the ready screen: the computer at a level, or two people.
pub const MODES: [Option<Level>; 4] = [
    Some(Level::Easy),
    Some(Level::Medium),
    Some(Level::Hard),
    None,
];

/// A mode's name on the ready screen.
pub fn mode_name(mode: Option<Level>) -> &'static str {
    match mode {
        Some(Level::Easy) => "1P EASY",
        Some(Level::Medium) => "1P MEDIUM",
        Some(Level::Hard) => "1P HARD",
        None => "2 PLAYERS",
    }
}

/// The sound (in `sounds::sounds`) for something in a round.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Turn(_) => "turn",
        Sound::Boost(_) => "boost",
        Sound::Crash => "crash",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The arrow keys.
    Up,
    Down,
    Left,
    Right,
    /// W, A, S and D.
    W,
    A,
    S,
    D,
    /// Enter: start, go on, rematch.
    Start,
    /// Space: the same, and boost alone.
    Space,
    /// P: pause, go on, or start from the ready screen.
    Pause,
    /// M: sound on or off.
    Sound,
    Escape,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
    Move {
        id: PointerId,
        pos: (i32, i32),
    },
    Release {
        id: PointerId,
    },
}

/// Boost keys held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left_shift: bool,
    pub right_shift: bool,
    pub space: bool,
    pub enter: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new best streak: save `Game::best`.
    Save,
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
    /// Pixels per cell.
    pub cell: i32,
    /// The board on screen; in portrait it is turned a quarter turn, so
    /// it is `ROWS` cells wide and `COLUMNS` tall.
    pub board: Rect,
    pub portrait: bool,
    /// Each player's score box (landscape), or where it goes in the
    /// player's strip (portrait, strip coordinates).
    pub scores: [Rect; 2],
    /// Each player's boost meter, placed like the score boxes.
    pub meters: [Rect; 2],
    /// Portrait: each player's strip of the screen, player one's at the
    /// bottom and player two's at the top (drawn upside down with two
    /// players, for the player at that end).
    pub strips: Option<[Rect; 2]>,
    pub buttons: Vec<Button>,
}

/// Portrait strips are this tall, and these are their pieces in strip
/// coordinates (the pause button sits where a half turn leaves it).
const STRIP_H: i32 = 112;
const STRIP_SCORE: Rect = Rect::new(16, 8, 136, 44);
const STRIP_METER: Rect = Rect::new(208, 8, 136, 44);
const STRIP_PAUSE: Rect = Rect::new(160, 34, 40, 44);
/// Player one's strip only (never turned) has the sound button, beside
/// pause, its score box narrower to make room.
const STRIP_SOUND: Rect = Rect::new(116, 34, 40, 44);
const STRIP_SCORE_ONE: Rect = Rect::new(16, 8, 96, 44);

pub fn landscape() -> Layout {
    let cell = 10;
    Layout {
        size: (480, 360),
        cell,
        board: Rect::new(40, 52, COLUMNS * cell, ROWS * cell),
        portrait: false,
        scores: [Rect::new(40, 4, 130, 40), Rect::new(310, 4, 130, 40)],
        meters: [Rect::new(10, 52, 18, 300), Rect::new(452, 52, 18, 300)],
        strips: None,
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(180, 6, 72, 40)),
            sound_button(Rect::new(256, 6, 44, 40)),
        ],
    }
}

pub fn portrait() -> Layout {
    let cell = 10;
    let size = (360, 640);
    let bottom = Rect::new(0, size.1 - STRIP_H, size.0, STRIP_H);
    let top = Rect::new(0, 0, size.0, STRIP_H);
    let place = |strip: Rect, r: Rect| Rect::new(strip.x + r.x, strip.y + r.y, r.w, r.h);
    Layout {
        size,
        cell,
        board: Rect::new(30, 120, ROWS * cell, COLUMNS * cell),
        portrait: true,
        scores: [STRIP_SCORE_ONE, STRIP_SCORE],
        meters: [STRIP_METER; 2],
        strips: Some([bottom, top]),
        buttons: vec![
            Button::new("pause", "II", place(bottom, STRIP_PAUSE)),
            Button::new("pause", "II", place(top, STRIP_PAUSE)),
            sound_button(place(bottom, STRIP_SOUND)),
        ],
    }
}

impl Layout {
    /// A mode's line on the ready screen (also where a tap picks it).
    pub fn mode_rect(&self, index: usize) -> Rect {
        let b = self.board;
        let top = if self.portrait { b.y + 120 } else { b.y + 84 };
        Rect::new(b.x + b.w / 2 - 90, top + index as i32 * 28, 180, 24)
    }

    /// The MENU button under the pause and match over boxes.
    pub fn menu_rect(&self) -> Rect {
        let b = self.board;
        Rect::new(b.x + b.w / 2 - 60, b.y + b.h - 48, 120, 32)
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    /// The mode picked on the ready screen (an index into [`MODES`]).
    pub menu: usize,
    pub duel: Duel,
    /// The longest run of rounds won in a row against the computer.
    pub best: u32,
    /// This match set a new best.
    pub new_best: bool,
    /// Rounds won in a row against the computer, so far.
    pub streak: u32,
    pub sound_on: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// The riders move from this step on (after "ROUND n" and "GO").
    pub go_step: u64,
    /// How the round ended and when.
    pub ended: Option<(Status, u64)>,
    over_step: u64,
    fingers: Fingers,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    rng: fastrand::Rng,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            menu: 0,
            duel: Duel::new(rng.u64(..), MODES[0]),
            best,
            new_best: false,
            streak: 0,
            sound_on: true,
            steps: 0,
            go_step: 0,
            ended: None,
            over_step: 0,
            fingers: Fingers::default(),
            sounds: Vec::new(),
            rng,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// Two people play (no computer).
    pub fn two_players(&self) -> bool {
        self.duel.computer.is_none()
    }

    /// Whether each player boosts this step: their keys or a finger held
    /// still. Alone, any boost key works.
    pub fn boosts(&self, held: Held) -> [bool; 2] {
        let finger = |player| self.fingers.boosting(player, self.steps);
        if self.two_players() {
            [
                held.left_shift || finger(0),
                held.right_shift || held.enter || finger(1),
            ]
        } else {
            let key = held.left_shift || held.right_shift || held.space || held.enter;
            [key || finger(0), false]
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, held: Held) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        if let Some((status, at)) = self.ended {
            if self.steps == at + JINGLE_STEPS {
                self.sounds.push(self.jingle(status));
            }
            if self.steps >= at + AFTER_STEPS {
                if self.duel.winner().is_some() {
                    return self.finish();
                }
                self.duel.next_round();
                self.ended = None;
                self.go_step = self.steps + READY_STEPS;
            }
            return Outcome::Continue;
        }
        if self.steps < self.go_step {
            return Outcome::Continue;
        }
        let result = self.duel.step(self.boosts(held));
        let sounds = self.duel.take_sounds().into_iter();
        // The computer's turns would be a constant ticking: only people's.
        let duel = &self.duel;
        let heard = sounds.filter(|sound| match *sound {
            Sound::Turn(player) | Sound::Boost(player) => duel.is_human(player),
            Sound::Crash => true,
        });
        self.sounds.extend(heard.map(sound_name));
        if let Some(status) = result {
            self.ended = Some((status, self.steps));
            self.score_streak(status);
        }
        Outcome::Continue
    }

    /// The tune for a round's end: the match's when it decides it.
    fn jingle(&self, status: Status) -> &'static str {
        match (self.duel.winner(), status) {
            (Some(1), _) if !self.two_players() => "over",
            (Some(_), _) => "match",
            (None, Status::Draw) => "draw",
            (None, _) => "round",
        }
    }

    /// Alone against the computer: a round won adds to the streak (and
    /// maybe the best), a round lost ends it, a draw leaves it.
    fn score_streak(&mut self, status: Status) {
        if self.two_players() {
            return;
        }
        match status {
            Status::Won(0) => {
                self.streak += 1;
                if self.streak > self.best {
                    self.best = self.streak;
                    self.new_best = true;
                }
            }
            Status::Won(_) => self.streak = 0,
            Status::Draw | Status::Running => {}
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(key) => return self.key(key, layout),
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.fingers.release(id);
                self.press(id, pos, layout);
            }
            Event::Move { id, pos } => {
                if let Some((player, way)) = self.fingers.moved(id, pos, self.steps)
                    && self.phase == Phase::Playing
                {
                    self.duel.turn(player, board_way(way, layout.portrait));
                }
            }
            Event::Release { id } => self.fingers.release(id),
        }
        Outcome::Continue
    }

    fn key(&mut self, key: Key, layout: &Layout) -> Outcome {
        let arrows = |key| match key {
            Key::Up | Key::W => Some(Swipe::Up),
            Key::Down | Key::S => Some(Swipe::Down),
            Key::Left | Key::A => Some(Swipe::Left),
            Key::Right | Key::D => Some(Swipe::Right),
            _ => None,
        };
        match key {
            // Esc on the desktop quits; `main` saves the best when this
            // match set a new one ([`Game::new_best`]).
            Key::Escape if !self.web => return Outcome::Quit,
            Key::Escape => match self.phase {
                Phase::Playing => self.pause(),
                Phase::Paused | Phase::Over => self.back_to_menu(),
                Phase::Ready => {}
            },
            Key::Pause => self.toggle_pause(),
            Key::Sound => self.toggle_sound(),
            Key::Start | Key::Space => self.go(),
            _ if self.phase == Phase::Ready => match arrows(key) {
                Some(Swipe::Up) => self.pick((self.menu + MODES.len() - 1) % MODES.len()),
                Some(Swipe::Down) => self.pick((self.menu + 1) % MODES.len()),
                _ => {}
            },
            _ if self.phase == Phase::Playing => {
                // Two players: WASD for player one, arrows for player two.
                let wasd = matches!(key, Key::W | Key::A | Key::S | Key::D);
                let player = usize::from(self.two_players() && !wasd);
                if let Some(way) = arrows(key) {
                    self.duel.turn(player, board_way(way, layout.portrait));
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// A finger or mouse button went down.
    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) {
        let button = button_at(&layout.buttons, pos);
        if button == Some(SOUND) {
            self.toggle_sound();
            return;
        }
        match self.phase {
            Phase::Ready => {
                if let Some(index) = (0..MODES.len()).find(|&i| contains(layout.mode_rect(i), pos))
                {
                    self.menu = index;
                    self.go();
                } else if button == Some("pause") {
                    self.go();
                }
            }
            Phase::Playing => {
                if button == Some("pause") {
                    self.pause();
                } else {
                    let two = self.two_players();
                    let player = owner(pos, layout.size, layout.portrait, two);
                    self.fingers.press(id, pos, player, self.steps);
                }
            }
            Phase::Paused | Phase::Over => {
                if contains(layout.menu_rect(), pos) {
                    self.back_to_menu();
                } else {
                    self.go();
                }
            }
        }
    }

    /// M or the sound button: sound off, or back on with a blip.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("resume");
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.start(),
            Phase::Paused => self.resume(),
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => self.start(),
            Phase::Playing | Phase::Over => {}
        }
    }

    /// Pick a mode on the ready screen; the HUD shows its players.
    pub fn pick(&mut self, index: usize) {
        self.menu = index;
        self.duel = Duel::new(self.rng.u64(..), MODES[index]);
    }

    /// A new match in the picked mode.
    fn start(&mut self) {
        self.duel = Duel::new(self.rng.u64(..), MODES[self.menu]);
        self.phase = Phase::Playing;
        self.ended = None;
        self.go_step = self.steps + READY_STEPS;
        self.new_best = false;
        self.fingers.clear();
        self.sounds.push("start");
    }

    /// P or a pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a match in play, with a blip down.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.fingers.clear();
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// Back to the ready screen; the streak goes on into the next match.
    fn back_to_menu(&mut self) {
        self.phase = Phase::Ready;
        let index = MODES
            .iter()
            .position(|&mode| mode == self.duel.computer)
            .unwrap_or(0);
        self.pick(index);
        self.ended = None;
        self.fingers.clear();
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.ended = None;
        self.fingers.clear();
        if self.new_best {
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

mod draw;

#[cfg(test)]
mod tests;
