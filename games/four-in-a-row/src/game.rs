//! Four in a Row screens with no engine code: the mode menu and the board.
//! `main.rs` feeds it input events and 1/60 s steps and shows what
//! [`Game::draw`] paints; the rules and the computer live in `four_core`.

use four_core::computer::{self, Difficulty};
use four_core::{Board, COLUMNS, Cell, Player, ROWS, Record, Status, record_text};
use pixelfont::Rect;
use sandbox_ui::pixel::palette::{GOLD, SCARLET};
use sandbox_ui::widgets::contains;
use sandbox_ui::{Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the record against the computer is saved: one line of "wins
/// losses draws" per difficulty.
pub const STORAGE_KEY: &str = "fourinarow.record";
/// The human's colour against the computer (and the first player of two).
pub const HUMAN: Player = Player::One;
/// A dropped disc's speed when it leaves the cursor row, in cells per step.
pub const DROP_START_SPEED: f32 = 0.15;
/// How fast a falling disc speeds up, in cells per step squared: about a
/// quarter of a second to fall the whole column.
pub const DROP_GRAVITY: f32 = 0.05;
/// Steps the computer waits before its drop, so the player sees it coming.
pub const THINK_STEPS: u32 = 24;
/// The winning discs flash, on and off for this many steps each.
const FLASH_STEPS: u64 = 15;
/// The board's blue frame around the holes, in pixels.
const FRAME: i32 = 4;

/// Player one's colour in text.
pub const RED: Rgb = SCARLET;
/// Player two's colour in text.
pub const YELLOW: Rgb = GOLD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    /// Enter or space: drop, or choose on the menu.
    Enter,
    Undo,
    New,
    Menu,
    Sound,
    Escape,
    One,
    Two,
    Three,
    Four,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    /// The mouse moved here.
    Hover((i32, i32)),
    /// A click or a finger landing.
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A game against the computer ended: save `Game::record_text`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Computer(Difficulty),
    TwoPlayers,
}

/// The menu, top to bottom.
pub const MODES: [Mode; 4] = [
    Mode::Computer(Difficulty::Easy),
    Mode::Computer(Difficulty::Medium),
    Mode::Computer(Difficulty::Hard),
    Mode::TwoPlayers,
];

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Computer(difficulty) => difficulty.name(),
            Mode::TwoPlayers => "TWO PLAYERS",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Menu { selected: usize },
    Play,
}

/// A disc on its way down to `cell`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Falling {
    pub cell: Cell,
    pub player: Player,
    /// Rows down from the top row (-1 is the cursor row above the board).
    pub y: f32,
    /// Rows per step.
    pub speed: f32,
}

impl Falling {
    /// `y` where the disc comes to rest.
    fn target(&self) -> f32 {
        (ROWS - 1 - self.cell.1) as f32
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    pub title_pos: (i32, i32),
    pub title_scale: i32,
    /// The holes: `COLUMNS` x `ROWS` square cells. The cursor row is one
    /// cell above it and the frame `FRAME` pixels around it.
    pub board: Rect,
    /// Whose turn, or the result.
    pub status_box: Rect,
    /// The record at this difficulty, or the move number for two players.
    pub record_box: Rect,
    pub buttons: Vec<Button>,
    /// Key help, on the desktop only.
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    pub menu_title_y: i32,
    pub menu_title_scale: i32,
    pub menu_buttons: [Rect; 4],
    pub menu_hint_y: i32,
}

pub fn landscape() -> Layout {
    let side = |y| Rect::new(332, y, 140, 36);
    Layout {
        size: (480, 360),
        title_pos: (166, 16),
        title_scale: 2,
        board: Rect::new(12, 76, 308, 264),
        status_box: Rect::new(332, 24, 140, 52),
        record_box: Rect::new(332, 90, 140, 52),
        buttons: vec![
            Button::new("new", "NEW", side(154)),
            Button::new("undo", "UNDO", side(196)),
            Button::new("menu", "MENU", side(238)),
            Button::new("sound", "SOUND", side(280)),
        ],
        help: &["ARROWS, ENTER: DROP", "N NEW  U UNDO", "M MENU  S SOUND"],
        help_pos: (334, 324),
        menu_title_y: 40,
        menu_title_scale: 4,
        menu_buttons: std::array::from_fn(|i| Rect::new(100, 80 + i as i32 * 60, 280, 50)),
        menu_hint_y: 334,
    }
}

pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        title_pos: (180, 22),
        title_scale: 3,
        board: Rect::new(12, 164, 336, 288),
        status_box: Rect::new(8, 50, 168, 52),
        record_box: Rect::new(184, 50, 168, 52),
        buttons: vec![
            Button::new("new", "NEW", Rect::new(8, 472, 168, 72)),
            Button::new("undo", "UNDO", Rect::new(184, 472, 168, 72)),
            Button::new("menu", "MENU", Rect::new(8, 556, 168, 72)),
            Button::new("sound", "SOUND", Rect::new(184, 556, 168, 72)),
        ],
        help: &[],
        help_pos: (0, 0),
        menu_title_y: 90,
        menu_title_scale: 3,
        menu_buttons: std::array::from_fn(|i| Rect::new(30, 150 + i as i32 * 96, 300, 80)),
        menu_hint_y: 570,
    }
}

/// The side of one square cell.
pub fn cell_size(layout: &Layout) -> i32 {
    layout.board.w / COLUMNS as i32
}

/// The column under `pos`: anywhere in the cursor row or the board.
pub fn column_at(layout: &Layout, (x, y): (i32, i32)) -> Option<usize> {
    let (board, cell) = (layout.board, cell_size(layout));
    let inside = (board.x..board.x + board.w).contains(&x)
        && (board.y - cell..board.y + board.h).contains(&y);
    inside.then(|| ((x - board.x) / cell) as usize)
}

/// The centre of a disc `y` rows down from the top row (fractions while
/// falling) in `column`.
fn disc_center(layout: &Layout, column: usize, y: f32) -> (f32, f32) {
    let (board, cell) = (layout.board, cell_size(layout) as f32);
    (
        board.x as f32 + (column as f32 + 0.5) * cell,
        board.y as f32 + (y + 0.5) * cell,
    )
}

fn color(player: Player) -> Rgb {
    match player {
        Player::One => RED,
        Player::Two => YELLOW,
    }
}

pub struct Game {
    /// A browser tab cannot be closed by the game: Esc goes to the menu.
    pub web: bool,
    pub screen: Screen,
    pub mode: Mode,
    pub board: Board,
    /// The column the keyboard or mouse points at.
    pub cursor: usize,
    /// The last dropped disc, until it lands.
    pub falling: Option<Falling>,
    /// Against the computer, per difficulty.
    pub records: [Record; 3],
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Steps the computer has waited for its turn.
    think: u32,
    /// Who starts the next game: the first player alternates.
    next_first: Player,
    /// Steps since the start, for flashing.
    frames: u64,
    /// The last disc to land and the step it landed on (for its bounce).
    landed: Option<(Cell, u64)>,
    /// The step the last game ended on (for the result banner).
    ended: u64,
    rng: fastrand::Rng,
}

impl Game {
    pub fn new(web: bool, seed: u64, records: [Record; 3]) -> Self {
        Self {
            web,
            screen: Screen::Menu { selected: 0 },
            mode: MODES[0],
            board: Board::new(HUMAN),
            cursor: COLUMNS / 2,
            falling: None,
            records,
            sound_on: true,
            sounds: Vec::new(),
            think: 0,
            next_first: HUMAN,
            frames: 0,
            landed: None,
            ended: 0,
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    pub fn record_text(&self) -> String {
        record_text(&self.records)
    }

    /// The sounds to play since the last call, by name (see `sounds`).
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// Whether the computer plays `player` in this game.
    fn is_computer(&self, player: Player) -> bool {
        matches!(self.mode, Mode::Computer(_)) && player != HUMAN
    }

    /// The game is on and no disc is falling.
    fn ready(&self) -> bool {
        self.screen == Screen::Play
            && self.board.status() == Status::Playing
            && self.falling.is_none()
    }

    /// A person may drop a disc now.
    pub fn human_turn(&self) -> bool {
        self.ready() && !self.is_computer(self.board.turn())
    }

    pub fn computer_turn(&self) -> bool {
        self.ready() && self.is_computer(self.board.turn())
    }

    /// One 1/60 s step: the falling disc moves and lands, then the
    /// computer thinks and drops.
    pub fn step(&mut self) -> Outcome {
        self.frames += 1;
        if let Some(falling) = &mut self.falling {
            falling.speed += DROP_GRAVITY;
            falling.y += falling.speed;
            if falling.y >= falling.target() {
                let cell = falling.cell;
                self.falling = None;
                self.landed = Some((cell, self.frames));
                self.landed();
            }
            return Outcome::Continue;
        }
        if !self.computer_turn() {
            self.think = 0;
            return Outcome::Continue;
        }
        self.think += 1;
        if self.think < THINK_STEPS {
            return Outcome::Continue;
        }
        let Mode::Computer(difficulty) = self.mode else {
            return Outcome::Continue;
        };
        let player = self.board.turn();
        match computer::choose(self.board.grid(), player, difficulty, &mut self.rng) {
            Some(column) => self.drop(column),
            None => Outcome::Continue,
        }
    }

    /// A disc came to rest: a knock, and the result if it ended the game.
    fn landed(&mut self) {
        self.sounds.push("drop");
        if self.board.status() != Status::Playing {
            self.ended = self.frames;
        }
        match self.board.status() {
            Status::Playing => {}
            Status::Draw => self.sounds.push("draw"),
            Status::Won(player) if self.is_computer(player) => self.sounds.push("lose"),
            Status::Won(_) => self.sounds.push("win"),
        }
    }

    /// Drop the current player's disc into `column` and start its fall; a
    /// game against the computer that ends here is counted.
    fn drop(&mut self, column: usize) -> Outcome {
        let Ok(cell) = self.board.drop(column) else {
            return Outcome::Continue;
        };
        self.think = 0;
        self.falling = Some(Falling {
            cell,
            player: self.board.turn().other(),
            y: -1.0,
            speed: DROP_START_SPEED,
        });
        let status = self.board.status();
        match self.mode {
            Mode::Computer(difficulty) if status != Status::Playing => {
                self.records[difficulty.index()].add(status, HUMAN);
                Outcome::Save
            }
            _ => Outcome::Continue,
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        if event == Event::Key(Key::Sound) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        match self.screen {
            Screen::Menu { selected } => self.menu(event, layout, selected),
            Screen::Play => self.play(event, layout),
        }
    }

    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("select");
        }
    }

    fn menu(&mut self, event: Event, layout: &Layout, selected: usize) -> Outcome {
        let count = MODES.len();
        let at = |pos| layout.menu_buttons.iter().position(|&r| contains(r, pos));
        match event {
            Event::Key(Key::Up | Key::Left) => {
                self.screen = Screen::Menu {
                    selected: (selected + count - 1) % count,
                };
            }
            Event::Key(Key::Down | Key::Right) => {
                self.screen = Screen::Menu {
                    selected: (selected + 1) % count,
                };
            }
            Event::Key(Key::Enter) => self.start(selected),
            Event::Key(Key::One) => self.start(0),
            Event::Key(Key::Two) => self.start(1),
            Event::Key(Key::Three) => self.start(2),
            Event::Key(Key::Four) => self.start(3),
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Hover(pos) => {
                if let Some(selected) = at(pos) {
                    self.screen = Screen::Menu { selected };
                }
            }
            Event::Press { id, pos } if id != PointerId::MouseRight => {
                if let Some(index) = at(pos) {
                    self.start(index);
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// Play `MODES[index]`, the human (or player one) first.
    fn start(&mut self, index: usize) {
        self.mode = MODES[index];
        self.screen = Screen::Play;
        self.next_first = HUMAN;
        self.new_game();
    }

    /// An empty board; whoever did not start the last game starts.
    fn new_game(&mut self) {
        self.board = Board::new(self.next_first);
        self.next_first = self.next_first.other();
        self.falling = None;
        self.think = 0;
        self.sounds.push("select");
    }

    fn open_menu(&mut self) {
        self.falling = None;
        let selected = MODES.iter().position(|&m| m == self.mode).unwrap_or(0);
        self.screen = Screen::Menu { selected };
    }

    /// Take back the last disc, two players only.
    fn undo(&mut self) {
        if self.mode != Mode::TwoPlayers {
            return;
        }
        self.falling = None;
        if self.board.undo().is_some() {
            self.sounds.push("select");
        }
    }

    /// Drop at the cursor, or deal a new board once the game is over.
    fn drop_or_next(&mut self) -> Outcome {
        if self.board.status() != Status::Playing && self.falling.is_none() {
            self.new_game();
            return Outcome::Continue;
        }
        if self.human_turn() {
            return self.drop(self.cursor);
        }
        Outcome::Continue
    }

    fn play(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Left) => self.cursor = self.cursor.saturating_sub(1),
            Event::Key(Key::Right) => self.cursor = (self.cursor + 1).min(COLUMNS - 1),
            Event::Key(Key::Enter | Key::Down) => return self.drop_or_next(),
            Event::Key(Key::Undo) => self.undo(),
            Event::Key(Key::New) => self.new_game(),
            Event::Key(Key::Menu) => self.open_menu(),
            Event::Key(Key::Escape) if self.web => self.open_menu(),
            Event::Key(Key::Escape) => return Outcome::Quit,
            Event::Hover(pos) => {
                if let Some(column) = column_at(layout, pos) {
                    self.cursor = column;
                }
            }
            Event::Press { id, pos } if id != PointerId::MouseRight => {
                if let Some(action) = self.button_at(layout, pos) {
                    self.button(action);
                } else if let Some(column) = column_at(layout, pos) {
                    self.cursor = column;
                    return self.drop_or_next();
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// The buttons shown: UNDO only for two players.
    fn buttons<'a>(&self, layout: &'a Layout) -> impl Iterator<Item = &'a Button> {
        let two = self.mode == Mode::TwoPlayers;
        layout
            .buttons
            .iter()
            .filter(move |b| two || b.action != "undo")
    }

    fn button_at(&self, layout: &Layout, pos: (i32, i32)) -> Option<&'static str> {
        let shown: Vec<Button> = self.buttons(layout).cloned().collect();
        button_at(&shown, pos)
    }

    fn button(&mut self, action: &str) {
        match action {
            "new" => self.new_game(),
            "undo" => self.undo(),
            "menu" => self.open_menu(),
            "sound" => self.toggle_sound(),
            _ => {}
        }
    }
}

mod draw;
#[cfg(test)]
mod tests;
