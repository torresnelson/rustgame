//! Crates screens with no engine code: the level being played and the level
//! select. `main.rs` feeds it input events and the clock and shows what
//! [`Game::draw`] paints.

use crates_core::{
    Dir, Level, Pos, Puzzle, Sound, Tile, best_text, levels, parse_bests, record, unlocked,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, GREY, RED, WHITE, center, centered, contains, draw_box, draw_button, label,
    title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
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

const FLOOR: Rgb = (28, 28, 48);
const FLOOR_LINE: Rgb = (40, 40, 64);
const BRICK: Rgb = (168, 52, 16);
const MORTAR: Rgb = (88, 24, 8);
const WOOD: Rgb = (228, 148, 56);
const WOOD_DARK: Rgb = (136, 72, 16);
const WOOD_EDGE: Rgb = (72, 36, 8);
const PLACED: Rgb = (88, 216, 84);
const PLACED_DARK: Rgb = (0, 120, 32);
const SKIN: Rgb = (252, 188, 148);
const SHIRT: Rgb = (0, 120, 248);

/// 8x8 sprites drawn at a whole number of screen pixels per sprite pixel.
/// Letters pick colours (see [`sprite_color`]); `.` is see-through.
const WORKER: [&str; 8] = [
    "..hhhh..", "..ssss..", "..sese..", "...ss...", ".bbbbbb.", "s.bbbb.s", "..b..b..", ".kk..kk.",
];
const CRATE: [&str; 8] = [
    "oooooooo", "oxllllxo", "olxllxlo", "ollxxllo", "ollxxllo", "olxllxlo", "oxllllxo", "oooooooo",
];
const WALL: [&str; 8] = [
    "rrrmrrrr", "rrrmrrrr", "rrrmrrrr", "mmmmmmmm", "rrrrrrrm", "rrrrrrrm", "rrrrrrrm", "mmmmmmmm",
];
const GOAL: [&str; 8] = [
    "........", "........", "...gg...", "..g..g..", "..g..g..", "...gg...", "........", "........",
];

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
    /// Centre of "SOUND OFF" while muted.
    pub sound_pos: (i32, i32),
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
        help: &["U: UNDO  R: RESTART", "M: SOUND ON/OFF"],
        help_pos: (362, 322),
        sound_pos: (417, 349),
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
        sound_pos: (310, 612),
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
        if event == Event::Key(Key::Sound) {
            self.sound_on = !self.sound_on;
            if self.sound_on {
                self.sounds.push("goal"); // a chime to show it is on
            }
            return Outcome::Continue;
        }
        match self.screen {
            Screen::Play => self.play(event, layout),
            Screen::Levels { selected } => self.select(event, layout, selected),
        }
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

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        match self.screen {
            Screen::Play => self.draw_play(canvas, layout),
            Screen::Levels { selected } => self.draw_levels(canvas, layout, selected),
        }
        if !self.sound_on {
            centered(canvas, "SOUND OFF", layout.sound_pos, RED, 1);
        }
    }

    fn draw_play(&self, canvas: &mut Canvas, layout: &Layout) {
        title(canvas, "CRATES", layout.title_pos, GOLD, layout.title_scale);
        let best = match self.bests[self.index] {
            0 => "-".to_owned(),
            moves => moves.to_string(),
        };
        let stats = [
            ("LEVEL", format!("{}/{}", self.index + 1, self.levels.len())),
            ("MOVES", self.puzzle.moves.to_string()),
            ("BEST", best),
        ];
        for (rect, (name, value)) in layout.stat_boxes.iter().zip(stats) {
            draw_box(canvas, *rect, Some(name));
            let (x, y) = center(*rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        let level = &self.puzzle.level;
        let name = format!("{}  PAR {}", level.name, level.par);
        centered(canvas, &name, layout.name_pos, DIM, layout.name_scale);
        for button in &layout.buttons {
            draw_button(canvas, button, WHITE);
        }
        for button in &layout.dpad {
            draw_pad(canvas, button);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        self.draw_board(canvas, layout);
        if self.puzzle.solved() {
            self.draw_solved(canvas, layout);
        }
    }

    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let level = &self.puzzle.level;
        for pos in level.cells() {
            let rect = cell_rect(layout, level, pos);
            match level.tile(pos) {
                Tile::Outside => continue,
                Tile::Wall => {
                    canvas.fill_rect(rect, MORTAR);
                    draw_sprite(canvas, rect, &WALL);
                    continue;
                }
                Tile::Floor | Tile::Goal => {
                    canvas.fill_rect(rect, FLOOR);
                    canvas.outline(rect, FLOOR_LINE, 1);
                }
            }
            if level.tile(pos) == Tile::Goal {
                draw_sprite(canvas, rect, &GOAL);
            }
            if self.puzzle.crate_at(pos) {
                let placed = level.tile(pos) == Tile::Goal;
                draw_sprite_with(canvas, rect, &CRATE, placed);
            }
        }
        let worker = cell_rect(layout, level, self.puzzle.worker);
        draw_sprite(canvas, worker, &WORKER);
    }

    fn draw_solved(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_area;
        let rect = Rect::new(area.x + 12, area.y + area.h / 2 - 50, area.w - 24, 100);
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        let last = self.index + 1 == self.levels.len();
        let heading = if last { "ALL LEVELS DONE!" } else { "SOLVED!" };
        centered(canvas, heading, (x, y - 28), GOLD, 2);
        let moves = format!("{} MOVES", self.puzzle.moves);
        centered(canvas, &moves, (x, y - 4), WHITE, 2);
        let note = if self.new_best {
            "NEW BEST!".to_owned()
        } else {
            format!("BEST {}", self.bests[self.index])
        };
        let color = if self.new_best { GREEN } else { DIM };
        centered(canvas, &note, (x, y + 16), color, 1);
        let hint = match (self.web, last) {
            (true, false) => "TAP FOR THE NEXT LEVEL",
            (false, false) => "N OR ENTER: NEXT LEVEL",
            (true, true) => "TAP FOR THE LEVELS",
            (false, true) => "ENTER: LEVELS",
        };
        centered(canvas, hint, (x, y + 34), WHITE, 1);
    }

    fn draw_levels(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let middle = layout.size.0 / 2;
        title(canvas, "CRATES", (middle, layout.levels_title_y), GOLD, 3);
        let count = self.levels.len();
        for (i, level) in self.levels.iter().enumerate() {
            let rect = level_rect(layout, count, i);
            draw_box(canvas, rect, None);
            let (x, y) = center(rect);
            let open = self.unlocked(i);
            let color = match (i == selected, open, self.bests[i] > 0) {
                (true, _, _) => GOLD,
                (_, false, _) => GREY,
                (_, _, true) => GREEN,
                _ => WHITE,
            };
            centered(canvas, &(i + 1).to_string(), (x, y - 8), color, 2);
            let detail = match (open, self.bests[i]) {
                (false, _) => "LOCKED".to_owned(),
                (true, 0) => format!("PAR {}", level.par),
                (true, best) => format!("BEST {best}"),
            };
            centered(canvas, &detail, (x, y + 12), DIM, 1);
            if i == self.index {
                canvas.outline(
                    Rect::new(rect.x + 4, rect.y + 4, rect.w - 8, rect.h - 8),
                    GOLD,
                    1,
                );
            }
        }
        let hint = if self.web {
            "TAP A LEVEL TO PLAY"
        } else {
            "ARROWS + ENTER OR CLICK"
        };
        centered(canvas, hint, (middle, layout.levels_hint_y), DIM, 2);
    }
}

/// A d-pad button: a box with a pixel arrow pointing its way.
fn draw_pad(canvas: &mut Canvas, button: &Button) {
    draw_box(canvas, button.rect, None);
    let Some(dir) = dir_for(button.action) else {
        return;
    };
    let (cx, cy) = center(button.rect);
    let (dx, dy) = dir.delta();
    // Rows of a triangle, from its tip 4 px out from the centre back to a
    // base 15 px wide.
    for half in 0..8 {
        let along = 4 - half;
        let (x, y) = (cx + dx * along, cy + dy * along);
        let rect = if dx == 0 {
            Rect::new(x - half, y, 2 * half + 1, 1)
        } else {
            Rect::new(x, y - half, 1, 2 * half + 1)
        };
        canvas.fill_rect(rect, WHITE);
    }
}

fn sprite_color(char: char, placed: bool) -> Option<Rgb> {
    Some(match char {
        'h' => GOLD,
        's' => SKIN,
        'e' => BLACK,
        'b' => SHIRT,
        'k' => GREY,
        'o' => WOOD_EDGE,
        'l' if placed => PLACED,
        'x' if placed => PLACED_DARK,
        'l' => WOOD,
        'x' => WOOD_DARK,
        'r' => BRICK,
        'm' => MORTAR,
        'g' => GOLD,
        _ => return None,
    })
}

fn draw_sprite(canvas: &mut Canvas, rect: Rect, rows: &[&str; 8]) {
    draw_sprite_with(canvas, rect, rows, false);
}

/// `rows` scaled to the biggest whole pixel size that fits `rect`, centred.
fn draw_sprite_with(canvas: &mut Canvas, rect: Rect, rows: &[&str; 8], placed: bool) {
    let pixel = (rect.w.min(rect.h) / 8).max(1);
    let x0 = rect.x + (rect.w - 8 * pixel) / 2;
    let y0 = rect.y + (rect.h - 8 * pixel) / 2;
    for (y, row) in rows.iter().enumerate() {
        for (x, char) in row.chars().enumerate() {
            if let Some(color) = sprite_color(char, placed) {
                let (x, y) = (x0 + x as i32 * pixel, y0 + y as i32 * pixel);
                canvas.fill_rect(Rect::new(x, y, pixel, pixel), color);
            }
        }
    }
}

#[cfg(test)]
mod tests;
