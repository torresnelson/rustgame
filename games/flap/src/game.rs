//! Flap screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the run on; key presses and taps act
//! through [`Game::handle`]; frames come out on a [`Canvas`].

use flap_core::{
    CEILING, COLUMN_WIDTH, Column, Event as RunEvent, FLYER_X, GROUND, HEIGHT as FIELD_H, Run,
    Sound, State, WIDTH as FIELD_W,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button, fill_disc,
    label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "flap.best";
/// Banners ("NEW BEST") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps, so a frantic flap
/// does not skip it.
pub const RESTART_STEPS: u64 = 45;
/// Background stars.
const STAR_COUNT: u32 = 40;

const STONE: Rgb = (140, 132, 120);
const MORTAR: Rgb = (84, 78, 72);
const ROCK: Rgb = (92, 64, 48);
const RIDGE: Rgb = (188, 140, 100);
const HILLS: Rgb = (24, 24, 56);
const MOON: Rgb = (236, 232, 200);
const STAR: Rgb = (60, 60, 100);
/// The bat's body, and its wing membranes.
pub const BAT: Rgb = (152, 88, 200);
const WING: Rgb = (104, 56, 148);

/// The bat, wings up (just after a flap) and wings down, centred on the
/// middle of each 13 x 7 grid: `#` body, `w` wing, `o` eye.
const BAT_UP: [&str; 7] = [
    "w...........w",
    "ww..#...#..ww",
    "www.#####.www",
    ".ww#o###o#ww.",
    "..#########..",
    "....#####....",
    ".....#.#.....",
];
const BAT_DOWN: [&str; 7] = [
    ".............",
    "....#...#....",
    "....#####....",
    "..##o###o##..",
    ".ww#######ww.",
    "www..###..www",
    "ww...#.#...ww",
];
/// Steps the wings stay up after a flap.
const WINGS_UP_STEPS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space, up or W: one flap (and starts a game).
    Flap,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something in the run.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Flap => "flap",
        Sound::Point => "point",
        Sound::Hit => "hit",
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    /// A finger or mouse button went down.
    Press { pos: (i32, i32) },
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
    pub title_pos: Option<(i32, i32)>,
    /// SCORE and BEST.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// Only PAUSE: a tap anywhere else flaps.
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
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.floor() as i32,
            self.field.1 + y.floor() as i32,
        )
    }
}

/// Wide screens: title and scores left of the field, pause and help on the
/// right; a tap anywhere else flaps.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (200, 20),
        title_pos: Some((96, 36)),
        stat_boxes: vec![
            ("SCORE", Rect::new(16, 80, 164, 44)),
            ("BEST", Rect::new(16, 140, 164, 44)),
        ],
        buttons: vec![Button::new("pause", "PAUSE", Rect::new(460, 20, 164, 44))],
        help: &[
            "SPACE, UP, W,",
            "CLICK OR TAP:",
            "FLAP",
            "",
            "P: PAUSE",
            "S: SOUND ON/OFF",
            "",
            "FLY BETWEEN THE",
            "COLUMNS. DO NOT",
            "TOUCH THE STONE,",
            "THE ROOF OR THE",
            "GROUND.",
        ],
        help_pos: (464, 84),
    }
}

/// Upright phones: scores and pause on top, the field under them; the
/// whole screen is the flap button.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 400),
        field: (8, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 120, 44)),
            ("BEST", Rect::new(128, 8, 72, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(204, 8, 48, 44))],
        help: &[],
        help_pos: (0, 0),
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub run: Run,
    /// The saved best; it changes only when a run ends (or on Esc).
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new runs.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Whether this run has already played the new best sting.
    cheered: bool,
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
            cheered: false,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step. Paused time does not count.
    pub fn step(&mut self) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        match self.phase {
            // The bat bobs on the ready screen.
            Phase::Ready => {
                self.run.step();
            }
            Phase::Playing => {
                let event = self.run.step();
                self.collect_sounds(event);
                if event == RunEvent::Over {
                    return self.finish();
                }
            }
            Phase::Paused | Phase::Over => {}
        }
        Outcome::Continue
    }

    /// The run's sounds by name; the first point over a saved best plays
    /// the best sting instead, under a banner.
    fn collect_sounds(&mut self, event: RunEvent) {
        let beat_best = event == RunEvent::Point
            && !self.cheered
            && self.best > 0
            && self.run.score > self.best;
        for sound in self.run.take_sounds() {
            if beat_best && sound == Sound::Point {
                self.sounds.push("best");
            } else {
                self.sounds.push(sound_name(sound));
            }
        }
        if beat_best {
            self.cheered = true;
            self.banner = Some(("NEW BEST".to_string(), self.steps + BANNER_STEPS));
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
                    self.sounds.push("point"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Flap) => self.flap(),
            Event::Press { pos } => {
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.toggle_pause();
                } else {
                    self.flap();
                }
            }
        }
        Outcome::Continue
    }

    /// Space, a click or a tap: flap, starting from the ready screen; go
    /// on from a pause; leave the game over screen.
    fn flap(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.begin();
                self.run.flap();
            }
            Phase::Playing => self.run.flap(),
            Phase::Paused | Phase::Over => self.go(),
        }
        self.collect_sounds(RunEvent::Nothing);
    }

    /// Enter: start without a flap (the bat bobs until the first one), go
    /// on from a pause, or leave the game over screen for the ready one.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.run = Run::new(self.rng.u64(..));
                self.phase = Phase::Ready;
                self.new_best = false;
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.cheered = false;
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
        if self.run.score > self.best {
            self.best = self.run.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.sounds.push("over");
        if self.run.score > self.best {
            self.best = self.run.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        if let Some(pos) = layout.title_pos {
            title(canvas, "FLAP", pos, GOLD, 4);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.run.score,
                _ => self.best,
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
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        draw_box(canvas, layout.frame(), None);
        let clip = layout.field_rect();
        canvas.fill_rect(clip, BACKGROUND);
        draw_sky(canvas, layout, self.run.scroll);
        for column in &self.run.columns {
            draw_column(canvas, layout, column);
        }
        draw_ground(canvas, layout, self.run.scroll);
        self.draw_bat(canvas, layout);
        if !self.sound_on {
            label(canvas, "SOUND OFF", (clip.x + 4, clip.y + 10), DIM, 1);
        }
    }

    /// The bat from its sprite: wings up just after a flap and on every
    /// other beat of the bob, upside down once it has hit something.
    fn draw_bat(&self, canvas: &mut Canvas, layout: &Layout) {
        let run = &self.run;
        let up = match run.state {
            State::Ready => (self.steps / 10).is_multiple_of(2),
            _ => run.since_flap < WINGS_UP_STEPS,
        };
        let down = matches!(run.state, State::Falling | State::Down(_) | State::Over);
        let sprite = if up { BAT_UP } else { BAT_DOWN };
        let (cx, cy) = layout.to_canvas((FLYER_X, run.flyer.y));
        let clip = layout.field_rect();
        for (row, line) in sprite.iter().enumerate() {
            let dy = if down { 3 - row as i32 } else { row as i32 - 3 };
            for (col, cell) in line.chars().enumerate() {
                let color = match cell {
                    '#' => BAT,
                    'w' => WING,
                    'o' if down => WHITE,
                    'o' => RED,
                    _ => continue,
                };
                let rect = Rect::new(cx + col as i32 - 6, cy + dy, 1, 1);
                fill_clipped(canvas, clip, rect, color);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.run.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("FLAP", GOLD),
                ("TAP OR SPACE", WHITE),
                (best.as_str(), DIM),
            ],
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![
                    ("GAME OVER", GOLD),
                    (score.as_str(), WHITE),
                    (best.as_str(), DIM),
                ];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO GO ON", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, _)) = banner {
                    centered(canvas, text, (middle, field.y + 50), GOLD, 2);
                } else if self.run.state == State::Ready {
                    centered(canvas, "TAP TO FLAP", (middle, field.y + 110), WHITE, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(field.x + 16, field.y + 28, field.w - 32, height);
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

/// Stars, the moon and slow far hills (a third of the ground's speed).
fn draw_sky(canvas: &mut Canvas, layout: &Layout, scroll: f32) {
    let field = layout.field_rect();
    let mut state: u32 = 0x1F2E_3D4C;
    for _ in 0..STAR_COUNT {
        // xorshift32: the same sky every frame.
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let x = (state % FIELD_W as u32) as i32;
        let y = CEILING as i32 + (state / FIELD_W as u32 % 200) as i32;
        canvas.set(field.x + x, field.y + y, STAR);
    }
    fill_disc(
        canvas,
        ((field.x + 186) as f32, (field.y + 46) as f32),
        12.0,
        MOON,
    );
    fill_disc(
        canvas,
        ((field.x + 191) as f32, (field.y + 42) as f32),
        11.0,
        BACKGROUND,
    );
    let far = scroll / 3.0;
    let ground = field.y + GROUND as i32;
    for x in 0..field.w {
        let at = (x as f32 + far) * 0.045;
        let top = ground - 34 - (14.0 * at.sin() + 6.0 * (at * 2.3).sin()) as i32;
        canvas.fill_rect(Rect::new(field.x + x, top, 1, ground - top), HILLS);
    }
}

/// A stone column: blocks with mortar lines, a lit left edge, a shaded
/// right one and a wider slab at each side of the gap.
fn draw_column(canvas: &mut Canvas, layout: &Layout, column: &Column) {
    let clip = layout.field_rect();
    let (x, _) = layout.to_canvas((column.x, 0.0));
    let w = COLUMN_WIDTH as i32;
    let top = clip.y + CEILING as i32;
    let gap_top = clip.y + column.gap_top().round() as i32;
    let gap_bottom = clip.y + column.gap_bottom().round() as i32;
    let ground = clip.y + GROUND as i32;
    for (y0, y1) in [(top, gap_top), (gap_bottom, ground)] {
        fill_clipped(canvas, clip, Rect::new(x, y0, w, y1 - y0), STONE);
        // Mortar: a line every 8 px, joints staggered from row to row.
        let mut row = 0;
        let mut y = y0 + 7;
        while y < y1 {
            fill_clipped(canvas, clip, Rect::new(x, y, w, 1), MORTAR);
            let joint = if row % 2 == 0 { 9 } else { 17 };
            let below = (y1 - y - 1).min(7);
            fill_clipped(canvas, clip, Rect::new(x + joint, y + 1, 1, below), MORTAR);
            row += 1;
            y += 8;
        }
        fill_clipped(
            canvas,
            clip,
            Rect::new(x, y0, 2, y1 - y0),
            shade(STONE, 0.3),
        );
        let right = shade(STONE, -0.4);
        fill_clipped(canvas, clip, Rect::new(x + w - 2, y0, 2, y1 - y0), right);
    }
    // The slabs at the gap.
    for y in [gap_top - 5, gap_bottom] {
        let slab = Rect::new(x - 3, y, w + 6, 5);
        fill_clipped(canvas, clip, slab, shade(STONE, 0.15));
        let edge = Rect::new(x - 3, y + 4, w + 6, 1);
        fill_clipped(canvas, clip, edge, shade(STONE, -0.4));
    }
}

/// The rock ceiling and the ground, its pebbles scrolling with the
/// columns.
fn draw_ground(canvas: &mut Canvas, layout: &Layout, scroll: f32) {
    let field = layout.field_rect();
    let ceiling = CEILING as i32;
    canvas.fill_rect(Rect::new(field.x, field.y, field.w, ceiling), ROCK);
    canvas.fill_rect(
        Rect::new(field.x, field.y + ceiling - 1, field.w, 1),
        shade(ROCK, -0.4),
    );
    let ground = field.y + GROUND as i32;
    let depth = field.y + field.h - ground;
    canvas.fill_rect(Rect::new(field.x, ground, field.w, depth), ROCK);
    canvas.fill_rect(Rect::new(field.x, ground, field.w, 2), RIDGE);
    let offset = scroll as i32 % 16;
    for (row, shift) in [(7, 0), (15, 8)] {
        let mut x = -offset - shift;
        while x < field.w {
            let pebble = Rect::new(field.x + x, ground + row, 6, 2);
            fill_clipped(canvas, field, pebble, shade(ROCK, -0.35));
            x += 16;
        }
    }
}

#[cfg(test)]
mod tests;
