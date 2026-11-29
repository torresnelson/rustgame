//! Drawing Four in a Row: a wooden table, a bevelled blue board whose
//! holes show the discs behind its face, discs with rims and a raised
//! middle that bounce as they land, a glowing winning line, result
//! banners and the title menu. Nothing here changes the game.

use pixelfont::Rect;
use sandbox_ui::pixel::banner::{opening, plate};
use sandbox_ui::pixel::paint::{fill, hash};
use sandbox_ui::pixel::palette::{BLACK, GOLD, GREEN, RED as LOSS, WHITE};
use sandbox_ui::pixel::{Look, Sprite, frame, logo, outlined};
use sandbox_ui::widgets::{DIM, center, centered, draw_box, draw_button, fill_capsule, label};

use super::*;
use crate::palette::{self, Palette, flash};
use crate::sprites::{ART_SCALE, DISC, FACE};

/// A board hole's side on screen (the face sprite at [`ART_SCALE`]).
const HOLE: i32 = FACE.len() as i32 * ART_SCALE;
/// Table planks, in pixels.
const PLANK: i32 = 20;
/// The board's shadow on the table, down and right.
const SHADOW: i32 = 4;
/// How far a landed disc springs back up, steps after it lands.
const BOUNCE: [i32; 6] = [0, 4, 6, 4, 2, 0];
/// Steps for a result banner to open.
const BANNER_GROW: u64 = 8;

/// A disc's colours.
fn disc_palette(player: Player) -> Palette {
    match player {
        Player::One => palette::RED_DISC,
        Player::Two => palette::YELLOW_DISC,
    }
}

/// The whole canvas.
fn screen(layout: &Layout) -> Rect {
    Rect::new(0, 0, layout.size.0, layout.size.1)
}

fn round((x, y): (f32, f32)) -> (i32, i32) {
    (x.round() as i32, y.round() as i32)
}

/// A disc centred on `at`, clipped to `area`.
fn draw_disc(canvas: &mut Canvas, at: (i32, i32), colors: Palette, area: Rect) {
    Sprite::new(&DISC).draw_centered(canvas, at, &colors, Look::scaled(ART_SCALE), area);
}

/// Dark planks with seams, joints and a little grain, the same every
/// frame.
fn draw_table(canvas: &mut Canvas, layout: &Layout) {
    let area = screen(layout);
    let [seam, wood, knot] = palette::TABLE;
    fill(canvas, area, area, wood);
    let (w, h) = layout.size;
    for (i, y) in (0..h).step_by(PLANK as usize).enumerate() {
        let i = i as i64;
        fill(canvas, Rect::new(0, y, w, 1), area, seam);
        let joint = (hash(i, 0, 1) * w as f32) as i32;
        for x in [joint, (joint + w / 2) % w] {
            fill(canvas, Rect::new(x, y, 1, PLANK), area, seam);
        }
        for k in 0..5 {
            let x = (hash(i, k, 2) * w as f32) as i32;
            let gy = y + 4 + (hash(i, k, 3) * (PLANK - 8) as f32) as i32;
            let len = 16 + (hash(i, k, 4) * 48.0) as i32;
            fill(canvas, Rect::new(x, gy, len, 1), area, seam);
        }
        let x = (hash(i, 9, 5) * w as f32) as i32;
        fill(canvas, Rect::new(x, y + PLANK / 2 - 1, 3, 2), area, knot);
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_table(canvas, layout);
        match self.screen {
            Screen::Menu { selected } => self.draw_menu(canvas, layout, selected),
            Screen::Play => self.draw_play(canvas, layout),
        }
    }

    /// The title menu: logo, tagline, a stack of discs on each side, one
    /// boxed row per mode with the record, and a blinking prompt.
    fn draw_menu(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let area = screen(layout);
        let middle = layout.size.0 / 2;
        let scale = layout.menu_title_scale;
        let top = layout.menu_title_y - pixelfont::GLYPH_HEIGHT * scale / 2;
        logo(
            canvas,
            "FOUR IN A ROW",
            (middle, top),
            scale,
            &palette::LOGO,
            area,
        );
        let tagline_y = top + pixelfont::GLYPH_HEIGHT * scale + 14;
        centered(
            canvas,
            "LINE UP FOUR TO WIN",
            (middle, tagline_y),
            palette::TAGLINE,
            1,
        );
        self.draw_decor(canvas, layout);
        for (i, (rect, mode)) in layout.menu_buttons.iter().zip(MODES).enumerate() {
            draw_box(canvas, *rect, None);
            let (x, y) = center(*rect);
            let marker = (rect.x + 20, y);
            let colors = if i == selected {
                canvas.outline(*rect, GOLD, 1);
                palette::RED_DISC
            } else {
                palette::UNLIT
            };
            Sprite::new(&DISC).draw_centered(canvas, marker, &colors, Look::PLAIN, area);
            let color = if i == selected { GOLD } else { WHITE };
            centered(canvas, mode.name(), (x, y - 8), color, 2);
            let detail = match mode {
                Mode::Computer(difficulty) => {
                    let r = self.records[difficulty.index()];
                    format!("VS COMPUTER  W {}  L {}  D {}", r.wins, r.losses, r.draws)
                }
                Mode::TwoPlayers => "TAKE TURNS ON ONE SCREEN".to_owned(),
            };
            centered(canvas, &detail, (x, y + 12), DIM, 1);
        }
        if (self.frames / 30) % 3 != 2 {
            let hint = if self.web {
                "TAP TO PLAY"
            } else {
                "1-4 OR CLICK TO PLAY"
            };
            centered(canvas, hint, (middle, layout.menu_hint_y), WHITE, 2);
        }
    }

    /// Discs stacked beside the menu (landscape) or in a row above it
    /// (portrait), red and yellow in turn.
    fn draw_decor(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = screen(layout);
        let (w, _) = layout.size;
        let first = layout.menu_buttons[0];
        let look = Look::scaled(ART_SCALE);
        let pitch = DISC.len() as i32 * ART_SCALE + 4;
        let spots: Vec<(i32, i32)> = if first.x >= 2 * pitch {
            let last = layout.menu_buttons[3];
            let bottom = last.y + last.h - pitch / 2;
            (0..4)
                .flat_map(|k| {
                    [
                        (first.x / 2, bottom - k * pitch),
                        (w - first.x / 2, bottom - k * pitch),
                    ]
                })
                .collect()
        } else {
            let y = layout.menu_title_y - 56;
            (0..5).map(|k| (w / 2 + (k - 2) * pitch, y)).collect()
        };
        for (k, at) in spots.into_iter().enumerate() {
            let colors = if k % 2 == 0 {
                palette::RED_DISC
            } else {
                palette::YELLOW_DISC
            };
            Sprite::new(&DISC).draw_centered(canvas, at, &colors, look, area);
        }
    }

    /// Whose turn or who won, in their colour.
    pub(super) fn status_text(&self) -> (&'static str, &'static str, Rgb) {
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
        let area = screen(layout);
        let scale = layout.title_scale;
        let (x, y) = layout.title_pos;
        let top = y - pixelfont::GLYPH_HEIGHT * scale / 2;
        logo(
            canvas,
            "FOUR IN A ROW",
            (x, top),
            scale,
            &palette::LOGO,
            area,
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
                label(canvas, line, (x, y + i as i32 * 10), palette::HELP, 1);
            }
        }
        self.draw_board(canvas, layout);
        self.draw_result(canvas, layout);
    }

    /// The board: its shadow and bevelled frame, the hollow behind it,
    /// the discs, then the face with its holes over them, and the
    /// winning line on top.
    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let all = screen(layout);
        let board = layout.board;
        let cell = cell_size(layout);
        let outer = Rect::new(
            board.x - FRAME,
            board.y - FRAME,
            board.w + 2 * FRAME,
            board.h + 2 * FRAME,
        );
        let [dark, face, light] = palette::BOARD;
        let shadow = Rect::new(outer.x + SHADOW, outer.y + SHADOW, outer.w, outer.h);
        fill(canvas, shadow, all, BLACK);
        fill(canvas, outer, all, face);
        fill(canvas, Rect::new(outer.x, outer.y, outer.w, 1), all, light);
        fill(canvas, Rect::new(outer.x, outer.y, 1, outer.h), all, light);
        let bottom = Rect::new(outer.x, outer.y + outer.h - 2, outer.w, 2);
        fill(canvas, bottom, all, dark);
        let right = Rect::new(outer.x + outer.w - 2, outer.y, 2, outer.h);
        fill(canvas, right, all, dark);
        fill(canvas, board, all, palette::HOLLOW);

        // The discs, behind the face. The cursor row is open above it.
        let open = Rect::new(board.x, board.y - cell, board.w, board.h + cell);
        if self.human_turn() {
            let (x, y) = round(disc_center(layout, self.cursor, -1.0));
            let bob = frame(self.frames, 16, 2) as i32 * ART_SCALE;
            draw_disc(canvas, (x, y - bob), disc_palette(self.board.turn()), open);
        }
        let falling = self.falling.map(|f| f.cell);
        let lit = (self.frames / FLASH_STEPS).is_multiple_of(2) && self.falling.is_none();
        for column in 0..COLUMNS {
            for row in 0..ROWS {
                let cell = (column, row);
                let Some(player) = self.board.get(cell) else {
                    continue;
                };
                if Some(cell) == falling {
                    continue;
                }
                let (x, y) = round(disc_center(layout, column, (ROWS - 1 - row) as f32));
                let colors = disc_palette(player);
                let won = self.board.winning().contains(&cell);
                let colors = if lit && won { flash(colors) } else { colors };
                draw_disc(canvas, (x, y - self.bounce(cell)), colors, board);
            }
        }
        if let Some(f) = self.falling {
            let at = round(disc_center(layout, f.cell.0, f.y.min(f.target())));
            draw_disc(canvas, at, disc_palette(f.player), open);
        }

        // The face: strips between the holes, then each hole's lip.
        let margin = (cell - HOLE) / 2;
        for j in 0..=ROWS as i32 {
            let strip = Rect::new(board.x, board.y + j * cell - margin, board.w, 2 * margin);
            fill(canvas, strip, board, face);
        }
        for i in 0..=COLUMNS as i32 {
            let strip = Rect::new(board.x + i * cell - margin, board.y, 2 * margin, board.h);
            fill(canvas, strip, board, face);
        }
        let hole = Sprite::new(&FACE);
        for column in 0..COLUMNS {
            for row in 0..ROWS {
                let at = round(disc_center(layout, column, row as f32));
                hole.draw_centered(canvas, at, &palette::BOARD, Look::scaled(ART_SCALE), board);
            }
        }
        if self.falling.is_none() {
            self.draw_line(canvas, layout, lit);
        }
    }

    /// Pixels a resting disc is lifted, just after it landed.
    fn bounce(&self, cell: Cell) -> i32 {
        match self.landed {
            Some((at, step)) if at == cell => {
                let age = self.frames.saturating_sub(step) as usize;
                BOUNCE.get(age).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// A glowing bar joining the winning discs, brighter while they
    /// flash.
    fn draw_line(&self, canvas: &mut Canvas, layout: &Layout, lit: bool) {
        let [glow, core] = if lit {
            palette::GLOW_ON
        } else {
            palette::GLOW_OFF
        };
        let winning = self.board.winning();
        let place = |(column, row): Cell| disc_center(layout, column, (ROWS - 1 - row) as f32);
        for (i, &a) in winning.iter().enumerate() {
            for &b in &winning[i + 1..] {
                let near = a.0.abs_diff(b.0) <= 1 && a.1.abs_diff(b.1) <= 1;
                if near {
                    fill_capsule(canvas, place(a), place(b), 4.0, glow);
                }
            }
        }
        for (i, &a) in winning.iter().enumerate() {
            for &b in &winning[i + 1..] {
                let near = a.0.abs_diff(b.0) <= 1 && a.1.abs_diff(b.1) <= 1;
                if near {
                    fill_capsule(canvas, place(a), place(b), 2.0, core);
                }
            }
        }
    }

    /// A banner in the cursor row once a game is over: who won, and how
    /// to start the next one.
    fn draw_result(&self, canvas: &mut Canvas, layout: &Layout) {
        let status = self.board.status();
        if status == Status::Playing || self.falling.is_some() {
            return;
        }
        let board = layout.board;
        let cell = cell_size(layout);
        let area = Rect::new(board.x, board.y - cell + 2, board.w, cell - FRAME - 4);
        let age = self.frames.saturating_sub(self.ended);
        let (band, open) = opening(area, area.y, area.h, age, BANNER_GROW);
        let (_, text, _) = self.status_text();
        let colors = match status {
            Status::Won(player) if self.mode == Mode::TwoPlayers => disc_palette(player),
            Status::Won(player) if self.is_computer(player) => palette::LOSE_PLATE,
            Status::Won(_) => palette::WIN_PLATE,
            _ => palette::DRAW_PLATE,
        };
        plate(canvas, band, colors, None, area);
        if !open {
            return;
        }
        let (x, _) = center(area);
        outlined(canvas, text, (x, area.y + 11), WHITE, BLACK, 2, area);
        let hint = if self.web {
            "TAP FOR THE NEXT GAME"
        } else {
            "ENTER: NEXT GAME"
        };
        outlined(canvas, hint, (x, area.y + 25), WHITE, BLACK, 1, area);
    }
}
