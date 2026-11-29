//! Merge screens with no engine code: the board, the goal reached and no
//! moves left. `main.rs` feeds it input events and the clock and shows what
//! [`Game::draw`] paints.

use merge_core::{Direction, Puzzle, SIZE, merges, value};
use pixelfont::Rect;
use sandbox_ui::pixel::palette::{BLACK, LAVENDER, WHITE};
use sandbox_ui::pixel::{Dither, Look, Sprite, dither, fill, frame, logo, outlined};
use sandbox_ui::widgets::{DIM, GOLD, center, centered, draw_box, draw_button, label};
use sandbox_ui::{Canvas, PointerId, Rgb};
use touch::{Button, SWIPE_DISTANCE, Swipe, button_at, swipe};

use crate::palette::{self, Palette};
use crate::sprites;

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "merge.best";
/// Space between tiles.
pub const GAP: i32 = 8;
/// A new tile grows in, and a merged one pops, over this long.
pub const POP_MS: u64 = 120;
/// How far a merged tile swells past its slot while it pops.
const SWELL: i32 = 3;
/// Width of the board's raised frame.
const FRAME: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    New,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Playing,
    /// The 2048 tile is on the board; any input goes on playing.
    Goal,
    /// No move is left.
    Over,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    pub board: Rect,
    pub title_pos: (i32, i32),
    /// SCORE and BEST.
    pub stat_boxes: [Rect; 2],
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// The box round the help and the tile ramp.
    pub panel: Rect,
}

impl Layout {
    pub fn tile(&self) -> i32 {
        (self.board.w - GAP * (SIZE as i32 + 1)) / SIZE as i32
    }

    pub fn tile_rect(&self, row: usize, column: usize) -> Rect {
        let tile = self.tile();
        Rect::new(
            self.board.x + GAP + column as i32 * (tile + GAP),
            self.board.y + GAP + row as i32 * (tile + GAP),
            tile,
            tile,
        )
    }
}

pub fn landscape() -> Layout {
    Layout {
        size: (480, 360),
        board: Rect::new(16, 16, 328, 328),
        title_pos: (414, 30),
        stat_boxes: [Rect::new(358, 64, 112, 44), Rect::new(358, 124, 112, 44)],
        buttons: vec![Button::new("new", "NEW", Rect::new(358, 300, 112, 40))],
        help: &["ARROWS: SLIDE", "SWIPE: SLIDE", "N: NEW GAME", "GOAL: 2048"],
        help_pos: (366, 194),
        panel: Rect::new(358, 182, 112, 106),
    }
}

pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        board: Rect::new(12, 80, 336, 336),
        title_pos: (70, 34),
        stat_boxes: [Rect::new(150, 12, 95, 44), Rect::new(255, 12, 95, 44)],
        buttons: vec![Button::new("new", "NEW", Rect::new(110, 444, 140, 52))],
        help: &[
            "SWIPE TO SLIDE THE TILES.",
            "EQUAL TILES MERGE.",
            "MAKE A 2048!",
        ],
        help_pos: (30, 530),
        panel: Rect::new(12, 512, 336, 112),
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

/// A tile's colours for an exponent.
pub fn tile_palette(exponent: u8) -> Palette {
    palette::TILES
        .get(usize::from(exponent).wrapping_sub(1))
        .copied()
        .unwrap_or(palette::BEYOND)
}

/// Biggest pixel font scale that fits `text` in a tile `size` wide.
pub fn number_scale(text: &str, size: i32) -> i32 {
    (1..=4)
        .rev()
        .find(|&scale| pixelfont::text_size(text, scale).0 + 2 * scale <= size - 8)
        .unwrap_or(1)
}

/// A pointer pressed on the screen; one swipe per press.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    start: (i32, i32),
    used: bool,
}

pub struct Game {
    pub web: bool,
    pub puzzle: Puzzle,
    pub best: u32,
    pub phase: Phase,
    /// Played on past the goal.
    pub kept_going: bool,
    rng: fastrand::Rng,
    now_ms: u64,
    moved_ms: u64,
    /// Cells holding a tile merged by the last slide (they pop).
    merged: Vec<(usize, usize)>,
    presses: Vec<Press>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            puzzle: Puzzle::new(&mut rng),
            best,
            phase: Phase::Playing,
            kept_going: false,
            rng,
            now_ms: 0,
            moved_ms: 0,
            merged: Vec::new(),
            presses: Vec::new(),
        }
    }

    pub fn update(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Up) => self.slide(Direction::Up),
            Event::Key(Key::Down) => self.slide(Direction::Down),
            Event::Key(Key::Left) => self.slide(Direction::Left),
            Event::Key(Key::Right) => self.slide(Direction::Right),
            Event::Key(Key::Enter) => {
                match self.phase {
                    Phase::Goal => self.keep_going(),
                    Phase::Over => self.new_game(),
                    Phase::Playing => {}
                }
                Outcome::Continue
            }
            Event::Key(Key::New) => {
                self.new_game();
                Outcome::Continue
            }
            Event::Key(Key::Escape) if !self.web => Outcome::Quit,
            Event::Key(Key::Escape) => Outcome::Continue,
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                if button_at(&layout.buttons, pos) == Some("new") {
                    self.new_game();
                    return Outcome::Continue;
                }
                if self.phase == Phase::Goal {
                    self.keep_going();
                }
                self.presses.push(Press {
                    id,
                    start: pos,
                    used: false,
                });
                Outcome::Continue
            }
            Event::Move { id, pos } => {
                let found = self
                    .presses
                    .iter_mut()
                    .find(|p| p.id == id && !p.used)
                    .and_then(|press| {
                        let found = swipe(press.start, pos, SWIPE_DISTANCE);
                        press.used = found.is_some();
                        found
                    });
                match found {
                    Some(way) => self.slide(direction(way)),
                    None => Outcome::Continue,
                }
            }
            Event::Release { id } => {
                self.presses.retain(|p| p.id != id);
                Outcome::Continue
            }
        }
    }

    fn keep_going(&mut self) {
        self.phase = Phase::Playing;
        self.kept_going = true;
    }

    fn new_game(&mut self) {
        self.puzzle = Puzzle::new(&mut self.rng);
        self.phase = Phase::Playing;
        self.kept_going = false;
        self.moved_ms = self.now_ms;
        self.merged.clear();
    }

    fn slide(&mut self, direction: Direction) -> Outcome {
        match self.phase {
            Phase::Over => return Outcome::Continue,
            Phase::Goal => self.keep_going(),
            Phase::Playing => {}
        }
        let merged = merges(&self.puzzle.board, direction);
        if !self.puzzle.play(direction, &mut self.rng) {
            return Outcome::Continue;
        }
        self.merged = merged;
        self.moved_ms = self.now_ms;
        if self.puzzle.reached_goal() && !self.kept_going {
            self.phase = Phase::Goal;
        } else if self.puzzle.over() {
            self.phase = Phase::Over;
        }
        if self.puzzle.score > self.best {
            self.best = self.puzzle.score;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        backdrop(canvas, whole);
        let (x, y) = layout.title_pos;
        logo(canvas, "MERGE", (x, y - 11), 3, &palette::LOGO, whole);
        outlined(
            canvas,
            "SLIDE + MERGE",
            (x, y + 21),
            LAVENDER,
            BLACK,
            1,
            whole,
        );
        let stats = [("SCORE", self.puzzle.score), ("BEST", self.best)];
        for (rect, (name, number)) in layout.stat_boxes.iter().zip(stats) {
            draw_box(canvas, *rect, Some(name));
            let (x, y) = center(*rect);
            let text = number.to_string();
            let scale = if text.len() > 6 { 1 } else { 2 };
            centered(canvas, &text, (x, y + 2), WHITE, scale);
        }
        self.draw_panel(canvas, layout);
        for button in &layout.buttons {
            draw_button(canvas, button, WHITE);
        }
        self.draw_board(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The help in a box, with the ramp of tile colours under it.
    fn draw_panel(&self, canvas: &mut Canvas, layout: &Layout) {
        let panel = layout.panel;
        draw_box(canvas, panel, Some("HOW TO"));
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 16), DIM, 1);
        }
        let count = palette::TILES.len() as i32;
        let pitch = ((panel.w - 16) / count).min(18);
        let left = panel.x + (panel.w - pitch * count) / 2 + 1;
        let top = panel.y + panel.h - 8 - pitch;
        for (i, colors) in palette::TILES.iter().enumerate() {
            let swatch = Rect::new(left + i as i32 * pitch, top, pitch - 2, pitch - 2);
            draw_tile(canvas, swatch, colors, panel);
        }
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        raised_frame(canvas, board, &palette::FRAME);
        let tray = inset(board, FRAME);
        fill(canvas, tray, board, palette::TRAY[1]);
        dither(
            canvas,
            Rect::new(tray.x, tray.y, tray.w, 2),
            Dither::Half,
            BLACK,
            tray,
        );
        for row in 0..SIZE {
            for column in 0..SIZE {
                draw_slot(canvas, layout.tile_rect(row, column));
            }
        }
        let elapsed = self.now_ms.saturating_sub(self.moved_ms);
        let popping = elapsed < POP_MS;
        let mut sparks = Vec::new();
        for row in 0..SIZE {
            for column in 0..SIZE {
                let exponent = self.puzzle.board[row][column];
                if exponent == 0 {
                    continue;
                }
                let mut rect = layout.tile_rect(row, column);
                if popping && self.puzzle.spawned == Some((row, column)) {
                    // Grows in from half its size.
                    let shrink = (rect.w / 4) as u64 * (POP_MS - elapsed) / POP_MS;
                    rect = inset(rect, shrink as i32);
                } else if popping && self.merged.contains(&(row, column)) {
                    rect = inset(rect, -SWELL);
                    sparks.push(rect);
                }
                draw_tile(canvas, rect, &tile_palette(exponent), board);
                let text = value(exponent).to_string();
                let scale = number_scale(&text, rect.w);
                let area = outlined(canvas, &text, center(rect), WHITE, BLACK, scale, board);
                debug_assert!(area.w <= rect.w, "{text} overflows its tile");
            }
        }
        let spark = Sprite::new(&sprites::SPARK[frame(elapsed, POP_MS / 2, 2)]);
        for rect in sparks {
            let corners = [
                (rect.x, rect.y),
                (rect.x + rect.w, rect.y),
                (rect.x, rect.y + rect.h),
                (rect.x + rect.w, rect.y + rect.h),
            ];
            for at in corners {
                spark.draw_centered(canvas, at, &palette::SPARK, Look::scaled(2), board);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let lines: [(&str, Rgb); 2] = match self.phase {
            Phase::Playing => return,
            Phase::Goal => [("YOU MADE 2048!", GOLD), ("TAP TO KEEP GOING", WHITE)],
            Phase::Over => [("NO MOVES LEFT", GOLD), ("TAP NEW TO RETRY", WHITE)],
        };
        let board = layout.board;
        let tray = inset(board, FRAME);
        dither(canvas, tray, Dither::Half, BLACK, tray);
        let rect = Rect::new(board.x + 12, board.y + board.h / 2 - 34, board.w - 24, 68);
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        centered(canvas, lines[0].0, (x, y - 12), lines[0].1, 2);
        centered(canvas, lines[1].0, (x, y + 14), lines[1].1, 2);
    }
}

/// `rect` shrunk by `by` on every side (grown when `by` is negative).
fn inset(rect: Rect, by: i32) -> Rect {
    Rect::new(rect.x + by, rect.y + by, rect.w - 2 * by, rect.h - 2 * by)
}

/// The diamond backdrop, tiled over `area` from its top-left.
fn backdrop(canvas: &mut Canvas, area: Rect) {
    let art = Sprite::new(&sprites::BACKDROP);
    let (w, h) = art.size();
    for y in (area.y..area.y + area.h).step_by(h as usize) {
        for x in (area.x..area.x + area.w).step_by(w as usize) {
            art.draw(canvas, (x, y), &palette::BACKDROP, area);
        }
    }
}

/// A raised frame [`FRAME`] pixels wide round the edge of `rect`: lit top
/// and left, shaded bottom and right, and a groove where the tray sinks.
fn raised_frame(canvas: &mut Canvas, rect: Rect, colors: &Palette) {
    let r = rect;
    fill(canvas, r, r, colors[1]);
    fill(canvas, Rect::new(r.x, r.y, r.w, 2), r, colors[2]);
    fill(canvas, Rect::new(r.x, r.y, 2, r.h), r, colors[2]);
    fill(canvas, Rect::new(r.x, r.y + r.h - 2, r.w, 2), r, colors[0]);
    fill(canvas, Rect::new(r.x + r.w - 2, r.y, 2, r.h), r, colors[0]);
    let groove = inset(r, FRAME - 1);
    fill(canvas, groove, r, colors[0]);
    let bottom = Rect::new(groove.x, groove.y + groove.h - 1, groove.w, 1);
    fill(canvas, bottom, r, colors[2]);
    let right = Rect::new(groove.x + groove.w - 1, groove.y, 1, groove.h);
    fill(canvas, right, r, colors[2]);
}

/// An empty slot sunk into the tray: shadow on its top and left edges.
fn draw_slot(canvas: &mut Canvas, r: Rect) {
    fill(canvas, r, r, palette::TRAY[0]);
    fill(canvas, Rect::new(r.x, r.y, r.w, 1), r, BLACK);
    fill(canvas, Rect::new(r.x, r.y, 1, r.h), r, BLACK);
    fill(
        canvas,
        Rect::new(r.x + 1, r.y + r.h - 1, r.w - 1, 1),
        r,
        palette::TRAY[2],
    );
    fill(
        canvas,
        Rect::new(r.x + r.w - 1, r.y + 1, 1, r.h - 1),
        r,
        palette::TRAY[2],
    );
}

/// A chunky tile in `colors`, clipped to `area`: a drop shadow, clipped
/// corners, lit top and left, shaded bottom and right, a white glint.
pub fn draw_tile(canvas: &mut Canvas, r: Rect, colors: &Palette, area: Rect) {
    let k = (r.w / 16).clamp(1, 4);
    let drop = k.min(2);
    fill(
        canvas,
        Rect::new(r.x + drop, r.y + drop, r.w, r.h),
        area,
        BLACK,
    );
    let rows = Rect::new(r.x + 1, r.y, r.w - 2, r.h);
    let columns = Rect::new(r.x, r.y + 1, r.w, r.h - 2);
    fill(canvas, rows, area, colors[1]);
    fill(canvas, columns, area, colors[1]);
    fill(canvas, Rect::new(rows.x, r.y, rows.w, k), area, colors[2]);
    fill(
        canvas,
        Rect::new(r.x, columns.y, k, columns.h),
        area,
        colors[2],
    );
    let (right, bottom) = (r.x + r.w - k, r.y + r.h - k);
    fill(
        canvas,
        Rect::new(rows.x, bottom, rows.w, k),
        area,
        colors[0],
    );
    fill(
        canvas,
        Rect::new(right, columns.y, k, columns.h),
        area,
        colors[0],
    );
    if r.w >= 16 {
        let thin = (k / 2).max(1);
        fill(
            canvas,
            Rect::new(r.x + 2, r.y + 1, 2 * k, thin),
            area,
            WHITE,
        );
        fill(
            canvas,
            Rect::new(r.x + 1, r.y + 2, thin, 2 * k),
            area,
            WHITE,
        );
    }
}

#[cfg(test)]
mod tests;
