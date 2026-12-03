//! Drawing Trails: the circuit-grid floor, the glowing trails with their
//! white-hot ends, the light bikes gliding between cells (boost flames,
//! canopies), crash bursts, the HUD and the screens. The board is drawn
//! the right way up and, in portrait, turned a quarter turn onto the
//! screen; text goes on afterwards so it always reads upright. Sprites
//! come from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the board is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    BIKE_RIGHT, BIKE_UP, CANOPY_AT, CANOPY_RIGHT, CANOPY_UP, CHIP, FLAME_AT, FLAME_RIGHT, FLAME_UP,
    PAD, PIP,
};
use sandbox_ui::pixel::banner::{opening, plate};
use sandbox_ui::pixel::blast::{Burst, FIRE};
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Dither, Look, Palette, Sprite, dither, fill, frame, hash, logo};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, centered, draw_box, draw_button, draw_sound_button, label,
    sound_button, title,
};
use sandbox_ui::{BLACK, Rgb};
use trails_core::{BOOST_FULL, BOOST_MIN, CELL, Cell, Direction, PLAYERS, Rider, WIN_ROUNDS};

/// A crash burst lasts this many steps.
pub const BURST_STEPS: u32 = 36;
/// The newest cells of a trail glow white-hot.
const HOT_CELLS: usize = 5;
/// A crashed rider's trail flickers this many steps before it goes dark.
const FLICKER_STEPS: u64 = 30;
/// Banners open over this many steps.
const BANNER_GROW: u64 = 8;
/// The round's result shows from this many steps after the crash.
const RESULT_STEPS: u64 = 16;
/// "GO!" shows for the last this many steps before the riders move.
const GO_STEPS: u64 = 22;
/// A trail bar's thickness, and how far its glow reaches past it.
const BAR: i32 = 4;
const GLOW: i32 = 2;

/// The art of a bike facing a way: the body, the canopy and the flame
/// frames, how to flip them, and where the canopy and flame go.
pub struct BikeArt {
    pub body: &'static [&'static str],
    pub canopy: &'static [&'static str],
    pub flames: [&'static [&'static str]; 2],
    pub look: Look,
    pub canopy_at: (i32, i32),
    pub flame_at: (i32, i32),
}

pub fn bike_art(way: Direction) -> BikeArt {
    let flip = |(x, y): (i32, i32), (w, h): (i32, i32), (bw, bh): (i32, i32), look: Look| {
        (
            if look.flip_x { bw - x - w } else { x },
            if look.flip_y { bh - y - h } else { y },
        )
    };
    let flip_y = Look {
        flip_y: true,
        ..Look::PLAIN
    };
    let (body, canopy, flames, look, side): (&[&str], &[&str], [&[&str]; 2], Look, usize) =
        match way {
            Direction::Right => (
                &BIKE_RIGHT,
                &CANOPY_RIGHT,
                [&FLAME_RIGHT[0], &FLAME_RIGHT[1]],
                Look::PLAIN,
                0,
            ),
            Direction::Left => (
                &BIKE_RIGHT,
                &CANOPY_RIGHT,
                [&FLAME_RIGHT[0], &FLAME_RIGHT[1]],
                Look::FLIP_X,
                0,
            ),
            Direction::Up => (
                &BIKE_UP,
                &CANOPY_UP,
                [&FLAME_UP[0], &FLAME_UP[1]],
                Look::PLAIN,
                1,
            ),
            Direction::Down => (
                &BIKE_UP,
                &CANOPY_UP,
                [&FLAME_UP[0], &FLAME_UP[1]],
                flip_y,
                1,
            ),
        };
    let size = Sprite::new(body).size();
    BikeArt {
        body,
        canopy,
        flames,
        look,
        canopy_at: flip(CANOPY_AT[side], Sprite::new(canopy).size(), size, look),
        flame_at: flip(FLAME_AT[side], Sprite::new(flames[0]).size(), size, look),
    }
}

/// The colours of a player in text: blue and amber.
fn ink(player: usize) -> Rgb {
    palette::BIKE[player][2]
}

impl Game {
    /// A player's name on screen.
    pub fn name(&self, player: usize) -> &'static str {
        match (self.two_players(), player) {
            (true, 0) => "BLUE",
            (true, _) => "AMBER",
            (false, 0) => "YOU",
            (false, _) => "CPU",
        }
    }

    /// Whether the riders glide on between cells (a round under way).
    fn gliding(&self) -> bool {
        matches!(self.phase, Phase::Playing | Phase::Paused)
            && self.ended.is_none()
            && self.steps >= self.go_step
    }

    /// Steps since the round ended.
    fn crash_age(&self) -> Option<u64> {
        self.ended.map(|(_, at)| self.steps.saturating_sub(at))
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let board = layout.board;
        draw_box(
            canvas,
            Rect::new(board.x - 4, board.y - 4, board.w + 8, board.h + 8),
            None,
        );
        let field_size = (COLUMNS * layout.cell, ROWS * layout.cell);
        if layout.portrait {
            let mut field = Canvas::new(field_size.0, field_size.1);
            let area = Rect::new(0, 0, field_size.0, field_size.1);
            self.draw_field(&mut field, area, layout.cell);
            turn_into(&field, canvas, board);
        } else {
            let area = Rect::new(board.x, board.y, field_size.0, field_size.1);
            self.draw_field(canvas, area, layout.cell);
        }
        self.draw_hud(canvas, layout);
        match self.phase {
            Phase::Ready => self.draw_title(canvas, layout),
            Phase::Playing => self.draw_banner(canvas, layout),
            Phase::Paused => self.draw_paused(canvas, layout),
            Phase::Over => self.draw_over(canvas, layout),
        }
    }

    /// The board the right way up on `area`, one cell `cell` pixels.
    fn draw_field(&self, canvas: &mut Canvas, area: Rect, cell: i32) {
        draw_floor(canvas, area, cell);
        if self.phase == Phase::Ready {
            // The menu goes over an empty floor.
            return;
        }
        let round = &self.duel.round;
        let centers = PLAYERS.map(|player| self.bike_center(&round.riders[player], area, cell));
        for player in PLAYERS {
            self.draw_trail(canvas, area, cell, player, centers[player]);
        }
        for player in PLAYERS {
            self.draw_bike(canvas, area, player, centers[player]);
        }
        if let Some(age) = self.crash_age() {
            for player in PLAYERS {
                let rider = &round.riders[player];
                if rider.crashed {
                    let (dx, dy) = rider.heading.delta();
                    let (cx, cy) = centers[player];
                    let burst = Burst {
                        center: (cx + dx * cell / 2, cy + dy * cell / 2),
                        age: age as u32,
                        steps: BURST_STEPS,
                        scale: 2,
                        speed: 1.2,
                        seed: i64::from(cx * 7 + cy),
                    };
                    FIRE.draw(canvas, burst, area);
                }
            }
        }
    }

    /// Where a bike's centre is drawn: its head cell, plus how far it has
    /// glided towards the next one.
    fn bike_center(&self, rider: &Rider, area: Rect, cell: i32) -> (i32, i32) {
        let (x, y) = center(area, cell, rider.head);
        if !self.gliding() {
            return (x, y);
        }
        let (dx, dy) = rider.next_way().delta();
        let glide = (rider.progress * cell as u32 / CELL) as i32;
        (x + dx * glide, y + dy * glide)
    }

    /// A trail as glowing bars from cell centre to cell centre, out to
    /// the gliding bike, white-hot at its newest end; a crashed rider's
    /// trail flickers and goes dark.
    fn draw_trail(
        &self,
        canvas: &mut Canvas,
        area: Rect,
        cell: i32,
        player: usize,
        bike: (i32, i32),
    ) {
        let rider = &self.duel.round.riders[player];
        let mut points: Vec<(i32, i32)> =
            rider.path.iter().map(|&c| center(area, cell, c)).collect();
        points.push(bike);
        let dead = rider.crashed
            && self
                .crash_age()
                .is_none_or(|age| age >= FLICKER_STEPS || frame(age, 4, 2) == 1);
        let colors = if dead {
            palette::DEAD
        } else {
            palette::TRAIL[player]
        };
        let hot = if dead {
            palette::DEAD
        } else {
            palette::HOT[player]
        };
        let hot_from = points.len().saturating_sub(HOT_CELLS + 1);
        for pair in points.windows(2) {
            let glow = bar(pair[0], pair[1], GLOW);
            dither(canvas, glow, Dither::Half, colors[0], area);
        }
        for (i, pair) in points.windows(2).enumerate() {
            let look = if i >= hot_from { hot } else { colors };
            draw_bar(canvas, pair[0], pair[1], &look, area);
        }
    }

    /// A bike at `(cx, cy)` facing its way, with a boost flame behind it
    /// while boosting; dark once it has crashed.
    fn draw_bike(&self, canvas: &mut Canvas, area: Rect, player: usize, (cx, cy): (i32, i32)) {
        let rider = &self.duel.round.riders[player];
        let art = bike_art(rider.heading);
        let body = Sprite::new(art.body);
        let (w, h) = body.size();
        let at = (cx - w / 2, cy - h / 2);
        if rider.boosting && self.gliding() {
            let flame = Sprite::new(art.flames[frame(self.steps, 3, 2)]);
            let place = (at.0 + art.flame_at.0, at.1 + art.flame_at.1);
            flame.draw_as(canvas, place, &palette::FLAME[player], art.look, area);
        }
        body.draw_as(canvas, (at.0 + 1, at.1 + 1), &solid(BLACK), art.look, area);
        let colors = if rider.crashed {
            palette::DEAD
        } else {
            palette::BIKE[player]
        };
        body.draw_as(canvas, at, &colors, art.look, area);
        let place = (at.0 + art.canopy_at.0, at.1 + art.canopy_at.1);
        Sprite::new(art.canopy).draw_as(canvas, place, &palette::CANOPY, art.look, area);
    }

    /// The score boxes, boost meters and pause buttons: across the top
    /// and down the sides in landscape, in each player's strip in
    /// portrait (upside down for the top player when two play).
    fn draw_hud(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(strips) = layout.strips else {
            for player in PLAYERS {
                self.draw_score(canvas, layout.scores[player], player);
                self.draw_meter(canvas, layout.meters[player], player, true);
            }
            for button in &layout.buttons {
                if button.action == SOUND {
                    draw_sound_button(canvas, button, self.sound_on);
                } else {
                    draw_button(canvas, &self.pause_button(button), WHITE);
                }
            }
            return;
        };
        for player in PLAYERS {
            let strip = strips[player];
            let mut part = Canvas::new(strip.w, strip.h);
            self.draw_strip(&mut part, layout, player);
            let upside_down = player == 1 && self.two_players();
            for y in 0..strip.h {
                for x in 0..strip.w {
                    let Some(color) = part.get(x, y) else {
                        continue;
                    };
                    let (sx, sy) = if upside_down {
                        (strip.w - 1 - x, strip.h - 1 - y)
                    } else {
                        (x, y)
                    };
                    canvas.set(strip.x + sx, strip.y + sy, color);
                }
            }
        }
    }

    /// One player's portrait strip, in strip coordinates.
    fn draw_strip(&self, canvas: &mut Canvas, layout: &Layout, player: usize) {
        canvas.fill(BLACK);
        self.draw_score(canvas, layout.scores[player], player);
        let meter = layout.meters[player];
        draw_box(canvas, meter, Some("BOOST"));
        let bar = Rect::new(meter.x + 8, meter.y + 16, meter.w - 16, 14);
        self.draw_meter(canvas, bar, player, false);
        let pause = Button::new("pause", "II", STRIP_PAUSE);
        draw_button(canvas, &self.pause_button(&pause), WHITE);
        if player == 0 {
            draw_sound_button(canvas, &sound_button(STRIP_SOUND), self.sound_on);
        }
        let under = |r: Rect| r.x + r.w / 2;
        let y = meter.y + meter.h + 14;
        if self.duel.is_human(player) {
            centered(
                canvas,
                "SWIPE: TURN",
                (under(layout.scores[player]), y),
                DIM,
                1,
            );
            centered(
                canvas,
                "HOLD: BOOST",
                (under(layout.scores[player]), y + 14),
                DIM,
                1,
            );
            let goal = format!("FIRST TO {WIN_ROUNDS}");
            centered(canvas, &goal, (under(meter), y), DIM, 1);
        } else if let Some(level) = self.duel.computer {
            let text = format!("CPU: {}", level.name());
            centered(canvas, &text, (under(layout.scores[player]), y), DIM, 1);
        }
    }

    /// The pause button as it shows now: GO while paused.
    fn pause_button(&self, button: &Button) -> Button {
        let label = match (self.phase, button.label) {
            (Phase::Paused, "II") => ">",
            (Phase::Paused, _) => "GO",
            (_, label) => label,
        };
        Button::new(button.action, label, button.rect)
    }

    /// A score box: the player's name and a pip per round to win, lit
    /// for the rounds won.
    fn draw_score(&self, canvas: &mut Canvas, rect: Rect, player: usize) {
        draw_box(canvas, rect, Some(self.name(player)));
        let gap = 16;
        let count = WIN_ROUNDS as i32;
        let x0 = rect.x + rect.w / 2 - (count * gap - (gap - 8)) / 2;
        let y = rect.y + rect.h / 2 - 2;
        let pip = Sprite::new(&PIP);
        for i in 0..count {
            let colors = if (i as u32) < self.duel.scores[player] {
                palette::BIKE[player]
            } else {
                palette::PIP_EMPTY
            };
            pip.draw(canvas, (x0 + i * gap, y), &colors, rect);
        }
    }

    /// A boost meter filling `rect` (from the bottom when `vertical`,
    /// else from the left): the trail's colours, white-hot while
    /// boosting, dim while too low to start a boost.
    fn draw_meter(&self, canvas: &mut Canvas, rect: Rect, player: usize, vertical: bool) {
        let inner = if vertical {
            draw_box(canvas, rect, None);
            Rect::new(rect.x + 3, rect.y + 3, rect.w - 6, rect.h - 6)
        } else {
            canvas.fill_rect(rect, master::DUSK);
            rect
        };
        let rider = &self.duel.round.riders[player];
        let colors: Palette = if rider.boosting && frame(self.steps, 4, 2) == 0 {
            palette::HOT[player]
        } else if rider.boost < BOOST_MIN {
            palette::DEAD
        } else {
            palette::TRAIL[player]
        };
        let fill_rect = if vertical {
            let h = inner.h * rider.boost as i32 / BOOST_FULL as i32;
            Rect::new(inner.x, inner.y + inner.h - h, inner.w, h)
        } else {
            let w = inner.w * rider.boost as i32 / BOOST_FULL as i32;
            Rect::new(inner.x, inner.y, w, inner.h)
        };
        if fill_rect.w <= 0 || fill_rect.h <= 0 {
            return;
        }
        canvas.fill_rect(fill_rect, colors[1]);
        let f = fill_rect;
        canvas.fill_rect(Rect::new(f.x, f.y, f.w, 1), colors[2]);
        canvas.fill_rect(Rect::new(f.x, f.y, 1, f.h), colors[2]);
        canvas.fill_rect(Rect::new(f.x, f.y + f.h - 1, f.w, 1), colors[0]);
        canvas.fill_rect(Rect::new(f.x + f.w - 1, f.y, 1, f.h), colors[0]);
    }

    /// Banners across the upper board: the round about to start, then
    /// GO, and the round's result after a crash.
    fn draw_banner(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        let (lines, colors, age): (Vec<(String, Rgb)>, Palette, u64) =
            if let Some((status, at)) = self.ended {
                let age = self.steps.saturating_sub(at);
                if age < RESULT_STEPS {
                    return;
                }
                let (text, colors) = match status {
                    Status::Won(player) => {
                        let verb = if self.name(player) == "YOU" {
                            "SCORE"
                        } else {
                            "SCORES"
                        };
                        (
                            format!("{} {verb}", self.name(player)),
                            palette::PLATE[player],
                        )
                    }
                    _ => ("DRAW".to_string(), palette::PLATE_DRAW),
                };
                let mut lines = vec![(text, WHITE)];
                if status == Status::Won(0) && !self.two_players() && self.streak > 1 {
                    lines.push((format!("STREAK {}", self.streak), GOLD));
                }
                (lines, colors, age - RESULT_STEPS)
            } else if self.steps < self.go_step {
                let left = self.go_step - self.steps;
                let start = self.go_step.saturating_sub(READY_STEPS);
                let text = if left <= GO_STEPS {
                    "GO!".to_string()
                } else {
                    format!("ROUND {}", self.duel.round_number)
                };
                let line = vec![(text, WHITE)];
                (line, palette::PLATE_ROUND, self.steps.saturating_sub(start))
            } else {
                return;
            };
        let height = 14 + 18 * lines.len() as i32;
        let y = board.y + board.h / 3 - height / 2;
        let (band, open) = opening(board, y, height, age, BANNER_GROW);
        plate(canvas, band, colors, None, board);
        if open {
            for (i, (text, color)) in lines.iter().enumerate() {
                let cy = y + 15 + i as i32 * 18;
                title(canvas, text, (board.x + board.w / 2, cy), *color, 2);
            }
        }
    }

    /// A box of lines in the middle of the board, above the MENU button.
    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout, lines: &[(&str, Rgb)]) {
        let board = layout.board;
        let menu = layout.menu_rect();
        let height = 20 + lines.len() as i32 * 24;
        let bottom = menu.y - 12;
        let top = (board.y + (board.h - height) / 2).min(bottom - height);
        let rect = Rect::new(board.x + 20, top, board.w - 40, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.iter().enumerate() {
            let y = rect.y + 22 + i as i32 * 24;
            centered(canvas, text, (rect.x + rect.w / 2, y), *color, 2);
        }
        draw_button(canvas, &Button::new("menu", "MENU", menu), WHITE);
    }

    fn draw_paused(&self, canvas: &mut Canvas, layout: &Layout) {
        self.draw_message(canvas, layout, &[("PAUSED", GOLD), ("TAP TO GO ON", WHITE)]);
    }

    fn draw_over(&self, canvas: &mut Canvas, layout: &Layout) {
        let winner = self.duel.winner().unwrap_or(0);
        let headline = match (self.two_players(), winner) {
            (false, 0) => "YOU WIN!".to_string(),
            (false, _) => "CPU WINS".to_string(),
            (true, player) => format!("{} WINS!", self.name(player)),
        };
        let [one, two] = self.duel.scores;
        let score = format!("{one} - {two}");
        let streak = format!("BEST STREAK {}", self.best);
        let mut lines = vec![(headline.as_str(), ink(winner)), (score.as_str(), WHITE)];
        if !self.two_players() {
            if self.new_best {
                lines.push(("NEW BEST!", GREEN));
            } else {
                lines.push((streak.as_str(), DIM));
            }
        }
        lines.push(("TAP: REMATCH", DIM));
        self.draw_message(canvas, layout, &lines);
    }

    /// The ready screen over the darkened board: the logo, the modes to
    /// pick from, how to start, the best streak and a short legend.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board;
        dither(canvas, board, Dither::Half, BLACK, board);
        let middle = board.x + board.w / 2;
        let top = if layout.portrait {
            board.y + 34
        } else {
            board.y + 12
        };
        logo(canvas, "TRAILS", (middle, top), 5, &palette::LOGO, board);
        let tagline = "A DUEL OF LIGHT";
        centered(canvas, tagline, (middle, top + 50), master::ICE, 1);
        for (i, &mode) in MODES.iter().enumerate() {
            let rect = layout.mode_rect(i);
            let picked = i == self.menu;
            canvas.fill_rect(rect, BLACK);
            canvas.outline(rect, if picked { GOLD } else { master::NIGHT }, 1);
            let color = if picked { WHITE } else { DIM };
            let mid = (rect.x + rect.w / 2, rect.y + rect.h / 2);
            centered(canvas, mode_name(mode), mid, color, 2);
        }
        let below = layout.mode_rect(MODES.len() - 1);
        let mut y = below.y + below.h + 12;
        if (self.steps / 30) % 3 != 2 {
            centered(canvas, "TAP A MODE OR PRESS ENTER", (middle, y), WHITE, 1);
        }
        y += 14;
        let best = format!("BEST STREAK {}", self.best);
        centered(canvas, &best, (middle, y), DIM, 1);
        y += if layout.portrait { 34 } else { 18 };
        let x = middle - 96;
        let bike = Sprite::new(&BIKE_RIGHT);
        bike.draw(canvas, (x, y - 1), &palette::BIKE[0], board);
        Sprite::new(&CANOPY_RIGHT).draw(
            canvas,
            (x + CANOPY_AT[0].0, y - 1 + CANOPY_AT[0].1),
            &palette::CANOPY,
            board,
        );
        label(canvas, "TURN: ARROWS, WASD, SWIPE", (x + 22, y), WHITE, 1);
        y += 16;
        let flame = Sprite::new(&FLAME_RIGHT[0]);
        flame.draw(canvas, (x + 6, y - 1), &palette::FLAME[1], board);
        label(canvas, "BOOST: SHIFT, SPACE, HOLD", (x + 22, y), WHITE, 1);
        y += 16;
        Sprite::new(&PIP).draw(canvas, (x + 5, y - 1), &palette::BIKE[1], board);
        let goal = format!("FIRST TO {WIN_ROUNDS} ROUNDS WINS");
        label(canvas, &goal, (x + 22, y), WHITE, 1);
    }
}

/// The circuit floor: dotted cell lines, a bold trace every fifth line,
/// pads where bold traces cross and a few chips, the same every frame.
fn draw_floor(canvas: &mut Canvas, area: Rect, cell: i32) {
    fill(canvas, area, area, palette::FLOOR);
    for k in 1..COLUMNS {
        let x = area.x + k * cell;
        let line = Rect::new(x, area.y, 1, area.h);
        if k % 5 == 0 {
            fill(canvas, line, area, palette::TRACE);
        } else {
            dither(canvas, line, Dither::Half, palette::GRID, area);
        }
    }
    for k in 1..ROWS {
        let y = area.y + k * cell;
        let line = Rect::new(area.x, y, area.w, 1);
        if k % 5 == 0 {
            fill(canvas, line, area, palette::TRACE);
        } else {
            dither(canvas, line, Dither::Half, palette::GRID, area);
        }
    }
    let pad = Sprite::new(&PAD);
    let chip = Sprite::new(&CHIP);
    for row in (0..=ROWS).step_by(5) {
        for column in (0..=COLUMNS).step_by(5) {
            let (x, y) = (area.x + column * cell, area.y + row * cell);
            pad.draw(canvas, (x - 1, y - 1), &palette::PAD, area);
            // A chip in the middle of some blocks of 5 x 5 cells.
            if hash(i64::from(column), i64::from(row), 3) < 0.3 {
                let at = (x + 5 * cell / 2 - 2, y + 5 * cell / 2 - 2);
                chip.draw(canvas, at, &palette::PAD, area);
            }
        }
    }
}

/// The middle of a cell of the board drawn on `area`.
fn center(area: Rect, cell: i32, (x, y): Cell) -> (i32, i32) {
    (area.x + x * cell + cell / 2, area.y + y * cell + cell / 2)
}

/// The rect of a bar from `a` to `b` (one of them straight along a row
/// or a column), `grow` pixels thicker on each side than a trail bar.
fn bar(a: (i32, i32), b: (i32, i32), grow: i32) -> Rect {
    let half = BAR / 2 + grow;
    let (x0, x1) = (a.0.min(b.0) - half, a.0.max(b.0) + half);
    let (y0, y1) = (a.1.min(b.1) - half, a.1.max(b.1) + half);
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// A trail bar from `a` to `b`, lit from the top left: its top (or left)
/// edge light, its middle mid, its bottom (or right) edge dark.
fn draw_bar(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32), colors: &Palette, area: Rect) {
    let r = bar(a, b, 0);
    fill(canvas, r, area, colors[1]);
    if a.1 == b.1 {
        fill(canvas, Rect::new(r.x, r.y, r.w, 1), area, colors[2]);
        fill(
            canvas,
            Rect::new(r.x, r.y + r.h - 1, r.w, 1),
            area,
            colors[0],
        );
    } else {
        fill(canvas, Rect::new(r.x, r.y, 1, r.h), area, colors[2]);
        fill(
            canvas,
            Rect::new(r.x + r.w - 1, r.y, 1, r.h),
            area,
            colors[0],
        );
    }
}

/// Copy the board, drawn the right way up on `field`, onto `board` on the
/// screen turned a quarter turn anticlockwise: the board's left edge
/// (player one's start) at the bottom, its top edge on the left.
fn turn_into(field: &Canvas, canvas: &mut Canvas, board: Rect) {
    let width = field.width();
    for y in 0..field.height() {
        for x in 0..width {
            if let Some(color) = field.get(x, y) {
                canvas.set(board.x + y, board.y + width - 1 - x, color);
            }
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("BIKE_RIGHT", vec![&BIKE_RIGHT[..]]),
        ("BIKE_UP", vec![&BIKE_UP[..]]),
        ("CANOPY_RIGHT", vec![&CANOPY_RIGHT[..]]),
        ("CANOPY_UP", vec![&CANOPY_UP[..]]),
        ("FLAME_RIGHT", FLAME_RIGHT.iter().map(|f| &f[..]).collect()),
        ("FLAME_UP", FLAME_UP.iter().map(|f| &f[..]).collect()),
        ("PIP", vec![&PIP[..]]),
        ("PAD", vec![&PAD[..]]),
        ("CHIP", vec![&CHIP[..]]),
    ]
}
