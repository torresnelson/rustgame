//! Drawing Rocks: deep space with a nebula, a dim planet and drifting
//! stars; rocks tumbling through hand-drawn frames picked by their turn
//! in the rules; the ship in one of its 32 drawn headings with its
//! flame; sized dust and fire blasts, pop-ups, the shake and the gated
//! flash; the HUD and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces (layers, blasts, banners, the title
//! and game over screens, juice) from `sandbox_ui`; everything on the
//! field is clipped to it. Nothing is turned or scaled at run time.

use std::f32::consts::TAU;

use super::*;
use crate::palette;
use crate::sprites::{self, FLAME, LIFE_ICON, SHOT};
use sandbox_ui::attract;
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, RETRO_FIRE, draw_sized};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::sprite::{Layers, Look, SpriteLayer, frame};
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, outlined, ring, sphere,
};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, centered, draw_box, draw_sound_button, game_over,
    label, stat_box, title_screen,
};
use sandbox_ui::{Rgb, juice::Popups, widgets};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// How far the flame sits behind the ship's middle, px.
const FLAME_BACK: f32 = 8.0;

/// Far, mid and near stars drifting slowly left, dimmer the farther.
const LAYERS: [Layer; 3] = [
    Layer {
        count: 56,
        speed: 0.02,
        color: master::STAR_FAR,
    },
    Layer {
        count: 26,
        speed: 0.05,
        color: master::GREY,
    },
    Layer {
        count: 10,
        speed: 0.1,
        color: master::WHITE,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: FIELD_H as i32,
    layers: &LAYERS,
    drift: Drift::Left,
};

/// The nebula: puffs of gas (centre and radii in field px), drawn as
/// dithered haze round a denser violet heart.
const NEBULA: [(f32, f32, f32, f32); 6] = [
    (250.0, 78.0, 58.0, 24.0),
    (292.0, 104.0, 46.0, 28.0),
    (214.0, 108.0, 38.0, 18.0),
    (318.0, 66.0, 30.0, 16.0),
    (84.0, 226.0, 52.0, 18.0),
    (120.0, 244.0, 34.0, 14.0),
];
/// The far planet's middle (field px) and radius.
const PLANET_AT: (i32, i32) = (56, 46);
const PLANET_R: i32 = 12;

/// Steps a rock's dust cloud lasts at most; the ship's fire lasts twice
/// that.
pub const BOOM_STEPS: u32 = 24;

/// The size, colours and length of a blast.
fn boom_look(kind: Option<Size>) -> (BlastSize, &'static BlastTones, u32) {
    match kind {
        Some(Size::Large) => (BlastSize::Large, &palette::DUST, BOOM_STEPS),
        Some(Size::Medium) => (BlastSize::Medium, &palette::DUST, BOOM_STEPS - 4),
        Some(Size::Small) => (BlastSize::Small, &palette::DUST, BOOM_STEPS - 8),
        None => (BlastSize::Large, &RETRO_FIRE, 2 * BOOM_STEPS),
    }
}

/// Where the field's things land on the canvas: the field's top-left
/// (moved by a shake) and the field itself, which clips them.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    fn at(&self, point: Vec2) -> (i32, i32) {
        (
            self.origin.0 + point.x.floor() as i32,
            self.origin.1 + point.y.floor() as i32,
        )
    }
}

/// The frame of `count` that shows a turn of `angle` radians.
pub fn turn_frame(angle: f32, count: usize) -> usize {
    ((angle.rem_euclid(TAU) / TAU * count as f32).round() as usize) % count
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave,
                _ => {
                    stat_box(canvas, rect, name, "");
                    self.draw_lives(canvas, rect);
                    continue;
                }
            };
            stat_box(canvas, rect, name, &value.to_string());
        }
        if self.input != InputKind::Touch {
            for (i, line) in layout.help.iter().enumerate() {
                let (x, y) = layout.help_pos;
                label(canvas, line, (x, y + i as i32 * 18), DIM, 2);
            }
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.pressed(button.action);
            draw_box(canvas, button.rect, None);
            let color = if lit { GOLD } else { master::WHITE };
            centered(canvas, button.label, center(button.rect), color, 2);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Ships left as small ships (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        let icon = Sprite::new(&LIFE_ICON);
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                icon.draw(canvas, (x - width / 2 + i * 9, y), &palette::SHIP, rect);
            }
        } else {
            icon.draw(canvas, (x - 20, y), &palette::SHIP, rect);
            label(
                canvas,
                &format!("x{lives}"),
                (x - 8, y - 2),
                master::WHITE,
                2,
            );
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        fill(canvas, area, area, master::SPACE);
        draw_backdrop(canvas, area, self.steps);
        if self.phase == Phase::Ready && !self.demo() {
            return;
        }
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + dx, area.y + dy),
            area,
        };
        let field = &self.field;
        for rock in &field.rocks {
            draw_rock(canvas, view, rock);
        }
        for boom in &self.booms {
            let (size, tones, steps) = boom_look(boom.kind);
            let age = self.steps.saturating_sub(boom.step) as u32;
            let at = view.at(boom.pos);
            draw_sized(canvas, size, tones, at, (age, steps), boom.seed, area);
        }
        for spark in &field.sparks {
            let (x, y) = view.at(spark.pos);
            let (color, size) = match spark.life {
                20.. => (master::WHITE, 2),
                12.. => (master::GOLD, 2),
                6.. => (master::SCARLET, 1),
                _ => (master::RUST, 1),
            };
            fill(canvas, Rect::new(x, y, size, size), area, color);
        }
        let shot = Sprite::new(&SHOT[frame(self.steps, 4, 2)]);
        for s in &field.shots {
            let (x, y) = view.at(s.pos);
            shot.draw(canvas, (x - 2, y - 2), &palette::SHOT, area);
        }
        if let Some(ship) = &field.ship {
            // A shielded ship blinks.
            let hidden = ship.shield > 0 && (ship.shield / 6).is_multiple_of(2);
            if !hidden {
                self.draw_ship(canvas, view, ship);
            }
        }
        if self.phase == Phase::Playing || self.demo() {
            self.draw_popups(canvas, view);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
        if !self.sound_on {
            let at = (area.x + 60, area.y + area.h - 12);
            outlined(canvas, "SOUND OFF", at, DIM, master::BLACK, 2, area);
        }
    }

    /// The points of broken rocks, rising where they broke (born in
    /// field px, drawn in canvas px).
    fn draw_popups(&self, canvas: &mut Canvas, view: View) {
        let mut shown: Popups<POPUPS> = Popups::new();
        for popup in self.popups.live(self.steps) {
            let mut popup = *popup;
            popup.at = (popup.at.0 + view.origin.0, popup.at.1 + view.origin.1);
            shown.push(popup);
        }
        shown.draw(canvas, view.area, self.steps, self.motion);
    }

    /// The ship in its drawn heading nearest the rules' angle, keyed, its
    /// flame flickering behind it while it thrusts, a ring round it while
    /// shielded; again across each edge it overlaps.
    fn draw_ship(&self, canvas: &mut Canvas, view: View, ship: &Ship) {
        let pose = Layers::new(sprites::SHIP[turn_frame(ship.angle, sprites::SHIP.len())]);
        let (w, h) = pose.size();
        let flame = Sprite::new(&FLAME[frame(self.steps, 3, 2)]);
        let (fw, fh) = flame.size();
        for at in copies(ship.pos, w as f32) {
            if ship.thrusting {
                let (x, y) = view.at(at - ship.heading() * FLAME_BACK);
                let top_left = (x - fw / 2, y - fh / 2);
                flame.draw_keyed(canvas, top_left, &palette::FLAME, master::BLACK, view.area);
            }
            let (x, y) = view.at(at);
            let top_left = (x - w / 2, y - h / 2);
            pose.draw_keyed(canvas, top_left, Look::PLAIN, master::BLACK, view.area);
            if ship.shield > 0 {
                ring(canvas, (x, y), 14, 1, palette::SHIELD[1], view.area);
                ring(canvas, (x, y), 13, 1, palette::SHIELD[0], view.area);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        match self.phase {
            Phase::Ready if self.demo() => {
                attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
            }
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let ready = self.steps >= self.over_step + RESTART_STEPS;
                let over = Over {
                    score: u64::from(self.field.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: if ready {
                        Prompt::restart(self.input)
                    } else {
                        ""
                    },
                    step: self.steps,
                };
                let (w, h) = over.size();
                let rect = Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h);
                game_over(canvas, rect, &over);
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
            }
        }
    }

    /// The pause box: PAUSED, how to go on, and the reduced-motion switch.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let rect = Rect::new(middle - 116, area.y + area.h / 2 - 62, 232, 120);
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        centered(canvas, prompt, (middle, rect.y + 44), master::WHITE, 2);
        let button = self.motion_button(layout);
        draw_box(canvas, button, None);
        let text = match self.input {
            InputKind::Keys => format!("R {}", self.motion.label()),
            _ => self.motion.label().to_string(),
        };
        centered(canvas, &text, center(button), master::WHITE, 2);
    }

    /// A banner on a band opening across the upper field: deep blue for a
    /// wave, green for an extra ship.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 40, 26, age, BANNER_GROW);
        let colors = if text == "EXTRA SHIP" {
            palette::PLATE_LIFE
        } else {
            palette::PLATE_WAVE
        };
        banner::plate(canvas, band, colors, None, area);
        if open {
            let middle = area.x + area.w / 2;
            outlined(
                canvas,
                text,
                (middle, band.y + 12),
                GOLD,
                master::BLACK,
                2,
                area,
            );
        }
    }

    /// The ready screen: the logo, a tagline, what each size of rock is
    /// worth (each tumbling) and the extra ship, how to start, the best.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let tumble = |frames: &'static [&'static [SpriteLayer<'static>]], lag: u64| {
            Layers::new(frames[frame(self.steps + lag, 6, frames.len())])
        };
        let legend = [
            Legend {
                art: tumble(&sprites::ROCK_LARGE, 0),
                text: "20 POINTS",
            },
            Legend {
                art: tumble(&sprites::ROCK_MEDIUM, 20),
                text: "50 POINTS",
            },
            Legend {
                art: tumble(&sprites::ROCK_SMALL, 40),
                text: "100 POINTS",
            },
            Legend {
                art: Layers::new(&sprites::LIFE),
                text: "SHIP EVERY 10000",
            },
        ];
        // A dark card under the words, so no star sits behind a letter.
        let card = Rect::new(area.x + 16, area.y + 6, area.w - 32, area.h - 12);
        widgets::panel(canvas, card);
        let title = Title {
            logo: "ROCKS",
            look: palette::LOGO,
            tagline: "BREAK UP THE BELT",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let inside = Rect::new(card.x + 4, card.y + 4, card.w - 8, card.h - 8);
        title_screen(canvas, inside, &title);
    }
}

/// Deep space: a dithered nebula, the far stars, a dim planet, then the
/// nearer stars, all drifting so slowly that the belt stays in front.
fn draw_backdrop(canvas: &mut Canvas, area: Rect, steps: u64) {
    let travel = steps as f32;
    nebula(canvas, area);
    STARS.draw_layer(canvas, area, 0, travel, 0.0, steps);
    let planet = (area.x + PLANET_AT.0, area.y + PLANET_AT.1);
    sphere(canvas, planet, PLANET_R, palette::PLANET, true, area);
    for layer in 1..LAYERS.len() {
        STARS.draw_layer(canvas, area, layer, travel, 0.0, steps);
    }
}

/// The nebula: each puff a dusk haze dithered at its edge round a violet
/// heart, also dithered where it fades.
fn nebula(canvas: &mut Canvas, area: Rect) {
    let levels: [(f32, Rgb, Option<Dither>); 4] = [
        (1.3, master::DUSK, Some(Dither::Half)),
        (1.0, master::DUSK, None),
        (0.65, master::DEEP_VIOLET, Some(Dither::Half)),
        (0.4, master::DEEP_VIOLET, None),
    ];
    for (scale, color, level) in levels {
        for &(cx, cy, rx, ry) in &NEBULA {
            let (rx, ry) = (rx * scale, ry * scale);
            for y in (cy - ry).ceil() as i32..(cy + ry) as i32 {
                let dy = (y as f32 + 0.5 - cy) / ry;
                let half = rx * (1.0 - dy * dy).max(0.0).sqrt();
                let x0 = (cx - half).round() as i32;
                let row = Rect::new(area.x + x0, area.y + y, (2.0 * half).round() as i32, 1);
                match level {
                    Some(level) => dither(canvas, row, level, color, area),
                    None => fill(canvas, row, area, color),
                }
            }
        }
    }
}

/// A rock in its tumble frame (from its turn in the rules), keyed, its
/// art centred on its place; again across each edge it overlaps.
fn draw_rock(canvas: &mut Canvas, view: View, rock: &rocks_core::Rock) {
    let frames = sprites::rock(rock.size);
    let actor = Layers::new(frames[turn_frame(rock.angle, frames.len())]);
    let (w, h) = actor.size();
    for at in copies(rock.pos, w as f32 / 2.0 + 1.0) {
        let (x, y) = view.at(at);
        actor.draw_keyed(
            canvas,
            (x - w / 2, y - h / 2),
            Look::PLAIN,
            master::BLACK,
            view.area,
        );
    }
}

/// Where to draw something at `pos` reaching `reach` px around it: once,
/// plus again across each edge it overlaps, so it wraps smoothly.
pub fn copies(pos: Vec2, reach: f32) -> Vec<Vec2> {
    let shifts = |at: f32, size: f32| {
        let mut shifts = vec![0.0];
        if at - reach < 0.0 {
            shifts.push(size);
        }
        if at + reach > size {
            shifts.push(-size);
        }
        shifts
    };
    let (xs, ys) = (shifts(pos.x, FIELD_W), shifts(pos.y, FIELD_H));
    xs.iter()
        .flat_map(|&dx| ys.iter().map(move |&dy| pos + Vec2::new(dx, dy)))
        .collect()
}
