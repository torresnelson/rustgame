//! Tanks screens with no engine code: ready (players and level), playing,
//! paused and over. Each 1/60 s [`Game::step`] takes the [`Keys`] held;
//! key presses and presses, slides and releases of fingers and the mouse
//! act through [`Game::handle`]; frames come out on a [`Canvas`].
//!
//! On a touch screen each player owns half of it ([`zone_at`]): a finger
//! that lands there works that player's virtual thumbstick, or fires if
//! it lands on their FIRE pad, and keeps that job wherever it slides.

use pixelfont::Rect;
use sandbox_ui::widgets::{contains, sound_button};
use sandbox_ui::{Canvas, PointerId};
use tanks_core::cpu::{Cpu, Level};
use tanks_core::{
    Battle, Controls, Event as BattleEvent, HEIGHT as FIELD_H, Outcome as RoundOutcome, Sound,
    Vec2, WIDTH as FIELD_W, steer, stick_tilt,
};
use touch::{Button, button_at};

/// Where the best streak against the computer is saved, per level.
pub const STORAGE_KEYS: [&str; 3] = ["tanks.easy", "tanks.normal", "tanks.hard"];
/// Banners ("ROUND 2", "P1 SCORES") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The match over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

/// A key press, as the game sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Space: player one fires; starts and goes on elsewhere.
    Space,
    /// Enter: player two fires (player one alone); starts elsewhere.
    Enter,
    /// F: player one fires.
    FireOne,
    /// Right Ctrl: player two fires (player one alone).
    FireTwo,
    Pause,
    /// Sound on or off.
    Sound,
    /// Back to the ready screen from a pause.
    Menu,
    Escape,
    /// 1 or 2: one player against the computer, or two players.
    One,
    Two,
    /// Arrows or WASD on the ready screen.
    Up,
    Down,
    Left,
    Right,
}

/// Keys held during a step: WASD for player one, the arrows for player
/// two (or also player one, alone).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub w: bool,
    pub a: bool,
    pub s: bool,
    pub d: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Keys {
    /// Player one's and player two's tank controls from the keys.
    pub fn controls(self, duo: bool) -> [Controls; 2] {
        let wasd = Controls::keys(self.w, self.s, self.a, self.d);
        let arrows = Controls::keys(self.up, self.down, self.left, self.right);
        if duo {
            [wasd, arrows]
        } else if wasd.moves() {
            [wasd, Controls::default()]
        } else {
            [arrows, Controls::default()]
        }
    }
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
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
    /// A new best streak: save `Game::best` for `Game::level`.
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// The sound (in `sounds::sounds`) for something in the battle.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Fire => "fire",
        Sound::Bounce => "bounce",
        Sound::Explode => "explode",
        Sound::Empty => "empty",
        Sound::RoundWin => "round",
        Sound::Draw => "draw",
        Sound::MatchWin => "match",
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    /// Upright: player two sits at the top, facing player one.
    pub portrait: bool,
    /// Each player's box (round wins).
    pub boxes: [Rect; 2],
    /// The ROUND box, and the box naming the level or TWO PLAYERS.
    pub info: [Rect; 2],
    pub pause: Button,
    /// The speaker button beside pause (see `sandbox_ui::widgets`).
    pub sound: Button,
    /// Where each player's thumbstick hint is drawn (a thumb may land
    /// anywhere in that player's part of the screen).
    pub sticks: [Rect; 2],
    /// Each player's FIRE pad with two players.
    pub fires: [Rect; 2],
    /// The FIRE pad alone against the computer, in the right half (the
    /// whole half fires).
    pub solo_fire: Rect,
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field point in whole canvas pixels.
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }

    /// The player whose part of the screen `pos` is in: the left half
    /// (landscape) or bottom half (portrait) is player one's.
    pub fn owner(&self, (x, y): (i32, i32)) -> usize {
        let theirs = if self.portrait {
            y < self.size.1 / 2
        } else {
            x >= self.size.0 / 2
        };
        usize::from(theirs)
    }

    /// The menu buttons on the ready screen.
    pub fn menu(&self) -> Vec<Button> {
        let f = self.field_rect();
        let x = f.x + 14;
        let w = f.w - 28;
        let half = (w - 8) / 2;
        let third = (w - 16) / 3;
        vec![
            Button::new("solo", "1P VS CPU", Rect::new(x, f.y + 70, half, 28)),
            Button::new(
                "duo",
                "2 PLAYERS",
                Rect::new(x + half + 8, f.y + 70, half, 28),
            ),
            Button::new("easy", "EASY", Rect::new(x, f.y + 104, third, 28)),
            Button::new(
                "normal",
                "NORMAL",
                Rect::new(x + third + 8, f.y + 104, third, 28),
            ),
            Button::new(
                "hard",
                "HARD",
                Rect::new(x + 2 * (third + 8), f.y + 104, third, 28),
            ),
            Button::new(
                "start",
                "START",
                Rect::new(f.x + f.w / 2 - 60, f.y + 140, 120, 30),
            ),
        ]
    }

    /// The MENU button on the pause screen.
    pub fn menu_button(&self) -> Button {
        let f = self.field_rect();
        Button::new(
            "menu",
            "MENU",
            Rect::new(f.x + f.w / 2 - 50, f.y + f.h / 2 + 30, 100, 28),
        )
    }
}

/// Wide screens: the field in the middle, each player's box, stick and
/// FIRE pad at their own side.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 336),
        field: (141, 54),
        portrait: false,
        boxes: [Rect::new(4, 8, 132, 44), Rect::new(504, 8, 132, 44)],
        info: [Rect::new(160, 8, 104, 40), Rect::new(376, 8, 104, 40)],
        pause: Button::new("pause", "II", Rect::new(272, 6, 44, 44)),
        sound: sound_button(Rect::new(324, 6, 44, 44)),
        sticks: [Rect::new(4, 60, 132, 150), Rect::new(504, 60, 132, 150)],
        fires: [Rect::new(4, 218, 132, 114), Rect::new(504, 218, 132, 114)],
        solo_fire: Rect::new(504, 218, 132, 114),
    }
}

/// Upright phones: the field across the middle; player one's box, stick
/// and FIRE pad under it, player two's over it turned to face them.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (9, 205),
        portrait: true,
        boxes: [Rect::new(9, 443, 105, 44), Rect::new(251, 153, 116, 44)],
        info: [Rect::new(251, 443, 116, 44), Rect::new(9, 153, 116, 44)],
        pause: Button::new("pause", "II", Rect::new(166, 443, 44, 44)),
        sound: sound_button(Rect::new(118, 443, 44, 44)),
        sticks: [Rect::new(9, 495, 220, 141), Rect::new(147, 4, 220, 141)],
        fires: [Rect::new(237, 495, 130, 141), Rect::new(9, 4, 130, 141)],
        solo_fire: Rect::new(237, 495, 130, 141),
    }
}

/// What a finger works, decided where it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// That player's thumbstick.
    Stick(usize),
    /// That player's fire button.
    Fire(usize),
}

/// What a finger landing at `pos` works. Alone, the left half is the
/// stick and the right half fires; with two players each player's part
/// of the screen ([`Layout::owner`]) is their stick but for their FIRE
/// pad.
pub fn zone_at(layout: &Layout, duo: bool, pos: (i32, i32)) -> Zone {
    if !duo {
        return if pos.0 < layout.size.0 / 2 {
            Zone::Stick(0)
        } else {
            Zone::Fire(0)
        };
    }
    let player = layout.owner(pos);
    if contains(layout.fires[player], pos) {
        Zone::Fire(player)
    } else {
        Zone::Stick(player)
    }
}

/// A finger on the screen, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub id: PointerId,
    pub zone: Zone,
    pub start: (i32, i32),
    pub at: (i32, i32),
}

/// Each player's thumbstick from the fingers down, oldest first: where
/// it landed and how far it is pushed (the newest finger on a stick
/// works it).
pub fn sticks(touches: &[Touch]) -> [Option<(Vec2, Vec2)>; 2] {
    let point = |(x, y): (i32, i32)| Vec2::new(x as f32, y as f32);
    let mut sticks = [None, None];
    for touch in touches {
        if let Zone::Stick(player) = touch.zone {
            let start = point(touch.start);
            sticks[player] = Some((start, stick_tilt(start, point(touch.at))));
        }
    }
    sticks
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub battle: Battle,
    pub cpu: Cpu,
    /// Two players on one device (else one against the computer).
    pub duo: bool,
    pub level: Level,
    /// The longest run of rounds won in a row against the computer, per
    /// level.
    pub best: [u32; 3],
    /// Rounds won in a row now (at this level).
    pub streak: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers down, oldest first.
    pub touches: Vec<Touch>,
    /// Fire presses waiting for the next step, per player.
    fire: [bool; 2],
    /// Seeds each new match, so every match differs but tests repeat.
    seed: u64,
}

/// The index of a level in per-level tables.
pub fn level_index(level: Level) -> usize {
    Level::ALL.iter().position(|&l| l == level).unwrap_or(0)
}

impl Game {
    pub fn new(web: bool, seed: u64, best: [u32; 3]) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            battle: Battle::new(seed),
            cpu: Cpu::new(Level::Normal, seed),
            duo: false,
            level: Level::Normal,
            best,
            streak: 0,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            touches: Vec::new(),
            fire: [false; 2],
            seed,
        }
    }

    /// The best streak at the level chosen.
    pub fn level_best(&self) -> u32 {
        self.best[level_index(self.level)]
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// Each tank's controls this step: the keys where held, else the
    /// player's thumbstick; the computer drives tank two alone.
    pub fn controls(&mut self, keys: Keys) -> [Controls; 2] {
        let by_keys = keys.controls(self.duo);
        let sticks = sticks(&self.touches);
        let mut controls = [0, 1].map(|i| {
            if by_keys[i].moves() {
                by_keys[i]
            } else if let Some((_, tilt)) = sticks[i] {
                steer(self.battle.tanks[i].angle, tilt)
            } else {
                Controls::default()
            }
        });
        if !self.duo {
            controls[1] = self.cpu.controls(&self.battle, 1);
        }
        for (c, fire) in controls.iter_mut().zip(self.fire) {
            c.fire |= fire;
        }
        controls
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let controls = self.controls(keys);
        self.fire = [false; 2];
        let event = self.battle.step(controls);
        for sound in self.battle.take_sounds() {
            self.sounds.push(sound_name(sound));
        }
        let text = match event {
            BattleEvent::Nothing => None,
            BattleEvent::Fight => Some("GO!".to_string()),
            BattleEvent::NewRound => Some(format!("ROUND {}", self.battle.round)),
            BattleEvent::Round(outcome) => Some(self.round_over(outcome)),
            BattleEvent::Match(_) => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
        Outcome::Continue
    }

    /// A player's name: P1, and P2 or CPU.
    pub fn name(&self, player: usize) -> &'static str {
        match (player, self.duo) {
            (0, _) => "P1",
            (_, true) => "P2",
            _ => "CPU",
        }
    }

    /// Keep the streak against the computer; the round's banner.
    fn round_over(&mut self, outcome: RoundOutcome) -> String {
        match outcome {
            RoundOutcome::Draw => "DRAW".to_string(),
            RoundOutcome::Win(winner) => {
                if !self.duo {
                    if winner == 0 {
                        self.streak += 1;
                        let best = &mut self.best[level_index(self.level)];
                        if self.streak > *best {
                            *best = self.streak;
                            self.new_best = true;
                        }
                    } else {
                        self.streak = 0;
                    }
                }
                format!("{} SCORES", self.name(winner))
            }
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(key) => return self.key(key),
            Event::Press { id, pos } => return self.press(id, pos, layout),
            Event::Move { id, pos } => {
                if let Some(touch) = self.touches.iter_mut().find(|t| t.id == id) {
                    touch.at = pos;
                }
            }
            Event::Release { id } => self.touches.retain(|t| t.id != id),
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

    fn key(&mut self, key: Key) -> Outcome {
        match (self.phase, key) {
            (_, Key::Pause) => self.toggle_pause(),
            (Phase::Ready, Key::One) => self.duo = false,
            (Phase::Ready, Key::Two) => self.duo = true,
            (Phase::Ready, Key::Up | Key::Down) => self.duo = !self.duo,
            (Phase::Ready, Key::Left) => self.shift_level(-1),
            (Phase::Ready, Key::Right) => self.shift_level(1),
            (Phase::Playing, Key::Space | Key::FireOne) => self.fire[0] = true,
            (Phase::Playing, Key::Enter | Key::FireTwo) => {
                self.fire[usize::from(self.duo)] = true;
            }
            (Phase::Paused, Key::Menu) => return self.back_to_menu(),
            (_, Key::Space | Key::Enter) => self.go(),
            _ => {}
        }
        Outcome::Continue
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if layout.pause.contains(pos) {
            self.toggle_pause();
            return Outcome::Continue;
        }
        if layout.sound.contains(pos) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        match self.phase {
            Phase::Ready => match button_at(&layout.menu(), pos) {
                Some("solo") => self.duo = false,
                Some("duo") => self.duo = true,
                Some("easy") => self.set_level(Level::Easy),
                Some("normal") => self.set_level(Level::Normal),
                Some("hard") => self.set_level(Level::Hard),
                Some(_) => self.go(),
                None => {}
            },
            Phase::Paused if layout.menu_button().contains(pos) => return self.back_to_menu(),
            Phase::Paused | Phase::Over => self.go(),
            Phase::Playing if id.is_touch() => {
                let zone = zone_at(layout, self.duo, pos);
                if let Zone::Fire(player) = zone {
                    self.fire[player] = true;
                }
                self.touches.retain(|t| t.id != id);
                self.touches.push(Touch {
                    id,
                    zone,
                    start: pos,
                    at: pos,
                });
            }
            Phase::Playing => {}
        }
        Outcome::Continue
    }

    fn set_level(&mut self, level: Level) {
        if level != self.level {
            self.level = level;
            self.streak = 0;
        }
    }

    fn shift_level(&mut self, by: isize) {
        let i = (level_index(self.level) as isize + by).clamp(0, 2) as usize;
        self.set_level(Level::ALL[i]);
    }

    /// Enter, space or a tap: start, go on from a pause, or back to the
    /// ready screen after a match.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.phase = Phase::Ready;
                self.banner = None;
            }
            Phase::Over => {}
        }
    }

    /// A new match in a new maze.
    fn begin(&mut self) {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.battle = Battle::new(self.seed);
        self.cpu = Cpu::new(self.level, self.seed ^ 0x5DEE_CE66);
        self.phase = Phase::Playing;
        self.new_best = false;
        self.fire = [false; 2];
        self.touches.clear();
        self.banner = Some(("ROUND 1".to_string(), self.steps + BANNER_STEPS));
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

    /// Pause a game in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.touches.clear();
        self.fire = [false; 2];
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// From a pause back to the ready screen, keeping a new best.
    fn back_to_menu(&mut self) -> Outcome {
        self.phase = Phase::Ready;
        self.banner = None;
        self.touches.clear();
        if std::mem::take(&mut self.new_best) {
            return Outcome::Save;
        }
        Outcome::Continue
    }

    /// Esc on the desktop: quit (`main` saves a new best when
    /// [`Game::new_best`] is set).
    fn quit(&mut self) -> Outcome {
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        if std::mem::take(&mut self.new_best) {
            // Shown on the match over screen; saved now.
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
