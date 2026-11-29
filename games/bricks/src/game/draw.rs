//! Drawing Bricks: the chrome frame, each level's tiled backdrop, the
//! bevelled bricks with their shadows, the silver paddle and its lights,
//! the glowing ball, the shards and sparks, the HUD and the screens.
//! Sprites come from `sprites`, colours from `palette`, the shared pieces
//! from `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    BALL as BALL_ART, BRICK, BRICK_TOUGH, CAP, LIFE, PADDLE, STEEL, STUD, TILE_CIRCUIT,
    TILE_DIAMOND, TILE_HEX, TILE_WAVES,
};
use bricks_core::Brick;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Dither, Look, Sprite, banner, dither, fill, hash, logo, outlined};

/// Bricks and the paddle cast a shadow this far right and down.
const SHADOW: i32 = 3;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The steel glint crosses every this many steps.
const GLINT_EVERY: u64 = 150;
/// A hit brick flashes this many steps.
const HIT_FLASH: u64 = 6;

/// A brick's art and colours: steel, tough (two or three hits) or plain,
/// in its row's colours.
pub fn brick_art(brick: &Brick) -> (&'static [&'static str], Palette) {
    if brick.solid {
        return (&STEEL, palette::STEEL);
    }
    let colors = palette::ROWS[brick.row % palette::ROWS.len()];
    if brick.hits > 1 {
        (&BRICK_TOUGH, colors)
    } else {
        (&BRICK, colors)
    }
}

/// The backdrop tile and colours of a level.
fn backdrop(level: usize) -> (&'static [&'static str], Palette) {
    let tiles: [&'static [&'static str]; 4] =
        [&TILE_DIAMOND, &TILE_CIRCUIT, &TILE_WAVES, &TILE_HEX];
    let n = palette::BACKDROPS.len();
    (tiles[level % n], palette::BACKDROPS[level % n])
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "BRICKS", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "LEVEL" => self.field.round + 1,
                _ => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            let text = match (button.label, self.phase) {
                ("II", Phase::Paused) => ">",
                ("PAUSE", Phase::Paused) => "GO ON",
                (text, _) => text,
            };
            draw_button(
                canvas,
                &Button::new(button.action, text, button.rect),
                WHITE,
            );
        }
        if let Some(strip) = layout.drag_strip {
            draw_box(canvas, strip, None);
            let (x, y) = center(strip);
            centered(canvas, "DRAG HERE TO MOVE", (x, y), DIM, 2);
            centered(canvas, "<", (strip.x + 18, y), WHITE, 3);
            centered(canvas, ">", (strip.x + strip.w - 18, y), WHITE, 3);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Paddles left as small paddles (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let life = Sprite::new(&LIFE);
        if lives <= (rect.w - 10) / 15 {
            let width = lives * 15 - 3;
            for i in 0..lives {
                let at = (x - width / 2 + i * 15, y);
                life.draw(canvas, at, &palette::PADDLE, rect);
            }
        } else {
            life.draw(canvas, (x - 18, y), &palette::PADDLE, rect);
            label(canvas, &format!("x{lives}"), (x - 2, y - 1), WHITE, 1);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_frame(canvas, area);
        let (tile, colors) = backdrop(self.field.level());
        // A shade darker towards the bottom, where the paddle plays.
        let darker = [BLACK, colors[0], colors[1]];
        for y in (0..area.h).step_by(16) {
            let colors = if y >= area.h - 80 { &darker } else { &colors };
            for x in (0..area.w).step_by(16) {
                Sprite::new(tile).draw(canvas, (area.x + x, area.y + y), colors, area);
            }
        }
        let standing = || self.field.bricks.iter().filter(|b| b.standing());
        for brick in standing() {
            let rect = layout.to_canvas(brick.rect());
            let (art, _) = brick_art(brick);
            let at = (rect.x + SHADOW, rect.y + SHADOW);
            Sprite::new(art).draw(canvas, at, &solid(BLACK), area);
        }
        for (i, brick) in self.field.bricks.iter().enumerate() {
            if brick.standing() {
                self.draw_brick(canvas, layout, i, brick);
            }
        }
        self.draw_effects(canvas, layout);
        self.draw_paddle(canvas, layout);
        if self.phase != Phase::Over {
            self.draw_ball(canvas, layout);
        }
    }

    fn draw_brick(&self, canvas: &mut Canvas, layout: &Layout, index: usize, brick: &Brick) {
        let area = layout.field_rect();
        let rect = layout.to_canvas(brick.rect());
        let (art, colors) = brick_art(brick);
        let hit = self.effects.iter().any(|fx| {
            matches!(fx.kind, Fx::Hit(i) if i == index) && self.steps < fx.step + HIT_FLASH
        });
        let colors = if hit { palette::flash(colors) } else { colors };
        Sprite::new(art).draw(canvas, (rect.x, rect.y), &colors, area);
        if brick.hits >= 3 {
            for dx in [8, 22] {
                let at = (rect.x + dx, rect.y + 5);
                Sprite::new(&STUD).draw(canvas, at, &palette::STUD, area);
            }
        }
        if brick.solid {
            // A glint crossing the steel now and then.
            let sweep = (self.steps % GLINT_EVERY) as i32 * 3 - 20;
            let inside = Rect::new(rect.x + 1, rect.y + 1, rect.w - 3, rect.h - 3);
            for k in 0..inside.h {
                let x = inside.x + sweep - k;
                fill(
                    canvas,
                    Rect::new(x, inside.y + k, 3, 1),
                    inside,
                    master::WHITE,
                );
            }
        }
    }

    /// Shards of broken bricks falling away, a white flash where each
    /// was, and sparks off the paddle.
    fn draw_effects(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        for fx in &self.effects {
            let age = self.steps.saturating_sub(fx.step);
            let t = age as f32;
            match fx.kind {
                Fx::Hit(_) => {}
                Fx::Break(brick) => {
                    let rect = layout.to_canvas(brick.rect());
                    let (art, colors) = brick_art(&brick);
                    if age < 3 {
                        let white = [colors[2], master::WHITE, master::WHITE];
                        Sprite::new(art).draw(canvas, (rect.x, rect.y), &white, area);
                    }
                    let (cx, cy) = center(rect);
                    let seed = (brick.row * 16 + brick.column) as i64;
                    for k in 0..6 {
                        let vx = (k as f32 - 2.5) * 0.9 + hash(seed, k, 3) - 0.5;
                        let vy = -1.6 - 1.4 * hash(seed, k, 4);
                        let x = cx + (vx * t) as i32;
                        let y = cy + (vy * t + 0.18 * t * t) as i32;
                        let size = if k % 2 == 0 { 5 } else { 3 };
                        fill(canvas, Rect::new(x, y, size, 3), area, colors[1]);
                        fill(canvas, Rect::new(x, y, size, 1), area, colors[2]);
                    }
                }
                Fx::Spark(x, y) => {
                    let (x, y) = (area.x + x, area.y + y);
                    for k in 0..4 {
                        let vx = (k as f32 - 1.5) * 1.4;
                        let sx = x + (vx * t) as i32;
                        let sy = y - (2.2 * t - 0.15 * t * t) as i32;
                        let color = if age < 4 { master::WHITE } else { master::GOLD };
                        fill(canvas, Rect::new(sx, sy, 2, 2), area, color);
                    }
                }
            }
        }
    }

    /// The silver paddle with its blue end lamps (lit in turn) and a
    /// light running along its groove.
    fn draw_paddle(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let rect = layout.to_canvas(self.field.paddle());
        let (x, y) = (rect.x, rect.y);
        let parts = [
            (&PADDLE[..], x, Look::PLAIN),
            (&CAP[..], x, Look::PLAIN),
            (&CAP[..], x + rect.w - 8, Look::FLIP_X),
        ];
        for &(art, px, look) in &parts {
            let at = (px + SHADOW, y + SHADOW);
            Sprite::new(art).draw_as(canvas, at, &solid(BLACK), look, area);
        }
        Sprite::new(&PADDLE).draw(canvas, (x, y), &palette::PADDLE, area);
        let lit = (self.steps / 20) % 2;
        for (i, &(art, px, look)) in parts[1..].iter().enumerate() {
            let colors = if i as u64 == lit {
                palette::CAP_LIT
            } else {
                palette::CAP
            };
            Sprite::new(art).draw_as(canvas, (px, y), &colors, look, area);
        }
        let running = (self.steps / 5) % 5;
        for i in 0..5 {
            let color = if i == running {
                palette::LIGHTS[2]
            } else {
                palette::LIGHTS[0]
            };
            let lamp = Rect::new(x + 14 + i as i32 * 8, y + 3, 4, 2);
            fill(canvas, lamp, area, color);
        }
    }

    /// The ball: a soft glow, a short trail when it flies, the white-hot
    /// sprite on top.
    fn draw_ball(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let ball = self.field.ball;
        let rect = layout.to_canvas(FRect::new(ball.x, ball.y, BALL, BALL));
        if !self.field.stuck {
            for (k, size) in [(3, 2), (2, 3), (1, 4)] {
                let back = k as f32 * 1.4;
                let (tx, ty) = (ball.x - ball.vx * back, ball.y - ball.vy * back);
                let at = layout.to_canvas(FRect::new(tx, ty, BALL, BALL));
                let (cx, cy) = center(at);
                let color = palette::GLOW[3 - k];
                let trail = Rect::new(cx - size / 2, cy - size / 2, size, size);
                fill(canvas, trail, area, color);
            }
        }
        let glow = Rect::new(rect.x - 2, rect.y - 2, rect.w + 4, rect.h + 4);
        dither(canvas, glow, Dither::Quarter, palette::GLOW[2], area);
        Sprite::new(&BALL_ART).draw(canvas, (rect.x, rect.y), &palette::BALL, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, layout),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", master::GREEN));
                }
                lines.push(("TAP TO PLAY", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self.banner.filter(|&(_, until)| self.steps < until);
                if let Some((text, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, field, text, age);
                } else if self.field.stuck && (self.steps / 30) % 3 != 2 {
                    let hint = "LAUNCH: TAP OR SPACE";
                    let at = (middle, field.y + 300);
                    outlined(canvas, hint, at, WHITE, BLACK, 2, field);
                }
                return;
            }
        };
        dither(canvas, field, Dither::Half, BLACK, field);
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 30,
            field.y + 260 - height / 2,
            field.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A band across the field: gold for a cleared level, red with
    /// crawling stripes for a lost ball. It opens out from the middle.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let lost = text == "BALL LOST";
        let (band, open) = banner::opening(area, area.y + 284, 30, age, BANNER_GROW);
        if lost {
            let stripes = Some((master::BLACK, self.steps as i32 / 2));
            banner::plate(canvas, band, palette::PLATE_BAD, stripes, area);
        } else {
            banner::plate(canvas, band, palette::PLATE_GOOD, None, area);
        }
        if open {
            let color = if lost { master::WHITE } else { master::CREAM };
            title(canvas, text, (area.x + area.w / 2, band.y + 15), color, 2);
        }
    }

    /// The ready screen over the darkened wall: the logo, how to start,
    /// the best score and what the bricks take.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x, area.y + 130, area.w, 290);
        dither(canvas, panel, Dither::Half, BLACK, area);
        logo(
            canvas,
            "BRICKS",
            (middle, area.y + 150),
            5,
            &palette::LOGO,
            area,
        );
        let tagline = "SMASH THE WALL, BRICK BY BRICK";
        centered(canvas, tagline, (middle, area.y + 200), master::SAND, 1);
        if (self.steps / 30) % 3 != 2 {
            let start = "TAP OR PRESS SPACE";
            centered(canvas, start, (middle, area.y + 224), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 242), DIM, 1);
        let x = middle - 84;
        let mut y = area.y + 268;
        let plain = Brick {
            column: 0,
            row: 0,
            hits: 1,
            solid: false,
        };
        for (brick, text) in [
            (plain, "ONE HIT"),
            (
                Brick {
                    row: 4,
                    hits: 3,
                    ..plain
                },
                "TWO OR THREE HITS",
            ),
            (
                Brick {
                    solid: true,
                    hits: 0,
                    ..plain
                },
                "NEVER BREAKS",
            ),
        ] {
            let (art, colors) = brick_art(&brick);
            Sprite::new(art).draw(canvas, (x, y), &colors, area);
            if brick.hits >= 3 {
                for dx in [8, 22] {
                    Sprite::new(&STUD).draw(canvas, (x + dx, y + 5), &palette::STUD, area);
                }
            }
            label(canvas, text, (x + 48, y + 3), WHITE, 1);
            y += 22;
        }
    }
}

/// A chrome tube round the field, lit from the top left.
fn draw_frame(canvas: &mut Canvas, area: Rect) {
    let grow = |k: i32| Rect::new(area.x - k, area.y - k, area.w + 2 * k, area.h + 2 * k);
    for (k, color) in [
        (4, master::GREY),
        (3, master::WHITE),
        (2, master::SILVER),
        (1, master::GREY),
    ] {
        canvas.outline(grow(k), color, 1);
    }
    // Bolts along the sides.
    let frame = grow(4);
    for y in (frame.y + 12..frame.y + frame.h - 8).step_by(48) {
        for x in [frame.x + 1, frame.x + frame.w - 3] {
            canvas.fill_rect(Rect::new(x, y, 2, 2), master::BLACK);
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        ("CAP", vec![&CAP[..]]),
        ("BALL", vec![&BALL[..]]),
        ("STUD", vec![&STUD[..]]),
        ("LIFE", vec![&LIFE[..]]),
        ("BRICK", vec![&BRICK[..]]),
        ("BRICK_TOUGH", vec![&BRICK_TOUGH[..]]),
        ("STEEL", vec![&STEEL[..]]),
        ("PADDLE", vec![&PADDLE[..]]),
        (
            "TILES",
            vec![
                &TILE_DIAMOND[..],
                &TILE_CIRCUIT[..],
                &TILE_WAVES[..],
                &TILE_HEX[..],
            ],
        ),
    ]
}
