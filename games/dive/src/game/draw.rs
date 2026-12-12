//! Drawing Dive: deep space falling past (banded sky, three star layers,
//! drifting gas clouds, a planet a stage, now and then a shooting star),
//! the swarm and the ship as layered sprites (wings beating, beetles
//! walking and cracking, the ship banking over a flickering flame),
//! needle shots, round pulsing bullets drawn over everything, white hit
//! flashes, bursts and sparks, big kills' points, the shake and the gated
//! flash, the HUD and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces (layers, sized blasts, banners, the
//! title and game over screens, juice) from `sandbox_ui`; everything on
//! the field is clipped to it.

use super::*;
use crate::palette;
use crate::sprites::{self, BEETLE_CRACKED, BULLET, FLAME, LIFE_ICON, SHIP, SHOT};
use dive_core::{BULLET_H, BULLET_W, Enemy, SHOT_H, SHOT_W, State};
use sandbox_ui::Rgb;
use sandbox_ui::juice::Sparks;
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, SizedBlast};
use sandbox_ui::pixel::palette::{self as master, BLACK, WHITE};
use sandbox_ui::pixel::sprite::{Layers, Look, SpriteLayer, frame};
use sandbox_ui::pixel::{
    Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, hash, logo, outlined, sphere,
};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, centered, draw_box, draw_button, draw_sound_button,
    game_over, label, life_box, stat_box, title_card,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Steps an insect's burst lasts; a beetle's is longer, the ship's twice
/// it.
pub const BOOM_STEPS: u32 = 18;
/// Sparks off a beetle's shell as it cracks.
const CRACK_SPARKS: Sparks = Sparks {
    count: 4,
    steps: 8,
    palette: palette::SHELL_SPARKS,
};
/// A shooting star crosses the sky once every this many steps, taking
/// `METEOR_STEPS` of them.
const METEOR_EVERY: u64 = 420;
const METEOR_STEPS: u64 = 24;
/// The planet drifts down this many px per step, slower than every star,
/// and comes round every `PLANET_EVERY` px.
const PLANET_SPEED: f32 = 0.03;
const PLANET_EVERY: f32 = 900.0;
const PLANET_R: i32 = 30;
/// Gas clouds drift down this fast (px per step), moved in whole 2 px
/// steps so their dither stays fixed to them.
const NEBULA_SPEED: f32 = 0.06;
/// The clouds: middle x, middle y on their loop, half width, half
/// height (field px). They come round every `NEBULA_LOOP` px.
const CLOUDS: [(i32, i32, i32, i32); 4] = [
    (70, 40, 54, 22),
    (250, 210, 62, 26),
    (130, 380, 44, 18),
    (290, 520, 40, 16),
];
const NEBULA_LOOP: i32 = 640;
/// Where each sky band starts (field px from the top), darkest first.
const BANDS: [i32; 3] = [0, 150, 290];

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

/// Where the field's things land on the canvas: the field's top-left
/// (moved by a shake) and the field itself, which clips them.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    fn at(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.origin.0 + x.round() as i32,
            self.origin.1 + y.round() as i32,
        )
    }

    /// Where a sprite of `size` goes to sit centred on `middle`.
    fn centred(&self, middle: (f32, f32), (w, h): (i32, i32)) -> (i32, i32) {
        let (x, y) = self.at(middle);
        (x - w / 2, y - h / 2)
    }
}

/// How long (steps) an insect holds each pose of its wingbeat or walk in
/// the formation: a wasp buzzes, a moth beats slowly, a beetle plods.
fn idle_hold(kind: Kind) -> u64 {
    match kind {
        Kind::Wasp => 3,
        Kind::Moth => 7,
        Kind::Beetle => 16,
    }
}

/// The size, colours and length of a burst.
fn boom_look(what: What) -> (BlastSize, &'static BlastTones, u32) {
    match what {
        What::Enemy(Kind::Beetle) => (BlastSize::Medium, &palette::SHELL_POP, BOOM_STEPS + 6),
        What::Enemy(_) | What::Crack => (BlastSize::Small, &palette::POP, BOOM_STEPS),
        What::Ship => (BlastSize::Large, &palette::ION, 2 * BOOM_STEPS),
    }
}

/// An enemy's look this step: its frame (wings or legs on their own beat,
/// faster in flight; a beetle's cases open in flight, cracked once hit).
fn enemy_actor(enemy: &Enemy, steps: u64) -> Layers<'static> {
    let flying = enemy.state != State::Formation;
    let lag = enemy.column as u64 * 5 + enemy.row as u64 * 3;
    let hold = idle_hold(enemy.kind);
    let hold = if flying { hold.div_ceil(2) } else { hold };
    let beat = frame(steps + lag, hold, 4);
    if enemy.kind == Kind::Beetle {
        if enemy.hits > 0 {
            return Layers::new(BEETLE_CRACKED[usize::from(flying)]);
        }
        let open = if flying { 2 } else { 0 };
        return Layers::new(sprites::BEETLE[open + beat % 2]);
    }
    Layers::new(sprites::enemy(enemy.kind)[beat])
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        if let Some(at) = layout.title_pos {
            logo(canvas, "DIVE", at, 4, &palette::LOGO, whole);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "STAGE" => self.field.stage + 1,
                _ => {
                    // Ships left as small ships.
                    let icon = [SpriteLayer::new(&LIFE_ICON, palette::SHIP, (0, 0))];
                    life_box(canvas, rect, name, self.field.lives, Layers::new(&icon));
                    continue;
                }
            };
            stat_box(canvas, rect, name, &value.to_string());
        }
        let help = match self.input {
            InputKind::Keys => layout.help,
            _ => layout.touch_help,
        };
        for (i, line) in help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 20), DIM, 2);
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
            centered(canvas, "DRAG HERE", (x, y - 12), color, 2);
            centered(canvas, "TO STEER AND FIRE", (x, y + 12), color, 2);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(canvas, layout.frame(), None);
        self.draw_backdrop(canvas, area);
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + dx, area.y + dy),
            area,
        };
        if self.phase == Phase::Ready && !self.demo() {
            return;
        }
        let field = &self.field;
        for enemy in field.enemies.iter().filter(|e| e.present()) {
            let actor = enemy_actor(enemy, self.steps);
            let at = view.centred(enemy.pos, actor.size());
            actor.draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
        }
        for boom in &self.booms {
            self.draw_boom(canvas, view, boom);
        }
        let needle = Sprite::new(&SHOT[frame(self.steps, 3, 2)]);
        for shot in &field.shots {
            let middle = (shot.x + SHOT_W / 2.0, shot.y + SHOT_H / 2.0);
            let at = view.centred(middle, needle.size());
            needle.draw_keyed(canvas, at, &palette::SHOT, BLACK, area);
        }
        if self.phase != Phase::Over && field.respawn == 0 {
            let actor = Layers::new(SHIP[(self.bank() + 1) as usize]);
            let (x, y) = view.centred((field.ship_x, SHIP_Y), actor.size());
            let flame = Sprite::new(&FLAME[frame(self.steps, 2, 3)]);
            flame.draw(canvas, (x + 8, y + 19), &palette::FLAME, area);
            actor.draw_keyed(canvas, (x, y), Look::PLAIN, BLACK, area);
        }
        // The bullets come last, over everything: they are the danger.
        let bullet = Sprite::new(&BULLET[frame(self.steps, 5, 2)]);
        for b in &field.bullets {
            let middle = (b.x + BULLET_W / 2.0, b.y + BULLET_H / 2.0);
            let at = view.centred(middle, bullet.size());
            bullet.draw_keyed(canvas, at, &palette::BULLET, BLACK, area);
        }
        if self.phase == Phase::Playing || self.demo() {
            self.popups
                .draw_offset(canvas, view.origin, area, self.steps, self.motion);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
        if !self.sound_on {
            // Under the ship, where nothing else is drawn.
            let at = (area.x + area.w / 2, area.y + area.h - 10);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
    }

    /// A kill (a white silhouette a moment, its hit flash, then a burst),
    /// a crack's sparks, or the ship going up.
    fn draw_boom(&self, canvas: &mut Canvas, view: View, boom: &Boom) {
        let age = self.steps.saturating_sub(boom.step);
        if boom.what == What::Crack {
            let at = (boom.at.0 as i32, boom.at.1 as i32);
            CRACK_SPARKS.draw_offset(canvas, view.origin, at, age, view.area, self.motion);
            return;
        }
        let mut late = 0;
        if let What::Enemy(kind) = boom.what {
            if age < KILL_FLASH {
                let actor = Layers::new(sprites::enemy(kind)[0]);
                let at = view.centred(boom.at, actor.size());
                actor.draw_white(canvas, at, Look::PLAIN, Some(BLACK), view.area);
                return;
            }
            late = KILL_FLASH;
        }
        let (size, tones, steps) = boom_look(boom.what);
        let blast = SizedBlast {
            size,
            tones,
            centre: (boom.at.0.round() as i32, boom.at.1.round() as i32),
            life: (age.saturating_sub(late) as u32, steps),
            seed: (boom.at.0 * 7.0 + boom.at.1 * 13.0) as i64,
        };
        blast.draw_offset(canvas, view.origin, view.area);
    }

    /// Deep space: the banded sky, the far stars, the gas clouds, the
    /// stage's planet, then the nearer stars and a shooting star.
    fn draw_backdrop(&self, canvas: &mut Canvas, area: Rect) {
        for (i, &top) in BANDS.iter().enumerate() {
            let bottom = BANDS.get(i + 1).copied().unwrap_or(area.h);
            let band = Rect::new(area.x, area.y + top, area.w, bottom - top);
            fill(canvas, band, area, palette::SKY_BANDS[i]);
            if i > 0 {
                let seam = Rect::new(area.x, area.y + top - 2, area.w, 2);
                dither(canvas, seam, Dither::Half, palette::SKY_BANDS[i], area);
            }
        }
        let travel = self.steps as f32;
        STARS.draw_layer(canvas, area, 0, travel, 0.0, self.steps);
        self.draw_nebula(canvas, area);
        self.draw_planet(canvas, area);
        for layer in 1..LAYERS.len() {
            STARS.draw_layer(canvas, area, layer, travel, 0.0, self.steps);
        }
        self.draw_meteor(canvas, area);
    }

    /// Far gas clouds drifting down: a solid heart and a dithered fringe,
    /// moved 2 px at a time so the checker stays fixed to each cloud.
    /// Violet on the giant's stages, wine on the rust world's.
    fn draw_nebula(&self, canvas: &mut Canvas, area: Rect) {
        let color = palette::NEBULA[(self.field.stage % 2) as usize];
        let drift = ((self.steps as f32 * NEBULA_SPEED) as i32 / 2) * 2;
        for (k, &(cx, cy, rx, ry)) in CLOUDS.iter().enumerate() {
            let middle = (cy + drift).rem_euclid(NEBULA_LOOP) - 2 * ry;
            for row in (-ry..ry).step_by(2) {
                let t = (row as f32 + 1.0) / ry as f32;
                let wobble = 1.0 + 0.25 * (hash(k as i64, i64::from(row), 9) - 0.5);
                let half = (rx as f32 * (1.0 - t * t).max(0.0).sqrt() * wobble) as i32;
                if half < 4 {
                    continue;
                }
                let half = half / 2 * 2;
                let y = area.y + middle + row;
                let left = area.x + cx - half;
                let fringe = 6.min(half);
                dither(
                    canvas,
                    Rect::new(left, y, fringe, 2),
                    Dither::Half,
                    color,
                    area,
                );
                let heart = Rect::new(left + fringe, y, 2 * (half - fringe), 2);
                if row.abs() < ry * 2 / 3 {
                    fill(canvas, heart, area, color);
                } else {
                    dither(canvas, heart, Dither::Half, color, area);
                }
                let right = Rect::new(left + 2 * half - fringe, y, fringe, 2);
                dither(canvas, right, Dither::Half, color, area);
            }
        }
    }

    /// The stage's planet drifting down far behind, now on one side, now
    /// on the other: a violet giant in a ring, or a rust world with a
    /// small moon.
    fn draw_planet(&self, canvas: &mut Canvas, area: Rect) {
        let along = self.steps as f32 * PLANET_SPEED + 260.0;
        let pass = (along / PLANET_EVERY).floor() as i64;
        // Whole 2 px steps, so the terminator's dither stays on the planet.
        let y = (along.rem_euclid(PLANET_EVERY) as i32 / 2) * 2 - PLANET_R;
        let x = if pass % 2 == 0 {
            64
        } else {
            FIELD_W as i32 - 70
        };
        let at = (area.x + x, area.y + y);
        if self.field.stage.is_multiple_of(2) {
            ring(canvas, at, false, area);
            sphere(canvas, at, PLANET_R, palette::GIANT, true, area);
            ring(canvas, at, true, area);
        } else {
            sphere(canvas, at, PLANET_R - 4, palette::RUST_WORLD, false, area);
            let moon = (at.0 + 40, at.1 - 26);
            sphere(canvas, moon, 6, palette::MOON, false, area);
        }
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
        match self.phase {
            Phase::Ready if self.demo() => {
                sandbox_ui::attract::overlay(canvas, area, self.steps, Prompt::start(self.input));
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
                let rect = Rect::new(area.x + (area.w - w) / 2, area.y + 150 - h / 2, w, h);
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
        let button = self.motion_button(layout);
        let rect = Rect::new(middle - 116, button.y - 66, 232, 110);
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        centered(canvas, prompt, (middle, rect.y + 44), WHITE, 2);
        draw_box(canvas, button, None);
        let text = match self.input {
            InputKind::Keys => format!("R {}", self.motion.label()),
            _ => self.motion.label().to_string(),
        };
        centered(canvas, &text, center(button), WHITE, 2);
    }

    /// A banner on a band opening across the middle of the field, under
    /// the formation: indigo for a stage with a beetle at each end,
    /// gold for the bonus stage with moths, red with stripes for a hit,
    /// green for an extra ship.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 186, 28, age, BANNER_GROW);
        let mut stripes = None;
        let mut flank = None;
        let colors = match text {
            "SHIP HIT" => {
                stripes = Some((BLACK, self.steps as i32 / 2));
                palette::PLATE_HIT
            }
            "EXTRA SHIP" => palette::PLATE_LIFE,
            _ if text.starts_with("BONUS") => {
                flank = Some(Kind::Moth);
                palette::PLATE_BONUS
            }
            _ if text.starts_with("PERFECT") || text.starts_with("HITS") => palette::PLATE_BONUS,
            _ if text.starts_with("STAGE ") && !text.ends_with("CLEAR") => {
                flank = Some(Kind::Beetle);
                palette::PLATE_STAGE
            }
            _ => palette::PLATE_STAGE,
        };
        banner::plate(canvas, band, colors, stripes, area);
        if !open {
            return;
        }
        let middle = area.x + area.w / 2;
        outlined(canvas, text, (middle, band.y + 13), GOLD, BLACK, 2, area);
        if let Some(kind) = flank {
            let actor = Layers::new(sprites::enemy(kind)[frame(self.steps, 8, 2)]);
            let (w, h) = actor.size();
            let half = pixelfont::text_size(text, 2).0 / 2;
            let y = band.y + (band.h - h) / 2;
            for x in [middle - half - 14 - w, middle + half + 14] {
                actor.draw_keyed(canvas, (x, y), Look::PLAIN, BLACK, area);
            }
        }
    }

    /// The ready screen on a card over deep space: the logo, a tagline,
    /// how to start, the best, and the swarm itself (each in its idle)
    /// with a bullet to dodge.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let insect = |kind: Kind, lag: u64| {
            let beat = frame(self.steps + lag, idle_hold(kind) + 2, 4);
            let beat = if kind == Kind::Beetle { beat % 2 } else { beat };
            Layers::new(sprites::enemy(kind)[beat])
        };
        let bullet = [SpriteLayer::new(
            &BULLET[frame(self.steps, 5, 2)],
            palette::BULLET,
            (7, 5),
        )];
        let legend = [
            Legend {
                art: insect(Kind::Moth, 0),
                text: "MOTH",
            },
            Legend {
                art: insect(Kind::Wasp, 7),
                text: "WASP",
            },
            Legend {
                art: insect(Kind::Beetle, 13),
                text: "BEETLE  2 HITS",
            },
            Legend {
                art: Layers::new(&bullet),
                text: "DODGE THEIR FIRE",
            },
        ];
        let title = Title {
            logo: "DIVE",
            look: palette::LOGO,
            tagline: "THEY FORM UP, THEN DIVE",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        let inside = Rect::new(area.x + 12, area.y + 12, area.w - 24, area.h - 24);
        title_card(canvas, inside, &title);
    }
}

/// The giant's ring round `(cx, cy)`, tilted: its far half (`front`
/// false, behind the planet) or its near half, lit on the left, two rows
/// thick, drawn in runs.
fn ring(canvas: &mut Canvas, (cx, cy): (i32, i32), front: bool, area: Rect) {
    let [_, mid, light]: [Rgb; 3] = palette::RING;
    let (rx, ry) = (PLANET_R * 7 / 4, PLANET_R / 3);
    let rows = if front { 0..=ry } else { -ry..=-1 };
    for dy in rows {
        let t = dy as f32 / ry as f32;
        let outer = (rx as f32 * (1.0 - t * t).max(0.0).sqrt()) as i32;
        let inner = outer - 4;
        let y = cy + dy;
        for (x, w) in [(cx - outer, outer - inner), (cx + inner, outer - inner)] {
            let color = if x < cx { light } else { mid };
            fill(canvas, Rect::new(x, y, w.max(1), 1), area, color);
        }
        if dy.abs() == ry {
            fill(canvas, Rect::new(cx - outer, y, 2 * outer, 1), area, mid);
        }
    }
}
