//! Drawing Bricks: the chrome frame, each level's tiled workshop wall,
//! the glazed tiles (straps, cracks and all) with their shadows, the
//! brass sled, the white-hot ball, the shards, sparks, fizzles and
//! points, the HUD and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces from `sandbox_ui::pixel`, `juice`,
//! `widgets` and `attract`. Everything on the field is clipped to it,
//! and a shake moves the field's contents, never the frame or the HUD.

use super::*;
use crate::palette;
use crate::sprites::{
    self, IRON_BLOCK, LIFE, SHARDS, SHATTER, TILE_CIRCUIT, TILE_DIAMOND, TILE_HEX, TILE_WAVES,
};
use bricks_core::{BRICK_H, BRICK_W, LEVELS};
use sandbox_ui::attract;
use sandbox_ui::juice::Sparks;
use sandbox_ui::pixel::blast::{BlastSize, SizedBlast};
use sandbox_ui::pixel::palette::solid;
use sandbox_ui::pixel::{Layers, Look, Palette, Sprite, SpriteLayer, banner, frame, hash, logo};
use sandbox_ui::pixel::{outlined, paint::fill};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, WHITE, blink_on, center, centered, draw_box,
    draw_button, draw_sound_button, fit_scale, game_over, label, life_box, stat_box, title,
    title_card,
};

/// Tiles and the sled cast a shadow this far right and down.
const SHADOW: i32 = 3;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A hit tile shows white this many steps.
const HIT_FLASH: u64 = 3;
/// A broken tile: white this many steps, then shattered until
/// `SHATTER_END`, its shards flying from then until `SHARD_END`.
const BREAK_WHITE: u64 = 2;
const SHATTER_END: u64 = 6;
const SHARD_END: u64 = 28;
/// The sled's firebox flickers every this many steps.
const FIRE_HOLD: u64 = 8;
/// A lost ball's fizzle lasts this many steps.
const FIZZLE_STEPS: u32 = 24;

/// The sled left in the LIVES box.
const LIFE_ICON: [SpriteLayer<'static>; 1] = [SpriteLayer::new(&LIFE, palette::HULL, (0, 0))];

/// The help beside the field in the landscape layout, in the words of
/// the input in use (17 letters a line at scale 2).
fn help(input: InputKind) -> &'static [&'static str] {
    match input {
        InputKind::Touch => &["DRAG: MOVE", "TAP: LAUNCH", "", "II: PAUSE"],
        InputKind::Mouse => &["MOUSE: MOVE", "CLICK: LAUNCH", "P: PAUSE", "M: SOUND"],
        InputKind::Keys => &["ARROWS: MOVE", "SPACE: LAUNCH", "P: PAUSE", "M: SOUND"],
    }
}

/// How to launch the ball, in the words of the input in use.
fn launch_hint(input: InputKind) -> &'static str {
    match input {
        InputKind::Touch => "TAP TO LAUNCH",
        InputKind::Mouse => "CLICK TO LAUNCH",
        InputKind::Keys => "SPACE TO LAUNCH",
    }
}

/// The hits a tile took to break when its level was laid out (its own
/// hits if it is not the level's).
fn full_hits(level: usize, brick: &Brick) -> u8 {
    LEVELS[level]
        .get(brick.row)
        .and_then(|line| line.as_bytes().get(brick.column))
        .map(|c| c.wrapping_sub(b'0'))
        .filter(|h| (1..=3).contains(h))
        .unwrap_or(brick.hits)
        .max(brick.hits)
}

/// A tile's layers as it stands: iron, or glazed with its straps and
/// cracks.
pub fn brick_layers(level: usize, brick: &Brick) -> [SpriteLayer<'static>; 2] {
    if brick.solid {
        return IRON_BLOCK;
    }
    let detail = sprites::tile_detail(full_hits(level, brick), brick.hits);
    sprites::tile(detail, brick.row)
}

/// The backdrop tile and colours of a level.
fn backdrop(level: usize) -> (&'static [&'static str], Palette) {
    let tiles: [&'static [&'static str]; 4] =
        [&TILE_DIAMOND, &TILE_CIRCUIT, &TILE_WAVES, &TILE_HEX];
    let n = palette::BACKDROPS.len();
    (tiles[level % n], palette::BACKDROPS[level % n])
}

/// Where the field's contents go: the field (the clip) and its origin,
/// moved by the shake.
#[derive(Clone, Copy)]
struct View {
    area: Rect,
    origin: (i32, i32),
}

impl View {
    /// A field point in canvas px.
    fn at(&self, x: f32, y: f32) -> (i32, i32) {
        (
            self.origin.0 + x.round() as i32,
            self.origin.1 + y.round() as i32,
        )
    }
}

fn shadow(_: usize, _: Palette) -> Palette {
    solid(BLACK)
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "BRICKS", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "LEVEL" => self.field.round + 1,
                "LEFT" => self.field.bricks_left() as u32,
                _ => {
                    let icon = Layers::new(&LIFE_ICON);
                    life_box(canvas, rect, name, self.field.lives, icon);
                    continue;
                }
            };
            stat_box(canvas, rect, name, &value.to_string());
        }
        if let Some((x, y)) = layout.help_pos {
            for (i, line) in help(self.input).iter().enumerate() {
                label(canvas, line, (x, y + i as i32 * 24), DIM, 2);
            }
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.phase == Phase::Paused;
            let text = match (button.label, lit) {
                ("II", true) => ">",
                ("PAUSE", true) => "GO ON",
                (text, _) => text,
            };
            let shown = Button::new(button.action, text, button.rect);
            draw_button(canvas, &shown, if lit { GOLD } else { WHITE });
        }
        if let Some(strip) = layout.drag_strip {
            draw_box(canvas, strip, None);
            let (x, y) = center(strip);
            centered(canvas, "DRAG HERE TO MOVE", (x, y), DIM, 2);
            centered(canvas, "<", (strip.x + 14, y), WHITE, 2);
            centered(canvas, ">", (strip.x + strip.w - 14, y), WHITE, 2);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_frame(canvas, area);
        let (sx, sy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            area,
            origin: (area.x + sx, area.y + sy),
        };
        self.draw_wall(canvas, view);
        if self.phase == Phase::Ready {
            // The title card covers the field.
            return;
        }
        let level = self.field.level();
        let standing = || self.field.bricks.iter().filter(|b| b.standing());
        for brick in standing() {
            let r = brick.rect();
            let (x, y) = view.at(r.x, r.y);
            let layers = brick_layers(level, brick);
            let at = (x + SHADOW, y + SHADOW);
            Layers::new(&layers).draw_swapped(canvas, at, Look::PLAIN, None, shadow, area);
        }
        for (i, brick) in self.field.bricks.iter().enumerate() {
            if brick.standing() {
                self.draw_brick(canvas, view, i, brick);
            }
        }
        self.draw_effects(canvas, view);
        self.draw_sled(canvas, view);
        if self.phase != Phase::Over {
            self.draw_ball(canvas, view);
        }
        let origin = view.origin;
        (self.popups).draw_offset(canvas, origin, area, self.steps, self.motion);
        if let Some(age) = self.flash.age(self.steps) {
            sandbox_ui::juice::screen_flash_in(canvas, area, age, palette::FLASH, self.motion);
        }
        if !self.sound_on {
            let at = (area.x + area.w / 2, area.y + 16);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
        if self.attract.playing() {
            attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
        }
    }

    /// The level's wall tiles, a shade darker towards the bottom where
    /// the sled plays. One tile more each side, so a shaken field shows
    /// no gap; the pattern moves with the field.
    fn draw_wall(&self, canvas: &mut Canvas, view: View) {
        let area = view.area;
        let (tile, colors) = backdrop(self.field.level());
        let darker = [BLACK, colors[0], colors[1]];
        let sprite = Sprite::new(tile);
        for ty in -1..=area.h / 16 {
            let colors = if ty * 16 >= area.h - 80 {
                &darker
            } else {
                &colors
            };
            for tx in -1..=area.w / 16 {
                let at = (view.origin.0 + tx * 16, view.origin.1 + ty * 16);
                sprite.draw(canvas, at, colors, area);
            }
        }
    }

    fn draw_brick(&self, canvas: &mut Canvas, view: View, index: usize, brick: &Brick) {
        let r = brick.rect();
        let at = view.at(r.x, r.y);
        let layers = brick_layers(self.field.level(), brick);
        let hit = self.effects.iter().any(|fx| {
            matches!(fx.kind, Fx::Hit(i) if i == index) && self.steps < fx.step + HIT_FLASH
        });
        let layers = Layers::new(&layers);
        if hit {
            layers.draw_white(canvas, at, Look::PLAIN, None, view.area);
        } else {
            layers.draw(canvas, at, Look::PLAIN, view.area);
        }
    }

    /// Broken tiles flashing white, shattering and flinging their
    /// shards; chips off tough tiles; brass sparks off the sled; the
    /// fizzle of a lost ball.
    fn draw_effects(&self, canvas: &mut Canvas, view: View) {
        let area = view.area;
        for fx in &self.effects {
            let age = self.steps.saturating_sub(fx.step);
            match fx.kind {
                Fx::Hit(i) => {
                    if let Some(brick) = self.field.bricks.get(i) {
                        let body = palette::tile(brick.row).0;
                        draw_shards(canvas, view, brick, age + SHATTER_END, 2, body);
                    }
                }
                Fx::Break(brick) => {
                    let r = brick.rect();
                    let at = view.at(r.x, r.y);
                    let body = if brick.solid {
                        palette::IRON
                    } else {
                        palette::tile(brick.row).0
                    };
                    if age < BREAK_WHITE {
                        let layers = brick_layers(self.field.level(), &brick);
                        Layers::new(&layers).draw_white(canvas, at, Look::PLAIN, None, area);
                    } else if age < SHATTER_END {
                        Sprite::new(&SHATTER).draw(canvas, at, &body, area);
                    }
                    draw_shards(canvas, view, &brick, age, 6, body);
                }
                Fx::Spark(x, y) => {
                    let sparks = Sparks {
                        count: 4,
                        steps: 10,
                        palette: palette::BRASS_SPARKS,
                    };
                    sparks.draw_offset(canvas, view.origin, (x, y), age, area, self.motion);
                }
                Fx::Lost(x) => {
                    let fizzle = SizedBlast {
                        size: BlastSize::Small,
                        tones: &palette::FIZZLE,
                        centre: (x, FIELD_H as i32 - 10),
                        life: (age as u32, FIZZLE_STEPS),
                        seed: i64::from(x),
                    };
                    fizzle.draw_offset(canvas, view.origin, area);
                }
            }
        }
    }

    /// The brass sled over its shadow, its firebox flickering, its deck
    /// dented for a moment after a bounce.
    fn draw_sled(&self, canvas: &mut Canvas, view: View) {
        let paddle = self.field.paddle();
        let at = view.at(paddle.x, paddle.y);
        let dent = self
            .dented
            .is_some_and(|step| self.steps < step + DENT_STEPS);
        let layers = sprites::sled(frame(self.steps, FIRE_HOLD, 2), dent);
        let sled = Layers::new(&layers);
        let shade = (at.0 + SHADOW, at.1 + SHADOW);
        sled.draw_swapped(canvas, shade, Look::PLAIN, None, shadow, view.area);
        sled.draw_keyed(canvas, at, Look::PLAIN, BLACK, view.area);
    }

    /// The ball: a short trail cooling through blues when it flies, the
    /// white-hot bead keyed in black on top (one pixel round its box).
    fn draw_ball(&self, canvas: &mut Canvas, view: View) {
        let area = view.area;
        let ball = self.field.ball;
        let half = BALL / 2.0;
        if !self.field.stuck {
            for (k, size) in [(3, 2), (2, 2), (1, 3)] {
                let back = k as f32 * 0.9;
                let (tx, ty) = (ball.x - ball.vx * back, ball.y - ball.vy * back);
                let (cx, cy) = view.at(tx + half, ty + half);
                let trail = Rect::new(cx - size / 2, cy - size / 2, size, size);
                fill(canvas, trail, area, palette::TRAIL[3 - k]);
            }
        }
        let (x, y) = view.at(ball.x, ball.y);
        let sprite = Sprite::new(&sprites::BALL);
        sprite.draw_keyed(canvas, (x - 1, y - 1), &palette::BALL, BLACK, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, field),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let over = Over {
                    score: u64::from(self.field.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: Prompt::restart(self.input),
                    step: self.steps,
                };
                let (w, h) = over.size();
                let w = w.min(field.w - 8);
                let rect = Rect::new(middle - w / 2, field.y + 170, w, h);
                game_over(canvas, rect, &over);
            }
            Phase::Playing => {
                let banner = self.banner.filter(|&(_, until)| self.steps < until);
                if let Some((text, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, field, text, age);
                } else if self.field.stuck && !self.attract.playing() && blink_on(self.steps) {
                    let hint = launch_hint(self.input);
                    let at = (middle, field.y + 330);
                    outlined(canvas, hint, at, WHITE, BLACK, 2, field);
                }
            }
        }
    }

    /// A band across the field: gold for good news, red with crawling
    /// stripes for a lost ball. It opens out from the middle.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let lost = text == "BALL LOST";
        let (band, open) = banner::opening(area, area.y + 284, 30, age, BANNER_GROW);
        if lost {
            let stripes = Some((BLACK, self.steps as i32 / 2));
            banner::plate(canvas, band, palette::PLATE_BAD, stripes, area);
        } else {
            banner::plate(canvas, band, palette::PLATE_GOOD, None, area);
        }
        if open {
            let color = if lost { WHITE } else { palette::LOGO.rows[0] };
            title(canvas, text, (area.x + area.w / 2, band.y + 15), color, 2);
        }
    }

    /// The ready screen: the logo, a tagline, what the tiles take, how
    /// to start and the best, on a card over the wall.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let plain = sprites::tile(&sprites::SPARK, 0);
        let strap = sprites::tile(&sprites::STRAP, 3);
        let straps = sprites::tile(&sprites::STRAPS, 4);
        let legend = [
            Legend {
                art: Layers::new(&plain),
                text: "ONE HIT",
            },
            Legend {
                art: Layers::new(&strap),
                text: "TWO HITS",
            },
            Legend {
                art: Layers::new(&straps),
                text: "THREE HITS",
            },
            Legend {
                art: Layers::new(&IRON_BLOCK),
                text: "NEVER BREAKS",
            },
        ];
        let title = Title {
            logo: "BRICKS",
            look: palette::LOGO,
            tagline: "BREAK THE GLAZED WALL",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let room = Rect::new(area.x + 6, area.y + 40, area.w - 12, area.h - 80);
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
        let label = self.motion.label();
        draw_button(canvas, &Button::new("motion", label, motion), WHITE);
        draw_button(canvas, &Button::new("end", "END GAME", end), WHITE);
    }
}

/// `count` shards of `brick` flying out from its middle `age` steps
/// after it broke (from [`SHATTER_END`] on), tumbling between two
/// poses and stepping down their enamel as they fall: whole pixels,
/// headings from the tile's place, so each tile throws its own.
fn draw_shards(
    canvas: &mut Canvas,
    view: View,
    brick: &Brick,
    age: u64,
    count: i64,
    body: Palette,
) {
    if !(SHATTER_END..SHARD_END).contains(&age) {
        return;
    }
    let t = (age - SHATTER_END) as f32;
    let colors = match age {
        a if a < 14 => body,
        a if a < 21 => [body[0], body[0], body[1]],
        _ => [body[0], body[0], body[0]],
    };
    let r = brick.rect();
    let seed = (brick.row * 16 + brick.column) as i64;
    for k in 0..count {
        let spread = (k as f32 - (count - 1) as f32 / 2.0) / count.max(1) as f32;
        let vx = spread * 4.0 + hash(seed, k, 3) - 0.5;
        let vy = -1.4 - 1.2 * hash(seed, k, 4);
        let x = r.x + BRICK_W / 2.0 + spread * BRICK_W * 0.6 + vx * t;
        let y = r.y + BRICK_H / 2.0 + vy * t + 0.2 * t * t;
        let shape = (k as usize + brick.column) % 3;
        let pose = ((age / 4) as usize + k as usize) % 2;
        let (sx, sy) = view.at(x - 2.0, y - 2.0);
        Sprite::new(&SHARDS[shape * 2 + pose]).draw(canvas, (sx, sy), &colors, view.area);
    }
}

/// A chrome tube round the field, lit from the top left, with bolts
/// down its sides. It holds still under a shake.
fn draw_frame(canvas: &mut Canvas, area: Rect) {
    let grow = |k: i32| Rect::new(area.x - k, area.y - k, area.w + 2 * k, area.h + 2 * k);
    for (k, color) in [(4, GREY), (3, WHITE_CHROME), (2, SILVER), (1, GREY)] {
        canvas.outline(grow(k), color, 1);
    }
    let frame = grow(4);
    for y in (frame.y + 12..frame.y + frame.h - 8).step_by(48) {
        for x in [frame.x + 1, frame.x + frame.w - 3] {
            canvas.fill_rect(Rect::new(x, y, 2, 2), BLACK);
        }
    }
}

use sandbox_ui::pixel::palette::{GREY, SILVER, WHITE as WHITE_CHROME};
