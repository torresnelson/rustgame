//! Drawing Swarm: a night sky with drifting stars over dark hills, a
//! grassy ground line, shelters of crumbling bricks, the creatures and
//! the cannon as sprites, acid splashes and fire blasts, the HUD and the
//! screens. Sprites come from `sprites`, colours from `palette`, the
//! shared pieces (sprites, explosions, banners, the logo) from
//! `sandbox_ui::pixel`; everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{BEETLE, BLOB, BOMB, CANNON, FLYER, LIFE_ICON, MOTH};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, hash, logo, outlined,
};
use swarm_core::{POP_STEPS, Shelter};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;

/// Far, mid and near stars drifting slowly down, dimmer the farther.
const LAYERS: [Layer; 3] = [
    Layer {
        count: 50,
        speed: 0.03,
        color: master::STAR_FAR,
    },
    Layer {
        count: 24,
        speed: 0.07,
        color: master::GREY,
    },
    Layer {
        count: 9,
        speed: 0.12,
        color: master::WHITE,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: GROUND_Y as i32,
    layers: &LAYERS,
    drift: Drift::Down,
};

/// A creature's two frames and colours.
pub fn creature_art(kind: Kind) -> (&'static [[&'static str; 16]; 2], Palette) {
    match kind {
        Kind::Moth => (&MOTH, palette::MOTH),
        Kind::Beetle => (&BEETLE, palette::BEETLE),
        Kind::Blob => (&BLOB, palette::BLOB),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "SWARM", (x, y - 14), 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave + 1,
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
            let color = if self.lit(button.action) { GOLD } else { WHITE };
            draw_button(canvas, button, color);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Cannons left as small cannons (one and a count when they do not
    /// fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 11;
        let icon = Sprite::new(&LIFE_ICON);
        if lives <= fit {
            let width = lives * 11 - 2;
            for i in 0..lives {
                icon.draw(
                    canvas,
                    (x - width / 2 + i * 11, y - 1),
                    &palette::CANNON,
                    rect,
                );
            }
        } else {
            icon.draw(canvas, (x - 16, y - 1), &palette::CANNON, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y - 1), WHITE, 1);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        fill(canvas, area, area, master::SPACE);
        let sky = Rect::new(area.x, area.y, area.w, GROUND_Y as i32);
        STARS.draw(canvas, sky, self.steps as f32, 0.0, self.steps);
        draw_hills(canvas, layout);
        draw_ground(canvas, layout);
        let field = &self.field;
        for shelter in &field.shelters {
            draw_shelter(canvas, layout, shelter);
        }
        if self.phase != Phase::Ready {
            let frame = usize::from(field.frame);
            for creature in field.creatures.iter().filter(|c| c.alive) {
                let (frames, colors) = creature_art(creature.kind);
                let at = field.creature_rect(creature);
                let at = layout.to_canvas((at.x, at.y));
                Sprite::new(&frames[frame]).draw(canvas, at, &colors, area);
            }
        }
        if let Some(flyer) = field.flyer {
            let lights = ((self.steps / 6) % 2) as usize;
            let at = layout.to_canvas((flyer.x, FLYER_Y));
            Sprite::new(&FLYER[lights]).draw(canvas, at, &palette::FLYER, area);
        }
        for shot in &field.shots {
            // A bolt: white tip, sky body, darker tail.
            let rect = layout.rect(shot_rect(shot));
            let [tail, body, tip] = palette::SHOT;
            fill(canvas, rect, area, body);
            fill(canvas, Rect::new(rect.x, rect.y, rect.w, 2), area, tip);
            let end = Rect::new(rect.x, rect.y + rect.h - 3, rect.w, 3);
            fill(canvas, end, area, tail);
        }
        let flicker = ((self.steps / 4) % 2) as usize;
        for bomb in &field.bombs {
            let at = bomb_rect(bomb);
            let at = layout.to_canvas((at.x, at.y));
            Sprite::new(&BOMB[flicker]).draw(canvas, at, &palette::BOMB, area);
        }
        if field.respawn == 0 && self.phase != Phase::Over {
            let at = layout.to_canvas((field.cannon_x, CANNON_Y));
            Sprite::new(&CANNON).draw(canvas, at, &palette::CANNON, area);
        }
        for pop in &field.pops {
            let (x, y) = layout.to_canvas((pop.x, pop.y));
            match pop.points {
                Some(points) => {
                    let x = x.clamp(area.x + 12, area.x + area.w - 12);
                    let text = points.to_string();
                    outlined(canvas, &text, (x, y), master::GOLD, master::BLACK, 1, area);
                }
                None => {
                    // The cannon goes up in a big fire blast, a creature
                    // or a bomb in an acid splash.
                    let cannon = pop.y >= CANNON_Y;
                    let burst = Burst {
                        center: (x, y),
                        age: POP_STEPS.saturating_sub(pop.steps),
                        steps: POP_STEPS,
                        scale: if cannon { 2 } else { 1 },
                        speed: if cannon { 1.4 } else { 0.9 },
                        seed: (pop.x * 7.0 + pop.y * 13.0) as i64,
                    };
                    let blast = if cannon { FIRE } else { palette::SPLAT };
                    blast.draw(canvas, burst, area);
                }
            }
        }
        if !self.sound_on {
            // Under the ground line, where nothing moves.
            let (_, ground) = layout.to_canvas((0.0, GROUND_Y));
            let at = (area.x + 32, ground + 9);
            outlined(canvas, "SOUND OFF", at, DIM, master::BLACK, 1, area);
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

    /// A banner on a band opening above the shelters: teal for a wave,
    /// green for an extra life, red with stripes for a hit.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let y = area.y + (CANNON_Y - CANNON_H * 9.0) as i32;
        let (band, open) = banner::opening(area, y, 26, age, BANNER_GROW);
        let (colors, stripes) = match text {
            "EXTRA LIFE" => (palette::PLATE_LIFE, None),
            "CANNON HIT" => (
                palette::PLATE_HIT,
                Some((master::BLACK, self.steps as i32 / 2)),
            ),
            _ => (palette::PLATE_WAVE, None),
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
    /// and what each creature is worth, over the empty field.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "SWARM",
            (middle, area.y + 40),
            5,
            &palette::LOGO,
            area,
        );
        centered(
            canvas,
            "HOLD THE LINE",
            (middle, area.y + 92),
            master::MINT,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, area.y + 116), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 134), DIM, 1);
        let x = middle - 60;
        let mut y = area.y + 164;
        let beat = ((self.steps / 30) % 2) as usize;
        for kind in [Kind::Moth, Kind::Beetle, Kind::Blob] {
            let (frames, colors) = creature_art(kind);
            Sprite::new(&frames[beat]).draw(canvas, (x + 4, y), &colors, area);
            let text = format!("{} POINTS", kind.points());
            label(canvas, &text, (x + 40, y + 5), WHITE, 1);
            y += 26;
        }
        let lights = ((self.steps / 6) % 2) as usize;
        Sprite::new(&FLYER[lights]).draw(canvas, (x, y), &palette::FLYER, area);
        label(canvas, "? BONUS", (x + 40, y + 5), GOLD, 1);
    }
}

/// Two ridges of dark hills on the horizon behind the ground line, the
/// far one dithered at its crest.
fn draw_hills(canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let (_, ground) = layout.to_canvas((0.0, GROUND_Y));
    let [far, near] = palette::HILLS;
    for x in (0..FIELD_W as i32).step_by(2) {
        let t = x as f32;
        let high = 30.0 + 12.0 * (t * 0.021).sin() + 6.0 * (t * 0.067 + 1.3).sin();
        let low = 12.0 + 6.0 * (t * 0.043 + 2.0).sin() + 3.0 * (t * 0.13).sin();
        let (high, low) = (high as i32, low as i32);
        let column = |top: i32| Rect::new(area.x + x, ground - top, 2, top);
        dither(
            canvas,
            Rect::new(area.x + x, ground - high - 2, 2, 2),
            Dither::Half,
            far,
            area,
        );
        fill(canvas, column(high), area, far);
        fill(canvas, column(low), area, near);
    }
}

/// The ground under the cannon: a lit line of grass, then dark soil with
/// a few pebbles (placed by a steady hash, so it never flickers).
fn draw_ground(canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas((0.0, GROUND_Y));
    let w = area.w;
    let [dark, mid, light] = palette::GRASS;
    let [_, soil, pebble] = palette::SOIL;
    fill(canvas, Rect::new(x, y, w, area.y + area.h - y), area, soil);
    fill(canvas, Rect::new(x, y, w, 1), area, light);
    fill(canvas, Rect::new(x, y + 1, w, 2), area, mid);
    dither(canvas, Rect::new(x, y + 3, w, 1), Dither::Half, mid, area);
    fill(canvas, Rect::new(x, y + 3, w, 1), area, dark);
    dither(canvas, Rect::new(x, y + 3, w, 2), Dither::Half, mid, area);
    for k in 0..24 {
        let px = (hash(k, 1, 17) * w as f32) as i32;
        let py = 6 + (hash(k, 2, 17) * 9.0) as i32;
        fill(canvas, Rect::new(x + px, y + py, 2, 1), area, pebble);
    }
}

/// A shelter in bricks: each 2 px cell of the rules shows its part of a
/// brick (lit top and left edges, dark mortar), and a cell whose
/// neighbour above or below has crumbled away shows a lit or dark edge
/// there. Drawn row by row in runs of one colour.
fn draw_shelter(canvas: &mut Canvas, layout: &Layout, shelter: &Shelter) {
    let area = layout.field_rect();
    let (ox, oy) = layout.to_canvas((shelter.x, shelter.y));
    let px = PX as i32;
    let [mortar, brick, lit] = palette::BRICK;
    let solid = |column: usize, row: Option<usize>| {
        row.is_some_and(|r| r < SHELTER_ROWS && shelter.solid(column, r))
    };
    for y in 0..SHELTER_ROWS as i32 * px {
        let row = (y / px) as usize;
        let (top, bottom) = (y % px == 0, y % px == px - 1);
        let mut run: Option<(i32, Rgb)> = None;
        for x in 0..=SHELTER_COLUMNS as i32 * px {
            let column = (x / px) as usize;
            let color = (column < SHELTER_COLUMNS && shelter.solid(column, row)).then(|| {
                // Bricks 8 x 4 px, every other course shifted half a brick.
                let bx = (x + (y / 4 % 2) * 4) % 8;
                if top && !solid(column, row.checked_sub(1)) {
                    lit
                } else if (bottom && !solid(column, Some(row + 1))) || y % 4 == 3 || bx == 7 {
                    mortar
                } else if y % 4 == 0 || bx == 0 {
                    lit
                } else {
                    brick
                }
            });
            match (run, color) {
                (Some((_, c)), Some(color)) if c == color => {}
                _ => {
                    if let Some((start, c)) = run {
                        fill(canvas, Rect::new(ox + start, oy + y, x - start, 1), area, c);
                    }
                    run = color.map(|c| (x, c));
                }
            }
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    let frames = |all: &'static [[&'static str; 16]; 2]| all.iter().map(|f| &f[..]).collect();
    vec![
        ("MOTH", frames(&MOTH)),
        ("BEETLE", frames(&BEETLE)),
        ("BLOB", frames(&BLOB)),
        ("CANNON", vec![&CANNON[..]]),
        ("LIFE_ICON", vec![&LIFE_ICON[..]]),
        ("FLYER", FLYER.iter().map(|f| &f[..]).collect()),
        ("BOMB", BOMB.iter().map(|f| &f[..]).collect()),
    ]
}
