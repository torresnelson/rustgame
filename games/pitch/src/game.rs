//! Pitch screens with no engine code: ready (mode and teams), playing,
//! paused and over. Each 1/60 s [`Game::step`] takes the [`Keys`] held;
//! key presses and presses, slides and releases of fingers and the mouse
//! act through [`Game::handle`]; frames come out on a [`Canvas`].
//!
//! On a touch screen a virtual thumbstick appears where a thumb lands
//! outside the two buttons, and the A button (pitch, swing, throw) and
//! the B button (pitch type, run, throw) sit under the other thumb.

use pitch_core::pitch::PitchKind;
use pitch_core::roster::Club;
use pitch_core::season::{SERIES_NAME, Season, Stage};
use pitch_core::teams::TEAMS;
use pitch_core::{Ballgame, Call, Event as GameEvent, Input, Sound, V2};
use pixelfont::Rect;
use sandbox_ui::widgets::contains;
use sandbox_ui::{Canvas, PointerId};
use touch::{Button, button_at};

/// Where the best season record (most regular season wins) is saved.
pub const STORAGE_BEST: &str = "pitch.best";
/// Where the season in progress is saved.
pub const STORAGE_SEASON: &str = "pitch.season";
/// Half-inning banners show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// How far (canvas px) a thumb moves from where it landed to push the
/// virtual stick all the way.
pub const STICK_RADIUS: f32 = 30.0;
/// The view's size: the pitch view and the field view both fill it.
pub const VIEW: (i32, i32) = (352, 232);

/// A key press, as the game sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Z, J or space: pitch, swing, throw; starts elsewhere.
    A,
    /// X, K or shift: pitch type, run, throw.
    B,
    Enter,
    Pause,
    /// Sound on or off.
    Sound,
    /// Back to the ready screen from a pause.
    Menu,
    Escape,
    /// 1, 2, 3: fastball, curve, change-up (quick game or season on the
    /// ready screen).
    One,
    Two,
    Three,
    /// Arrows or WASD on the ready screen.
    Up,
    Down,
    Left,
    Right,
    /// N: a new season.
    New,
}

/// The stick keys held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Keys {
    /// The keys as a stick, `y` up.
    pub fn stick(self) -> V2 {
        let axis = |minus: bool, plus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        V2::new(axis(self.left, self.right), axis(self.down, self.up)).clamped(1.0)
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
    /// Save `Game::best` and the season (`Game::season_text`).
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// A single game or the season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Quick,
    Season,
}

/// The sound (in `sounds::sounds`) for something in the game.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Pitch => "pitch",
        Sound::Crack => "crack",
        Sound::Foul => "foul",
        Sound::Glove => "glove",
        Sound::Strike => "strike",
        Sound::Ball => "ball",
        Sound::Out => "out",
        Sound::Safe => "safe",
        Sound::Throw => "throw",
        Sound::Fence => "fence",
        Sound::Run => "run",
        Sound::HomeRun => "homerun",
        Sound::BigPlay => "bigplay",
        Sound::Error => "error",
        Sound::Wild => "wild",
        Sound::Change => "change",
    }
}

/// What a call says on its banner.
pub fn call_text(call: Call) -> &'static str {
    match call {
        Call::Ball => "BALL",
        Call::Strike => "STRIKE",
        Call::Foul => "FOUL",
        Call::StrikeOut => "STRIKE THREE!",
        Call::Walk => "BALL FOUR",
        Call::Out => "OUT",
        Call::DoublePlay => "DOUBLE PLAY!",
        Call::TriplePlay => "TRIPLE PLAY!",
        Call::Single => "SINGLE",
        Call::Double => "DOUBLE",
        Call::Triple => "TRIPLE",
        Call::HomeRun => "HOME RUN!",
        Call::GrandSlam => "GRAND SLAM!",
        Call::Safe => "SAFE",
        Call::Error => "ERROR!",
        Call::WildPitch => "WILD PITCH",
        Call::PassedBall => "PASSED BALL",
        Call::FoulOut => "FOUL OUT",
    }
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// The pitch or field view.
    pub view: Rect,
    /// The line score.
    pub line: Rect,
    /// The inning box and the count box (balls, strikes, outs, bases).
    pub inning: Rect,
    pub count: Rect,
    /// The line under the view: who is up, the pitch picked, hints.
    pub status: Rect,
    pub pause: Button,
    /// Where the thumbstick hint is drawn (a thumb may land anywhere
    /// outside the buttons).
    pub stick: Rect,
    /// The A and B buttons.
    pub a: Rect,
    pub b: Rect,
    pub portrait: bool,
}

impl Layout {
    /// The menu buttons on the ready screen, on the view.
    pub fn menu(&self) -> Vec<Button> {
        let v = self.view;
        let (x, y) = (v.x, v.y);
        vec![
            Button::new("quick", "QUICK GAME", Rect::new(x + 14, y + 46, 156, 26)),
            Button::new("season", "SEASON", Rect::new(x + 182, y + 46, 156, 26)),
            Button::new("you-", "<", Rect::new(x + 14, y + 80, 30, 26)),
            Button::new("you+", ">", Rect::new(x + 308, y + 80, 30, 26)),
            Button::new("rival-", "<", Rect::new(x + 14, y + 112, 30, 26)),
            Button::new("rival+", ">", Rect::new(x + 308, y + 112, 30, 26)),
            Button::new("play", "PLAY", Rect::new(x + 116, y + 172, 120, 30)),
        ]
    }

    /// The NEW SEASON button (season mode, on the ready screen).
    pub fn new_season(&self) -> Button {
        let v = self.view;
        Button::new("new", "NEW", Rect::new(v.x + 14, v.y + 172, 80, 30))
    }

    /// The MENU button on the pause screen.
    pub fn menu_button(&self) -> Button {
        let v = self.view;
        Button::new(
            "menu",
            "MENU",
            Rect::new(v.x + v.w / 2 - 50, v.y + v.h / 2 + 30, 100, 28),
        )
    }
}

/// Wide screens: the line score over the view, the stick to the left,
/// the A and B buttons to the right.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 336),
        view: Rect::new(144, 54, VIEW.0, VIEW.1),
        line: Rect::new(144, 4, 352, 46),
        inning: Rect::new(52, 6, 88, 44),
        count: Rect::new(500, 6, 136, 44),
        status: Rect::new(144, 290, 352, 42),
        pause: Button::new("pause", "II", Rect::new(4, 6, 44, 44)),
        stick: Rect::new(4, 58, 136, 274),
        a: Rect::new(500, 198, 136, 134),
        b: Rect::new(500, 58, 136, 134),
        portrait: false,
    }
}

/// Upright phones: the line score and count on top, the view, then the
/// stick and the buttons under it for the thumbs.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        view: Rect::new(12, 104, VIEW.0, VIEW.1),
        line: Rect::new(4, 4, 368, 46),
        inning: Rect::new(4, 54, 96, 44),
        count: Rect::new(104, 54, 220, 44),
        status: Rect::new(12, 340, 352, 38),
        pause: Button::new("pause", "II", Rect::new(328, 54, 44, 44)),
        stick: Rect::new(4, 384, 200, 252),
        a: Rect::new(210, 512, 162, 124),
        b: Rect::new(210, 384, 162, 124),
        portrait: true,
    }
}

/// What a finger works, decided where it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Stick,
    A,
    B,
}

/// What a finger landing at `pos` works: a button, else the stick.
pub fn zone_at(layout: &Layout, pos: (i32, i32)) -> Zone {
    if contains(layout.a, pos) {
        Zone::A
    } else if contains(layout.b, pos) {
        Zone::B
    } else {
        Zone::Stick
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

/// The thumbstick from the fingers down (the newest on it works it):
/// where it landed and how far it is pushed, `y` up.
pub fn stick(touches: &[Touch]) -> Option<((i32, i32), V2)> {
    touches
        .iter()
        .rev()
        .find(|t| t.zone == Zone::Stick)
        .map(|t| {
            let dx = (t.at.0 - t.start.0) as f32 / STICK_RADIUS;
            let dy = (t.start.1 - t.at.1) as f32 / STICK_RADIUS;
            (t.start, V2::new(dx, dy).clamped(1.0))
        })
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub mode: Mode,
    /// The human's team and the computer's (quick game).
    pub you: usize,
    pub rival: usize,
    /// The game in play (or the last one).
    pub ballgame: Ballgame,
    /// The human's side in it: 0 away, 1 home.
    pub side: usize,
    /// The season in progress, if any.
    pub season: Option<Season>,
    /// Most regular season wins ever.
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the view until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers down, oldest first.
    pub touches: Vec<Touch>,
    /// Buttons pressed and a pitch picked since the last step.
    press: (bool, bool),
    kind: Option<PitchKind>,
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32, season: Option<String>) -> Self {
        let season = season.as_deref().and_then(Season::load);
        let you = season.as_ref().map_or(1, |s| s.you);
        let rival = (you + 12) % TEAMS.len();
        Self {
            web,
            phase: Phase::Ready,
            mode: if season.is_some() {
                Mode::Season
            } else {
                Mode::Quick
            },
            you,
            rival,
            ballgame: Ballgame::new(rival, you, Some(1), seed),
            side: 1,
            season,
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            touches: Vec::new(),
            press: (false, false),
            kind: None,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The season as text to save ("" for none).
    pub fn season_text(&self) -> String {
        self.season.as_ref().map(Season::save).unwrap_or_default()
    }

    /// A season is under way: the team cannot change until it is over.
    pub fn season_on(&self) -> bool {
        self.season.as_ref().is_some_and(|s| !s.finished())
    }

    /// The computer's team for the next game.
    pub fn next_rival(&self) -> usize {
        match (self.mode, &self.season) {
            (Mode::Season, Some(season)) if !season.finished() => {
                season.rival().unwrap_or(self.rival)
            }
            _ => self.rival,
        }
    }

    /// One line on the season, for the ready and over screens.
    pub fn season_line(&self) -> String {
        let Some(season) = &self.season else {
            return "A NEW SEASON: 14 GAMES".to_string();
        };
        let record = format!("{}-{}", season.wins[season.you], season.losses[season.you]);
        match season.stage {
            Stage::Regular => format!(
                "GAME {} OF {}  {}  PLACE {}",
                season.played + 1,
                season.schedule.len(),
                record,
                season.place()
            ),
            Stage::Semi { .. } => format!("SEMIFINAL  {record}  PLACE {}", season.place()),
            Stage::Final { won, lost, .. } => format!("{SERIES_NAME} {won}-{lost}"),
            Stage::Champion => format!("{SERIES_NAME} CHAMPIONS!"),
            Stage::Out => format!("SEASON OVER  {record}"),
        }
    }

    /// The human's controls this step: the keys where held, else the
    /// thumbstick; the buttons pressed since the last step.
    pub fn input(&mut self, keys: Keys) -> Input {
        let by_keys = keys.stick();
        let stick = if by_keys.length() > 0.0 {
            by_keys
        } else {
            stick(&self.touches).map_or(V2::ZERO, |(_, tilt)| tilt)
        };
        let (a, b) = std::mem::take(&mut self.press);
        Input {
            stick,
            a,
            b,
            kind: self.kind.take(),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let input = self.input(keys);
        let event = self.ballgame.step(input);
        for sound in self.ballgame.take_sounds() {
            self.sounds.push(sound_name(sound));
        }
        match event {
            GameEvent::HalfInning => {
                let half = if self.ballgame.half == 0 {
                    "TOP"
                } else {
                    "BOTTOM"
                };
                let text = format!("{half} {}", self.ballgame.inning);
                self.banner = Some((text, self.steps + BANNER_STEPS));
                self.sounds.push("half");
            }
            GameEvent::Over => return self.finish(),
            GameEvent::Call(_) | GameEvent::Nothing => {}
        }
        Outcome::Continue
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("start"); // a chime to show it is on
                }
            }
            Event::Key(key) => return self.key(key),
            Event::Press { id, pos } => return self.tap(id, pos, layout),
            Event::Move { id, pos } => {
                if let Some(touch) = self.touches.iter_mut().find(|t| t.id == id) {
                    touch.at = pos;
                }
            }
            Event::Release { id } => self.touches.retain(|t| t.id != id),
        }
        Outcome::Continue
    }

    fn key(&mut self, key: Key) -> Outcome {
        match (self.phase, key) {
            (_, Key::Pause) => self.toggle_pause(),
            (Phase::Ready, Key::One) => self.set_mode(Mode::Quick),
            (Phase::Ready, Key::Two) => self.set_mode(Mode::Season),
            (Phase::Ready, Key::Left) => self.shift_you(-1),
            (Phase::Ready, Key::Right) => self.shift_you(1),
            (Phase::Ready, Key::Up) => self.shift_rival(-1),
            (Phase::Ready, Key::Down) => self.shift_rival(1),
            (Phase::Ready, Key::New) => return self.new_season(),
            (Phase::Playing, Key::A) => self.press.0 = true,
            (Phase::Playing, Key::B) => self.press.1 = true,
            (Phase::Playing, Key::One) => self.kind = Some(PitchKind::Fast),
            (Phase::Playing, Key::Two) => self.kind = Some(PitchKind::Curve),
            (Phase::Playing, Key::Three) => self.kind = Some(PitchKind::Change),
            (Phase::Paused, Key::Menu) => return self.back_to_menu(),
            (_, Key::Enter | Key::A) => self.go(),
            _ => {}
        }
        Outcome::Continue
    }

    fn tap(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if layout.pause.contains(pos) {
            self.toggle_pause();
            return Outcome::Continue;
        }
        match self.phase {
            Phase::Ready => {
                if self.mode == Mode::Season && layout.new_season().contains(pos) {
                    return self.new_season();
                }
                match button_at(&layout.menu(), pos) {
                    Some("quick") => self.set_mode(Mode::Quick),
                    Some("season") => self.set_mode(Mode::Season),
                    Some("you-") => self.shift_you(-1),
                    Some("you+") => self.shift_you(1),
                    Some("rival-") => self.shift_rival(-1),
                    Some("rival+") => self.shift_rival(1),
                    Some(_) => self.go(),
                    None => {}
                }
            }
            Phase::Paused if layout.menu_button().contains(pos) => return self.back_to_menu(),
            Phase::Paused | Phase::Over => self.go(),
            Phase::Playing if id.is_touch() => {
                let zone = zone_at(layout, pos);
                match zone {
                    Zone::A => self.press.0 = true,
                    Zone::B => self.press.1 = true,
                    Zone::Stick => {}
                }
                self.touches.retain(|t| t.id != id);
                self.touches.push(Touch {
                    id,
                    zone,
                    start: pos,
                    at: pos,
                });
            }
            // A mouse click on the view swings, pitches or throws.
            Phase::Playing if contains(layout.view, pos) || contains(layout.a, pos) => {
                self.press.0 = true;
            }
            Phase::Playing if contains(layout.b, pos) => self.press.1 = true,
            Phase::Playing => {}
        }
        Outcome::Continue
    }

    fn set_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.sounds.push("click");
            if mode == Mode::Season
                && let Some(season) = &self.season
                && !season.finished()
            {
                self.you = season.you;
            }
        }
    }

    /// Pick the human's team (not during a season).
    fn shift_you(&mut self, by: isize) {
        if self.mode == Mode::Season && self.season_on() {
            return;
        }
        self.you = shifted(self.you, by);
        if self.rival == self.you {
            self.rival = shifted(self.rival, by);
        }
        self.sounds.push("click");
    }

    /// Pick the computer's team (quick game).
    fn shift_rival(&mut self, by: isize) {
        if self.mode != Mode::Quick {
            return;
        }
        self.rival = shifted(self.rival, by);
        if self.rival == self.you {
            self.rival = shifted(self.rival, by);
        }
        self.sounds.push("click");
    }

    /// Start a new season with the team picked.
    fn new_season(&mut self) -> Outcome {
        self.mode = Mode::Season;
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.season = Some(Season::new(self.you, self.seed));
        self.sounds.push("click");
        Outcome::Save
    }

    /// Enter, space or a tap: start, go on from a pause, or back to the
    /// ready screen after a game.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.phase = Phase::Ready;
                self.banner = None;
                if self.mode == Mode::Quick {
                    self.rival = shifted(self.rival, 1);
                    if self.rival == self.you {
                        self.rival = shifted(self.rival, 1);
                    }
                }
            }
            Phase::Over => {}
        }
    }

    /// A new game: a quick one (the human bats first), or the season's
    /// next game (home and away in turn).
    fn begin(&mut self) {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        if self.mode == Mode::Season && !self.season_on() {
            self.season = Some(Season::new(self.you, self.seed));
        }
        let (rival, home) = match (self.mode, &self.season) {
            (Mode::Season, Some(season)) => {
                self.you = season.you;
                let game = season.played + usize::from(!matches!(season.stage, Stage::Regular));
                (season.rival().unwrap_or(self.rival), game % 2 == 1)
            }
            _ => (self.rival, false),
        };
        self.rival = rival;
        self.side = usize::from(home);
        let teams = if home {
            (rival, self.you)
        } else {
            (self.you, rival)
        };
        self.ballgame = Ballgame::new(teams.0, teams.1, Some(self.side), self.seed);
        self.phase = Phase::Playing;
        self.new_best = false;
        self.press = (false, false);
        self.touches.clear();
        let opening = if home { "TOP 1" } else { "PLAY BALL!" };
        self.banner = Some((opening.to_string(), self.steps + BANNER_STEPS));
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
        self.press = (false, false);
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// From a pause back to the ready screen; the game is given up (a
    /// season game is not counted).
    fn back_to_menu(&mut self) -> Outcome {
        self.phase = Phase::Ready;
        self.banner = None;
        self.touches.clear();
        Outcome::Continue
    }

    /// Whether the human won the game just over (a tie is not a win).
    pub fn won(&self) -> bool {
        self.ballgame.winner() == Some(self.side)
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        let won = self.won();
        self.sounds.push(if won { "win" } else { "lose" });
        if self.mode != Mode::Season {
            return Outcome::Continue;
        }
        if let Some(season) = &mut self.season {
            season.record(won);
            let wins = season.wins[season.you];
            if wins > self.best {
                self.best = wins;
                self.new_best = true;
            }
        }
        Outcome::Save
    }
}

/// Team `team` moved `by` places round the league.
fn shifted(team: usize, by: isize) -> usize {
    (team as isize + by).rem_euclid(TEAMS.len() as isize) as usize
}

mod draw;

#[cfg(test)]
mod tests;
