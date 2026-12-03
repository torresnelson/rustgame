//! Drawing Burrow: a strip of night sky and grass over a field of soil
//! in four layers (darker and cooler with depth), black tunnels with lit
//! floors and shadowed ceilings, the den's timber mouth, crystals that
//! glint, gold piles, wobbling boulders, beetles, the mole in its miner's
//! helmet, the lamp's bolt, bursts and points, the thumbstick, the HUD,
//! banners and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`; everything on
//! the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    BEETLE, BOULDER, CRYSTAL, DEN, DIRT, EYE, FRONT_BODY, FRONT_HELMET, FRONT_SNOUT, GOLD, GRASS,
    ICON, PINCERS, SHOT, SIDE_BODY, SIDE_HELMET, SIDE_SNOUT,
};
use burrow_core::thumbs::{STICK_RADIUS, stick_dir};
use burrow_core::{CHARGE_STEPS, Enemy, Fall, PUFF_STEPS, Pos, PuffKind, State};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Look, Sprite, banner, dither, fill, frame, gradient, hash, logo, outlined, ring,
};
use sandbox_ui::widgets::{
    DIM, GOLD as GOLD_TEXT, GREEN, WHITE, center, centered, draw_box, draw_button,
    draw_sound_button, fill_disc, label, title,
};
use sandbox_ui::{BLACK, Canvas, Rgb};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A wobbling boulder shifts a pixel this often.
const WOBBLE_HOLD: u64 = 3;
/// Soil layer of each row: 3 rows of topsoil, 4 of clay, 4 of red earth,
/// the rest deep rock.
fn layer(row: i32) -> usize {
    match row {
        ..=2 => 0,
        3..=6 => 1,
        7..=10 => 2,
        _ => 3,
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let world = &self.world;
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => world.score.to_string(),
                "BEST" => self.best.max(world.score).to_string(),
                "LEVEL" => world.level.to_string(),
                "LIVES" => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
                "CRYSTALS" => {
                    let crystal = Sprite::new(&CRYSTAL);
                    crystal.draw(canvas, (x - 26, y - 4), &palette::CRYSTAL, rect);
                    label(
                        canvas,
                        &world.crystals_left().to_string(),
                        (x - 8, y - 4),
                        WHITE,
                        2,
                    );
                    continue;
                }
                _ => {
                    self.draw_charge(canvas, rect);
                    continue;
                }
            };
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.phase == Phase::Paused;
            let text = if lit { ">" } else { button.label };
            draw_button(
                canvas,
                &Button::new(button.action, text, button.rect),
                if lit { GOLD_TEXT } else { WHITE },
            );
        }
        self.draw_pads(canvas, layout);
        logo(canvas, "BURROW", layout.logo_pos, 2, &palette::LOGO, {
            let (w, _) = layout.size;
            Rect::new(0, 0, w, layout.frame().y)
        });
        self.draw_field(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_stick(canvas, layout);
        }
        self.draw_message(canvas, layout);
    }

    /// Lives as little helmeted heads (one and a count when they do not
    /// fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.world.lives as i32;
        let (x, y) = center(rect);
        let icon = Sprite::new(&ICON);
        let fit = (rect.w - 8) / 11;
        if lives <= fit {
            let width = lives * 11 - 3;
            for i in 0..lives {
                icon.draw(
                    canvas,
                    (x - width / 2 + i * 11, y - 2),
                    &palette::ICON,
                    rect,
                );
            }
        } else {
            icon.draw(canvas, (x - 16, y - 2), &palette::ICON, rect);
            label(canvas, &format!("X{lives}"), (x - 4, y), WHITE, 1);
        }
    }

    /// The charge as a bar that fills; full, it reads READY and blinks.
    fn draw_charge(&self, canvas: &mut Canvas, rect: Rect) {
        let charge = self.world.player.charge;
        let bar = Rect::new(rect.x + 10, rect.y + 16, rect.w - 20, 10);
        canvas.fill_rect(bar, master::NIGHT);
        if charge >= CHARGE_STEPS {
            let lit = (self.steps / 15).is_multiple_of(2);
            canvas.fill_rect(bar, if lit { master::GOLD } else { master::SAND });
            centered(canvas, "READY", center(bar), BLACK, 1);
        } else {
            let w = bar.w * charge as i32 / CHARGE_STEPS as i32;
            canvas.fill_rect(Rect::new(bar.x, bar.y, w, bar.h), master::SKY);
            canvas.fill_rect(Rect::new(bar.x, bar.y, w, 1), master::ICE);
        }
    }

    /// The thumbs' areas: a ring where the stick goes and a round fire
    /// button that lights up once the lamp is charged.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout) {
        let screen = Rect::new(0, 0, layout.size.0, layout.size.1);
        let [(move_name, move_pad), (fire_name, fire_pad)] = layout.pads;
        let (x, y) = center(move_pad);
        ring(canvas, (x, y), STICK_RADIUS, 2, master::NIGHT, screen);
        centered(canvas, move_name, (x, y), DIM, 1);
        let (x, y) = center(fire_pad);
        let radius = (fire_pad.w.min(fire_pad.h) / 2 - 10).min(48) as f32;
        let ready = self.world.player.charge >= CHARGE_STEPS;
        let held = self.thumbs.fire();
        let [dark, mid, light] = palette::SHOT;
        let (rim, face) = match (ready, held) {
            (true, true) => (mid, light),
            (true, false) => (dark, mid),
            _ => (master::NIGHT, master::MIDNIGHT),
        };
        fill_disc(canvas, (x as f32 + 2.0, y as f32 + 3.0), radius, BLACK);
        fill_disc(canvas, (x as f32, y as f32), radius, rim);
        fill_disc(canvas, (x as f32, y as f32 - 1.0), radius - 4.0, face);
        let text = if ready { WHITE } else { DIM };
        centered(canvas, fire_name, (x, y), text, 2);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let world = &self.world;
        let area = layout.field_rect();
        draw_frame(canvas, layout, self.steps);
        draw_soil(canvas, layout, world);
        self.draw_den(canvas, layout);
        let (fx, fy) = layout.field;
        for y in 0..ROWS {
            for x in 0..COLS {
                let Some(cell) = world.cell((x, y)) else {
                    continue;
                };
                let at = (fx + x * CELL, fy + y * CELL);
                if cell.crystal {
                    draw_crystal(canvas, at, self.steps, (x, y), area);
                }
                if cell.gold {
                    Sprite::new(&GOLD).draw(canvas, at, &palette::GOLD_PILE, area);
                }
            }
        }
        for boulder in &world.boulders {
            let (cx, cy) = boulder.mover.center();
            let shake = match boulder.fall {
                Fall::Wobbling(_) => [0, 1, 0, -1][frame(self.steps, WOBBLE_HOLD, 4)],
                _ => 0,
            };
            let at = (fx + cx - CELL / 2 + shake, fy + cy - CELL / 2);
            Sprite::new(&BOULDER).draw(canvas, at, &palette::BOULDER, area);
        }
        for enemy in &world.enemies {
            self.draw_enemy(canvas, layout, enemy);
        }
        if world.state != State::Over && !matches!(world.state, State::Dying(_)) {
            self.draw_mole(canvas, layout);
        }
        if let Some(shot) = world.shot {
            let pulse = frame(self.steps, 3, 2);
            let at = (fx + shot.pos.0 - 3, fy + shot.pos.1 - 3);
            Sprite::new(&SHOT[pulse]).draw(canvas, at, &palette::SHOT, area);
        }
        for puff in &world.puffs {
            let (cx, cy) = (fx + puff.center.0, fy + puff.center.1);
            let burst = Burst {
                center: (cx, cy),
                age: puff.age,
                steps: PUFF_STEPS,
                scale: 1,
                speed: 0.6,
                seed: i64::from(cx) * 31 + i64::from(cy),
            };
            match puff.kind {
                PuffKind::Enemy => palette::POP.draw(canvas, burst, area),
                PuffKind::Player => palette::CAUGHT.draw(canvas, burst, area),
                PuffKind::Rubble => palette::RUBBLE.draw(canvas, burst, area),
                PuffKind::Points => {}
            }
            if puff.points > 0 {
                let rise = puff.age as i32 / 2;
                let text = puff.points.to_string();
                outlined(canvas, &text, (cx, cy - 10 - rise), WHITE, BLACK, 1, area);
            }
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + area.h - 8),
                DIM,
                BLACK,
                1,
                area,
            );
        }
    }

    /// The den's timber mouth; eyes glint in it just before a beetle
    /// comes out.
    fn draw_den(&self, canvas: &mut Canvas, layout: &Layout) {
        let world = &self.world;
        let area = layout.field_rect();
        let (x, y) = cell_at(layout, world.den);
        Sprite::new(&DEN).draw(canvas, (x, y), &palette::DEN, area);
        let coming = world.to_come > 0 && world.spawn_timer < 60;
        if coming && (self.steps / 8).is_multiple_of(2) {
            for dx in [5, 9] {
                fill(canvas, Rect::new(x + dx, y + 8, 2, 1), area, master::RED);
            }
        }
    }

    /// A beetle on its way: facing where it goes (or the mole), legs
    /// stepping on its own beat; diggers are magenta with steel pincers.
    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let (cx, cy) = enemy.mover.center();
        let at = (
            layout.field.0 + cx - CELL / 2,
            layout.field.1 + cy - CELL / 2,
        );
        let left = match enemy.mover.dir {
            Some(Dir::Left) => true,
            Some(Dir::Right) => false,
            _ => self.world.player.mover.center().0 < cx,
        };
        let look = if left { Look::FLIP_X } else { Look::PLAIN };
        let beat = frame(u64::from(enemy.age) + cx as u64, 6, 2);
        let colors = if enemy.digger() {
            palette::DIGGER
        } else {
            palette::WALKER
        };
        Sprite::new(&BEETLE[beat]).draw_as(canvas, at, &colors, look, area);
        Sprite::new(&EYE).draw_as(canvas, at, &palette::EYE, look, area);
        if enemy.digger() {
            let shove = if beat == 0 {
                0
            } else if left {
                -1
            } else {
                1
            };
            let at = (at.0 + shove, at.1);
            Sprite::new(&PINCERS).draw_as(canvas, at, &palette::PINCERS, look, area);
        }
    }

    /// The mole: side on when it goes across (turned the way it last
    /// went), face on when it digs up or down; it steps while moving.
    fn draw_mole(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let player = &self.world.player;
        let (cx, cy) = player.mover.center();
        let at = (
            layout.field.0 + cx - CELL / 2,
            layout.field.1 + cy - CELL / 2,
        );
        let beat = if player.mover.dir.is_some() {
            frame(self.steps, 5, 2)
        } else {
            0
        };
        let (body, helmet, snout, look) = if player.facing.across() {
            let look = if player.side == Dir::Left {
                Look::FLIP_X
            } else {
                Look::PLAIN
            };
            (
                &SIDE_BODY[beat],
                &SIDE_HELMET[beat],
                &SIDE_SNOUT[beat],
                look,
            )
        } else {
            (
                &FRONT_BODY[beat],
                &FRONT_HELMET[beat],
                &FRONT_SNOUT[beat],
                Look::PLAIN,
            )
        };
        Sprite::new(body).draw_as(canvas, at, &palette::MOLE, look, area);
        Sprite::new(snout).draw_as(canvas, at, &palette::SNOUT, look, area);
        Sprite::new(helmet).draw_as(canvas, at, &palette::HELMET, look, area);
    }

    /// The thumbstick where the thumb landed, the knob where it points.
    fn draw_stick(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some((start, at)) = self.thumbs.stick() else {
            return;
        };
        let screen = Rect::new(0, 0, layout.size.0, layout.size.1);
        ring(canvas, start, STICK_RADIUS, 2, WHITE, screen);
        let (dx, dy) = match stick_dir(start, at) {
            Some(dir) => {
                let (x, y) = dir.delta();
                (x * (STICK_RADIUS - 8), y * (STICK_RADIUS - 8))
            }
            None => (0, 0),
        };
        let knob = ((start.0 + dx) as f32, (start.1 + dy) as f32);
        fill_disc(canvas, knob, 10.0, master::INDIGO);
        fill_disc(canvas, knob, 8.0, master::LAVENDER);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.world.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD_TEXT), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD_TEXT), (score.as_str(), WHITE)];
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
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let (band, open) = banner::opening(area, area.y + 30, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), GOLD_TEXT, 2);
                    }
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            area.x + 60,
            area.y + area.h / 2 - height / 2,
            area.w - 120,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// The ready screen: the logo, how to start, the best score and a
    /// legend of what is down there, in a panel on the field.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 24, area.y + 10, area.w - 48, area.h - 20);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "BURROW",
            (middle, panel.y + 10),
            4,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "DIG DEEP, GRAB EVERY CRYSTAL",
            (middle, panel.y + 52),
            master::SAND,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            centered(
                canvas,
                "TAP OR PRESS ENTER",
                (middle, panel.y + 68),
                WHITE,
                1,
            );
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 82), DIM, 1);
        let x = panel.x + 40;
        let mut y = panel.y + 96;
        let beat = frame(self.steps, 8, 2);
        let rows: [(&[&str], palette::Palette, &str); 4] = [
            (&CRYSTAL, palette::CRYSTAL, "COLLECT EVERY CRYSTAL"),
            (&BOULDER, palette::BOULDER, "DROP BOULDERS ON BEETLES"),
            (
                &BEETLE[beat],
                palette::DIGGER,
                "DIGGERS TUNNEL STRAIGHT AT YOU",
            ),
            (&GOLD, palette::GOLD_PILE, "A LONG FALL LEAVES GOLD"),
        ];
        for (art, colors, text) in rows {
            let (w, h) = Sprite::new(art).size();
            Sprite::new(art).draw(canvas, (x + 8 - w / 2, y + 2 - h / 2), &colors, panel);
            label(canvas, text, (x + 22, y - 1), WHITE, 1);
            y += 18;
        }
    }
}

/// A cell's top-left on the canvas.
fn cell_at(layout: &Layout, (x, y): Pos) -> (i32, i32) {
    (layout.field.0 + x * CELL, layout.field.1 + y * CELL)
}

/// The bedrock frame and the surface: a night sky with a few stars over
/// a strip of grass.
fn draw_frame(canvas: &mut Canvas, layout: &Layout, steps: u64) {
    let frame_rect = layout.frame();
    let field = layout.field_rect();
    let [dark, mid, light] = palette::ROCK;
    canvas.fill_rect(frame_rect, mid);
    let (x, y, w, h) = (frame_rect.x, frame_rect.y, frame_rect.w, frame_rect.h);
    canvas.fill_rect(Rect::new(x, y, w, 1), light);
    canvas.fill_rect(Rect::new(x, y, 1, h), light);
    canvas.fill_rect(Rect::new(x, y + h - 1, w, 1), dark);
    canvas.fill_rect(Rect::new(x + w - 1, y, 1, h), dark);
    // Cracks in the bedrock, placed steadily.
    for k in 0..(w / 10) {
        let along = x + 3 + k * 10;
        if hash(i64::from(k), 3, 17) < 0.5 {
            canvas.fill_rect(Rect::new(along, y + h - 3, 2, 1), dark);
        }
    }
    let sky = Rect::new(field.x, frame_rect.y + 1, field.w, SURFACE - 1);
    gradient(canvas, sky, &palette::NIGHT_SKY, sky);
    for k in 0..24 {
        let sx = sky.x + (hash(k, 1, 5) * sky.w as f32) as i32;
        let sy = sky.y + (hash(k, 2, 5) * 6.0) as i32;
        let twinkle = (steps / 20 + k as u64).is_multiple_of(5);
        let color = if twinkle { WHITE } else { master::STAR_FAR };
        canvas.fill_rect(Rect::new(sx, sy, 1, 1), color);
    }
    let grass = Sprite::new(&GRASS);
    let mut gx = field.x;
    while gx < field.x + field.w {
        grass.draw(canvas, (gx, field.y - 6), &palette::GRASS, sky);
        gx += 16;
    }
}

/// A boulder that has not moved sits in the soil: its cell is drawn as
/// earth.
fn embedded(world: &World, pos: Pos) -> bool {
    world.boulders.iter().any(|b| {
        b.mover.cell == pos
            && b.mover.dir.is_none()
            && matches!(b.fall, Fall::Resting | Fall::Wobbling(_))
    })
}

/// The soil: each dirt cell textured in its layer's colours (mirrored by
/// `hash` so it does not look stamped), the top of each layer dithered
/// into the one above; tunnels black with a lit floor, lit far wall and
/// shadowed ceiling and near wall.
fn draw_soil(canvas: &mut Canvas, layout: &Layout, world: &World) {
    let area = layout.field_rect();
    let tile = Sprite::new(&DIRT);
    let earth = |pos: Pos| world.dirt(pos) || embedded(world, pos);
    for y in 0..ROWS {
        for x in 0..COLS {
            let at = cell_at(layout, (x, y));
            let cell = Rect::new(at.0, at.1, CELL, CELL);
            let band = layer(y);
            if !earth((x, y)) {
                fill(canvas, cell, area, palette::TUNNEL);
                continue;
            }
            let look = Look {
                flip_x: hash(i64::from(x), i64::from(y), 7) < 0.5,
                flip_y: hash(i64::from(x), i64::from(y), 9) < 0.5,
                scale: 1,
            };
            tile.draw_as(canvas, at, &palette::SOIL[band], look, area);
            if band > 0 && layer(y - 1) != band {
                let top = Rect::new(at.0, at.1, CELL, 3);
                dither(canvas, top, Dither::Half, palette::SOIL[band - 1][1], area);
            }
        }
    }
    for y in 0..ROWS {
        for x in 0..COLS {
            if earth((x, y)) {
                continue;
            }
            let (left, top) = cell_at(layout, (x, y));
            let soil = |pos: Pos| earth(pos).then(|| palette::SOIL[layer(pos.1)]);
            if let Some([dark, _, _]) = soil((x, y - 1)) {
                fill(canvas, Rect::new(left, top, CELL, 2), area, dark);
            }
            if let Some([_, mid, light]) = soil((x, y + 1)) {
                fill(canvas, Rect::new(left, top + CELL - 2, CELL, 1), area, mid);
                fill(
                    canvas,
                    Rect::new(left, top + CELL - 1, CELL, 1),
                    area,
                    light,
                );
            }
            if let Some([dark, _, _]) = soil((x - 1, y)) {
                fill(canvas, Rect::new(left, top, 1, CELL), area, dark);
            }
            if let Some([_, _, light]) = soil((x + 1, y)) {
                fill(
                    canvas,
                    Rect::new(left + CELL - 1, top, 1, CELL),
                    area,
                    light,
                );
            }
        }
    }
}

/// A crystal set in its cell, a glint flashing on it now and then.
fn draw_crystal(canvas: &mut Canvas, at: (i32, i32), steps: u64, (x, y): Pos, area: Rect) {
    let at = (at.0 + 2, at.1 + 3);
    Sprite::new(&CRYSTAL).draw(canvas, at, &palette::CRYSTAL, area);
    let beat = (hash(i64::from(x), i64::from(y), 23) * 64.0) as u64;
    if (steps + beat) % 64 < 6 {
        fill(canvas, Rect::new(at.0 + 3, at.1, 1, 3), area, WHITE);
        fill(canvas, Rect::new(at.0 + 2, at.1 + 1, 3, 1), area, WHITE);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    fn frames<const N: usize, const M: usize>(
        all: &'static [[&'static str; N]; M],
    ) -> Vec<&'static [&'static str]> {
        all.iter().map(|f| &f[..]).collect()
    }
    vec![
        ("BEETLE", frames(&BEETLE)),
        ("EYE", vec![&EYE[..]]),
        ("PINCERS", vec![&PINCERS[..]]),
        ("BOULDER", vec![&BOULDER[..]]),
        ("CRYSTAL", vec![&CRYSTAL[..]]),
        ("GOLD", vec![&GOLD[..]]),
        ("SHOT", frames(&SHOT)),
        ("DEN", vec![&DEN[..]]),
        ("ICON", vec![&ICON[..]]),
        ("DIRT", vec![&DIRT[..]]),
        ("GRASS", vec![&GRASS[..]]),
        ("SIDE_BODY", frames(&SIDE_BODY)),
        ("SIDE_HELMET", frames(&SIDE_HELMET)),
        ("SIDE_SNOUT", frames(&SIDE_SNOUT)),
        ("FRONT_BODY", frames(&FRONT_BODY)),
        ("FRONT_HELMET", frames(&FRONT_HELMET)),
        ("FRONT_SNOUT", frames(&FRONT_SNOUT)),
    ]
}
