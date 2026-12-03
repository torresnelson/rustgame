//! Drawing Blast: the night quarry (gravel floor, a granite wall round
//! it, bevelled pillars and sandstone blocks casting shadows down and
//! right), the exit hatch, pickups on gold tablets, lantern-bombs with a
//! flickering flame and a fizzing wick, crosses of flame, crumbling
//! blocks, slimes, bats and wisps, the miners, the squeeze's falling
//! stones, the HUD and touch controls, banners and the screens. Sprites
//! come from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the grid is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    ARM_H, ARM_V, BAT, BLOCK, CAGE, CENTRE, CRUMBLE, END_H, END_V, EXIT, FLOOR, FLOOR_CRACKED,
    GLOW, HEAD_DOWN, HEAD_SIDE, HEAD_UP, HELMET, ICON_BOMB, ICON_RANGE, ICON_SPEED, MINER_DOWN,
    MINER_SIDE, MINER_UP, PILLAR, SLIME, SPARK, STONE, TABLET, WALL, WISP,
};
use blast_core::{
    CRUMBLE_STEPS, DYING_STEPS, ENEMY_DYING_STEPS, Enemy, HISS_STEPS, HURRY_STEPS, Kind, Life,
    Part, Player, Power, SQUEEZE_EVERY, SQUEEZE_STEPS, STICK_RADIUS, SUB, Stage, Tile, WINS_NEEDED,
    cells, next,
};
use sandbox_ui::pixel::banner::{opening, plate};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, flash, solid};
use sandbox_ui::pixel::{Burst, Dither, Look, Sprite, dither, frame, hash, logo, ring};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    fill_disc, label, title,
};
use sandbox_ui::{BLACK, Canvas, Rgb};

/// A banner's band grows to the grid's width over this many steps.
const BANNER_GROW: u64 = 8;
const BANNER_H: i32 = 28;
/// Shadows cast by pillars and blocks onto the floor are this deep.
const SHADOW: i32 = 3;
/// Room above a box for its title, kept when the box is turned.
const TITLE_ROOM: i32 = 4;
/// A caught miner flashes this many steps, then bursts.
const FLASH_STEPS: u32 = 24;

/// Draws a legend icon with its top-left at the given point.
type Icon<'a> = &'a dyn Fn(&mut Canvas, (i32, i32));

/// An enemy kind's frames and colours.
pub fn enemy_art(kind: Kind) -> ([&'static [&'static str]; 2], Palette) {
    match kind {
        Kind::Slime => ([&SLIME[0], &SLIME[1]], palette::SLIME),
        Kind::Bat => ([&BAT[0], &BAT[1]], palette::BAT),
        Kind::Wisp => ([&WISP[0], &WISP[1]], palette::WISP),
    }
}

/// A pickup's icon and its colours.
pub fn power_art(power: Power) -> (&'static [&'static str], Palette) {
    match power {
        Power::Bomb => (&ICON_BOMB, palette::ICON_BOMB),
        Power::Range => (&ICON_RANGE, palette::ICON_RANGE),
        Power::Speed => (&ICON_SPEED, palette::ICON_SPEED),
    }
}

/// A flame piece's sprite and how it is turned.
pub fn flame_art(part: Part) -> (&'static [&'static str], Look) {
    let flip_x = Look::FLIP_X;
    let flip_y = Look {
        flip_y: true,
        ..Look::PLAIN
    };
    match part {
        Part::Centre => (&CENTRE, Look::PLAIN),
        Part::Arm(true) => (&ARM_H, Look::PLAIN),
        Part::Arm(false) => (&ARM_V, Look::PLAIN),
        Part::End(Dir::Right) => (&END_H, Look::PLAIN),
        Part::End(Dir::Left) => (&END_H, flip_x),
        Part::End(Dir::Down) => (&END_V, Look::PLAIN),
        Part::End(Dir::Up) => (&END_V, flip_y),
    }
}

/// A miner's body and head for the way it faces, and the look.
pub fn miner_art(
    facing: Dir,
    step: usize,
) -> (&'static [&'static str], &'static [&'static str], Look) {
    match facing {
        Dir::Down => (&MINER_DOWN[step], &HEAD_DOWN, Look::PLAIN),
        Dir::Up => (&MINER_UP[step], &HEAD_UP, Look::PLAIN),
        Dir::Left => (&MINER_SIDE[step], &HEAD_SIDE, Look::PLAIN),
        Dir::Right => (&MINER_SIDE[step], &HEAD_SIDE, Look::FLIP_X),
    }
}

/// Draw `paint` into a canvas the size of `rect` and copy it onto
/// `canvas` upside down: for the player across the table. A box's title
/// sticks out above it, so a strip of [`TITLE_ROOM`] above is copied too
/// (to below the box), where anything is drawn.
fn turned(canvas: &mut Canvas, rect: Rect, paint: impl FnOnce(&mut Canvas, Rect)) {
    let mut part = Canvas::new(rect.w, rect.h + TITLE_ROOM);
    paint(&mut part, Rect::new(0, TITLE_ROOM, rect.w, rect.h));
    for y in 0..rect.h + TITLE_ROOM {
        for x in 0..rect.w {
            let Some(color) = part.get(x, y) else {
                continue;
            };
            if y >= TITLE_ROOM || color != BLACK {
                canvas.set(
                    rect.x + rect.w - 1 - x,
                    rect.y + rect.h + TITLE_ROOM - 1 - y,
                    color,
                );
            }
        }
    }
}

/// A lantern-bomb with its top-left at `at`: the flame, the cage, the
/// wick; `hot` near the end of its fuse.
fn draw_lantern(
    canvas: &mut Canvas,
    at: (i32, i32),
    beat: usize,
    hot: bool,
    look: Look,
    area: Rect,
) {
    let glow = if hot {
        palette::GLOW_HOT
    } else {
        palette::GLOW
    };
    let scale = look.scale;
    Sprite::new(&CAGE).draw_as(
        canvas,
        (at.0 + scale, at.1 + scale),
        &solid(BLACK),
        look,
        area,
    );
    Sprite::new(&GLOW[beat]).draw_as(canvas, at, &glow, look, area);
    Sprite::new(&CAGE).draw_as(canvas, at, &palette::CAGE, look, area);
    let wick = (at.0 + 8 * scale, at.1);
    Sprite::new(&SPARK[beat]).draw_as(canvas, wick, &palette::SPARK, look, area);
}

/// A pickup tablet with its icon, top-left at `at`.
fn draw_pickup(canvas: &mut Canvas, at: (i32, i32), power: Power, area: Rect) {
    Sprite::new(&TABLET).draw(canvas, at, &palette::TABLET, area);
    let (icon, colors) = power_art(power);
    Sprite::new(icon).draw(canvas, (at.0 + 2, at.1 + 2), &colors, area);
}

/// The three powers of a miner as icons with numbers, from `at`.
fn draw_powers(canvas: &mut Canvas, at: (i32, i32), player: &Player, area: Rect) {
    let values = [
        player.capacity as i32,
        player.range,
        player.speed_ups as i32 + 1,
    ];
    for (k, (power, value)) in Power::ALL.into_iter().zip(values).enumerate() {
        let x = at.0 + k as i32 * 22;
        let (icon, colors) = power_art(power);
        Sprite::new(icon).draw(canvas, (x, at.1), &colors, area);
        label(canvas, &value.to_string(), (x + 10, at.1 + 1), WHITE, 1);
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        self.draw_hud(canvas, layout);
        self.draw_board(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_sticks(canvas, layout);
        }
        self.draw_message(canvas, layout);
        if !self.sound_on {
            let area = layout.field_rect();
            let at = (area.x + 30, area.y + area.h - 6);
            sandbox_ui::pixel::outlined(canvas, "SOUND OFF", at, DIM, BLACK, 1, area);
        }
    }

    fn draw_hud(&self, canvas: &mut Canvas, layout: &Layout) {
        let hud = layout.hud(self.mode());
        let blast = &self.blast;
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if !layout.portrait {
            logo(canvas, "BLAST", (48, 4), 2, &palette::LOGO, whole);
        }
        for &(name, rect) in &hud.boxes {
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => blast.score.to_string(),
                "BEST" => self.best.to_string(),
                "LEVEL" | "ROUND" => blast.level.to_string(),
                "FOES" => blast.enemies_left().to_string(),
                "MINER" => {
                    self.draw_miner_box(canvas, rect);
                    continue;
                }
                _ => {
                    let p = usize::from(name == "P2");
                    if hud.turned[p] {
                        turned(canvas, rect, |c, r| self.draw_player_box(c, r, p, name));
                    } else {
                        self.draw_player_box(canvas, rect, p, name);
                    }
                    continue;
                }
            };
            draw_box(canvas, rect, Some(name));
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        let paused = self.phase == Phase::Paused;
        let pause = &hud.pause;
        let text = if paused { ">" } else { pause.label };
        draw_button(
            canvas,
            &Button::new(pause.action, text, pause.rect),
            if paused { GOLD } else { WHITE },
        );
        draw_sound_button(canvas, &hud.sound, self.sound_on);
        for (p, &rect) in hud.bombs.iter().enumerate() {
            if hud.turned[p] {
                turned(canvas, rect, |c, r| self.draw_bomb_button(c, r, p));
            } else {
                self.draw_bomb_button(canvas, rect, p);
            }
        }
        for &rect in &hud.pads {
            draw_box(canvas, rect, None);
            let (x, y) = center(rect);
            ring(canvas, (x, y), STICK_RADIUS, 1, master::NIGHT, rect);
            centered(canvas, "MOVE", (x, y), DIM, 1);
        }
        self.draw_clock(canvas, hud.time_pos);
    }

    /// The clock, red and blinking once time is short.
    fn draw_clock(&self, canvas: &mut Canvas, at: (i32, i32)) {
        let left = self.blast.time_left;
        let short = match self.mode() {
            Mode::Solo => HURRY_STEPS,
            Mode::Versus => SQUEEZE_STEPS,
        };
        let seconds = left.div_ceil(60);
        let text = format!("{}:{:02}", seconds / 60, seconds % 60);
        let color = if left > short {
            WHITE
        } else if (self.steps / 15).is_multiple_of(2) {
            RED
        } else {
            GOLD
        };
        centered(canvas, &text, at, color, 2);
    }

    /// Lives as helmets, and the miner's powers.
    fn draw_miner_box(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("MINER"));
        let helmet = Sprite::new(&HELMET);
        for i in 0..self.blast.lives as i32 {
            helmet.draw(
                canvas,
                (rect.x + 8 + i * 11, rect.y + 8),
                &palette::HEAD,
                rect,
            );
        }
        if let Some(player) = self.blast.players.first() {
            draw_powers(canvas, (rect.x + 8, rect.y + 24), player, rect);
        }
    }

    /// A versus player's box: their miner, the rounds they won as lit
    /// lanterns, their powers. `area` is the box (on a turned canvas for
    /// player 2 upright).
    fn draw_player_box(&self, canvas: &mut Canvas, rect: Rect, p: usize, name: &str) {
        draw_box(canvas, rect, Some(name));
        let colors = palette::MINER[p];
        let (body, head, look) = miner_art(Dir::Down, 0);
        let at = (rect.x + 8, rect.y + 9);
        Sprite::new(body).draw_as(canvas, at, &colors, look, rect);
        Sprite::new(head).draw_as(canvas, at, &palette::HEAD, look, rect);
        for k in 0..WINS_NEEDED {
            let lit = k < self.blast.wins[p];
            let at = (rect.x + 30 + k as i32 * 18, rect.y + 8);
            if lit {
                draw_lantern(canvas, at, 0, false, Look::PLAIN, rect);
            } else {
                let dark = [BLACK, master::NIGHT, master::GREY];
                Sprite::new(&CAGE).draw(canvas, at, &dark, rect);
            }
        }
        if let Some(player) = self.blast.players.get(p) {
            draw_powers(canvas, (rect.x + 8, rect.y + 34), player, rect);
        }
    }

    /// A BOMB button: a big lantern and its name.
    fn draw_bomb_button(&self, canvas: &mut Canvas, rect: Rect, p: usize) {
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        let beat = frame(self.steps + p as u64 * 5, 8, 2);
        draw_lantern(canvas, (x - 16, y - 24), beat, false, Look::scaled(2), rect);
        let color = if self.mode() == Mode::Versus {
            palette::MINER[p][2]
        } else {
            WHITE
        };
        centered(canvas, "BOMB", (x, y + 14), color, 2);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let blast = &self.blast;
        let board = &blast.board;
        let crumbling = |cell| blast.crumbling.iter().find(|&&(c, _)| c == cell);
        // Floor, wall, pillars, whole blocks.
        for cell in cells() {
            let rect = layout.cell_rect(cell);
            let at = (rect.x, rect.y);
            let tile = board.tile(cell);
            let (art, colors): (&[&str], Palette) = match tile {
                Tile::Wall => (&WALL, palette::WALL),
                Tile::Pillar => (&PILLAR, palette::PILLAR),
                Tile::Block if crumbling(cell).is_none() => (&BLOCK, palette::BLOCK),
                _ if hash(i64::from(cell.0), i64::from(cell.1), 13) < 0.15 => {
                    (&FLOOR_CRACKED, palette::FLOOR)
                }
                _ => (&FLOOR, palette::FLOOR),
            };
            Sprite::new(art).draw(canvas, at, &colors, area);
        }
        // Things standing up shade the floor below and right of them.
        let tall = |cell| {
            matches!(board.tile(cell), Tile::Pillar | Tile::Block | Tile::Stone)
                && crumbling(cell).is_none()
        };
        for cell in cells() {
            if board.tile(cell).solid() || tall(cell) {
                continue;
            }
            let rect = layout.cell_rect(cell);
            if tall(next(cell, Dir::Up)) || board.tile(next(cell, Dir::Up)) == Tile::Wall {
                let band = Rect::new(rect.x, rect.y, rect.w, SHADOW);
                dither(canvas, band, Dither::Half, BLACK, area);
            }
            if tall(next(cell, Dir::Left)) || board.tile(next(cell, Dir::Left)) == Tile::Wall {
                let band = Rect::new(rect.x, rect.y, SHADOW, rect.h);
                dither(canvas, band, Dither::Half, BLACK, area);
            }
        }
        if let Some(cell) = blast.exit {
            let rect = layout.cell_rect(cell);
            let colors = match (blast.exit_open, frame(self.steps, 12, 2)) {
                (false, _) => palette::EXIT_SHUT,
                (true, 0) => palette::EXIT_OPEN,
                (true, _) => palette::EXIT_GLOW,
            };
            Sprite::new(&EXIT).draw(canvas, (rect.x, rect.y), &colors, area);
        }
        for pickup in &blast.pickups {
            let rect = layout.cell_rect(pickup.cell);
            let bob = frame(self.steps + rect.x as u64, 12, 2) as i32;
            let shadow = Rect::new(rect.x + 4, rect.y + 14, 10, 2);
            dither(canvas, shadow, Dither::ThreeQuarters, BLACK, area);
            draw_pickup(canvas, (rect.x + 2, rect.y + 1 - bob), pickup.power, area);
        }
        for bomb in &blast.bombs {
            let rect = layout.cell_rect(bomb.cell);
            let hot = bomb.fuse < HISS_STEPS;
            let hold = if hot { 3 } else { 8 };
            let beat = frame(self.steps + rect.x as u64, hold, 2);
            let blink = hot && (self.steps / 3).is_multiple_of(2);
            draw_lantern(canvas, (rect.x, rect.y), beat, blink, Look::PLAIN, area);
        }
        for flame in &blast.flames {
            let rect = layout.cell_rect(flame.cell);
            let (art, look) = flame_art(flame.part);
            let flicker = (self.steps / 3).is_multiple_of(2);
            let colors = match (flame.age, flicker) {
                (0..8, _) => palette::FLAME_HOT,
                (8..18, true) => palette::FLAME_HOT,
                (8..18, false) | (18..24, _) => palette::FLAME,
                _ => palette::FLAME_COOL,
            };
            Sprite::new(art).draw_as(canvas, (rect.x, rect.y), &colors, look, area);
        }
        for &(cell, age) in &blast.crumbling {
            let rect = layout.cell_rect(cell);
            let piece = (age * 3 / CRUMBLE_STEPS).min(2) as usize;
            Sprite::new(&CRUMBLE[piece]).draw(canvas, (rect.x, rect.y), &palette::HOT_BLOCK, area);
        }
        for cell in cells().filter(|&c| board.tile(c) == Tile::Stone) {
            let rect = layout.cell_rect(cell);
            Sprite::new(&STONE).draw(canvas, (rect.x, rect.y), &palette::STONE, area);
        }
        self.draw_falling_stone(canvas, layout);
        for enemy in &blast.enemies {
            self.draw_enemy(canvas, layout, enemy);
        }
        for (p, player) in blast.players.iter().enumerate() {
            self.draw_miner(canvas, layout, p, player);
        }
    }

    /// The squeeze's next stone: its shadow darkens the cell and the
    /// cell's edge flashes red until it lands.
    fn draw_falling_stone(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some((cell, left)) = self.blast.next_stone() else {
            return;
        };
        let area = layout.field_rect();
        let rect = layout.cell_rect(cell);
        let level = match left * 3 / SQUEEZE_EVERY {
            2.. => Dither::Quarter,
            1 => Dither::Half,
            _ => Dither::ThreeQuarters,
        };
        dither(canvas, rect, level, BLACK, area);
        if (self.steps / 4).is_multiple_of(2) {
            canvas.outline(rect, RED, 1);
        }
    }

    /// An enemy on its place, stepping on its own beat; defeated, a burst.
    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let (x, y) = px(layout, enemy.pos);
        if let Some(t) = enemy.dying {
            let burst = Burst {
                center: (x, y),
                age: t,
                steps: ENEMY_DYING_STEPS,
                scale: 1,
                speed: 0.6,
                seed: i64::from(x * 31 + y),
            };
            FIRE.draw(canvas, burst, area);
            return;
        }
        let (frames, colors) = enemy_art(enemy.kind);
        let beat = frame(u64::from(enemy.age) + x as u64, 10, 2);
        let at = (x - 8, y - 8);
        let sprite = Sprite::new(frames[beat]);
        sprite.draw(canvas, (at.0 + 1, at.1 + 1), &solid(BLACK), area);
        sprite.draw(canvas, at, &colors, area);
    }

    /// A miner facing its way, stepping while it walks; blinking while
    /// safe; caught, it flashes and blackens, then bursts.
    fn draw_miner(&self, canvas: &mut Canvas, layout: &Layout, p: usize, player: &Player) {
        let area = layout.field_rect();
        let (x, y) = px(layout, player.pos);
        let (colors, head) = match player.life {
            Life::Out => return,
            Life::Dying(t) if t >= FLASH_STEPS => {
                let burst = Burst {
                    center: (x, y),
                    age: t - FLASH_STEPS,
                    steps: DYING_STEPS - FLASH_STEPS,
                    scale: 1,
                    speed: 0.8,
                    seed: i64::from(p as i32 * 7 + x),
                };
                FIRE.draw(canvas, burst, area);
                return;
            }
            Life::Dying(t) if (t / 3).is_multiple_of(2) => {
                (flash(palette::MINER[p]), flash(palette::HEAD))
            }
            Life::Dying(_) => (palette::SOOT, palette::SOOT),
            Life::Alive => (palette::MINER[p], palette::HEAD),
        };
        if player.safe > 0 && (player.safe / 4).is_multiple_of(2) {
            return;
        }
        let step = if player.moving {
            (player.walked / (4 * SUB) as u32 % 2) as usize
        } else {
            0
        };
        let (body, face, look) = miner_art(player.facing, step);
        let at = (x - 8, y - 8);
        Sprite::new(body).draw_as(canvas, (at.0 + 1, at.1 + 1), &solid(BLACK), look, area);
        Sprite::new(face).draw_as(canvas, (at.0 + 1, at.1 + 1), &solid(BLACK), look, area);
        Sprite::new(body).draw_as(canvas, at, &colors, look, area);
        Sprite::new(face).draw_as(canvas, at, &head, look, area);
    }

    /// Each thumbstick where its thumb landed, the knob where it points.
    fn draw_sticks(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        for touch in &self.touches {
            let Control::Stick(p) = touch.control else {
                continue;
            };
            ring(canvas, touch.start, STICK_RADIUS, 2, WHITE, whole);
            let (dx, dy) = (touch.at.0 - touch.start.0, touch.at.1 - touch.start.1);
            let reach = ((dx * dx + dy * dy) as f32).sqrt().max(1.0);
            let k = (STICK_RADIUS as f32 / reach).min(1.0);
            let knob = (
                touch.start.0 as f32 + dx as f32 * k,
                touch.start.1 as f32 + dy as f32 * k,
            );
            let [dark, _, light] = palette::MINER[p];
            fill_disc(canvas, knob, 9.0, dark);
            fill_disc(canvas, knob, 7.0, light);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, layout),
            Phase::Paused => {
                let rect = Rect::new(area.x + 40, area.y + 60, area.w - 80, 100);
                draw_box(canvas, rect, None);
                centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
                let hint = if self.web { "TAP TO GO ON" } else { "P: GO ON" };
                centered(canvas, hint, (middle, rect.y + 42), WHITE, 1);
                let menu = layout.menu_button();
                draw_button(canvas, &Button::new("menu", "MENU", menu), WHITE);
                if !self.web {
                    centered(canvas, "Q", (menu.x + menu.w + 10, center(menu).1), DIM, 1);
                }
            }
            Phase::Over => self.draw_over(canvas, layout),
            Phase::Playing => self.draw_banner(canvas, layout),
        }
    }

    fn draw_banner(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let Some(banner) = self.banner.as_ref().filter(|b| self.steps < b.until) else {
            return;
        };
        let age = (self.steps + BANNER_STEPS).saturating_sub(banner.until);
        let top = area.y + 64;
        let (band, open) = opening(area, top, BANNER_H, age, BANNER_GROW);
        let (colors, stripes) = if banner.warning {
            let offset = (self.steps / 2) as i32;
            (palette::WARNING, Some((master::MAROON, offset)))
        } else {
            (palette::PLATE, None)
        };
        plate(canvas, band, colors, stripes, area);
        if !open {
            return;
        }
        title(canvas, &banner.text, (middle, band.y + 13), WHITE, 2);
        if matches!(self.blast.stage, Stage::Cleared { .. }) {
            let bonus = format!("TIME BONUS {}", self.blast.bonus);
            let at = (middle, band.y + BANNER_H + 10);
            sandbox_ui::pixel::outlined(canvas, &bonus, at, GOLD, BLACK, 1, area);
        }
    }

    /// The ready screen: the logo, the 1P and 2P choice, the best score
    /// and a legend, in a panel over the grid.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let panel = Rect::new(area.x + 4, area.y + 4, area.w - 8, area.h - 8);
        let middle = area.x + area.w / 2;
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "BLAST",
            (middle, panel.y + 8),
            4,
            &palette::LOGO,
            panel,
        );
        let tagline = "LANTERNS, FLAMES AND RUBBLE";
        centered(canvas, tagline, (middle, panel.y + 46), master::SAND, 1);
        let names = ["1 PLAYER", "2 PLAYERS"];
        for (k, (rect, name)) in layout.options().into_iter().zip(names).enumerate() {
            let chosen = (k == 1) == (self.choice == Mode::Versus);
            draw_box(canvas, rect, None);
            let color = if chosen { GOLD } else { DIM };
            centered(canvas, name, center(rect), color, 2);
            if chosen {
                let beat = frame(self.steps, 8, 2);
                let at = (rect.x + 4, rect.y + 3);
                draw_lantern(canvas, at, beat, false, Look::PLAIN, panel);
            }
        }
        if (self.steps / 30) % 3 != 2 {
            let start = if self.web {
                "TAP A MODE TO START"
            } else {
                "PRESS 1 OR 2, OR ENTER"
            };
            centered(canvas, start, (middle, panel.y + 116), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 128), DIM, 1);
        let beat = frame(self.steps, 10, 2);
        let drop = if self.web {
            "BOMB BUTTON: DROP"
        } else {
            "SPACE OR Z: DROP"
        };
        let legend: [(&str, Icon); 3] = [
            ("BURN THE FOES", &|c, (x, y)| {
                for (k, kind) in Kind::ALL.into_iter().enumerate() {
                    let (frames, colors) = enemy_art(kind);
                    Sprite::new(frames[beat]).draw(c, (x + k as i32 * 16, y), &colors, panel);
                }
            }),
            ("BOMBS, RANGE, SPEED", &|c, (x, y)| {
                for (k, power) in Power::ALL.into_iter().enumerate() {
                    draw_pickup(c, (x + 2 + k as i32 * 16, y + 2), power, panel);
                }
            }),
            (drop, &|c, (x, y)| {
                draw_lantern(c, (x + 16, y), beat, false, Look::PLAIN, panel);
            }),
        ];
        let x = panel.x + 12;
        let mut y = panel.y + 140;
        for (text, icon) in legend {
            icon(canvas, (x, y));
            label(canvas, text, (x + 56, y + 5), WHITE, 1);
            y += 18;
        }
    }

    fn draw_over(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let rect = Rect::new(area.x + 20, area.y + 50, area.w - 40, 108);
        draw_box(canvas, rect, None);
        let ready = self.steps >= self.over_step + RESTART_STEPS;
        match self.blast.stage {
            Stage::MatchOver { winner } => {
                let head = format!("PLAYER {} WINS!", winner + 1);
                centered(canvas, &head, (middle, rect.y + 22), GOLD, 2);
                let [a, b] = self.blast.wins;
                centered(
                    canvas,
                    &format!("{a} - {b}"),
                    (middle, rect.y + 50),
                    WHITE,
                    2,
                );
            }
            _ => {
                centered(canvas, "GAME OVER", (middle, rect.y + 20), GOLD, 2);
                let score = format!("SCORE {}", self.blast.score);
                centered(canvas, &score, (middle, rect.y + 44), WHITE, 2);
                let (note, color): (String, Rgb) = if self.new_best {
                    ("NEW BEST!".to_string(), GREEN)
                } else {
                    (format!("BEST {}", self.best), DIM)
                };
                centered(canvas, &note, (middle, rect.y + 66), color, 1);
            }
        }
        if ready {
            let hint = if self.web {
                "TAP TO GO ON"
            } else {
                "ENTER TO GO ON"
            };
            centered(canvas, hint, (middle, rect.y + 88), WHITE, 1);
        }
    }
}

/// A position on the grid in canvas pixels.
fn px(layout: &Layout, (x, y): blast_core::Pos) -> (i32, i32) {
    (
        layout.field.0 + x.div_euclid(SUB),
        layout.field.1 + y.div_euclid(SUB),
    )
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        ("FLOOR", vec![&FLOOR[..], &FLOOR_CRACKED[..]]),
        ("WALL", vec![&WALL[..]]),
        ("PILLAR", vec![&PILLAR[..]]),
        (
            "BLOCK",
            vec![
                &BLOCK[..],
                &CRUMBLE[0][..],
                &CRUMBLE[1][..],
                &CRUMBLE[2][..],
            ],
        ),
        ("STONE", vec![&STONE[..]]),
        ("EXIT", vec![&EXIT[..]]),
        ("LANTERN", vec![&CAGE[..], &GLOW[0][..], &GLOW[1][..]]),
        ("SPARK", vec![&SPARK[0][..], &SPARK[1][..]]),
        (
            "FLAME",
            vec![&CENTRE[..], &ARM_H[..], &ARM_V[..], &END_H[..], &END_V[..]],
        ),
        (
            "MINER",
            vec![
                &MINER_DOWN[0][..],
                &MINER_DOWN[1][..],
                &MINER_UP[0][..],
                &MINER_UP[1][..],
                &MINER_SIDE[0][..],
                &MINER_SIDE[1][..],
                &HEAD_DOWN[..],
                &HEAD_UP[..],
                &HEAD_SIDE[..],
            ],
        ),
        ("SLIME", vec![&SLIME[0][..], &SLIME[1][..]]),
        ("BAT", vec![&BAT[0][..], &BAT[1][..]]),
        ("WISP", vec![&WISP[0][..], &WISP[1][..]]),
        ("TABLET", vec![&TABLET[..]]),
        (
            "ICON",
            vec![
                &ICON_BOMB[..],
                &ICON_RANGE[..],
                &ICON_SPEED[..],
                &HELMET[..],
            ],
        ),
    ]
}
