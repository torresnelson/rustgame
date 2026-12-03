//! Drawing Flap: the dusk sky with stars, a moon and two layers of hills
//! in parallax, the sandstone columns, the rock roof and the grassy
//! ground, the bat, the puff of a hit, the HUD, banners and the screens.
//! Sprites come from `sprites`, colours from `palette`, the shared pieces
//! from `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{BAT, BAT_CENTER, BAT_HIT, EYES, GRASS, PUFF, ROCK, SLAB, SOIL};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Look, Sprite, Starfield, banner, dither, fill, frame, gradient, logo,
    outlined, sphere,
};

/// The stars, in the upper sky, drifting slower than everything else.
const STARS: [Layer; 3] = [
    Layer {
        count: 34,
        speed: 0.02,
        color: master::STAR_FAR,
    },
    Layer {
        count: 14,
        speed: 0.04,
        color: master::DIM,
    },
    Layer {
        count: 5,
        speed: 0.06,
        color: master::WHITE,
    },
];
/// How much of the sky has stars.
const STAR_SKY: i32 = 170;
/// The hills scroll at these shares of the columns' speed.
const FAR_SPEED: f32 = 0.2;
const NEAR_SPEED: f32 = 0.45;
/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A hit's puff shows each frame this many steps.
const PUFF_HOLD: u64 = 5;
/// Brick courses in a column are this tall.
const COURSE: i32 = 8;

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "FLAP", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.run.score,
                _ => self.best,
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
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
            let lit = self.phase == Phase::Paused;
            let text = match (lit, button.label) {
                (true, "II") => ">",
                (true, _) => "GO ON",
                _ => button.label,
            };
            draw_button(
                canvas,
                &Button::new(button.action, text, button.rect),
                if lit { GOLD } else { WHITE },
            );
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        let scroll = self.run.scroll;
        let ground = area.y + GROUND as i32;
        let sky = Rect::new(area.x, area.y, area.w, ground - area.y);
        gradient(canvas, sky, &palette::SKY_BANDS, area);
        let stars = Starfield {
            width: area.w,
            height: STAR_SKY,
            layers: &STARS,
            drift: Drift::Left,
        };
        let upper = Rect::new(area.x, area.y, area.w, STAR_SKY);
        stars.draw(canvas, upper, scroll, 0.0, self.steps);
        sphere(
            canvas,
            (area.x + 196, area.y + 150),
            11,
            palette::MOON,
            false,
            area,
        );
        draw_hills(
            canvas,
            area,
            scroll * FAR_SPEED,
            40,
            0.035,
            palette::FAR_HILLS,
        );
        draw_hills(
            canvas,
            area,
            scroll * NEAR_SPEED,
            20,
            0.05,
            palette::NEAR_HILLS,
        );
        for column in &self.run.columns {
            draw_column(canvas, layout, column);
        }
        draw_ground(canvas, area, scroll);
        self.draw_bat(canvas, layout);
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + 14),
                DIM,
                BLACK,
                1,
                area,
            );
        }
    }

    /// The bat: wings up just after a flap, then level, then down while
    /// it glides; folded and upside down once it has hit something, a
    /// puff where it hit.
    fn draw_bat(&self, canvas: &mut Canvas, layout: &Layout) {
        let run = &self.run;
        let area = layout.field_rect();
        let (cx, cy) = layout.to_canvas((FLYER_X, run.flyer.y));
        let at = (cx - BAT_CENTER.0, cy - BAT_CENTER.1);
        let down = matches!(run.state, State::Falling | State::Down(_) | State::Over);
        if down {
            let look = Look {
                flip_y: true,
                ..Look::PLAIN
            };
            Sprite::new(&BAT_HIT).draw_as(canvas, at, &palette::BAT, look, area);
            Sprite::new(&EYES[1]).draw_as(canvas, at, &palette::EYES, look, area);
            if let Some(hit) = self.hit_step {
                let age = self.steps.saturating_sub(hit) / PUFF_HOLD;
                if let Some(rows) = PUFF.get(age as usize) {
                    let puff = Sprite::new(rows);
                    puff.draw(canvas, (cx - 6, cy - 6), &palette::PUFF, area);
                }
            }
            return;
        }
        let wings = match run.state {
            State::Ready => [0, 1, 2, 1][frame(self.steps, 8, 4)],
            _ if run.since_flap < WINGS_UP_STEPS / 2 => 2,
            _ if run.since_flap < WINGS_UP_STEPS => 1,
            _ => [0, 1][frame(self.steps, 10, 2)],
        };
        Sprite::new(&BAT[wings]).draw(canvas, at, &palette::BAT, area);
        Sprite::new(&EYES[0]).draw(canvas, at, &palette::EYES, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.run.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![
                    ("GAME OVER", GOLD),
                    (score.as_str(), WHITE),
                    (best.as_str(), DIM),
                ];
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
                    let (band, open) = banner::opening(area, area.y + 38, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), GOLD, 2);
                    }
                } else if self.run.state == State::Ready && (self.steps / 30) % 3 != 2 {
                    outlined(
                        canvas,
                        "TAP TO FLAP",
                        (middle, area.y + 110),
                        WHITE,
                        BLACK,
                        2,
                        area,
                    );
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(area.x + 16, area.y + 28, area.w - 32, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// The ready screen: the logo, how to start, the best score and a
    /// short legend, over the dusk with the bat bobbing.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "FLAP",
            (middle, area.y + 26),
            5,
            &palette::LOGO,
            area,
        );
        outlined(
            canvas,
            "A BAT AT DUSK",
            (middle, area.y + 76),
            master::ORCHID,
            BLACK,
            1,
            area,
        );
        if (self.steps / 30) % 3 != 2 {
            outlined(
                canvas,
                "TAP OR PRESS SPACE",
                (middle, area.y + 96),
                WHITE,
                BLACK,
                1,
                area,
            );
        }
        let best = format!("BEST {}", self.best);
        outlined(canvas, &best, (middle, area.y + 112), DIM, BLACK, 1, area);
        let panel = Rect::new(area.x + 20, area.y + 196, area.w - 40, 62);
        draw_box(canvas, panel, None);
        let x = panel.x + 12;
        let mut y = panel.y + 10;
        Sprite::new(&BAT[0]).draw(canvas, (x, y - 2), &palette::BAT, panel);
        label(canvas, "TAP TO FLAP UP", (x + 26, y), WHITE, 1);
        y += 16;
        let [mortar, stone, lit] = palette::STONE;
        fill(canvas, Rect::new(x + 3, y - 2, 10, 10), panel, stone);
        fill(canvas, Rect::new(x + 3, y - 2, 10, 1), panel, lit);
        fill(canvas, Rect::new(x + 3, y + 3, 10, 1), panel, mortar);
        label(canvas, "MISS THE STONE", (x + 26, y), WHITE, 1);
        y += 16;
        outlined(canvas, "+1", (x + 8, y + 3), GOLD, BLACK, 1, panel);
        label(canvas, "A POINT A COLUMN", (x + 26, y), WHITE, 1);
    }
}

/// A range of hills scrolled by `scroll`, about `height` px over the
/// ground, `wave` setting how wide they roll: a body and a dithered rim.
fn draw_hills(
    canvas: &mut Canvas,
    area: Rect,
    scroll: f32,
    height: i32,
    wave: f32,
    colors: palette::Palette,
) {
    let ground = area.y + GROUND as i32;
    let [_, body, rim] = colors;
    for column in 0..area.w {
        let u = (column as f32 + scroll) * wave;
        let rise = height as f32 + 10.0 * u.sin() + 5.0 * (u * 2.3 + 1.0).sin();
        let top = ground - rise as i32;
        let x = area.x + column;
        fill(canvas, Rect::new(x, top, 1, ground - top), area, body);
        dither(canvas, Rect::new(x, top, 1, 2), Dither::Half, rim, area);
    }
}

/// A sandstone column: courses of bricks with staggered joints, a lit
/// left face, a shaded right one, and a slab at each side of the gap.
fn draw_column(canvas: &mut Canvas, layout: &Layout, column: &Column) {
    let area = layout.field_rect();
    let (x, _) = layout.to_canvas((column.x, 0.0));
    let w = COLUMN_WIDTH as i32;
    let top = area.y + CEILING as i32;
    let gap_top = area.y + column.gap_top().round() as i32;
    let gap_bottom = area.y + column.gap_bottom().round() as i32;
    let ground = area.y + GROUND as i32;
    let [mortar, stone, lit] = palette::STONE;
    for (y0, y1) in [(top, gap_top), (gap_bottom, ground)] {
        if y1 <= y0 {
            continue;
        }
        let part = Rect::new(x, y0, w, y1 - y0);
        fill(canvas, part, area, stone);
        // Courses counted from the ground, so they do not crawl.
        let mut course = 0;
        let mut y = ground - COURSE;
        while y > y0 - COURSE {
            if y < y1 {
                for (row, color) in [(y, mortar), (y + 1, lit)] {
                    let line = Rect::new(x, row, w, 1);
                    if let Some(line) = sandbox_ui::pixel::paint::clip(line, part) {
                        fill(canvas, line, area, color);
                    }
                }
                let joint = if course % 2 == 0 { 9 } else { 17 };
                let height = (y1 - y - 1).min(COURSE - 1);
                let seam = Rect::new(x + joint, y + 1, 1, height);
                if let Some(seam) = sandbox_ui::pixel::paint::clip(seam, part) {
                    fill(canvas, seam, area, mortar);
                }
            }
            course += 1;
            y -= COURSE;
        }
        fill(canvas, Rect::new(x, y0, 2, y1 - y0), area, lit);
        dither(
            canvas,
            Rect::new(x + w - 6, y0, 3, y1 - y0),
            Dither::Half,
            mortar,
            area,
        );
        fill(canvas, Rect::new(x + w - 3, y0, 3, y1 - y0), area, mortar);
    }
    let slab = Sprite::new(&SLAB);
    slab.draw(canvas, (x - 3, gap_top - 6), &palette::SLAB, area);
    slab.draw(canvas, (x - 3, gap_bottom), &palette::SLAB, area);
}

/// The rock roof, and the grass and soil of the ground, scrolling with
/// the columns.
fn draw_ground(canvas: &mut Canvas, area: Rect, scroll: f32) {
    let ceiling = CEILING as i32;
    let ground = area.y + GROUND as i32;
    let bottom = area.y + area.h;
    let offset = (scroll.round() as i32).rem_euclid(16);
    let (rock, grass, soil) = (Sprite::new(&ROCK), Sprite::new(&GRASS), Sprite::new(&SOIL));
    let mut x = area.x - offset;
    while x < area.x + area.w {
        rock.draw(canvas, (x, area.y + ceiling - 6), &palette::ROCK, area);
        let mut y = ground + 5;
        let mut row = 0;
        while y < bottom {
            let shift = if row % 2 == 1 { 8 } else { 0 };
            soil.draw(canvas, (x - shift, y), &palette::SOIL, area);
            soil.draw(canvas, (x - shift + 16, y), &palette::SOIL, area);
            y += 8;
            row += 1;
        }
        grass.draw(canvas, (x, ground), &palette::GRASS, area);
        x += 16;
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        (
            "BAT",
            BAT.iter().map(|f| &f[..]).chain([&BAT_HIT[..]]).collect(),
        ),
        ("EYES", EYES.iter().map(|f| &f[..]).collect()),
        ("PUFF", PUFF.iter().map(|f| &f[..]).collect()),
        ("ROCK", vec![&ROCK[..]]),
        ("GRASS", vec![&GRASS[..]]),
        ("SOIL", vec![&SOIL[..]]),
        ("SLAB", vec![&SLAB[..]]),
    ]
}
