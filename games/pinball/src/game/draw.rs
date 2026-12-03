//! Drawing Pinball: the printed playfield with its lit inserts, the
//! cabinet plastics, chrome rails, glowing bumpers, the shuttle, the
//! slingshots, drop targets, lane lamps, the plunger, the flippers and
//! the chrome ball, then the HUD and the screens. Sprites come from
//! `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the table is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{
    ARROW, ARROW_LEFT, BALL_ICON, CHEVRON, INSERT, LAMP, PRINT_STAR, SLIDE, STAR, TARGET,
};
use pinball_core::{FLASH_STEPS, MAX_MULTIPLIER};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{Dither, Look, Sprite, banner, dither, fill, hash, logo, outlined, ring};
use sandbox_ui::pixel::{paint::sphere, sprite::frame};

/// A banner's band grows to the table's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Round things cast a shadow this far right and down.
const SHADOW: (f32, f32) = (2.0, 3.0);
/// Where the multiplier inserts sit (centres, table pixels), 2X to 5X.
const MULTIPLIER_Y: f32 = 300.0;
const MULTIPLIER_X: [f32; 4] = [99.0, 125.0, 151.0, 177.0];
/// The ball save insert, between the flippers.
const SAVE_AT: (f32, f32) = (138.0, 460.0);
/// The printed rings round the bumpers.
const RINGS_AT: (f32, f32) = (138.0, 168.0);

/// Round `(x, y)` to a pixel.
pub fn pixel((x, y): (f32, f32)) -> (i32, i32) {
    (x.round() as i32, y.round() as i32)
}

/// A chrome rail from `a` to `b`: grey edges, silver body, a white line
/// of light along its top left.
fn rail(canvas: &mut Canvas, (a, b): ((f32, f32), (f32, f32))) {
    fill_capsule(canvas, a, b, 2.5, palette::CHROME[0]);
    fill_capsule(canvas, a, b, 1.5, palette::CHROME[1]);
    let lift = |(x, y): (f32, f32)| (x - 0.7, y - 0.7);
    fill_capsule(canvas, lift(a), lift(b), 0.5, palette::CHROME[2]);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "PINBALL", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score.to_string(),
                "BEST" => self.best.to_string(),
                "BALL" => {
                    self.draw_balls(canvas, rect);
                    continue;
                }
                _ => format!("X{}", self.field.multiplier),
            };
            centered(canvas, &value, (x, y + 2), WHITE, 2);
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
            let ready = button.action == "launch" && self.field.ball_ready();
            let blink = ready && (self.steps / 20).is_multiple_of(2);
            let text = match (button.label, self.phase) {
                ("II", Phase::Paused) => ">",
                ("PAUSE", Phase::Paused) => "GO ON",
                (text, _) => text,
            };
            let shown = Button::new(button.action, text, button.rect);
            draw_button(canvas, &shown, if blink { GOLD } else { WHITE });
        }
        self.draw_table(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The ball in play as its number, and the balls still to come as
    /// small chrome balls.
    fn draw_balls(&self, canvas: &mut Canvas, rect: Rect) {
        let (x, y) = center(rect);
        let number = self.ball_number().to_string();
        let left = START_BALLS.saturating_sub(self.ball_number()) as i32;
        if left == 0 || rect.w < 100 {
            centered(canvas, &number, (x, y + 2), WHITE, 2);
            return;
        }
        centered(canvas, &number, (x - 20, y + 2), WHITE, 2);
        for i in 0..left {
            let at = (x + i * 10, y - 2);
            Sprite::new(&BALL_ICON).draw(canvas, at, &palette::CHROME, rect);
        }
    }

    fn draw_table(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        draw_box(
            canvas,
            Rect::new(table.x - 4, table.y - 4, table.w + 8, table.h + 8),
            None,
        );
        self.draw_playfield(canvas, layout);
        self.draw_inserts(canvas, layout);
        draw_plastics(canvas, layout);
        let field = &self.field;
        for &wall in &WALLS {
            rail(canvas, layout.line(wall));
        }
        // Rubber caps on the lane posts.
        for x in [48.0, 108.0, 168.0, 228.0] {
            let at = layout.to_canvas(Vec2::new(x, 70.0));
            fill_disc(canvas, at, 3.0, palette::RUBBER[1]);
            fill_disc(canvas, (at.0 - 1.0, at.1 - 1.0), 1.0, palette::RUBBER[2]);
        }
        if !field.in_lane {
            let (a, b) = layout.line(GATE);
            fill_capsule(canvas, a, b, 1.0, palette::CHROME[0]);
        }
        self.draw_targets(canvas, layout);
        self.draw_lamps(canvas, layout);
        self.draw_slings(canvas, layout);
        self.draw_bumpers(canvas, layout);
        self.draw_shuttle(canvas, layout);
        self.draw_plunger(canvas, layout);
        self.draw_flippers(canvas, layout);
        if self.phase != Phase::Over {
            let at = layout.to_canvas(field.ball.pos);
            let shadow = (at.0 + SHADOW.0, at.1 + SHADOW.1);
            fill_disc(canvas, shadow, BALL_RADIUS, master::BLACK);
            sphere(
                canvas,
                pixel(at),
                BALL_RADIUS as i32,
                palette::CHROME,
                false,
                table,
            );
            let (x, y) = (at.0 as i32, at.1 as i32);
            canvas.fill_rect(Rect::new(x - 2, y - 2, 2, 2), WHITE);
        }
        if !self.sound_on {
            // On the apron left of the flippers, a corner the ball never reaches.
            label(canvas, "SOUND OFF", (table.x + 4, table.y + 468), DIM, 1);
        }
    }

    /// The printed playfield: the lane floor, rings round the bumpers,
    /// the shuttle's track and a scatter of stars.
    fn draw_playfield(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        fill(canvas, table, table, palette::PLAYFIELD);
        let (x, y) = pixel(layout.to_canvas(Vec2::new(277.0, 120.0)));
        fill(canvas, Rect::new(x, y, 23, 360), table, palette::LANE_FLOOR);
        let rings = pixel(layout.to_canvas(RINGS_AT.into()));
        ring(canvas, rings, 76, 3, palette::PRINT[1], table);
        ring(canvas, rings, 70, 1, palette::PRINT[0], table);
        ring(canvas, rings, 64, 1, palette::PRINT[1], table);
        // A soft darker floor towards the drain.
        let (_, low) = pixel(layout.to_canvas(Vec2::new(0.0, 400.0)));
        let band = Rect::new(table.x, low, 276, 80);
        dither(canvas, band, Dither::Quarter, palette::APRON[0], table);
        let (sx, sy) = pixel(layout.to_canvas(Vec2::new(SHUTTLE_RANGE.0, SHUTTLE_Y)));
        let track = (SHUTTLE_RANGE.1 - SHUTTLE_RANGE.0) as i32;
        fill(
            canvas,
            Rect::new(sx, sy - 1, track, 3),
            table,
            palette::PRINT[0],
        );
        fill(
            canvas,
            Rect::new(sx, sy, track, 1),
            table,
            palette::PRINT[2],
        );
        for end in [sx - 2, sx + track] {
            fill(
                canvas,
                Rect::new(end, sy - 3, 2, 7),
                table,
                palette::PRINT[2],
            );
        }
        // Big printed chevrons up the middle, between the slingshots.
        for k in 0..3 {
            let at = pixel(layout.to_canvas(Vec2::new(123.0, 330.0 + k as f32 * 22.0)));
            let look = Look::scaled(3);
            Sprite::new(&CHEVRON).draw_as(canvas, at, &palette::PRINT, look, table);
        }
        for k in 0..14 {
            let x = 16.0 + hash(k, 1, 7) * 240.0;
            let y = 120.0 + hash(k, 2, 7) * 230.0;
            let at = pixel(layout.to_canvas(Vec2::new(x, y)));
            let twinkle = (self.steps / 40 + k as u64).is_multiple_of(5);
            let colors = if twinkle {
                [palette::PRINT[1], palette::PRINT[2], master::DIM]
            } else {
                palette::PRINT
            };
            Sprite::new(&PRINT_STAR).draw(canvas, (at.0 - 2, at.1 - 2), &colors, table);
        }
    }

    /// Lit inserts under the glass: arrows under the lanes, the
    /// multiplier lamps, arrows at the drop targets, the ball save and
    /// the chevrons up the plunger lane.
    fn draw_inserts(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        let field = &self.field;
        let pulse = (self.steps / 12).is_multiple_of(2);
        for (i, &x) in LANES.iter().enumerate() {
            let colors = if field.lanes[i] {
                palette::LAMP_LIT
            } else {
                palette::OFF
            };
            let (x, y) = pixel(layout.to_canvas(Vec2::new(x, 90.0)));
            Sprite::new(&ARROW).draw(canvas, (x - 4, y), &colors, table);
        }
        for (k, &x) in MULTIPLIER_X.iter().enumerate() {
            let n = k as u32 + 2;
            let lit = field.multiplier >= n;
            let next = field.multiplier + 1 == n && n <= MAX_MULTIPLIER && pulse;
            let colors = if lit || next {
                palette::MULTIPLIER_LIT
            } else {
                palette::OFF
            };
            let (x, y) = pixel(layout.to_canvas(Vec2::new(x, MULTIPLIER_Y)));
            Sprite::new(&INSERT).draw(canvas, (x - 8, y - 5), &colors, table);
            let text = if lit || next {
                master::BLACK
            } else {
                master::DIM
            };
            centered(canvas, &format!("{n}X"), (x, y), text, 1);
        }
        for (i, &(top, bottom)) in TARGETS.iter().enumerate() {
            let colors = if field.targets_down[i] {
                palette::TARGET_LIT
            } else {
                palette::OFF
            };
            let middle = (top + bottom) / 2.0;
            let (x, y) = pixel(layout.to_canvas(Vec2::new(12.0, middle)));
            Sprite::new(&ARROW_LEFT).draw(canvas, (x, y - 4), &colors, table);
        }
        let ending = field.save < 120 && (self.steps / 8).is_multiple_of(2);
        let saving = field.save > 0 && !ending;
        let colors = if saving {
            palette::SAVE_LIT
        } else {
            palette::OFF
        };
        let (x, y) = pixel(layout.to_canvas(SAVE_AT.into()));
        let look = Look::scaled(2);
        Sprite::new(&INSERT).draw_as(canvas, (x - 16, y - 10), &colors, look, table);
        let text = if saving { master::BLACK } else { master::DIM };
        centered(canvas, "SAVE", (x, y), text, 1);
        let chase = (self.steps / 6 % 6) as i32;
        for k in 0..6 {
            let lit = field.ball_ready() && k == chase;
            let colors = if lit { palette::CHASE } else { palette::OFF };
            let (x, y) = pixel(layout.to_canvas(Vec2::new(283.0, 420.0 - k as f32 * 34.0)));
            Sprite::new(&CHEVRON).draw(canvas, (x, y), &colors, table);
        }
    }

    /// Drop targets standing out of the left wall, or a slot once down.
    fn draw_targets(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        for (i, &(top, bottom)) in TARGETS.iter().enumerate() {
            let (x, y) = pixel(layout.to_canvas(Vec2::new(0.0, top)));
            if self.field.targets_down[i] {
                let slot = Rect::new(x, y, 2, (bottom - top) as i32);
                fill(canvas, slot, table, master::BLACK);
            } else {
                Sprite::new(&TARGET).draw(canvas, (x, y), &palette::TARGET, table);
            }
        }
    }

    /// The rollover lamps over the top lanes, glowing once lit.
    fn draw_lamps(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        for (i, &x) in LANES.iter().enumerate() {
            let at = pixel(layout.to_canvas(Vec2::new(x, 78.0)));
            let lit = self.field.lanes[i];
            if lit {
                ring(canvas, at, 7, 1, palette::LAMP_LIT[0], table);
            }
            let colors = if lit {
                palette::LAMP_LIT
            } else {
                palette::LAMP_OFF
            };
            Sprite::new(&LAMP).draw(canvas, (at.0 - 4, at.1 - 4), &colors, table);
        }
    }

    /// The slingshots: red plastic bars, white while they kick.
    fn draw_slings(&self, canvas: &mut Canvas, layout: &Layout) {
        for (i, &sling) in SLINGS.iter().enumerate() {
            let colors = if self.field.sling_flash[i] > 0 {
                palette::SLING_LIT
            } else {
                palette::SLING
            };
            let (a, b) = layout.line(sling);
            fill_capsule(canvas, a, b, 4.0, colors[0]);
            fill_capsule(canvas, a, b, 2.5, colors[1]);
            let lift = |(x, y): (f32, f32)| (x - 1.0, y - 1.0);
            fill_capsule(canvas, lift(a), lift(b), 0.8, colors[2]);
        }
    }

    /// Pop bumpers: a gold skirt and a blue cap with a star, white and
    /// ringed with light just after a hit.
    fn draw_bumpers(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        for (i, &bumper) in BUMPERS.iter().enumerate() {
            let at = layout.to_canvas(bumper.into());
            let center = pixel(at);
            let flash = self.field.bumper_flash[i];
            let lit = flash > 0;
            fill_disc(
                canvas,
                (at.0 + SHADOW.0 + 1.0, at.1 + SHADOW.1 + 1.0),
                BUMPER_RADIUS,
                master::BLACK,
            );
            let (skirt, cap, star) = if lit {
                (palette::SKIRT_LIT, palette::BUMPER_LIT, palette::SKIRT_LIT)
            } else {
                (palette::SKIRT, palette::BUMPER, palette::BUMPER_LIT)
            };
            sphere(canvas, center, BUMPER_RADIUS as i32, skirt, false, table);
            sphere(canvas, center, BUMPER_RADIUS as i32 - 4, cap, false, table);
            let look = Look::PLAIN;
            Sprite::new(&STAR).draw_centered(canvas, center, &star, look, table);
            if lit {
                let age = (FLASH_STEPS - flash.min(FLASH_STEPS)) as i32;
                let radius = BUMPER_RADIUS as i32 + 3 + age * 2;
                ring(canvas, center, radius, 1, master::GOLD, table);
                ring(canvas, center, radius + 3, 1, master::BROWN, table);
            }
        }
    }

    /// The shuttle on its track, arrows showing which way it slides.
    fn draw_shuttle(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        let field = &self.field;
        let at = layout.to_canvas(field.shuttle);
        let shadow = (at.0 + SHADOW.0, at.1 + SHADOW.1);
        fill_disc(canvas, shadow, SHUTTLE_RADIUS, master::BLACK);
        let colors = if field.shuttle_flash > 0 {
            palette::SHUTTLE_LIT
        } else {
            palette::SHUTTLE
        };
        let center = pixel(at);
        sphere(canvas, center, SHUTTLE_RADIUS as i32, colors, false, table);
        let look = if field.shuttle_step > 0.0 {
            Look::FLIP_X
        } else {
            Look::PLAIN
        };
        let arrows = [colors[0], colors[0], master::WHITE];
        Sprite::new(&SLIDE).draw_centered(canvas, center, &arrows, look, table);
    }

    /// The plunger: a chrome knob on a spring, lower the more it is pulled.
    fn draw_plunger(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        let pull = (self.field.plunger * 14.0).round() as i32;
        let (x, y) = pixel(layout.to_canvas(Vec2::new(280.0, PLUNGER_Y)));
        let top = y + pull;
        let bottom = table.y + table.h;
        for (k, color) in palette::CHROME.iter().rev().enumerate() {
            fill(canvas, Rect::new(x, top + k as i32, 16, 1), table, *color);
        }
        // The spring: coils closer together as it is squeezed.
        let mut coil = top + 3;
        let gap = (3 - pull / 5).max(1);
        while coil < bottom {
            fill(
                canvas,
                Rect::new(x + 3, coil, 10, 1),
                table,
                palette::CHROME[1],
            );
            fill(
                canvas,
                Rect::new(x + 3, coil + 1, 10, 1),
                table,
                palette::CHROME[0],
            );
            coil += 2 + gap;
        }
    }

    /// Flippers: red rubber round a chrome blade, a gold pivot cap.
    fn draw_flippers(&self, canvas: &mut Canvas, layout: &Layout) {
        for flipper in &self.field.flippers {
            let pivot = layout.to_canvas(flipper.pivot);
            let tip = layout.to_canvas(flipper.tip());
            let down = |(x, y): (f32, f32)| (x + SHADOW.0, y + SHADOW.1);
            fill_capsule(
                canvas,
                down(pivot),
                down(tip),
                FLIPPER_RADIUS,
                master::BLACK,
            );
            fill_capsule(canvas, pivot, tip, FLIPPER_RADIUS, palette::RUBBER[1]);
            fill_capsule(canvas, pivot, tip, FLIPPER_RADIUS - 1.5, palette::CHROME[1]);
            let lift = |(x, y): (f32, f32)| (x - 0.8, y - 0.8);
            fill_capsule(canvas, lift(pivot), lift(tip), 0.6, palette::CHROME[2]);
            fill_disc(canvas, pivot, 2.0, master::GOLD);
            fill_disc(canvas, (pivot.0 - 0.5, pivot.1 - 0.5), 0.8, master::CREAM);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        let middle = table.x + table.w / 2;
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
                    self.draw_banner(canvas, table, text, age);
                } else if self.field.ball_ready() && (self.steps / 30) % 3 != 2 {
                    let at = (middle, table.y + 262);
                    outlined(canvas, "HOLD LAUNCH", at, WHITE, BLACK, 2, table);
                }
                return;
            }
        };
        dither(canvas, table, Dither::Half, BLACK, table);
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            table.x + 30,
            table.y + 270 - height / 2,
            table.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A band across the table in the colour of what happened, opening
    /// out from the middle.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let colors = match text {
            "TARGETS!" => palette::PLATE_TARGETS,
            "BALL SAVED" => palette::PLATE_SAVED,
            _ if text.starts_with("BONUS") => palette::PLATE_BONUS,
            _ => palette::PLATE_BALL,
        };
        let (band, open) = banner::opening(area, area.y + 254, 30, age, BANNER_GROW);
        banner::plate(canvas, band, colors, None, area);
        if open {
            let middle = area.x + area.w / 2;
            title(canvas, text, (middle, band.y + 15), master::WHITE, 2);
        }
    }

    /// The ready screen over the darkened table: the logo, how to start,
    /// the best score and what scores.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let table = layout.table_rect();
        let middle = table.x + table.w / 2;
        let panel = Rect::new(table.x + 10, table.y + 106, table.w - 20, 280);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "PINBALL",
            (middle, table.y + 128),
            5,
            &palette::LOGO,
            table,
        );
        let tagline = "FLIP, SHOOT, LIGHT THE LANES";
        centered(canvas, tagline, (middle, table.y + 178), master::ORCHID, 1);
        if (self.steps / 30) % 3 != 2 {
            let start = "TAP OR PRESS SPACE";
            centered(canvas, start, (middle, table.y + 200), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, table.y + 218), DIM, 1);
        let x = middle - 80;
        let y = table.y + 250;
        let icon = |k: i32| (x + 10, y + k * 26 + 4);
        sphere(canvas, icon(0), 9, palette::SKIRT, false, table);
        sphere(canvas, icon(0), 6, palette::BUMPER, false, table);
        label(canvas, "BUMPERS: 100", (x + 28, y + 1), WHITE, 1);
        let lamp = icon(1);
        Sprite::new(&LAMP).draw(canvas, (lamp.0 - 4, lamp.1 - 4), &palette::LAMP_LIT, table);
        label(canvas, "3 LANES: BONUS X+1", (x + 28, y + 27), WHITE, 1);
        let target = icon(2);
        Sprite::new(&TARGET).draw(
            canvas,
            (target.0 - 2, target.1 - 10),
            &palette::TARGET,
            table,
        );
        label(canvas, "3 TARGETS: 2000", (x + 28, y + 53), WHITE, 1);
        sphere(canvas, icon(3), 8, palette::SHUTTLE, false, table);
        label(canvas, "SHUTTLE: 250", (x + 28, y + 79), WHITE, 1);
        let blink = frame(self.steps, 20, 2) == 0;
        if blink {
            let at = icon(1);
            ring(canvas, at, 7, 1, palette::LAMP_LIT[0], table);
        }
    }
}

/// The cabinet plastics the ball never reaches: the apron either side
/// of the drain and the two top corners, with a lit trim.
fn draw_plastics(canvas: &mut Canvas, layout: &Layout) {
    let table = layout.table_rect();
    let (tx, ty) = layout.table;
    let [_, body, trim] = palette::APRON;
    let rows = |canvas: &mut Canvas, y0: i32, y1: i32, span: &dyn Fn(i32) -> (i32, i32)| {
        for y in y0..y1 {
            let (x0, x1) = span(y);
            if x1 > x0 {
                fill(canvas, Rect::new(tx + x0, ty + y, x1 - x0, 1), table, body);
                fill(canvas, Rect::new(tx + x0, ty + y, 1, 1), table, trim);
                fill(canvas, Rect::new(tx + x1 - 1, ty + y, 1, 1), table, trim);
            }
        }
    };
    // The apron left and right of the drain, under the inlanes.
    rows(canvas, 354, 480, &|y| (0, ((y - 352) * 76 / 72).min(74)));
    rows(canvas, 354, 480, &|y| {
        (276 - ((y - 352) * 76 / 72).min(74), 276)
    });
    // The top corners, outside the arch.
    rows(canvas, 0, 48, &|y| (0, 48 - y));
    rows(canvas, 0, 58, &|y| (242 + y, 300));
    // Stars on the apron.
    for (x, y) in [(20, 440), (40, 462), (236, 440), (256, 462)] {
        let colors = [palette::APRON[1], trim, master::LAVENDER];
        Sprite::new(&PRINT_STAR).draw(canvas, (tx + x, ty + y), &colors, table);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        ("LAMP", vec![&LAMP[..]]),
        ("TARGET", vec![&TARGET[..]]),
        ("INSERT", vec![&INSERT[..]]),
        ("ARROW", vec![&ARROW[..]]),
        ("ARROW_LEFT", vec![&ARROW_LEFT[..]]),
        ("CHEVRON", vec![&CHEVRON[..]]),
        ("STAR", vec![&STAR[..]]),
        ("SLIDE", vec![&SLIDE[..]]),
        ("PRINT_STAR", vec![&PRINT_STAR[..]]),
        ("BALL_ICON", vec![&BALL_ICON[..]]),
    ]
}
