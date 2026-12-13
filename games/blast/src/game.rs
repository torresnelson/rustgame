//! Blast screens with no engine code: ready (with the 1P or 2P choice),
//! playing, paused and over. Each 1/60 s [`Game::step`] feeds the keys
//! and thumbs held to the rules; presses, slides and releases act through
//! [`Game::handle`]; frames come out on a `Canvas` (in `draw`). The juice
//! (points and chains rising where foes burn, hit-stop, shake, the gated
//! flash) is worked out here from what each step changed; the rules never
//! see it. Idle on the ready screen, the game plays itself
//! ([`blast_core::autopilot`]) until any key or tap.

use blast_core::{
    Blast, Cell, Dir, Event as BlastEvent, HURRY_STEPS, Input, Life, Mode, Power, SQUEEZE_STEPS,
    SUB, Sound, TILE, autopilot, stick,
};
use pixelfont::Rect;
use sandbox_ui::attract::{Attract, Event as Demo};
use sandbox_ui::juice::{FlashGate, HitStop, Motion, Popup, Popups, Shake};
use sandbox_ui::music::cues::{Cue, CueNames, Jingle};
use sandbox_ui::widgets::{contains, sound_button};
use sandbox_ui::{InputKind, PointerId};
use sfx::music::compose::CueSongs;
use touch::{Button, TapGuard};

/// Where the best score (alone) is saved.
pub const STORAGE_KEY: &str = "blast.best";
/// Banners ("LEVEL 2", "HURRY UP!") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The game over screen ignores taps and keys this many steps.
pub const RESTART_STEPS: u64 = 45;
/// Foes burning within this many steps of each other make a chain (a
/// lantern's flames last [`blast_core::FLAME_STEPS`] and set off others).
pub const CHAIN_STEPS: u64 = 40;
/// The field freezes this many steps when a miner is caught, and on each
/// link of a chain of foes.
pub const CAUGHT_STOP: u32 = 6;
pub const CHAIN_STOP: u32 = 3;
/// The field shakes this far (px) over this many steps when a miner is
/// caught, and less on a chain (never for one foe or a block).
pub const CAUGHT_SHAKE: (i32, u32) = (3, 14);
pub const CHAIN_SHAKE: (i32, u32) = (2, 8);
/// Pop-ups showing at once.
pub const POPUPS: usize = 8;
/// How far apart (px, centre to centre) two pop-ups keep.
pub const POP_APART: (i32, i32) = (40, 12);

/// A key, as pressed or let go. The game decides what it does by mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    W,
    A,
    S,
    D,
    Up,
    Down,
    Left,
    Right,
    Space,
    Z,
    Enter,
    P,
    M,
    Q,
    /// Reduced motion on or off (in the pause box).
    R,
    One,
    Two,
    Escape,
}

/// Walking keys alone: arrows or WASD.
const SOLO_WALK: [(Key, Dir); 8] = [
    (Key::W, Dir::Up),
    (Key::S, Dir::Down),
    (Key::A, Dir::Left),
    (Key::D, Dir::Right),
    (Key::Up, Dir::Up),
    (Key::Down, Dir::Down),
    (Key::Left, Dir::Left),
    (Key::Right, Dir::Right),
];

/// Walking keys in versus: player 1 WASD, player 2 the arrows.
const VERSUS_WALK: [[(Key, Dir); 4]; 2] = [
    [
        (Key::W, Dir::Up),
        (Key::S, Dir::Down),
        (Key::A, Dir::Left),
        (Key::D, Dir::Right),
    ],
    [
        (Key::Up, Dir::Up),
        (Key::Down, Dir::Down),
        (Key::Left, Dir::Left),
        (Key::Right, Dir::Right),
    ],
];

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    KeyDown(Key),
    /// A key was let go this frame.
    KeyUp(Key),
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

/// What a finger works: a player's thumbstick or bomb button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Stick(usize),
    Bomb(usize),
}

/// The stats, buttons and thumb areas of one mode in one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hud {
    /// Named stat boxes: SCORE, LIVES, POWER, LEVEL and FOES alone; P1,
    /// P2 and ROUND in versus.
    pub boxes: Vec<(&'static str, Rect)>,
    pub pause: Button,
    /// The speaker: sound off and on, as M does.
    pub sound: Button,
    /// Each player's BOMB button.
    pub bombs: Vec<Rect>,
    /// Where the MOVE hint is drawn (alone; a stick appears wherever a
    /// thumb lands in its half).
    pub pads: Vec<Rect>,
    /// A player whose controls face the other way (player 2 across an
    /// upright phone): their stick is turned round and their box drawn
    /// upside down.
    pub turned: [bool; 2],
    /// Centre of the clock.
    pub time_pos: (i32, i32),
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the grid (its walls included).
    pub field: (i32, i32),
    pub portrait: bool,
    pub solo: Hud,
    pub versus: Hud,
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(
            self.field.0,
            self.field.1,
            blast_core::WIDTH,
            blast_core::HEIGHT,
        )
    }

    pub fn hud(&self, mode: Mode) -> &Hud {
        match mode {
            Mode::Solo => &self.solo,
            Mode::Versus => &self.versus,
        }
    }

    /// The 1 PLAYER and 2 PLAYERS buttons on the ready screen.
    pub fn options(&self) -> [Rect; 2] {
        let (x, y) = self.field;
        [
            Rect::new(x + 24, y + 47, 192, 30),
            Rect::new(x + 24, y + 81, 192, 30),
        ]
    }

    /// The pause box over the grid.
    pub fn pause_box(&self) -> Rect {
        let (x, y) = self.field;
        Rect::new(x + 8, y + 36, 224, 144)
    }

    /// The reduced-motion switch on the pause screen.
    pub fn motion_button(&self) -> Rect {
        let (x, y) = self.field;
        Rect::new(x + 20, y + 98, 200, 30)
    }

    /// The MENU button on the pause screen.
    pub fn menu_button(&self) -> Rect {
        let (x, y) = self.field;
        Rect::new(x + 70, y + 138, 100, 30)
    }

    /// The player whose half `pos` is in (versus): left and right side
    /// by side, bottom and top upright.
    pub fn owner(&self, (x, y): (i32, i32)) -> usize {
        let first = if self.portrait {
            y >= self.size.1 / 2
        } else {
            x < self.size.0 / 2
        };
        if first { 0 } else { 1 }
    }
}

/// Wide screens: the grid in the middle, panels either side.
pub fn landscape() -> Layout {
    let pause = |rect| Button::new("pause", "II", rect);
    Layout {
        size: (432, 240),
        field: (96, 24),
        portrait: false,
        solo: Hud {
            boxes: vec![
                ("SCORE", Rect::new(4, 24, 88, 34)),
                ("LIVES", Rect::new(4, 64, 88, 34)),
                ("POWER", Rect::new(4, 104, 88, 40)),
                ("LEVEL", Rect::new(340, 24, 88, 34)),
                ("FOES", Rect::new(340, 108, 88, 36)),
            ],
            pause: pause(Rect::new(340, 62, 42, 40)),
            sound: sound_button(Rect::new(386, 62, 42, 40)),
            bombs: vec![Rect::new(340, 152, 88, 84)],
            pads: vec![Rect::new(4, 152, 88, 84)],
            turned: [false; 2],
            time_pos: (216, 12),
        },
        versus: Hud {
            boxes: vec![
                ("P1", Rect::new(4, 24, 88, 80)),
                ("ROUND", Rect::new(4, 110, 88, 34)),
                ("P2", Rect::new(340, 24, 88, 80)),
            ],
            pause: pause(Rect::new(340, 108, 42, 40)),
            sound: sound_button(Rect::new(386, 108, 42, 40)),
            bombs: vec![Rect::new(4, 152, 88, 84), Rect::new(340, 152, 88, 84)],
            pads: Vec::new(),
            turned: [false; 2],
            time_pos: (216, 12),
        },
    }
}

/// Upright phones: the grid in the middle; alone the stats over it and
/// the thumbs under it; in versus player 2's controls over it, turned to
/// face them across the table, and player 1's under it.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 456),
        field: (8, 124),
        portrait: true,
        solo: Hud {
            boxes: vec![
                ("SCORE", Rect::new(4, 8, 80, 34)),
                ("LIVES", Rect::new(88, 8, 80, 34)),
                ("LEVEL", Rect::new(172, 8, 80, 34)),
                ("POWER", Rect::new(4, 52, 100, 40)),
                ("FOES", Rect::new(108, 52, 52, 40)),
            ],
            sound: sound_button(Rect::new(164, 52, 42, 40)),
            pause: Button::new("pause", "II", Rect::new(210, 52, 42, 40)),
            bombs: vec![Rect::new(132, 340, 120, 112)],
            pads: vec![Rect::new(4, 340, 120, 112)],
            turned: [false; 2],
            time_pos: (128, 108),
        },
        versus: Hud {
            boxes: vec![
                ("P2", Rect::new(108, 4, 144, 72)),
                ("P1", Rect::new(4, 380, 144, 72)),
            ],
            sound: sound_button(Rect::new(160, 80, 44, 40)),
            pause: Button::new("pause", "II", Rect::new(208, 80, 44, 40)),
            bombs: vec![Rect::new(152, 340, 100, 112), Rect::new(4, 4, 100, 112)],
            pads: Vec::new(),
            turned: [false, true],
            time_pos: (130, 99),
        },
    }
}

/// The control a finger landing at `pos` works, if any (the pause and
/// sound buttons are not ones). Alone: the left half is the stick, the right half drops
/// bombs. Versus: the half's owner's BOMB button, or else their stick.
pub fn control_at(layout: &Layout, mode: Mode, pos: (i32, i32)) -> Option<Control> {
    let hud = layout.hud(mode);
    if hud.pause.contains(pos) || hud.sound.contains(pos) {
        return None;
    }
    match mode {
        Mode::Solo if pos.0 < layout.size.0 / 2 => Some(Control::Stick(0)),
        Mode::Solo => Some(Control::Bomb(0)),
        Mode::Versus => {
            let player = layout.owner(pos);
            if contains(hud.bombs[player], pos) {
                Some(Control::Bomb(player))
            } else {
                Some(Control::Stick(player))
            }
        }
    }
}

/// The ways a thumbstick gives, turned round for a player facing the
/// other way.
pub fn stick_ways(start: (i32, i32), at: (i32, i32), turned: bool) -> (Option<Dir>, Option<Dir>) {
    let (want, also) = stick(start, at);
    if turned {
        (want.map(Dir::opposite), also.map(Dir::opposite))
    } else {
        (want, also)
    }
}

/// The sound (in `sounds::sounds`) for something in the quarry.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Drop => "drop",
        Sound::Fuse => "fuse",
        Sound::Boom => "boom",
        Sound::Break => "break",
        Sound::Pickup => "pickup",
        Sound::EnemyDown => "enemy",
        Sound::PlayerDown => "down",
        Sound::ExitOpen => "exit",
        Sound::LevelClear => "clear",
        Sound::RoundWin => "round",
        Sound::Draw => "draw",
        Sound::MatchWin => "match",
        Sound::Hurry => "hurry",
        Sound::Stone => "stone",
        Sound::GameOver => "over",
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

/// What a power-up's pop-up says.
pub fn power_words(power: Power) -> &'static str {
    match power {
        Power::Bomb => "+1 BOMB",
        Power::Range => "FLAME UP",
        Power::Speed => "SPEED UP",
    }
}

/// A finger on the screen, in canvas pixels, and what it works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub id: PointerId,
    pub control: Control,
    pub start: (i32, i32),
    pub at: (i32, i32),
}

/// A banner over the grid: its text, the step it goes, and whether it is
/// a warning (hazard stripes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Banner {
    pub text: String,
    pub until: u64,
    pub warning: bool,
}

/// A miner's powers: lanterns, flame reach and speed-ups.
type Powers = (u32, i32, u32);

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    /// The mode picked on the ready screen.
    pub choice: Mode,
    pub blast: Blast,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    pub banner: Option<Banner>,
    pub sound_on: bool,
    /// The input last used, for the words of prompts (set by `main`).
    pub input: InputKind,
    /// The reduced-motion switch (set by `main` from storage).
    pub motion: Motion,
    /// The idle timer and the demo on the ready screen.
    pub attract: Attract,
    /// Foes burnt in the chain going on, and the step of the last one.
    pub chain: (usize, u64),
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
    /// Points, chains and power-ups, rising where they happened (grid px).
    popups: Popups<POPUPS>,
    /// Keys held, oldest first (the newest walking key wins).
    held: Vec<Key>,
    /// Bomb presses since the last step, per player.
    bomb_pressed: [bool; 2],
    /// Fingers down, oldest first.
    pub touches: Vec<Touch>,
    /// Seeds each new game, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            choice: Mode::Solo,
            blast: Blast::new(Mode::Solo, seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            input: InputKind::Keys,
            motion: Motion::default(),
            attract: Attract::new(),
            chain: (0, 0),
            sounds: Vec::new(),
            jingles: Vec::new(),
            over_step: 0,
            guard: TapGuard::default(),
            stop: HitStop::default(),
            shake: Shake::default(),
            flash: FlashGate::default(),
            popups: Popups::new(),
            held: Vec::new(),
            bomb_pressed: [false; 2],
            touches: Vec::new(),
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

    pub fn mode(&self) -> Mode {
        self.blast.mode
    }

    /// Whether the game is playing itself on the ready screen.
    pub fn demo(&self) -> bool {
        self.attract.playing()
    }

    /// The music this screen wants: the title (and under the demo), the
    /// stage a layer higher every two levels or rounds, the hurry once
    /// the clock is short alone or the squeeze is on in versus, nothing
    /// once over.
    pub fn cue(&self) -> Cue {
        match self.phase {
            Phase::Ready => Cue::Title,
            _ if self.demo() => Cue::Title,
            Phase::Over => Cue::Silent,
            Phase::Playing | Phase::Paused => {
                let short = match self.mode() {
                    Mode::Solo => HURRY_STEPS,
                    Mode::Versus => SQUEEZE_STEPS,
                };
                if self.blast.time_left <= short {
                    Cue::Hurry
                } else {
                    Cue::Stage(1 + (self.blast.level.saturating_sub(1) / 2).min(3) as u8)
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

    /// What player `p` asks for: the newest walking key held (and the one
    /// before it), else their newest thumbstick; a bomb press since the
    /// last step. The demo's miner asks the autopilot.
    pub fn input(&self, p: usize, layout: &Layout) -> Input {
        if self.demo() {
            return autopilot(&self.blast, p);
        }
        let walk: &[(Key, Dir)] = match self.mode() {
            Mode::Solo => &SOLO_WALK,
            Mode::Versus => &VERSUS_WALK[p],
        };
        let mut ways: Vec<Dir> = Vec::new();
        for key in self.held.iter().rev() {
            if let Some(&(_, dir)) = walk.iter().find(|(k, _)| k == key)
                && !ways.contains(&dir)
            {
                ways.push(dir);
            }
        }
        let (want, also) = if ways.is_empty() {
            let turned = layout.hud(self.mode()).turned[p];
            self.touches
                .iter()
                .rev()
                .find(|t| t.control == Control::Stick(p))
                .map_or((None, None), |t| stick_ways(t.start, t.at, turned))
        } else {
            (ways.first().copied(), ways.get(1).copied())
        };
        Input {
            want,
            also,
            bomb: self.bomb_pressed[p],
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, layout: &Layout) -> Outcome {
        self.steps += 1;
        self.shake.tick();
        match self.phase {
            Phase::Ready => {
                if let Demo::Start(seed) = self.attract.step(false) {
                    self.start_demo(seed);
                }
                return Outcome::Continue;
            }
            Phase::Playing => {
                if self.demo() && self.attract.step(false) == Demo::End {
                    self.leave_demo();
                    return Outcome::Continue;
                }
                if self.stop.tick() {
                    return Outcome::Continue;
                }
            }
            Phase::Paused | Phase::Over => return Outcome::Continue,
        }
        let inputs: Vec<Input> = (0..self.blast.players.len())
            .map(|p| self.input(p, layout))
            .collect();
        self.bomb_pressed = [false; 2];
        let before: Vec<(Life, Powers)> = self
            .blast
            .players
            .iter()
            .map(|m| (m.life, (m.capacity, m.range, m.speed_ups)))
            .collect();
        let event = self.blast.step(&inputs);
        for sound in self.blast.take_sounds() {
            // The clear and game over jingles stand in for their effects;
            // the demo is silent.
            if !self.demo() && !matches!(sound, Sound::LevelClear | Sound::GameOver) {
                self.sounds.push(sound_name(sound));
            }
        }
        self.note_juice(&before);
        let level = self.blast.level;
        let text = match event {
            BlastEvent::Nothing | BlastEvent::LifeLost => None,
            BlastEvent::Hurry => Some(("HURRY UP!".to_string(), true)),
            BlastEvent::Squeeze => Some(("SQUEEZE!".to_string(), true)),
            BlastEvent::ExitOpen => Some(("EXIT OPEN".to_string(), false)),
            BlastEvent::LevelClear => {
                self.jingles.push(Jingle::Clear);
                Some(("LEVEL CLEAR".to_string(), false))
            }
            BlastEvent::NextLevel => Some((format!("LEVEL {level}"), false)),
            BlastEvent::NextRound => Some((format!("ROUND {level}"), false)),
            BlastEvent::RoundOver(Some(w)) => Some((format!("P{} WINS ROUND", w + 1), false)),
            BlastEvent::RoundOver(None) => Some(("DRAW!".to_string(), false)),
            BlastEvent::MatchOver(_) | BlastEvent::GameOver => return self.finish(),
        };
        if let Some((text, warning)) = text {
            self.show(text, warning);
        }
        Outcome::Continue
    }

    /// What a step showed: points rising where each foe burnt, a chain's
    /// count, stop and shake when foes burn in a chain, a power-up's
    /// name over the miner who took it, and the stop, shake and gated
    /// flash when a miner is caught. `before`: each miner's life and
    /// powers before the step.
    fn note_juice(&mut self, before: &[(Life, Powers)]) {
        let step = self.steps;
        let burnt: Vec<(i32, i32, u32)> = self
            .blast
            .enemies
            .iter()
            .filter(|e| e.dying == Some(0))
            .map(|e| (e.pos.0 / SUB, e.pos.1 / SUB, e.kind.points()))
            .collect();
        for (x, y, points) in burnt {
            let (count, last) = self.chain;
            let count = if count > 0 && step <= last + CHAIN_STEPS {
                count + 1
            } else {
                1
            };
            self.chain = (count, step);
            if self.mode() == Mode::Solo {
                self.pop(
                    &points.to_string(),
                    (x, y - 6),
                    crate::palette::pop(count),
                    1,
                );
            }
            if count >= 2 {
                let text = format!("CHAIN X{count}");
                self.pop(&text, (x, y - 6), crate::palette::pop(count), 2);
                self.stop.hit(CHAIN_STOP);
                self.shake.kick(CHAIN_SHAKE);
                if !self.demo() {
                    self.sounds.push("chain");
                }
            }
        }
        for (p, &(life, powers)) in before.iter().enumerate() {
            let Some(miner) = self.blast.players.get(p) else {
                continue;
            };
            let (x, y) = (miner.pos.0 / SUB, miner.pos.1 / SUB);
            if life == Life::Alive && miner.life == Life::Dying(0) {
                self.stop.hit(CAUGHT_STOP);
                self.shake.kick(CAUGHT_SHAKE);
                self.flash.try_flash(step);
            }
            let now = (miner.capacity, miner.range, miner.speed_ups);
            let took = [
                (now.0 > powers.0, Power::Bomb),
                (now.1 > powers.1, Power::Range),
                (now.2 > powers.2, Power::Speed),
            ];
            if let Some(&(_, power)) = took.iter().find(|(up, _)| *up)
                && miner.life == Life::Alive
            {
                self.pop(
                    power_words(power),
                    (x, y - 12),
                    crate::palette::POWER_POP,
                    1,
                );
            }
        }
    }

    /// A pop-up at `at` (grid px) at font `scale`, lifted above any
    /// still close by.
    fn pop(&mut self, text: &str, at: (i32, i32), color: sandbox_ui::Rgb, scale: i32) {
        let step = self.steps;
        let mut spot = at;
        while self
            .popups
            .live(step)
            .any(|p| (p.at.0 - spot.0).abs() < POP_APART.0 && (p.at.1 - spot.1).abs() < POP_APART.1)
        {
            spot.1 -= POP_APART.1;
        }
        self.popups
            .push(Popup::new(text, spot, color, step).scaled(scale));
    }

    fn show(&mut self, text: String, warning: bool) {
        self.banner = Some(Banner {
            text,
            until: self.steps + BANNER_STEPS,
            warning,
        });
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        // Any key or tap ends a demo, and is swallowed.
        if matches!(event, Event::KeyDown(_) | Event::Press { .. })
            && self.attract.input() == Demo::Swallow
        {
            self.leave_demo();
            return Outcome::Continue;
        }
        match event {
            Event::KeyUp(key) => self.held.retain(|&k| k != key),
            Event::KeyDown(Key::Escape) if !self.web => return self.quit(),
            Event::KeyDown(Key::Escape) => self.pause(),
            Event::KeyDown(Key::M) => self.toggle_sound(),
            Event::KeyDown(Key::P) => self.toggle_pause(),
            Event::KeyDown(Key::R) if self.phase == Phase::Paused => return self.toggle_motion(),
            Event::KeyDown(key) => return self.key(key),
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

    fn key(&mut self, key: Key) -> Outcome {
        match self.phase {
            Phase::Ready => match key {
                Key::One => self.begin(Mode::Solo),
                Key::Two => self.begin(Mode::Versus),
                Key::Up | Key::W | Key::Left | Key::A => self.choice = Mode::Solo,
                Key::Down | Key::S | Key::Right | Key::D => self.choice = Mode::Versus,
                Key::Enter | Key::Space | Key::Z => self.begin(self.choice),
                _ => {}
            },
            Phase::Playing => {
                self.held.retain(|&k| k != key);
                self.held.push(key);
                match (self.mode(), key) {
                    (Mode::Solo, Key::Space | Key::Z) => self.bomb_pressed[0] = true,
                    (Mode::Versus, Key::Space) => self.bomb_pressed[0] = true,
                    (Mode::Versus, Key::Enter) => self.bomb_pressed[1] = true,
                    _ => {}
                }
            }
            Phase::Paused => match key {
                Key::Enter | Key::Space => self.resume(),
                Key::Q => return self.back_to_ready(),
                _ => {}
            },
            Phase::Over => match key {
                Key::Enter | Key::Space => self.after_over(self.choice),
                Key::One => self.after_over(Mode::Solo),
                Key::Two => self.after_over(Mode::Versus),
                Key::Q if self.steps >= self.over_step + RESTART_STEPS => {
                    return self.back_to_ready();
                }
                _ => {}
            },
        }
        Outcome::Continue
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) -> Outcome {
        if id == PointerId::MouseRight {
            return Outcome::Continue;
        }
        if layout.hud(self.mode()).sound.contains(pos) {
            self.toggle_sound();
            return Outcome::Continue;
        }
        // A tap just after the screen changed does nothing (play is never
        // guarded: a quick bomb tap must drop).
        if self.phase != Phase::Playing && !self.guard.allows(self.now_ms()) {
            return Outcome::Continue;
        }
        match self.phase {
            Phase::Ready => {
                let [solo, versus] = layout.options();
                if contains(solo, pos) {
                    self.begin(Mode::Solo);
                } else if contains(versus, pos) {
                    self.begin(Mode::Versus);
                }
            }
            Phase::Playing => {
                if layout.hud(self.mode()).pause.contains(pos) {
                    self.pause();
                    return Outcome::Continue;
                }
                let Some(control) = control_at(layout, self.mode(), pos) else {
                    return Outcome::Continue;
                };
                if let Control::Bomb(p) = control {
                    self.bomb_pressed[p] = true;
                }
                self.touches.retain(|t| t.id != id);
                self.touches.push(Touch {
                    id,
                    control,
                    start: pos,
                    at: pos,
                });
            }
            Phase::Paused => {
                if contains(layout.menu_button(), pos) {
                    return self.back_to_ready();
                }
                if contains(layout.motion_button(), pos) {
                    return self.toggle_motion();
                }
                self.resume();
            }
            Phase::Over => self.after_over(self.choice),
        }
        Outcome::Continue
    }

    /// M or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("pickup");
        }
    }

    /// The reduced-motion switch in the pause box.
    fn toggle_motion(&mut self) -> Outcome {
        self.motion = self.motion.toggled();
        Outcome::SaveMotion
    }

    /// Clear what the last game left showing and guard the next tap.
    fn fresh_screen(&mut self) {
        self.banner = None;
        self.popups.clear();
        self.chain = (0, 0);
        self.stop = HitStop::default();
        self.shake = Shake::default();
        self.held.clear();
        self.touches.clear();
        self.bomb_pressed = [false; 2];
        self.guard.changed(self.now_ms());
    }

    /// Start a new game in `mode`, with the start jingle.
    fn begin(&mut self, mode: Mode) {
        self.choice = mode;
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.blast = Blast::new(mode, self.seed);
        self.phase = Phase::Playing;
        self.new_best = false;
        self.fresh_screen();
        let text = match mode {
            Mode::Solo => "LEVEL 1",
            Mode::Versus => "ROUND 1",
        };
        self.show(text.to_string(), false);
        self.jingles.push(Jingle::Start);
    }

    /// The demo: a level alone from `seed`, played by the autopilot.
    fn start_demo(&mut self, seed: u64) {
        self.blast = Blast::new(Mode::Solo, seed);
        self.phase = Phase::Playing;
        self.fresh_screen();
        self.show("LEVEL 1".to_string(), false);
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused => self.resume(),
            Phase::Ready => self.begin(self.choice),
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
        self.held.clear();
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
            self.guard.changed(self.now_ms());
        }
    }

    /// Back to the ready screen from a demo, with an empty quarry: the
    /// demo's score is never a best.
    fn leave_demo(&mut self) {
        self.attract.over();
        self.phase = Phase::Ready;
        self.fresh_screen();
        self.blast = Blast::new(self.choice, self.seed);
    }

    /// Back to the ready screen from a pause or a game over, keeping a
    /// new best.
    fn back_to_ready(&mut self) -> Outcome {
        self.phase = Phase::Ready;
        self.fresh_screen();
        if self.keep_best() {
            Outcome::Save
        } else {
            Outcome::Continue
        }
    }

    /// A tap, Enter or space on the game over screen, once it has shown a
    /// moment: play again (1 or 2 pick the mode).
    fn after_over(&mut self, mode: Mode) {
        if self.steps >= self.over_step + RESTART_STEPS {
            self.begin(mode);
        }
    }

    /// Keep a new best from the game in progress (alone, never from the
    /// demo); true if it is.
    fn keep_best(&mut self) -> bool {
        if self.mode() == Mode::Solo && !self.demo() && self.blast.score > self.best {
            self.best = self.blast.score;
            self.new_best = true;
            return true;
        }
        false
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        self.keep_best();
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        if self.demo() {
            self.leave_demo();
            return Outcome::Continue;
        }
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        self.held.clear();
        self.guard.changed(self.now_ms());
        if self.mode() == Mode::Versus {
            self.jingles.push(Jingle::Clear);
            return Outcome::Continue;
        }
        self.jingles.push(Jingle::Over);
        if self.keep_best() {
            self.jingles.push(Jingle::Best);
            Outcome::Save
        } else {
            Outcome::Continue
        }
    }
}

mod draw;

#[cfg(test)]
mod tests;
