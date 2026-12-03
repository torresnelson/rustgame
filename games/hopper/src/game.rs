//! Hopper screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the field; keys, taps and swipes act
//! through [`Game::handle`]; frames come out on a [`Canvas`].

use hopper_core::{
    CELL, CROSSING_STEPS, Cause, DEATH_STEPS, Dir, Event as FieldEvent, Field, GOALS, Ground,
    HEIGHT as FIELD_H, HOP_STEPS, Kind, Lane, Sound, State, WIDTH as FIELD_W, goal_x, ground,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, SOUND, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    label, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, SWIPE_DISTANCE, Swipe, button_at, swipe};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "hopper.best";
/// Banners ("HOME +340", "LEVEL 2", "SPLASH!") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Hop => "hop",
        Sound::Splash => "splash",
        Sound::Squash => "squash",
        Sound::Goal => "goal",
        Sound::LevelClear => "level",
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
    /// A finger or button still down, and where it is now.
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), LEVEL and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// The crossing timer bar.
    pub timer: Rect,
    /// The four hops and pause.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The top of a field row in canvas pixels.
    pub fn row_y(&self, row: i32) -> i32 {
        self.field.1 + row * CELL as i32
    }

    /// The middle of a field cell at `x` in `row`, in canvas pixels.
    pub fn to_canvas(&self, x: f32, row: i32) -> (f32, f32) {
        let y = self.row_y(row) as f32 + CELL / 2.0;
        (self.field.0 as f32 + x, y)
    }
}

/// Wide: scores and `<` `>` on the left, the field in the middle with the
/// timer under it, pause, help and UP DOWN on the right, so each thumb has
/// its buttons.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (190, 16),
        title_pos: Some((93, 24)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 48, 170, 40)),
            ("BEST", Rect::new(8, 100, 170, 40)),
            ("LEVEL", Rect::new(8, 152, 82, 40)),
            ("LIVES", Rect::new(96, 152, 82, 40)),
        ],
        timer: Rect::new(190, 290, 260, 12),
        buttons: vec![
            Button::new("left", "<", Rect::new(8, 212, 82, 140)),
            Button::new("right", ">", Rect::new(96, 212, 82, 140)),
            Button::new("pause", "PAUSE", Rect::new(462, 8, 126, 40)),
            sound_button(Rect::new(592, 8, 40, 40)),
            Button::new("up", "UP", Rect::new(462, 212, 170, 68)),
            Button::new("down", "DOWN", Rect::new(462, 284, 170, 68)),
        ],
        help: &[
            "ARROWS, WASD: HOP",
            "SWIPE, OR TAP BESIDE",
            "THE HOPPER, TO HOP",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "",
            "FILL ALL FIVE HOMES",
            "AT THE TOP.",
        ],
        help_pos: (466, 62),
    }
}

/// Upright: scores on top, the field and its timer, then a cross of big
/// hop buttons under it all.
pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        field: (50, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 100, 44)),
            ("LEVEL", Rect::new(108, 8, 56, 44)),
            ("LIVES", Rect::new(168, 8, 92, 44)),
        ],
        timer: Rect::new(50, 340, 260, 10),
        buttons: vec![
            sound_button(Rect::new(264, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(312, 8, 44, 44)),
            Button::new("up", "UP", Rect::new(125, 362, 110, 84)),
            Button::new("left", "<", Rect::new(8, 452, 150, 84)),
            Button::new("right", ">", Rect::new(202, 452, 150, 84)),
            Button::new("down", "DOWN", Rect::new(125, 542, 110, 84)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// The hop a button or a gesture stands for.
fn hop_dir(action: &str) -> Option<Dir> {
    match action {
        "up" => Some(Dir::Up),
        "down" => Some(Dir::Down),
        "left" => Some(Dir::Left),
        "right" => Some(Dir::Right),
        _ => None,
    }
}

fn swipe_dir(swipe: Swipe) -> Dir {
    match swipe {
        Swipe::Up => Dir::Up,
        Swipe::Down => Dir::Down,
        Swipe::Left => Dir::Left,
        Swipe::Right => Dir::Right,
    }
}

/// A finger or mouse button down away from the buttons: a swipe if it
/// moves far enough, a tap if it is let go first.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    start: (i32, i32),
    swiped: bool,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out, for banners and
    /// ripples.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new games.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            rng,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step. Paused time does not count, so a banner keeps
    /// what it has left.
    pub fn step(&mut self) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let event = self.field.step();
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            FieldEvent::Nothing | FieldEvent::Respawn => {}
            FieldEvent::Goal { points } => self.show(format!("HOME +{points}")),
            FieldEvent::LevelClear => self.show(format!("LEVEL {}", self.field.level)),
            FieldEvent::Died(cause) => self.show(death_text(cause).to_string()),
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    /// Where the hopper is on the canvas.
    pub fn hopper_pos(&self, layout: &Layout) -> (i32, i32) {
        let hopper = self.field.hopper;
        let (x, y) = layout.to_canvas(hopper.x, hopper.row);
        (x.round() as i32, y.round() as i32)
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Up) => self.hop(Dir::Up),
            Event::Key(Key::Down) => self.hop(Dir::Down),
            Event::Key(Key::Left) => self.hop(Dir::Left),
            Event::Key(Key::Right) => self.hop(Dir::Right),
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.presses.retain(|p| p.id != id);
                match button_at(&layout.buttons, pos) {
                    Some("pause") => self.toggle_pause(),
                    Some(SOUND) => self.toggle_sound(),
                    Some(action) => {
                        if let Some(dir) = hop_dir(action) {
                            self.hop(dir);
                        }
                    }
                    None if self.phase == Phase::Playing => self.presses.push(Press {
                        id,
                        start: pos,
                        swiped: false,
                    }),
                    None => self.go(),
                }
            }
            Event::Move { id, pos } => {
                let found = self.presses.iter_mut().find(|p| p.id == id && !p.swiped);
                if let Some(press) = found
                    && let Some(way) = swipe(press.start, pos, SWIPE_DISTANCE)
                {
                    press.swiped = true;
                    self.hop(swipe_dir(way));
                }
            }
            Event::Release { id } => {
                let found = self.presses.iter().position(|p| p.id == id);
                if let Some(index) = found {
                    let press = self.presses.remove(index);
                    if !press.swiped {
                        self.tap(press.start, layout);
                    }
                }
            }
        }
        Outcome::Continue
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("start");
        }
    }

    /// A tap hops towards it: up, down, left or right of the hopper,
    /// whichever way is furthest (a tap on the hopper hops up).
    fn tap(&mut self, pos: (i32, i32), layout: &Layout) {
        if let Some(way) = swipe(self.hopper_pos(layout), pos, 0) {
            self.hop(swipe_dir(way));
        }
    }

    /// A hop in play; on the ready and game over screens it starts.
    fn hop(&mut self, dir: Dir) {
        match self.phase {
            Phase::Playing => self.field.hop(dir),
            Phase::Ready | Phase::Over => self.go(),
            Phase::Paused => {}
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.field = Field::new(self.rng.u64(..));
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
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
}

/// What a lost hopper's banner says.
pub fn death_text(cause: Cause) -> &'static str {
    match cause {
        Cause::Hit => "SQUASHED",
        Cause::Drowned => "SPLASH!",
        Cause::Swept => "SWEPT AWAY",
        Cause::Blocked => "BONK!",
        Cause::TimeUp => "TIME UP",
    }
}

mod draw;

#[cfg(test)]
mod tests;
