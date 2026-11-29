//! Runner screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys held as [`Controls`];
//! presses, moves and releases act through [`Game::handle`]; frames come
//! out on a [`Canvas`].

use pixelfont::Rect;
use runner_core::{
    Cause, Controls, DUCK_H, Event as RunEvent, FLYER_BOTTOM, GROUND_Y, HEIGHT as FIELD_H, Kind,
    PX_PER_METRE, Run, STAND_H, Sound, State, WIDTH as FIELD_W,
};
use sandbox_ui::widgets::{
    BACKGROUND, BOX_BLUE, DIM, GOLD, GREEN, GREY, RED, WHITE, center, centered, draw_box,
    draw_button, label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, SWIPE_DISTANCE, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "runner.best";
/// Banners ("NEW BEST", "500 M") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// A distance banner every this many metres.
pub const BANNER_METRES: u32 = 500;

const SOIL: Rgb = (120, 72, 40);
const GRASS: Rgb = (56, 168, 56);
const HILLS: Rgb = (24, 32, 72);
const STONE: Rgb = (148, 132, 116);
const HULL: Rgb = (200, 200, 216);
const BODY: Rgb = (232, 112, 40);
const FLYER: Rgb = (168, 72, 216);
const GEM: Rgb = (64, 224, 248);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Jump (also starts a game).
    Jump,
    Duck,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the run.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Jump => "jump",
        Sound::Land => "land",
        Sound::Duck => "duck",
        Sound::Gem => "gem",
        Sound::Tick => "tick",
        Sound::Hit => "hit",
        Sound::Fall => "fall",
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
    /// Where a finger or mouse button held down is now.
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
    Jump,
    Duck,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// DIST, GEMS and SPEED.
    pub readouts: Vec<(&'static str, Rect)>,
    /// Jump and duck (both held) and pause.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }
}

/// The three readouts in a row starting at `(x, y)`, `step` apart.
fn readouts(x: i32, y: i32, width: i32, step: i32) -> Vec<(&'static str, Rect)> {
    ["DIST", "GEMS", "SPEED"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, Rect::new(x + i as i32 * step, y, width, 40)))
        .collect()
}

/// Wide: scores and DUCK on the left, the field in the middle with the
/// readouts under it, pause, help and JUMP on the right, a thumb each.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (140, 12),
        title_pos: Some((68, 24)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 48, 128, 40)),
            ("BEST", Rect::new(4, 100, 128, 40)),
        ],
        readouts: readouts(140, 228, 112, 124),
        buttons: vec![
            Button::new("duck", "DUCK", Rect::new(4, 220, 128, 132)),
            Button::new("pause", "PAUSE", Rect::new(508, 8, 128, 40)),
            Button::new("jump", "JUMP", Rect::new(508, 220, 128, 132)),
        ],
        help: &[
            "SPACE, UP, W:",
            "JUMP, HOLD FOR",
            "HIGHER",
            "DOWN, S: DUCK",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "",
            "JUMP BLOCKS AND",
            "GAPS, DUCK UNDER",
            "FLYERS.",
        ],
        help_pos: (512, 62),
    }
}

/// Upright: scores on top, the field and readouts, then JUMP over DUCK,
/// the width of the screen.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 620),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 140, 44)),
            ("BEST", Rect::new(148, 8, 140, 44)),
        ],
        readouts: readouts(8, 284, 116, 122),
        buttons: vec![
            Button::new("pause", "II", Rect::new(292, 8, 80, 44)),
            Button::new("jump", "JUMP", Rect::new(4, 336, 368, 136)),
            Button::new("duck", "DUCK", Rect::new(4, 480, 368, 136)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button held down, and where a swipe is measured
/// from.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    role: Role,
    anchor: (i32, i32),
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
    /// The best has been passed this run (its sting played).
    passed_best: bool,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            run: Run::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            rng,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            passed_best: false,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus every finger and mouse button down.
    pub fn controls(&self, keys: Controls) -> Controls {
        let holds = |role: Role| self.presses.iter().any(|p| p.role == role);
        Controls {
            jump: keys.jump || holds(Role::Jump),
            duck: keys.duck || holds(Role::Duck),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Controls) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let metres = self.run.metres();
        let event = self.run.step(self.controls(keys));
        let sounds = self.run.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        if self.run.metres() / BANNER_METRES > metres / BANNER_METRES {
            let reached = self.run.metres() / BANNER_METRES * BANNER_METRES;
            self.show(format!("{reached} M"));
        }
        if !self.passed_best && self.best > 0 && self.run.score() > self.best {
            self.passed_best = true;
            self.sounds.push("best");
            self.show("NEW BEST".to_string());
        }
        match event {
            RunEvent::Nothing => {}
            RunEvent::Crashed(_) => {
                self.banner = None;
                self.presses.clear();
            }
            RunEvent::Over => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("gem"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start | Key::Jump) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Jump) => self.run.press_jump(),
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id != id);
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                    return Outcome::Continue;
                }
                if self.phase != Phase::Playing {
                    self.go();
                    return Outcome::Continue;
                }
                let role = if button == Some("duck") {
                    Role::Duck
                } else {
                    self.run.press_jump();
                    Role::Jump
                };
                self.presses.push(Press {
                    id,
                    role,
                    anchor: pos,
                });
            }
            Event::Move { id, pos } => self.swipe(id, pos),
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// A held press that moved [`SWIPE_DISTANCE`] down turns into a duck;
    /// one that moved as far up turns into a jump.
    fn swipe(&mut self, id: PointerId, pos: (i32, i32)) {
        let Some(press) = self.presses.iter_mut().find(|p| p.id == id) else {
            return;
        };
        let down = pos.1 - press.anchor.1;
        let role = match press.role {
            Role::Jump if down >= SWIPE_DISTANCE => Role::Duck,
            Role::Duck if down <= -SWIPE_DISTANCE => Role::Jump,
            _ => return,
        };
        press.role = role;
        press.anchor = pos;
        if role == Role::Jump {
            self.run.press_jump();
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.run = Run::new(self.rng.u64(..));
                self.new_best = false;
                self.passed_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.presses.clear();
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready
    /// screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
        self.presses.clear();
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.presses.clear();
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.run.score() > self.best {
            self.best = self.run.score();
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
        if self.run.score() > self.best {
            self.best = self.run.score();
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        if let Some(pos) = layout.title_pos {
            title(canvas, "RUNNER", pos, GOLD, 3);
        }
        let speed = (self.run.speed() * 60.0 / PX_PER_METRE).round() as u32;
        for &(name, rect) in layout.stat_boxes.iter().chain(&layout.readouts) {
            let value = match name {
                "SCORE" => self.run.score().to_string(),
                "BEST" => self.best.max(self.run.score()).to_string(),
                "DIST" => format!("{}M", self.run.metres()),
                "GEMS" => self.run.gems.to_string(),
                _ => format!("{speed}M/S"),
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        let held = self.controls(Controls::default());
        for button in &layout.buttons {
            let on = match button.action {
                "jump" => held.jump,
                "duck" => held.duck,
                _ => false,
            };
            draw_button(canvas, button, if on { GOLD } else { WHITE });
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8),
            None,
        );
        canvas.fill_rect(field, BACKGROUND);
        let run = &self.run;
        let left = run.view_left();
        let ground = field.y + GROUND_Y as i32;
        let paint = |canvas: &mut Canvas, rect: Rect, color: Rgb| fill(canvas, field, rect, color);

        // Stars and hills far away, scrolling slower than the ground.
        let mut stars = fastrand::Rng::with_seed(run.seed);
        for _ in 0..30 {
            let x = (stars.f32() * FIELD_W - left * 0.05).rem_euclid(FIELD_W);
            let y = stars.f32() * (GROUND_Y - 60.0);
            canvas.set(field.x + x as i32, field.y + y as i32, DIM);
        }
        for column in 0..field.w {
            let x = (left * 0.3 + column as f32) / 40.0;
            let height = 22.0 + 10.0 * x.sin() + 6.0 * (x * 2.7).sin();
            let top = ground - height as i32;
            paint(
                canvas,
                Rect::new(field.x + column, top, 1, ground - top),
                HILLS,
            );
        }

        // The ground, then the gaps cut out of it.
        let bottom = field.y + field.h;
        paint(
            canvas,
            Rect::new(field.x, ground, field.w, bottom - ground),
            SOIL,
        );
        paint(canvas, Rect::new(field.x, ground, field.w, 3), GRASS);
        let stripe = (left / 16.0).floor() * 16.0 - left;
        for i in 0..=(field.w / 16) {
            let x = field.x + (stripe + i as f32 * 16.0).round() as i32;
            paint(canvas, Rect::new(x, ground + 8, 3, 2), shade(SOIL, -0.3));
            paint(
                canvas,
                Rect::new(x + 8, ground + 18, 3, 2),
                shade(SOIL, -0.3),
            );
        }
        let to_x = |x: f32| field.x + (x - left).round() as i32;
        for o in &run.course.obstacles {
            let (x, w) = (to_x(o.x), o.w.round() as i32);
            match o.kind {
                Kind::Gap => {
                    paint(canvas, Rect::new(x, ground, w, bottom - ground), BLACK);
                    paint(
                        canvas,
                        Rect::new(x, ground, 2, bottom - ground),
                        shade(SOIL, -0.5),
                    );
                    let far = x + w - 2;
                    paint(
                        canvas,
                        Rect::new(far, ground, 2, bottom - ground),
                        shade(SOIL, -0.5),
                    );
                }
                Kind::Block => {
                    let h = o.h as i32;
                    let rect = Rect::new(x, ground - h, w, h);
                    paint(canvas, rect, STONE);
                    paint(canvas, Rect::new(x, ground - h, w, 2), shade(STONE, 0.5));
                    paint(
                        canvas,
                        Rect::new(x + w - 2, ground - h, 2, h),
                        shade(STONE, -0.5),
                    );
                    paint(
                        canvas,
                        Rect::new(x, ground - h / 2, w, 1),
                        shade(STONE, -0.3),
                    );
                }
                Kind::Flyer => {
                    let top = ground - (o.h + FLYER_BOTTOM) as i32;
                    self.draw_flyer(canvas, field, (x, top));
                }
            }
        }
        for gem in &run.course.gems {
            let (x, y) = (to_x(gem.x), field.y + gem.y.round() as i32);
            for (row, half) in [1, 2, 3, 4, 4, 3, 2, 1].into_iter().enumerate() {
                let y = y - 4 + row as i32;
                paint(canvas, Rect::new(x - half, y, 2 * half, 1), GEM);
            }
            paint(canvas, Rect::new(x - 1, y - 2, 1, 1), WHITE);
        }
        self.draw_runner(
            canvas,
            field,
            (to_x(run.runner.x), field.y + run.runner.y.round() as i32),
        );
        if !self.sound_on {
            label(canvas, "SOUND OFF", (field.x + 4, field.y + 4), DIM, 1);
        }
    }

    /// A buzzing flyer with flapping wings, its box's top-left at `at`.
    fn draw_flyer(&self, canvas: &mut Canvas, field: Rect, (x, y): (i32, i32)) {
        let wings = if (self.steps / 6).is_multiple_of(2) {
            0
        } else {
            6
        };
        fill(
            canvas,
            field,
            Rect::new(x, y + wings, 5, 2),
            shade(FLYER, 0.4),
        );
        fill(
            canvas,
            field,
            Rect::new(x + 11, y + wings, 5, 2),
            shade(FLYER, 0.4),
        );
        fill(canvas, field, Rect::new(x + 4, y + 2, 8, 6), FLYER);
        fill(canvas, field, Rect::new(x + 5, y + 4, 2, 2), WHITE);
        fill(canvas, field, Rect::new(x + 5, y + 5, 1, 1), BLACK);
    }

    /// The little robot, its left foot at `(x, feet)`; it blinks after a
    /// hit.
    fn draw_runner(&self, canvas: &mut Canvas, field: Rect, (x, feet): (i32, i32)) {
        let run = &self.run;
        if matches!(run.state, State::Down(left, Cause::Hit) if left % 8 < 4) {
            return;
        }
        let runner = run.runner;
        let mut part = |dx: i32, dy: i32, w: i32, h: i32, color: Rgb| {
            fill(canvas, field, Rect::new(x + dx, dy, w, h), color);
        };
        if runner.ducking {
            let top = feet - DUCK_H as i32;
            part(2, top, 10, 5, HULL);
            part(7, top + 1, 5, 2, BOX_BLUE);
            part(9, top + 1, 2, 1, GREEN);
            part(0, top + 5, 10, 3, BODY);
            part(1, top + 8, 3, 2, GREY);
            part(7, top + 8, 3, 2, GREY);
            return;
        }
        let top = feet - STAND_H as i32;
        part(5, top, 2, 1, RED);
        part(5, top + 1, 2, 1, GREY);
        part(1, top + 2, 10, 7, HULL);
        part(5, top + 4, 6, 3, BOX_BLUE);
        part(8, top + 5, 2, 1, GREEN);
        part(4, top + 9, 4, 1, GREY);
        part(2, top + 10, 8, 5, BODY);
        // Legs: a two-frame stride on the ground, tucked in the air.
        let stride = (runner.x / 9.0) as i32 % 2;
        let (back, front) = match (runner.on_ground, stride) {
            (false, _) => (2, 2),
            (true, 0) => (3, 2),
            (true, _) => (2, 3),
        };
        part(2, top + 15, 3, back, GREY);
        part(7, top + 15, 3, front, GREY);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let distance = format!("DIST {} M", self.run.metres());
        let score = format!("SCORE {}", self.run.score());
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("RUNNER", GOLD),
                ("TAP OR SPACE", WHITE),
                (best.as_str(), DIM),
            ],
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![
                    ("GAME OVER", GOLD),
                    (distance.as_str(), WHITE),
                    (score.as_str(), WHITE),
                ];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                } else {
                    lines.push((best.as_str(), DIM));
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

/// Fill the part of `rect` inside `clip` (the field), so things at its
/// edges do not spill over the panels.
fn fill(canvas: &mut Canvas, clip: Rect, rect: Rect, color: Rgb) {
    let x0 = rect.x.max(clip.x);
    let y0 = rect.y.max(clip.y);
    let x1 = (rect.x + rect.w).min(clip.x + clip.w);
    let y1 = (rect.y + rect.h).min(clip.y + clip.h);
    if x0 < x1 && y0 < y1 {
        canvas.fill_rect(Rect::new(x0, y0, x1 - x0, y1 - y0), color);
    }
}

#[cfg(test)]
mod tests;
