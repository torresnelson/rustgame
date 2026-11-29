//! Drawing Minesweeper: the studded backdrop, the brass-framed board of
//! raised tiles that sink in when opened, outlined numbers, waving flags,
//! mines with lit fuses, the blast on the mine that went off and the
//! others showing one by one, the HUD panels, the banners and the menu.
//! Sprites come from `sprites`, colours from `palette`, the shared pieces
//! from `sandbox_ui::pixel`; everything on the board is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    CLOCK, CLOTH, CROSS, FLAG_BOX, FUSE, FUSE_AT, MINE_BOX, PLATE, POLE, SHELL, SHELL_AT, SPARK,
    SPARK_AT, STUD,
};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, flash, solid};
use sandbox_ui::pixel::{Burst, Look, Palette, Sprite, banner, fill, frame, logo, outlined};

/// Milliseconds per animation tick (about one 60 Hz frame).
const TICK_MS: u64 = 16;
/// The blast on the mine that went off lasts this many ticks.
const BURST_TICKS: u32 = 36;
/// After a loss the other mines show one ring of cells at a time, this
/// many milliseconds apart, out from the one that went off.
const REVEAL_MS: u64 = 45;
/// A mine flashes this long as it shows.
const FLASH_MS: u64 = 96;
/// The banner waits this long after a loss (the blast goes first), and
/// opens over this many ticks.
const BANNER_DELAY_MS: u64 = 600;
const BANNER_GROW: u64 = 8;
const BANNER_HEIGHT: i32 = 48;
/// The brass frame round the board, in pixels.
pub const FRAME: i32 = 5;
/// The numbers as text, so drawing a cell allocates nothing.
const DIGITS: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

/// Art pixels per sprite pixel on cells of `cell` pixels.
pub fn art_scale(cell: i32) -> i32 {
    if cell >= 28 { 2 } else { 1 }
}

/// Font scale of the numbers on cells of `cell` pixels.
pub fn number_scale(cell: i32) -> i32 {
    if cell >= 28 { 3 } else { 2 }
}

/// Bevel width of a tile of `cell` pixels.
fn bevel(cell: i32) -> i32 {
    if cell >= 28 { 3 } else { 2 }
}

impl Game {
    /// Animation ticks of about 1/60 s, from the clock.
    fn ticks(&self) -> u64 {
        self.now_ms / TICK_MS
    }

    /// Milliseconds since the board was won or lost, if it was.
    fn since_end(&self) -> Option<u64> {
        let end = self
            .ended_ms
            .filter(|_| self.field.status != Status::Playing)?;
        Some(self.now_ms.saturating_sub(end))
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_backdrop(canvas, layout.size);
        match self.screen {
            Screen::Menu { selected } => self.draw_menu(canvas, layout, selected),
            Screen::Play => self.draw_play(canvas, layout),
        }
    }

    /// The title screen: the logo, a tagline, a box per board with its
    /// best time, a legend and a blinking prompt.
    fn draw_menu(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let middle = layout.size.0 / 2;
        let top = (middle, layout.menu_title_y);
        logo(
            canvas,
            "MINESWEEPER",
            top,
            layout.logo_scale,
            &palette::LOGO,
            whole,
        );
        let tagline = "READ THE NUMBERS, FLAG THE MINES";
        centered(canvas, tagline, (middle, layout.tagline_y), master::MINT, 1);
        let ticks = self.ticks();
        for (i, (rect, difficulty)) in layout.menu_buttons.iter().zip(DIFFICULTIES).enumerate() {
            draw_box(canvas, *rect, None);
            let (x, y) = center(*rect);
            let color = if i == selected { GOLD } else { WHITE };
            let name = centered(canvas, difficulty.name, (x, y - 8), color, 2);
            if i == selected {
                let at = Rect::new(name.x - 20, name.y - 3, FLAG_BOX, FLAG_BOX);
                draw_flag(canvas, at, frame(ticks, 12, 2), whole);
                let at = Rect::new(name.x + name.w + 8, name.y - 3, FLAG_BOX, FLAG_BOX);
                draw_flag(canvas, at, frame(ticks + 6, 12, 2), whole);
            }
            let best = match self.bests[i] {
                0 => "-".to_owned(),
                seconds => format!("{seconds}S"),
            };
            let detail = format!(
                "{}X{}, {} MINES, BEST {best}",
                difficulty.columns, difficulty.rows, difficulty.mines
            );
            centered(canvas, &detail, (x, y + 12), DIM, 1);
        }
        self.draw_legend(canvas, layout);
        if (ticks / 30) % 3 != 2 {
            let hint = if self.web {
                "TAP A BOARD TO PLAY"
            } else {
                "1, 2, 3 OR CLICK TO PLAY"
            };
            centered(canvas, hint, (middle, layout.menu_hint_y), WHITE, 2);
        }
    }

    /// What the things on the board mean: a number, a flag, a mine.
    fn draw_legend(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let size = 16;
        let lines = ["MINES AROUND", "FLAG A MINE", "DON'T DIG ONE"];
        for (i, ((x, y), line)) in layout.legend.into_iter().zip(lines).enumerate() {
            let cell = Rect::new(x, y, size, size);
            match i {
                0 => {
                    draw_open(canvas, cell, palette::OPEN, whole);
                    draw_number(canvas, cell, 3, whole);
                }
                1 => {
                    draw_tile(canvas, cell, whole);
                    draw_flag(canvas, cell, frame(self.ticks(), 12, 2), whole);
                }
                _ => {
                    draw_open(canvas, cell, palette::OPEN, whole);
                    let spark = frame(self.ticks(), 4, 2);
                    draw_mine(canvas, cell, palette::MINE, Some(spark), whole);
                }
            }
            label(canvas, line, (x + size + 6, y + 5), WHITE, 1);
        }
    }

    fn draw_play(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let (x, y) = layout.title_pos;
        logo(canvas, "MINES", (x, y - 10), 3, &palette::LOGO, whole);
        self.draw_stats(canvas, layout);
        let message = match self.field.status {
            Status::Playing => None,
            Status::Won if self.new_best => Some(("NEW BEST!", GREEN)),
            Status::Won => Some(("CLEARED!", GREEN)),
            Status::Lost => Some(("BOOM!", RED)),
        };
        if let Some((text, color)) = message {
            outlined(canvas, text, layout.message_pos, color, BLACK, 2, whole);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            let flagging = button.action == "mode" && self.flag_mode;
            let shown = match button.action {
                "mode" if flagging => Button::new("mode", "FLAG", button.rect),
                _ => button.clone(),
            };
            draw_button(canvas, &shown, if flagging { RED } else { WHITE });
            if flagging {
                let r = button.rect;
                let at = Rect::new(r.x + 8, r.y + (r.h - FLAG_BOX) / 2, FLAG_BOX, FLAG_BOX);
                draw_flag(canvas, at, frame(self.ticks(), 12, 2), whole);
            }
        }
        self.draw_board(canvas, layout);
        self.draw_banner(canvas, layout);
    }

    /// The MINES and TIME panels, each with its icon and a three-digit
    /// counter.
    fn draw_stats(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let stats = [
            ("MINES", format!("{:03}", self.field.mines_left())),
            ("TIME", format!("{:03}", self.seconds())),
        ];
        for (i, (rect, (name, value))) in layout.stat_boxes.iter().zip(stats).enumerate() {
            draw_box(canvas, *rect, Some(name));
            let (_, cy) = center(*rect);
            let icon = Rect::new(rect.x + 8, cy - MINE_BOX / 2 + 1, MINE_BOX, MINE_BOX);
            if i == 0 {
                draw_mine(canvas, icon, palette::MINE, None, whole);
            } else {
                Sprite::new(&CLOCK).draw_centered(
                    canvas,
                    center(icon),
                    &palette::CLOCK,
                    Look::PLAIN,
                    whole,
                );
            }
            let middle = (rect.x + 22 + (rect.w - 22) / 2, cy + 2);
            centered(canvas, &value, middle, WHITE, 2);
        }
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = &self.field;
        let board = board_rect(layout, field);
        draw_frame(canvas, board);
        let ticks = self.ticks();
        let since = self.since_end();
        let lost = field.status == Status::Lost;
        let spark = frame(ticks, 4, 2);
        for cell in field.cells() {
            let rect = cell_rect(layout, field, cell);
            // Each flag waves on its own beat.
            let wave = frame(ticks + (cell.0 * 5 + cell.1 * 3) as u64, 12, 2);
            match field.cover(cell) {
                Cover::Hidden if lost && field.is_mine(cell) => {
                    let delay = self.reveal_delay(cell);
                    match since.and_then(|t| t.checked_sub(delay)) {
                        None => draw_tile(canvas, rect, board),
                        Some(age) => {
                            let fresh = age < FLASH_MS;
                            let floor = if fresh {
                                flash(palette::OPEN)
                            } else {
                                palette::OPEN
                            };
                            let shell = if fresh {
                                flash(palette::MINE)
                            } else {
                                palette::MINE
                            };
                            draw_open(canvas, rect, floor, board);
                            draw_mine(canvas, rect, shell, Some(spark), board);
                        }
                    }
                }
                Cover::Hidden => draw_tile(canvas, rect, board),
                Cover::Flagged => {
                    draw_tile(canvas, rect, board);
                    draw_flag(canvas, rect, wave, board);
                    if lost && !field.is_mine(cell) {
                        let s = art_scale(rect.w);
                        let look = Look::scaled(s);
                        let middle = center(rect);
                        Sprite::new(&CROSS).draw_centered(
                            canvas,
                            middle,
                            &palette::CROSS,
                            look,
                            board,
                        );
                    }
                }
                Cover::Open if field.is_mine(cell) => {
                    let exploded = Some(cell) == field.exploded;
                    let floor = if exploded {
                        palette::SCORCH
                    } else {
                        palette::OPEN
                    };
                    draw_open(canvas, rect, floor, board);
                    draw_mine(canvas, rect, palette::MINE, None, board);
                }
                Cover::Open => {
                    draw_open(canvas, rect, palette::OPEN, board);
                    draw_number(canvas, rect, field.count(cell), board);
                }
            }
        }
        if let (Some(cell), Some(since)) = (field.exploded, since) {
            let rect = cell_rect(layout, field, cell);
            let burst = Burst {
                center: center(rect),
                age: (since / TICK_MS) as u32,
                steps: BURST_TICKS,
                scale: art_scale(rect.w) + 1,
                speed: 0.9,
                seed: i64::from(cell.0 * 31 + cell.1),
            };
            FIRE.draw(canvas, burst, board);
        }
        if let Some(cell) = self.cursor {
            draw_cursor(canvas, cell_rect(layout, field, cell), ticks, board);
        }
    }

    /// How long after a loss the mine on `cell` shows: one ring of cells
    /// at a time out from the one that went off.
    fn reveal_delay(&self, (x, y): Cell) -> u64 {
        let Some((ex, ey)) = self.field.exploded else {
            return 0;
        };
        let rings = (x - ex).abs().max((y - ey).abs());
        rings as u64 * REVEAL_MS
    }

    /// A band opening across the upper board once it is won or lost
    /// (after the blast), with the headline and a line under it.
    fn draw_banner(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(since) = self.since_end() else {
            return;
        };
        let lost = self.field.status == Status::Lost;
        let (headline, colors, delay) = if lost {
            ("BOOM!", palette::LOST, BANNER_DELAY_MS)
        } else {
            ("CLEARED!", palette::WON, 0)
        };
        let Some(age) = since.checked_sub(delay) else {
            return;
        };
        let board = board_rect(layout, &self.field);
        let y = board.y + board.h / 3 - BANNER_HEIGHT / 2;
        let (band, open) = banner::opening(board, y, BANNER_HEIGHT, age / TICK_MS, BANNER_GROW);
        let stripes = lost.then_some((master::RED, (self.ticks() / 2) as i32));
        banner::plate(canvas, band, colors, stripes, board);
        if !open {
            return;
        }
        let middle = band.x + band.w / 2;
        title(canvas, headline, (middle, band.y + 17), WHITE, 3);
        let line = if lost {
            "NEW BOARD: N OR NEW".to_owned()
        } else {
            format!("TIME {}S", self.seconds())
        };
        centered(canvas, &line, (middle, band.y + 38), master::CREAM, 1);
    }
}

/// The screen's backdrop: a dark plate scored into squares, a stud on
/// each (staggered row by row).
fn draw_backdrop(canvas: &mut Canvas, (w, h): (i32, i32)) {
    let whole = Rect::new(0, 0, w, h);
    let [dark, mid, _] = palette::BACKDROP;
    canvas.fill(dark);
    for y in (0..h).step_by(PLATE as usize) {
        fill(canvas, Rect::new(0, y, w, 1), whole, mid);
    }
    let stud = Sprite::new(&STUD);
    for (row, y) in (0..h).step_by(PLATE as usize).enumerate() {
        let shift = if row % 2 == 0 { 0 } else { PLATE / 2 };
        for x in (-PLATE..w).step_by(PLATE as usize) {
            stud.draw(canvas, (x + shift + 6, y + 6), &palette::BACKDROP, whole);
        }
    }
}

/// The brass frame round the board, raised, with a black line each side.
fn draw_frame(canvas: &mut Canvas, board: Rect) {
    let grow = |by: i32| {
        Rect::new(
            board.x - by,
            board.y - by,
            board.w + 2 * by,
            board.h + 2 * by,
        )
    };
    let [dark, face, lit] = palette::BRASS;
    canvas.fill_rect(grow(FRAME), BLACK);
    let brass = grow(FRAME - 1);
    canvas.fill_rect(brass, dark);
    canvas.fill_rect(Rect::new(brass.x, brass.y, brass.w - 1, brass.h - 1), lit);
    let inner = grow(2);
    canvas.fill_rect(
        Rect::new(brass.x + 1, brass.y + 1, brass.w - 2, brass.h - 2),
        face,
    );
    canvas.fill_rect(inner, lit);
    canvas.fill_rect(Rect::new(inner.x, inner.y, inner.w - 1, inner.h - 1), dark);
    canvas.fill_rect(grow(1), BLACK);
    // Rivets in the corners.
    for (x, y) in [
        (brass.x + 1, brass.y + 1),
        (brass.x + brass.w - 2, brass.y + 1),
        (brass.x + 1, brass.y + brass.h - 2),
        (brass.x + brass.w - 2, brass.y + brass.h - 2),
    ] {
        canvas.fill_rect(Rect::new(x, y, 1, 1), master::CREAM);
    }
}

/// A covered tile standing up from the board: lit on the top and left,
/// dark on the bottom and right, a glint in its upper-left corner.
fn draw_tile(canvas: &mut Canvas, rect: Rect, area: Rect) {
    let [dark, face, lit] = palette::TILE;
    let e = bevel(rect.w);
    fill(canvas, rect, area, dark);
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w - e, rect.h - e),
        area,
        lit,
    );
    let inside = Rect::new(rect.x + e, rect.y + e, rect.w - 2 * e, rect.h - 2 * e);
    fill(canvas, inside, area, face);
    fill(
        canvas,
        Rect::new(inside.x + 1, inside.y + 1, 2, 1),
        area,
        lit,
    );
    fill(
        canvas,
        Rect::new(inside.x + 1, inside.y + 2, 1, 1),
        area,
        lit,
    );
}

/// An opened cell sunk into the board: shadow along its top and left
/// edges, a light lip on the bottom and right.
fn draw_open(canvas: &mut Canvas, rect: Rect, [shadow, floor, lip]: Palette, area: Rect) {
    let s = bevel(rect.w) - 1;
    fill(canvas, rect, area, lip);
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w - 1, rect.h - 1),
        area,
        shadow,
    );
    fill(
        canvas,
        Rect::new(rect.x + s, rect.y + s, rect.w - 1 - s, rect.h - 1 - s),
        area,
        floor,
    );
}

/// The count of mines around an opened cell, outlined in its colour.
fn draw_number(canvas: &mut Canvas, rect: Rect, count: u8, area: Rect) {
    if !(1..=8).contains(&count) {
        return;
    }
    let i = usize::from(count) - 1;
    let (x, y) = center(rect);
    let scale = number_scale(rect.w);
    outlined(
        canvas,
        DIGITS[i],
        (x, y),
        palette::NUMBERS[i],
        BLACK,
        scale,
        area,
    );
}

/// A mine centred on `rect`: its shell in `shell` colours, the fuse, and
/// the spark at `spark` (no spark once it went off).
fn draw_mine(canvas: &mut Canvas, rect: Rect, shell: Palette, spark: Option<usize>, area: Rect) {
    let s = art_scale(rect.w);
    let look = Look::scaled(s);
    let (cx, cy) = center(rect);
    let at = |(x, y): (i32, i32)| {
        let half = MINE_BOX * s / 2;
        (cx - half + x * s, cy - half + y * s)
    };
    Sprite::new(&SHELL).draw_as(canvas, at(SHELL_AT), &shell, look, area);
    Sprite::new(&FUSE).draw_as(canvas, at(FUSE_AT), &palette::FUSE, look, area);
    if let Some(spark) = spark {
        Sprite::new(&SPARK[spark]).draw_as(canvas, at(SPARK_AT), &palette::SPARK, look, area);
    }
}

/// A flag on its pole centred on `rect`, its cloth at `wave`, with a
/// drop shadow.
fn draw_flag(canvas: &mut Canvas, rect: Rect, wave: usize, area: Rect) {
    let s = art_scale(rect.w);
    let look = Look::scaled(s);
    let (cx, cy) = center(rect);
    let half = FLAG_BOX * s / 2;
    let at = (cx - half + s, cy - half);
    let shadow = (at.0 + s, at.1 + s);
    let (pole, cloth) = (Sprite::new(&POLE), Sprite::new(&CLOTH[wave]));
    pole.draw_as(canvas, shadow, &solid(BLACK), look, area);
    cloth.draw_as(canvas, shadow, &solid(BLACK), look, area);
    pole.draw_as(canvas, at, &palette::POLE, look, area);
    cloth.draw_as(canvas, at, &palette::FLAG, look, area);
}

/// The keyboard cursor: four corner brackets blinking gold and white.
fn draw_cursor(canvas: &mut Canvas, rect: Rect, ticks: u64, area: Rect) {
    let color = if frame(ticks, 16, 2) == 0 {
        GOLD
    } else {
        WHITE
    };
    let (long, thick) = ((rect.w / 3).max(4), 2);
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.x + rect.w, rect.y + rect.h);
    for (x, y, w, h) in [
        (x0, y0, long, thick),
        (x0, y0, thick, long),
        (x1 - long, y0, long, thick),
        (x1 - thick, y0, thick, long),
        (x0, y1 - thick, long, thick),
        (x0, y1 - long, thick, long),
        (x1 - long, y1 - thick, long, thick),
        (x1 - thick, y1 - long, thick, long),
    ] {
        fill(canvas, Rect::new(x, y, w, h), area, color);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("SHELL", vec![&SHELL[..]]),
        ("FUSE", vec![&FUSE[..]]),
        ("SPARK", SPARK.iter().map(|f| &f[..]).collect()),
        ("POLE", vec![&POLE[..]]),
        ("CLOTH", CLOTH.iter().map(|f| &f[..]).collect()),
        ("CROSS", vec![&CROSS[..]]),
        ("CLOCK", vec![&CLOCK[..]]),
        ("STUD", vec![&STUD[..]]),
    ]
}
