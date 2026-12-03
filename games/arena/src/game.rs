//! Arena screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the [`Keys`] held; presses, slides and
//! releases of fingers and the mouse act through [`Game::handle`]; frames
//! come out on a [`Canvas`].

use arena_core::{
    Arena, Enemy, Event as ArenaEvent, Finger, GATE_WIDTH, Gate, HEIGHT as FLOOR_H, Input, Kind,
    PILLARS, PLAYER_RADIUS, Pickup, Power, STICK_RADIUS, Sound, Vec2, WIDTH as FLOOR_W, dir8,
    sticks,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, RED, SOUND, WHITE, center, centered, draw_box, draw_button,
    draw_sound_button, fill_disc, label, shade, sound_button, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "arena.best";
/// Banners ("WAVE 2", "RAPID FIRE") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The walls' thickness around the floor.
pub const WALL: i32 = 8;
/// Pickups blink for this many steps before they fade.
const PICKUP_BLINK: u32 = 120;
/// Power-up labels blink for this many steps before they run out.
const POWER_BLINK: u32 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Enter or space: start, go on, play again.
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// Keys held during a step: WASD walk, the arrows aim and fire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub aim_up: bool,
    pub aim_down: bool,
    pub aim_left: bool,
    pub aim_right: bool,
}

impl Keys {
    /// The walk and aim the keys ask for, in 8 directions.
    pub fn input(self) -> Input {
        let aim = dir8(self.aim_up, self.aim_down, self.aim_left, self.aim_right);
        Input {
            mv: dir8(self.up, self.down, self.left, self.right),
            aim: (aim != Vec2::ZERO).then_some(aim),
        }
    }
}

/// The sound (in `sounds::sounds`) for something in the arena.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Shot => "shot",
        Sound::Hit => "hit",
        Sound::Death => "death",
        Sound::Split => "split",
        Sound::EnemyShot => "enemy_shot",
        Sound::Pickup => "pickup",
        Sound::Life => "life",
        Sound::PlayerHit => "player_hit",
        Sound::Wave => "wave",
        Sound::Clear => "clear",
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

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the floor.
    pub field: (i32, i32),
    /// SCORE, BEST (if shown), LIVES, WAVE and MULTI.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// Free space for the thumbs, with a hint: MOVE on the left, AIM on
    /// the right (a thumb may land anywhere in its half).
    pub pads: [(&'static str, Rect); 2],
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FLOOR_W as i32, FLOOR_H as i32)
    }

    /// The walls around the floor.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(
            field.x - WALL,
            field.y - WALL,
            field.w + 2 * WALL,
            field.h + 2 * WALL,
        )
    }

    /// A floor point in whole canvas pixels.
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }

    /// A floor point in canvas pixels, unrounded (for discs).
    fn to_canvas_f(&self, point: Vec2) -> (f32, f32) {
        (self.field.0 as f32 + point.x, self.field.1 as f32 + point.y)
    }

    /// A canvas pixel's centre on the floor.
    pub fn to_floor(&self, (x, y): (i32, i32)) -> Vec2 {
        Vec2::new(
            (x - self.field.0) as f32 + 0.5,
            (y - self.field.1) as f32 + 0.5,
        )
    }

    /// Fingers landing left of this move, right of it aim.
    pub fn split_x(&self) -> f32 {
        self.size.0 as f32 / 2.0
    }
}

/// Wide screens: the arena in the middle; a thumb on either side of it
/// (or anywhere in that half) works that stick.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 320),
        field: (152, 32),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 24, 132, 44)),
            ("LIVES", Rect::new(4, 76, 132, 44)),
            ("BEST", Rect::new(504, 24, 132, 44)),
            ("WAVE", Rect::new(504, 76, 80, 44)),
            ("MULTI", Rect::new(504, 128, 80, 44)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(588, 76, 48, 44)),
            sound_button(Rect::new(588, 128, 48, 44)),
        ],
        help: &[
            "WASD: MOVE",
            "ARROWS: FIRE",
            "MOUSE: AIM",
            "P: PAUSE",
            "M: SOUND",
        ],
        help_pos: (8, 132),
        pads: [
            ("MOVE", Rect::new(4, 200, 132, 112)),
            ("AIM", Rect::new(504, 184, 132, 128)),
        ],
    }
}

/// Upright phones: the stats on top, the arena under them and the lower
/// part free for the two thumbs.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (20, 72),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 100, 44)),
            ("WAVE", Rect::new(108, 8, 52, 44)),
            ("LIVES", Rect::new(164, 8, 56, 44)),
            ("MULTI", Rect::new(224, 8, 52, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(280, 8, 44, 44)),
            Button::new("pause", "II", Rect::new(328, 8, 44, 44)),
        ],
        help: &[],
        help_pos: (0, 0),
        pads: [
            ("MOVE", Rect::new(4, 348, 180, 288)),
            ("AIM", Rect::new(192, 348, 180, 288)),
        ],
    }
}

/// A finger on the screen, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Touch {
    id: PointerId,
    start: (i32, i32),
    at: (i32, i32),
}

fn point((x, y): (i32, i32)) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub arena: Arena,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the floor until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers down, oldest first.
    touches: Vec<Touch>,
    /// Where the left mouse button is held, if it is.
    mouse: Option<(i32, i32)>,
    /// Seeds each new arena, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            arena: Arena::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            touches: Vec::new(),
            mouse: None,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The fingers as the rules see them.
    fn fingers(&self) -> Vec<Finger> {
        self.touches
            .iter()
            .map(|touch| Finger {
                start: point(touch.start),
                at: point(touch.at),
            })
            .collect()
    }

    /// What the player asks for: the keys where held, else the thumbsticks,
    /// else the mouse aiming at the cursor.
    pub fn input(&self, keys: Keys, layout: &Layout) -> Input {
        let touch = sticks(&self.fingers(), layout.split_x()).input();
        let mouse = Input {
            mv: Vec2::ZERO,
            aim: self
                .mouse
                .map(|pos| layout.to_floor(pos) - self.arena.player.pos)
                .filter(|aim| aim.length() > 1.0),
        };
        keys.input().or(touch).or(mouse)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys, layout: &Layout) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let until = self.steps + BANNER_STEPS;
        let event = self.arena.step(self.input(keys, layout));
        let over = event == ArenaEvent::GameOver;
        for sound in self.arena.take_sounds() {
            // The game over tune stands in for the last hit.
            if !(over && sound == Sound::PlayerHit) {
                self.sounds.push(sound_name(sound));
            }
        }
        let text = match event {
            ArenaEvent::Nothing | ArenaEvent::Hit => None,
            ArenaEvent::Power(Power::Rapid) => Some("RAPID FIRE".to_string()),
            ArenaEvent::Power(Power::Triple) => Some("TRIPLE SHOT".to_string()),
            ArenaEvent::Power(Power::Life) | ArenaEvent::ExtraLife => {
                Some("EXTRA LIFE".to_string())
            }
            ArenaEvent::Wave => Some(format!("WAVE {}", self.arena.wave)),
            ArenaEvent::Clear => Some("WAVE CLEAR".to_string()),
            ArenaEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, until));
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Start) => self.go(),
            Event::Press { id, pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase != Phase::Playing {
                    // The tap that starts holds nothing.
                    self.go();
                } else {
                    match id {
                        PointerId::Touch(_) => {
                            self.touches.retain(|touch| touch.id != id);
                            self.touches.push(Touch {
                                id,
                                start: pos,
                                at: pos,
                            });
                        }
                        PointerId::MouseLeft => self.mouse = Some(pos),
                        PointerId::MouseRight => {}
                    }
                }
            }
            Event::Move { id, pos } => {
                if let Some(touch) = self.touches.iter_mut().find(|touch| touch.id == id) {
                    touch.at = pos;
                }
                if id == PointerId::MouseLeft && self.mouse.is_some() {
                    self.mouse = Some(pos);
                }
            }
            Event::Release { id } => {
                self.touches.retain(|touch| touch.id != id);
                if id == PointerId::MouseLeft {
                    self.mouse = None;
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

    /// Enter, space or a tap: start, go on from a pause, or play again.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.arena = Arena::new(self.seed);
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

    /// Pause a game in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.touches.clear();
        self.mouse = None;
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
        if self.arena.score > self.best {
            self.best = self.arena.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        self.mouse = None;
        self.sounds.push("over");
        if self.arena.score > self.best {
            self.best = self.arena.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

/// The gap a gate leaves in the wall, in canvas pixels.
pub fn gate_rect(layout: &Layout, gate: Gate) -> Rect {
    let field = layout.field_rect();
    let half = GATE_WIDTH as i32 / 2;
    let (mid_x, mid_y) = (field.x + field.w / 2, field.y + field.h / 2);
    match gate {
        Gate::Top => Rect::new(mid_x - half, field.y - WALL, 2 * half, WALL),
        Gate::Bottom => Rect::new(mid_x - half, field.y + field.h, 2 * half, WALL),
        Gate::Left => Rect::new(field.x - WALL, mid_y - half, WALL, 2 * half),
        Gate::Right => Rect::new(field.x + field.w, mid_y - half, WALL, 2 * half),
    }
}

mod draw;

#[cfg(test)]
mod tests;
