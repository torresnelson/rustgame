//! Drawing Tanks: the grass field and its raised sandstone brick walls
//! with their shadows, the tanks (hull, tracks rolling, turret, gun at
//! its exact angle, a flash at the muzzle), the shells, the blasts and
//! wrecks, each player's box of round wins and FIRE pad, the
//! thumbsticks, banners and the screens. With two players held upright,
//! everything on player two's side is turned to face them. Sprites come
//! from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{GRASS, HULLS, MEDAL, MUZZLE, SHELL, TURRET};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Burst, Dither, Sprite, banner, dither, fill, frame, hash, logo, outlined};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_button, draw_sound_button, fill_disc,
    label, shade, title,
};
use sandbox_ui::{BLACK, Rgb};
use std::f32::consts::FRAC_PI_4;
use tanks_core::{END_STEPS, Phase as BattlePhase, RELOAD, STICK_RADIUS, Tank, WINS_TO_MATCH};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// How long the muzzle flashes after a shot.
const MUZZLE_STEPS: u32 = 3;
/// Steps a tank's blast lasts.
const BLAST_STEPS: u32 = 40;
/// Rows over a turned box for its title.
pub const TITLE_ROOM: i32 = 4;
/// Walls cast a shadow this far down and right on the grass.
const WALL_SHADOW: i32 = 3;

/// The hull art for a tank facing `angle`: the nearest of eight
/// headings, opposite ones sharing a hull.
pub fn hull_for(angle: f32) -> usize {
    ((angle / FRAC_PI_4).round() as i32).rem_euclid(4) as usize
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let turned = layout.portrait && self.duo;
        for player in 0..2 {
            let rect = layout.boxes[player];
            self.facing(canvas, rect, turned && player == 1, |canvas, rect| {
                self.draw_player_box(canvas, rect, player);
            });
        }
        let round = self.battle.round.to_string();
        self.facing(canvas, layout.info[0], false, |canvas, rect| {
            draw_box(canvas, rect, Some("ROUND"));
            let (x, y) = center(rect);
            centered(canvas, &round, (x, y + 2), WHITE, 2);
        });
        let mode = if self.duo { "2P" } else { self.level.name() };
        self.facing(canvas, layout.info[1], turned, |canvas, rect| {
            draw_box(canvas, rect, Some(if self.duo { "MODE" } else { "LEVEL" }));
            let (x, y) = center(rect);
            centered(canvas, mode, (x, y + 2), WHITE, 2);
        });
        let lit = self.phase == Phase::Paused;
        let button = &layout.pause;
        draw_button(
            canvas,
            &Button::new(
                button.action,
                if lit { ">" } else { button.label },
                button.rect,
            ),
            if lit { GOLD } else { WHITE },
        );
        draw_sound_button(canvas, &layout.sound, self.sound_on);
        self.draw_pads(canvas, layout, turned);
        if layout.portrait && !self.duo && self.phase != Phase::Ready {
            // Alone upright, the top is free for the name.
            let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
            logo(
                canvas,
                "TANKS",
                (layout.size.0 / 2, 52),
                6,
                &palette::LOGO,
                whole,
            );
        }
        self.draw_field(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_sticks(canvas);
        }
        self.draw_message(canvas, layout);
    }

    /// Draw into `rect`, turned half a turn when `turned` (player two's
    /// side of an upright phone).
    fn facing(
        &self,
        canvas: &mut Canvas,
        rect: Rect,
        turned: bool,
        draw: impl FnOnce(&mut Canvas, Rect),
    ) {
        if !turned {
            draw(canvas, rect);
            return;
        }
        // Room above for a box's title, cut into its top edge.
        let mut part = Canvas::new(rect.w, rect.h + TITLE_ROOM);
        draw(&mut part, Rect::new(0, TITLE_ROOM, rect.w, rect.h));
        for y in 0..rect.h + TITLE_ROOM {
            for x in 0..rect.w {
                if let Some(color) = part.get(x, y) {
                    let turned_y = rect.y + rect.h - 1 - (y - TITLE_ROOM);
                    canvas.set(rect.x + rect.w - 1 - x, turned_y, color);
                }
            }
        }
    }

    /// A player's box: their tank and a medal for each round won.
    pub(super) fn draw_player_box(&self, canvas: &mut Canvas, rect: Rect, player: usize) {
        draw_box(canvas, rect, Some(self.name(player)));
        let (_, cy) = center(rect);
        let hull = Sprite::new(&HULLS[0][0]);
        hull.draw(canvas, (rect.x + 8, cy - 6), &palette::HULLS[player], rect);
        Sprite::new(&TURRET).draw(
            canvas,
            (rect.x + 12, cy - 2),
            &palette::TURRETS[player],
            rect,
        );
        fill(
            canvas,
            Rect::new(rect.x + 18, cy, 6, 2),
            rect,
            palette::GUN[1],
        );
        let medal = Sprite::new(&MEDAL);
        let wins = self.battle.wins[player];
        let step = ((rect.w - 36) / WINS_TO_MATCH as i32).min(16);
        for k in 0..WINS_TO_MATCH {
            let colors = if k < wins {
                palette::MEDAL
            } else {
                palette::NO_MEDAL
            };
            let at = (rect.x + 30 + k as i32 * step, cy - 3);
            medal.draw(canvas, at, &colors, rect);
        }
    }

    /// The thumb areas: alone a MOVE hint and the FIRE pad; with two, a
    /// stick hint and FIRE pad for each player in their colour.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout, turned: bool) {
        let pads: Vec<(usize, Rect, Rect)> = if self.duo {
            vec![
                (0, layout.sticks[0], layout.fires[0]),
                (1, layout.sticks[1], layout.fires[1]),
            ]
        } else {
            vec![(0, layout.sticks[0], layout.solo_fire)]
        };
        let pressed = |player: usize| self.touches.iter().any(|t| t.zone == Zone::Fire(player));
        for (player, stick, fire) in pads {
            let turn = turned && player == 1;
            let color = palette::HULLS[player][2];
            self.facing(canvas, stick, turn, |canvas, rect| {
                let (x, y) = center(rect);
                sandbox_ui::pixel::ring(
                    canvas,
                    (x, y),
                    STICK_RADIUS as i32,
                    1,
                    master::NIGHT,
                    rect,
                );
                centered(canvas, "MOVE", (x, y), DIM, 1);
            });
            let down = pressed(player);
            self.facing(canvas, fire, turn, |canvas, rect| {
                draw_box(canvas, rect, None);
                let (x, y) = center(rect);
                let disc = if down { color } else { shade(color, -0.5) };
                fill_disc(canvas, (x as f32, y as f32 - 6.0), 22.0, shade(color, -0.7));
                fill_disc(canvas, (x as f32, y as f32 - 7.0), 19.0, disc);
                centered(canvas, "FIRE", (x, y - 7), WHITE, 2);
                let shells = tanks_core::MAX_SHELLS.saturating_sub(self.battle.shells_of(player));
                let ammo = Sprite::new(&SHELL[0]);
                for k in 0..shells as i32 {
                    let at = (x - 22 + k * 10, y + 24);
                    ammo.draw_as(
                        canvas,
                        at,
                        &palette::SHELLS[player],
                        sandbox_ui::pixel::Look::scaled(2),
                        rect,
                    );
                }
            });
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_grass(canvas, area);
        let walls = self.battle.maze.walls();
        for wall in walls {
            let rect = wall_rect(layout, wall);
            let shadow = Rect::new(rect.x + WALL_SHADOW, rect.y + WALL_SHADOW, rect.w, rect.h);
            dither(canvas, shadow, Dither::ThreeQuarters, master::BLACK, area);
        }
        for wall in walls {
            draw_wall(canvas, wall_rect(layout, wall), area);
        }
        let end_age = match self.battle.phase {
            BattlePhase::End { left, .. } => Some(END_STEPS - left),
            BattlePhase::Over(_) => Some(END_STEPS),
            _ => None,
        };
        for (player, tank) in self.battle.tanks.iter().enumerate() {
            if tank.alive {
                self.draw_tank(canvas, layout, tank, player);
            } else {
                draw_wreck(canvas, layout, tank);
            }
        }
        let pulse = frame(self.steps, 4, 2);
        for shell in &self.battle.shells {
            let (x, y) = layout.to_canvas(shell.pos);
            let art = Sprite::new(&SHELL[pulse]);
            art.draw(canvas, (x, y), &solid(master::BLACK), area);
            art.draw(canvas, (x - 1, y - 1), &palette::SHELLS[shell.owner], area);
        }
        if let Some(age) = end_age {
            for tank in self.battle.tanks.iter().filter(|t| !t.alive) {
                let (x, y) = layout.to_canvas(tank.pos);
                let burst = Burst {
                    center: (x, y),
                    age,
                    steps: BLAST_STEPS,
                    scale: 2,
                    speed: 0.8,
                    seed: i64::from(x) * 131 + i64::from(y),
                };
                FIRE.draw(canvas, burst, area);
            }
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 34, area.y + area.h - 12),
                DIM,
                BLACK,
                1,
                area,
            );
        }
    }

    /// A tank: its shadow, the hull for its heading with the treads
    /// rolling as it moves, the gun at its angle, the turret, and a flash
    /// at the muzzle just after a shot.
    fn draw_tank(&self, canvas: &mut Canvas, layout: &Layout, tank: &Tank, player: usize) {
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(tank.pos);
        let tread = (tank.travel.abs() / 2.0) as usize % 2;
        let hull = Sprite::new(&HULLS[hull_for(tank.angle)][tread]);
        hull.draw(canvas, (x - 6, y - 5), &solid(master::BLACK), area);
        hull.draw(canvas, (x - 7, y - 7), &palette::HULLS[player], area);
        let heading = tank.heading();
        let [dark, metal, shine] = palette::GUN;
        for (reach, color) in [(4.0, dark), (6.0, metal), (8.0, shine), (9.5, metal)] {
            let (gx, gy) = layout.to_canvas(tank.pos + heading * reach);
            fill(canvas, Rect::new(gx - 1, gy - 1, 2, 2), area, color);
        }
        Sprite::new(&TURRET).draw(canvas, (x - 3, y - 3), &palette::TURRETS[player], area);
        if tank.reload + MUZZLE_STEPS > RELOAD && tank.reload > 0 {
            let (mx, my) = layout.to_canvas(tank.pos + heading * tanks_core::MUZZLE);
            Sprite::new(&MUZZLE).draw(canvas, (mx - 2, my - 2), &palette::MUZZLE, area);
        }
    }

    /// Each thumbstick where its thumb landed, the knob where it points.
    fn draw_sticks(&self, canvas: &mut Canvas) {
        let whole = Rect::new(0, 0, canvas.width(), canvas.height());
        for (player, stick) in sticks(&self.touches).into_iter().enumerate() {
            let Some((origin, tilt)) = stick else {
                continue;
            };
            let color = palette::HULLS[player][2];
            let at = (origin.x as i32, origin.y as i32);
            sandbox_ui::pixel::ring(canvas, at, STICK_RADIUS as i32, 1, WHITE, whole);
            let knob = origin + tilt * STICK_RADIUS;
            fill_disc(canvas, (knob.x, knob.y), 9.0, shade(color, -0.4));
            fill_disc(canvas, (knob.x, knob.y), 7.0, color);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("{} - {}", self.battle.wins[0], self.battle.wins[1]);
        let streak = format!("STREAK {}", self.streak);
        let winner = match self.battle.phase {
            BattlePhase::Over(w) => w,
            _ => 0,
        };
        let wins = format!("{} WINS!", self.name(winner));
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, layout),
            Phase::Paused => {
                let lines = [("PAUSED", GOLD), ("TAP TO GO ON", WHITE)];
                self.draw_panel(canvas, layout, &lines, 52);
                let button = layout.menu_button();
                draw_button(canvas, &button, WHITE);
                return;
            }
            Phase::Over => {
                let mut lines = vec![(wins.as_str(), GOLD), (score.as_str(), WHITE)];
                if !self.duo {
                    lines.push((streak.as_str(), WHITE));
                }
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO GO ON", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let (band, open) = banner::opening(area, area.y + 40, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), WHITE, 2);
                    }
                }
                return;
            }
        };
        self.draw_panel(canvas, layout, &lines, 0);
    }

    /// A box in the middle of the field with a line of text per entry,
    /// `room` pixels left free at its bottom.
    fn draw_panel(&self, canvas: &mut Canvas, layout: &Layout, lines: &[(&str, Rgb)], room: i32) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let height = 20 + lines.len() as i32 * 24 + room;
        let rect = Rect::new(
            area.x + 50,
            area.y + area.h / 2 - height / 2 + room / 2,
            area.w - 100,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.iter().enumerate() {
            let y = rect.y + 22 + i as i32 * 24;
            centered(canvas, text, (middle, y), *color, 2);
        }
    }

    /// The ready screen: the logo, the players and level buttons, START
    /// and the best streak, in a panel on the field.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 6, area.y + 6, area.w - 12, area.h - 12);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "TANKS",
            (middle, panel.y + 12),
            4,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "BANK YOUR SHELLS OFF THE WALLS",
            (middle, panel.y + 52),
            master::SAND,
            1,
        );
        let level = match self.level {
            Level::Easy => "easy",
            Level::Normal => "normal",
            Level::Hard => "hard",
        };
        let mode = if self.duo { "duo" } else { "solo" };
        for button in layout.menu() {
            let on = button.action == mode || button.action == level;
            let color = match button.action {
                "start" if (self.steps / 30) % 3 == 2 => DIM,
                "start" => WHITE,
                _ if on => GOLD,
                "easy" | "normal" | "hard" if self.duo => master::NIGHT,
                _ => DIM,
            };
            draw_button(canvas, &button, color);
            if on {
                let r = button.rect;
                canvas.outline(Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4), GOLD, 1);
            }
        }
        let best = if self.duo {
            "FIRST TO 5 ROUNDS WINS".to_string()
        } else {
            format!("BEST STREAK {}", self.level_best())
        };
        centered(canvas, &best, (middle, panel.y + 178), DIM, 1);
        let help = if layout.portrait {
            "STICK TURNS AND DRIVES, PAD FIRES"
        } else {
            "1/2: PLAYERS  </>: LEVEL  ENTER: GO"
        };
        label(
            canvas,
            help,
            (middle - pixelfont::text_size(help, 1).0 / 2, panel.y + 194),
            DIM,
            1,
        );
    }
}

/// A wall box in canvas pixels.
fn wall_rect(layout: &Layout, wall: &tanks_core::Block) -> Rect {
    Rect::new(
        layout.field.0 + wall.x as i32,
        layout.field.1 + wall.y as i32,
        wall.w as i32,
        wall.h as i32,
    )
}

/// The grass: tiles turned and flipped by `hash` so the field does not
/// look stamped.
fn draw_grass(canvas: &mut Canvas, area: Rect) {
    let tile = Sprite::new(&GRASS);
    for row in 0..(area.h + 15) / 16 {
        for column in 0..(area.w + 15) / 16 {
            let at = (area.x + column * 16, area.y + row * 16);
            let pick = hash(i64::from(column), i64::from(row), 17);
            let look = sandbox_ui::pixel::Look {
                flip_x: pick < 0.5,
                flip_y: (pick * 4.0) as i32 % 2 == 1,
                scale: 1,
            };
            tile.draw_as(canvas, at, &palette::GRASS, look, area);
        }
    }
}

/// A raised sandstone brick wall: courses of bricks with staggered
/// joints, lit along the top and left, dark along the bottom and right.
fn draw_wall(canvas: &mut Canvas, rect: Rect, area: Rect) {
    let [mortar, brick, lit] = palette::BRICK;
    fill(canvas, rect, area, brick);
    let mut course = 0;
    let mut y = rect.y;
    while y < rect.y + rect.h {
        fill(canvas, Rect::new(rect.x, y + 2, rect.w, 1), area, mortar);
        let shift = if course % 2 == 0 { 2 } else { 6 };
        let mut x = rect.x + shift;
        while x < rect.x + rect.w {
            fill(canvas, Rect::new(x, y, 1, 2), area, mortar);
            x += 8;
        }
        y += 3;
        course += 1;
    }
    fill(canvas, Rect::new(rect.x, rect.y, rect.w, 1), area, lit);
    fill(canvas, Rect::new(rect.x, rect.y, 1, rect.h), area, lit);
    fill(
        canvas,
        Rect::new(rect.x, rect.y + rect.h - 1, rect.w, 1),
        area,
        mortar,
    );
    fill(
        canvas,
        Rect::new(rect.x + rect.w - 1, rect.y, 1, rect.h),
        area,
        mortar,
    );
}

/// A burnt-out tank where one was hit.
fn draw_wreck(canvas: &mut Canvas, layout: &Layout, tank: &Tank) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas(tank.pos);
    let hull = Sprite::new(&HULLS[hull_for(tank.angle)][0]);
    hull.draw(canvas, (x - 7, y - 7), &palette::WRECK, area);
    Sprite::new(&TURRET).draw(canvas, (x - 2, y - 4), &palette::WRECK, area);
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    let mut all: Vec<(&'static str, Vec<&'static [&'static str]>)> = HULLS
        .iter()
        .map(|frames| ("HULL", frames.iter().map(|f| &f[..]).collect()))
        .collect();
    all.extend([
        ("TURRET", vec![&TURRET[..]]),
        ("SHELL", SHELL.iter().map(|f| &f[..]).collect()),
        ("MUZZLE", vec![&MUZZLE[..]]),
        ("MEDAL", vec![&MEDAL[..]]),
        ("GRASS", vec![&GRASS[..]]),
    ]);
    all
}
