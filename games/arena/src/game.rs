//! Arena screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the [`Keys`] held; presses, slides and
//! releases of fingers and the mouse act through [`Game::handle`]; frames
//! come out on a [`Canvas`]. The juice (blasts, pop-ups, hit-stop, shake,
//! the gated flash) is worked out here from what each step changed and
//! drawn in `draw`; the rules never see it.

use arena_core::{
    Arena, Enemy, Event as ArenaEvent, Finger, GATE_WIDTH, Gate, HEIGHT as FLOOR_H, Input, Kind,
    PILLARS, Pickup, Power, STICK_RADIUS, Sound, Vec2, WIDTH as FLOOR_W, dir8, sticks,
};
use pixelfont::Rect;
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{SOUND, center, contains, sound_button};
use sandbox_ui::{BLACK, Canvas, InputKind, PointerId, Rgb};
use sfx::music::compose::CueSongs;
use touch::{Button, TapGuard, button_at};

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
/// Power-up bars blink for this many steps before they run out.
const POWER_BLINK: u32 = 120;
/// The field freezes this many steps when the robot is hit, and when a
/// brute goes down.
pub const HIT_STOP: u32 = 6;
pub const BRUTE_STOP: u32 = 4;
/// The field shakes this far (px) over this many steps when the robot is
/// hit, and less when a brute goes down (never for routine kills).
pub const HIT_SHAKE: (i32, u32) = (3, 14);
pub const BRUTE_SHAKE: (i32, u32) = (2, 8);
/// The music hurries from this multiplier up: a long streak at stake.
pub const HURRY_MULTIPLIER: u32 = 4;
/// Pop-ups showing at once.
pub const POPUPS: usize = 8;
/// How far apart (px, centre to centre) two pop-ups keep.
pub const POP_APART: (i32, i32) = (36, 16);
/// How far (px) an enemy may move in a step and still be the same one
/// (a brute knocked back moves the most).
const SAME_ENEMY: f32 = 4.0;
/// Steps a blast lasts at most (small ones less).
pub const BOOM_STEPS: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Enter or space: start, go on, play again.
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    /// Reduced motion on or off (in the pause box).
    Motion,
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

/// An explosion on the floor, only for show: where and when something
/// went down, and what (an enemy kind, or the robot hit for `None`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boom {
    pub pos: Vec2,
    pub step: u64,
    pub kind: Option<Kind>,
    /// Fixes its debris angles.
    pub seed: i64,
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
    /// The reduced-motion switch changed: save `Game::motion`.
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
    /// Top-left of the floor.
    pub field: (i32, i32),
    /// SCORE, BEST (if shown), LIVES, WAVE and MULTI.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
    pub buttons: Vec<Button>,
    /// Keys, drawn at scale 2 for keys and mouse in the space the pads
    /// take on a touch screen.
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

    /// A floor point in whole canvas pixels (the tests' probe).
    #[cfg(test)]
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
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
            "WASD MOVE",
            "ARROWS AIM",
            "MOUSE AIMS",
            "P PAUSE",
            "M SOUND",
        ],
        help_pos: (6, 136),
        pads: [
            ("MOVE", Rect::new(4, 200, 132, 112)),
            ("AIM", Rect::new(504, 184, 132, 128)),
        ],
    }
}

/// Upright phones: score, wave and lives on top, the arena under them,
/// the multiplier and the best under it, and the two thumb pads below.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (20, 72),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 10, 112, 44)),
            ("WAVE", Rect::new(120, 10, 64, 44)),
            ("LIVES", Rect::new(188, 10, 88, 44)),
            ("MULTI", Rect::new(4, 350, 88, 44)),
            ("BEST", Rect::new(284, 350, 88, 44)),
        ],
        buttons: vec![
            sound_button(Rect::new(280, 10, 44, 44)),
            Button::new("pause", "II", Rect::new(328, 10, 44, 44)),
        ],
        help: &[],
        help_pos: (0, 0),
        pads: [
            ("MOVE", Rect::new(4, 404, 180, 232)),
            ("AIM", Rect::new(192, 404, 180, 232)),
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
    /// The input last used, for the words of prompts (set by `main`).
    pub input: InputKind,
    /// The reduced-motion switch (set by `main` from storage).
    pub motion: Motion,
    /// Blasts still showing, oldest first.
    pub booms: Vec<Boom>,
    /// Where an armoured enemy took a hit and when (sparks fly).
    pub dings: Vec<(Vec2, u64)>,
    /// Whether the robot moved in the last step (it walks or stands).
    pub walking: bool,
    /// The step the multiplier last rose (its new value pops up over the
    /// robot, with a chime).
    pub multi_step: Option<u64>,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Jingles to play, oldest first ([`Game::take_jingles`]).
    jingles: Vec<Jingle>,
    over_step: u64,
    /// Drops the tap that changed the screen from acting on the next.
    guard: TapGuard,
    stop: HitStop,
    shake: Shake,
    flash: FlashGate,
    /// Points scored, rising where they were scored (field px).
    popups: Popups<POPUPS>,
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
            input: InputKind::Keys,
            motion: Motion::default(),
            booms: Vec::new(),
            dings: Vec::new(),
            walking: false,
            multi_step: None,
            sounds: Vec::new(),
            jingles: Vec::new(),
            over_step: 0,
            guard: TapGuard::default(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            touches: Vec::new(),
            mouse: None,
            seed,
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

    /// The music this screen wants: the title, the stage a layer higher
    /// every three waves, the hurry while a long streak is at stake
    /// (multiplier [`HURRY_MULTIPLIER`] and up) or a brute is on the
    /// floor, nothing once over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused => {
                let brute = self.arena.enemies.iter().any(|e| e.kind == Kind::Brute);
                if brute || self.arena.multiplier() >= HURRY_MULTIPLIER {
                    Cue::Hurry
                } else {
                    Cue::Stage(1 + (self.arena.wave.saturating_sub(1) / 3).min(3) as u8)
                }
            }
        }
    }

    /// Game time in ms, for the tap guard.
    fn now_ms(&self) -> u64 {
        self.steps * 1000 / 60
    }

    /// The pop-ups showing now.
    #[cfg(test)]
    pub fn popups(&self) -> impl Iterator<Item = &Popup> {
        self.popups.live(self.steps)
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
        self.shake.tick();
        if self.phase != Phase::Playing || self.stop.tick() {
            return Outcome::Continue;
        }
        let until = self.steps + BANNER_STEPS;
        let before: Vec<(Kind, Vec2)> =
            self.arena.enemies.iter().map(|e| (e.kind, e.pos)).collect();
        let (streak, lives) = (self.arena.streak, self.arena.lives);
        let (multiplier, at) = (self.arena.multiplier(), self.arena.player.pos);
        let event = self.arena.step(self.input(keys, layout));
        self.walking = self.arena.player.pos != at;
        let over = event == ArenaEvent::GameOver;
        let sounds = self.arena.take_sounds();
        let kills = sounds
            .iter()
            .filter(|s| matches!(s, Sound::Death | Sound::Split))
            .count();
        for &sound in &sounds {
            // The game over jingle stands in for the last hit, and the
            // clear jingle for the clear chime.
            if !(over && sound == Sound::PlayerHit) && sound != Sound::Clear {
                self.sounds.push(sound_name(sound));
            }
        }
        let hit = self.arena.lives < lives;
        self.note_juice(&before, kills, streak, hit, at);
        if self.arena.multiplier() > multiplier {
            self.multi_step = Some(self.steps);
            self.sounds.push("multi");
            let m = self.arena.multiplier();
            let pos = self.arena.player.pos;
            let text = format!("X{m}");
            let at = (pos.x as i32, pos.y as i32 - 18);
            let color = crate::palette::pop(m);
            self.popups.push(Popup::new(&text, at, color, self.steps));
        }
        let text = match event {
            ArenaEvent::Nothing | ArenaEvent::Hit => None,
            ArenaEvent::Power(Power::Rapid) => Some("RAPID FIRE".to_string()),
            ArenaEvent::Power(Power::Triple) => Some("TRIPLE SHOT".to_string()),
            ArenaEvent::Power(Power::Life) | ArenaEvent::ExtraLife => {
                Some("EXTRA LIFE".to_string())
            }
            ArenaEvent::Wave => Some(format!("WAVE {}", self.arena.wave)),
            ArenaEvent::Clear => {
                self.jingles.push(Jingle::Clear);
                Some("WAVE CLEAR".to_string())
            }
            ArenaEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, until));
        }
        Outcome::Continue
    }

    /// What a step showed: a blast and the points where each enemy went
    /// down (`before`: the enemies as they were; `kills` of them, the
    /// streak then at `streak`), sparks where armour was struck, and the
    /// stop, shake and gated flash when the robot (then at `at`) was hit.
    fn note_juice(
        &mut self,
        before: &[(Kind, Vec2)],
        kills: usize,
        streak: u32,
        hit: bool,
        at: Vec2,
    ) {
        let step = self.steps;
        let last = u64::from(2 * BOOM_STEPS);
        self.booms.retain(|b| step < b.step + last);
        self.dings.retain(|&(_, s)| step < s + 8);
        for enemy in &self.arena.enemies {
            if enemy.flash == arena_core::FLASH_STEPS && enemy.kind == Kind::Brute {
                self.dings.push((enemy.pos, step));
            }
        }
        if hit {
            // Enemies near the robot were thrown back: no telling kills.
            self.booms.push(Boom {
                pos: at,
                step,
                kind: None,
                seed: step as i64,
            });
            self.stop.hit(HIT_STOP);
            self.shake.kick(HIT_SHAKE);
            self.flash.try_flash(step);
            return;
        }
        for (i, (kind, pos)) in gone(before, &self.arena.enemies, kills)
            .into_iter()
            .enumerate()
        {
            let multiplier = (1 + (streak + i as u32) / arena_core::MULTIPLIER_KILLS)
                .min(arena_core::MAX_MULTIPLIER);
            self.booms.push(Boom {
                pos,
                step,
                kind: Some(kind),
                seed: i64::from(pos.x as i32) * 31 + i64::from(pos.y as i32) + step as i64,
            });
            if kind == Kind::Brute {
                self.stop.hit(BRUTE_STOP);
                self.shake.kick(BRUTE_SHAKE);
            }
            // Stacked above any points still close by, never on them.
            let mut spot = (pos.x as i32, pos.y as i32 - 8);
            while self.popups.live(step).any(|p| {
                (p.at.0 - spot.0).abs() < POP_APART.0 && (p.at.1 - spot.1).abs() < POP_APART.1
            }) {
                spot.1 -= POP_APART.1;
            }
            let points = (kind.points() * multiplier).to_string();
            let color = crate::palette::pop(multiplier);
            self.popups.push(Popup::new(&points, spot, color, step));
        }
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Motion) if self.phase == Phase::Paused => {
                return self.toggle_motion();
            }
            Event::Key(Key::Motion) => {}
            Event::Key(Key::Start) => self.go(),
            Event::Press { id, pos } => {
                let button = button_at(&layout.buttons, pos);
                if button == Some("pause") {
                    self.toggle_pause();
                } else if button == Some(SOUND) {
                    self.toggle_sound();
                } else if self.phase == Phase::Paused && contains(self.motion_button(layout), pos) {
                    return self.toggle_motion();
                } else if self.phase != Phase::Playing {
                    // The tap that starts holds nothing, and a tap just
                    // after the screen changed does nothing.
                    if self.guard.allows(self.now_ms()) {
                        self.go();
                    }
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

    /// The reduced-motion switch in the pause box.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// The pause box's reduced-motion button, on the canvas.
    pub fn motion_button(&self, layout: &Layout) -> Rect {
        let area = layout.field_rect();
        Rect::new(area.x + area.w / 2 - 88, area.y + area.h / 2 + 12, 176, 32)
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

    /// A game begins: its jingle, the leftovers of the last one cleared,
    /// the tap guarded.
    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.booms.clear();
        self.dings.clear();
        self.popups.clear();
        self.multi_step = None;
        self.stop = HitStop::default();
        self.shake = Shake::default();
        self.jingles.push(Jingle::Start);
        self.guard.changed(self.now_ms());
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
            self.guard.changed(self.now_ms());
        }
        self.touches.clear();
        self.mouse = None;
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
        self.guard.changed(self.now_ms());
        self.jingles.push(Jingle::Over);
        if self.arena.score > self.best {
            self.best = self.arena.score;
            self.new_best = true;
            self.jingles.push(Jingle::Best);
            return Outcome::Save;
        }
        Outcome::Continue
    }
}

/// The enemies of `before` (kind and place) not found in `after`: at
/// most `kills` of them, those furthest from any enemy left of their
/// kind first. An enemy is the same one if it is within [`SAME_ENEMY`]
/// px of where it was; each one left is matched once.
pub fn gone(
    before: &[(Kind, Vec2)],
    after: &[arena_core::Enemy],
    kills: usize,
) -> Vec<(Kind, Vec2)> {
    let mut taken = vec![false; after.len()];
    let mut missing: Vec<(f32, Kind, Vec2)> = Vec::new();
    for &(kind, pos) in before {
        let nearest = after
            .iter()
            .enumerate()
            .filter(|(i, e)| !taken[*i] && e.kind == kind)
            .map(|(i, e)| (i, (e.pos - pos).length()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        match nearest {
            Some((i, d)) if d <= SAME_ENEMY => taken[i] = true,
            other => missing.push((other.map_or(f32::MAX, |(_, d)| d), kind, pos)),
        }
    }
    missing.sort_by(|a, b| b.0.total_cmp(&a.0));
    missing.truncate(kills);
    missing.into_iter().map(|(_, k, p)| (k, p)).collect()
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
