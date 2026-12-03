//! Lights screens with no engine code: the grid, and the solved message.
//! `main.rs` feeds it input events and shows what [`Game::draw`] paints.

use lights_core::{Puzzle, SIZE, cross};
use pixelfont::Rect;
use sandbox_ui::pixel::palette::{BLACK, GOLD as AMBER, SAND};
use sandbox_ui::pixel::{Dither, Sprite, dither, fill, logo, outlined, sphere};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, contains, draw_box, draw_button,
    draw_sound_button, label, sound_button,
};
use sandbox_ui::{Canvas, PointerId, Rgb};
use touch::{Button, button_at};

use crate::palette::{self, Palette};
use crate::sprites;

/// Where the best (fewest moves) is saved; 0 means none yet.
pub const STORAGE_KEY: &str = "lights.best";
/// Space between cells.
pub const GAP: i32 = 6;
/// Lamps just switched flare (on) or glow like embers (off) this long.
pub const TOGGLE_MS: u64 = 160;
/// How far a lit lamp's glow spills onto the panel round its socket.
const GLOW: i32 = 3;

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
            Button::new("new", "NEW", Rect::new(358, 300, 64, 40)),
            sound_button(Rect::new(426, 300, 44, 40)),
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
            Button::new("reset", "RESET", Rect::new(24, 472, 124, 52)),
            Button::new("new", "NEW", Rect::new(156, 472, 124, 52)),
            sound_button(Rect::new(288, 472, 48, 52)),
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
    now_ms: u64,
    /// The cell pressed last and when, so its cross flares.
    pressed: Option<((usize, usize), u64)>,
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
            now_ms: 0,
            pressed: None,
        }
    }

    /// Advance the clock (only the look depends on it).
    pub fn update(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// Whether `cell` was switched by a press less than [`TOGGLE_MS`] ago.
    fn just_toggled(&self, cell: (usize, usize)) -> bool {
        self.pressed.is_some_and(|((row, column), at)| {
            self.now_ms < at + TOGGLE_MS && cross(row, column).any(|c| c == cell)
        })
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
                self.toggle_sound();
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
                    Some(SOUND) => self.toggle_sound(),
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

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("deal");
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
        self.pressed = Some(((row, column), self.now_ms));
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
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        grille(canvas, whole);
        let (x, y) = layout.title_pos;
        logo(canvas, "LIGHTS", (x, y - 13), 3, &palette::LOGO, whole);
        outlined(
            canvas,
            "SWITCH THEM OFF",
            (x, y + 17),
            SAND,
            BLACK,
            1,
            whole,
        );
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
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
            } else {
                draw_button(canvas, button, WHITE);
            }
        }
        self.draw_board(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The steel panel: bevelled, a rivet at every crossing of the gaps,
    /// and a glass lamp sunk in a socket in every cell.
    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        let steel = palette::STEEL;
        fill(canvas, board, board, steel[1]);
        fill(
            canvas,
            Rect::new(board.x, board.y, board.w, 2),
            board,
            steel[2],
        );
        fill(
            canvas,
            Rect::new(board.x, board.y, 2, board.h),
            board,
            steel[2],
        );
        let bottom = Rect::new(board.x, board.y + board.h - 2, board.w, 2);
        fill(canvas, bottom, board, steel[0]);
        let right = Rect::new(board.x + board.w - 2, board.y, 2, board.h);
        fill(canvas, right, board, steel[0]);
        let rivet = Sprite::new(&sprites::RIVET);
        let pitch = layout.cell() + GAP;
        for i in 0..=SIZE as i32 {
            for j in 0..=SIZE as i32 {
                let at = (board.x + GAP / 2 + j * pitch, board.y + GAP / 2 + i * pitch);
                rivet.draw_centered(canvas, at, &palette::RIVET, Default::default(), board);
            }
        }
        for row in 0..SIZE {
            for column in 0..SIZE {
                let rect = layout.cell_rect(row, column);
                let lit = self.puzzle.board[row][column];
                let colors = match (lit, self.just_toggled((row, column))) {
                    (true, true) => palette::FLARE,
                    (true, false) => palette::LIT,
                    (false, true) => palette::EMBER,
                    (false, false) => palette::UNLIT,
                };
                draw_lamp(canvas, rect, lit, &colors, board);
            }
        }
        if self.show_cursor && self.phase == Phase::Playing {
            let (row, column) = self.cursor;
            let rect = layout.cell_rect(row, column);
            let ring = Rect::new(rect.x - 3, rect.y - 3, rect.w + 6, rect.h + 6);
            canvas.outline(ring, palette::CURSOR[0], 3);
            canvas.outline(
                Rect::new(ring.x + 1, ring.y + 1, ring.w - 2, ring.h - 2),
                palette::CURSOR[2],
                1,
            );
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
        dither(canvas, board, Dither::Half, BLACK, board);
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

/// The perforated grille, tiled over `area` from its top-left.
fn grille(canvas: &mut Canvas, area: Rect) {
    let art = Sprite::new(&sprites::GRILLE);
    let (w, h) = art.size();
    for y in (area.y..area.y + area.h).step_by(h as usize) {
        for x in (area.x..area.x + area.w).step_by(w as usize) {
            art.draw(canvas, (x, y), &palette::GRILLE, area);
        }
    }
}

/// A lamp in the cell `rect`: a lit lamp's glow spilling onto the panel,
/// a socket sunk into it (shadowed top and left, a lit lip below and
/// right), and a glass dome in `colors` with a white glint.
fn draw_lamp(canvas: &mut Canvas, rect: Rect, lit: bool, colors: &Palette, area: Rect) {
    if lit {
        let glow = Rect::new(
            rect.x - GLOW,
            rect.y - GLOW,
            rect.w + 2 * GLOW,
            rect.h + 2 * GLOW,
        );
        dither(canvas, glow, Dither::Half, SAND, area);
    }
    let steel = palette::STEEL;
    fill(canvas, rect, area, BLACK);
    fill(
        canvas,
        Rect::new(rect.x + 1, rect.y + rect.h - 1, rect.w - 1, 1),
        area,
        steel[2],
    );
    fill(
        canvas,
        Rect::new(rect.x + rect.w - 1, rect.y + 1, 1, rect.h - 1),
        area,
        steel[2],
    );
    let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 3, rect.h - 3);
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w - 1, 2),
        area,
        steel[0],
    );
    fill(
        canvas,
        Rect::new(rect.x, rect.y, 2, rect.h - 1),
        area,
        steel[0],
    );
    if lit {
        // Light thrown round the bulb inside the socket.
        dither(canvas, inner, Dither::Quarter, AMBER, area);
    }
    let center = center(rect);
    let radius = rect.w / 2 - 7;
    // A dark rim the glass sits in.
    sphere(
        canvas,
        center,
        radius + 2,
        [BLACK, steel[0], steel[1]],
        false,
        area,
    );
    sphere(canvas, center, radius, *colors, false, area);
    let glint = if lit { WHITE } else { DIM };
    let (gx, gy) = (center.0 - radius / 2, center.1 - radius / 2);
    let dot = (radius / 8).max(1);
    fill(canvas, Rect::new(gx, gy, 2 * dot, dot), area, glint);
    fill(canvas, Rect::new(gx, gy + dot, dot, dot), area, glint);
}

#[cfg(test)]
mod tests;
