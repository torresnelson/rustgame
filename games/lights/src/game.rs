//! Lights screens with no engine code: the grid, and the solved message.
//! `main.rs` feeds it input events and shows what [`Game::draw`] paints.

use lights_core::{Puzzle, SIZE};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, WHITE, center, centered, contains, draw_box, draw_button,
    draw_tile, label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best (fewest moves) is saved; 0 means none yet.
pub const STORAGE_KEY: &str = "lights.best";
/// Space between cells.
pub const GAP: i32 = 6;
/// A lit cell.
const LIT: Rgb = (248, 216, 120);
/// An unlit cell.
const UNLIT: Rgb = (24, 24, 56);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    /// Press the cell under the cursor (or deal again once solved).
    Press,
    New,
    Reset,
    /// Sound on or off.
    Sound,
    Escape,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    Press { id: PointerId, pos: (i32, i32) },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new best (fewest moves): save `Game::best`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Playing,
    /// Every light is off; a tap or enter deals a new grid.
    Solved,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    pub board: Rect,
    pub title_pos: (i32, i32),
    /// MOVES, BEST and PAR.
    pub stat_boxes: [Rect; 3],
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// Where "SOUND OFF" shows while the sound is off.
    pub sound_pos: (i32, i32),
}

impl Layout {
    pub fn cell(&self) -> i32 {
        (self.board.w - GAP * (SIZE as i32 + 1)) / SIZE as i32
    }

    pub fn cell_rect(&self, row: usize, column: usize) -> Rect {
        let cell = self.cell();
        Rect::new(
            self.board.x + GAP + column as i32 * (cell + GAP),
            self.board.y + GAP + row as i32 * (cell + GAP),
            cell,
            cell,
        )
    }

    /// The cell under `pos`. Anywhere on the board counts, gaps going to the
    /// nearest cell, so a finger between two cells still presses one.
    pub fn cell_at(&self, (x, y): (i32, i32)) -> Option<(usize, usize)> {
        if !contains(self.board, (x, y)) {
            return None;
        }
        let pitch = self.cell() + GAP;
        let index = |offset: i32| ((offset - GAP / 2).max(0) / pitch).min(SIZE as i32 - 1) as usize;
        Some((index(y - self.board.y), index(x - self.board.x)))
    }
}

pub fn landscape() -> Layout {
    Layout {
        size: (480, 360),
        board: Rect::new(16, 16, 328, 328),
        title_pos: (414, 28),
        stat_boxes: [
            Rect::new(358, 56, 112, 44),
            Rect::new(358, 106, 112, 44),
            Rect::new(358, 156, 112, 44),
        ],
        buttons: vec![
            Button::new("reset", "RESET", Rect::new(358, 256, 112, 36)),
            Button::new("new", "NEW", Rect::new(358, 300, 112, 40)),
        ],
        help: &["TAP: TOGGLE", "ARROWS+SPACE", "TURN ALL OFF"],
        help_pos: (362, 206),
        sound_pos: (362, 246),
    }
}

pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        board: Rect::new(12, 112, 336, 336),
        title_pos: (180, 28),
        stat_boxes: [
            Rect::new(12, 56, 104, 44),
            Rect::new(128, 56, 104, 44),
            Rect::new(244, 56, 104, 44),
        ],
        buttons: vec![
            Button::new("reset", "RESET", Rect::new(24, 472, 148, 52)),
            Button::new("new", "NEW", Rect::new(188, 472, 148, 52)),
        ],
        help: &[
            "TAP A LIGHT TO TOGGLE IT",
            "AND ITS FOUR NEIGHBOURS.",
            "TURN EVERY LIGHT OFF!",
        ],
        help_pos: (30, 552),
        sound_pos: (30, 600),
    }
}

pub struct Game {
    pub web: bool,
    pub puzzle: Puzzle,
    /// Fewest moves to solve a grid; 0 until one is solved.
    pub best: u32,
    pub phase: Phase,
    /// The last solve set a new best.
    pub new_best: bool,
    /// The keyboard cursor, shown once a key moves it.
    pub cursor: (usize, usize),
    pub show_cursor: bool,
    /// Sound on or off.
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    rng: fastrand::Rng,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            puzzle: Puzzle::new(&mut rng),
            best,
            phase: Phase::Playing,
            new_best: false,
            cursor: (SIZE / 2, SIZE / 2),
            show_cursor: false,
            sound_on: true,
            sounds: Vec::new(),
            rng,
        }
    }

    /// The sounds to play since the last call, by name (see `sounds`).
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Up) => self.move_cursor(-1, 0),
            Event::Key(Key::Down) => self.move_cursor(1, 0),
            Event::Key(Key::Left) => self.move_cursor(0, -1),
            Event::Key(Key::Right) => self.move_cursor(0, 1),
            Event::Key(Key::Press) => {
                if self.phase == Phase::Solved {
                    self.new_game();
                    return Outcome::Continue;
                }
                self.show_cursor = true;
                let (row, column) = self.cursor;
                self.press(row, column)
            }
            Event::Key(Key::New) => {
                self.new_game();
                Outcome::Continue
            }
            Event::Key(Key::Reset) => {
                self.reset();
                Outcome::Continue
            }
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("deal"); // a chime to show it is on
                }
                Outcome::Continue
            }
            Event::Key(Key::Escape) if !self.web => Outcome::Quit,
            Event::Key(Key::Escape) => Outcome::Continue,
            Event::Press {
                id: PointerId::MouseRight,
                ..
            } => Outcome::Continue,
            Event::Press { pos, .. } => {
                match button_at(&layout.buttons, pos) {
                    Some("new") => self.new_game(),
                    Some("reset") => self.reset(),
                    _ => {
                        let Some((row, column)) = layout.cell_at(pos) else {
                            return Outcome::Continue;
                        };
                        if self.phase == Phase::Solved {
                            self.new_game();
                            return Outcome::Continue;
                        }
                        self.show_cursor = false;
                        self.cursor = (row, column);
                        return self.press(row, column);
                    }
                }
                Outcome::Continue
            }
        }
    }

    fn move_cursor(&mut self, rows: isize, columns: isize) -> Outcome {
        if self.show_cursor {
            let step = |at: usize, by: isize| at.saturating_add_signed(by).min(SIZE - 1);
            self.cursor = (step(self.cursor.0, rows), step(self.cursor.1, columns));
        }
        self.show_cursor = true;
        Outcome::Continue
    }

    fn new_game(&mut self) {
        self.puzzle = Puzzle::new(&mut self.rng);
        self.phase = Phase::Playing;
        self.new_best = false;
        self.sounds.push("deal");
    }

    /// The same grid again from the start; the moves count from zero.
    fn reset(&mut self) {
        self.puzzle.reset();
        self.phase = Phase::Playing;
        self.new_best = false;
        self.sounds.push("deal");
    }

    fn press(&mut self, row: usize, column: usize) -> Outcome {
        if self.phase != Phase::Playing || !self.puzzle.press(row, column) {
            return Outcome::Continue;
        }
        if !self.puzzle.solved() {
            self.sounds.push("press");
            return Outcome::Continue;
        }
        self.phase = Phase::Solved;
        self.sounds.push("solved");
        if self.best == 0 || self.puzzle.moves < self.best {
            self.best = self.puzzle.moves;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        title(canvas, "LIGHTS", layout.title_pos, GOLD, 3);
        let best = match self.best {
            0 => "-".to_string(),
            best => best.to_string(),
        };
        let stats = [
            ("MOVES", self.puzzle.moves.to_string()),
            ("BEST", best),
            ("PAR", self.puzzle.par.to_string()),
        ];
        for (rect, (name, text)) in layout.stat_boxes.iter().zip(stats) {
            draw_box(canvas, *rect, Some(name));
            let (x, y) = center(*rect);
            let scale = if text.len() > 6 { 1 } else { 2 };
            centered(canvas, &text, (x, y + 2), WHITE, scale);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", layout.sound_pos, DIM, 1);
        }
        for button in &layout.buttons {
            draw_button(canvas, button, WHITE);
        }
        self.draw_board(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        draw_box(canvas, board, None);
        canvas.fill_rect(
            Rect::new(board.x + 4, board.y + 4, board.w - 8, board.h - 8),
            BACKGROUND,
        );
        for row in 0..SIZE {
            for column in 0..SIZE {
                let rect = layout.cell_rect(row, column);
                if self.puzzle.board[row][column] {
                    draw_tile(canvas, rect, LIT);
                } else {
                    canvas.fill_rect(rect, UNLIT);
                }
            }
        }
        if self.show_cursor && self.phase == Phase::Playing {
            let (row, column) = self.cursor;
            let rect = layout.cell_rect(row, column);
            let ring = Rect::new(rect.x - 3, rect.y - 3, rect.w + 6, rect.h + 6);
            canvas.outline(ring, shade(GREEN, 0.2), 3);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        if self.phase != Phase::Solved {
            return;
        }
        let moves = match self.puzzle.moves {
            1 => "IN 1 MOVE".to_string(),
            n => format!("IN {n} MOVES"),
        };
        let lines: [(&str, Rgb); 3] = [
            ("ALL DARK!", GOLD),
            (&moves, if self.new_best { GREEN } else { WHITE }),
            ("TAP FOR A NEW ONE", WHITE),
        ];
        let board = layout.board;
        let rect = Rect::new(board.x + 12, board.y + board.h / 2 - 46, board.w - 24, 92);
        draw_box(
            canvas,
            rect,
            if self.new_best {
                Some("NEW BEST")
            } else {
                None
            },
        );
        let (x, y) = center(rect);
        for (i, (text, color)) in lines.iter().enumerate() {
            centered(canvas, text, (x, y - 24 + i as i32 * 24), *color, 2);
        }
    }
}

#[cfg(test)]
mod tests;
