//! Drawing Dive: a three-layer starfield falling past with now and then a
//! shooting star, the enemies and the ship as sprites (wings beating, a
//! flickering engine), round pulsing bullets, fire blasts, the HUD and the
//! screens. Sprites come from `sprites`, colours from `palette`, the
//! shared pieces (sprites, explosions, banners, the logo) from
//! `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{BEETLE, BULLET, FLAME, LIFE_ICON, MOTH, SHIP, WASP};
use dive_core::{Enemy, POP_STEPS, SIZE};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Drift, Layer, Sprite, Starfield, banner, fill, hash, logo, outlined, sphere,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A shooting star crosses the sky once every this many steps, taking
/// `METEOR_STEPS` of them.
const METEOR_EVERY: u64 = 420;
const METEOR_STEPS: u64 = 24;
/// The gas giant drifts down this many px per step, slower than every
/// star, and comes round every `PLANET_EVERY` px.
const PLANET_SPEED: f32 = 0.03;
const PLANET_EVERY: f32 = 900.0;
const PLANET_R: i32 = 30;

/// Far, mid and near stars falling past, dimmer and slower the farther:
/// the ship is flying up through them.
const LAYERS: [Layer; 3] = [
    Layer {
        count: 48,
        speed: 0.1,
        color: master::STAR_FAR,
    },
    Layer {
        count: 24,
        speed: 0.22,
        color: master::GREY,
    },
    Layer {
        count: 10,
        speed: 0.4,
        color: master::WHITE,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: FIELD_H as i32,
    layers: &LAYERS,
    drift: Drift::Down,
};

/// An enemy's two frames and colours (before a hit shows).
pub fn enemy_art(kind: Kind) -> (&'static [[&'static str; 16]; 2], Palette) {
    match kind {
        Kind::Moth => (&MOTH, palette::MOTH),
        Kind::Wasp => (&WASP, palette::WASP),
        Kind::Beetle => (&BEETLE, palette::BEETLE),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "DIVE", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "STAGE" => self.field.stage + 1,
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
            let lit = self.phase == Phase::Paused;
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        if let Some(pad) = layout.pad {
            draw_box(canvas, pad, Some("STEER"));
            let color = if self.steering.is_empty() { DIM } else { GOLD };
            let (x, y) = center(pad);
            centered(canvas, "DRAG HERE TO STEER", (x, y - 8), color, 1);
            centered(canvas, "THE SHIP FIRES WHILE", (x, y + 8), color, 1);
            centered(canvas, "YOU TOUCH", (x, y + 20), color, 1);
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
                icon.draw(canvas, (x - width / 2 + i * 9, y - 2), &palette::SHIP, rect);
            }
        } else {
            icon.draw(canvas, (x - 14, y - 2), &palette::SHIP, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y - 1), WHITE, 1);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(canvas, layout.frame(), None);
        fill(canvas, area, area, master::SPACE);
        STARS.draw_layer(canvas, area, 0, self.steps as f32, 0.0, self.steps);
        self.draw_planet(canvas, area);
        for layer in 1..LAYERS.len() {
            STARS.draw_layer(canvas, area, layer, self.steps as f32, 0.0, self.steps);
        }
        self.draw_meteor(canvas, area);
        if self.phase == Phase::Ready {
            return;
        }
        let field = &self.field;
        for enemy in field.enemies.iter().filter(|e| e.present()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        for shot in &field.shots {
            // A bolt: white tip, sky body, darker tail.
            let rect = layout.rect(shot.rect());
            let [tail, body, tip] = palette::SHOT;
            fill(canvas, rect, area, body);
            fill(canvas, Rect::new(rect.x, rect.y, rect.w, 2), area, tip);
            let end = Rect::new(rect.x, rect.y + rect.h - 2, rect.w, 2);
            fill(canvas, end, area, tail);
        }
        let pulse = ((self.steps / 5) % 2) as usize;
        for bullet in &field.bullets {
            let rect = layout.rect(bullet.rect());
            let at = (rect.x + rect.w / 2 - 2, rect.y);
            Sprite::new(&BULLET[pulse]).draw(canvas, at, &palette::BULLET, area);
        }
        if self.phase != Phase::Over && field.respawn == 0 {
            let at = layout.to_canvas((field.ship_x - HALF, SHIP_Y - HALF));
            let flame = ((self.steps / 3) % 2) as usize;
            let below = (at.0, at.1 + SIZE as i32);
            Sprite::new(&FLAME[flame]).draw(canvas, below, &palette::FLAME, area);
            Sprite::new(&SHIP).draw(canvas, at, &palette::SHIP, area);
        }
        for pop in &field.pops {
            let (x, y) = layout.to_canvas((pop.x, pop.y));
            if let Some(points) = pop.points {
                let x = x.clamp(area.x + 12, area.x + area.w - 12);
                let text = points.to_string();
                outlined(canvas, &text, (x, y), master::GOLD, master::BLACK, 1, area);
                continue;
            }
            // The ship's own blast is big and blue-white.
            let ship = pop.y == SHIP_Y;
            let burst = Burst {
                center: (x, y),
                age: POP_STEPS.saturating_sub(pop.steps),
                steps: POP_STEPS,
                scale: if ship { 2 } else { 1 },
                speed: if ship { 1.4 } else { 1.1 },
                seed: (pop.x * 7.0 + pop.y * 13.0) as i64,
            };
            let blast = if ship { palette::ION } else { FIRE };
            blast.draw(canvas, burst, area);
        }
        if !self.sound_on {
            // Under the ship, where nothing else is drawn.
            let (x, y) = layout.to_canvas((32.0, FIELD_H - 8.0));
            outlined(canvas, "SOUND OFF", (x, y), DIM, master::BLACK, 1, area);
        }
    }

    /// An enemy: wings beating slowly in the formation, fast in flight,
    /// each on its own beat; a hit commander turns purple.
    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let beat = if enemy.state == State::Formation {
            16
        } else {
            6
        };
        let offset = enemy.column as u32 * 5 + enemy.row as u32 * 3;
        let frame = (((self.field.clock + offset) / beat) % 2) as usize;
        let (frames, mut colors) = enemy_art(enemy.kind);
        if enemy.hits > 0 && enemy.kind == Kind::Beetle {
            colors = palette::HURT;
        }
        let at = layout.to_canvas((enemy.pos.0 - HALF, enemy.pos.1 - HALF));
        Sprite::new(&frames[frame]).draw(canvas, at, &colors, area);
    }

    /// A banded gas giant drifting down far behind, now on one side, now
    /// on the other.
    fn draw_planet(&self, canvas: &mut Canvas, area: Rect) {
        let along = self.steps as f32 * PLANET_SPEED + 260.0;
        let pass = (along / PLANET_EVERY).floor() as i64;
        let y = along.rem_euclid(PLANET_EVERY) as i32 - PLANET_R;
        let x = if pass % 2 == 0 {
            64
        } else {
            FIELD_W as i32 - 70
        };
        let at = (area.x + x, area.y + y);
        sphere(canvas, at, PLANET_R, palette::PLANET, true, area);
    }

    /// Now and then a shooting star streaks down across the sky, far
    /// behind everything.
    fn draw_meteor(&self, canvas: &mut Canvas, area: Rect) {
        let pass = (self.steps / METEOR_EVERY) as i64;
        let age = self.steps % METEOR_EVERY;
        if age >= METEOR_STEPS {
            return;
        }
        let x0 = 40.0 + hash(pass, 1, 5) * (FIELD_W - 80.0);
        let y0 = 20.0 + hash(pass, 2, 5) * 120.0;
        let dir = if hash(pass, 3, 5) < 0.5 { -1.0 } else { 1.0 };
        let t = age as f32 * 4.0;
        for (k, color) in [master::WHITE, master::GREY, master::STAR_FAR]
            .into_iter()
            .enumerate()
        {
            let back = t - k as f32 * 4.0;
            if back < 0.0 {
                continue;
            }
            let x = area.x + (x0 + dir * back) as i32;
            let y = area.y + (y0 + back * 0.6) as i32;
            fill(canvas, Rect::new(x, y, 2, 1), area, color);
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
                if self.steps >= self.over_step + RESTART_STEPS {
                    lines.push(("TAP TO PLAY", DIM));
                }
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
        let rect = Rect::new(area.x + 30, area.y + 150 - height / 2, area.w - 60, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner on a band opening across the middle of the field, under
    /// the formation: indigo for a stage, gold for the bonus stage, red
    /// with stripes for a hit, green for an extra ship.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 186, 26, age, BANNER_GROW);
        let mut stripes = None;
        let colors = match text {
            "SHIP HIT" => {
                stripes = Some((master::BLACK, self.steps as i32 / 2));
                palette::PLATE_HIT
            }
            "EXTRA SHIP" => palette::PLATE_LIFE,
            _ if text.starts_with("BONUS") || text.starts_with("PERFECT") => palette::PLATE_BONUS,
            _ if text.starts_with("HITS") => palette::PLATE_BONUS,
            _ => palette::PLATE_STAGE,
        };
        banner::plate(canvas, band, colors, stripes, area);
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

    /// The ready screen: the logo, a tagline, how to start, the best score
    /// and what each enemy is worth in its slot and diving.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "DIVE",
            (middle, area.y + 40),
            6,
            &palette::LOGO,
            area,
        );
        let tagline = "THEY FORM UP. THEN THEY DIVE.";
        centered(canvas, tagline, (middle, area.y + 100), master::SKY, 1);
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, area.y + 124), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 142), DIM, 1);
        let x = middle - 76;
        let mut y = area.y + 172;
        let beat = ((self.steps / 16) % 2) as usize;
        for kind in [Kind::Beetle, Kind::Wasp, Kind::Moth] {
            let (frames, colors) = enemy_art(kind);
            Sprite::new(&frames[beat]).draw(canvas, (x, y), &colors, area);
            let text = format!("{} - {} DIVING", kind.points(false), kind.points(true));
            label(canvas, &text, (x + 26, y + 5), WHITE, 1);
            y += 26;
        }
        let (frames, _) = enemy_art(Kind::Beetle);
        Sprite::new(&frames[beat]).draw(canvas, (x, y), &palette::HURT, area);
        label(canvas, "BEETLES TAKE TWO HITS", (x + 26, y + 5), DIM, 1);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    let frames = |all: &'static [[&'static str; 16]; 2]| all.iter().map(|f| &f[..]).collect();
    vec![
        ("MOTH", frames(&MOTH)),
        ("WASP", frames(&WASP)),
        ("BEETLE", frames(&BEETLE)),
        ("SHIP", vec![&SHIP[..]]),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("BULLET", BULLET.iter().map(|f| &f[..]).collect()),
        ("LIFE_ICON", vec![&LIFE_ICON[..]]),
    ]
}
