//! Drawing Shield: a red canyon at dusk (a violet sky dithered down to a
//! maroon glow, still twinkling stars, a pale moon, mesas lit along their
//! tops, red sand with strata), cities of teal towers with lit windows,
//! laser batteries with their bolts as pips, thin trails for everything
//! falling, bombers and satellites, green shields and fiery sparks, the
//! HUD and the screens. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces (sprites, explosions, banners, the logo,
//! dithering) from `sandbox_ui::pixel`; everything on the field is
//! clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    AMMO, BATTERY, BATTERY_RUBBLE, BOMBER, CITY, CITY_RUBBLE, CROSSHAIR, HEAD, SATELLITE, WINDOWS,
};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Burst, Dither, Drift, Layer, Look, Sprite, Starfield, banner, dither, fill, gradient, hash,
    logo, outlined, ring, sphere,
};
use shield_core::{
    BATTERY_AMMO, BATTERY_X, Battery, Blast, BlastKind, CITY_HALF, CITY_X, GROUND_DEPTH, IMPACT,
    Kind, Threat,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A falling threat's trail is its mid colour this far behind the head,
/// then its dark colour back to where it began.
const TRAIL_WARM: i32 = 10;
/// A bolt's beam is light this far behind its head.
const BEAM_HOT: i32 = 12;
/// The sunset glow over the horizon: rows a quarter, then half covered.
const GLOW_QUARTER: i32 = 10;
const GLOW_HALF: i32 = 12;
/// The moon's middle (px from the field's top-right) and radius.
const MOON_AT: (i32, i32) = (30, 28);
const MOON_R: i32 = 9;
/// Mesas on the horizon: left and right ends of the flat top, height.
/// Their sides fall two px for every px out.
const MESAS: [(i32, i32, i32); 5] = [
    (-10, 30, 16),
    (78, 122, 24),
    (150, 168, 10),
    (214, 262, 20),
    (300, 330, 13),
];
/// Pebbles in the sand: x and depth below the ground line.
const PEBBLES: [(i32, i32); 9] = [
    (12, 9),
    (44, 15),
    (73, 6),
    (139, 12),
    (181, 7),
    (214, 16),
    (247, 10),
    (276, 14),
    (308, 6),
];
/// Stars for every 240 px of sky, far and near; still, the canyon does
/// not move.
const FAR_STARS: u32 = 42;
const NEAR_STARS: u32 = 16;

/// Where a field sits in a layout, for drawing.
#[derive(Clone, Copy)]
struct View<'a> {
    layout: &'a Layout,
    sky: f32,
    area: Rect,
    /// The ground line, canvas px.
    ground: i32,
}

impl View<'_> {
    fn at(&self, point: Vec2) -> (i32, i32) {
        self.layout.to_canvas(point, self.sky)
    }

    /// A field point in canvas px, not rounded: the middle of a circle.
    fn exact(&self, point: Vec2) -> (f32, f32) {
        let (x, y) = self.at(Vec2::default());
        (x as f32 + point.x, y as f32 + point.y)
    }
}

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
            let lit = self.phase == Phase::Paused;
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        let area = layout.field_rect();
        let view = View {
            layout,
            sky: self.field.height,
            area,
            ground: area.y + area.h - GROUND_DEPTH as i32,
        };
        self.draw_field(canvas, view);
        self.draw_message(canvas, area);
    }

    fn draw_field(&self, canvas: &mut Canvas, view: View) {
        draw_box(canvas, view.layout.frame(), None);
        draw_canyon(canvas, view.area, view.ground, self.steps);
        let field = &self.field;
        for (i, &x) in CITY_X.iter().enumerate() {
            let beat = self.steps + i as u64 * 17;
            draw_city(canvas, view, x, field.cities[i], beat);
        }
        for (i, battery) in field.batteries.iter().enumerate() {
            draw_battery(canvas, view, i, *battery, self.steps);
        }
        if self.phase == Phase::Ready {
            return;
        }
        for threat in &field.threats {
            draw_threat(canvas, view, threat, self.steps);
        }
        for bolt in &field.bolts {
            let (from, pos) = (view.at(bolt.from), view.at(bolt.pos));
            beam(canvas, view.area, pos, from);
            fill(
                canvas,
                Rect::new(pos.0 - 1, pos.1 - 1, 2, 2),
                view.area,
                master::WHITE,
            );
            draw_mark(canvas, view, bolt.target);
        }
        for blast in &field.blasts {
            draw_blast(canvas, view, blast, self.steps);
        }
        if self.phase == Phase::Playing && field.stage == Stage::Attack {
            let (x, y) = view.at(self.crosshair);
            let white = [master::WHITE; 3];
            Sprite::new(&CROSSHAIR).draw_centered(
                canvas,
                (x + 1, y + 1),
                &white,
                Look::PLAIN,
                view.area,
            );
        }
        if !self.sound_on {
            let at = (view.area.x + 32, view.area.y + 8);
            outlined(canvas, "SOUND OFF", at, DIM, master::BLACK, 1, view.area);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, area: Rect) {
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
                let top = area.y + area.h / 2 - 4;
                if matches!(self.field.stage, Stage::Tally | Stage::Break(_)) {
                    let multiplier = Field::multiplier(self.field.wave);
                    let text = format!("BONUS {}", self.field.bonus);
                    outlined(canvas, &text, (middle, top), GOLD, master::BLACK, 2, area);
                    let times = format!("X{multiplier}");
                    let at = (middle, top + 20);
                    outlined(canvas, &times, at, WHITE, master::BLACK, 1, area);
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

    /// A banner on a band opening across the upper sky: canyon brown for
    /// a wave, green for a bonus city.
    fn draw_banner(&self, canvas: &mut Canvas, area: Rect, text: &str, age: u64) {
        let y = area.y + area.h / 2 - 50;
        let (band, open) = banner::opening(area, y, 26, age, BANNER_GROW);
        let colors = if text == "BONUS CITY" {
            palette::PLATE_CITY
        } else {
            palette::PLATE_WAVE
        };
        banner::plate(canvas, band, colors, None, area);
        if open {
            let middle = area.x + area.w / 2;
            let at = (middle, band.y + 12);
            outlined(canvas, text, at, GOLD, master::BLACK, 2, area);
        }
    }

    /// The ready screen over the quiet canyon: the logo, a tagline, how
    /// to start, the best score and what each threat is worth.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let top = area.y + area.h / 2 - 100;
        logo(canvas, "SHIELD", (middle, top), 5, &palette::LOGO, area);
        let tagline = "GUARD THE CANYON CITIES";
        centered(canvas, tagline, (middle, top + 46), master::MINT, 1);
        if (self.steps / 30) % 3 != 2 {
            let prompt = "TAP OR PRESS SPACE";
            centered(canvas, prompt, (middle, top + 66), WHITE, 1);
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, top + 80), DIM, 1);
        let beat = ((self.steps / 8) % 2) as usize;
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            let x = middle - 124 + (i as i32 % 2) * 132;
            let y = top + 100 + (i as i32 / 2) * 20;
            let at = (x + 7, y + 3);
            let colors = palette::threat(kind);
            match kind {
                Kind::Bomber => {
                    let sprite = Sprite::new(&BOMBER[beat]);
                    sprite.draw_centered(canvas, at, &colors, Look::PLAIN, area);
                }
                Kind::Satellite => {
                    let sprite = Sprite::new(&SATELLITE[beat]);
                    sprite.draw_centered(canvas, at, &colors, Look::PLAIN, area);
                }
                _ => {
                    // A short trail falling to the head.
                    trail(canvas, area, at, (at.0 - 9, at.1 - 9), colors);
                    let head = palette::head(kind);
                    Sprite::new(&HEAD[beat]).draw_centered(canvas, at, &head, Look::PLAIN, area);
                }
            }
            let name = match kind {
                Kind::Warhead => "WARHEAD",
                Kind::Splitter => "SPLITTER",
                Kind::Fast => "FAST",
                Kind::Bomber => "BOMBER",
                Kind::Satellite => "SATELLITE",
            };
            let text = format!("{name} {}", kind.points());
            label(canvas, &text, (x + 18, y), WHITE, 1);
        }
    }
}

/// The canyon: the sky with its glow, stars, the moon, the mesas and the
/// red sand with its strata and pebbles.
fn draw_canyon(canvas: &mut Canvas, area: Rect, ground: i32, steps: u64) {
    let sky = Rect::new(area.x, area.y, area.w, ground - area.y);
    gradient(canvas, sky, &palette::SKY_BANDS, area);
    let glow = GLOW_QUARTER + GLOW_HALF;
    let quarter = Rect::new(area.x, ground - glow, area.w, GLOW_QUARTER);
    dither(canvas, quarter, Dither::Quarter, palette::GLOW, area);
    let half = Rect::new(area.x, ground - GLOW_HALF, area.w, GLOW_HALF);
    dither(canvas, half, Dither::Half, palette::GLOW, area);
    // More stars in a taller sky, none low in the glow.
    let scale = |count: u32| count * sky.h.max(0) as u32 / 240;
    let layers = [
        Layer {
            count: scale(FAR_STARS),
            speed: 0.0,
            color: master::STAR_FAR,
        },
        Layer {
            count: scale(NEAR_STARS),
            speed: 0.0,
            color: master::SILVER,
        },
    ];
    let stars = Starfield {
        width: area.w,
        height: (sky.h - glow - 24).max(1),
        layers: &layers,
        drift: Drift::Down,
    };
    stars.draw(canvas, area, 0.0, 0.0, steps);
    let moon = (area.x + area.w - MOON_AT.0, area.y + MOON_AT.1);
    sphere(canvas, moon, MOON_R, palette::MOON, false, area);
    for x in 0..area.w {
        let height = MESAS
            .iter()
            .map(|&(left, right, top)| {
                let out = (left - x).max(x - right).max(0);
                top - 2 * out
            })
            .max()
            .unwrap_or(0);
        if height <= 0 {
            continue;
        }
        let column = Rect::new(area.x + x, ground - height, 1, height);
        fill(canvas, column, area, palette::MESA);
        // The last light on the tops and the left (sunward) faces.
        let lit = MESAS.iter().any(|&(left, right, top)| {
            (height == top && (left..=right).contains(&x))
                || (x < left && top - 2 * (left - x) == height)
        });
        if lit {
            fill(
                canvas,
                Rect::new(area.x + x, ground - height, 1, 1),
                area,
                palette::MESA_RIM,
            );
        }
    }
    let [dark, mid, light] = palette::GROUND;
    let depth = area.y + area.h - ground;
    fill(canvas, Rect::new(area.x, ground, area.w, depth), area, mid);
    fill(canvas, Rect::new(area.x, ground, area.w, 1), area, light);
    let stratum = Rect::new(area.x, ground + 3, area.w, 1);
    dither(canvas, stratum, Dither::Half, dark, area);
    let stratum = Rect::new(area.x, ground + 17, area.w, 1);
    dither(canvas, stratum, Dither::Half, dark, area);
    let deep = Rect::new(area.x, ground + depth - 3, area.w, 3);
    dither(canvas, deep, Dither::ThreeQuarters, dark, area);
    for &(x, dy) in &PEBBLES {
        let at = (area.x + x, ground + dy);
        fill(canvas, Rect::new(at.0, at.1, 2, 1), area, light);
        fill(canvas, Rect::new(at.0 + 1, at.1 + 1, 2, 1), area, dark);
    }
}

/// A small x at `at`: where a bolt will open its shield.
fn draw_mark(canvas: &mut Canvas, view: View, at: Vec2) {
    let (x, y) = view.at(at);
    let color = palette::BOLT[1];
    for (dx, dy) in [
        (-2, -2),
        (2, -2),
        (-2, 2),
        (2, 2),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ] {
        fill(canvas, Rect::new(x + dx, y + dy, 1, 1), view.area, color);
    }
}

/// The pixels of a line from `head` to `tail`, head first, with their
/// distance from the head in px.
fn line(head: (i32, i32), tail: (i32, i32)) -> impl Iterator<Item = (i32, (i32, i32))> {
    let (dx, dy) = (tail.0 - head.0, tail.1 - head.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    (0..=steps).map(move |i| (i, (head.0 + dx * i / steps, head.1 + dy * i / steps)))
}

/// A thin trail from `head` back to `tail` (canvas px): mid near the
/// head, dark the rest of the way.
fn trail(canvas: &mut Canvas, area: Rect, head: (i32, i32), tail: (i32, i32), colors: Palette) {
    let [dark, mid, _] = colors;
    for (i, (x, y)) in line(head, tail) {
        let color = if i < TRAIL_WARM { mid } else { dark };
        fill(canvas, Rect::new(x, y, 1, 1), area, color);
    }
}

/// A bolt's beam from its head back to its battery: light near the head,
/// then a dotted thread.
fn beam(canvas: &mut Canvas, area: Rect, head: (i32, i32), tail: (i32, i32)) {
    let [dark, mid, _] = palette::BOLT;
    for (i, (x, y)) in line(head, tail) {
        let color = match i {
            _ if i < BEAM_HOT => mid,
            _ if i % 3 == 0 => dark,
            _ => continue,
        };
        fill(canvas, Rect::new(x, y, 1, 1), area, color);
    }
}

/// A city with its lit windows, or its rubble smoking.
fn draw_city(canvas: &mut Canvas, view: View, x: f32, standing: bool, steps: u64) {
    let cx = view.at(Vec2::new(x, 0.0)).0;
    let at = (cx - CITY_HALF as i32, view.ground - 14);
    if standing {
        Sprite::new(&CITY).draw(canvas, at, &palette::CITY, view.area);
        let lights = ((steps / 50) % 2) as usize;
        Sprite::new(&WINDOWS[lights]).draw(canvas, at, &palette::WINDOW, view.area);
        return;
    }
    Sprite::new(&CITY_RUBBLE).draw(canvas, at, &palette::RUBBLE, view.area);
    smoke(canvas, view.area, (cx, view.ground - 6), steps);
}

/// Smoke rising from rubble: a few puffs drifting up and fading.
fn smoke(canvas: &mut Canvas, area: Rect, (x, y): (i32, i32), steps: u64) {
    for k in 0..3u64 {
        let rise = ((steps / 5 + k * 6) % 18) as i32;
        let sway = ((rise as f32 * 0.4 + k as f32).sin() * 2.0) as i32;
        let color = palette::SMOKE[usize::from(rise >= 9)];
        let puff = Rect::new(x + sway - 1 + k as i32, y - rise, 2, 1);
        fill(canvas, puff, area, color);
    }
}

/// A battery with its lens lit while it has bolts and, under it, a pip
/// for each bolt left; or its wreck.
fn draw_battery(canvas: &mut Canvas, view: View, index: usize, battery: Battery, steps: u64) {
    let x = view.at(Vec2::new(BATTERY_X[index], 0.0)).0;
    let at = (x - 8, view.ground - 10);
    if !battery.standing {
        Sprite::new(&BATTERY_RUBBLE).draw(canvas, at, &palette::RUBBLE, view.area);
        smoke(
            canvas,
            view.area,
            (x, view.ground - 4),
            steps + index as u64 * 7,
        );
        return;
    }
    Sprite::new(&BATTERY).draw(canvas, at, &palette::BATTERY, view.area);
    let [dark, mid, light] = palette::LENS;
    let lens = match battery.ammo {
        0 => dark,
        _ if (steps / 20).is_multiple_of(2) => light,
        _ => mid,
    };
    fill(
        canvas,
        Rect::new(x - 1, view.ground - 6, 2, 1),
        view.area,
        lens,
    );
    for i in 0..BATTERY_AMMO.min(battery.ammo) as i32 {
        let (column, row) = (i % 5, i / 5);
        let at = (x - 10 + column * 4, view.ground + 5 + row * 6);
        Sprite::new(&AMMO).draw(canvas, at, &palette::AMMO, view.area);
    }
}

/// A threat: a falling one draws a thin trail from where it began and a
/// pulsing head; a bomber or satellite is a small craft.
fn draw_threat(canvas: &mut Canvas, view: View, threat: &Threat, steps: u64) {
    let (x, y) = view.at(threat.pos);
    let colors = palette::threat(threat.kind);
    let beat = ((steps / 8 + u64::from(threat.id)) % 2) as usize;
    let look = if threat.vel.x < 0.0 {
        Look::FLIP_X
    } else {
        Look::PLAIN
    };
    match threat.kind {
        Kind::Bomber => {
            let sprite = Sprite::new(&BOMBER[beat]);
            sprite.draw_centered(canvas, (x + 1, y + 1), &colors, look, view.area);
        }
        Kind::Satellite => {
            let sprite = Sprite::new(&SATELLITE[beat]);
            sprite.draw_centered(canvas, (x + 1, y + 1), &colors, Look::PLAIN, view.area);
        }
        _ => {
            trail(canvas, view.area, (x, y), view.at(threat.start), colors);
            let head = palette::head(threat.kind);
            let sprite = Sprite::new(&HEAD[beat]);
            sprite.draw_centered(canvas, (x + 1, y + 1), &head, Look::PLAIN, view.area);
        }
    }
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

/// A blast. A shield is a green energy bubble filling the circle that
/// destroys things: a dithered inside, a bright rim that shimmers, a
/// glint on its upper left and a white edge while it opens. A spark is a
/// small fireball flinging embers; a warhead on the ground goes up in the
/// shared fire blast.
fn draw_blast(canvas: &mut Canvas, view: View, blast: &Blast, steps: u64) {
    let area = view.area;
    let (x, y) = view.at(blast.pos);
    let radius = blast.radius();
    match blast.kind {
        BlastKind::Impact => {
            let burst = Burst {
                center: (x, y - 6),
                age: blast.age,
                steps: IMPACT.steps(),
                scale: 2,
                speed: 0.8,
                seed: (blast.pos.x * 7.0) as i64,
            };
            FIRE.draw(canvas, burst, area);
        }
        _ if radius < 1.0 => {}
        BlastKind::Shield => {
            let [dark, mid, light] = palette::SHIELD;
            let centre = view.exact(blast.pos);
            let (x, y) = (centre.0.round() as i32, centre.1.round() as i32);
            let r = radius.round() as i32;
            disc(canvas, area, centre, radius, dark, Some(Dither::Half));
            disc(
                canvas,
                area,
                centre,
                radius * 0.45,
                mid,
                Some(Dither::Quarter),
            );
            ring(canvas, (x, y), r, 2, mid, area);
            let shimmer = (steps / 4).is_multiple_of(2);
            let inner = if shimmer { r } else { r - 1 };
            ring(canvas, (x, y), inner, 1, light, area);
            if r > 5 {
                let glint = (x - r / 2, y - r / 2);
                fill(canvas, Rect::new(glint.0, glint.1, 3, 1), area, light);
                fill(canvas, Rect::new(glint.0, glint.1 + 1, 1, 2), area, light);
            }
            if blast.age < blast.shape().grow {
                ring(canvas, (x, y), r, 1, master::WHITE, area);
            }
        }
        BlastKind::Spark => {
            let [dark, mid, light] = palette::SPARK;
            let flicker = (steps / 3).is_multiple_of(2);
            let (inner, core) = if flicker { (mid, light) } else { (light, mid) };
            let centre = view.exact(blast.pos);
            disc(canvas, area, centre, radius, dark, Some(Dither::Half));
            disc(canvas, area, centre, (radius - 1.5).max(0.0), dark, None);
            disc(canvas, area, centre, radius * 0.7, inner, None);
            disc(canvas, area, centre, radius * 0.4, core, None);
            for k in 0..5 {
                let seed = (blast.pos.x * 7.0 + blast.pos.y * 13.0) as i64;
                let angle = hash(seed, k, 3) * std::f32::consts::TAU;
                let reach = radius + 2.0 + blast.age as f32 * 0.4;
                let px = x + (angle.cos() * reach) as i32;
                let py = y + (angle.sin() * reach) as i32;
                fill(canvas, Rect::new(px, py, 1, 1), area, master::GOLD);
            }
        }
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("CITY", vec![&CITY[..]]),
        ("WINDOWS", WINDOWS.iter().map(|f| &f[..]).collect()),
        ("CITY_RUBBLE", vec![&CITY_RUBBLE[..]]),
        ("BATTERY", vec![&BATTERY[..]]),
        ("BATTERY_RUBBLE", vec![&BATTERY_RUBBLE[..]]),
        ("AMMO", vec![&AMMO[..]]),
        ("HEAD", HEAD.iter().map(|f| &f[..]).collect()),
        ("BOMBER", BOMBER.iter().map(|f| &f[..]).collect()),
        ("SATELLITE", SATELLITE.iter().map(|f| &f[..]).collect()),
        ("CROSSHAIR", vec![&CROSSHAIR[..]]),
    ]
}
