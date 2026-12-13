//! Drawing Snake: the flagstone garden, the snake (its pieces following
//! the bends, a gulp travelling down it after each meal, the head facing
//! its way with its mouth open for a fruit just ahead, blinking, pleased
//! after a meal, crossed out after a crash), the fruits in turn, the
//! juice of a meal, the bump and the turn to stone of a crash, the HUD,
//! the thumb pad and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces from `sandbox_ui::pixel`, `widgets`,
//! `juice` and `attract`; everything on the board is clipped to it, and
//! the crash's shake moves the board's contents, never the HUD.

use super::*;
use crate::palette;
use crate::sprites::snake::{NECK_H_LIGHT, NECK_H_SCALES, NECK_V_LIGHT, NECK_V_SCALES};
use crate::sprites::{
    self, ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, ARROW_UP, BUMP, FRUITS, HEAD_ICON, MOSS, STONE,
    STONE_CRACKED, STONE_PEBBLES, TAIL_ICON, TONGUE_RIGHT, TONGUE_UP, piece,
};
use sandbox_ui::attract;
use sandbox_ui::juice::{Popup, Popups, Sparks, screen_flash_in};
use sandbox_ui::pixel::palette::solid;
use sandbox_ui::pixel::{Layers, Look, Palette, Sprite, frame, hash, logo, outlined};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, WHITE, blink_on, centered, draw_box, draw_button,
    draw_sound_button, fit_scale, game_over, label, stat_box, title_card,
};

/// A drop shadow falls this far right and down.
const SHADOW: i32 = 2;
/// The bump of a crash shows each frame this many steps.
const BUMP_HOLD: u64 = 6;
/// The juice of a meal flies this many steps.
const JUICE_STEPS: u64 = 14;
/// The head blinks for 6 steps in every 150, and flicks its tongue for
/// 10 in every 90 (out of step with the blink).
const BLINK: (u64, u64) = (150, 6);
const TONGUE: (u64, u64) = (90, 10);
/// The fruit bobs a pixel every this many steps.
const BOB_HOLD: u64 = 24;
/// The thumb pad's arrows are drawn three times their art size.
const ARROW_SCALE: i32 = 3;

/// Where the board's contents go: the board (the clip) and the shake.
#[derive(Clone, Copy)]
struct View {
    area: Rect,
    shake: (i32, i32),
}

impl View {
    fn at(&self, (x, y): (i32, i32)) -> (i32, i32) {
        (x + self.shake.0, y + self.shake.1)
    }
}

/// The help beside the board in the landscape layout, in the words of
/// the input in use (9 letters a line at scale 2).
fn help(input: InputKind) -> &'static [&'static str] {
    match input {
        InputKind::Touch => &["SWIPE TO", "TURN", "", "TAP: GO"],
        InputKind::Mouse | InputKind::Keys => &["ARROWS:", "TURN", "P: PAUSE", "M: SOUND"],
    }
}

/// The side of `from` that `to` is next to.
fn side(from: Cell, to: Cell) -> Direction {
    match (to.0 - from.0, to.1 - from.1) {
        (1, 0) => Direction::Right,
        (-1, 0) => Direction::Left,
        (0, 1) => Direction::Down,
        _ => Direction::Up,
    }
}

/// `way` as an index into the head art: right, left, up, down.
fn way_index(way: Direction) -> usize {
    match way {
        Direction::Right => 0,
        Direction::Left => 1,
        Direction::Up => 2,
        Direction::Down => 3,
    }
}

/// The body piece (scales and lit band) for segment `i` of `body`,
/// swollen with a meal if `full`.
pub(super) fn piece_rows(
    body: &VecDeque<Cell>,
    i: usize,
    full: bool,
) -> (&'static [&'static str], &'static [&'static str]) {
    use crate::sprites::snake::*;
    let toward_head = side(body[i], body[i - 1]);
    if i + 1 == body.len() {
        return match toward_head {
            Direction::Left => (&TAIL_L_SCALES, &TAIL_L_LIGHT),
            Direction::Right => (&TAIL_R_SCALES, &TAIL_R_LIGHT),
            Direction::Up => (&TAIL_U_SCALES, &TAIL_U_LIGHT),
            Direction::Down => (&TAIL_D_SCALES, &TAIL_D_LIGHT),
        };
    }
    let toward_tail = side(body[i], body[i + 1]);
    use Direction::{Down as D, Left as L, Right as R, Up as U};
    match (toward_head, toward_tail) {
        (L, R) | (R, L) if full => (&FULL_H_SCALES, &FULL_H_LIGHT),
        (U, D) | (D, U) if full => (&FULL_V_SCALES, &FULL_V_LIGHT),
        (L, R) | (R, L) => (&STRAIGHT_H_SCALES, &STRAIGHT_H_LIGHT),
        (U, D) | (D, U) => (&STRAIGHT_V_SCALES, &STRAIGHT_V_LIGHT),
        (R, D) | (D, R) => (&BEND_RD_SCALES, &BEND_RD_LIGHT),
        (L, U) | (U, L) => (&BEND_LU_SCALES, &BEND_LU_LIGHT),
        (D, L) | (L, D) => (&BEND_DL_SCALES, &BEND_DL_LIGHT),
        _ => (&BEND_UR_SCALES, &BEND_UR_LIGHT),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "SNAKE", (x, y - 10), 3, &palette::LOGO, whole);
        }
        let stats = [("SCORE", self.snake.score), ("BEST", self.best)];
        for (rect, (name, value)) in layout.stat_boxes.iter().zip(stats) {
            stat_box(canvas, *rect, name, &value.to_string());
        }
        if let Some((x, y)) = layout.help_pos {
            for (i, line) in help(self.input).iter().enumerate() {
                label(canvas, line, (x, y + i as i32 * 22), DIM, 2);
            }
        }
        for button in &layout.buttons {
            self.draw_button(canvas, button);
        }
        self.draw_board(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The sound and pause buttons, and the thumb pad's arrows.
    fn draw_button(&self, canvas: &mut Canvas, button: &Button) {
        let arrow: &[&str] = match button.action {
            SOUND => return draw_sound_button(canvas, button, self.sound_on),
            "up" => &ARROW_UP,
            "down" => &ARROW_DOWN,
            "left" => &ARROW_LEFT,
            "right" => &ARROW_RIGHT,
            _ => {
                let lit = self.phase != Phase::Playing;
                let text = if lit { ">" } else { button.label };
                let shown = Button::new(button.action, text, button.rect);
                return draw_button(canvas, &shown, if lit { GOLD } else { WHITE });
            }
        };
        draw_box(canvas, button.rect, None);
        let sprite = Sprite::new(arrow);
        let (w, h) = sprite.size();
        let (cx, cy) = center(button.rect);
        // Scale 3: a 33 x 30 px arrow, read at a glance in a thumb-sized pad.
        let at = (cx - w * ARROW_SCALE / 2, cy - h * ARROW_SCALE / 2);
        let look = Look::scaled(ARROW_SCALE);
        sprite.draw_keyed_as(canvas, at, &palette::ARROW, look, BLACK, button.rect);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.board_rect();
        canvas.fill_rect(area, BLACK);
        let view = View {
            area,
            shake: self.shake.offset(self.steps, self.motion),
        };
        self.draw_floor(canvas, layout, view);
        if self.phase == Phase::Ready {
            // The title card covers the board: no snake or fruit under it.
            return;
        }
        if let Some(food) = self.snake.food {
            self.draw_fruit(canvas, layout, view, food);
        }
        self.draw_snake(canvas, layout, view);
        self.draw_juice(canvas, layout, view);
        if let Some(age) = self.flash.age(self.steps) {
            screen_flash_in(canvas, area, age, palette::FLASH, self.motion);
        }
        if !self.sound_on {
            let at = (area.x + area.w / 2, area.y + 14);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
        if self.attract.playing() {
            attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
        }
    }

    /// Flagstones in a checkerboard of two shades, some cracked or
    /// pebbled, moss in a few joints; the same garden every frame. One
    /// row and column more each side, so a shaken board shows no gap.
    fn draw_floor(&self, canvas: &mut Canvas, layout: &Layout, view: View) {
        let area = view.area;
        for y in -1..=ROWS {
            for x in -1..=COLUMNS {
                let cell = layout.cell_rect((x, y));
                let (cx, cy) = (i64::from(x), i64::from(y));
                let art: &[&str] = match hash(cx, cy, 1) {
                    h if h < 0.12 => &STONE_CRACKED,
                    h if h < 0.26 => &STONE_PEBBLES,
                    _ => &STONE,
                };
                let colors = if (x + y).rem_euclid(2) == 0 {
                    palette::STONE
                } else {
                    palette::STONE_DARK
                };
                Sprite::new(art).draw(canvas, view.at((cell.x, cell.y)), &colors, area);
            }
        }
        for y in -1..=ROWS {
            for x in -1..=COLUMNS {
                if hash(i64::from(x), i64::from(y), 2) < 0.1 {
                    let cell = layout.cell_rect((x, y));
                    let at = view.at((cell.x - 2, cell.y + cell.h - 4));
                    Sprite::new(&MOSS).draw(canvas, at, &palette::MOSS, area);
                }
            }
        }
    }

    /// The fruit of the moment (apple, pear, plum in turn) bobbing on its
    /// cell over its shadow.
    fn draw_fruit(&self, canvas: &mut Canvas, layout: &Layout, view: View, food: Cell) {
        let area = view.area;
        let fruit = Layers::new(&FRUITS[self.snake.score as usize % 3]);
        let bob = frame(self.steps, BOB_HOLD, 2) as i32;
        let (cx, cy) = view.at(mid(layout.cell_rect(food)));
        let at = (cx - 6, cy - 6);
        fruit.draw_swapped(
            canvas,
            (at.0 + 1, at.1 + SHADOW - 1),
            Look::PLAIN,
            None,
            |_, _| solid(BLACK),
            area,
        );
        fruit.draw(canvas, (at.0, at.1 - bob - 1), Look::PLAIN, area);
    }

    /// The colours of segment `i`: stone once the crash's ripple has
    /// reached it, a lighter band every fourth (kept with its segment as
    /// the snake moves), else the scales.
    fn segment_colors(&self, i: usize) -> (Palette, Palette) {
        if let Some((at, _)) = self.crash {
            let start = at + u64::from(CRASH_STOP);
            let length = self.snake.body.len().max(1) as u64;
            let turns = start + i as u64 * STONE_STEPS / length;
            if self.steps > turns && i > 0 {
                return (palette::STONE_SCALES, palette::STONE_LIGHT);
            }
        }
        let id = self.moves + 1_000 - i as u64;
        if i > 0 && id.is_multiple_of(4) {
            (palette::BAND_SCALES, palette::BAND_LIGHT)
        } else {
            (palette::SCALES, palette::LIGHT)
        }
    }

    /// The snake from its tail up: every shadow, then the necks between
    /// cells, then the pieces (bent where the body bends, swollen where a
    /// meal is), then the head.
    fn draw_snake(&self, canvas: &mut Canvas, layout: &Layout, view: View) {
        let area = view.area;
        let body = &self.snake.body;
        let centers: Vec<(i32, i32)> = body
            .iter()
            .map(|&c| view.at(mid(layout.cell_rect(c))))
            .collect();
        let shadow = |_, _| solid(BLACK);
        let necks = |i: usize| -> ([&'static [&'static str]; 2], (i32, i32)) {
            let (a, b) = (centers[i], centers[i - 1]);
            let (mx, my) = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            if a.1 == b.1 {
                ([&NECK_H_SCALES, &NECK_H_LIGHT], (mx - 2, my - 7))
            } else {
                ([&NECK_V_SCALES, &NECK_V_LIGHT], (mx - 7, my - 2))
            }
        };
        let full = |i: usize| self.meals.iter().any(|&m| self.moves - m == i as u64);
        for i in (1..centers.len()).rev() {
            let (rows, at) = necks(i);
            let layers = piece((rows[0], rows[1]), palette::SCALES, palette::LIGHT);
            let (x, y) = centers[i];
            let shade = (at.0 + SHADOW, at.1 + SHADOW);
            Layers::new(&layers).draw_swapped(canvas, shade, Look::PLAIN, None, shadow, area);
            let layers = piece(
                piece_rows(body, i, full(i)),
                palette::SCALES,
                palette::LIGHT,
            );
            let shade = (x - 7 + SHADOW, y - 7 + SHADOW);
            Layers::new(&layers).draw_swapped(canvas, shade, Look::PLAIN, None, shadow, area);
        }
        if let Some(&(x, y)) = centers.first() {
            let shade = (x - 8 + SHADOW, y - 8 + SHADOW);
            let layers = sprites::head(
                way_index(self.snake.heading),
                false,
                0,
                palette::SCALES,
                palette::FACE,
            );
            Layers::new(&layers).draw_swapped(canvas, shade, Look::PLAIN, None, shadow, area);
        }
        for i in (1..centers.len()).rev() {
            let (rows, at) = necks(i);
            let (scales, light) = self.segment_colors(i);
            Layers::new(&piece((rows[0], rows[1]), scales, light)).draw(
                canvas,
                at,
                Look::PLAIN,
                area,
            );
        }
        for i in (1..centers.len()).rev() {
            let (x, y) = centers[i];
            let (scales, light) = self.segment_colors(i);
            let layers = piece(piece_rows(body, i, full(i)), scales, light);
            Layers::new(&layers).draw(canvas, (x - 7, y - 7), Look::PLAIN, area);
        }
        if let Some(&head) = centers.first() {
            self.draw_head(canvas, layout, view, head);
        }
    }

    /// The head facing the snake's way: its mouth open for a fruit one or
    /// two cells ahead, pleased after a meal, blinking now and then, its
    /// tongue flicking; red with crossed-out eyes after a crash.
    fn draw_head(&self, canvas: &mut Canvas, layout: &Layout, view: View, (cx, cy): (i32, i32)) {
        let area = view.area;
        let dead = self.crash.is_some();
        let way = self.snake.heading;
        let (dx, dy) = way.delta();
        let head = self.snake.head();
        let near = |n: i32| Some((head.0 + dx * n, head.1 + dy * n));
        let open = !dead && (self.snake.food == near(1) || self.snake.food == near(2));
        let pleased = self
            .eaten
            .is_some_and(|(.., at)| self.steps < at + PLEASED_STEPS);
        let face = match self.steps % BLINK.0 {
            _ if dead => 3,
            _ if pleased => 2,
            t if t < BLINK.1 => 1,
            _ => 0,
        };
        let at = (cx - 8, cy - 8);
        if !dead && !open && (self.steps + 40) % TONGUE.0 < TONGUE.1 {
            let (rows, place, look): (&[&str], (i32, i32), Look) = match way {
                Direction::Right => (&TONGUE_RIGHT, (16, 6), Look::PLAIN),
                Direction::Left => (&TONGUE_RIGHT, (-5, 6), Look::FLIP_X),
                Direction::Up => (&TONGUE_UP, (6, -5), Look::PLAIN),
                Direction::Down => (
                    &TONGUE_UP,
                    (6, 16),
                    Look {
                        flip_y: true,
                        ..Look::PLAIN
                    },
                ),
            };
            let place = (at.0 + place.0, at.1 + place.1);
            Sprite::new(rows).draw_as(canvas, place, &palette::TONGUE, look, area);
        }
        let (scales, colors) = if dead {
            (palette::HURT, palette::HURT_FACE)
        } else {
            (palette::SCALES, palette::FACE)
        };
        let layers = sprites::head(way_index(way), open, face, scales, colors);
        Layers::new(&layers).draw(canvas, at, Look::PLAIN, area);
        let _ = layout;
    }

    /// The juice and +1 of the last meal, and the bump of a crash.
    fn draw_juice(&self, canvas: &mut Canvas, layout: &Layout, view: View) {
        let area = view.area;
        if let Some((cell, kind, at)) = self.eaten {
            let centre = mid(layout.cell_rect(cell));
            let age = self.steps.saturating_sub(at);
            let juice = Sparks {
                count: 6,
                steps: JUICE_STEPS,
                palette: palette::JUICE[kind],
            };
            juice.draw_offset(canvas, view.shake, centre, age, area, self.motion);
            if self.banner.is_none_or(|(_, until)| self.steps >= until) {
                let mut popups: Popups<1> = Popups::default();
                let rise = (centre.0, centre.1 - 10);
                popups.push(Popup::new("+1", rise, GOLD, at).rising(12).scaled(2));
                popups.draw_offset(canvas, view.shake, area, self.steps, self.motion);
            }
        }
        if let Some((at, way)) = self.crash {
            let age = self.steps.saturating_sub(at);
            let frame = (age / BUMP_HOLD) as usize;
            if frame < BUMP.len() {
                let (cx, cy) = view.at(mid(layout.cell_rect(self.snake.head())));
                let (dx, dy) = way.delta();
                let half = layout.cell / 2;
                let hit = (cx + dx * half, cy + dy * half);
                let look = Look::PLAIN;
                let sprite = Sprite::new(&BUMP[frame]);
                sprite.draw_centered(canvas, hit, &palette::BUMP, look, area);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_rect();
        let middle = area.x + area.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let over = Over {
                    score: u64::from(self.snake.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: Prompt::restart(self.input),
                    step: self.steps,
                };
                let (w, h) = over.size();
                let w = w.min(area.w - 8);
                let rect = Rect::new(middle - w / 2, area.y + 60, w, h);
                game_over(canvas, rect, &over);
                if self.snake.status == Status::Won {
                    // Over a board full of snake: outlined, like the banner.
                    let at = (middle, area.y + 36);
                    outlined(canvas, "BOARD FULL!", at, GOLD, BLACK, 2, area);
                }
            }
            Phase::Playing => {
                let banner = self.banner.filter(|&(_, until)| self.steps < until);
                if let Some((text, _)) = banner
                    && blink_on(self.steps)
                {
                    outlined(canvas, text, (middle, area.y + 40), GOLD, BLACK, 2, area);
                }
            }
        }
    }

    /// The ready screen: the logo, a tagline, a legend, how to start and
    /// the best, on a card over the garden.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let legend = [
            Legend {
                art: Layers::new(&FRUITS[0]),
                text: "EAT TO GROW",
            },
            Legend {
                art: Layers::new(&HEAD_ICON),
                text: "SWIPE TO TURN",
            },
            Legend {
                art: Layers::new(&TAIL_ICON),
                text: "MISS WALLS, TAIL",
            },
        ];
        let title = Title {
            logo: "SNAKE",
            look: palette::LOGO,
            tagline: "EAT, GROW, DON'T BITE",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let room = Rect::new(area.x + 6, area.y + 6, area.w - 12, area.h - 12);
        title_card(canvas, room, &title);
    }

    /// The pause box: PAUSED, how to go on, the reduced-motion switch
    /// and the way to end the game.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let (rect, motion, end) = layout.pause_box();
        draw_box(canvas, rect, None);
        let middle = rect.x + rect.w / 2;
        centered(canvas, "PAUSED", (middle, rect.y + 22), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        let scale = fit_scale(prompt, rect.w - 8);
        centered(canvas, prompt, (middle, rect.y + 50), WHITE, scale);
        draw_button(
            canvas,
            &Button::new("motion", self.motion.label(), motion),
            WHITE,
        );
        draw_button(canvas, &Button::new("end", "END GAME", end), WHITE);
    }
}

/// The middle of a cell.
fn mid(rect: Rect) -> (i32, i32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

/// The centre of a rect.
fn center(rect: Rect) -> (i32, i32) {
    mid(rect)
}
