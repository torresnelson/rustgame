//! Dive screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses, drags and
//! releases act through [`Game::handle`]; frames come out on a [`Canvas`].

use crate::sprites::{BEETLE, BURST, MOTH, SHIP, WASP};
use dive_core::{
    Event as FieldEvent, FRect, Field, HALF, HEIGHT as FIELD_H, Held, Kind, PX, SHIP_Y, Sound,
    State, WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, contains, draw_box, draw_button,
    label, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "dive.best";
/// Banners ("STAGE 2", "SHIP HIT") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Stars in the sky behind the field.
const STARS: u32 = 48;

const MOTH_COLOR: Rgb = (60, 188, 252);
const WASP_COLOR: Rgb = GOLD;
const BEETLE_COLOR: Rgb = GREEN;
/// A commander after its first hit.
const HURT_COLOR: Rgb = (216, 0, 204);
const SHIP_COLOR: Rgb = WHITE;
const BULLET_COLOR: Rgb = (248, 120, 88);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Fire (also starts a game and goes on from a pause).
    Fire,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Shot => "shot",
        Sound::EnemyHit => "hit",
        Sound::CommanderHit => "armor",
        Sound::ShipHit => "boom",
        Sound::Dive => "dive",
        Sound::Stage => "stage",
        Sound::Bonus => "bonus",
        Sound::ExtraLife => "life",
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
    /// Where a pointer still held down is now.
    Drag {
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// A press here steers the ship to the finger's column and fires.
    pub steer: Rect,
    /// The pad drawn under the field (portrait), part of `steer`.
    pub pad: Option<Rect>,
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), STAGE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Just PAUSE: everything else is steering.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The field with its frame.
    pub fn frame(&self) -> Rect {
        let area = self.field_rect();
        Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8)
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    /// The field column under a canvas x.
    pub fn column(&self, x: i32) -> f32 {
        (x - self.field.0) as f32
    }

    fn rect(&self, r: FRect) -> Rect {
        let (x, y) = self.to_canvas((r.x, r.y));
        Rect::new(x, y, r.w.round() as i32, r.h.round() as i32)
    }
}

/// Sideways: scores left of the field, title, help and PAUSE right of it;
/// the lower half of the field steers.
pub fn landscape() -> Layout {
    Layout {
        size: (720, 430),
        field: (200, 15),
        steer: Rect::new(200, 205, 320, 225),
        pad: None,
        title_pos: Some((622, 40)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 15, 180, 44)),
            ("BEST", Rect::new(8, 67, 180, 44)),
            ("STAGE", Rect::new(8, 119, 86, 44)),
            ("LIVES", Rect::new(102, 119, 86, 44)),
        ],
        buttons: vec![Button::new("pause", "PAUSE", Rect::new(532, 371, 180, 44))],
        help: &[
            "LEFT, RIGHT OR A, D:",
            "  MOVE",
            "SPACE OR UP: FIRE",
            "P: PAUSE",
            "S: SOUND ON/OFF",
            "ENTER: START",
            "",
            "TOUCH: DRAG LOW ON",
            "THE FIELD TO STEER,",
            "THE SHIP FIRES WHILE",
            "YOU TOUCH",
        ],
        help_pos: (536, 80),
    }
}

/// Upright, the natural fit: scores on top, the field, and a steering pad
/// under it so the finger does not hide the ship.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 600),
        field: (8, 62),
        steer: Rect::new(0, 252, 336, 348),
        pad: Some(Rect::new(8, 474, 320, 118)),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 110, 44)),
            ("STAGE", Rect::new(118, 6, 60, 44)),
            ("LIVES", Rect::new(182, 6, 60, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(246, 6, 86, 44))],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger or mouse button steering, and the field column it points at.
#[derive(Clone, Copy, Debug)]
struct Steer {
    id: PointerId,
    column: f32,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// A fire press waiting for the next step, so a quick tap between two
    /// steps still shoots.
    fire_queued: bool,
    over_step: u64,
    /// Steering pointers, oldest first; the newest one steers.
    steering: Vec<Steer>,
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
            seed,
            sounds: Vec::new(),
            fire_queued: false,
            over_step: 0,
            steering: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, or a steering finger (which also fires).
    pub fn held(&self, keys: Held) -> Held {
        match self.steering.last() {
            Some(steer) => Held {
                target: Some(steer.column),
                fire: true,
                ..keys
            },
            None => Held {
                fire: keys.fire || self.fire_queued,
                ..keys
            },
        }
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self, keys: Held) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let held = self.held(keys);
        self.fire_queued = false;
        let event = self.field.step(held);
        let over = event == FieldEvent::GameOver;
        // The game over tune stands in for the last ship's blast.
        let sounds = self.field.take_sounds();
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::ShipHit));
        self.sounds.extend(sounds.map(sound_name));
        let text = match event {
            FieldEvent::Nothing => None,
            FieldEvent::ShipHit => Some("SHIP HIT".to_string()),
            FieldEvent::StageCleared => Some("STAGE CLEAR".to_string()),
            FieldEvent::BonusDone { perfect: true, .. } => Some("PERFECT! +5000".to_string()),
            FieldEvent::BonusDone { hits, .. } => Some(format!("HITS {hits}")),
            FieldEvent::StageStart => Some(self.stage_name()),
            FieldEvent::ExtraLife => Some("EXTRA SHIP".to_string()),
            FieldEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
        Outcome::Continue
    }

    fn stage_name(&self) -> String {
        if self.field.bonus() {
            "BONUS STAGE".to_string()
        } else {
            format!("STAGE {}", self.field.stage + 1)
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("chime");
                }
            }
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Fire) => self.fire_queued = true,
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                self.steering.retain(|s| s.id != id);
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.toggle_pause();
                } else if self.phase != Phase::Playing {
                    self.go();
                } else if contains(layout.steer, pos) {
                    self.steering.push(Steer {
                        id,
                        column: layout.column(pos.0),
                    });
                    self.fire_queued = true;
                }
            }
            Event::Drag { id, pos } => {
                if let Some(steer) = self.steering.iter_mut().find(|s| s.id == id) {
                    steer.column = layout.column(pos.0);
                }
            }
            Event::Release { id } => self.steering.retain(|s| s.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(1);
                self.field = Field::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = Some((self.stage_name(), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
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
            self.steering.clear();
            self.fire_queued = false;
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
        self.steering.clear();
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
        if let Some(pos) = layout.title_pos {
            title(canvas, "DIVE", pos, GOLD, 4);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "STAGE" => self.field.stage + 1,
                _ => self.field.lives,
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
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

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(canvas, layout.frame(), None);
        canvas.fill_rect(area, BACKGROUND);
        self.draw_stars(canvas, layout);
        let field = &self.field;
        for enemy in field.enemies.iter().filter(|e| e.present()) {
            // Wings beat slowly in the formation, fast in flight.
            let beat = if enemy.state == State::Formation {
                16
            } else {
                6
            };
            let frame = ((field.clock / beat) % 2) as usize;
            let (rows, mut color, accent) = enemy_look(enemy.kind);
            if enemy.hits > 0 && enemy.kind == Kind::Beetle {
                color = HURT_COLOR;
            }
            let at = layout.to_canvas((enemy.pos.0 - HALF, enemy.pos.1 - HALF));
            sprite(canvas, &rows[frame], at, (color, accent), area);
        }
        for shot in &field.shots {
            canvas.fill_rect(clip(layout.rect(shot.rect()), area), WHITE);
        }
        for bullet in &field.bullets {
            canvas.fill_rect(clip(layout.rect(bullet.rect()), area), BULLET_COLOR);
        }
        if self.phase != Phase::Over && field.respawn == 0 {
            let at = layout.to_canvas((field.ship_x - HALF, SHIP_Y - HALF));
            sprite(canvas, &SHIP, at, (SHIP_COLOR, RED), area);
        }
        for pop in &field.pops {
            match pop.points {
                Some(points) => {
                    let (x, y) = layout.to_canvas((pop.x, pop.y));
                    let x = x.clamp(area.x + 12, area.x + area.w - 12);
                    centered(canvas, &points.to_string(), (x, y), GOLD, 1);
                }
                None => {
                    let at = layout.to_canvas((pop.x - HALF, pop.y - HALF));
                    sprite(canvas, &BURST, at, (WHITE, GOLD), area);
                }
            }
        }
        if !self.sound_on {
            // Under the ship, where nothing else is drawn.
            let (x, y) = layout.to_canvas((4.0, FIELD_H - 12.0));
            label(canvas, "SOUND OFF", (x, y), DIM, 1);
        }
    }

    /// A slow starfield falling behind the action.
    fn draw_stars(&self, canvas: &mut Canvas, layout: &Layout) {
        let drift = (self.steps / 3) as u32;
        for i in 0..STARS {
            let hash = i.wrapping_mul(2_654_435_761);
            let x = (hash % FIELD_W as u32) as f32;
            let y = ((hash / 7 + drift) % FIELD_H as u32) as f32;
            let (cx, cy) = layout.to_canvas((x, y));
            let color = if i % 5 == 0 { WHITE } else { DIM };
            canvas.fill_rect(Rect::new(cx, cy, 1, 1), color);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => {
                self.draw_legend(canvas, layout);
                vec![
                    ("DIVE", GOLD),
                    ("TAP OR SPACE", WHITE),
                    (best.as_str(), DIM),
                ]
            }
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
                    let y = area.y + 200;
                    centered(canvas, text, (middle, y), GOLD, 2);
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

    /// What each enemy is worth in its slot and diving, under the ready
    /// box.
    fn draw_legend(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let (x, mut y) = (area.x + area.w / 2 - 70, area.y + 224);
        label(canvas, "FORMED  DIVING", (x + 32, y - 18), DIM, 1);
        for kind in [Kind::Beetle, Kind::Wasp, Kind::Moth] {
            let (rows, color, accent) = enemy_look(kind);
            sprite(canvas, &rows[0], (x, y), (color, accent), area);
            let text = format!("{:<6}  {}", kind.points(false), kind.points(true));
            label(canvas, &text, (x + 32, y + 4), WHITE, 1);
            y += 26;
        }
        label(canvas, "BEETLES TAKE TWO HITS", (x - 10, y + 6), DIM, 1);
    }
}

/// A rectangle cut to the part inside `clip` (empty when outside).
fn clip(r: Rect, clip: Rect) -> Rect {
    let x0 = r.x.max(clip.x);
    let y0 = r.y.max(clip.y);
    let x1 = (r.x + r.w).min(clip.x + clip.w);
    let y1 = (r.y + r.h).min(clip.y + clip.h);
    Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

/// An enemy's two frames, colour and accent.
fn enemy_look(kind: Kind) -> (&'static [[&'static str; 8]; 2], Rgb, Rgb) {
    match kind {
        Kind::Moth => (&MOTH, MOTH_COLOR, WHITE),
        Kind::Wasp => (&WASP, WASP_COLOR, RED),
        Kind::Beetle => (&BEETLE, BEETLE_COLOR, GOLD),
    }
}

/// Draw `rows` with its top-left at `(x, y)`, each cell `PX` pixels, only
/// inside `area`: `#` cells in the colour, `o` cells in the accent.
fn sprite(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    (color, accent): (Rgb, Rgb),
    area: Rect,
) {
    let px = PX as i32;
    for (r, line) in rows.iter().enumerate() {
        for (c, cell) in line.bytes().enumerate() {
            let color = match cell {
                b'#' => color,
                b'o' => accent,
                _ => continue,
            };
            let rect = Rect::new(x + c as i32 * px, y + r as i32 * px, px, px);
            canvas.fill_rect(clip(rect, area), color);
        }
    }
}

#[cfg(test)]
mod tests;
