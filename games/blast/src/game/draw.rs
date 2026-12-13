//! Drawing Blast: the night quarry (gravel floor, a granite wall round
//! it, pillars and sandstone blocks casting dithered shadows down and
//! right), the exit hatch, pickups on gold tablets, lantern-bombs with a
//! flickering flame and a fizzing wick (swelling white-hot as they
//! burst), crosses of flame that thin as they burn out, crumbling
//! blocks, slimes, bats and wisps on their four-beat idles, the two
//! miners (told apart by their headgear as well as colour), the
//! squeeze's falling stones, sized blasts and pop-ups, the HUD and touch
//! controls, banners and the screens. Sprites come from `sprites`,
//! colours from `palette`, the shared pieces from `sandbox_ui`;
//! everything on the grid is clipped to it, and only the grid shakes.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    self, BLOCK, CRUMBLE, EXIT, FLOOR, FLOOR_CRACKED, LANTERN, LIFE_ICON, PILLAR, SPARK, STONE,
    WALL,
};
use blast_core::{
    CRUMBLE_STEPS, DYING_STEPS, ENEMY_DYING_STEPS, Enemy, HISS_STEPS, Kind, Player, SQUEEZE_EVERY,
    STICK_RADIUS, Stage, Tile, WINS_NEEDED, cells, next,
};
use sandbox_ui::pixel::banner::{opening, plate};
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, RETRO_FIRE, SizedBlast};
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Dither, Layers, Look, Sprite, beat, frame, hash, logo, ring};
use sandbox_ui::widgets::{
    DIM, GOLD, Over, Prompt, RED, WHITE, blink_on, center, centered, draw_box, draw_button,
    draw_sound_button, fill_disc, game_over, label, life_box, stat_box, title,
};
use sandbox_ui::{BLACK, Canvas, attract};

/// A banner's band grows to the grid's width over this many steps.
const BANNER_GROW: u64 = 8;
const BANNER_H: i32 = 28;
/// Shadows cast by pillars and blocks onto the floor are this deep.
const SHADOW: i32 = 3;
/// Room above a box for its title, kept when the box is turned.
const TITLE_ROOM: i32 = 4;
/// A caught miner flashes this many steps, then bursts.
const FLASH_STEPS: u32 = 24;
/// Steps each beat of an enemy's idle holds.
const IDLE_HOLD: u64 = 9;
/// A flame thins (fat, burning, dying) at these ages.
const FLAME_THIN: [u32; 2] = [10, 20];

/// The quarry as drawn this frame: the grid's top-left (moved by a
/// shake) and the grid's own rect, which clips everything on it.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    /// A cell's top-left on the canvas.
    fn cell(self, (x, y): Cell) -> (i32, i32) {
        (self.origin.0 + x * TILE, self.origin.1 + y * TILE)
    }

    /// Black dither over `rect` (canvas px), its pattern locked to the
    /// grid (counted from `origin`), so a shake carries it along rather
    /// than letting it swim; clipped to the grid.
    fn dither(self, canvas: &mut Canvas, rect: Rect, level: Dither) {
        for y in rect.y.max(self.area.y)..(rect.y + rect.h).min(self.area.y + self.area.h) {
            for x in rect.x.max(self.area.x)..(rect.x + rect.w).min(self.area.x + self.area.w) {
                let (gx, gy) = (
                    (x - self.origin.0).rem_euclid(2),
                    (y - self.origin.1).rem_euclid(2),
                );
                let on = match level {
                    Dither::Quarter => gx == 0 && gy == 0,
                    Dither::Half => gx == gy,
                    _ => !(gx == 1 && gy == 1),
                };
                if on {
                    canvas.set(x, y, BLACK);
                }
            }
        }
    }

    /// A grid position on the canvas.
    fn px(self, (x, y): blast_core::Pos) -> (i32, i32) {
        (
            self.origin.0 + x.div_euclid(SUB),
            self.origin.1 + y.div_euclid(SUB),
        )
    }
}

/// The colours a flame of `age` shows now (white-hot, burning, dying;
/// flickering between the first two while it burns) and its width.
pub fn flame_look(age: u32, steps: u64) -> (Palette, usize) {
    let flicker = (steps / 4).is_multiple_of(2);
    let colors = match (age, flicker) {
        (0..8, _) | (8..18, true) => palette::FLAME_HOT,
        (8..18, false) | (18..24, _) => palette::FLAME,
        _ => palette::FLAME_COOL,
    };
    let width = FLAME_THIN.iter().filter(|&&t| age >= t).count();
    (colors, width)
}

/// How a foe bursts: its tones.
fn burst_tones(kind: Kind) -> &'static BlastTones {
    match kind {
        Kind::Slime => &palette::GOO,
        Kind::Bat => &palette::VIOLET,
        Kind::Wisp => &palette::SPIRIT,
    }
}

/// Draw `art` centred on `at` with a black keyline and a black drop
/// shadow down and right; white all over while `white`.
fn draw_actor(
    canvas: &mut Canvas,
    art: Layers,
    at: (i32, i32),
    look: Look,
    white: bool,
    area: Rect,
) {
    let (w, h) = art.size();
    let top_left = (at.0 - w / 2, at.1 - h / 2);
    let below = (top_left.0 + 1, top_left.1 + 2);
    art.draw_swapped(canvas, below, look, None, |_, _| solid(BLACK), area);
    if white {
        art.draw_white(canvas, top_left, look, Some(BLACK), area);
    } else {
        art.draw_keyed(canvas, top_left, look, BLACK, area);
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

/// A lantern-bomb with its top-left at `at`: the cage and flame, and the
/// wick fizzing on its handle; `hot` near the end of its fuse, when it
/// swells white-hot on every other beat.
fn draw_lantern(canvas: &mut Canvas, at: (i32, i32), beat: usize, hot: bool, area: Rect) {
    let (art, swap) = match (hot, beat) {
        (true, 0) => (LANTERN[2], true),
        (true, _) => (LANTERN[0], true),
        (false, b) => (LANTERN[b % 2], false),
    };
    let art = Layers::new(art);
    art.draw_swapped(
        canvas,
        (at.0 + 1, at.1 + 2),
        Look::PLAIN,
        None,
        |_, _| solid(BLACK),
        area,
    );
    let glow = |i: usize, p: Palette| if swap && i == 1 { palette::GLOW_HOT } else { p };
    art.draw_swapped(canvas, at, Look::PLAIN, Some(BLACK), glow, area);
    let wick = (at.0 + 9, at.1);
    Sprite::new(&SPARK[beat % 2]).draw(canvas, wick, &palette::SPARK, area);
}

/// A pickup's tablet and sign, keyed, top-left at `at`.
fn draw_pickup(canvas: &mut Canvas, at: (i32, i32), power: Power, area: Rect) {
    let art = Layers::new(sprites::pickup_art(power)[0]);
    art.draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
}

/// The three powers of a miner as signs with their values at scale 2,
/// from `at`.
fn draw_powers(canvas: &mut Canvas, at: (i32, i32), player: &Player, area: Rect) {
    let values = [
        player.capacity as i32,
        player.range,
        player.speed_ups as i32 + 1,
    ];
    for (k, (power, value)) in Power::ALL.into_iter().zip(values).enumerate() {
        let x = at.0 + k as i32 * 26;
        let (icon, colors) = sprites::power_icon(power);
        Sprite::new(icon).draw(canvas, (x, at.1 + 3), &colors, area);
        label(canvas, &value.to_string(), (x + 10, at.1), WHITE, 2);
    }
}

/// A thumb pad: a dim deck with a ring where the stick reaches, ticks at
/// the four ways and its name; on keys (`thumbs` false) the deck and
/// the keys' name alone.
fn draw_pad(canvas: &mut Canvas, name: &str, rect: Rect, thumbs: bool) {
    let [_, deck, rim] = palette::DECK;
    canvas.fill_rect(rect, deck);
    canvas.outline(rect, rim, 1);
    let (x, y) = center(rect);
    if !thumbs {
        centered(canvas, name, (x, y), DIM, 2);
        return;
    }
    ring(canvas, (x, y), STICK_RADIUS, 1, rim, rect);
    let reach = STICK_RADIUS + 6;
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        let (tx, ty) = (x + dx * reach, y + dy * reach);
        canvas.fill_rect(Rect::new(tx - 2, ty - 2, 4, 4), master::STAR_FAR);
    }
    centered(canvas, name, (x, y), DIM, 2);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        self.draw_hud(canvas, layout);
        self.draw_board(canvas, layout);
        if self.phase == Phase::Playing && !self.demo() {
            self.draw_sticks(canvas, layout);
        }
        self.draw_message(canvas, layout);
        if !self.sound_on {
            let area = layout.field_rect();
            let at = (area.x + area.w / 2, area.y + area.h - 10);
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
            let value = match name {
                "SCORE" => blast.score.to_string(),
                "LEVEL" | "ROUND" => blast.level.to_string(),
                "FOES" => blast.enemies_left().to_string(),
                "LIVES" => {
                    life_box(canvas, rect, name, blast.lives, Layers::new(LIFE_ICON[0]));
                    continue;
                }
                "POWER" => {
                    draw_box(canvas, rect, Some(name));
                    if let Some(player) = blast.players.first() {
                        let x = rect.x + (rect.w - 74) / 2;
                        draw_powers(canvas, (x, rect.y + rect.h / 2 - 5), player, rect);
                    }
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
            stat_box(canvas, rect, name, &value);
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
        // On keys, the pad names the keys that walk.
        let keys = self.input == InputKind::Keys;
        let walk = if keys { "ARROWS" } else { "MOVE" };
        for &rect in &hud.pads {
            draw_pad(canvas, walk, rect, !keys);
        }
        self.draw_clock(canvas, hud.time_pos);
    }

    /// The clock, red and gold in turn once time is short (twice a
    /// second, under the flash limit).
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
            master::SCARLET
        } else {
            GOLD
        };
        centered(canvas, &text, at, color, 2);
    }

    /// A versus player's box: their miner, the rounds they won as lit
    /// lanterns, their powers. `rect` is the box (on a turned canvas for
    /// player 2 upright).
    fn draw_player_box(&self, canvas: &mut Canvas, rect: Rect, p: usize, name: &str) {
        draw_box(canvas, rect, Some(name));
        let (frames, look) = sprites::miner_frames(p, Dir::Down);
        let miner = Layers::new(frames[0]);
        miner.draw_keyed(canvas, (rect.x + 6, rect.y + 8), look, BLACK, rect);
        for k in 0..WINS_NEEDED {
            let lit = k < self.blast.wins[p];
            let at = (rect.x + 26 + k as i32 * 19, rect.y + 8);
            if lit {
                draw_lantern(canvas, at, 0, false, rect);
            } else {
                let dark = |_, _| [BLACK, master::NIGHT, master::STAR_FAR];
                Layers::new(LANTERN[0]).draw_swapped(canvas, at, Look::PLAIN, None, dark, rect);
            }
        }
        if let Some(player) = self.blast.players.get(p) {
            draw_powers(canvas, (rect.x + 6, rect.y + rect.h - 22), player, rect);
        }
    }

    /// A BOMB button: a lantern and its name (on keys, the key that
    /// drops), in the player's colour in versus.
    fn draw_bomb_button(&self, canvas: &mut Canvas, rect: Rect, p: usize) {
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        let beat = frame(self.steps + p as u64 * 5, 8, 2);
        draw_lantern(canvas, (x - 8, y - 22), beat, false, rect);
        let color = match (self.mode(), p) {
            (Mode::Versus, 0) => palette::P1[2],
            (Mode::Versus, _) => palette::P2[2],
            _ => WHITE,
        };
        let name = match (self.input, self.mode(), p) {
            (InputKind::Keys, Mode::Versus, 1) => "ENTER",
            (InputKind::Keys, ..) => "SPACE",
            _ => "BOMB",
        };
        centered(canvas, name, (x, y + 12), color, 2);
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let shake = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + shake.0, area.y + shake.1),
            area,
        };
        let blast = &self.blast;
        let board = &blast.board;
        let crumbling = |cell| blast.crumbling.iter().find(|&&(c, _)| c == cell);
        // Floor, wall, pillars, whole blocks.
        for cell in cells() {
            let at = view.cell(cell);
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
            let (x, y) = view.cell(cell);
            if tall(next(cell, Dir::Up)) || board.tile(next(cell, Dir::Up)) == Tile::Wall {
                let band = Rect::new(x, y, TILE, SHADOW);
                view.dither(canvas, band, Dither::Half);
            }
            if tall(next(cell, Dir::Left)) || board.tile(next(cell, Dir::Left)) == Tile::Wall {
                let band = Rect::new(x, y, SHADOW, TILE);
                view.dither(canvas, band, Dither::Half);
            }
        }
        if let Some(cell) = blast.exit {
            let colors = match (blast.exit_open, frame(self.steps, 12, 2)) {
                (false, _) => palette::EXIT_SHUT,
                (true, 0) => palette::EXIT_OPEN,
                (true, _) => palette::EXIT_GLOW,
            };
            Sprite::new(&EXIT).draw(canvas, view.cell(cell), &colors, area);
        }
        for pickup in &blast.pickups {
            let (x, y) = view.cell(pickup.cell);
            let bob = frame(self.steps + x.max(0) as u64, 12, 2) as i32;
            let shadow = Rect::new(x + 3, y + 14, 10, 2);
            view.dither(canvas, shadow, Dither::ThreeQuarters);
            draw_pickup(canvas, (x, y - bob), pickup.power, area);
        }
        for bomb in &blast.bombs {
            let (x, y) = view.cell(bomb.cell);
            let hot = bomb.fuse < HISS_STEPS;
            let hold = if hot { 6 } else { 8 };
            draw_lantern(canvas, (x, y), beat(self.steps, x, hold, 2), hot, area);
        }
        for flame in &blast.flames {
            let (colors, width) = flame_look(flame.age, self.steps);
            let (art, look) = sprites::flame_art(flame.part, width);
            Sprite::new(art).draw_as(canvas, view.cell(flame.cell), &colors, look, area);
        }
        for &(cell, age) in &blast.crumbling {
            let piece = (age * 3 / CRUMBLE_STEPS).min(2) as usize;
            let colors = &palette::HOT_BLOCK;
            Sprite::new(&CRUMBLE[piece]).draw(canvas, view.cell(cell), colors, area);
        }
        for cell in cells().filter(|&c| board.tile(c) == Tile::Stone) {
            Sprite::new(&STONE).draw(canvas, view.cell(cell), &palette::STONE, area);
        }
        self.draw_falling_stone(canvas, view);
        // Enemies further up first, so lower ones stand in front.
        let mut enemies: Vec<&Enemy> = blast.enemies.iter().collect();
        enemies.sort_by_key(|e| e.pos.1);
        for enemy in enemies {
            self.draw_enemy(canvas, view, enemy);
        }
        for (p, player) in blast.players.iter().enumerate() {
            self.draw_miner(canvas, view, p, player);
        }
        // Pop-ups rise in play, under no banner.
        let banner = self.banner.as_ref().is_some_and(|b| self.steps < b.until);
        if self.phase == Phase::Playing && !banner {
            self.popups
                .draw_offset(canvas, view.origin, area, self.steps, self.motion);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
    }

    /// The squeeze's next stone: its shadow darkens the cell and the
    /// cell's edge blinks red until it lands.
    fn draw_falling_stone(&self, canvas: &mut Canvas, view: View) {
        let Some((cell, left)) = self.blast.next_stone() else {
            return;
        };
        let (x, y) = view.cell(cell);
        let rect = Rect::new(x, y, TILE, TILE);
        let level = match left * 3 / SQUEEZE_EVERY {
            2.. => Dither::Quarter,
            1 => Dither::Half,
            _ => Dither::ThreeQuarters,
        };
        view.dither(canvas, rect, level);
        if (self.steps / 8).is_multiple_of(2) {
            canvas.outline(rect, RED, 1);
        }
    }

    /// An enemy on its place, on its own beat; burning, a sized blast in
    /// its colours.
    fn draw_enemy(&self, canvas: &mut Canvas, view: View, enemy: &Enemy) {
        let (x, y) = view.px(enemy.pos);
        if let Some(t) = enemy.dying {
            let blast = SizedBlast {
                size: BlastSize::Small,
                tones: burst_tones(enemy.kind),
                centre: (x - view.origin.0, y - view.origin.1),
                life: (t, ENEMY_DYING_STEPS),
                seed: i64::from(x * 31 + y),
            };
            blast.draw_offset(canvas, view.origin, view.area);
            return;
        }
        let frames = sprites::enemy_frames(enemy.kind);
        let look = if enemy.kind == Kind::Bat || enemy.dir != Dir::Right {
            Look::PLAIN
        } else {
            Look::FLIP_X
        };
        let art = Layers::new(frames[beat(u64::from(enemy.age), x, IDLE_HOLD, frames.len())]);
        draw_actor(canvas, art, (x, y), look, false, view.area);
    }

    /// A miner facing its way, stepping while it walks; blinking while
    /// safe; caught, it flashes white and blackens, then bursts.
    fn draw_miner(&self, canvas: &mut Canvas, view: View, p: usize, player: &Player) {
        let (x, y) = view.px(player.pos);
        let (frames, look) = sprites::miner_frames(p, player.facing);
        let walked = player.walked / SUB as u32;
        let art = Layers::new(
            frames[sprites::walk_frame(player.moving, walked, self.steps + p as u64 * 61)],
        );
        match player.life {
            Life::Out => {}
            Life::Dying(t) if t >= FLASH_STEPS => {
                let blast = SizedBlast {
                    size: BlastSize::Medium,
                    tones: &RETRO_FIRE,
                    centre: (x - view.origin.0, y - view.origin.1),
                    life: (t - FLASH_STEPS, DYING_STEPS - FLASH_STEPS),
                    seed: i64::from(p as i32 * 7 + x),
                };
                blast.draw_offset(canvas, view.origin, view.area);
            }
            Life::Dying(t) if (t / 4).is_multiple_of(2) => {
                draw_actor(canvas, art, (x, y), look, true, view.area);
            }
            Life::Dying(_) => {
                let (w, h) = art.size();
                let at = (x - w / 2, y - h / 2);
                art.draw_swapped(
                    canvas,
                    at,
                    look,
                    Some(BLACK),
                    |_, _| palette::SOOT,
                    view.area,
                );
            }
            Life::Alive => {
                if player.safe > 0 && (player.safe / 6).is_multiple_of(2) {
                    return;
                }
                draw_actor(canvas, art, (x, y), look, false, view.area);
            }
        }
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
            let [dark, _, light] = if p == 0 { palette::P1 } else { palette::P2 };
            fill_disc(canvas, knob, 9.0, dark);
            fill_disc(canvas, knob, 7.0, light);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        match self.phase {
            Phase::Ready => self.draw_title(canvas, layout),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => self.draw_over(canvas, layout),
            Phase::Playing if self.demo() => {
                self.draw_banner(canvas, layout);
                attract::overlay(canvas, area, self.steps, self.start_prompt());
            }
            Phase::Playing => self.draw_banner(canvas, layout),
        }
    }

    /// How to start in the words of the input in use: pick a mode.
    fn start_prompt(&self) -> &'static str {
        match self.input {
            InputKind::Touch => "TAP A MODE",
            InputKind::Mouse => "CLICK A MODE",
            InputKind::Keys => "PRESS 1 OR 2",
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
            let at = (middle, band.y + BANNER_H + 12);
            sandbox_ui::pixel::outlined(canvas, &bonus, at, GOLD, BLACK, 2, area);
        }
    }

    /// The pause box: PAUSED, how to go on, the reduced-motion switch
    /// and the way back to the menu.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = layout.pause_box();
        let middle = rect.x + rect.w / 2;
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 18), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        centered(canvas, prompt, (middle, rect.y + 42), WHITE, 2);
        let motion = layout.motion_button();
        draw_box(canvas, motion, None);
        let text = match self.input {
            InputKind::Keys => format!("R {}", self.motion.label()),
            _ => self.motion.label().to_string(),
        };
        centered(canvas, &text, center(motion), WHITE, 2);
        let menu = layout.menu_button();
        let words = if self.input == InputKind::Keys {
            "Q MENU"
        } else {
            "MENU"
        };
        draw_button(canvas, &Button::new("menu", words, menu), WHITE);
    }

    /// The ready screen in a panel over the quarry: the logo, a tagline,
    /// the 1P and 2P choice, how to start, the best, and a legend of
    /// foes, power-ups and the lantern on their beats.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let panel = Rect::new(area.x + 4, area.y + 2, area.w - 8, area.h - 4);
        let middle = area.x + area.w / 2;
        sandbox_ui::widgets::panel(canvas, panel);
        logo(
            canvas,
            "BLAST",
            (middle, panel.y + 6),
            3,
            &palette::LOGO,
            panel,
        );
        let tagline = "LANTERNS, FLAMES AND RUBBLE";
        centered(canvas, tagline, (middle, panel.y + 37), master::SAND, 1);
        let names = ["1 PLAYER", "2 PLAYERS"];
        for (k, (rect, name)) in layout.options().into_iter().zip(names).enumerate() {
            let chosen = (k == 1) == (self.choice == Mode::Versus);
            draw_box(canvas, rect, None);
            let color = if chosen { GOLD } else { DIM };
            centered(canvas, name, center(rect), color, 2);
            if chosen {
                let beat = frame(self.steps, 8, 2);
                draw_lantern(canvas, (rect.x + 6, rect.y + 6), beat, false, panel);
            }
        }
        if blink_on(self.steps) {
            let at = (middle, area.y + 121);
            centered(canvas, self.start_prompt(), at, WHITE, 2);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 136), DIM, 1);
        let drop = match self.input {
            InputKind::Keys => "SPACE DROPS",
            _ => "BOMB DROPS",
        };
        let x = panel.x + 14;
        let rows = [area.y + 145, area.y + 163, area.y + 181];
        for (k, kind) in Kind::ALL.into_iter().enumerate() {
            let frames = sprites::enemy_frames(kind);
            let art = Layers::new(frames[beat(self.steps, k as i32 * 9, IDLE_HOLD, 4)]);
            art.draw_keyed(
                canvas,
                (x + k as i32 * 18, rows[0]),
                Look::PLAIN,
                BLACK,
                panel,
            );
        }
        for (k, power) in Power::ALL.into_iter().enumerate() {
            draw_pickup(canvas, (x + k as i32 * 18, rows[1]), power, panel);
        }
        draw_lantern(
            canvas,
            (x + 18, rows[2]),
            frame(self.steps, 8, 2),
            false,
            panel,
        );
        for (row, text) in rows.into_iter().zip(["BURN FOES", "POWER UPS", drop]) {
            label(canvas, text, (x + 60, row + 1), WHITE, 2);
        }
    }

    /// The game over panel alone (score, best, play again), or the
    /// match's winner in versus.
    fn draw_over(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let ready = self.steps >= self.over_step + RESTART_STEPS;
        let prompt = if ready {
            Prompt::restart(self.input)
        } else {
            ""
        };
        let over = Over {
            score: u64::from(self.blast.score),
            best: u64::from(self.best),
            new_best: self.new_best,
            prompt,
            step: self.steps,
        };
        let (w, h) = over.size();
        let rect = Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h);
        let Stage::MatchOver { winner } = self.blast.stage else {
            game_over(canvas, rect, &over);
            return;
        };
        // The match: the winner dancing, the rounds, play again.
        let rect = Rect::new(rect.x, rect.y - 12, rect.w, rect.h + 24);
        let middle = rect.x + rect.w / 2;
        draw_box(canvas, rect, None);
        let head = format!("PLAYER {} WINS", winner + 1);
        centered(canvas, &head, (middle, rect.y + 18), GOLD, 2);
        let (frames, look) = sprites::miner_frames(winner, Dir::Down);
        let art = Layers::new(frames[sprites::walk_frame(true, (self.steps / 8) as u32 * 4, 0)]);
        draw_actor(canvas, art, (middle, rect.y + 44), look, false, rect);
        let [a, b] = self.blast.wins;
        centered(
            canvas,
            &format!("{a} - {b}"),
            (middle, rect.y + 72),
            WHITE,
            2,
        );
        centered(canvas, prompt, (middle, rect.y + 100), WHITE, 2);
    }
}
