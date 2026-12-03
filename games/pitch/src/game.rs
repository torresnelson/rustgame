//! Pitch screens with no engine code: ready (mode, teams, innings),
//! playing, paused, the bullpen and bench ([`Phase::Subs`]) and over; the
//! custom teams (their list, the team builder, the roster card where
//! money buys ratings, and the on-screen letter picker for names); the
//! league (its setup and its table). Each 1/60 s [`Game::step`] takes the
//! [`Keys`] held; key presses and presses, slides and releases of
//! fingers and the mouse act through [`Game::handle`]; frames come out on
//! a [`Canvas`].
//!
//! On a touch screen a virtual thumbstick appears where a thumb lands
//! outside the two buttons, and the A button (pitch, swing, throw, call
//! the runners back) and the B button (pitch type, run, throw) sit under
//! the other thumb. Menu screens are lists of buttons: tap one, or move
//! with the arrows and press A or enter.

use pitch_core::league::{League, Pick};
use pitch_core::pitch::PitchKind;
use pitch_core::roster::{self, Club, load_customs, save_customs};
use pitch_core::season::{SERIES_NAME, Season, Stage};
use pitch_core::teams::TEAMS;
use pitch_core::{Ballgame, Call, Event as GameEvent, INNING_CHOICES, INNINGS, Input, Sound, V2};
use pixelfont::Rect;
use sandbox_ui::widgets::{contains, sound_button};
use sandbox_ui::{Canvas, PointerId};
use touch::{Button, button_at};

/// Where the best season record (most regular season wins) is saved.
pub const STORAGE_BEST: &str = "pitch.best";
/// Where the season in progress is saved.
pub const STORAGE_SEASON: &str = "pitch.season";
/// Where the custom teams are saved, a line each.
pub const STORAGE_TEAMS: &str = "pitch.teams";
/// Where the league in progress is saved.
pub const STORAGE_LEAGUE: &str = "pitch.league";
/// Where the options (innings a game) are saved.
pub const STORAGE_OPTIONS: &str = "pitch.options";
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
    /// Z, J or space: pitch, swing, throw, call the runners back; starts
    /// and picks elsewhere.
    A,
    /// X, K or shift: pitch type, run, throw; back (or delete a letter)
    /// on menus.
    B,
    Enter,
    Pause,
    /// Sound on or off.
    Sound,
    /// Back to the ready screen from a pause; back on menus.
    Menu,
    Escape,
    /// 1, 2, 3: fastball, curve, change-up (quick game, season or league
    /// on the ready screen).
    One,
    Two,
    Three,
    /// Arrows or WASD.
    Up,
    Down,
    Left,
    Right,
    /// N: a new season or league.
    New,
    /// T: the custom teams.
    Teams,
    /// I: the innings a game.
    Innings,
    /// L: the bullpen and bench during a game.
    Lineup,
    /// Backspace: delete a letter.
    Back,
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
    /// Save the best record, the season, the custom teams, the league
    /// and the options (see the `*_text` methods).
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
    /// The bullpen or the bench, between batters in a game.
    Subs,
    /// The custom teams.
    Teams,
    /// A custom team's name, city, colours and park.
    Builder,
    /// A custom team's players, one card at a time.
    Roster,
    /// The letter picker, editing a name.
    Picker,
    /// A new league's clubs and meetings.
    Setup,
    /// The league table and the next game.
    League,
}

impl Phase {
    /// A screen of buttons (worked by taps or the arrows and A).
    pub fn menu(self) -> bool {
        matches!(
            self,
            Phase::Subs
                | Phase::Teams
                | Phase::Builder
                | Phase::Roster
                | Phase::Picker
                | Phase::Setup
                | Phase::League
        )
    }
}

/// A single game, the season, or the league.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Quick,
    Season,
    League,
}

/// The name the letter picker is editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    City,
    Name,
    /// Player `n` of the club's roster.
    Player(usize),
}

/// The letter picker: the name so far and what it is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picker {
    pub what: Text,
    pub text: String,
}

impl Picker {
    /// The longest the name may be.
    pub fn max(&self) -> usize {
        match self.what {
            Text::City => roster::CITY_LEN,
            Text::Name => roster::TEAM_LEN,
            Text::Player(_) => roster::NAME_LEN,
        }
    }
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
    /// The bullpen and bench during a game.
    pub sub: Button,
    /// Sound on or off, on every screen.
    pub sound: Button,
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
            Button::new("quick", "QUICK", Rect::new(x + 14, y + 46, 104, 26)),
            Button::new("season", "SEASON", Rect::new(x + 124, y + 46, 104, 26)),
            Button::new("league", "LEAGUE", Rect::new(x + 234, y + 46, 104, 26)),
            Button::new("you-", "<", Rect::new(x + 14, y + 80, 30, 26)),
            Button::new("you+", ">", Rect::new(x + 308, y + 80, 30, 26)),
            Button::new("rival-", "<", Rect::new(x + 14, y + 112, 30, 26)),
            Button::new("rival+", ">", Rect::new(x + 308, y + 112, 30, 26)),
            Button::new("teams", "TEAMS", Rect::new(x + 14, y + 172, 80, 30)),
            Button::new("play", "PLAY", Rect::new(x + 116, y + 172, 120, 30)),
            Button::new("innings", "", Rect::new(x + 258, y + 172, 80, 30)),
        ]
    }

    /// The NEW button (a new season or league, on the ready screen).
    pub fn new_season(&self) -> Button {
        let v = self.view;
        Button::new("new", "NEW", Rect::new(v.x + 14, v.y + 140, 64, 26))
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
        sub: Button::new("sub", "SUB", Rect::new(4, 288, 88, 44)),
        sound: sound_button(Rect::new(96, 288, 44, 44)),
        stick: Rect::new(4, 58, 136, 226),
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
        count: Rect::new(104, 54, 124, 44),
        status: Rect::new(12, 340, 352, 38),
        pause: Button::new("pause", "II", Rect::new(328, 54, 44, 44)),
        sub: Button::new("sub", "SUB", Rect::new(280, 54, 44, 44)),
        sound: sound_button(Rect::new(232, 54, 44, 44)),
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
    /// The human's club and the computer's (quick game).
    pub you: Pick,
    pub rival: Pick,
    /// The game in play (or the last one).
    pub ballgame: Ballgame,
    /// The human's side in it: 0 away, 1 home (the first human side).
    pub side: usize,
    /// The clubs of the game in play, when they are picks (not the
    /// season's): custom ones earn money.
    pub picks: Option<[Pick; 2]>,
    /// The season in progress, if any.
    pub season: Option<Season>,
    /// Most regular season wins ever.
    pub best: u32,
    pub new_best: bool,
    /// Innings a game (quick games and the season; a league keeps its
    /// own).
    pub innings: u32,
    /// The custom clubs.
    pub customs: Vec<Club>,
    /// The league in progress, if any.
    pub league: Option<League>,
    /// The custom club being edited and the player on its roster card.
    pub slot: usize,
    pub card: usize,
    /// The letter picker, while a name is edited.
    pub picker: Option<Picker>,
    /// A new league's clubs (and whether a human plays each) and how
    /// many times each pair meets.
    pub setup: Vec<(Pick, bool)>,
    pub meetings: u32,
    /// The button picked by the keys on a menu screen.
    pub focus: usize,
    /// Money custom clubs earned in the game just over: (code, money).
    pub earned: Vec<(String, u32)>,
    /// A line about the league's latest games.
    pub news: String,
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
        let you = Pick::Builtin(season.as_ref().map_or(1, |s| s.you));
        let rival = you.shifted(12);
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
            ballgame: Ballgame::new(builtin(rival), builtin(you), Some(1), seed),
            side: 1,
            picks: None,
            season,
            best,
            new_best: false,
            innings: INNINGS,
            customs: load_customs(None),
            league: None,
            slot: 0,
            card: 0,
            picker: None,
            setup: vec![
                (Pick::Custom(0), true),
                (Pick::Builtin(1), false),
                (Pick::Builtin(6), false),
                (Pick::Builtin(10), false),
            ],
            meetings: 2,
            focus: 0,
            earned: Vec::new(),
            news: String::new(),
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

    /// The other saves: the custom teams, the league and the options
    /// (each `None` when nothing is saved). Damaged or old ones reset.
    pub fn with_saves(
        mut self,
        teams: Option<String>,
        league: Option<String>,
        options: Option<String>,
    ) -> Self {
        self.customs = load_customs(teams.as_deref());
        self.league = league.as_deref().and_then(League::load);
        if let Some(innings) = options.as_deref().and_then(parse_options) {
            self.innings = innings;
        }
        if self.mode == Mode::Quick && self.league.as_ref().is_some_and(|l| !l.finished()) {
            self.mode = Mode::League;
        }
        self
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The season as text to save ("" for none).
    pub fn season_text(&self) -> String {
        self.season.as_ref().map(Season::save).unwrap_or_default()
    }

    /// The custom teams as text to save.
    pub fn teams_text(&self) -> String {
        save_customs(&self.customs)
    }

    /// The league as text to save ("" for none).
    pub fn league_text(&self) -> String {
        self.league.as_ref().map(League::save).unwrap_or_default()
    }

    /// The options as text to save.
    pub fn options_text(&self) -> String {
        format!("innings {}\n", self.innings)
    }

    /// A season is under way: the team cannot change until it is over.
    pub fn season_on(&self) -> bool {
        self.season.as_ref().is_some_and(|s| !s.finished())
    }

    /// A pick's club (custom ones from the saved teams).
    pub fn pick_club(&self, pick: Pick) -> Club {
        pick.club(&self.customs)
    }

    /// The computer's club for the next game.
    pub fn next_rival(&self) -> Pick {
        match (self.mode, &self.season) {
            (Mode::Season, Some(season)) if !season.finished() => {
                season.rival().map_or(self.rival, Pick::Builtin)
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

    /// One line on the league, for the ready and league screens.
    pub fn league_line(&self) -> String {
        let Some(league) = &self.league else {
            return "NO LEAGUE YET: NEW STARTS ONE".to_string();
        };
        match league.champion() {
            Some(top) => {
                let club = self.pick_club(league.entries[top].pick);
                format!("CHAMPIONS: {}", club.full_name())
            }
            None => format!(
                "GAME {} OF {}  {} CLUBS",
                league.played() + 1,
                league.schedule.len(),
                league.entries.len()
            ),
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
                let text = if self.ballgame.humans == [true, true] {
                    // Hot seat: the device goes to the side at bat.
                    let code = &self.ballgame.clubs[self.ballgame.half].code;
                    format!("{half} {}: {code} BATS", self.ballgame.inning)
                } else {
                    format!("{half} {}", self.ballgame.inning)
                };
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
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(key) if self.phase.menu() => return self.menu_key(key),
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(Key::Escape) => self.pause(),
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
            (_, Key::Pause) => return self.toggle_pause(),
            (Phase::Ready, Key::One) => self.set_mode(Mode::Quick),
            (Phase::Ready, Key::Two) => self.set_mode(Mode::Season),
            (Phase::Ready, Key::Three) => self.set_mode(Mode::League),
            (Phase::Ready, Key::Left) => self.shift_you(-1),
            (Phase::Ready, Key::Right) => self.shift_you(1),
            (Phase::Ready, Key::Up) => self.shift_rival(-1),
            (Phase::Ready, Key::Down) => self.shift_rival(1),
            (Phase::Ready, Key::New) => return self.new_season(),
            (Phase::Ready, Key::Teams) => self.open(Phase::Teams),
            (Phase::Ready, Key::Innings) => return self.cycle_innings(),
            (Phase::Playing, Key::A) => self.press.0 = true,
            (Phase::Playing, Key::B) => self.press.1 = true,
            (Phase::Playing, Key::One) => self.kind = Some(PitchKind::Fast),
            (Phase::Playing, Key::Two) => self.kind = Some(PitchKind::Curve),
            (Phase::Playing, Key::Three) => self.kind = Some(PitchKind::Change),
            (Phase::Playing, Key::Lineup) => self.open_subs(),
            (Phase::Paused, Key::Menu) => return self.back_to_menu(),
            (_, Key::Enter | Key::A) => return self.go(),
            _ => {}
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

    fn tap(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if layout.sound.contains(pos) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        if layout.pause.contains(pos) {
            if self.phase == Phase::Subs {
                self.close_subs();
            } else if !self.phase.menu() {
                return self.toggle_pause();
            }
            return Outcome::Continue;
        }
        if self.phase.menu() {
            return self.menu_tap(pos, layout);
        }
        match self.phase {
            Phase::Ready => {
                if self.mode != Mode::Quick && layout.new_season().contains(pos) {
                    return self.new_season();
                }
                match button_at(&layout.menu(), pos) {
                    Some("quick") => self.set_mode(Mode::Quick),
                    Some("season") => self.set_mode(Mode::Season),
                    Some("league") => self.set_mode(Mode::League),
                    Some("you-") => self.shift_you(-1),
                    Some("you+") => self.shift_you(1),
                    Some("rival-") => self.shift_rival(-1),
                    Some("rival+") => self.shift_rival(1),
                    Some("teams") => self.open(Phase::Teams),
                    Some("innings") => return self.cycle_innings(),
                    Some(_) => return self.go(),
                    None => {}
                }
            }
            Phase::Paused if layout.menu_button().contains(pos) => return self.back_to_menu(),
            Phase::Paused | Phase::Over => return self.go(),
            Phase::Playing if layout.sub.contains(pos) => self.open_subs(),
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
            _ => {}
        }
        Outcome::Continue
    }

    fn set_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.sounds.push("click");
            if mode == Mode::Season {
                self.you = match &self.season {
                    Some(season) if !season.finished() => Pick::Builtin(season.you),
                    _ => Pick::Builtin(builtin(self.you)),
                };
            }
        }
    }

    /// Pick the human's club (not during a season; built-in only for a
    /// season).
    fn shift_you(&mut self, by: isize) {
        match self.mode {
            Mode::Season if self.season_on() => return,
            Mode::Season => {
                let team = (builtin(self.you) as isize + by).rem_euclid(TEAMS.len() as isize);
                self.you = Pick::Builtin(team as usize);
            }
            Mode::Quick => self.you = self.you.shifted(by),
            Mode::League => return,
        }
        if self.rival == self.you {
            self.rival = self.rival.shifted(by);
        }
        self.sounds.push("click");
    }

    /// Pick the computer's club (quick game).
    fn shift_rival(&mut self, by: isize) {
        if self.mode != Mode::Quick {
            return;
        }
        self.rival = self.rival.shifted(by);
        if self.rival == self.you {
            self.rival = self.rival.shifted(by);
        }
        self.sounds.push("click");
    }

    /// The next game length on offer.
    fn cycle_innings(&mut self) -> Outcome {
        let at = INNING_CHOICES.iter().position(|&i| i == self.innings);
        self.innings = INNING_CHOICES[at.map_or(0, |i| (i + 1) % INNING_CHOICES.len())];
        self.sounds.push("click");
        Outcome::Save
    }

    /// N or NEW: a new season with the team picked, or a new league.
    fn new_season(&mut self) -> Outcome {
        match self.mode {
            Mode::League => {
                self.open(Phase::Setup);
                Outcome::Continue
            }
            _ => {
                self.mode = Mode::Season;
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.season = Some(Season::new(builtin(self.you), self.seed));
                self.you = Pick::Builtin(builtin(self.you));
                self.sounds.push("click");
                Outcome::Save
            }
        }
    }

    /// Open a menu screen, the keys' pick on its first button.
    fn open(&mut self, phase: Phase) {
        self.phase = phase;
        self.focus = 0;
        self.sounds.push("click");
    }

    /// Enter, space or a tap: start, go on from a pause, or back to the
    /// ready screen (or the league table) after a game.
    fn go(&mut self) -> Outcome {
        match self.phase {
            Phase::Ready => return self.begin(),
            Phase::Paused => self.resume(),
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.banner = None;
                if self.mode == Mode::League {
                    return self.open_league();
                }
                self.phase = Phase::Ready;
                if self.mode == Mode::Quick {
                    self.rival = self.rival.shifted(1);
                    if self.rival == self.you {
                        self.rival = self.rival.shifted(1);
                    }
                }
            }
            _ => {}
        }
        Outcome::Continue
    }

    /// PLAY on the ready screen: a quick game (the human bats first), the
    /// season's next game (home and away in turn), or the league table.
    fn begin(&mut self) -> Outcome {
        match self.mode {
            Mode::Quick => {
                let clubs = [self.pick_club(self.you), self.pick_club(self.rival)];
                self.start_game(clubs, [true, false], Some([self.you, self.rival]));
            }
            Mode::Season => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                if !self.season_on() {
                    self.season = Some(Season::new(builtin(self.you), self.seed));
                }
                let Some(season) = &self.season else {
                    return Outcome::Continue;
                };
                let you = season.you;
                let game = season.played + usize::from(!matches!(season.stage, Stage::Regular));
                let rival = season.rival().unwrap_or(builtin(self.rival));
                let home = game % 2 == 1;
                self.you = Pick::Builtin(you);
                self.rival = Pick::Builtin(rival);
                let (away, host) = if home { (rival, you) } else { (you, rival) };
                let clubs = [Club::builtin(away), Club::builtin(host)];
                self.start_game(clubs, [!home, home], None);
            }
            Mode::League => return self.open_league(),
        }
        Outcome::Continue
    }

    /// A game between `clubs` (away, home), humans on the sides marked.
    fn start_game(&mut self, clubs: [Club; 2], humans: [bool; 2], picks: Option<[Pick; 2]>) {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let innings = match (&self.league, self.mode) {
            (Some(league), Mode::League) => league.innings,
            _ => self.innings,
        };
        self.ballgame = Ballgame::with_clubs(clubs, humans, innings, self.seed);
        self.side = usize::from(!humans[0]);
        self.picks = picks;
        self.phase = Phase::Playing;
        self.new_best = false;
        self.earned.clear();
        self.press = (false, false);
        self.touches.clear();
        let opening = if humans[0] { "PLAY BALL!" } else { "TOP 1" };
        self.banner = Some((opening.to_string(), self.steps + BANNER_STEPS));
        self.sounds.push("start");
    }

    /// The league table: computer games up to the next human one are
    /// simulated first. With no league (or a finished one), its setup.
    fn open_league(&mut self) -> Outcome {
        let Some(league) = &mut self.league else {
            self.open(Phase::Setup);
            return Outcome::Continue;
        };
        let played = league.simulate_computer_games(&mut self.customs);
        if played > 0 {
            let (a, h) = league.schedule[league.played() - 1];
            let score = league.results[league.played() - 1];
            let code = |i: usize| league.entries[i].pick.club(&self.customs).code;
            self.news = format!(
                "{played} CPU GAMES. LAST {} {}-{} {}",
                code(a),
                score[0],
                score[1],
                code(h)
            );
        }
        self.open(Phase::League);
        Outcome::Save
    }

    /// PLAY on the league table: the next game, a human at the controls
    /// of each human club.
    fn play_league_game(&mut self) {
        let Some(league) = &self.league else {
            return;
        };
        let Some((a, h)) = league.next() else {
            return;
        };
        let Some(clubs) = league.next_clubs(&self.customs) else {
            return;
        };
        let humans = [league.entries[a].human, league.entries[h].human];
        let picks = [league.entries[a].pick, league.entries[h].pick];
        self.start_game(clubs, humans, Some(picks));
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) -> Outcome {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => return self.go(),
            _ => {}
        }
        Outcome::Continue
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

    /// L or SUB: the bullpen or the bench, the game held meanwhile.
    fn open_subs(&mut self) {
        self.touches.clear();
        self.press = (false, false);
        self.open(Phase::Subs);
    }

    /// Back to the game from the bullpen or the bench.
    fn close_subs(&mut self) {
        self.phase = Phase::Playing;
        self.sounds.push("resume");
    }

    /// From a pause back to the ready screen; the game is given up (a
    /// season or league game is not counted).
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
        let hot_seat = self.ballgame.humans == [true, true];
        let won = self.won() || hot_seat && self.ballgame.winner().is_some();
        self.sounds.push(if won { "win" } else { "lose" });
        // What the custom clubs earned.
        self.earned.clear();
        if let Some(picks) = self.picks {
            for (side, pick) in picks.into_iter().enumerate() {
                if let Pick::Custom(c) = pick {
                    let money = self.ballgame.earnings(side);
                    self.earned
                        .push((self.ballgame.clubs[side].code.clone(), money));
                    if self.mode != Mode::League
                        && let Some(club) = self.customs.get_mut(c)
                    {
                        club.earn(money);
                    }
                }
            }
        }
        match self.mode {
            Mode::Quick if self.earned.is_empty() => Outcome::Continue,
            Mode::Quick => Outcome::Save,
            Mode::League => {
                if let Some(league) = &mut self.league {
                    league.record_game(&self.ballgame, &mut self.customs);
                }
                Outcome::Save
            }
            Mode::Season => {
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
    }
}

/// The built-in team of a pick (a custom pick counts as the first).
fn builtin(pick: Pick) -> usize {
    match pick {
        Pick::Builtin(t) => t,
        Pick::Custom(_) => 0,
    }
}

/// The innings saved in the options text, if it holds a choice on offer.
fn parse_options(text: &str) -> Option<u32> {
    text.lines()
        .find_map(|line| line.strip_prefix("innings "))
        .and_then(|n| n.trim().parse().ok())
        .filter(|n| INNING_CHOICES.contains(n))
}

mod draw;
mod menus;
mod screens;

#[cfg(test)]
mod tests;
