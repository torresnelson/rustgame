//! Drawing Flap: the dusk sky with stars, a moon and two layers of hills
//! in parallax, the sandstone columns, the rock roof and the swaying
//! grass, the bat, the knock and the daze of a hit, pop-ups, the HUD,
//! banners and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`, `widgets`,
//! `juice` and `attract`; everything on the field is clipped to it, and
//! the crash's shake moves the field's contents, never the HUD.

use super::*;
use crate::palette;
use crate::sprites::{
    BAT, BAT_CENTER, BAT_STUNNED, BRICK, CAP_BASE, CAP_TOP, COLUMN, DAZE, GRASS, ROCK, SOIL,
};
use sandbox_ui::attract;
use sandbox_ui::juice::screen_flash_in;
use sandbox_ui::pixel::blast::{BlastSize, draw_sized};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Layers, Look, Sprite, SpriteLayer, Starfield, banner, beat, dither, fill,
    frame, gradient, logo, outlined, sphere,
};
use sandbox_ui::widgets::{
    Legend, Over, Prompt, Title, blink_on, fit_scale, game_over, panel, stat_box, title_screen,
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
/// The knock after a hit lasts this many steps.
const KNOCK_STEPS: u32 = 28;
/// The daze's stars turn a frame every this many steps.
const DAZE_HOLD: u64 = 6;
/// The grass sways a frame every this many steps, out of step along
/// the ground.
const SWAY_HOLD: u64 = 24;
/// How far past the field the scrolling tiles reach, so a shaken field
/// shows no gap at its edges.
const BLEED: i32 = 4;

/// Where the field's contents go: the field (the clip) and its origin,
/// moved by the shake.
#[derive(Clone, Copy)]
struct View {
    area: Rect,
    x: i32,
    y: i32,
}

impl View {
    /// A field point in whole canvas pixels.
    fn at(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (self.x + x.floor() as i32, self.y + y.floor() as i32)
    }
}

/// The help beside the field in the landscape layout, in the words of
/// the input in use.
fn help(input: InputKind) -> &'static [&'static str] {
    match input {
        InputKind::Touch => &["TAP: FLAP", "", "MISS THE", "STONE"],
        InputKind::Mouse => &["CLICK: FLAP", "P: PAUSE", "M: SOUND", "R: MOTION"],
        InputKind::Keys => &["SPACE: FLAP", "P: PAUSE", "M: SOUND", "R: MOTION"],
    }
}

/// The line under the bat before its first flap.
fn flap_prompt(input: InputKind) -> &'static str {
    match input {
        InputKind::Touch => "TAP TO FLAP",
        InputKind::Mouse => "CLICK TO FLAP",
        InputKind::Keys => "SPACE TO FLAP",
    }
}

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
            stat_box(canvas, rect, name, &value.to_string());
        }
        if let Some((x, y)) = layout.help_pos {
            for (i, line) in help(self.input).iter().enumerate() {
                label(canvas, line, (x, y + i as i32 * 22), DIM, 2);
            }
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
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            area,
            x: area.x + dx,
            y: area.y + dy,
        };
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
            view,
            scroll * FAR_SPEED,
            40,
            0.035,
            palette::FAR_HILLS,
        );
        draw_hills(
            canvas,
            view,
            scroll * NEAR_SPEED,
            20,
            0.05,
            palette::NEAR_HILLS,
        );
        for column in &self.run.columns {
            draw_column(canvas, view, column);
        }
        draw_ground(canvas, view, scroll, self.steps);
        self.draw_bat(canvas, view);
        let banner = self.banner.as_ref();
        if banner.is_none_or(|(_, until)| self.steps >= *until) {
            self.popups.draw(canvas, area, self.steps, self.motion);
        }
        if let Some(age) = self.flash.age(self.steps) {
            screen_flash_in(canvas, area, age, palette::FLASH, self.motion);
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 60, area.y + 20),
                DIM,
                BLACK,
                2,
                area,
            );
        }
        if self.attract.playing() {
            attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
        }
    }

    /// The bat: its wings beat down after a flap, then glide; it beats
    /// slowly while it waits; folded, upside down and dazed once it has
    /// hit something, with the knock where it hit.
    fn draw_bat(&self, canvas: &mut Canvas, view: View) {
        let run = &self.run;
        let area = view.area;
        let (cx, cy) = view.at((FLYER_X, run.flyer.y));
        let at = (cx - BAT_CENTER.0, cy - BAT_CENTER.1);
        let down = matches!(run.state, State::Falling | State::Down(_) | State::Over);
        if down {
            let look = Look {
                flip_y: true,
                ..Look::PLAIN
            };
            Layers::new(&BAT_STUNNED).draw_keyed(canvas, at, look, BLACK, area);
            if !matches!(run.state, State::Falling) {
                let rows = &DAZE[frame(self.steps, DAZE_HOLD, DAZE.len())];
                Sprite::new(rows).draw(canvas, (cx - 8, cy - 14), &palette::DAZE, area);
            }
            if let Some(hit) = self.hit_step {
                let age = self.steps.saturating_sub(hit) as u32;
                let (hx, hy) = view.at(self.hit_at);
                let seed = i64::from(hx) * 7 + i64::from(hy) * 13;
                let life = (age, KNOCK_STEPS);
                draw_sized(
                    canvas,
                    BlastSize::Medium,
                    &palette::KNOCK,
                    (hx, hy),
                    life,
                    seed,
                    area,
                );
            }
            return;
        }
        let wings = match run.state {
            State::Ready => [0, 1, 2, 3][frame(self.steps, 8, 4)],
            _ if run.since_flap < WINGS_UP_STEPS / 2 => 2,
            _ if run.since_flap < WINGS_UP_STEPS => 3,
            _ => [3, 1][frame(self.steps, 10, 2)],
        };
        Layers::new(&BAT[wings]).draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        match self.phase {
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let over = Over {
                    score: u64::from(self.run.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: Prompt::restart(self.input),
                    step: self.steps,
                };
                let (w, h) = over.size();
                let w = w.min(layout.size.0 - 8);
                let x = (middle - w / 2).max(4);
                game_over(canvas, Rect::new(x, area.y + 40, w, h), &over);
            }
            Phase::Playing if self.attract.playing() => {}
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
                        let at = (middle, band.y + 12);
                        outlined(canvas, text, at, GOLD, BLACK, 2, area);
                    }
                } else if self.run.state == State::Ready && blink_on(self.steps) {
                    let prompt = flap_prompt(self.input);
                    let at = (middle, area.y + 110);
                    outlined(canvas, prompt, at, WHITE, BLACK, 2, area);
                }
            }
        }
    }

    /// The ready screen: the logo, a tagline, a legend, how to start and
    /// the best, over the dusk above the bobbing bat.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        const BAT_ICON: [SpriteLayer; 2] = BAT[1];
        const BRICK_ICON: [SpriteLayer; 1] = [SpriteLayer::new(&BRICK, palette::STONE, (0, 0))];
        let legend = [
            Legend {
                art: Layers::new(&BAT_ICON),
                text: "FLAP UP",
            },
            Legend {
                art: Layers::new(&BRICK_ICON),
                text: "MISS THE STONE",
            },
        ];
        let title = Title {
            logo: "FLAP",
            look: palette::LOGO,
            tagline: "A BAT AT DUSK",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let card = Rect::new(area.x + 4, area.y + 4, area.w - 8, TITLE_H);
        panel(canvas, card);
        let inside = Rect::new(card.x + 3, card.y + 3, card.w - 6, card.h - 6);
        title_screen(canvas, inside, &title);
    }

    /// The pause box: PAUSED, how to go on, and the reduced-motion
    /// switch.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let (rect, motion) = layout.pause_box();
        draw_box(canvas, rect, None);
        let middle = rect.x + rect.w / 2;
        centered(canvas, "PAUSED", (middle, rect.y + 22), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        let scale = fit_scale(prompt, rect.w - 8);
        centered(canvas, prompt, (middle, rect.y + 52), WHITE, scale);
        let button = Button::new("motion", self.motion.label(), motion);
        draw_button(canvas, &button, WHITE);
    }
}

/// The height of the field's top the title screen takes: the bat bobs
/// under it.
const TITLE_H: i32 = 136;

/// A range of hills scrolled by `scroll`, about `height` px over the
/// ground, `wave` setting how wide they roll: a body and a dithered rim.
fn draw_hills(
    canvas: &mut Canvas,
    view: View,
    scroll: f32,
    height: i32,
    wave: f32,
    colors: palette::Palette,
) {
    let area = view.area;
    let ground = view.y + GROUND as i32;
    let bottom = area.y + area.h;
    let [_, body, rim] = colors;
    for column in 0..area.w {
        let u = (column as f32 + scroll) * wave;
        let rise = height as f32 + 10.0 * u.sin() + 5.0 * (u * 2.3 + 1.0).sin();
        let top = ground - rise as i32;
        let x = area.x + column;
        fill(canvas, Rect::new(x, top, 1, bottom - top), area, body);
        dither(canvas, Rect::new(x, top, 1, 2), Dither::Half, rim, area);
    }
}

/// A sandstone column: [`COLUMN`] tiles laid up from the ground (so the
/// courses do not crawl), cut at the gap, and a capital each side of it.
fn draw_column(canvas: &mut Canvas, view: View, column: &Column) {
    let area = view.area;
    let (x, _) = view.at((column.x, 0.0));
    let top = view.y + CEILING as i32;
    let gap_top = view.y + column.gap_top().round() as i32;
    let gap_bottom = view.y + column.gap_bottom().round() as i32;
    let ground = view.y + GROUND as i32;
    let tile = Sprite::new(&COLUMN);
    let (w, h) = tile.size();
    for (y0, y1) in [(top - BLEED, gap_top), (gap_bottom, ground)] {
        let part = Rect::new(x, y0, w, y1 - y0);
        let Some(clip) = sandbox_ui::pixel::paint::clip(part, area) else {
            continue;
        };
        let mut y = ground - h;
        while y > y0 - h {
            if y < y1 {
                tile.draw(canvas, (x, y), &palette::STONE, clip);
            }
            y -= h;
        }
    }
    let cap = Sprite::new(&CAP_TOP);
    cap.draw(canvas, (x - 3, gap_top - 6), &palette::SLAB, area);
    Sprite::new(&CAP_BASE).draw(canvas, (x - 3, gap_bottom), &palette::SLAB, area);
}

/// The rock roof, and the grass and soil of the ground, scrolling with
/// the columns; the grass sways.
fn draw_ground(canvas: &mut Canvas, view: View, scroll: f32, steps: u64) {
    let area = view.area;
    let ceiling = CEILING as i32;
    let ground = view.y + GROUND as i32;
    let bottom = area.y + area.h + BLEED;
    let offset = (scroll.round() as i32).rem_euclid(16);
    let (rock, soil) = (Sprite::new(&ROCK), Sprite::new(&SOIL));
    let mut x = area.x - offset - 16;
    while x < area.x + area.w + BLEED {
        rock.draw(canvas, (x, view.y + ceiling - 6), &palette::ROCK, area);
        let above = view.y + ceiling - 6 - area.y;
        if above > 0 {
            let rock_top = Rect::new(x, area.y, 16, above);
            fill(canvas, rock_top, area, palette::ROCK[1]);
        }
        let mut y = ground + 5;
        let mut row = 0;
        while y < bottom {
            let shift = if row % 2 == 1 { 8 } else { 0 };
            soil.draw(canvas, (x - shift, y), &palette::SOIL, area);
            soil.draw(canvas, (x - shift + 16, y), &palette::SOIL, area);
            y += 8;
            row += 1;
        }
        let world = (scroll.round() as i32).div_euclid(16) * 16 + x - area.x + offset;
        let tuft = beat(steps, world, SWAY_HOLD, GRASS.len());
        Sprite::new(&GRASS[tuft]).draw(canvas, (x, ground), &palette::GRASS, area);
        x += 16;
    }
}
