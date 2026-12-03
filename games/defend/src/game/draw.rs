//! Drawing Defend: a moonscape at night (twinkling stars, a dim planet, a
//! dithered glow behind the far crater ridge, grey dust with craters),
//! glass domes with lit windows, launch towers with their racks of
//! interceptors, fiery trails for everything falling, blue-white bursts
//! and fire, the HUD and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces (sprites, explosions, banners, the
//! logo, dithering) from `sandbox_ui::pixel`; everything on the field is
//! clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    AMMO, CROSSHAIR, DOME, DOME_RUBBLE, DRONE, HEAD, TOWER, TOWER_RUBBLE, WINDOWS,
};
use defend_core::{IMPACT, Tower};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Drift, Layer, Sprite, Starfield, banner, dither, fill, gradient, hash, logo,
    outlined, sphere,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A trail is lit this far behind its head, then mid, then dark, and
/// fades out (dithered) past `TRAIL_FADE` px.
const TRAIL_HOT: i32 = 5;
const TRAIL_WARM: i32 = 18;
const TRAIL_FADE: i32 = 70;
/// The glow behind the far ridge rises this high above the ground.
const GLOW_HEIGHT: i32 = 54;
/// The planet's middle (field px) and radius.
const PLANET_AT: (i32, i32) = (252, 58);
const PLANET_R: i32 = 24;
/// Craters in the ground: middle x, depth below the ground line, half
/// width.
const CRATERS: [(i32, i32, i32); 8] = [
    (10, 7, 6),
    (44, 11, 5),
    (110, 6, 7),
    (142, 12, 4),
    (178, 8, 6),
    (212, 12, 5),
    (276, 7, 7),
    (312, 11, 4),
];

/// Still stars that twinkle: the moon does not move.
const LAYERS: [Layer; 2] = [
    Layer {
        count: 46,
        speed: 0.0,
        color: master::STAR_FAR,
    },
    Layer {
        count: 18,
        speed: 0.0,
        color: master::SILVER,
    },
];

const STARS: Starfield<'static> = Starfield {
    width: FIELD_W as i32,
    height: GROUND_Y as i32 - 20,
    layers: &LAYERS,
    drift: Drift::Down,
};

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(master::BLACK);
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                _ => self.field.wave,
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.phase == Phase::Paused;
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let area = layout.field_rect();
        draw_moonscape(canvas, area, self.steps);
        let field = &self.field;
        for (i, &x) in DOME_X.iter().enumerate() {
            draw_dome(
                canvas,
                layout,
                x,
                field.domes[i],
                self.steps + i as u64 * 13,
            );
        }
        for (i, tower) in field.towers.iter().enumerate() {
            draw_tower(canvas, layout, i, *tower, self.steps);
        }
        if self.phase == Phase::Ready {
            return;
        }
        for threat in &field.threats {
            draw_threat(canvas, layout, threat, self.steps);
        }
        for shot in &field.interceptors {
            let (from, pos) = (layout.to_canvas(shot.from), layout.to_canvas(shot.pos));
            trail(canvas, area, pos, from, palette::TRAIL, 10, 30);
            fill(
                canvas,
                Rect::new(pos.0 - 1, pos.1 - 1, 2, 2),
                area,
                master::WHITE,
            );
            draw_mark(canvas, layout, shot.target, 2, master::GOLD);
        }
        for blast in &field.blasts {
            draw_blast(canvas, layout, blast, self.steps);
        }
        if self.phase == Phase::Playing && field.stage == Stage::Attack {
            let (x, y) = layout.to_canvas(self.crosshair);
            let white = [master::WHITE; 3];
            let look = sandbox_ui::pixel::Look::PLAIN;
            Sprite::new(&CROSSHAIR).draw_centered(canvas, (x + 1, y + 1), &white, look, area);
        }
        if !self.sound_on {
            let at = (area.x + 32, area.y + 8);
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
                let top = area.y + 40;
                if matches!(self.field.stage, Stage::Tally | Stage::Break(_)) {
                    let multiplier = Field::multiplier(self.field.wave);
                    let text = format!("BONUS {}", self.field.bonus);
                    outlined(canvas, &text, (middle, top), GOLD, master::BLACK, 2, area);
                    let times = format!("X{multiplier}");
                    outlined(
                        canvas,
                        &times,
                        (middle, top + 20),
                        WHITE,
                        master::BLACK,
                        1,
                        area,
                    );
                }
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
        let rect = Rect::new(
            area.x + 40,
            area.y + area.h / 2 - height / 2 - 20,
            area.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// A banner on a band opening across the upper sky: indigo for a wave,
    /// green for a restored dome.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let (band, open) = banner::opening(area, area.y + 72, 26, age, BANNER_GROW);
        let colors = if text == "DOME RESTORED" {
            palette::PLATE_RESTORE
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

    /// The ready screen over the quiet colony: the logo, a tagline, how to
    /// start, the best score and what each threat is worth.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        logo(
            canvas,
            "DEFEND",
            (middle, area.y + 22),
            5,
            &palette::LOGO,
            area,
        );
        let tagline = "KEEP THE MOON DOMES SAFE";
        centered(canvas, tagline, (middle, area.y + 68), master::SKY, 1);
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, area.y + 88), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, area.y + 102), DIM, 1);
        let pulse = ((self.steps / 6) % 2) as usize;
        let kinds = [Kind::Warhead, Kind::Splitter, Kind::Streak, Kind::Drone];
        for (i, kind) in kinds.into_iter().enumerate() {
            let x = middle - 112 + (i as i32 % 2) * 124;
            let y = area.y + 126 + (i as i32 / 2) * 22;
            let at = (x + 6, y + 3);
            if kind == Kind::Drone {
                let colors = palette::threat(kind);
                Sprite::new(&DRONE[pulse]).draw(canvas, (x, y), &colors, area);
            } else {
                // A short trail falling to the head.
                let colors = palette::threat(kind);
                trail(canvas, area, at, (at.0 - 8, at.1 - 8), colors, 3, 8);
                let look = sandbox_ui::pixel::Look::PLAIN;
                let head = palette::head(kind);
                Sprite::new(&HEAD[pulse]).draw_centered(canvas, at, &head, look, area);
            }
            let name = match kind {
                Kind::Warhead => "METEOR",
                Kind::Splitter => "SPLITTER",
                Kind::Streak => "STREAK",
                Kind::Drone => "DRONE",
            };
            let text = format!("{name} {}", kind.points());
            label(canvas, &text, (x + 18, y), WHITE, 1);
        }
    }
}

/// The moonscape: sky, stars, the planet, the glow behind the far ridge,
/// the ridge and the grey dust with its craters.
fn draw_moonscape(canvas: &mut Canvas, area: Rect, steps: u64) {
    fill(canvas, area, area, master::SPACE);
    STARS.draw(canvas, area, 0.0, 0.0, steps);
    let planet = (area.x + PLANET_AT.0, area.y + PLANET_AT.1);
    sphere(canvas, planet, PLANET_R, palette::PLANET, false, area);
    let ground = area.y + GROUND_Y as i32;
    let glow = Rect::new(area.x, ground - GLOW_HEIGHT, area.w, GLOW_HEIGHT);
    // The glow, rising out of the sky through dithered rows.
    let top = glow.y + glow.h / 3;
    let below = Rect::new(glow.x, top, glow.w, glow.y + glow.h - top);
    let faint = Rect::new(glow.x, top - 8, glow.w, 4);
    dither(canvas, faint, Dither::Quarter, palette::GLOW[1], area);
    let half = Rect::new(glow.x, top - 4, glow.w, 4);
    dither(canvas, half, Dither::Half, palette::GLOW[1], area);
    gradient(canvas, below, &palette::GLOW[1..], area);
    // The far crater ridge, its crest dithered.
    for x in (0..area.w).step_by(2) {
        let t = x as f32;
        let height = 10.0 + 6.0 * (t * 0.027 + 0.6).sin() + 3.0 * (t * 0.09).sin();
        let top = ground - height as i32;
        dither(
            canvas,
            Rect::new(area.x + x, top - 2, 2, 2),
            Dither::Half,
            palette::RIDGE,
            area,
        );
        fill(
            canvas,
            Rect::new(area.x + x, top, 2, ground - top),
            area,
            palette::RIDGE,
        );
    }
    // The dust: lit along its top, darker deeper down.
    let [dark, mid, light] = palette::MOON;
    let depth = area.y + area.h - ground;
    fill(canvas, Rect::new(area.x, ground, area.w, depth), area, mid);
    fill(canvas, Rect::new(area.x, ground, area.w, 1), area, light);
    let deep = Rect::new(area.x, ground + depth - 5, area.w, 5);
    dither(canvas, deep, Dither::Quarter, dark, area);
    for &(cx, dy, half) in &CRATERS {
        crater(canvas, area, (area.x + cx, ground + dy), half);
    }
}

/// A crater in the dust: a dark bowl, lit along its lower lip (the light
/// comes from above and the left).
fn crater(canvas: &mut Canvas, area: Rect, (cx, cy): (i32, i32), half: i32) {
    let [dark, _, light] = palette::MOON;
    let rows = (half / 3).max(1);
    for dy in -rows..=rows {
        let t = dy as f32 / (rows as f32 + 0.5);
        let w = (half as f32 * (1.0 - t * t).sqrt()).round() as i32;
        fill(canvas, Rect::new(cx - w, cy + dy, 2 * w, 1), area, dark);
    }
    fill(
        canvas,
        Rect::new(cx - half + 2, cy + rows + 1, 2 * half - 4, 1),
        area,
        light,
    );
}

/// A plus-shaped mark at `at` with arms `arm` px long and a gap in the
/// middle: where interceptors will burst.
fn draw_mark(canvas: &mut Canvas, layout: &Layout, at: Vec2, arm: i32, color: Rgb) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas(at);
    for rect in [
        Rect::new(x - arm - 1, y, arm, 1),
        Rect::new(x + 2, y, arm, 1),
        Rect::new(x, y - arm - 1, 1, arm),
        Rect::new(x, y + 2, 1, arm),
    ] {
        fill(canvas, rect, area, color);
    }
}

/// A trail from `head` back to `tail` (canvas px): light near the head,
/// `hot` px of it, then mid for `warm` px, then dark, dithered out once
/// it is long.
fn trail(
    canvas: &mut Canvas,
    area: Rect,
    head: (i32, i32),
    tail: (i32, i32),
    colors: Palette,
    hot: i32,
    warm: i32,
) {
    let [dark, mid, light] = colors;
    let (dx, dy) = (tail.0 - head.0, tail.1 - head.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        if i > TRAIL_FADE && (i % 2 == 1 || i > TRAIL_FADE * 2 && i % 4 != 0) {
            continue;
        }
        let color = match i {
            _ if i < hot => light,
            _ if i < warm => mid,
            _ => dark,
        };
        let (x, y) = (head.0 + dx * i / steps, head.1 + dy * i / steps);
        // Thick and hot near the head, a thread further back.
        let width = if i < warm { 2 } else { 1 };
        fill(canvas, Rect::new(x, y, width, 1), area, color);
    }
}

/// A dome on its plinth with lit windows, or its rubble smoking.
fn draw_dome(canvas: &mut Canvas, layout: &Layout, x: f32, standing: bool, steps: u64) {
    let area = layout.field_rect();
    let (cx, ground) = layout.to_canvas(Vec2::new(x, GROUND_Y));
    let at = (cx - 10, ground - 10);
    if standing {
        Sprite::new(&DOME).draw(canvas, at, &palette::DOME, area);
        let lights = ((steps / 40) % 2) as usize;
        Sprite::new(&WINDOWS[lights]).draw(canvas, at, &palette::WINDOW, area);
        return;
    }
    Sprite::new(&DOME_RUBBLE).draw(canvas, at, &palette::RUBBLE, area);
    smoke(canvas, area, (cx, ground - 5), steps);
}

/// Smoke rising from rubble: a few puffs drifting up and fading.
fn smoke(canvas: &mut Canvas, area: Rect, (x, y): (i32, i32), steps: u64) {
    for k in 0..3u64 {
        let rise = ((steps / 5 + k * 6) % 18) as i32;
        let sway = ((rise as f32 * 0.4 + k as f32).sin() * 2.0) as i32;
        let color = if rise < 9 {
            palette::SMOKE[0]
        } else {
            palette::SMOKE[1]
        };
        fill(
            canvas,
            Rect::new(x + sway - 1 + k as i32, y - rise, 2, 1),
            area,
            color,
        );
    }
}

/// A launch tower with its beacon and, under it, its rack of interceptors
/// left; or a twisted stump.
fn draw_tower(canvas: &mut Canvas, layout: &Layout, index: usize, tower: Tower, steps: u64) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas(Vec2::new(TOWER_X[index], GROUND_Y));
    if !tower.standing {
        Sprite::new(&TOWER_RUBBLE).draw(canvas, (x - 8, y - 12), &palette::RUBBLE, area);
        smoke(canvas, area, (x, y - 6), steps + index as u64 * 7);
        return;
    }
    Sprite::new(&TOWER).draw(canvas, (x - 8, y - 12), &palette::TOWER, area);
    if tower.ammo > 0 && (steps / 20).is_multiple_of(2) {
        let (tx, ty) = layout.to_canvas(launch_point(index));
        fill(canvas, Rect::new(tx - 1, ty - 2, 2, 2), area, master::GOLD);
    }
    for i in 0..TOWER_AMMO.min(tower.ammo) as i32 {
        let (column, row) = (i % 5, i / 5);
        let at = (x - 9 + column * 4, y + 3 + row * 6);
        Sprite::new(&AMMO).draw(canvas, at, &palette::AMMO, area);
    }
}

/// A threat: a fiery trail from where it began and a pulsing head; a
/// drone is a little saucer with running lights.
fn draw_threat(canvas: &mut Canvas, layout: &Layout, threat: &Threat, steps: u64) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas(threat.pos);
    let colors = palette::threat(threat.kind);
    let beat = ((steps / 6 + u64::from(threat.id)) % 2) as usize;
    if threat.kind == Kind::Drone {
        Sprite::new(&DRONE[beat]).draw(canvas, (x - 6, y - 4), &colors, area);
        return;
    }
    let start = layout.to_canvas(threat.start);
    trail(canvas, area, (x, y), start, colors, TRAIL_HOT, TRAIL_WARM);
    let look = sandbox_ui::pixel::Look::PLAIN;
    let head = palette::head(threat.kind);
    Sprite::new(&HEAD[beat]).draw_centered(canvas, (x + 1, y + 1), &head, look, area);
}

/// A filled disc round `centre` (canvas px), solid or dithered.
fn disc(
    canvas: &mut Canvas,
    area: Rect,
    centre: (f32, f32),
    radius: f32,
    color: Rgb,
    level: Option<Dither>,
) {
    let (top, bottom) = (
        (centre.1 - radius).floor() as i32,
        (centre.1 + radius).ceil() as i32,
    );
    for y in top..bottom {
        let dy = y as f32 + 0.5 - centre.1;
        if dy.abs() > radius {
            continue;
        }
        let half = (radius * radius - dy * dy).sqrt();
        let (x0, x1) = (
            (centre.0 - half).round() as i32,
            (centre.0 + half).round() as i32,
        );
        let row = Rect::new(x0, y, x1 - x0, 1);
        match level {
            Some(level) => dither(canvas, row, level, color, area),
            None => fill(canvas, row, area, color),
        }
    }
}

/// A blast. The player's bursts and a destroyed threat's blast fill the
/// circle that destroys things (blue-white or fire, rings flickering, a
/// dithered rim, a white heart while it grows); a threat hitting the
/// ground goes up in the shared fire blast.
fn draw_blast(canvas: &mut Canvas, layout: &Layout, blast: &Blast, steps: u64) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas(blast.pos);
    if blast.kind == BlastKind::Impact {
        let burst = Burst {
            center: (x, y - 6),
            age: blast.age,
            steps: IMPACT.steps(),
            scale: 2,
            speed: 0.8,
            seed: (blast.pos.x * 7.0) as i64,
        };
        FIRE.draw(canvas, burst, area);
        return;
    }
    let radius = blast.radius();
    if radius < 0.5 {
        return;
    }
    let colors = match blast.kind {
        BlastKind::Burst => palette::BURST,
        _ => palette::CHAIN,
    };
    let [dark, mid, light] = colors;
    let flicker = (steps / 3).is_multiple_of(2);
    let (inner, core) = if flicker { (mid, light) } else { (light, mid) };
    let centre = (x as f32 + 0.5, y as f32 + 0.5);
    disc(canvas, area, centre, radius, dark, Some(Dither::Half));
    disc(canvas, area, centre, (radius - 1.5).max(0.0), dark, None);
    disc(canvas, area, centre, radius * 0.7, inner, None);
    disc(canvas, area, centre, radius * 0.4, core, None);
    if blast.age < blast.shape().grow {
        disc(canvas, area, centre, radius * 0.25, master::WHITE, None);
    }
    if blast.kind == BlastKind::Chain {
        // Sparks flung out of a destroyed threat.
        for k in 0..6 {
            let seed = (blast.pos.x * 7.0 + blast.pos.y * 13.0) as i64;
            let angle = hash(seed, k, 3) * std::f32::consts::TAU;
            let reach = radius + 2.0 + blast.age as f32 * 0.4;
            let px = x + (angle.cos() * reach) as i32;
            let py = y + (angle.sin() * reach) as i32;
            fill(canvas, Rect::new(px, py, 2, 2), area, master::GOLD);
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("DOME", vec![&DOME[..]]),
        ("WINDOWS", WINDOWS.iter().map(|f| &f[..]).collect()),
        ("DOME_RUBBLE", vec![&DOME_RUBBLE[..]]),
        ("TOWER", vec![&TOWER[..]]),
        ("TOWER_RUBBLE", vec![&TOWER_RUBBLE[..]]),
        ("AMMO", vec![&AMMO[..]]),
        ("HEAD", HEAD.iter().map(|f| &f[..]).collect()),
        ("DRONE", DRONE.iter().map(|f| &f[..]).collect()),
        ("CROSSHAIR", vec![&CROSSHAIR[..]]),
    ]
}
