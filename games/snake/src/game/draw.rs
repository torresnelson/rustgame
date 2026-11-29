//! Drawing Snake: the flagstone garden, the scaly snake with a head that
//! faces its way and blinks, the fruit, the sparkle where one was eaten,
//! the HUD and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`; everything on
//! the board is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    BODY, EYE_RIGHT, EYE_UP, EYES_RIGHT, EYES_UP, FRUIT, HEAD_RIGHT, HEAD_UP, JOINT_H, JOINT_V,
    LEAF, MOSS, SPARKLE, STONE, STONE_CRACKED, STONE_PEBBLES, TAIL, TONGUE_RIGHT, TONGUE_UP,
};
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Dither, Look, Sprite, dither, frame, hash, logo};

/// Milliseconds per animation tick (about one 60 Hz frame).
const TICK_MS: u64 = 16;
/// The eaten sparkle shows this long.
pub const SPARKLE_MS: u64 = 320;
/// A drop shadow falls this far right and down.
const SHADOW: i32 = 2;

/// Where a head facing `way` puts its art, its look, its eye sprites
/// and where they go, and its tongue with the tongue's place (all
/// relative to the head's top-left).
pub struct HeadArt {
    pub rows: &'static [&'static str],
    pub look: Look,
    pub eyes: &'static [[&'static str; 4]; 3],
    pub eye_at: [(i32, i32); 2],
    pub tongue: &'static [&'static str],
    pub tongue_at: (i32, i32),
}

pub fn head_art(way: Direction) -> HeadArt {
    let flip = |(x, y): (i32, i32), fx: bool, fy: bool| {
        (if fx { 12 - x } else { x }, if fy { 12 - y } else { y })
    };
    let (look, side) = match way {
        Direction::Right | Direction::Up => (Look::PLAIN, false),
        Direction::Left => (Look::FLIP_X, true),
        Direction::Down => (
            Look {
                flip_y: true,
                ..Look::PLAIN
            },
            true,
        ),
    };
    match way {
        Direction::Right | Direction::Left => HeadArt {
            rows: &HEAD_RIGHT,
            look,
            eyes: &EYE_RIGHT,
            eye_at: EYES_RIGHT.map(|at| flip(at, side, false)),
            tongue: &TONGUE_RIGHT,
            tongue_at: if side { (-5, 6) } else { (16, 6) },
        },
        Direction::Up | Direction::Down => HeadArt {
            rows: &HEAD_UP,
            look,
            eyes: &EYE_UP,
            eye_at: EYES_UP.map(|at| flip(at, false, side)),
            tongue: &TONGUE_UP,
            tongue_at: if side { (6, 16) } else { (6, -5) },
        },
    }
}

impl Game {
    /// Animation ticks of about 1/60 s, from the clock.
    fn ticks(&self) -> u64 {
        self.now_ms / TICK_MS
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let (x, y) = layout.title_pos;
        logo(canvas, "SNAKE", (x, y - 10), 3, &palette::LOGO, whole);
        let stats = [("SCORE", self.snake.score), ("BEST", self.best)];
        for (rect, (name, value)) in layout.stat_boxes.iter().zip(stats) {
            draw_box(canvas, *rect, Some(name));
            let middle = (rect.x + rect.w / 2, rect.y + rect.h / 2 + 2);
            centered(canvas, &value.to_string(), middle, WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            let label = if button.action == "pause" && self.phase != Phase::Playing {
                "GO"
            } else {
                button.label
            };
            let shown = Button::new(button.action, label, button.rect);
            draw_button(canvas, &shown, WHITE);
        }
        self.draw_board(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board_rect();
        draw_box(
            canvas,
            Rect::new(board.x - 4, board.y - 4, board.w + 8, board.h + 8),
            None,
        );
        canvas.fill_rect(board, BLACK);
        self.draw_floor(canvas, layout);
        if self.phase == Phase::Ready {
            // The title goes over a darker garden.
            dither(canvas, board, Dither::Half, BLACK, board);
        }
        // The fruit waits for the game to start (it could sit under the logo).
        if let Some(food) = self.snake.food.filter(|_| self.phase != Phase::Ready) {
            self.draw_fruit(canvas, layout, food);
        }
        self.draw_snake(canvas, layout);
        if let Some((cell, at)) = self.eaten {
            let age = self.now_ms.saturating_sub(at);
            if age < SPARKLE_MS {
                let art = &SPARKLE[(age * 2 / SPARKLE_MS) as usize];
                let look = Look::scaled(2);
                let center = mid(layout.cell_rect(cell));
                Sprite::new(art).draw_centered(canvas, center, &palette::SPARKLE, look, board);
            }
        }
    }

    /// Flagstones in a checkerboard of two shades, some cracked or
    /// pebbled, moss in a few joints; the same garden every frame.
    fn draw_floor(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board_rect();
        for y in 0..ROWS {
            for x in 0..COLUMNS {
                let cell = layout.cell_rect((x, y));
                let (cx, cy) = (i64::from(x), i64::from(y));
                let art: &[&str] = match hash(cx, cy, 1) {
                    h if h < 0.12 => &STONE_CRACKED,
                    h if h < 0.26 => &STONE_PEBBLES,
                    _ => &STONE,
                };
                let colors = if (x + y) % 2 == 0 {
                    palette::STONE
                } else {
                    palette::STONE_DARK
                };
                Sprite::new(art).draw(canvas, (cell.x, cell.y), &colors, board);
            }
        }
        for y in 0..ROWS {
            for x in 0..COLUMNS {
                if hash(i64::from(x), i64::from(y), 2) < 0.1 {
                    let cell = layout.cell_rect((x, y));
                    let at = (cell.x - 2, cell.y + cell.h - 4);
                    Sprite::new(&MOSS).draw(canvas, at, &palette::MOSS, board);
                }
            }
        }
    }

    /// The fruit bobbing on its cell, its leaf swaying, with a glint and
    /// a shadow.
    fn draw_fruit(&self, canvas: &mut Canvas, layout: &Layout, food: Cell) {
        let board = layout.board_rect();
        let ticks = self.ticks();
        let bob = frame(ticks, 24, 2) as i32;
        let (cx, cy) = mid(layout.cell_rect(food));
        let at = (cx - 6, cy - 6 - bob);
        let fruit = Sprite::new(&FRUIT);
        fruit.draw(
            canvas,
            (cx - 6 + SHADOW, cy - 6 + SHADOW),
            &solid(BLACK),
            board,
        );
        fruit.draw(canvas, at, &palette::FRUIT, board);
        let leaf = &LEAF[frame(ticks, 20, 2)];
        Sprite::new(leaf).draw(canvas, (at.0 + 3, at.1 - 2), &palette::STALK, board);
        if frame(ticks, 40, 3) != 2 {
            let glint = Rect::new(at.0 + 2, at.1 + 3, 1, 1);
            sandbox_ui::pixel::fill(canvas, glint, board, master::WHITE);
        }
    }

    /// The snake from its tail up: shadows, necks, segments (a lighter
    /// band every fourth one, staying with its segment as the snake
    /// moves), then the head.
    fn draw_snake(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board_rect();
        let body = &self.snake.body;
        let centers: Vec<(i32, i32)> = body.iter().map(|&c| mid(layout.cell_rect(c))).collect();
        let last = centers.len().saturating_sub(1);
        let blob = |i: usize| -> &'static [&'static str] {
            match i {
                0 => &HEAD_RIGHT,
                _ if i == last => &TAIL,
                _ => &BODY,
            }
        };
        let colors = |i: usize| {
            let id = self.moves + 1_000 - i as u64;
            if i > 0 && id.is_multiple_of(4) {
                palette::BAND
            } else {
                palette::SCALES
            }
        };
        for i in (1..centers.len()).rev() {
            let (x, y) = centers[i];
            let art = Sprite::new(blob(i));
            let (w, h) = art.size();
            let at = (x - w / 2 + SHADOW, y - h / 2 + SHADOW);
            art.draw(canvas, at, &solid(BLACK), board);
        }
        for i in (1..centers.len()).rev() {
            let (a, b) = (centers[i], centers[i - 1]);
            let (mx, my) = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            if a.1 == b.1 {
                Sprite::new(&JOINT_H).draw(canvas, (mx - 3, my - 6), &colors(i), board);
            } else {
                Sprite::new(&JOINT_V).draw(canvas, (mx - 6, my - 3), &colors(i), board);
            }
        }
        for i in (1..centers.len()).rev() {
            let (x, y) = centers[i];
            let art = Sprite::new(blob(i));
            let (w, h) = art.size();
            art.draw(canvas, (x - w / 2, y - h / 2), &colors(i), board);
        }
        if let Some(&head) = centers.first() {
            self.draw_head(canvas, board, head);
        }
    }

    /// The head facing the snake's way, blinking now and then, its
    /// tongue flicking; red with crossed-out eyes after a crash.
    fn draw_head(&self, canvas: &mut Canvas, board: Rect, (cx, cy): (i32, i32)) {
        let ticks = self.ticks();
        let dead = self.snake.status == Status::Dead;
        let art = head_art(self.snake.heading);
        let at = (cx - 8, cy - 8);
        let head = Sprite::new(art.rows);
        let shadow = (at.0 + SHADOW, at.1 + SHADOW);
        head.draw_as(canvas, shadow, &solid(BLACK), art.look, board);
        if !dead && ticks % 90 < 10 {
            let (tx, ty) = art.tongue_at;
            let tongue = Sprite::new(art.tongue);
            let place = (at.0 + tx, at.1 + ty);
            tongue.draw_as(canvas, place, &palette::TONGUE, art.look, board);
        }
        let colors = if dead { palette::HURT } else { palette::SCALES };
        head.draw_as(canvas, at, &colors, art.look, board);
        let eye = match ticks % 150 {
            _ if dead => 2,
            0..6 => 1,
            _ => 0,
        };
        for (ex, ey) in art.eye_at {
            let place = (at.0 + ex, at.1 + ey);
            Sprite::new(&art.eyes[eye]).draw_as(canvas, place, &palette::EYE, art.look, board);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let score = format!("SCORE {}", self.snake.score);
        let lines: Vec<(&str, _)> = match self.phase {
            Phase::Playing => return,
            Phase::Ready => return self.draw_title(canvas, layout),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let headline = if self.snake.status == Status::Won {
                    "YOU WIN!"
                } else {
                    "GAME OVER"
                };
                let mut lines = vec![(headline, GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO PLAY", DIM));
                lines
            }
        };
        let board = layout.board_rect();
        let height = 20 + lines.len() as i32 * 24;
        let rect = Rect::new(
            board.x + 20,
            board.y + (board.h - height) / 2,
            board.w - 40,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 22 + i as i32 * 24;
            centered(canvas, text, (rect.x + rect.w / 2, y), color, 2);
        }
    }

    /// The ready screen over the darkened garden: the logo, how to
    /// start, the best score, and a short legend under the snake.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let board = layout.board_rect();
        let middle = board.x + board.w / 2;
        logo(
            canvas,
            "SNAKE",
            (middle, board.y + 26),
            5,
            &palette::LOGO,
            board,
        );
        let tagline = "EAT, GROW, DON'T BITE";
        centered(canvas, tagline, (middle, board.y + 82), master::MINT, 1);
        if (self.ticks() / 30) % 3 != 2 {
            let start = "TAP OR PRESS ENTER";
            centered(canvas, start, (middle, board.y + 104), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, board.y + 120), DIM, 1);
        let x = middle - 84;
        let y = board.y + board.h - 92;
        let fruit = Sprite::new(&FRUIT);
        fruit.draw(canvas, (x + 2, y), &palette::FRUIT, board);
        Sprite::new(&LEAF[0]).draw(canvas, (x + 5, y - 2), &palette::STALK, board);
        label(canvas, "EAT TO GROW AND SCORE", (x + 24, y + 3), WHITE, 1);
        let head = Sprite::new(&HEAD_RIGHT);
        head.draw(canvas, (x, y + 22), &palette::SCALES, board);
        for (ex, ey) in EYES_RIGHT {
            let at = (x + ex, y + 22 + ey);
            Sprite::new(&EYE_RIGHT[0]).draw(canvas, at, &palette::EYE, board);
        }
        label(canvas, "TURN: ARROWS OR SWIPE", (x + 24, y + 27), WHITE, 1);
        Sprite::new(&BODY).draw(canvas, (x + 1, y + 47), &palette::BAND, board);
        label(
            canvas,
            "DON'T HIT WALLS OR TAIL",
            (x + 24, y + 51),
            WHITE,
            1,
        );
    }
}

/// The middle of a cell.
fn mid(rect: Rect) -> (i32, i32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        ("HEAD_RIGHT", vec![&HEAD_RIGHT[..]]),
        ("HEAD_UP", vec![&HEAD_UP[..]]),
        ("EYE_RIGHT", EYE_RIGHT.iter().map(|f| &f[..]).collect()),
        ("EYE_UP", EYE_UP.iter().map(|f| &f[..]).collect()),
        ("TONGUE_RIGHT", vec![&TONGUE_RIGHT[..]]),
        ("TONGUE_UP", vec![&TONGUE_UP[..]]),
        ("BODY", vec![&BODY[..]]),
        ("TAIL", vec![&TAIL[..]]),
        ("JOINT_H", vec![&JOINT_H[..]]),
        ("JOINT_V", vec![&JOINT_V[..]]),
        ("FRUIT", vec![&FRUIT[..]]),
        ("LEAF", LEAF.iter().map(|f| &f[..]).collect()),
        ("SPARKLE", SPARKLE.iter().map(|f| &f[..]).collect()),
        (
            "STONE",
            vec![&STONE[..], &STONE_CRACKED[..], &STONE_PEBBLES[..]],
        ),
        ("MOSS", vec![&MOSS[..]]),
    ]
}
