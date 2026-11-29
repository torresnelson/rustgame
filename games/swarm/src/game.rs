//! Swarm screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses and
//! releases act through [`Game::handle`]; frames come out on a [`Canvas`].

use crate::sprites::{BEETLE, BLOB, BOMB, BURST, CANNON, FLYER, MOTH};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button, label, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use swarm_core::{
    CANNON_H, CANNON_Y, CREATURE_H, CREATURE_W, Event as FieldEvent, FLYER_Y, FRect, Field,
    GROUND_Y, HEIGHT as FIELD_H, Held, Kind, PX, SHELTER_COLUMNS, SHELTER_ROWS, Sound,
    WIDTH as FIELD_W, bomb_rect, shot_rect,
};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "swarm.best";
/// Banners ("WAVE 2", "EXTRA LIFE") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

const MOTH_COLOR: Rgb = (216, 0, 204);
const BEETLE_COLOR: Rgb = GOLD;
const BLOB_COLOR: Rgb = (60, 188, 252);
const CANNON_COLOR: Rgb = (172, 252, 92);
const SHELTER_COLOR: Rgb = GREEN;
const BOMB_COLOR: Rgb = (248, 120, 88);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    /// Fire (also starts a game).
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
        Sound::March(0) => "march0",
        Sound::March(1) => "march1",
        Sound::March(2) => "march2",
        Sound::March(_) => "march3",
        Sound::Shot => "shot",
        Sound::Hit => "hit",
        Sound::CannonHit => "boom",
        Sound::Flyer => "flyer",
        Sound::FlyerHit => "bonus",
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
    Fire,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), WAVE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// LEFT, RIGHT and FIRE (held), and PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    fn rect(&self, r: FRect) -> Rect {
        let (x, y) = self.to_canvas((r.x, r.y));
        Rect::new(x, y, r.w.round() as i32, r.h.round() as i32)
    }
}

/// Sideways: move buttons left of the field, FIRE on the right, for two
/// thumbs.
pub fn landscape() -> Layout {
    Layout {
        size: (720, 430),
        field: (160, 15),
        title_pos: Some((604, 40)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 15, 140, 44)),
            ("BEST", Rect::new(8, 67, 140, 44)),
            ("WAVE", Rect::new(8, 119, 66, 44)),
            ("LIVES", Rect::new(82, 119, 66, 44)),
        ],
        buttons: vec![
            Button::new("left", "<", Rect::new(8, 250, 66, 166)),
            Button::new("right", ">", Rect::new(82, 250, 66, 166)),
            Button::new("pause", "PAUSE", Rect::new(496, 190, 216, 44)),
            Button::new("fire", "FIRE", Rect::new(496, 250, 216, 166)),
        ],
        help: &[
            "LEFT, RIGHT OR A, D: MOVE",
            "SPACE OR UP: FIRE",
            "P: PAUSE, S: SOUND ON/OFF",
            "ENTER: START",
            "",
            "TOUCH: HOLD < OR > TO MOVE",
            "AND FIRE TO SHOOT",
        ],
        help_pos: (500, 80),
    }
}

/// Upright: the field on top, thumb buttons under it.
pub fn portrait() -> Layout {
    Layout {
        size: (336, 600),
        field: (8, 62),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 110, 44)),
            ("WAVE", Rect::new(118, 6, 60, 44)),
            ("LIVES", Rect::new(182, 6, 60, 44)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(246, 6, 86, 44)),
            Button::new("left", "<", Rect::new(8, 476, 96, 116)),
            Button::new("right", ">", Rect::new(112, 476, 96, 116)),
            Button::new("fire", "FIRE", Rect::new(216, 476, 112, 116)),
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
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// A fire press waiting for the next step, so a quick tap between two
    /// steps still shoots.
    fire_queued: bool,
    over_step: u64,
    presses: Vec<Press>,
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
            presses: Vec::new(),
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
            fire: keys.fire || holds(Role::Fire) || self.fire_queued,
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let held = self.held(keys);
        self.fire_queued = false;
        let event = self.field.step(held);
        let over = event == FieldEvent::GameOver;
        let sounds = self.field.take_sounds();
        // The game over tune stands in for the last cannon's blast.
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::CannonHit));
        self.sounds.extend(sounds.map(sound_name));
        let until = self.steps + BANNER_STEPS;
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::CannonHit => self.banner = Some(("CANNON HIT".to_string(), until)),
            FieldEvent::WaveCleared => {
                self.banner = Some((format!("WAVE {}", self.field.wave + 1), until));
            }
            FieldEvent::ExtraLife => self.banner = Some(("EXTRA LIFE".to_string(), until)),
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
                    self.sounds.push("chime");
                }
            }
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Fire) => self.fire_queued = true,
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
                let role = match (button, id) {
                    (Some("left"), _) => Role::Left,
                    (Some("right"), _) => Role::Right,
                    (Some("fire"), _) => Role::Fire,
                    // A click on the field fires too; a stray finger does
                    // nothing.
                    (_, PointerId::MouseLeft) => Role::Fire,
                    _ => return Outcome::Continue,
                };
                if role == Role::Fire {
                    self.fire_queued = true;
                }
                self.presses.push(Press { id, role });
            }
            Event::Release { id } => self.presses.retain(|p| p.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.phase = Phase::Playing,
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
        self.banner = Some(("WAVE 1".to_string(), self.steps + BANNER_STEPS));
        self.sounds.push("wave");
    }

    fn pause(&mut self) {
        match self.phase {
            Phase::Playing => self.phase = Phase::Paused,
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Ready => self.begin(),
            Phase::Over => {}
        }
        self.presses.clear();
        self.fire_queued = false;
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

    /// Is a button's role held (to light it)?
    fn lit(&self, action: &str) -> bool {
        self.presses.iter().any(|p| {
            matches!(
                (p.role, action),
                (Role::Left, "left") | (Role::Right, "right") | (Role::Fire, "fire")
            )
        })
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        if let Some(pos) = layout.title_pos {
            title(canvas, "SWARM", pos, GOLD, 4);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "WAVE" => self.field.wave + 1,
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
            let color = if self.lit(button.action) { GOLD } else { WHITE };
            draw_button(canvas, button, color);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        canvas.fill_rect(area, BACKGROUND);
        let field = &self.field;
        let (x, ground) = layout.to_canvas((0.0, GROUND_Y));
        canvas.fill_rect(Rect::new(x, ground, area.w, 2), SHELTER_COLOR);

        for shelter in &field.shelters {
            for row in 0..SHELTER_ROWS {
                for column in 0..SHELTER_COLUMNS {
                    if shelter.solid(column, row) {
                        let cell = layout.rect(shelter.cell_rect(column, row));
                        canvas.fill_rect(cell, SHELTER_COLOR);
                    }
                }
            }
        }
        let frame = usize::from(field.frame);
        for creature in field.creatures.iter().filter(|c| c.alive) {
            let (rows, color) = creature_look(creature.kind);
            let at = field.creature_rect(creature);
            sprite(canvas, &rows[frame], layout.to_canvas((at.x, at.y)), color);
        }
        if let Some(flyer) = field.flyer {
            sprite(canvas, &FLYER, layout.to_canvas((flyer.x, FLYER_Y)), RED);
        }
        for shot in &field.shots {
            canvas.fill_rect(layout.rect(shot_rect(shot)), WHITE);
        }
        let wiggle = usize::from((self.steps / 4).is_multiple_of(2));
        for bomb in &field.bombs {
            let at = bomb_rect(bomb);
            sprite(
                canvas,
                &BOMB[wiggle],
                layout.to_canvas((at.x, at.y)),
                BOMB_COLOR,
            );
        }
        if self.phase != Phase::Over {
            let at = layout.to_canvas((field.cannon_x, CANNON_Y));
            if field.respawn == 0 {
                sprite(canvas, &CANNON, at, CANNON_COLOR);
            } else if (self.steps / 6).is_multiple_of(2) {
                sprite(canvas, &BURST, at, CANNON_COLOR);
            }
        }
        for pop in &field.pops {
            match pop.points {
                Some(points) => {
                    let (x, y) = layout.to_canvas((pop.x, pop.y));
                    let x = x.clamp(area.x + 12, area.x + area.w - 12);
                    centered(canvas, &points.to_string(), (x, y), RED, 1);
                }
                None => {
                    let (w, h) = (CREATURE_W / 2.0, CREATURE_H / 2.0);
                    let at = layout.to_canvas((pop.x - w, pop.y - h));
                    sprite(canvas, &BURST, at, WHITE);
                }
            }
        }
        if !self.sound_on {
            // Under the ground line, where nothing moves.
            label(canvas, "SOUND OFF", (area.x + 4, ground + 6), DIM, 1);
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
                    ("SWARM", GOLD),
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
                    let y = area.y + (CANNON_Y - CANNON_H * 6.0) as i32;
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

    /// What each creature is worth, under the ready box.
    fn draw_legend(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let (x, mut y) = (area.x + area.w / 2 - 50, area.y + 214);
        for kind in [Kind::Moth, Kind::Beetle, Kind::Blob] {
            let (rows, color) = creature_look(kind);
            sprite(canvas, &rows[0], (x, y), color);
            let text = format!("{} POINTS", kind.points());
            label(canvas, &text, (x + 32, y + 4), WHITE, 1);
            y += 24;
        }
        sprite(canvas, &FLYER, (x - 4, y + 2), RED);
        label(canvas, "? POINTS", (x + 32, y + 4), WHITE, 1);
    }
}

/// A creature's two frames and colour.
fn creature_look(kind: Kind) -> (&'static [[&'static str; 8]; 2], Rgb) {
    match kind {
        Kind::Moth => (&MOTH, MOTH_COLOR),
        Kind::Beetle => (&BEETLE, BEETLE_COLOR),
        Kind::Blob => (&BLOB, BLOB_COLOR),
    }
}

/// Draw `rows` with its top-left at `(x, y)`, each cell `PX` pixels.
fn sprite(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), color: Rgb) {
    let px = PX as i32;
    for (r, line) in rows.iter().enumerate() {
        for (c, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                let rect = Rect::new(x + c as i32 * px, y + r as i32 * px, px, px);
                canvas.fill_rect(rect, color);
            }
        }
    }
}

#[cfg(test)]
mod tests;
