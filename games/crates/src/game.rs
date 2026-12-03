//! Crates screens with no engine code: the title card, the level being
//! played and the level select. `main.rs` feeds it input events and the
//! clock and shows what [`Game::draw`] paints (in `draw`).

use crates_core::{
    Dir, Level, Pos, Puzzle, Sound, Tile, best_text, levels, next, parse_bests, record, unlocked,
};
use pixelfont::Rect;
use sandbox_ui::PointerId;
use sandbox_ui::widgets::{contains, sound_button};
use touch::{Button, SWIPE_DISTANCE, Swipe, button_at, button_row, repeats, swipe};

/// Where the fewest moves per level are saved ([`crates_core::best_text`]).
pub const STORAGE_KEY: &str = "crates.best";
/// Biggest cell, so small levels do not get huge.
const MAX_CELL: i32 = 40;
/// A held d-pad button walks again after this long...
const REPEAT_DELAY_MS: u64 = 250;
/// ...and then every this long.
const REPEAT_MS: u64 = 140;
/// Space between the boxes of the level select.
const LEVEL_GAP: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Undo,
    Restart,
    /// The next level, once this one is solved (or already unlocked).
    Next,
    Levels,
    Enter,
    Sound,
    Escape,
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    Press { id: PointerId, pos: (i32, i32) },
    Move { id: PointerId, pos: (i32, i32) },
    Release { id: PointerId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// A new fewest-moves record: save [`Game::best_text`].
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Play,
    /// The level select, with the keyboard's choice.
    Levels {
        selected: usize,
    },
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// The level is centred in here, cells as big as fit.
    pub board_area: Rect,
    pub title_pos: (i32, i32),
    pub title_scale: i32,
    /// LEVEL, MOVES and BEST.
    pub stat_boxes: [Rect; 3],
    /// Centre of the level's name and par.
    pub name_pos: (i32, i32),
    pub name_scale: i32,
    /// UNDO, RESTART and LEVELS.
    pub buttons: Vec<Button>,
    /// Up, down, left and right under the board (portrait only).
    pub dpad: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// The speaker: sound off and on, as M does, on every screen.
    pub sound: Button,
    /// The level select: boxes fill this area, `level_columns` a row.
    pub levels_area: Rect,
    pub level_columns: i32,
    pub levels_title_y: i32,
    pub levels_hint_y: i32,
}

pub fn landscape() -> Layout {
    Layout {
        size: (480, 360),
        board_area: Rect::new(8, 8, 344, 344),
        title_pos: (417, 22),
        title_scale: 3,
        stat_boxes: std::array::from_fn(|i| Rect::new(362, 46 + i as i32 * 44, 110, 34)),
        name_pos: (417, 186),
        name_scale: 1,
        buttons: vec![
            Button::new("undo", "UNDO", Rect::new(362, 206, 110, 32)),
            Button::new("restart", "RESTART", Rect::new(362, 244, 110, 32)),
            Button::new("levels", "LEVELS", Rect::new(362, 282, 110, 32)),
        ],
        dpad: Vec::new(),
        help: &["U: UNDO", "R: RESTART", "M: SOUND"],
        help_pos: (362, 318),
        sound: sound_button(Rect::new(432, 316, 44, 40)),
        levels_area: Rect::new(20, 64, 440, 236),
        level_columns: 5,
        levels_title_y: 30,
        levels_hint_y: 326,
    }
}

pub fn portrait() -> Layout {
    let pad = |action, label, x, y| Button::new(action, label, Rect::new(x, y, 80, 40));
    Layout {
        size: (360, 640),
        board_area: Rect::new(8, 112, 344, 330),
        title_pos: (180, 22),
        title_scale: 3,
        stat_boxes: std::array::from_fn(|i| Rect::new(8 + i as i32 * 118, 48, 108, 38)),
        name_pos: (180, 100),
        name_scale: 2,
        buttons: button_row(
            &[
                ("undo", "UNDO"),
                ("restart", "RESTART"),
                ("levels", "LEVELS"),
            ],
            8,
            450,
            344,
            44,
            8,
        ),
        dpad: vec![
            pad("up", "", 140, 502),
            pad("left", "", 56, 546),
            pad("right", "", 224, 546),
            pad("down", "", 140, 590),
        ],
        help: &[],
        help_pos: (0, 0),
        sound: sound_button(Rect::new(312, 4, 44, 40)),
        levels_area: Rect::new(20, 110, 320, 430),
        level_columns: 3,
        levels_title_y: 50,
        levels_hint_y: 580,
    }
}

/// Cell size and the board's top-left for `level` in `layout`.
pub fn board_geometry(layout: &Layout, level: &Level) -> (i32, (i32, i32)) {
    let area = layout.board_area;
    let cell = (area.w / level.width)
        .min(area.h / level.height)
        .min(MAX_CELL);
    let (w, h) = (cell * level.width, cell * level.height);
    (cell, (area.x + (area.w - w) / 2, area.y + (area.h - h) / 2))
}

fn cell_rect(layout: &Layout, level: &Level, (x, y): Pos) -> Rect {
    let (cell, (left, top)) = board_geometry(layout, level);
    Rect::new(left + x * cell, top + y * cell, cell, cell)
}

/// The box of level `index` on the level select.
pub fn level_rect(layout: &Layout, count: usize, index: usize) -> Rect {
    let columns = layout.level_columns;
    let rows = (count as i32 + columns - 1) / columns;
    let area = layout.levels_area;
    let w = (area.w - LEVEL_GAP * (columns - 1)) / columns;
    let h = (area.h - LEVEL_GAP * (rows - 1)) / rows;
    let (column, row) = (index as i32 % columns, index as i32 / columns);
    Rect::new(
        area.x + column * (w + LEVEL_GAP),
        area.y + row * (h + LEVEL_GAP),
        w,
        h,
    )
}

fn dir_for(action: &str) -> Option<Dir> {
    match action {
        "up" => Some(Dir::Up),
        "down" => Some(Dir::Down),
        "left" => Some(Dir::Left),
        "right" => Some(Dir::Right),
        _ => None,
    }
}

fn swipe_dir(way: Swipe) -> Dir {
    match way {
        Swipe::Up => Dir::Up,
        Swipe::Down => Dir::Down,
        Swipe::Left => Dir::Left,
        Swipe::Right => Dir::Right,
    }
}

/// The sound (in `sounds::sounds`) for something that happened.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Step => "step",
        Sound::Push => "push",
        Sound::OnGoal => "goal",
        Sound::Bump => "bump",
        Sound::Undo => "undo",
        Sound::Solved => "solved",
    }
}

/// What a pointer pressed on the play screen is doing.
#[derive(Clone, Copy, Debug)]
enum Press {
    /// Swiping: each [`SWIPE_DISTANCE`] dragged is one step, from `start`.
    Swipe { id: PointerId, start: (i32, i32) },
    /// Holding a d-pad button: one step now, then repeats.
    Pad {
        id: PointerId,
        dir: Dir,
        since_ms: u64,
        repeated: u64,
    },
}

impl Press {
    fn id(&self) -> PointerId {
        match *self {
            Press::Swipe { id, .. } | Press::Pad { id, .. } => id,
        }
    }
}

pub struct Game {
    pub web: bool,
    pub screen: Screen,
    pub levels: Vec<Level>,
    /// Index of the level in `puzzle`.
    pub index: usize,
    pub puzzle: Puzzle,
    /// Fewest moves per level, 0 for not solved.
    pub bests: Vec<u32>,
    /// The level just solved set a new best.
    pub new_best: bool,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    presses: Vec<Press>,
    now_ms: u64,
    /// The title card shows over the board until the first key or tap.
    pub intro: bool,
    /// When the level was last solved, for the banner opening.
    solved_ms: u64,
}

impl Game {
    /// A game starting on the first level not solved yet, with the bests
    /// read from `saved` (as written by [`Game::best_text`]).
    pub fn new(web: bool, saved: Option<&str>) -> Self {
        let levels = levels();
        let bests = parse_bests(saved, levels.len());
        let index = bests
            .iter()
            .position(|&best| best == 0)
            .unwrap_or(levels.len() - 1);
        Self {
            web,
            screen: Screen::Play,
            puzzle: Puzzle::new(levels[index].clone()),
            levels,
            index,
            bests,
            new_best: false,
            sound_on: true,
            sounds: Vec::new(),
            presses: Vec::new(),
            now_ms: 0,
            intro: true,
            solved_ms: 0,
        }
    }

    pub fn best_text(&self) -> String {
        best_text(&self.bests)
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        let core = self.puzzle.take_sounds().into_iter().map(sound_name);
        self.sounds.extend(core);
        std::mem::take(&mut self.sounds)
    }

    pub fn unlocked(&self, index: usize) -> bool {
        index < self.levels.len() && unlocked(&self.bests, index)
    }

    /// Advance the clock; held d-pad buttons walk again.
    pub fn update(&mut self, now_ms: u64) -> Outcome {
        self.now_ms = now_ms;
        let mut due = Vec::new();
        for press in &mut self.presses {
            if let Press::Pad {
                dir,
                since_ms,
                repeated,
                ..
            } = press
            {
                let total = repeats(now_ms.saturating_sub(*since_ms), REPEAT_DELAY_MS, REPEAT_MS);
                for _ in *repeated..total {
                    due.push(*dir);
                }
                *repeated = total;
            }
        }
        let mut outcome = Outcome::Continue;
        for dir in due {
            if self.walk(dir) == Outcome::Save {
                outcome = Outcome::Save;
            }
        }
        outcome
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let speaker = match event {
            Event::Press { id, pos } => id != PointerId::MouseRight && layout.sound.contains(pos),
            _ => false,
        };
        if event == Event::Key(Key::Sound) || speaker {
            self.toggle_sound();
            return Outcome::Continue;
        }
        if self.intro {
            return self.close_intro(event);
        }
        match self.screen {
            Screen::Play => self.play(event, layout),
            Screen::Levels { selected } => self.select(event, layout, selected),
        }
    }

    /// M or the speaker button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("goal");
        }
    }

    /// Any key or tap closes the title card and does nothing else (the
    /// first move is never made blind); Esc still quits on the desktop.
    fn close_intro(&mut self, event: Event) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(_) => self.intro = false,
            Event::Press { id, .. } if id != PointerId::MouseRight => self.intro = false,
            _ => {}
        }
        Outcome::Continue
    }

    fn play(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(key) => return self.play_key(key),
            Event::Press { id, pos } => {
                self.presses.retain(|p| p.id() != id);
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                if let Some(action) = button_at(&layout.buttons, pos) {
                    self.button(action);
                    return Outcome::Continue;
                }
                if let Some(dir) = button_at(&layout.dpad, pos).and_then(dir_for) {
                    self.presses.push(Press::Pad {
                        id,
                        dir,
                        since_ms: self.now_ms,
                        repeated: 0,
                    });
                    return self.walk(dir);
                }
                if self.puzzle.solved() {
                    self.next_level();
                    return Outcome::Continue;
                }
                self.presses.push(Press::Swipe { id, start: pos });
            }
            Event::Move { id, pos } => {
                let found = self.presses.iter_mut().find_map(|press| match press {
                    Press::Swipe { id: pressed, start } if *pressed == id => {
                        let way = swipe(*start, pos, SWIPE_DISTANCE)?;
                        *start = pos;
                        Some(swipe_dir(way))
                    }
                    _ => None,
                });
                if let Some(dir) = found {
                    return self.walk(dir);
                }
            }
            Event::Release { id } => self.presses.retain(|p| p.id() != id),
        }
        Outcome::Continue
    }

    fn play_key(&mut self, key: Key) -> Outcome {
        match key {
            Key::Up => return self.walk(Dir::Up),
            Key::Down => return self.walk(Dir::Down),
            Key::Left => return self.walk(Dir::Left),
            Key::Right => return self.walk(Dir::Right),
            Key::Undo => self.button("undo"),
            Key::Restart => self.button("restart"),
            Key::Levels => self.button("levels"),
            Key::Next => {
                if self.puzzle.solved() || self.unlocked(self.index + 1) {
                    self.next_level();
                }
            }
            Key::Enter => {
                if self.puzzle.solved() {
                    self.next_level();
                }
            }
            Key::Escape if !self.web => return Outcome::Quit,
            Key::Escape => self.button("levels"),
            Key::Sound => {}
        }
        Outcome::Continue
    }

    fn button(&mut self, action: &str) {
        match action {
            // Also after solving, to try for fewer moves from there.
            "undo" => {
                self.puzzle.undo();
                self.new_best = false;
            }
            "restart" => {
                self.puzzle.restart();
                self.new_best = false;
            }
            "levels" => {
                self.presses.clear();
                self.screen = Screen::Levels {
                    selected: self.index,
                };
            }
            _ => {}
        }
    }

    /// Step the worker; a solve records the moves.
    fn walk(&mut self, dir: Dir) -> Outcome {
        if self.puzzle.step(dir).is_none() || !self.puzzle.solved() {
            return Outcome::Continue;
        }
        self.presses.clear();
        self.solved_ms = self.now_ms;
        self.new_best = record(&mut self.bests, self.index, self.puzzle.moves);
        if self.new_best {
            Outcome::Save
        } else {
            Outcome::Continue
        }
    }

    /// On to the next level, or to the level select after the last.
    fn next_level(&mut self) {
        if self.index + 1 < self.levels.len() {
            self.start(self.index + 1);
        } else {
            self.screen = Screen::Levels {
                selected: self.index,
            };
        }
    }

    fn start(&mut self, index: usize) {
        self.index = index;
        self.puzzle = Puzzle::new(self.levels[index].clone());
        self.new_best = false;
        self.presses.clear();
        self.screen = Screen::Play;
    }

    /// Play level `index` if it is unlocked; the level in play goes on where
    /// it was left.
    fn pick(&mut self, index: usize) {
        if index == self.index {
            self.screen = Screen::Play;
        } else if self.unlocked(index) {
            self.start(index);
        }
    }

    fn select(&mut self, event: Event, layout: &Layout, selected: usize) -> Outcome {
        let count = self.levels.len();
        let columns = layout.level_columns as usize;
        let moved = match event {
            Event::Key(Key::Left) => Some(selected.saturating_sub(1)),
            Event::Key(Key::Right) => Some((selected + 1).min(count - 1)),
            Event::Key(Key::Up) => selected.checked_sub(columns),
            Event::Key(Key::Down) => Some(selected + columns).filter(|&below| below < count),
            _ => None,
        };
        if let Some(selected) = moved {
            self.screen = Screen::Levels { selected };
            return Outcome::Continue;
        }
        match event {
            Event::Key(Key::Enter) => self.pick(selected),
            Event::Key(Key::Levels) => self.screen = Screen::Play,
            Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
            Event::Key(Key::Escape) => self.screen = Screen::Play,
            Event::Press { id, pos } if id != PointerId::MouseRight => {
                if let Some(index) =
                    (0..count).find(|&i| contains(level_rect(layout, count, i), pos))
                {
                    self.pick(index);
                }
            }
            _ => {}
        }
        Outcome::Continue
    }
}

mod draw;

#[cfg(test)]
mod tests;
