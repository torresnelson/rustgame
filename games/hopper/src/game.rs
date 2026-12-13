//! Hopper screens with no engine code: ready (with its attract demo),
//! playing, paused and over. Each 1/60 s [`Game::step`] moves the
//! field; keys, taps and swipes act through [`Game::handle`]; frames come
//! out on a [`Canvas`]. The juice (hit-stop, shake, the gated flash,
//! pop-ups and sparks), the hurry and the music cues are stepped here
//! and drawn in `draw`; the rules never see them.

use hopper_core::{
    AUTOPILOT_WAIT, CELL, CROSSING_STEPS, Cause, DEATH_STEPS, Dir, Event as FieldEvent, Field,
    HEIGHT as FIELD_H, Sound, State, WIDTH as FIELD_W, autopilot,
};
use pixelfont::Rect;
use sandbox_ui::attract::{self, Attract};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{SOUND, contains, sound_button};
use sandbox_ui::{Canvas, InputKind, PointerId};
use sfx::music::compose::CueSongs;
use touch::{Button, SWIPE_DISTANCE, Swipe, TapGuard, button_at, swipe};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "hopper.best";
/// Banners ("LEVEL 2", "CLANG!") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The mainspring is low (the hurry music, a whistle, the gauge
/// blinking) under this many steps: 10 seconds.
pub const HURRY_STEPS: u32 = 600;
/// A cart or train hits the frog: the yard freezes this many steps...
pub const HIT_STOP: u32 = 6;
/// ... and shakes this far (px) for this long. Never for a splash.
pub const HIT_SHAKE: (i32, u32) = (2, 10);
/// A nest filled: the yard holds a beat.
pub const NEST_STOP: u32 = 3;
/// Pop-ups showing at once.
pub const POPUPS: usize = 4;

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
    /// Reduced motion on or off (in the pause box).
    Motion,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Hop => "hop",
        Sound::Splash => "splash",
        Sound::Clang => "clang",
        // The clear jingle rides over the chime of the last nest.
        Sound::Nest | Sound::LevelClear => "nest",
    }
}

/// The cue names of a cue sheet: the kit's, with the new best's jingle
/// when the sheet has one.
pub fn cue_names(songs: &CueSongs) -> CueNames {
    let best = songs.jingles.iter().any(|(name, _)| *name == "best");
    CueNames {
        best: best.then_some("best"),
        ..CueNames::default()
    }
}

/// The jingles to play of those a frame asked for: a new best's jingle
/// stands in for the game over one when the cue sheet has it.
pub fn jingles_to_play(jingles: &[Jingle], has_best: bool) -> Vec<Jingle> {
    let best = has_best && jingles.contains(&Jingle::Best);
    jingles
        .iter()
        .copied()
        .filter(|&j| match j {
            Jingle::Best => best,
            Jingle::Over => !best,
            _ => true,
        })
        .collect()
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
    /// The reduced-motion setting changed: save `Game::motion`.
    SaveMotion,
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
    /// SCORE, BEST (if shown), LEVEL and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// The mainspring gauge (upright in landscape, across in portrait).
    pub timer: Rect,
    /// The four hops, pause and sound.
    pub buttons: Vec<Button>,
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The box drawn round the field.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8)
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

    /// The pause box, its reduced-motion button and its END GAME button.
    pub fn pause_box(&self) -> (Rect, Rect, Rect) {
        let field = self.field_rect();
        let rect = Rect::new(field.x + 14, field.y + 50, field.w - 28, 170);
        let motion = Rect::new(rect.x + 12, rect.y + 70, rect.w - 24, 40);
        let end = Rect::new(rect.x + 12, rect.y + 118, rect.w - 24, 40);
        (rect, motion, end)
    }
}

/// Wide: the scores and `<` `>` on the left, the field filling the
/// height, then the upright mainspring gauge, and sound, pause, UP and
/// DOWN on the right, so each thumb has its buttons.
pub fn landscape() -> Layout {
    Layout {
        size: (480, 280),
        field: (110, 10),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 98, 40)),
            ("BEST", Rect::new(4, 50, 98, 40)),
            ("LEVEL", Rect::new(4, 94, 46, 40)),
            ("LIVES", Rect::new(54, 94, 48, 40)),
        ],
        timer: Rect::new(380, 6, 12, 268),
        buttons: vec![
            Button::new("left", "<", Rect::new(4, 140, 47, 134)),
            Button::new("right", ">", Rect::new(55, 140, 47, 134)),
            sound_button(Rect::new(398, 6, 36, 36)),
            Button::new("pause", "II", Rect::new(440, 6, 36, 36)),
            Button::new("up", "UP", Rect::new(398, 48, 78, 110)),
            Button::new("down", "DOWN", Rect::new(398, 164, 78, 110)),
        ],
    }
}

/// Upright: the scores on top, the field and its gauge, then a cross of
/// big hop buttons under it all.
pub fn portrait() -> Layout {
    Layout {
        size: (284, 560),
        field: (12, 52),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 4, 84, 40)),
            ("LEVEL", Rect::new(92, 4, 48, 40)),
            ("LIVES", Rect::new(144, 4, 60, 40)),
        ],
        timer: Rect::new(12, 322, 260, 10),
        buttons: vec![
            sound_button(Rect::new(208, 4, 34, 40)),
            Button::new("pause", "II", Rect::new(246, 4, 34, 40)),
            Button::new("up", "UP", Rect::new(92, 338, 100, 70)),
            Button::new("left", "<", Rect::new(4, 412, 132, 70)),
            Button::new("right", ">", Rect::new(148, 412, 132, 70)),
            Button::new("down", "DOWN", Rect::new(92, 486, 100, 70)),
        ],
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
    /// Steps since the start, paused ones left out, for banners, idles
    /// and effects.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// The input in use, for the prompts' words (`main` sets it).
    pub input: InputKind,
    /// The reduced-motion setting (`main` loads and saves it).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Juice: a hit's freeze, shake and flash; points rising.
    pub stop: HitStop,
    pub shake: Shake,
    pub flash: FlashGate,
    pub popups: Popups<POPUPS>,
    /// The last nest filled: where (field px across) and the step.
    pub nested: Option<(i32, u64)>,
    /// The whistle has blown for this crossing's low mainspring.
    hurried: bool,
    /// Steps before the demo's frog chooses again.
    demo_wait: u32,
    seed: u64,
    /// Sounds and jingles to play, oldest first.
    sounds: Vec<&'static str>,
    jingles: Vec<Jingle>,
    over_step: u64,
    presses: Vec<Press>,
    /// Every step, paused ones too: the tap guard's clock.
    clock: u64,
    guard: TapGuard,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let seed = fastrand::Rng::with_seed(seed).u64(..);
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            nested: None,
            hurried: false,
            demo_wait: 0,
            seed,
            sounds: Vec::new(),
            jingles: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
            clock: 0,
            guard: TapGuard::default(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The jingles to play since the last call.
    pub fn take_jingles(&mut self) -> Vec<Jingle> {
        std::mem::take(&mut self.jingles)
    }

    /// Whether the attract demo is playing on the ready screen.
    pub fn demo(&self) -> bool {
        self.phase == Phase::Ready && self.attract.playing()
    }

    /// Whether the crossing's mainspring is low: the hurry.
    pub fn hurry(&self) -> bool {
        self.field.state == State::Alive && self.field.time_left < HURRY_STEPS
    }

    /// The music this screen wants: the title (also under the demo), the
    /// stage rising a layer every two levels, the hurry while the
    /// mainspring is low, nothing once the game is over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused if self.hurry() => Cue::Hurry,
            Phase::Playing | Phase::Paused => {
                Cue::Stage(1 + ((self.field.level - 1) / 2).min(3) as u8)
            }
        }
    }

    /// Time in ms (paused steps too), for the tap guard.
    fn now_ms(&self) -> u64 {
        self.clock * 1000 / 60
    }

    /// One 1/60 s step. Paused time does not count, so a banner keeps
    /// what it has left.
    pub fn step(&mut self) -> Outcome {
        self.clock += 1;
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        self.shake.tick();
        if self.phase == Phase::Ready {
            self.step_attract();
            return Outcome::Continue;
        }
        if self.phase != Phase::Playing || self.stop.tick() {
            return Outcome::Continue;
        }
        match self.advance() {
            FieldEvent::GameOver => self.finish(),
            _ => Outcome::Continue,
        }
    }

    /// The ready screen's step: count to a demo, play it with the
    /// autopilot (silently, never touching the best), end it.
    fn step_attract(&mut self) {
        match self.attract.step(false) {
            attract::Event::Start(seed) => self.fresh_field(seed),
            attract::Event::End | attract::Event::Swallow => self.fresh_field(self.seed),
            attract::Event::None if self.attract.playing() => {
                if self.stop.tick() {
                    return;
                }
                self.demo_wait = self.demo_wait.saturating_sub(1);
                let ready = self.field.cooldown == 0 && self.field.queued.is_none();
                if self.field.state == State::Alive && ready && self.demo_wait == 0 {
                    match autopilot(&self.field) {
                        Some(dir) => self.field.hop(dir),
                        None => self.demo_wait = AUTOPILOT_WAIT,
                    }
                }
                let event = self.advance();
                self.sounds.clear();
                self.jingles.clear();
                if event == FieldEvent::GameOver {
                    self.attract.over();
                    self.fresh_field(self.seed);
                }
            }
            attract::Event::None => {}
        }
    }

    /// A new field from `seed`, the screen's leftovers cleared.
    fn fresh_field(&mut self, seed: u64) {
        self.field = Field::new(seed);
        self.banner = None;
        self.nested = None;
        self.popups.clear();
        self.stop = HitStop::default();
        self.shake = Shake::default();
        self.hurried = false;
        self.demo_wait = 0;
    }

    /// One step of the field, with what it shows and plays.
    fn advance(&mut self) -> FieldEvent {
        let event = self.field.step();
        for sound in self.field.take_sounds() {
            self.sounds.push(sound_name(sound));
        }
        if self.hurry() && !self.hurried {
            self.hurried = true;
            self.sounds.push("hurry");
        }
        let until = self.steps + BANNER_STEPS;
        match event {
            FieldEvent::Nothing | FieldEvent::GameOver => {}
            FieldEvent::Respawn => self.hurried = false,
            FieldEvent::Nested { x, points, .. } => self.nest(x, points, None),
            FieldEvent::LevelClear { x, points } => {
                let text = format!("LEVEL {}", self.field.level);
                self.nest(x, points, Some(text));
                self.jingles.push(Jingle::Clear);
            }
            FieldEvent::Died(cause) => {
                self.banner = Some((death_text(cause).to_string(), until));
                if cause == Cause::Hit {
                    self.stop.hit(HIT_STOP);
                    self.shake.kick(HIT_SHAKE);
                    self.flash.try_flash(self.steps);
                }
            }
        }
        event
    }

    /// A nest filled at `x` for `points`: the points rise from it, gold
    /// sparks, a beat's hold, a banner when the level is cleared.
    fn nest(&mut self, x: i32, points: u32, banner: Option<String>) {
        self.hurried = false;
        self.nested = Some((x, self.steps));
        let at = (x.clamp(30, FIELD_W as i32 - 30), (CELL * 1.5) as i32);
        let popup = Popup::new(
            &format!("+{points}"),
            at,
            crate::palette::POINTS,
            self.steps,
        );
        self.popups.push(popup.rising(12).scaled(2));
        self.stop.hit(NEST_STOP);
        if let Some(text) = banner {
            self.banner = Some((text, self.steps + BANNER_STEPS));
        }
    }

    /// Where the frog is on the canvas.
    pub fn hopper_pos(&self, layout: &Layout) -> (i32, i32) {
        let hopper = self.field.hopper;
        let (x, y) = layout.to_canvas(hopper.x, hopper.row);
        (x.round() as i32, y.round() as i32)
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let input = matches!(event, Event::Key(_) | Event::Press { .. });
        // A key or tap during the demo ends it and is swallowed.
        if input && self.phase == Phase::Ready && self.attract.input() == attract::Event::Swallow {
            self.fresh_field(self.seed);
            self.guard.changed(self.now_ms());
            return Outcome::Continue;
        }
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Motion) if self.phase == Phase::Paused => return self.toggle_motion(),
            Event::Key(Key::Motion) => {}
            Event::Key(Key::Start) => self.go(),
            Event::Key(Key::Up) => self.hop(Dir::Up),
            Event::Key(Key::Down) => self.hop(Dir::Down),
            Event::Key(Key::Left) => self.hop(Dir::Left),
            Event::Key(Key::Right) => self.hop(Dir::Right),
            Event::Press { id, pos } => return self.press(id, pos, layout),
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

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if id == PointerId::MouseRight {
            return Outcome::Continue;
        }
        self.presses.retain(|p| p.id != id);
        match button_at(&layout.buttons, pos) {
            Some("pause") => self.toggle_pause(),
            Some(SOUND) => self.toggle_sound(),
            Some(action) if self.phase == Phase::Playing => {
                if let Some(dir) = hop_dir(action) {
                    self.hop(dir);
                }
            }
            _ if self.phase == Phase::Paused => {
                let (_, motion, end) = layout.pause_box();
                if contains(motion, pos) {
                    return self.toggle_motion();
                }
                if contains(end, pos) {
                    return self.finish();
                }
                if self.guard.allows(self.now_ms()) {
                    self.go();
                }
            }
            None if self.phase == Phase::Playing => self.presses.push(Press {
                id,
                start: pos,
                swiped: false,
            }),
            _ => {
                if self.guard.allows(self.now_ms()) {
                    self.go();
                }
            }
        }
        Outcome::Continue
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("chime");
        }
    }

    /// R or the pause box's button: reduced motion on or off.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// A tap hops towards it: up, down, left or right of the frog,
    /// whichever way is furthest (a tap on the frog hops up).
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
            Phase::Ready => {
                self.fresh_field(self.seed);
                self.begin();
            }
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = fastrand::Rng::with_seed(self.seed).u64(..);
                self.fresh_field(self.seed);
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
        self.jingles.push(Jingle::Start);
        self.guard.changed(self.now_ms());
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
            self.presses.clear();
            self.sounds.push("pause");
            self.guard.changed(self.now_ms());
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
            self.guard.changed(self.now_ms());
        }
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.phase != Phase::Ready && self.field.score > self.best {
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
        self.guard.changed(self.now_ms());
        self.sounds.push("over");
        self.jingles.push(Jingle::Over);
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            self.jingles.push(Jingle::Best);
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

/// What a lost frog's banner says.
pub fn death_text(cause: Cause) -> &'static str {
    match cause {
        Cause::Hit => "CLANG!",
        Cause::Sank => "SPLOSH!",
        Cause::Swept => "SWEPT AWAY",
        Cause::Missed => "MISSED!",
        Cause::WoundDown => "WOUND DOWN",
    }
}

/// How many steps a lost frog has been gone, if it is.
pub fn lost_for(field: &Field) -> Option<(Cause, u32)> {
    match field.state {
        State::Dead { cause, left } => Some((cause, DEATH_STEPS - left)),
        State::Alive | State::Over => None,
    }
}

/// The mainspring's share left, 0 to 1.
pub fn wound(field: &Field) -> f32 {
    field.time_left as f32 / CROSSING_STEPS as f32
}

/// Draw the game on `canvas` (see `draw`).
impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        draw::draw(self, canvas, layout);
    }
}

mod draw;

#[cfg(test)]
mod tests;
