//! Drawing Skyfire: the space backdrop, the station floor, everything
//! that flies, the effects, the HUD and the screens. Sprites and tiles
//! come from `sprites`, their colours from `palette`; everything on the
//! field is clipped to it.

use super::*;
use crate::paint::{fill, hash, ring, sprite};
use crate::palette::{self, Palette, master};
use crate::sprites::{
    BLAST, BOMB_ICON, BOSS, DART, FLAME, GUNSHIP, HOLE, HOLES, ITEM_BOMB, ITEM_SHIELD, ITEM_SPREAD,
    LIFE_ICON, PELLET, PORT, PORTS, SHIP, SHIP_BANK, SWEEPER, TILE_BEACON, TILE_BOTTOM,
    TILE_BOTTOM_LEFT, TILE_BOTTOM_RIGHT, TILE_CORE, TILE_DISH, TILE_DOCK, TILE_GIRDER, TILE_GRATE,
    TILE_HATCH, TILE_LEFT, TILE_MAST, TILE_PANEL_BL, TILE_PANEL_BR, TILE_PANEL_TL, TILE_PANEL_TR,
    TILE_PIPE, TILE_RIGHT, TILE_TANK, TILE_TOP, TILE_TOP_LEFT, TILE_TOP_RIGHT, TILE_VENT,
    TILE_WINDOW, TURRET, Tile as Art,
};
use sandbox_ui::Canvas;
use sandbox_ui::widgets::{DIM, GOLD, GREEN, WHITE, center, centered, draw_box, label, title};
use skyfire_core::{BOMB_STEPS, Enemy, ITEM_SIZE, Item, Kind, MAX_LEVEL, POP_STEPS, TILE, Tile};
use std::f32::consts::TAU;

/// Frames of an explosion.
const BLAST_FRAMES: u32 = 5;
/// The explosions of a falling boss: offset from its centre, start step,
/// and whether it is a big one.
const WRECK_BLASTS: [(i32, i32, u64, bool); 9] = [
    (-20, -6, 0, false),
    (14, 4, 8, false),
    (-6, 8, 16, false),
    (24, -8, 24, false),
    (-26, 6, 32, false),
    (4, -10, 40, false),
    (18, 10, 50, false),
    (-12, 0, 60, true),
    (0, 0, 72, true),
];
/// The fighter's shadow falls this far right and down.
const SHADOW: (i32, i32) = (6, 9);
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;

/// An item's letter and its colour.
#[cfg(test)]
pub fn item_look(item: Item) -> (&'static str, Rgb) {
    let (letter, palette) = match item {
        Item::Spread => ("P", palette::ITEM_SPREAD),
        Item::Shield => ("S", palette::ITEM_SHIELD),
        Item::Bomb => ("B", palette::ITEM_BOMB),
    };
    (letter, palette[1])
}

/// An item's two frames (the outline pulses) and palette.
pub fn item_art(item: Item) -> (&'static [[&'static str; 12]; 2], Palette) {
    match item {
        Item::Spread => (&ITEM_SPREAD, palette::ITEM_SPREAD),
        Item::Shield => (&ITEM_SHIELD, palette::ITEM_SHIELD),
        Item::Bomb => (&ITEM_BOMB, palette::ITEM_BOMB),
    }
}

/// A station tile's art and whether it takes the glow sub-palette.
pub fn tile_art(tile: Tile, theme: Theme) -> Option<(&'static Art, bool)> {
    let art = match tile {
        Tile::Space => return None,
        Tile::Top => &TILE_TOP,
        Tile::Bottom => &TILE_BOTTOM,
        Tile::Left => &TILE_LEFT,
        Tile::Right => &TILE_RIGHT,
        Tile::TopLeft => &TILE_TOP_LEFT,
        Tile::TopRight => &TILE_TOP_RIGHT,
        Tile::BottomLeft => &TILE_BOTTOM_LEFT,
        Tile::BottomRight => &TILE_BOTTOM_RIGHT,
        Tile::PanelTopLeft => &TILE_PANEL_TL,
        Tile::PanelTopRight => &TILE_PANEL_TR,
        Tile::PanelBottomLeft => &TILE_PANEL_BL,
        Tile::PanelBottomRight => &TILE_PANEL_BR,
        Tile::Window => return Some((&TILE_WINDOW, true)),
        Tile::Vent => &TILE_VENT,
        Tile::Hatch => &TILE_HATCH,
        Tile::Grate => &TILE_GRATE,
        Tile::Special => match theme {
            Theme::Outpost => &TILE_DISH,
            Theme::Refinery => return Some((&TILE_TANK, true)),
            Theme::Fortress => return Some((&TILE_CORE, true)),
        },
        Tile::Girder => &TILE_GIRDER,
        Tile::Dock => &TILE_DOCK,
        Tile::Pipe => &TILE_PIPE,
        Tile::Mast => &TILE_MAST,
        Tile::Beacon => return Some((&TILE_BEACON, true)),
    };
    Some((art, false))
}

/// An enemy's frames and colours (before a hit flash or a mark).
pub fn enemy_art(kind: Kind) -> (Vec<&'static [&'static str]>, Palette) {
    match kind {
        Kind::Dart => (DART.iter().map(|f| &f[..]).collect(), palette::DART),
        Kind::Sweeper => (SWEEPER.iter().map(|f| &f[..]).collect(), palette::SWEEPER),
        Kind::Gunship => (GUNSHIP.iter().map(|f| &f[..]).collect(), palette::GUNSHIP),
        Kind::Turret => (TURRET.iter().map(|f| &f[..]).collect(), palette::TURRET),
    }
}

/// `rows` with each cell `scale` pixels square, clipped to `area`.
fn scaled(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    palette: &Palette,
    scale: i32,
    area: Rect,
) {
    if scale == 1 {
        sprite(canvas, rows, (x, y), palette, area);
        return;
    }
    for (r, line) in rows.iter().enumerate() {
        for (c, letter) in line.bytes().enumerate() {
            if let Some(color) = crate::paint::color_of(letter, palette) {
                let cell = Rect::new(x + c as i32 * scale, y + r as i32 * scale, scale, scale);
                fill(canvas, cell, area, color);
            }
        }
    }
}

/// How long a blast lasts: big ones (gunships, bosses, the ship) twice
/// as long, as in the rules.
fn blast_steps(big: bool) -> u32 {
    if big { 2 * POP_STEPS } else { POP_STEPS }
}

/// An explosion `age` steps old centred on `(cx, cy)`: its frame, and a
/// few debris pixels flying out (`seed` sets their angles).
fn blast(canvas: &mut Canvas, (cx, cy): (i32, i32), age: u32, big: bool, seed: i64, area: Rect) {
    let steps = blast_steps(big);
    if age >= steps {
        return;
    }
    let frame = (age * BLAST_FRAMES / steps).min(BLAST_FRAMES - 1) as usize;
    let colors = if frame < 3 {
        palette::BLAST_HOT
    } else {
        palette::BLAST_COOL
    };
    let scale = if big { 2 } else { 1 };
    let half = 8 * scale;
    scaled(
        canvas,
        &BLAST[frame],
        (cx - half, cy - half),
        &colors,
        scale,
        area,
    );
    let speed = if big { 1.2 } else { 1.3 };
    for k in 0..6 {
        let angle = hash(seed, k, 11) * TAU;
        let reach = 4.0 + age as f32 * speed;
        let (x, y) = (
            cx + (angle.cos() * reach) as i32,
            cy + (angle.sin() * reach) as i32,
        );
        let color = if age < steps / 2 {
            master::GOLD
        } else {
            master::SCARLET
        };
        fill(canvas, Rect::new(x, y, 2, 2), area, color);
    }
}

/// The SKYFIRE logo centred on `cx` from `top`: chunky letters graded
/// cream to copper from the top, a dark outline and a drop shadow.
pub fn logo(canvas: &mut Canvas, (cx, top): (i32, i32), scale: i32, clip: Rect) {
    const TEXT: &str = "SKYFIRE";
    let (w, _) = pixelfont::text_size(TEXT, scale);
    let x0 = cx - w / 2;
    let rects = pixelfont::pixel_rects(TEXT, scale);
    let shift = |r: &Rect, d: i32, grow: i32| {
        Rect::new(
            x0 + r.x + d - grow,
            top + r.y + d - grow,
            r.w + 2 * grow,
            r.h + 2 * grow,
        )
    };
    for r in &rects {
        fill(canvas, shift(r, scale / 2 + 1, 1), clip, master::BLACK);
    }
    for r in &rects {
        fill(canvas, shift(r, 0, 1), clip, master::MAROON);
    }
    for r in &rects {
        for k in 0..r.h {
            let row = (r.y + k) / scale;
            let color = match row {
                0 | 1 => master::CREAM,
                2 | 3 => master::GOLD,
                4 => master::SAND,
                _ => master::COPPER,
            };
            fill(
                canvas,
                Rect::new(x0 + r.x, top + r.y + k, r.w, 1),
                clip,
                color,
            );
        }
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, (x, y - 11), 3, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "SECTOR" => self.field.stage,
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
            self.draw_button(canvas, button);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Ships left as small fighters (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                let at = (x - width / 2 + i * 9, y - 2);
                sprite(canvas, &LIFE_ICON, at, &palette::SHIP, rect);
            }
        } else {
            sprite(canvas, &LIFE_ICON, (x - 14, y - 2), &palette::SHIP, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y - 1), WHITE, 1);
        }
    }

    /// PAUSE, or BOMB with the bombs left under its name.
    fn draw_button(&self, canvas: &mut Canvas, button: &Button) {
        let rect = button.rect;
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        if button.action != "bomb" {
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            centered(canvas, text, (x, y), WHITE, 2);
            return;
        }
        let bombs = self.field.bombs as i32;
        let color = if bombs > 0 { WHITE } else { DIM };
        centered(canvas, button.label, (x, y - 9), color, 2);
        let width = bombs * 11 - 4;
        for i in 0..bombs {
            let at = (x - width / 2 + i * 11, y + 4);
            sprite(canvas, &BOMB_ICON, at, &palette::BOMB_ICON, rect);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let frame = Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8);
        draw_box(canvas, frame, None);
        let field = &self.field;
        // A bomb flashes the whole sky, then fades through blue.
        let flash = BOMB_STEPS - field.bomb_steps;
        let sky = match flash {
            _ if field.bomb_steps == 0 => master::SPACE,
            0..=1 => master::WHITE,
            2..=3 => master::SKY,
            4..=5 => master::AZURE,
            _ => master::SPACE,
        };
        fill(canvas, area, area, sky);
        let warp = backdrop::warp(field);
        let planet = palette::planet(field.theme());
        backdrop::draw(canvas, area, self.travel, warp, self.steps, planet);
        self.draw_station(canvas, layout);
        for enemy in field.enemies.iter().filter(|e| e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        for drop in &field.drops {
            let at = layout.to_canvas((drop.x, drop.y));
            self.draw_item(canvas, area, drop.item, at);
        }
        for enemy in field.enemies.iter().filter(|e| !e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        self.draw_boss(canvas, layout);
        for shot in &field.shots {
            let (x, y) = layout.to_canvas((shot.x, shot.y));
            // Twin bolts: white tips, gold bodies, sand tails.
            for bolt in [x - 1, x + 1] {
                fill(canvas, Rect::new(bolt, y - 4, 1, 2), area, palette::BOLT[2]);
                fill(canvas, Rect::new(bolt, y - 2, 1, 4), area, palette::BOLT[1]);
                fill(canvas, Rect::new(bolt, y + 2, 1, 2), area, palette::BOLT[0]);
            }
        }
        self.draw_ship(canvas, layout);
        let pulse = ((self.steps / 5) % 2) as usize;
        for bullet in &field.bullets {
            let (x, y) = layout.to_canvas((bullet.x, bullet.y));
            sprite(
                canvas,
                &PELLET[pulse],
                (x - 3, y - 3),
                &palette::PELLET,
                area,
            );
        }
        for pop in &field.pops {
            let at = layout.to_canvas((pop.x, pop.y));
            let seed = (pop.x * 7.0 + pop.y * 13.0) as i64;
            let age = blast_steps(pop.big).saturating_sub(pop.steps);
            blast(canvas, at, age, pop.big, seed, area);
        }
        self.draw_wreck(canvas, layout);
        if field.bomb_steps > 0 {
            // A ring of fire spreading out from the ship.
            let radius = (flash * 8 + 6) as i32;
            let at = layout.to_canvas(field.ship.pos());
            ring(canvas, at, radius, 3, master::GOLD, area);
            ring(canvas, at, radius - 3, 1, master::WHITE, area);
        }
        self.draw_status(canvas, layout);
    }

    /// The station scrolling down, tile by tile; the one left behind drops
    /// away fast during a jump.
    fn draw_station(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let field = &self.field;
        let theme = field.theme();
        let colors = palette::tiles(theme);
        let tile = TILE as i64;
        let (drop, horizon) = backdrop::station_drop(field).unwrap_or((0.0, f32::MAX));
        let scroll = (field.scroll + drop).floor() as i64;
        let first = (scroll - FIELD_H as i64).div_euclid(tile);
        let last = scroll.div_euclid(tile).min((horizon / TILE) as i64);
        let beacon_on = (self.steps / 20).is_multiple_of(2);
        for row in first..=last {
            let y = area.y + (scroll - (row + 1) * tile) as i32;
            for column in 0..(FIELD_W / TILE) as i32 {
                let kind = field.tile_at(column, row);
                let Some((art, glow)) = tile_art(kind, theme) else {
                    continue;
                };
                let palette = match (glow, kind) {
                    (true, Tile::Beacon) if !beacon_on => colors.hull,
                    (true, _) => colors.glow,
                    (false, _) => colors.hull,
                };
                let at = (area.x + column * tile as i32, y);
                sprite(canvas, art, at, &palette, area);
            }
        }
    }

    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let (frames, colors) = enemy_art(enemy.kind);
        let colors = match enemy.carries {
            _ if enemy.flash > 0 => palette::flash(colors),
            Some(_) => palette::MARKED,
            None => colors,
        };
        // Each enemy keeps its own beat.
        let frame = ((self.steps + enemy.x as u64) / 8 % 2) as usize;
        sprite(canvas, frames[frame], at, &colors, area);
        if enemy.kind == Kind::Turret {
            // The barrel points at the ship.
            let ship = self.field.ship.pos();
            let (dx, dy) = (ship.0 - enemy.x, ship.1 - enemy.y);
            let length = dx.hypot(dy).max(1.0);
            for (reach, color) in [
                (4.0, colors[0]),
                (6.0, colors[2]),
                (8.0, colors[2]),
                (10.0, colors[1]),
            ] {
                let point = (enemy.x + dx / length * reach, enemy.y + dy / length * reach);
                let (x, y) = layout.to_canvas(point);
                fill(canvas, Rect::new(x - 1, y - 1, 2, 2), area, color);
            }
        }
    }

    /// The boss: armour in its sector's colours, glowing gun ports, and
    /// burning holes as it weakens.
    fn draw_boss(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(boss) = &self.field.boss else {
            return;
        };
        let area = layout.field_rect();
        let rect = boss.rect();
        let (x, y) = layout.to_canvas((rect.x, rect.y));
        let colors = palette::boss(self.field.theme());
        let colors = if boss.flash > 0 {
            palette::flash(colors)
        } else {
            colors
        };
        sprite(canvas, &BOSS, (x, y), &colors, area);
        let glow = ((self.steps / 6) % 2) as usize;
        for (px, py) in PORTS {
            sprite(canvas, &PORT[glow], (x + px, y + py), &palette::PORT, area);
        }
        let health = boss.hp as f32 / boss.max_hp.max(1) as f32;
        let holes = match health {
            h if h < 1.0 / 3.0 => HOLES.len(),
            h if h < 2.0 / 3.0 => 3,
            _ => 0,
        };
        let flicker = ((self.steps / 4) % 2) as usize;
        for (i, (hx, hy)) in HOLES.iter().take(holes).enumerate() {
            let frame = (flicker + i) % 2;
            sprite(canvas, &HOLE[frame], (x + hx, y + hy), &palette::FIRE, area);
        }
    }

    /// A fallen boss going up: a chain of blasts, then two big ones.
    fn draw_wreck(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(wreck) = self.wreck else {
            return;
        };
        let age = self.steps.saturating_sub(wreck.step);
        if age >= WRECK_STEPS {
            return;
        }
        let area = layout.field_rect();
        let (cx, cy) = layout.to_canvas((wreck.x, wreck.y));
        for (i, &(dx, dy, start, big)) in WRECK_BLASTS.iter().enumerate() {
            if age >= start {
                let at = (cx + dx, cy + dy);
                blast(canvas, at, (age - start) as u32, big, i as i64, area);
            }
        }
        // Armour plates flung out, in the boss's colours.
        let colors = palette::boss(wreck.theme);
        for k in 0..10 {
            let angle = hash(k, 5, 21) * TAU;
            let reach = 6.0 + age as f32 * (0.8 + hash(k, 6, 21));
            let (x, y) = (
                cx + (angle.cos() * reach) as i32,
                cy + (angle.sin() * reach) as i32,
            );
            fill(canvas, Rect::new(x, y, 3, 2), area, colors[1]);
            fill(canvas, Rect::new(x, y, 3, 1), area, colors[2]);
        }
    }

    fn draw_item(&self, canvas: &mut Canvas, area: Rect, item: Item, (cx, cy): (i32, i32)) {
        let (frames, colors) = item_art(item);
        let pulse = ((self.steps / 8) % 2) as usize;
        let half = ITEM_SIZE as i32 / 2;
        sprite(
            canvas,
            &frames[pulse],
            (cx - half, cy - half),
            &colors,
            area,
        );
    }

    fn draw_ship(&self, canvas: &mut Canvas, layout: &Layout) {
        let ship = &self.field.ship;
        let blinking = ship.invulnerable > 0 && (self.steps / 4).is_multiple_of(2);
        if !ship.in_play() || blinking || self.phase == Phase::Over {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(ship.pos());
        let rows: &[&str] = match self.bank {
            b if b < 0 => &SHIP_BANK[0],
            b if b > 0 => &SHIP_BANK[1],
            _ => &SHIP,
        };
        // A shadow on whatever is below, down and right (light from the
        // top left).
        let shadow = [master::BLACK; 3];
        sprite(
            canvas,
            rows,
            (x - 8 + SHADOW.0, y - 8 + SHADOW.1),
            &shadow,
            area,
        );
        sprite(canvas, rows, (x - 8, y - 8), &palette::SHIP, area);
        let flame = ((self.steps / 3) % 2) as usize;
        sprite(
            canvas,
            &FLAME[flame],
            (x - 8 + self.bank, y + 8),
            &palette::FLAME,
            area,
        );
        if ship.shield && (self.steps / 6) % 4 != 3 {
            let color = if (self.steps / 6).is_multiple_of(2) {
                palette::SHIELD[1]
            } else {
                palette::SHIELD[2]
            };
            ring(canvas, (x, y), 13, 1, color, area);
            ring(canvas, (x, y), 12, 1, palette::SHIELD[0], area);
        }
    }

    /// The boss's health bar on top, the spread level at the bottom.
    fn draw_status(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        if let Some(boss) = &self.field.boss {
            label(canvas, "CORE", (area.x + 6, area.y + 4), WHITE, 1);
            let bar = Rect::new(area.x + 34, area.y + 3, area.w - 42, 9);
            canvas.fill_rect(bar, master::BLACK);
            canvas.outline(bar, master::SILVER, 1);
            let cells = (bar.w - 3) / 4;
            let lit = (cells as u64 * boss.hp as u64).div_ceil(boss.max_hp.max(1) as u64) as i32;
            for i in 0..lit {
                let cell = Rect::new(bar.x + 2 + i * 4, bar.y + 2, 3, 5);
                canvas.fill_rect(cell, master::RED);
                canvas.fill_rect(Rect::new(cell.x, cell.y, 3, 1), master::SALMON);
            }
        }
        let bottom = area.y + area.h - 10;
        label(canvas, "PWR", (area.x + 4, bottom), WHITE, 1);
        for level in 0..MAX_LEVEL {
            let lit = level < self.field.ship.level;
            let pip = Rect::new(area.x + 24 + level as i32 * 7, bottom, 5, 7);
            canvas.fill_rect(pip, if lit { master::GOLD } else { master::DUSK });
            let edge = if lit { master::CREAM } else { master::MIDNIGHT };
            canvas.fill_rect(Rect::new(pip.x, pip.y, 5, 1), edge);
        }
        if self.field.ship.shield {
            label(canvas, "SHIELD", (area.x + 50, bottom), master::SKY, 1);
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", (area.x + area.w - 58, bottom), DIM, 1);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, layout),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO PLAY", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = self.steps + BANNER_STEPS - until;
                    self.draw_banner(canvas, area, text, age);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(area.x + 16, area.y + 100 - height / 2, area.w - 32, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner on a band across the field: in the sector's hull colours
    /// (with its station's name under SECTOR n), or hazard stripes for
    /// WARNING. The band opens out from the middle.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let warning = text == "WARNING";
        let sector = text.starts_with("SECTOR ") && text != "SECTOR CLEAR";
        let height = if sector { 36 } else { 26 };
        let open = (age + 1).min(BANNER_GROW) as i32;
        let width = area.w * open / BANNER_GROW as i32;
        let middle = area.x + area.w / 2;
        let band = Rect::new(middle - width / 2, area.y + 96, width, height);
        let hull = palette::tiles(self.field.theme()).hull;
        if warning {
            fill(canvas, band, area, master::MAROON);
            for k in 0..band.h {
                let y = band.y + k;
                let mut x = band.x - ((k + self.steps as i32 / 2) % 12);
                while x < band.x + band.w {
                    fill(
                        canvas,
                        Rect::new(x.max(band.x), y, 6, 1),
                        band,
                        master::BLACK,
                    );
                    x += 12;
                }
            }
        } else {
            fill(canvas, band, area, hull[0]);
        }
        let top = if warning { master::RED } else { hull[2] };
        fill(canvas, Rect::new(band.x, band.y, band.w, 1), area, top);
        fill(
            canvas,
            Rect::new(band.x, band.y + 1, band.w, 1),
            area,
            hull[1],
        );
        let bottom = Rect::new(band.x, band.y + band.h - 2, band.w, 2);
        fill(canvas, bottom, area, master::BLACK);
        if open < BANNER_GROW as i32 || (warning && (self.steps / 10) % 2 == 1) {
            return;
        }
        let color = if warning { master::WHITE } else { master::GOLD };
        title(canvas, text, (middle, band.y + 13), color, 2);
        if sector {
            let name = self.field.theme().name();
            centered(canvas, name, (middle, band.y + 28), hull[2], 1);
        }
    }

    /// The ready screen: the logo, how to start, the best score and what
    /// the items do, over the starfield with the fighter waiting.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        logo(canvas, (middle, area.y + 36), 4, area);
        centered(
            canvas,
            "DEEP SPACE STRIKE",
            (middle, area.y + 78),
            master::SKY,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            centered(
                canvas,
                "TAP OR PRESS SPACE",
                (middle, area.y + 104),
                WHITE,
                1,
            );
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 122), DIM, 1);
        let x = middle - 56;
        let mut y = area.y + 150;
        let marked = palette::MARKED;
        let frame = ((self.steps / 8) % 2) as usize;
        sprite(canvas, &DART[frame], (x - 1, y), &marked, area);
        label(canvas, "GOLD ONES DROP", (x + 22, y + 3), WHITE, 1);
        y += 22;
        for (item, text) in [
            (Item::Spread, "WIDER SHOT"),
            (Item::Shield, "TAKES A HIT"),
            (Item::Bomb, "ONE MORE BOMB"),
        ] {
            let half = ITEM_SIZE as i32 / 2;
            self.draw_item(canvas, area, item, (x + half, y + half));
            label(canvas, text, (x + 22, y + 3), WHITE, 1);
            y += 18;
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    let mut all: Vec<(&'static str, Vec<&'static [&'static str]>)> = vec![
        ("SHIP", vec![&SHIP[..]]),
        ("SHIP_BANK", SHIP_BANK.iter().map(|f| &f[..]).collect()),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("ITEM_SPREAD", ITEM_SPREAD.iter().map(|f| &f[..]).collect()),
        ("ITEM_SHIELD", ITEM_SHIELD.iter().map(|f| &f[..]).collect()),
        ("ITEM_BOMB", ITEM_BOMB.iter().map(|f| &f[..]).collect()),
        ("PELLET", PELLET.iter().map(|f| &f[..]).collect()),
        ("BLAST", BLAST.iter().map(|f| &f[..]).collect()),
        ("BOSS", vec![&BOSS[..]]),
        ("PORT", PORT.iter().map(|f| &f[..]).collect()),
        ("HOLE", HOLE.iter().map(|f| &f[..]).collect()),
        ("LIFE_ICON", vec![&LIFE_ICON[..]]),
        ("BOMB_ICON", vec![&BOMB_ICON[..]]),
    ];
    for kind in [Kind::Dart, Kind::Sweeper, Kind::Gunship, Kind::Turret] {
        all.push(("enemy", enemy_art(kind).0));
    }
    all
}
