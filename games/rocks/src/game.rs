//! Rocks screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses, slides and
//! releases of fingers act through [`Game::handle`]; frames come out on a
//! [`Canvas`].

use std::f32::consts::FRAC_PI_2;

use pixelfont::Rect;
use rocks_core::{
    Event as FieldEvent, Field, HEIGHT as FIELD_H, Held, Rock, SHIP_NOSE, Ship, Size, Sound, Vec2,
    WIDTH as FIELD_W,
};
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button, label, shade,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "rocks.best";
/// Banners ("WAVE 2", "EXTRA SHIP") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Rocks are drawn in square cells this many pixels wide, for a chunky
/// 8-bit look.
pub const CELL: i32 = 2;
/// Background stars.
const STAR_COUNT: u32 = 48;

const SHIP: Rgb = (60, 188, 252);
const FLAME: Rgb = (248, 120, 88);
const STAR: Rgb = (60, 60, 100);

/// Base colour per rock size, large first (NES browns and greys).
fn rock_color(size: Size) -> Rgb {
    match size {
        Size::Large => (172, 124, 0),
        Size::Medium => (188, 140, 60),
        Size::Small => (200, 168, 120),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Start,
    /// Space: fires while held, and starts a game.
    Fire,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Fire => "fire",
        Sound::Break(Size::Large) => "break_large",
        Sound::Break(Size::Medium) => "break_medium",
        Sound::Break(Size::Small) => "break_small",
        Sound::Thrust => "thrust",
        Sound::Explode => "explode",
        Sound::ExtraLife => "life",
        Sound::Wave => "wave",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
    /// A finger or mouse button still down, where it is now.
    Move {
        id: PointerId,
        pos: (i32, i32),
    },
    Release {
        id: PointerId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new best score: save `Game::best`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// What a finger or mouse button held down works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Left,
    Right,
    Thrust,
    Fire,
}

impl Role {
    /// The control button for an action, if it is one.
    fn of(action: &str) -> Option<Role> {
        match action {
            "left" => Some(Role::Left),
            "right" => Some(Role::Right),
            "thrust" => Some(Role::Thrust),
            "fire" => Some(Role::Fire),
            _ => None,
        }
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// SCORE, BEST (if shown), LIVES and WAVE.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// The four controls (held) and PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The box drawn around the field.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8)
    }

    /// A field point in whole canvas pixels.
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }
}

/// Wide screens: turn on the left of the field, thrust and fire on the
/// right, one thumb each.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 320),
        field: (140, 16),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 16, 128, 44)),
            ("LIVES", Rect::new(4, 72, 128, 44)),
            ("BEST", Rect::new(508, 16, 128, 44)),
            ("WAVE", Rect::new(508, 72, 76, 44)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(588, 72, 48, 44)),
            Button::new("left", "<", Rect::new(4, 200, 62, 112)),
            Button::new("right", ">", Rect::new(70, 200, 62, 112)),
            Button::new("thrust", "THRUST", Rect::new(508, 128, 128, 80)),
            Button::new("fire", "FIRE", Rect::new(508, 216, 128, 96)),
        ],
        help: &[
            "ARROWS: TURN",
            "UP: THRUST",
            "SPACE: FIRE",
            "P: PAUSE",
            "S: SOUND",
        ],
        help_pos: (8, 128),
    }
}

/// Upright phones: the field on top and big thumb buttons under it, turn
/// on the left, thrust and fire on the right.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (8, 64),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 124, 44)),
            ("WAVE", Rect::new(132, 8, 72, 44)),
            ("LIVES", Rect::new(208, 8, 96, 44)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(308, 8, 64, 44)),
            Button::new("left", "<", Rect::new(4, 364, 88, 272)),
            Button::new("right", ">", Rect::new(96, 364, 88, 272)),
            Button::new("thrust", "THRUST", Rect::new(192, 364, 180, 132)),
            Button::new("fire", "FIRE", Rect::new(192, 504, 180, 132)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button held down.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
    /// Seeds each new field, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn held(&self, keys: Held) -> Held {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Held {
            left: keys.left || holds(Role::Left),
            right: keys.right || holds(Role::Right),
            thrust: keys.thrust || holds(Role::Thrust),
            fire: keys.fire || holds(Role::Fire),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let until = self.steps + BANNER_STEPS;
        let event = self.field.step(self.held(keys));
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::ExtraLife => self.banner = Some(("EXTRA SHIP".to_string(), until)),
            FieldEvent::Wave => {
                let text = format!("WAVE {}", self.field.wave);
                self.banner = Some((text, until));
            }
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => {
                if self.phase == Phase::Playing {
                    self.pause();
                }
            }
            Event::Key(Key::Pause) => self.pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("start"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.pause();
                    return Outcome::Continue;
                }
                if self.phase != Phase::Playing {
                    self.go();
                    return Outcome::Continue;
                }
                // A press on a control holds it; anywhere else it fires.
                let role = button.and_then(Role::of).unwrap_or(Role::Fire);
                self.presses.push(Press { id, role });
            }
            Event::Move { id, pos } => {
                // A thumb sliding from one control to the next works the
                // new one; sliding off the controls keeps the last.
                let over = button_at(&layout.buttons, pos).and_then(Role::of);
                let press = self.presses.iter_mut().find(|p| p.id == id);
                if let (Some(press), Some(role)) = (press, over) {
                    press.role = role;
                }
            }
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.phase = Phase::Playing;
                self.sounds.push("start");
            }
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.field = Field::new(self.seed);
                self.phase = Phase::Playing;
                self.new_best = false;
                self.banner = None;
                self.sounds.push("start");
            }
            Phase::Over => {}
        }
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => self.phase = Phase::Paused,
            Phase::Paused | Phase::Ready => self.phase = Phase::Playing,
            Phase::Over => {}
        }
        self.presses.clear();
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.presses.clear();
        self.sounds.push("over");
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// Whether a finger or mouse button holds this button.
    fn pressed(&self, action: &str) -> bool {
        Role::of(action).is_some_and(|role| self.presses.iter().any(|p| p.role == role))
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score.to_string(),
                "BEST" => self.best.to_string(),
                "LIVES" => self.field.lives.to_string(),
                _ => self.field.wave.to_string(),
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            let lit = self.pressed(button.action);
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let clip = layout.field_rect();
        canvas.fill_rect(clip, BACKGROUND);
        draw_stars(canvas, layout);
        let field = &self.field;
        for spark in &field.sparks {
            let color = match spark.life {
                20.. => WHITE,
                10.. => GOLD,
                _ => RED,
            };
            let (x, y) = layout.to_canvas(spark.pos);
            fill_clipped(canvas, clip, Rect::new(x, y, 1, 1), color);
        }
        for rock in &field.rocks {
            draw_rock(canvas, layout, rock);
        }
        for shot in &field.shots {
            let (x, y) = layout.to_canvas(shot.pos);
            fill_clipped(canvas, clip, Rect::new(x - 1, y - 1, 2, 2), GOLD);
        }
        if let Some(ship) = &field.ship {
            // A shielded ship blinks.
            let hidden = ship.shield > 0 && (ship.shield / 6).is_multiple_of(2);
            if !hidden {
                draw_ship(canvas, layout, ship, self.steps);
            }
        }
        if !self.sound_on {
            label(
                canvas,
                "SOUND OFF",
                (clip.x + 4, clip.y + clip.h - 11),
                DIM,
                1,
            );
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("ROCKS", GOLD),
                ("TAP OR ENTER", WHITE),
                (best.as_str(), DIM),
            ],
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
                if let Some((text, _)) = banner {
                    centered(canvas, text, (middle, field.y + 40), GOLD, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 40,
            field.y + field.h / 2 - height / 2,
            field.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }
}

/// Fill `rect` where it is inside `clip`.
fn fill_clipped(canvas: &mut Canvas, clip: Rect, rect: Rect, color: Rgb) {
    let x0 = rect.x.max(clip.x);
    let y0 = rect.y.max(clip.y);
    let x1 = (rect.x + rect.w).min(clip.x + clip.w);
    let y1 = (rect.y + rect.h).min(clip.y + clip.h);
    if x0 < x1 && y0 < y1 {
        canvas.fill_rect(Rect::new(x0, y0, x1 - x0, y1 - y0), color);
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

/// A fixed scatter of dim stars.
fn draw_stars(canvas: &mut Canvas, layout: &Layout) {
    let mut state: u32 = 0x2545_F491;
    for _ in 0..STAR_COUNT {
        // xorshift32: the same sky every frame.
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let x = (state % FIELD_W as u32) as i32;
        let y = (state / FIELD_W as u32 % FIELD_H as u32) as i32;
        canvas.set(layout.field.0 + x, layout.field.1 + y, STAR);
    }
}

/// A rock as a filled sprite of [`CELL`]-pixel squares: a dark rim, a lit
/// upper-left side.
fn draw_rock(canvas: &mut Canvas, layout: &Layout, rock: &Rock) {
    let clip = layout.field_rect();
    let base = rock_color(rock.size);
    let (rim, lit) = (shade(base, -0.5), shade(base, 0.35));
    let radius = rock.radius();
    let cell = CELL as f32;
    for at in copies(rock.pos, radius) {
        let cells =
            |c: f32| ((c - radius) / cell).floor() as i32..=((c + radius) / cell).ceil() as i32;
        for j in cells(at.y) {
            for i in cells(at.x) {
                let middle = Vec2::new((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell);
                let from = middle - at;
                if !rock.covers(from) {
                    continue;
                }
                let length = from.length().max(0.01);
                let outward = from * (1.0 + cell / length);
                let color = if !rock.covers(outward) {
                    rim
                } else if from.x + from.y < -0.6 * radius {
                    lit
                } else {
                    base
                };
                let rect = Rect::new(clip.x + i * CELL, clip.y + j * CELL, CELL, CELL);
                fill_clipped(canvas, clip, rect, color);
            }
        }
    }
}

/// Whether `p` is inside the triangle `a b c` (either winding).
fn in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let side = |a: Vec2, b: Vec2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

/// The ship: a filled dart pointing along its heading, a white cockpit,
/// and a flickering flame while it thrusts.
fn draw_ship(canvas: &mut Canvas, layout: &Layout, ship: &Ship, steps: u64) {
    let clip = layout.field_rect();
    let heading = ship.heading();
    let reach = SHIP_NOSE + 4.0;
    let flame = ship.thrusting && steps % 6 < 3;
    for at in copies(ship.pos, reach) {
        let nose = at + heading * SHIP_NOSE;
        let left = at + heading.rotated(-2.4) * 9.0;
        let right = at + heading.rotated(2.4) * 9.0;
        let notch = at - heading * 2.5;
        let side = heading.rotated(FRAC_PI_2) * 3.0;
        let (flame_a, flame_b) = (notch + side - heading, notch - side - heading);
        let tail = at - heading * 12.0;
        let cockpit = at + heading * 2.0;
        let (x0, y0) = ((at.x - reach).floor() as i32, (at.y - reach).floor() as i32);
        let (x1, y1) = ((at.x + reach).ceil() as i32, (at.y + reach).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let body = in_triangle(p, nose, left, notch) || in_triangle(p, nose, notch, right);
                let color = if body {
                    if (p - cockpit).length() < 1.6 {
                        WHITE
                    } else {
                        SHIP
                    }
                } else if flame && in_triangle(p, flame_a, flame_b, tail) {
                    FLAME
                } else {
                    continue;
                };
                fill_clipped(canvas, clip, Rect::new(clip.x + x, clip.y + y, 1, 1), color);
            }
        }
    }
}

#[cfg(test)]
mod tests;
