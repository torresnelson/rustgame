//! Drawing Garden: the night soil with grass tufts, the furrowed patch
//! behind its fence, the toadstools in the wave's colours (four damage
//! stages, purple when poisoned), the vine worm, the cricket, beetle and
//! snail, the gnome-bot and its seeds, the bursts, the HUD and the
//! screens. Sprites come from `sprites`, colours from `palette`, the shared
//! pieces (sprites, explosions, banners, the logo) from `sandbox_ui::pixel`;
//! everything on the field is clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    BEETLE, BOT, CAP, CRICKET, EYES, FLOWER, HEAD, LIFE_ICON, SEGMENT, SHELL, SNAIL, STEM,
};
use garden_core::{CELL, Crawler, Mushroom, POP_STEPS, PopKind, ROWS, ZONE_TOP, ZONE_TOP_ROW};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Look, Sprite, banner, dither, fill, frame, hash, logo, outlined,
};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_sound_button, label,
};
use sandbox_ui::{Canvas, Rgb};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Fence posts along the top of the patch are this far apart.
const POST_GAP: i32 = 24;

/// Draw `rows` at a field position, flipped if `flip`, clipped to `area`.
fn sprite(
    canvas: &mut Canvas,
    rows: &[&str],
    at: (i32, i32),
    colors: &Palette,
    flip: bool,
    area: Rect,
) {
    let look = if flip { Look::FLIP_X } else { Look::PLAIN };
    Sprite::new(rows).draw_as(canvas, at, colors, look, area);
}

/// A toadstool with `hp` hits left in the given cap colours.
pub fn draw_mushroom(
    canvas: &mut Canvas,
    at: (i32, i32),
    mushroom: Mushroom,
    caps: Palette,
    area: Rect,
) {
    let stage = (mushroom.hp.clamp(1, 4) - 1) as usize;
    let caps = if mushroom.poisoned {
        palette::POISON
    } else {
        caps
    };
    Sprite::new(&CAP[stage]).draw(canvas, at, &caps, area);
    Sprite::new(&STEM[stage]).draw(canvas, at, &palette::STEM, area);
}

/// The worm's head facing `dir` (+1 right), with its flower and eyes.
fn draw_head(canvas: &mut Canvas, at: (i32, i32), dir: i32, area: Rect) {
    let flip = dir < 0;
    sprite(canvas, &HEAD, at, &palette::BULB, flip, area);
    sprite(canvas, &FLOWER, at, &palette::FLOWER, flip, area);
    sprite(canvas, &EYES, at, &palette::EYES, flip, area);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some((x, y)) = layout.title_pos {
            logo(canvas, "GARDEN", (x, y), 3, &palette::LOGO, whole);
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
        let (x, y) = layout.help_pos;
        if layout.title_pos.is_some() {
            for (i, line) in layout.help.iter().enumerate() {
                label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
            }
        } else {
            for line in layout.help {
                centered(canvas, line, (x, y), DIM, 1);
            }
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            draw_box(canvas, button.rect, None);
            let text = match (self.phase, button.label) {
                (Phase::Paused, "II") => ">",
                (Phase::Paused, _) => "GO ON",
                _ => button.label,
            };
            centered(canvas, text, center(button.rect), WHITE, 2);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// Bots left as small bots (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.field.lives as i32;
        let (x, y) = center(rect);
        let fit = (rect.w - 8) / 9;
        let icon = Sprite::new(&LIFE_ICON);
        if lives <= fit {
            let width = lives * 9 - 2;
            for i in 0..lives {
                icon.draw(canvas, (x - width / 2 + i * 9, y - 2), &palette::BOT, rect);
            }
        } else {
            icon.draw(canvas, (x - 16, y - 2), &palette::BOT, rect);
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
        draw_soil(canvas, area);
        let field = &self.field;
        let caps = palette::caps(field.wave);
        for (cell, mushroom) in field.mushrooms.iter() {
            let at = layout.to_canvas((cell.0 as f32 * CELL, cell.1 as f32 * CELL));
            draw_mushroom(canvas, at, mushroom, caps, area);
        }
        if self.phase != Phase::Ready {
            for crawler in &field.crawlers {
                self.draw_crawler(canvas, layout, crawler);
            }
        }
        if let Some(crosser) = field.crosser {
            let rect = crosser.rect();
            let at = layout.to_canvas((rect.x, rect.y));
            let flip = crosser.dir < 0.0;
            let slide = frame(self.steps, 16, 2);
            sprite(canvas, &SNAIL[slide], at, &palette::SNAIL, flip, area);
            sprite(canvas, &SHELL, at, &palette::SHELL, flip, area);
        }
        if let Some(dropper) = field.dropper {
            let at = layout.to_canvas((dropper.x, dropper.y));
            let wings = frame(self.steps, 3, 2);
            Sprite::new(&BEETLE[wings]).draw(canvas, at, &palette::BEETLE, area);
        }
        if let Some(jumper) = field.jumper {
            let at = layout.to_canvas((jumper.x, jumper.y));
            let legs = usize::from(jumper.vy < 0.0);
            let flip = jumper.vx < 0.0;
            sprite(canvas, &CRICKET[legs], at, &palette::CRICKET, flip, area);
        }
        if let Some(rect) = field.shot_rect() {
            // A seed: white tip, gold body, brown tail.
            let (x, y) = layout.to_canvas((rect.x, rect.y));
            let (w, h) = (rect.w as i32, rect.h as i32);
            let [tail, body, tip] = palette::SEED;
            fill(canvas, Rect::new(x, y, w, h), area, body);
            fill(canvas, Rect::new(x, y, w, 2), area, tip);
            fill(canvas, Rect::new(x, y + h - 2, w, 2), area, tail);
        }
        if field.respawn == 0 && self.phase != Phase::Over {
            let at = layout.to_canvas(field.shooter);
            Sprite::new(&BOT).draw(canvas, at, &palette::BOT, area);
        }
        for pop in &field.pops {
            let (x, y) = layout.to_canvas((pop.x, pop.y));
            let age = POP_STEPS.saturating_sub(pop.steps);
            let seed = (pop.x * 7.0 + pop.y * 13.0) as i64;
            match pop.kind {
                PopKind::Creature(points) => {
                    let x = x.clamp(area.x + 16, area.x + area.w - 16);
                    let text = points.to_string();
                    outlined(canvas, &text, (x, y), master::GOLD, master::BLACK, 1, area);
                }
                PopKind::Segment => {
                    let burst = Burst {
                        center: (x, y),
                        age,
                        steps: POP_STEPS,
                        scale: 1,
                        speed: 0.8,
                        seed,
                    };
                    palette::LEAVES.draw(canvas, burst, area);
                }
                PopKind::Shooter => {
                    let burst = Burst {
                        center: (x, y),
                        age,
                        steps: POP_STEPS,
                        scale: 2,
                        speed: 1.4,
                        seed,
                    };
                    FIRE.draw(canvas, burst, area);
                }
            }
        }
        if !self.sound_on {
            let at = (area.x + 34, area.y + 8);
            outlined(canvas, "SOUND OFF", at, DIM, master::BLACK, 1, area);
        }
    }

    /// Every segment where it glides, the body stepping on little legs
    /// out of time with its neighbours, the head with its flower.
    fn draw_crawler(&self, canvas: &mut Canvas, layout: &Layout, crawler: &Crawler) {
        let area = layout.field_rect();
        for i in (0..crawler.segments.len()).rev() {
            let at = layout.to_canvas(crawler.segment_pos(i));
            if i == 0 {
                draw_head(canvas, at, crawler.dir, area);
            } else {
                let step = frame(self.steps + i as u64 * 4, 8, 2);
                Sprite::new(&SEGMENT[step]).draw(canvas, at, &palette::VINE, area);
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
        let rect = Rect::new(area.x + 24, area.y + 140 - height / 2, area.w - 48, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner on a band opening across the upper middle of the field:
    /// green for a wave, gold for an extra life, red with stripes when the
    /// bot is down.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 110, 26, age, BANNER_GROW);
        let (colors, stripes) = match text {
            "EXTRA LIFE" => (palette::PLATE_LIFE, None),
            "BOT DOWN" => (
                palette::PLATE_HIT,
                Some((master::BLACK, self.steps as i32 / 2)),
            ),
            _ => (palette::PLATE_WAVE, None),
        };
        banner::plate(canvas, band, colors, stripes, area);
        if open {
            let middle = area.x + area.w / 2;
            let at = (middle, band.y + 12);
            outlined(canvas, text, at, GOLD, master::BLACK, 2, area);
        }
    }

    /// The ready screen: the logo, a tagline, how to start, the best score
    /// and who is who, on a panel over the toadstools.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 14, area.y + 22, area.w - 28, 236);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "GARDEN",
            (middle, panel.y + 18),
            5,
            &palette::LOGO,
            area,
        );
        let tagline = "GUARD THE VEGETABLE PATCH";
        centered(canvas, tagline, (middle, panel.y + 70), master::LEAF, 1);
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, panel.y + 92), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 110), DIM, 1);
        let x = panel.x + 22;
        let mut y = panel.y + 132;
        let step = frame(self.steps, 8, 2);
        Sprite::new(&SEGMENT[step]).draw(canvas, (x + 2, y), &palette::VINE, area);
        draw_head(canvas, (x + 14, y), -1, area);
        label(canvas, "WORM: HEAD 100, BODY 10", (x + 34, y + 3), WHITE, 1);
        y += 24;
        let legs = frame(self.steps, 20, 2);
        Sprite::new(&CRICKET[legs]).draw(canvas, (x + 6, y + 1), &palette::CRICKET, area);
        label(canvas, "CRICKET: UP TO 1000", (x + 34, y + 3), WHITE, 1);
        y += 24;
        let wings = frame(self.steps, 3, 2);
        Sprite::new(&BEETLE[wings]).draw(canvas, (x + 9, y), &palette::BEETLE, area);
        label(canvas, "BEETLE 200: PLANTS", (x + 34, y + 3), WHITE, 1);
        y += 24;
        let slide = frame(self.steps, 16, 2);
        Sprite::new(&SNAIL[slide]).draw(canvas, (x + 6, y + 1), &palette::SNAIL, area);
        Sprite::new(&SHELL).draw(canvas, (x + 6, y + 1), &palette::SHELL, area);
        label(canvas, "SNAIL 1000: POISONS", (x + 34, y + 3), WHITE, 1);
    }
}

/// The ground: dark soil with steady grass tufts and pebbles over the
/// field, then the patch's furrows behind a little fence.
fn draw_soil(canvas: &mut Canvas, area: Rect) {
    let [earth, furrow, pebble] = palette::SOIL;
    let [tuft_dark, tuft] = palette::TUFT;
    fill(canvas, area, area, earth);
    let zone = ZONE_TOP as i32;
    for k in 0..48 {
        let x = area.x + (hash(k, 1, 29) * (area.w - 4) as f32) as i32;
        let y = area.y + (hash(k, 2, 29) * (zone - 8) as f32) as i32;
        if k % 3 == 0 {
            fill(canvas, Rect::new(x, y, 2, 1), area, furrow);
        } else {
            // A tuft: three blades, the middle one taller.
            fill(canvas, Rect::new(x, y + 1, 1, 2), area, tuft_dark);
            fill(canvas, Rect::new(x + 1, y, 1, 3), area, tuft);
            fill(canvas, Rect::new(x + 2, y + 1, 1, 2), area, tuft_dark);
        }
    }
    // The patch: a row of furrows per cell row, lit along the top.
    for row in ZONE_TOP_ROW..ROWS {
        let y = area.y + row * CELL as i32;
        let band = Rect::new(area.x, y + 3, area.w, CELL as i32 - 5);
        dither(canvas, band, Dither::Quarter, furrow, area);
        fill(canvas, Rect::new(area.x, y + 2, area.w, 1), area, furrow);
    }
    for k in 0..16 {
        let x = area.x + (hash(k, 3, 31) * (area.w - 2) as f32) as i32;
        let y = area.y + zone + 4 + (hash(k, 4, 31) * (area.h - zone - 8) as f32) as i32;
        fill(canvas, Rect::new(x, y, 1, 1), area, pebble);
    }
    // The fence: a rail and posts along the top of the patch.
    let [shade, wood, lit] = palette::FENCE;
    let top = area.y + zone - 3;
    fill(canvas, Rect::new(area.x, top + 1, area.w, 1), area, shade);
    for x in (POST_GAP / 2..area.w).step_by(POST_GAP as usize) {
        fill(canvas, Rect::new(area.x + x, top - 2, 2, 5), area, wood);
        fill(canvas, Rect::new(area.x + x, top - 2, 1, 1), area, lit);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    fn frames<const N: usize>(all: &'static [[&'static str; N]]) -> Vec<&'static [&'static str]> {
        all.iter().map(|f| &f[..]).collect()
    }
    vec![
        ("BOT", vec![&BOT[..]]),
        ("LIFE_ICON", vec![&LIFE_ICON[..]]),
        ("SEGMENT", frames(&SEGMENT)),
        ("HEAD", vec![&HEAD[..]]),
        ("FLOWER", vec![&FLOWER[..]]),
        ("EYES", vec![&EYES[..]]),
        ("CAP", frames(&CAP)),
        ("STEM", frames(&STEM)),
        ("CRICKET", frames(&CRICKET)),
        ("BEETLE", frames(&BEETLE)),
        ("SNAIL", frames(&SNAIL)),
        ("SHELL", vec![&SHELL[..]]),
    ]
}
