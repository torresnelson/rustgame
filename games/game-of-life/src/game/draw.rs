//! Drawing Game of Life: the circuit-board field with its fine grid,
//! bold lines and pads, the glowing cells (a newborn spark, a steady
//! glow and a shrinking afterglow where one just died), the HUD with a
//! speed meter, the buttons, and the pattern picker with its logo,
//! preview, legend and blinking prompt. Sprites come from `sprites`,
//! colours from `palette`, the shared pieces from `sandbox_ui::pixel`;
//! everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{CELL, GLOW, PAD};
use sandbox_ui::pixel::banner::plate;
use sandbox_ui::pixel::palette::{
    BLACK, BLUE, DIM, DUSK, GOLD, GREEN, MIDNIGHT, NIGHT, RED, SKY, WHITE,
};
use sandbox_ui::pixel::{Sprite, fill, frame, logo};
use sandbox_ui::widgets::{centered, draw_box, label, title};
use std::sync::LazyLock;

/// Milliseconds per animation tick (about one 60 Hz frame).
const TICK_MS: u64 = 16;
/// From one cell's corner to the next.
const PITCH: i32 = SIZE + GAP;
/// A cell's sprite sits this far inside its slot.
pub const INSET: i32 = 1;
/// A bold grid line every this many cells.
const BOLD_EVERY: i32 = 10;
/// The field: the whole board, frame included.
pub const FIELD: Rect = Rect::new(0, 0, BOARD_SIZE, BOARD_SIZE);
/// The info plate over an empty board.
const INFO_PLATE: Palette = [MIDNIGHT, BLUE, SKY];
/// The picker's pattern list, legend box and prompt line.
const LIST: Rect = Rect::new(4, MENU_TOP - 18, PREVIEW.x - 8, MENU_ROW * 13 + 22);
const LEGEND: Rect = Rect::new(4, 552, PREVIEW.x - 8, 92);
const LEGEND_ROW: i32 = 24;
const PROMPT_Y: i32 = 690;

/// A sprite as rects of one palette letter each (0 `a`, 1 `b`, 2 `c`),
/// a run merged with the same run on the rows below it: a cell then
/// costs about a dozen fills. Built once from the art in `sprites`.
type Runs = Vec<(Rect, usize)>;

fn runs(rows: &[&str]) -> Runs {
    let mut done: Runs = Vec::new();
    let mut open: Runs = Vec::new();
    for (y, line) in rows.iter().enumerate() {
        let y = y as i32;
        let mut next: Runs = Vec::new();
        let bytes = line.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            let start = x;
            while x < bytes.len() && bytes[x] == bytes[start] {
                x += 1;
            }
            let Some(letter) = b"abc".iter().position(|&l| l == bytes[start]) else {
                continue;
            };
            let run = Rect::new(start as i32, y, (x - start) as i32, 1);
            match open
                .iter()
                .position(|(r, l)| *l == letter && r.x == run.x && r.w == run.w)
            {
                Some(i) => {
                    let (mut rect, _) = open.swap_remove(i);
                    rect.h += 1;
                    next.push((rect, letter));
                }
                None => next.push((run, letter)),
            }
        }
        done.append(&mut open);
        open = next;
    }
    done.append(&mut open);
    done
}

/// The cell and afterglow sprites as runs.
static CELL_RUNS: LazyLock<Runs> = LazyLock::new(|| runs(&CELL));
static GLOW_RUNS: LazyLock<[Runs; 2]> = LazyLock::new(|| GLOW.map(|g| runs(&g)));

/// The runs and colours of a cell of age `age` (see [`Ages`]), or
/// `None` for a dark one.
fn cell_runs(age: i8) -> Option<(&'static Runs, Palette)> {
    match age {
        1 => Some((&CELL_RUNS, palette::NEWBORN)),
        a if a > 1 => Some((&CELL_RUNS, palette::STEADY)),
        a if a < 0 => {
            let fade = (AFTERGLOW + a).clamp(0, GLOW.len() as i8 - 1) as usize;
            Some((&GLOW_RUNS[fade], palette::AFTERGLOW))
        }
        _ => None,
    }
}

/// The sprite and colours of a cell of age `age` (see [`Ages`]), or
/// `None` for a dark one.
pub fn cell_look(age: i8) -> Option<(&'static [&'static str], Palette)> {
    match age {
        1 => Some((&CELL, palette::NEWBORN)),
        a if a > 1 => Some((&CELL, palette::STEADY)),
        a if a < 0 => {
            let fade = (AFTERGLOW + a).clamp(0, GLOW.len() as i8 - 1) as usize;
            Some((&GLOW[fade], palette::AFTERGLOW))
        }
        _ => None,
    }
}

/// A catalogue text as the font can draw it: upper case, `%` spelt out.
pub fn shown(text: &str) -> String {
    text.to_uppercase().replace('%', " PCT")
}

/// The top-left of `cell`'s sprite.
fn sprite_at((row, column): Cell) -> (i32, i32) {
    (column * PITCH + INSET, row * PITCH + INSET)
}

/// A small lit square: `b` body, `c` top and left edges, `a` bottom and
/// right edges (plain `b` when too small for edges), clipped to `area`.
fn bead(canvas: &mut Canvas, rect: Rect, colors: &Palette, area: Rect) {
    fill(canvas, rect, area, colors[1]);
    if rect.w < 4 {
        return;
    }
    let Rect { x, y, w, h } = rect;
    fill(canvas, Rect::new(x, y + h - 1, w, 1), area, colors[0]);
    fill(canvas, Rect::new(x + w - 1, y, 1, h), area, colors[0]);
    fill(canvas, Rect::new(x, y, w - 1, 1), area, colors[2]);
    fill(canvas, Rect::new(x, y, 1, h - 1), area, colors[2]);
}

impl Game {
    /// Animation ticks of about 1/60 s, from the clock.
    fn ticks(&self) -> u64 {
        self.now_ms / TICK_MS
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        match &self.screen {
            Screen::Picker { selected } => {
                canvas.fill(BLACK);
                self.draw_menu(canvas, layout, *selected);
            }
            Screen::Board(board) => {
                // The field covers the top; fill only what is under it.
                let below = Rect::new(0, BOARD_SIZE, layout.size.0, layout.size.1 - BOARD_SIZE);
                canvas.fill_rect(below, BLACK);
                self.draw_board(canvas, layout, board);
            }
        }
    }

    fn draw_menu(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let middle = BOARD_SIZE / 2;
        let letters = logo(
            canvas,
            "GAME OF LIFE",
            (middle, 12),
            4,
            &palette::LOGO,
            whole,
        );
        // A glider on each side of the logo.
        for x in [letters.x - 52, letters.x + letters.w + 16] {
            for (i, (row, column)) in [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)]
                .into_iter()
                .enumerate()
            {
                let colors = if i == 0 {
                    palette::NEWBORN
                } else {
                    palette::STEADY
                };
                let at = (x + column * PITCH, 8 + row * PITCH);
                Sprite::new(&CELL).draw(canvas, at, &colors, whole);
            }
        }
        centered(
            canvas,
            "CELLS ARE BORN, LIVE AND FADE",
            (middle, 56),
            DIM,
            1,
        );

        draw_box(canvas, LIST, Some("PATTERNS"));
        for (i, pattern) in CATALOGUE.iter().enumerate() {
            let y = MENU_TOP + i as i32 * MENU_ROW;
            let chosen = i == selected;
            if chosen {
                let row = Rect::new(12, y - 9, PREVIEW.x - 20, MENU_ROW - 2);
                canvas.fill_rect(row, palette::SELECTED);
                canvas.fill_rect(Rect::new(row.x, row.y, row.w, 1), NIGHT);
                Sprite::new(&CELL).draw(canvas, (16, y + 2), &palette::NEWBORN, whole);
            }
            let (name, kind) = if chosen { (WHITE, SKY) } else { (DIM, DIM) };
            label(canvas, &pattern.name.to_uppercase(), (32, y), name, 2);
            label(canvas, &pattern.kind.to_uppercase(), (300, y + 4), kind, 1);
        }

        let pattern = CATALOGUE[selected];
        draw_preview(canvas, pattern);
        for (i, line) in wrap(pattern.description, DESCRIPTION_CHARS)
            .iter()
            .enumerate()
        {
            let y = PREVIEW.y + PREVIEW.h + 16 + i as i32 * DESCRIPTION_ROW;
            label(canvas, &shown(line), (PREVIEW.x, y), WHITE, 2);
        }
        draw_box(canvas, layout.start.rect, None);
        let start = (
            layout.start.rect.x + layout.start.rect.w / 2,
            layout.start.rect.y + layout.start.rect.h / 2,
        );
        centered(canvas, layout.start.label, start, GOLD, layout.label_scale);

        draw_legend(canvas);
        if frame(self.ticks(), 20, 3) != 2 {
            let prompt = if self.web {
                "TAP A PATTERN, THEN START"
            } else {
                "UP/DOWN + ENTER, OR CLICK"
            };
            centered(canvas, prompt, (middle, PROMPT_Y), WHITE, 2);
        }
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout, board: &Board) {
        draw_field(canvas, &board.ages);
        if board.cells.is_empty() {
            let band = Rect::new(PITCH * 3, BOARD_SIZE / 2 - 22, BOARD_SIZE - PITCH * 6, 44);
            plate(canvas, band, INFO_PLATE, None, FIELD);
            let hint = if self.web {
                "TAP CELLS TO DRAW"
            } else {
                "CLICK CELLS TO DRAW"
            };
            title(canvas, hint, (BOARD_SIZE / 2, band.y + 21), WHITE, 2);
        }
        self.draw_status(canvas, board);
        for button in &layout.buttons {
            let (text, color) = match button.action {
                "run" if board.running => ("PAUSE", GOLD),
                "run" => (button.label, GREEN),
                "slower" | "faster" => (button.label, SKY),
                "clear" => (button.label, RED),
                _ => (button.label, WHITE),
            };
            draw_box(canvas, button.rect, None);
            let middle = (
                button.rect.x + button.rect.w / 2,
                button.rect.y + button.rect.h / 2,
            );
            centered(canvas, text, middle, color, layout.label_scale);
        }
    }

    /// The HUD strip under the board: generation, population, speed and
    /// state, a speed meter, the pattern's name and the desktop keys.
    fn draw_status(&self, canvas: &mut Canvas, board: &Board) {
        draw_box(
            canvas,
            Rect::new(2, BOARD_SIZE + 3, BOARD_SIZE - 4, STATUS_HEIGHT - 5),
            None,
        );
        let status = status_text(
            board.generation,
            board.cells.len(),
            SPEEDS[board.speed],
            board.running,
        );
        label(canvas, &status, (12, BOARD_SIZE + 12), WHITE, 2);
        let lit = if board.running { GREEN } else { GOLD };
        for (i, _) in SPEEDS.iter().enumerate() {
            let height = 2 + 2 * i as i32;
            let pip = Rect::new(412 + 6 * i as i32, BOARD_SIZE + 26 - height, 4, height);
            let color = if i <= board.speed { lit } else { DUSK };
            canvas.fill_rect(pip, color);
        }
        let hint = if self.web { "" } else { "SPC N +/- R C ESC" };
        let name = CATALOGUE[board.pattern].name.to_uppercase();
        let width = pixelfont::text_size(hint, 1)
            .0
            .max(pixelfont::text_size(&name, 1).0);
        let x = BOARD_SIZE - 12 - width;
        label(canvas, &name, (x, BOARD_SIZE + 9), SKY, 1);
        label(canvas, hint, (x, BOARD_SIZE + 20), DIM, 1);
    }
}

/// The board: base, fine grid, bold lines with pads where they cross,
/// the frame, then every lit cell from `ages` (one byte per cell).
pub fn draw_field(canvas: &mut Canvas, ages: &Ages) {
    canvas.fill_rect(FIELD, palette::BOARD);
    for k in 1..AMOUNT {
        let line = k * PITCH - GAP;
        let color = if k % BOLD_EVERY == 0 {
            palette::GRID_BOLD
        } else {
            palette::GRID
        };
        canvas.fill_rect(Rect::new(line, 0, GAP, BOARD_SIZE), color);
        canvas.fill_rect(Rect::new(0, line, BOARD_SIZE, GAP), color);
    }
    let pad = Sprite::new(&PAD);
    for i in (BOLD_EVERY..AMOUNT).step_by(BOLD_EVERY as usize) {
        for j in (BOLD_EVERY..AMOUNT).step_by(BOLD_EVERY as usize) {
            let at = (i * PITCH - GAP - 1, j * PITCH - GAP - 1);
            pad.draw(canvas, at, &palette::PAD, FIELD);
        }
    }
    canvas.outline(FIELD, palette::FRAME, 1);
    // Every sprite lies inside its slot, so the runs need no clipping.
    for (cell, age) in ages.lit() {
        if let Some((runs, colors)) = cell_runs(age) {
            let (x, y) = sprite_at(cell);
            for &(r, letter) in runs {
                canvas.fill_rect(Rect::new(x + r.x, y + r.y, r.w, r.h), colors[letter]);
            }
        }
    }
}

/// The selected pattern in a box, its cells as small lit beads.
fn draw_preview(canvas: &mut Canvas, pattern: &Pattern) {
    draw_box(canvas, PREVIEW, Some("PREVIEW"));
    let inner = Rect::new(PREVIEW.x + 4, PREVIEW.y + 4, PREVIEW.w - 8, PREVIEW.h - 8);
    canvas.fill_rect(inner, palette::BOARD);
    let (cx, cy) = (PREVIEW.x + PREVIEW.w / 2, PREVIEW.y + PREVIEW.h / 2);
    let cells = pattern.cells();
    if cells.is_empty() {
        let text = if pattern.kind == "random" {
            "RANDOM"
        } else {
            "EMPTY"
        };
        centered(canvas, text, (cx, cy), DIM, 2);
        return;
    }
    let (height, width) = pattern.size();
    let cell = ((PREVIEW.w - 20).div_euclid(height.max(width))).clamp(2, 20);
    let (left, top) = (
        cx - (width * cell).div_euclid(2),
        cy - (height * cell).div_euclid(2),
    );
    for (r, c) in cells {
        let rect = Rect::new(left + c * cell, top + r * cell, cell - 1, cell - 1);
        bead(canvas, rect, &palette::STEADY, inner);
    }
}

/// What the cell shades mean: a sprite and a word each.
fn draw_legend(canvas: &mut Canvas) {
    draw_box(canvas, LEGEND, Some("CELLS"));
    let rows = [(1, "NEWBORN"), (2, "ALIVE"), (-AFTERGLOW, "JUST DIED")];
    for (i, (age, text)) in rows.into_iter().enumerate() {
        let y = LEGEND.y + 12 + i as i32 * LEGEND_ROW;
        if let Some((sprite, colors)) = cell_look(age) {
            let look = sandbox_ui::pixel::Look::scaled(2);
            Sprite::new(sprite).draw_as(canvas, (16, y), &colors, look, LEGEND);
        }
        label(canvas, text, (48, y + 3), WHITE, 2);
    }
}

/// Every sprite with its frames, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("CELL", vec![&CELL[..]]),
        ("GLOW", GLOW.iter().map(|f| &f[..]).collect()),
        ("PAD", vec![&PAD[..]]),
    ]
}

/// Every fixed text the screens draw, for tests.
#[cfg(test)]
pub const TEXTS: [&str; 13] = [
    "GAME OF LIFE",
    "CELLS ARE BORN, LIVE AND FADE",
    "PATTERNS",
    "PREVIEW",
    "CELLS",
    "NEWBORN",
    "ALIVE",
    "JUST DIED",
    "TAP A PATTERN, THEN START",
    "UP/DOWN + ENTER, OR CLICK",
    "TAP CELLS TO DRAW",
    "CLICK CELLS TO DRAW",
    "SPC N +/- R C ESC",
];
