//! Drawing Tanks: the lawn (two grass tiles, picked by a hash) and
//! its raised brick walls with their shadows, the tanks (hull and turret
//! drawn for each of eight headings, treads rolling, a flash at the
//! muzzle), the shells with their short trails, the blasts, brick chips
//! and smoking wrecks, each player's box of round wins and FIRE pad, the
//! thumbsticks, banners and the screens. With two players held upright,
//! everything on player two's side is turned to face them.
//!
//! Only the field shakes: it is drawn from a shaken origin, and every
//! dither on it counts from that origin, so the pattern moves with the
//! lawn. Sprites come from `sprites`, colours from `palette`, the shared
//! pieces from `sandbox_ui::pixel`; everything on the field is clipped
//! to it, all at one art pixel (scale 1); text at scale 1 or 2.

use super::*;
use crate::palette;
use crate::sprites::{
    GRASS, MEDAL, MUZZLE, SHELL, SHELL_SIZE, SMOKE, TANK_SIZE, heading_for, tank_layers,
};
use sandbox_ui::attract;
use sandbox_ui::juice::Sparks;
use sandbox_ui::pixel::blast::{BlastSize, SizedBlast};
use sandbox_ui::pixel::palette::{self as master};
use sandbox_ui::pixel::{Dither, Layers, Look, Sprite, banner, dither_at, fill, frame, hash, logo};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, Prompt, WHITE, blink_on, center, centered, draw_box, draw_button,
    draw_sound_button, fill_disc, hud_label, title,
};
use sandbox_ui::{BLACK, Rgb};
use tanks_core::{RELOAD, STICK_RADIUS, Tank};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// How long the muzzle flashes after a shot.
const MUZZLE_STEPS: u32 = 3;
/// Rows over a turned box for its title.
pub const TITLE_ROOM: i32 = 4;
/// Walls cast a shadow this far down and right on the grass.
const WALL_SHADOW: i32 = 3;
/// A hit tank shows white this many steps before it lies burnt out.
const WHITE_STEPS: u64 = 3;
/// A wreck's smoke: puffs in flight at once, and each puff's life.
const PUFFS: u64 = 3;
const PUFF_STEPS: u64 = 42;

/// Where the field is drawn this frame: its origin (shaken) and the
/// still rect everything on it is clipped to.
#[derive(Clone, Copy, Debug)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    /// A field point in whole canvas pixels.
    fn at(&self, p: Vec2) -> (i32, i32) {
        (
            self.origin.0 + p.x.floor() as i32,
            self.origin.1 + p.y.floor() as i32,
        )
    }
}

/// The font scale whose capitals reach the phone's floor on this layout.
fn small(layout: &Layout) -> i32 {
    touch::phone::floor_scale(layout.size)
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let turned = layout.portrait && self.duo;
        let ready = self.phase == Phase::Ready;
        for player in 0..2 {
            if ready && layout.portrait && player == 1 {
                continue;
            }
            let rect = layout.boxes[player];
            self.facing(canvas, rect, turned && player == 1, |canvas, rect| {
                self.draw_player_box(canvas, rect, player, small(layout));
            });
        }
        let round = self.battle.round.to_string();
        let label = small(layout);
        self.facing(canvas, layout.info[0], false, |canvas, rect| {
            stat(canvas, rect, "ROUND", &round, label);
        });
        if !(ready && layout.portrait) {
            let mode = if self.duo { "2P" } else { self.level.name() };
            let name = if self.duo { "MODE" } else { "LEVEL" };
            self.facing(canvas, layout.info[1], turned, |canvas, rect| {
                stat(canvas, rect, name, mode, label);
            });
        }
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
        if !ready {
            self.draw_pads(canvas, layout, turned);
        }
        if layout.portrait && (!self.duo || ready) {
            // Upright with the top free, the name goes there.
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
        if self.phase == Phase::Playing && !self.demo() {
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
    pub(super) fn draw_player_box(
        &self,
        canvas: &mut Canvas,
        rect: Rect,
        player: usize,
        scale: i32,
    ) {
        draw_box(canvas, rect, None);
        let (_, cy) = center(rect);
        let tank = tank_layers(player, 0, 0);
        let half = TANK_SIZE / 2;
        Layers::new(&tank).draw_keyed(canvas, (rect.x + 5, cy - half), Look::PLAIN, BLACK, rect);
        hud_label(
            canvas,
            self.name(player),
            (rect.x + 28, rect.y + 5),
            WHITE,
            scale,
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
            let at = (rect.x + 28 + k as i32 * step, rect.y + rect.h - 14);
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
        let hint = small(layout);
        let held = sticks(&self.touches);
        for (player, stick, fire) in pads {
            let turn = turned && player == 1;
            let [dark, mid, light] = palette::HULLS[player];
            let thumb = held[player].is_some();
            self.facing(canvas, stick, turn, |canvas, rect| {
                if thumb {
                    return;
                }
                let (x, y) = center(rect);
                sandbox_ui::pixel::ring(canvas, (x, y), STICK_RADIUS as i32, 1, DIM, rect);
                centered(canvas, "MOVE", (x, y), DIM, hint);
            });
            let down = pressed(player);
            self.facing(canvas, fire, turn, |canvas, rect| {
                draw_box(canvas, rect, None);
                let (x, y) = center(rect);
                let disc = if down { mid } else { dark };
                let ring = if down { light } else { mid };
                fill_disc(canvas, (x as f32, y as f32 - 13.0), 20.0, ring);
                fill_disc(canvas, (x as f32, y as f32 - 14.0), 17.0, disc);
                centered(canvas, "FIRE", (x, y + 16), WHITE, 2);
                let shells = tanks_core::MAX_SHELLS.saturating_sub(self.battle.shells_of(player));
                let ammo = Sprite::new(&SHELL[0]);
                for k in 0..shells as i32 {
                    let at = (x - 22 + k * 10, y + 30);
                    ammo.draw_keyed(canvas, at, &palette::SHELL, BLACK, rect);
                }
            });
        }
    }

    fn view(&self, layout: &Layout) -> View {
        let area = layout.field_rect();
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        View {
            origin: (area.x + dx, area.y + dy),
            area,
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let view = self.view(layout);
        let area = view.area;
        fill(canvas, area, area, master::DUSK);
        draw_lawn(canvas, view);
        let walls = self.battle.maze.walls();
        let rects: Vec<Rect> = walls.iter().map(|w| wall_rect(view, w)).collect();
        for rect in &rects {
            let shadow = Rect::new(rect.x + WALL_SHADOW, rect.y + WALL_SHADOW, rect.w, rect.h);
            dither_at(
                canvas,
                shadow,
                Dither::ThreeQuarters,
                master::BLACK,
                view.origin,
                area,
            );
        }
        draw_walls(canvas, &rects, area);
        for (player, tank) in self.battle.tanks.iter().enumerate() {
            if tank.alive {
                self.draw_tank(canvas, view, tank, player);
            } else {
                self.draw_wreck(canvas, view, tank, player);
            }
        }
        self.draw_shells(canvas, view);
        for effect in &self.effects {
            let age = self.steps.saturating_sub(effect.step);
            match effect.fx {
                Fx::Blast => {
                    let (x, y) = effect.at;
                    let blast = SizedBlast {
                        size: BlastSize::Large,
                        tones: &palette::FIRE,
                        centre: effect.at,
                        life: (age as u32, BLAST_STEPS),
                        seed: i64::from(x) * 131 + i64::from(y),
                    };
                    blast.draw_offset(canvas, view.origin, area);
                }
                Fx::Chips => {
                    let chips = Sparks {
                        count: 3,
                        steps: CHIP_STEPS,
                        palette: palette::CHIPS,
                    };
                    chips.draw_offset(canvas, view.origin, effect.at, age, area, self.motion);
                }
            }
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
    }

    /// A tank: hull and turret for its heading, keyed in black, the
    /// treads rolling as it moves, and a flash at the muzzle just after a
    /// shot.
    fn draw_tank(&self, canvas: &mut Canvas, view: View, tank: &Tank, player: usize) {
        let (x, y) = view.at(tank.pos);
        let tread = (tank.travel.abs() / 2.0) as usize % 2;
        let layers = tank_layers(player, heading_for(tank.angle), tread);
        let half = TANK_SIZE / 2;
        Layers::new(&layers).draw_keyed(
            canvas,
            (x - half, y - half),
            Look::PLAIN,
            BLACK,
            view.area,
        );
        if tank.reload + MUZZLE_STEPS > RELOAD && tank.reload > 0 {
            let age = RELOAD - tank.reload;
            let (mx, my) = view.at(tank.pos + tank.heading() * tanks_core::MUZZLE);
            let art = Sprite::new(&MUZZLE[usize::from(age >= 2)]);
            art.draw(canvas, (mx - 3, my - 3), &palette::MUZZLE, view.area);
        }
    }

    /// A tank that was hit: white for a moment, then burnt out (the live
    /// art in the wreck's colours), smoke rising from it.
    fn draw_wreck(&self, canvas: &mut Canvas, view: View, tank: &Tank, player: usize) {
        let (x, y) = view.at(tank.pos);
        let layers = tank_layers(player, heading_for(tank.angle), 0);
        let art = Layers::new(&layers);
        let half = TANK_SIZE / 2;
        let at = (x - half, y - half);
        let age = self
            .effects
            .iter()
            .filter(|e| e.fx == Fx::Blast)
            .map(|e| self.steps.saturating_sub(e.step))
            .min();
        if age.is_some_and(|a| a < WHITE_STEPS) {
            art.draw_white(canvas, at, Look::PLAIN, Some(BLACK), view.area);
            return;
        }
        art.draw_swapped(
            canvas,
            at,
            Look::PLAIN,
            Some(BLACK),
            |i, _| palette::WRECK[i],
            view.area,
        );
        for k in 0..PUFFS {
            let puff = (self.steps + k * PUFF_STEPS / PUFFS) % PUFF_STEPS;
            let frame = (puff * SMOKE.len() as u64 / PUFF_STEPS) as usize;
            let rise = if self.motion.reduced {
                0
            } else {
                (puff / 4) as i32
            };
            let drift = k as i32 * 3 - 3;
            let smoke = Sprite::new(&SMOKE[frame]);
            smoke.draw(
                canvas,
                (x - 3 + drift, y - 8 - rise),
                &palette::SMOKE,
                view.area,
            );
        }
    }

    /// The shells: a short trail behind each (where it was, unless a
    /// wall is there), then the shell, pulsing, keyed in black.
    fn draw_shells(&self, canvas: &mut Canvas, view: View) {
        let walls = self.battle.maze.walls();
        let clear = |p: Vec2| !walls.iter().any(|w| w.holds(p, 0.0));
        for shell in &self.battle.shells {
            let [far, near] = palette::DANGER;
            for (back, size, color) in [(2.0, 1, far), (1.0, 2, near)] {
                let p = shell.pos - shell.vel * back;
                if clear(p) && clear(shell.pos - shell.vel * (back * 0.5)) {
                    let (x, y) = view.at(p);
                    fill(
                        canvas,
                        Rect::new(x - size / 2, y - size / 2, size, size),
                        view.area,
                        color,
                    );
                }
            }
        }
        let pulse = frame(self.steps, 4, 2);
        let art = Sprite::new(&SHELL[pulse]);
        let half = SHELL_SIZE / 2;
        for shell in &self.battle.shells {
            let (x, y) = view.at(shell.pos);
            art.draw_keyed(
                canvas,
                (x - half, y - half),
                &palette::SHELL,
                BLACK,
                view.area,
            );
        }
    }

    /// Each thumbstick where its thumb landed, the knob where it points.
    fn draw_sticks(&self, canvas: &mut Canvas) {
        let whole = Rect::new(0, 0, canvas.width(), canvas.height());
        for (player, stick) in sticks(&self.touches).into_iter().enumerate() {
            let Some((origin, tilt)) = stick else {
                continue;
            };
            let [dark, mid, _] = palette::HULLS[player];
            let at = (origin.x as i32, origin.y as i32);
            sandbox_ui::pixel::ring(canvas, at, STICK_RADIUS as i32, 1, WHITE, whole);
            let knob = origin + tilt * STICK_RADIUS;
            fill_disc(canvas, (knob.x, knob.y), 9.0, dark);
            fill_disc(canvas, (knob.x, knob.y), 7.0, mid);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, layout),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => self.draw_over(canvas, layout),
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let top = if self.demo() {
                        area.y + 64
                    } else {
                        area.y + 40
                    };
                    let (band, open) = banner::opening(area, top, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), WHITE, 2);
                    }
                }
                if self.demo() {
                    attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
                }
            }
        }
    }

    /// The pause box: PAUSED, how to go on, the reduced-motion switch
    /// and the way back to the menu.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = layout.pause_box();
        let middle = rect.x + rect.w / 2;
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
        centered(
            canvas,
            Prompt::pause(self.input),
            (middle, rect.y + 46),
            WHITE,
            2,
        );
        let motion = layout.motion_button().rect;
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
        draw_button(canvas, &Button::new("menu", words, menu.rect), WHITE);
    }

    /// The match's end: who won, the score, the best streak against the
    /// computer (a new one blinking), and how to play again.
    fn draw_over(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let winner = match self.battle.phase {
            tanks_core::Phase::Over(w) => w,
            _ => usize::from(self.battle.wins[1] > self.battle.wins[0]),
        };
        let wins = format!("{} WINS!", self.name(winner));
        let score = format!("SCORE {} - {}", self.battle.wins[0], self.battle.wins[1]);
        let best = format!("BEST STREAK {}", self.level_best());
        let mut lines: Vec<(&str, Rgb, bool)> = vec![(&wins, GOLD, false), (&score, WHITE, false)];
        if !self.duo {
            lines.push((&best, WHITE, false));
            if self.new_best {
                lines.push(("NEW BEST", GREEN, true));
            }
        }
        lines.push((Prompt::restart(self.input), WHITE, false));
        if self.input == InputKind::Keys {
            lines.push(("Q MENU", DIM, false));
        }
        let height = 16 + lines.len() as i32 * 24;
        let rect = Rect::new(middle - 128, area.y + (area.h - height) / 2, 256, height);
        draw_box(canvas, rect, None);
        for (i, (text, color, blinks)) in lines.into_iter().enumerate() {
            if !blinks || blink_on(self.steps) {
                let y = rect.y + 20 + i as i32 * 24;
                centered(canvas, text, (middle, y), color, 2);
            }
        }
    }

    /// The ready screen: the logo (over the field when upright), the
    /// players and level buttons, START, the best streak and the keys.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 4, area.y + 4, area.w - 8, area.h - 8);
        sandbox_ui::widgets::panel(canvas, panel);
        let text = small(layout);
        if layout.portrait {
            centered(
                canvas,
                "BANK YOUR SHOTS",
                (middle, panel.y + 16),
                master::SAND,
                2,
            );
        } else {
            logo(
                canvas,
                "TANKS",
                (middle, panel.y + 6),
                4,
                &palette::LOGO,
                panel,
            );
            let tag = "BANK YOUR SHELLS OFF THE WALLS";
            centered(canvas, tag, (middle, panel.y + 42), master::SAND, text);
        }
        let level = match self.level {
            Level::Easy => "easy",
            Level::Normal => "normal",
            Level::Hard => "hard",
        };
        let mode = if self.duo { "duo" } else { "solo" };
        for button in layout.menu() {
            let on = button.action == mode || button.action == level;
            let color = match button.action {
                "start" if blink_on(self.steps) => WHITE,
                "start" => DIM,
                _ if on => GOLD,
                "easy" | "normal" | "hard" if self.duo => master::GREY,
                _ => DIM,
            };
            draw_button(canvas, &button, color);
            if on {
                let r = button.rect;
                canvas.outline(Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4), GOLD, 1);
            }
        }
        let best = if self.duo {
            format!("FIRST TO {WINS_TO_MATCH} WINS")
        } else {
            format!("BEST STREAK {}", self.level_best())
        };
        let bottom = layout
            .menu()
            .last()
            .map_or(panel.y, |b| b.rect.y + b.rect.h);
        centered(canvas, &best, (middle, bottom + 10), WHITE, text);
        if self.input == InputKind::Keys {
            let help = "ARROWS PICK  SPACE GOES";
            centered(canvas, help, (middle, bottom + 10 + 9 * text), DIM, text);
        }
    }
}

/// A stat box: its name as a HUD label at the top left, the value at
/// scale 2 under it.
fn stat(canvas: &mut Canvas, rect: Rect, name: &str, value: &str, scale: i32) {
    draw_box(canvas, rect, None);
    hud_label(canvas, name, (rect.x + 6, rect.y + 5), DIM, scale);
    let (x, _) = center(rect);
    let y = rect.y + 5 + 7 * scale + (rect.h - 5 - 7 * scale) / 2;
    centered(canvas, value, (x, y), WHITE, 2);
}

/// A wall box on the (shaken) field, in canvas pixels.
fn wall_rect(view: View, wall: &tanks_core::Block) -> Rect {
    Rect::new(
        view.origin.0 + wall.x as i32,
        view.origin.1 + wall.y as i32,
        wall.w as i32,
        wall.h as i32,
    )
}

/// The lawn: grass tiles (two, picked and flipped across by `hash` so
/// the field does not look stamped), laid from the field's (shaken)
/// origin so they move with it.
fn draw_lawn(canvas: &mut Canvas, view: View) {
    let area = view.area;
    let (ox, oy) = view.origin;
    for row in -1..(area.h + 15) / 16 + 1 {
        for column in -1..(area.w + 15) / 16 + 1 {
            let at = (ox + column * 16, oy + row * 16);
            let pick = hash(i64::from(column), i64::from(row), 17);
            let tile = Sprite::new(&GRASS[usize::from(pick < 0.4)]);
            let look = Look {
                flip_x: (pick * 8.0) as i32 % 2 == 1,
                ..Look::PLAIN
            };
            tile.draw_as(canvas, at, &palette::GRASS, look, area);
        }
    }
}

/// The raised brick walls, as one piece: the union of the boxes is shaded
/// (lit along its top and left, dark along its bottom and right, even
/// where two walls meet), then the courses of bricks with staggered
/// joints go on its inside.
fn draw_walls(canvas: &mut Canvas, rects: &[Rect], area: Rect) {
    let [edge, brick, lit] = palette::BRICK;
    for r in rects {
        fill(canvas, *r, area, edge);
    }
    for r in rects {
        fill(canvas, Rect::new(r.x, r.y, r.w - 1, r.h - 1), area, lit);
    }
    for r in rects {
        let inside = Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2);
        fill(canvas, inside, area, brick);
        let along = r.w >= r.h;
        let (length, across) = if along { (r.w, r.h) } else { (r.h, r.w) };
        // A line of mortar between two courses, then the joints.
        let middle = across / 2;
        let line = |k: i32| {
            if along {
                Rect::new(r.x + 1, r.y + k, r.w - 2, 1)
            } else {
                Rect::new(r.x + k, r.y + 1, 1, r.h - 2)
            }
        };
        fill(canvas, line(middle), area, palette::MORTAR);
        for (from, to, shift) in [(1, middle, 2), (middle + 1, across - 1, 5)] {
            let mut k = shift;
            while k < length - 1 {
                let joint = if along {
                    Rect::new(r.x + k, r.y + from, 1, to - from)
                } else {
                    Rect::new(r.x + from, r.y + k, to - from, 1)
                };
                fill(canvas, joint, area, palette::MORTAR);
                k += 6;
            }
        }
    }
}
