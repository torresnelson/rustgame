//! Four in a Row screens with no engine code: the mode menu and the board.
//! `main.rs` feeds it input events and 1/60 s steps and shows what
//! [`Game::draw`] paints; the rules and the computer live in `four_core`.

use four_core::computer::{self, Difficulty};
use four_core::{Board, COLUMNS, Cell, Player, ROWS, Record, Status, record_text};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, BOX_BLUE, DIM, GOLD, GREEN, WHITE, center, centered, contains, draw_box,
    draw_button, draw_tile, fill_disc, label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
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
/// A disc's radius as a share of its cell.
const DISC_SIZE: f32 = 0.4;

/// Player one's discs: NES red.
pub const RED: Rgb = (216, 40, 0);
/// Player two's discs: yellow.
pub const YELLOW: Rgb = GOLD;
const LOSS: Rgb = (228, 0, 88);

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
                self.falling = None;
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

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        match self.screen {
            Screen::Menu { selected } => self.draw_menu(canvas, layout, selected),
            Screen::Play => self.draw_play(canvas, layout),
        }
    }

    fn draw_menu(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let middle = layout.size.0 / 2;
        let scale = layout.menu_title_scale;
        title(
            canvas,
            "FOUR IN A ROW",
            (middle, layout.menu_title_y),
            GOLD,
            scale,
        );
        for (i, (rect, mode)) in layout.menu_buttons.iter().zip(MODES).enumerate() {
            draw_box(canvas, *rect, None);
            let (color, name) = if i == selected {
                (GOLD, format!("> {} <", mode.name()))
            } else {
                (WHITE, mode.name().to_owned())
            };
            let (x, y) = center(*rect);
            centered(canvas, &name, (x, y - 8), color, 2);
            let detail = match mode {
                Mode::Computer(difficulty) => {
                    let r = self.records[difficulty.index()];
                    format!("VS COMPUTER  W {}  L {}  D {}", r.wins, r.losses, r.draws)
                }
                Mode::TwoPlayers => "TAKE TURNS ON ONE SCREEN".to_owned(),
            };
            centered(canvas, &detail, (x, y + 12), DIM, 1);
        }
        let hint = if self.web {
            "TAP TO PLAY"
        } else {
            "1-4 OR CLICK TO PLAY"
        };
        centered(canvas, hint, (middle, layout.menu_hint_y), DIM, 2);
    }

    /// Whose turn or who won, in their colour.
    fn status_text(&self) -> (&'static str, &'static str, Rgb) {
        let two = self.mode == Mode::TwoPlayers;
        let turn = |player: Player| -> (&'static str, &'static str, Rgb) {
            let text = match (two, self.is_computer(player)) {
                (true, _) if player == Player::One => "RED TURN",
                (true, _) => "YELLOW TURN",
                (false, true) => "THINKING",
                (false, false) => "YOUR TURN",
            };
            ("TURN", text, color(player))
        };
        if let Some(falling) = self.falling {
            return turn(falling.player);
        }
        match self.board.status() {
            Status::Playing => turn(self.board.turn()),
            Status::Draw => ("RESULT", "DRAW", WHITE),
            Status::Won(player) if two => {
                let text = match player {
                    Player::One => "RED WINS!",
                    Player::Two => "YELLOW WINS",
                };
                ("RESULT", text, color(player))
            }
            Status::Won(player) if self.is_computer(player) => ("RESULT", "YOU LOSE", LOSS),
            Status::Won(_) => ("RESULT", "YOU WIN!", GREEN),
        }
    }

    fn draw_play(&self, canvas: &mut Canvas, layout: &Layout) {
        title(
            canvas,
            "FOUR IN A ROW",
            layout.title_pos,
            GOLD,
            layout.title_scale,
        );
        let (heading, text, color) = self.status_text();
        draw_box(canvas, layout.status_box, Some(heading));
        let (x, y) = center(layout.status_box);
        centered(canvas, text, (x, y + 2), color, 2);

        let (heading, text) = match self.mode {
            Mode::Computer(difficulty) => {
                let r = self.records[difficulty.index()];
                let text = format!("W{} L{} D{}", r.wins, r.losses, r.draws);
                (difficulty.name(), text)
            }
            Mode::TwoPlayers => {
                let text = format!("MOVE {}", self.board.moves().len() + 1);
                ("2 PLAYERS", text)
            }
        };
        let rect = layout.record_box;
        draw_box(canvas, rect, Some(heading));
        let fits = pixelfont::text_size(&text, 2).0 <= rect.w - 12;
        let (x, y) = center(rect);
        centered(canvas, &text, (x, y + 2), WHITE, if fits { 2 } else { 1 });

        for button in self.buttons(layout) {
            if button.action == "sound" && !self.sound_on {
                draw_button(canvas, &Button::new("sound", "MUTED", button.rect), DIM);
            } else {
                draw_button(canvas, button, WHITE);
            }
        }
        if !self.web {
            for (i, line) in layout.help.iter().enumerate() {
                let (x, y) = layout.help_pos;
                label(canvas, line, (x, y + i as i32 * 10), DIM, 1);
            }
        }
        self.draw_board(canvas, layout);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        let radius = cell_size(layout) as f32 * DISC_SIZE;
        if self.human_turn() {
            let at = disc_center(layout, self.cursor, -1.0);
            draw_disc(canvas, at, radius, color(self.board.turn()), false);
        }
        draw_tile(
            canvas,
            Rect::new(
                board.x - FRAME,
                board.y - FRAME,
                board.w + 2 * FRAME,
                board.h + 2 * FRAME,
            ),
            BOX_BLUE,
        );
        let falling = self.falling.map(|f| f.cell);
        let flash = (self.frames / FLASH_STEPS).is_multiple_of(2) && self.falling.is_none();
        for column in 0..COLUMNS {
            for row in 0..ROWS {
                let at = disc_center(layout, column, (ROWS - 1 - row) as f32);
                // A dark rim, then the hole.
                fill_disc(canvas, at, radius + 1.0, shade(BOX_BLUE, -0.5));
                fill_disc(canvas, at, radius, BACKGROUND);
                let cell = (column, row);
                match self.board.get(cell) {
                    Some(player) if Some(cell) != falling => {
                        let lit = flash && self.board.winning().contains(&cell);
                        draw_disc(canvas, at, radius, color(player), lit);
                    }
                    _ => {}
                }
            }
        }
        if let Some(f) = self.falling {
            let at = disc_center(layout, f.cell.0, f.y.min(f.target()));
            draw_disc(canvas, at, radius, color(f.player), false);
        }
    }
}

/// A chunky disc: dark rim, face, glint; `lit` adds a white ring for the
/// winning line.
fn draw_disc(canvas: &mut Canvas, (x, y): (f32, f32), radius: f32, color: Rgb, lit: bool) {
    let rim = if lit { WHITE } else { shade(color, -0.5) };
    fill_disc(canvas, (x, y), radius, rim);
    let face = if lit { 3.0 } else { 2.0 };
    fill_disc(canvas, (x, y), radius - face, color);
    fill_disc(canvas, (x, y), radius * 0.55, shade(color, -0.2));
    let glint = (radius / 6.0).max(2.0) as i32;
    let (gx, gy) = ((x - radius * 0.5) as i32, (y - radius * 0.5) as i32);
    canvas.fill_rect(Rect::new(gx, gy, glint, glint), shade(color, 0.7));
}

#[cfg(test)]
mod tests;
