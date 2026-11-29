//! Defend screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the arrow keys held ([`Steer`]);
//! presses, taps and mouse moves act through [`Game::handle`]; frames come
//! out on a [`Canvas`].

use defend_core::{
    Blast, BlastKind, DOME_RADIUS, DOME_X, Event as FieldEvent, Field, GROUND_Y, HEIGHT as FIELD_H,
    Kind, Sound, Stage, TOWER_AMMO, TOWER_X, Threat, Vec2, WIDTH as FIELD_W, clamp_aim,
    launch_point,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, BOX_BLUE, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button,
    label, shade,
};
use sandbox_ui::{BLACK, Canvas, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "defend.best";
/// Banners ("WAVE 2", "DOME RESTORED") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The crosshair moves this many px per step while an arrow is held.
pub const CROSSHAIR_SPEED: f32 = 3.0;
/// Background stars.
const STAR_COUNT: u32 = 40;

const DOME: Rgb = (60, 188, 252);
const GROUND: Rgb = (84, 84, 100);
const CRATER: Rgb = (56, 56, 72);
const TOWER: Rgb = (172, 172, 188);
const RUBBLE: Rgb = (100, 72, 60);
const METEOR: Rgb = (248, 120, 88);
const DRONE: Rgb = (216, 0, 204);
const STAR: Rgb = (60, 60, 100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Start,
    /// Space: fire from the nearest ready tower.
    Fire,
    /// Q, W or S, E: fire from the left, centre or right tower.
    FireFrom(usize),
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The arrow keys held, which move the crosshair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steer {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Launch => "launch",
        Sound::Burst => "burst",
        Sound::Destroyed => "destroyed",
        Sound::Chain => "chain",
        Sound::DomeLost => "dome_lost",
        Sound::TowerLost => "tower_lost",
        Sound::Wave => "wave",
        Sound::Count => "count",
        Sound::Restore => "restore",
        Sound::Empty => "empty",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// A tap or click.
    Press { pos: (i32, i32) },
    /// The mouse moved here.
    Hover { pos: (i32, i32) },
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// SCORE, WAVE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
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

    /// The field point under a canvas pixel, if it is on the frame or
    /// inside it.
    pub fn to_field(&self, (x, y): (i32, i32)) -> Option<Vec2> {
        let frame = self.frame();
        let inside = x >= frame.x && y >= frame.y && x < frame.x + frame.w && y < frame.y + frame.h;
        inside.then(|| {
            Vec2::new(
                (x - self.field.0) as f32 + 0.5,
                (y - self.field.1) as f32 + 0.5,
            )
        })
    }
}

/// Wide screens: the score and help on the left, the best and PAUSE on
/// the right.
pub fn landscape() -> Layout {
    Layout {
        size: (600, 264),
        field: (140, 12),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 128, 44)),
            ("WAVE", Rect::new(4, 60, 128, 44)),
            ("BEST", Rect::new(468, 8, 128, 44)),
        ],
        buttons: vec![Button::new("pause", "PAUSE", Rect::new(468, 60, 128, 44))],
        help: &[
            "TAP OR CLICK: FIRE",
            "ARROWS: AIM",
            "Q W E: FIRE FROM",
            "  LEFT MID RIGHT",
            "SPACE: NEAREST",
            "P: PAUSE",
            "M: SOUND",
        ],
        help_pos: (8, 116),
    }
}

/// Upright phones: the scores over the field, a hint under it.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 340),
        field: (8, 64),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 112, 44)),
            ("WAVE", Rect::new(120, 8, 64, 44)),
            ("BEST", Rect::new(188, 8, 88, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(280, 8, 52, 44))],
        help: &["TAP WHERE A BLAST SHOULD BURST"],
        help_pos: (8, 318),
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Where the keys (and the mouse) aim.
    pub crosshair: Vec2,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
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
            crosshair: Vec2::new(FIELD_W / 2.0, FIELD_H / 2.0),
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, steer: Steer) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let axis = |minus: bool, plus: bool| f32::from(i8::from(plus) - i8::from(minus));
        let moved = Vec2::new(axis(steer.left, steer.right), axis(steer.up, steer.down));
        self.crosshair = clamp_aim(self.crosshair + moved * CROSSHAIR_SPEED);
        let until = self.steps + BANNER_STEPS;
        let event = self.field.step();
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            FieldEvent::Nothing | FieldEvent::Cleared => {}
            FieldEvent::Restored => self.banner = Some(("DOME RESTORED".to_string(), until)),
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
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("resume"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Fire) => self.fire(None),
            Event::Key(Key::FireFrom(tower)) => self.fire(Some(tower)),
            Event::Press { pos } => {
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.toggle_pause();
                } else if self.phase != Phase::Playing {
                    self.go();
                } else if let Some(point) = layout.to_field(pos) {
                    self.crosshair = clamp_aim(point);
                    self.fire(None);
                }
            }
            Event::Hover { pos } => {
                if let Some(point) = layout.to_field(pos) {
                    self.crosshair = clamp_aim(point);
                }
            }
        }
        Outcome::Continue
    }

    /// Fire at the crosshair while playing; otherwise start or go on.
    fn fire(&mut self, tower: Option<usize>) {
        if self.phase == Phase::Playing {
            self.field.fire(self.crosshair, tower);
            let sounds = self.field.take_sounds();
            self.sounds.extend(sounds.into_iter().map(sound_name));
        } else {
            self.go();
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.field = Field::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some(("WAVE 1".to_string(), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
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
        self.sounds.push("over");
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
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
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let clip = layout.field_rect();
        canvas.fill_rect(clip, BACKGROUND);
        draw_stars(canvas, layout);
        let field = &self.field;
        draw_ground(canvas, layout);
        for (i, &x) in DOME_X.iter().enumerate() {
            draw_dome(canvas, layout, x, field.domes[i], self.steps);
        }
        for (i, tower) in field.towers.iter().enumerate() {
            draw_tower(canvas, layout, i, tower.standing, tower.ammo);
        }
        for threat in &field.threats {
            draw_threat(canvas, layout, threat, self.steps);
        }
        for shot in &field.interceptors {
            let (from, pos) = (layout.to_canvas(shot.from), layout.to_canvas(shot.pos));
            draw_line(canvas, clip, from, pos, shade(BOX_BLUE, 0.2));
            fill_clipped(canvas, clip, Rect::new(pos.0 - 1, pos.1 - 1, 2, 2), WHITE);
            draw_mark(canvas, layout, shot.target, 2, GOLD);
        }
        for blast in &field.blasts {
            draw_blast(canvas, layout, blast, self.steps);
        }
        if self.phase == Phase::Playing && field.stage == Stage::Attack {
            draw_mark(canvas, layout, self.crosshair, 4, WHITE);
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", (clip.x + 4, clip.y + 4), DIM, 1);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("DEFEND", GOLD),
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
                let top = field.y + 40;
                if matches!(self.field.stage, Stage::Tally | Stage::Break(_)) {
                    let multiplier = Field::multiplier(self.field.wave);
                    let text = format!("BONUS {}", self.field.bonus);
                    centered(canvas, &text, (middle, top), GOLD, 2);
                    let times = format!("X{multiplier}");
                    centered(canvas, &times, (middle, top + 22), WHITE, 1);
                }
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, _)) = banner {
                    centered(canvas, text, (middle, top + 44), GOLD, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 40,
            field.y + field.h / 2 - height / 2 - 20,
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

/// A one pixel line from `a` to `b` (canvas pixels), inside `clip`.
fn draw_line(canvas: &mut Canvas, clip: Rect, a: (i32, i32), b: (i32, i32), color: Rgb) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        let x = a.0 + dx * i / steps;
        let y = a.1 + dy * i / steps;
        fill_clipped(canvas, clip, Rect::new(x, y, 1, 1), color);
    }
}

/// A filled disc in field pixels, inside the field.
fn draw_disc(canvas: &mut Canvas, layout: &Layout, centre: Vec2, radius: f32, color: Rgb) {
    let clip = layout.field_rect();
    let (top, bottom) = ((centre.y - radius).floor(), (centre.y + radius).ceil());
    let mut y = top;
    while y < bottom {
        let dy = y + 0.5 - centre.y;
        if dy.abs() <= radius {
            let half = (radius * radius - dy * dy).sqrt();
            let (x0, x1) = ((centre.x - half).round(), (centre.x + half).round());
            let (cx, cy) = layout.to_canvas(Vec2::new(x0, y));
            let rect = Rect::new(cx, cy, (x1 - x0) as i32, 1);
            fill_clipped(canvas, clip, rect, color);
        }
        y += 1.0;
    }
}

/// A plus-shaped mark at `at` with arms `arm` px long and a gap in the
/// middle: the crosshair, and where interceptors will burst.
fn draw_mark(canvas: &mut Canvas, layout: &Layout, at: Vec2, arm: i32, color: Rgb) {
    let clip = layout.field_rect();
    let (x, y) = layout.to_canvas(at);
    for rect in [
        Rect::new(x - arm - 1, y, arm, 1),
        Rect::new(x + 2, y, arm, 1),
        Rect::new(x, y - arm - 1, 1, arm),
        Rect::new(x, y + 2, 1, arm),
    ] {
        fill_clipped(canvas, clip, rect, color);
    }
}

/// A fixed scatter of dim stars above the ground.
fn draw_stars(canvas: &mut Canvas, layout: &Layout) {
    let mut state: u32 = 0x1F2E_3D4C;
    for _ in 0..STAR_COUNT {
        // xorshift32: the same sky every frame.
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let x = (state % FIELD_W as u32) as i32;
        let y = (state / FIELD_W as u32 % GROUND_Y as u32) as i32;
        canvas.set(layout.field.0 + x, layout.field.1 + y, STAR);
    }
}

/// The grey crater floor with a few dark pits.
fn draw_ground(canvas: &mut Canvas, layout: &Layout) {
    let (x, y) = layout.to_canvas(Vec2::new(0.0, GROUND_Y));
    let depth = (FIELD_H - GROUND_Y) as i32;
    canvas.fill_rect(Rect::new(x, y, FIELD_W as i32, depth), GROUND);
    canvas.fill_rect(Rect::new(x, y, FIELD_W as i32, 1), shade(GROUND, 0.3));
    for pit in [12, 44, 78, 112, 141, 178, 212, 241, 274, 309] {
        let row = 4 + pit % 3 * 3;
        canvas.fill_rect(Rect::new(x + pit, y + row, 6, 2), CRATER);
    }
}

/// A glowing half disc, or a heap of rubble once it is lost.
fn draw_dome(canvas: &mut Canvas, layout: &Layout, x: f32, standing: bool, steps: u64) {
    let clip = layout.field_rect();
    let base = Vec2::new(x, GROUND_Y);
    if !standing {
        for (dx, h) in [(-7, 2), (-3, 4), (1, 3), (5, 2)] {
            let (cx, cy) = layout.to_canvas(base + Vec2::new(dx as f32, -(h as f32)));
            fill_clipped(canvas, clip, Rect::new(cx, cy, 3, h), RUBBLE);
        }
        return;
    }
    let glow = if (steps / 20).is_multiple_of(2) {
        0.1
    } else {
        0.0
    };
    for row in 0..DOME_RADIUS as i32 {
        let dy = row as f32 + 0.5;
        let half = (DOME_RADIUS * DOME_RADIUS - dy * dy).sqrt().round() as i32;
        let (cx, cy) = layout.to_canvas(base);
        let rect = Rect::new(cx - half, cy - 1 - row, half * 2, 1);
        let color = if row == DOME_RADIUS as i32 - 1 || half * 2 < 6 {
            shade(DOME, -0.3)
        } else {
            shade(DOME, glow)
        };
        fill_clipped(canvas, clip, rect, color);
    }
    // A lit window and the shine on the glass.
    let (cx, cy) = layout.to_canvas(base);
    fill_clipped(canvas, clip, Rect::new(cx - 1, cy - 4, 2, 3), GOLD);
    fill_clipped(canvas, clip, Rect::new(cx - 5, cy - 7, 2, 1), WHITE);
}

/// A launch tower with its interceptors left as pips on the ground, or
/// rubble.
fn draw_tower(canvas: &mut Canvas, layout: &Layout, tower: usize, standing: bool, ammo: u32) {
    let clip = layout.field_rect();
    let (x, y) = layout.to_canvas(Vec2::new(TOWER_X[tower], GROUND_Y));
    if !standing {
        fill_clipped(canvas, clip, Rect::new(x - 6, y - 3, 12, 3), RUBBLE);
        fill_clipped(canvas, clip, Rect::new(x - 2, y - 5, 4, 2), RUBBLE);
        return;
    }
    for row in 0..10 {
        let half = 6 - row / 2;
        fill_clipped(
            canvas,
            clip,
            Rect::new(x - half, y - 1 - row, half * 2, 1),
            TOWER,
        );
    }
    let (tx, ty) = layout.to_canvas(launch_point(tower));
    fill_clipped(canvas, clip, Rect::new(tx - 1, ty - 1, 2, 3), GOLD);
    for i in 0..TOWER_AMMO.min(ammo) as i32 {
        let (col, row) = (i % 5, i / 5);
        let pip = Rect::new(x - 9 + col * 4, y + 4 + row * 4, 2, 2);
        fill_clipped(canvas, clip, pip, WHITE);
    }
}

/// A threat: a fading trail from where it began and a blinking head; a
/// drone is a little saucer.
fn draw_threat(canvas: &mut Canvas, layout: &Layout, threat: &Threat, steps: u64) {
    let clip = layout.field_rect();
    let (x, y) = layout.to_canvas(threat.pos);
    if threat.kind == Kind::Drone {
        fill_clipped(canvas, clip, Rect::new(x - 6, y - 1, 12, 3), DRONE);
        fill_clipped(
            canvas,
            clip,
            Rect::new(x - 3, y - 4, 6, 3),
            shade(DRONE, 0.4),
        );
        let light = if steps % 16 < 8 { GOLD } else { WHITE };
        fill_clipped(canvas, clip, Rect::new(x - 5, y, 2, 1), light);
        fill_clipped(canvas, clip, Rect::new(x + 3, y, 2, 1), light);
        return;
    }
    let trail = match threat.kind {
        Kind::Streak => RED,
        Kind::Splitter => GOLD,
        _ => METEOR,
    };
    draw_line(
        canvas,
        clip,
        layout.to_canvas(threat.start),
        (x, y),
        shade(trail, -0.45),
    );
    let head = if steps % 8 < 4 { WHITE } else { trail };
    fill_clipped(canvas, clip, Rect::new(x - 1, y - 1, 3, 3), head);
}

/// A blast: a disc flickering through hot colours, with a bright core
/// while it grows.
fn draw_blast(canvas: &mut Canvas, layout: &Layout, blast: &Blast, steps: u64) {
    let radius = blast.radius();
    if radius < 0.5 {
        return;
    }
    let colors: [Rgb; 3] = match blast.kind {
        BlastKind::Burst => [WHITE, GOLD, DOME],
        BlastKind::Chain => [GOLD, METEOR, WHITE],
        BlastKind::Impact => [METEOR, RED, GOLD],
    };
    let color = colors[(steps / 3 % 3) as usize];
    draw_disc(canvas, layout, blast.pos, radius, color);
    if blast.age < blast.shape().grow {
        draw_disc(canvas, layout, blast.pos, radius * 0.4, WHITE);
    }
}

#[cfg(test)]
mod tests;
