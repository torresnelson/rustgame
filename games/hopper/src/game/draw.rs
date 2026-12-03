//! Drawing Hopper: the hedge with its homes, the river with animated
//! water, logs and lily pads, the sandy banks, the road with its
//! markings and traffic, the hopper, splashes and splats, the HUD,
//! banners and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`; everything on
//! the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    ASPHALT, CAR, CAR_GLASS, EYES_SIDE, EYES_UP, FLOWER, HEDGE, HOP_SIDE, HOP_UP, ICON, LILY,
    LOG_BARK, LOG_LEFT, LOG_RIGHT, SAND, SPLASH, SPLAT, TRUCK, TRUCK_GLASS, WATER,
};
use hopper_core::{HIT_HALF, SAFE_ROW};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{Look, Sprite, banner, fill, frame, hash, logo, outlined};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Vehicles and logs sit this far down their 20 px row.
const LANE_INSET: i32 = 3;
/// Water drifts one pixel every this many steps, the way its row flows.
const WATER_DRIFT: u64 = 6;
/// A splash shows each frame this many steps.
const SPLASH_HOLD: u32 = 6;

/// The look that turns the up- or left-facing art to face `dir`.
pub fn facing_look(dir: Dir) -> (bool, Look) {
    match dir {
        Dir::Up => (true, Look::PLAIN),
        Dir::Down => (
            true,
            Look {
                flip_y: true,
                ..Look::PLAIN
            },
        ),
        Dir::Left => (false, Look::PLAIN),
        Dir::Right => (false, Look::FLIP_X),
    }
}

/// Fill `area` with `tile`, its top-left at `origin` (so a moving origin
/// scrolls it), clipped to `clip`.
fn tile(
    canvas: &mut Canvas,
    rows: &[&str],
    colors: &Palette,
    origin: (i32, i32),
    area: Rect,
    clip: Rect,
) {
    let Some(area) = sandbox_ui::pixel::paint::clip(area, clip) else {
        return;
    };
    let sprite = Sprite::new(rows);
    let (w, h) = sprite.size();
    let x0 = area.x - (area.x - origin.0).rem_euclid(w);
    let y0 = area.y - (area.y - origin.1).rem_euclid(h);
    let mut y = y0;
    while y < area.y + area.h {
        let mut x = x0;
        while x < area.x + area.w {
            sprite.draw(canvas, (x, y), colors, area);
            x += w;
        }
        y += h;
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "HOPPER", (x, y - 11), 3, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "LEVEL" => self.field.level,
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
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let label = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            draw_button(
                canvas,
                &Button::new(button.action, label, button.rect),
                WHITE,
            );
        }
        self.draw_timer(canvas, layout);
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Hoppers left as small hoppers (one and a count when they do not
    /// fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let icon = Sprite::new(&ICON);
        let fit = (rect.w - 8) / 10;
        if lives <= fit {
            let width = lives * 10 - 2;
            for i in 0..lives {
                icon.draw(
                    canvas,
                    (x - width / 2 + i * 10, y - 2),
                    &palette::HOPPER,
                    rect,
                );
            }
        } else {
            icon.draw(canvas, (x - 16, y - 2), &palette::HOPPER, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y), WHITE, 1);
        }
    }

    /// The time left in this crossing: a lit bar that shrinks, gold
    /// under half and red under a quarter.
    fn draw_timer(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = layout.timer;
        canvas.fill_rect(rect, master::BLACK);
        canvas.outline(rect, master::SILVER, 1);
        let left = self.field.time_left as f32 / CROSSING_STEPS as f32;
        let (color, light) = match left {
            l if l < 0.25 => (master::RED, master::SALMON),
            l if l < 0.5 => (master::GOLD, master::CREAM),
            _ => (master::GREEN, master::LIME),
        };
        let width = ((rect.w - 4) as f32 * left).round() as i32;
        let bar = Rect::new(rect.x + 2, rect.y + 2, width, rect.h - 4);
        canvas.fill_rect(bar, color);
        canvas.fill_rect(Rect::new(bar.x, bar.y, width, 1), light);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        let cell = CELL as i32;
        for row in 0..hopper_core::ROWS {
            let strip = Rect::new(area.x, layout.row_y(row), area.w, cell);
            match ground(row) {
                Ground::Goal => self.draw_goals(canvas, layout, strip),
                Ground::River => self.draw_water(canvas, area, strip, row),
                Ground::Bank => self.draw_bank(canvas, area, strip, row),
                Ground::Road => draw_road(canvas, area, strip, row),
            }
        }
        for lane in &self.field.lanes {
            self.draw_lane(canvas, layout, lane);
        }
        match self.field.state {
            State::Alive => self.draw_hopper(canvas, layout),
            State::Dead { cause, left } => {
                self.draw_death(canvas, layout, cause, DEATH_STEPS - left);
            }
            State::Over => {}
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + 26),
                WHITE,
                BLACK,
                1,
                area,
            );
        }
    }

    /// The hedge with its five homes: a pool with a lily pad to aim for,
    /// a hopper sitting in it once filled.
    fn draw_goals(&self, canvas: &mut Canvas, layout: &Layout, strip: Rect) {
        let area = layout.field_rect();
        tile(
            canvas,
            &HEDGE,
            &palette::HEDGE,
            (strip.x, strip.y),
            strip,
            area,
        );
        // The hedge's shadow on the river below.
        let [dark, water, _] = palette::SLOT;
        for slot in 0..GOALS {
            let middle = strip.x + goal_x(slot) as i32;
            let home = Rect::new(middle - 10, strip.y + 2, 20, strip.h - 2);
            fill(canvas, home, area, water);
            fill(canvas, Rect::new(home.x, home.y, home.w, 2), area, dark);
            fill(canvas, Rect::new(home.x, home.y, 1, home.h), area, dark);
            if !self.field.slots[slot] {
                let lily = Sprite::new(&LILY[0]);
                lily.draw(canvas, (middle - 9, strip.y + 3), &palette::LILY, area);
            } else {
                let (x, y) = layout.to_canvas(goal_x(slot), 0);
                self.draw_critter(
                    canvas,
                    area,
                    (x.round() as i32, y.round() as i32),
                    Dir::Up,
                    false,
                );
            }
        }
    }

    /// A river row: wave tiles drifting the way the row flows, a shade
    /// under the hedge or the bank above.
    fn draw_water(&self, canvas: &mut Canvas, area: Rect, strip: Rect, row: i32) {
        let flow = self
            .field
            .lanes
            .iter()
            .find(|l| l.row == row)
            .map_or(1.0, |l| l.speed.signum());
        let drift = (self.steps / WATER_DRIFT) as i32 * flow as i32;
        let waves = &WATER[frame(self.steps + row as u64 * 5, 20, 2)];
        let origin = (strip.x + drift + row * 7, strip.y);
        tile(canvas, waves, &palette::WATER, origin, strip, area);
        if row == 1 {
            fill(
                canvas,
                Rect::new(strip.x, strip.y, strip.w, 2),
                area,
                palette::SLOT[0],
            );
        }
    }

    /// A sandy bank, wet and dark along the water's edge.
    fn draw_bank(&self, canvas: &mut Canvas, area: Rect, strip: Rect, row: i32) {
        tile(
            canvas,
            &SAND,
            &palette::BANK,
            (strip.x + row * 3, strip.y),
            strip,
            area,
        );
        if row == SAFE_ROW {
            let [wet, _, foam] = palette::BANK;
            fill(canvas, Rect::new(strip.x, strip.y, strip.w, 2), area, wet);
            let mut x = strip.x + (self.steps / 12 % 8) as i32;
            while x < strip.x + strip.w {
                fill(canvas, Rect::new(x, strip.y + 2, 3, 1), area, foam);
                x += 8;
            }
        }
    }

    fn draw_lane(&self, canvas: &mut Canvas, layout: &Layout, lane: &Lane) {
        let area = layout.field_rect();
        let y = layout.row_y(lane.row);
        let cell = CELL as i32;
        let faces_left = lane.speed < 0.0;
        for (i, (left, _)) in lane.spans().enumerate() {
            let x = area.x + left.round() as i32;
            let len = lane.len as i32;
            match lane.kind {
                Kind::Log => draw_log(canvas, area, (x, y + LANE_INSET), len),
                Kind::Pads => {
                    for k in 0..(len / cell) {
                        let px = x + k * cell + 1;
                        let rock = frame(self.steps + (k + lane.row) as u64 * 11, 24, 2);
                        let lily = Sprite::new(&LILY[rock]);
                        lily.draw(canvas, (px, y + 2), &palette::LILY, area);
                        if hash(lane.row as i64, (i as i32 * 3 + k) as i64, 7) < 0.3 {
                            let flower = Sprite::new(&FLOWER);
                            flower.draw(canvas, (px + 4, y + 6), &palette::FLOWER, area);
                        }
                    }
                }
                Kind::Car | Kind::Truck => {
                    let colors = palette::CARS[((lane.row - 7) as usize).min(4)];
                    let look = if faces_left {
                        Look::FLIP_X
                    } else {
                        Look::PLAIN
                    };
                    let (body, glass): (&[&str], &[&str]) = match lane.kind {
                        Kind::Truck => (&TRUCK, &TRUCK_GLASS),
                        _ => (&CAR, &CAR_GLASS),
                    };
                    let at = (x, y + LANE_INSET);
                    // A shadow on the road, down and right.
                    let shadow = sandbox_ui::pixel::palette::solid(master::BLACK);
                    Sprite::new(body).draw_as(canvas, (at.0 + 2, at.1 + 2), &shadow, look, area);
                    Sprite::new(body).draw_as(canvas, at, &colors, look, area);
                    Sprite::new(glass).draw_as(canvas, at, &palette::GLASS, look, area);
                }
            }
        }
    }

    fn draw_hopper(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let hopper = self.field.hopper;
        let (x, y) = layout.to_canvas(hopper.x, hopper.row);
        // In the air just after a hop: legs out, lifted, a shadow under.
        let airborne = self.field.cooldown > HOP_STEPS / 2;
        let (x, y) = (x.round() as i32, y.round() as i32);
        if airborne {
            let shadow = Rect::new(x - 4, y + 5, 8, 2);
            fill(canvas, shadow, area, master::BLACK);
        }
        let lift = if airborne { 2 } else { 0 };
        self.draw_critter(canvas, area, (x, y - lift), hopper.facing, airborne);
    }

    /// The hopper centred on `(x, y)`, facing `dir`, sitting or hopping.
    fn draw_critter(
        &self,
        canvas: &mut Canvas,
        area: Rect,
        (x, y): (i32, i32),
        dir: Dir,
        hop: bool,
    ) {
        let (upright, look) = facing_look(dir);
        let frame = hop as usize;
        let (body, eyes): (&[&str], &[&str]) = if upright {
            (&HOP_UP[frame], &EYES_UP)
        } else {
            (&HOP_SIDE[frame], &EYES_SIDE)
        };
        let half = HIT_HALF as i32;
        let at = (x - half, y - half);
        Sprite::new(body).draw_as(canvas, at, &palette::HOPPER, look, area);
        Sprite::new(eyes).draw_as(canvas, at, &palette::EYES, look, area);
    }

    /// A splash in the water, or a splat anywhere else, `age` steps on.
    fn draw_death(&self, canvas: &mut Canvas, layout: &Layout, cause: Cause, age: u32) {
        let area = layout.field_rect();
        let hopper = self.field.hopper;
        let x = hopper.x.clamp(4.0, FIELD_W - 4.0);
        let (cx, cy) = layout.to_canvas(x, hopper.row);
        let at = (cx.round() as i32 - 8, cy.round() as i32 - 8);
        match cause {
            Cause::Drowned | Cause::Swept => {
                let frame = (age / SPLASH_HOLD) as usize;
                if let Some(rows) = SPLASH.get(frame) {
                    Sprite::new(rows).draw(canvas, at, &palette::SPLASH, area);
                }
            }
            Cause::Hit | Cause::Blocked | Cause::TimeUp => {
                Sprite::new(&SPLAT).draw(canvas, at, &palette::SPLAT, area);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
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
                    // Over the middle bank, between road and river.
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let y = layout.row_y(SAFE_ROW) - 2;
                    let (band, open) = banner::opening(area, y, 24, age, BANNER_GROW);
                    let lost = [
                        Cause::Hit,
                        Cause::Drowned,
                        Cause::Swept,
                        Cause::Blocked,
                        Cause::TimeUp,
                    ]
                    .into_iter()
                    .any(|c| death_text(c) == text);
                    let colors = if lost {
                        palette::PLATE_LOST
                    } else {
                        palette::PLATE
                    };
                    banner::plate(canvas, band, colors, None, area);
                    if open {
                        let color = if lost { WHITE } else { GOLD };
                        title(canvas, text, (middle, band.y + 12), color, 2);
                    }
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            area.x + 30,
            area.y + area.h / 2 - height / 2,
            area.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// The ready screen: a panel with the logo, how to start, the best
    /// score and a legend, over the road and river.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 12, area.y + 34, area.w - 24, 176);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "HOPPER",
            (middle, panel.y + 12),
            4,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "CROSS THE ROAD AND RIVER",
            (middle, panel.y + 52),
            master::LEAF,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            centered(
                canvas,
                "TAP OR PRESS ENTER",
                (middle, panel.y + 70),
                WHITE,
                1,
            );
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 86), DIM, 1);
        let x = panel.x + 16;
        let mut y = panel.y + 104;
        self.draw_critter(canvas, panel, (x + 10, y + 3), Dir::Up, false);
        label(canvas, "FILL ALL FIVE HOMES", (x + 30, y), WHITE, 1);
        y += 22;
        let red = palette::CARS[0];
        Sprite::new(&CAR).draw(canvas, (x, y - 4), &red, panel);
        Sprite::new(&CAR_GLASS).draw(canvas, (x, y - 4), &palette::GLASS, panel);
        label(canvas, "MIND THE TRAFFIC", (x + 30, y), WHITE, 1);
        y += 22;
        draw_log(canvas, panel, (x, y - 4), 20);
        label(canvas, "RIDE LOGS AND PADS", (x + 30, y), WHITE, 1);
    }
}

/// A road row: asphalt, dashed lines between lanes, a kerb where it
/// meets a bank.
fn draw_road(canvas: &mut Canvas, area: Rect, strip: Rect, row: i32) {
    tile(
        canvas,
        &ASPHALT,
        &palette::ROAD,
        (strip.x + row * 9, strip.y),
        strip,
        area,
    );
    let [edge, kerb, paint] = palette::MARKING;
    if ground(row - 1) == Ground::Road {
        let mut x = strip.x + 4;
        while x < strip.x + strip.w {
            fill(canvas, Rect::new(x, strip.y, 10, 1), area, paint);
            x += 20;
        }
    } else {
        fill(canvas, Rect::new(strip.x, strip.y, strip.w, 2), area, kerb);
        fill(
            canvas,
            Rect::new(strip.x, strip.y + 2, strip.w, 1),
            area,
            edge,
        );
    }
    if ground(row + 1) != Ground::Road {
        let y = strip.y + strip.h - 2;
        fill(canvas, Rect::new(strip.x, y, strip.w, 2), area, edge);
        let mut x = strip.x;
        while x < strip.x + strip.w {
            fill(canvas, Rect::new(x, y, 1, 2), area, master::BLACK);
            x += 10;
        }
    }
}

/// A log `len` px long with its top-left at `(x, y)`: cut ends and bark.
fn draw_log(canvas: &mut Canvas, clip: Rect, (x, y): (i32, i32), len: i32) {
    let colors = palette::LOG;
    let bark = Sprite::new(&LOG_BARK);
    let mut bx = x + 6;
    while bx < x + len - 6 {
        let area = Rect::new(x, y, len - 6, 14);
        if let Some(area) = sandbox_ui::pixel::paint::clip(area, clip) {
            bark.draw(canvas, (bx, y), &colors, area);
        }
        bx += 8;
    }
    Sprite::new(&LOG_LEFT).draw(canvas, (x, y), &colors, clip);
    Sprite::new(&LOG_RIGHT).draw(canvas, (x + len - 6, y), &colors, clip);
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("HOP_UP", HOP_UP.iter().map(|f| &f[..]).collect()),
        ("HOP_SIDE", HOP_SIDE.iter().map(|f| &f[..]).collect()),
        ("EYES_UP", vec![&EYES_UP[..]]),
        ("EYES_SIDE", vec![&EYES_SIDE[..]]),
        ("CAR", vec![&CAR[..], &CAR_GLASS[..]]),
        ("TRUCK", vec![&TRUCK[..], &TRUCK_GLASS[..]]),
        ("LOG_LEFT", vec![&LOG_LEFT[..], &LOG_RIGHT[..]]),
        ("LOG_BARK", vec![&LOG_BARK[..]]),
        ("LILY", LILY.iter().map(|f| &f[..]).collect()),
        ("FLOWER", vec![&FLOWER[..]]),
        ("WATER", WATER.iter().map(|f| &f[..]).collect()),
        ("HEDGE", vec![&HEDGE[..]]),
        ("SAND", vec![&SAND[..]]),
        ("ASPHALT", vec![&ASPHALT[..]]),
        ("SPLASH", SPLASH.iter().map(|f| &f[..]).collect()),
        ("SPLAT", vec![&SPLAT[..]]),
        ("ICON", vec![&ICON[..]]),
    ]
}
