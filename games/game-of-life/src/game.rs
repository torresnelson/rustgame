//! The game of life screens (port of `src/game_of_life/game_of_life.py`),
//! with no engine code: input goes in as [`Event`]s, frames come out on a
//! [`Canvas`].

use life::{CATALOGUE, Cell, Cells, Pattern, build, cell_at, next_generation, toggle};
use pixelfont::Rect;
use sandbox_ui::Canvas;
use touch::{Button, button_at, button_row};

pub const AMOUNT: i32 = 50;
pub const SIZE: i32 = 12;
pub const GAP: i32 = 1;
pub const SPEEDS: [u64; 7] = [1, 2, 5, 10, 20, 30, 60];
/// Index into `SPEEDS`: 10 generations per second.
pub const DEFAULT_SPEED: usize = 3;

pub const BOARD_SIZE: i32 = AMOUNT * SIZE + (AMOUNT - 1) * GAP;
pub const STATUS_HEIGHT: i32 = 36;
pub const BAR_TOP: i32 = BOARD_SIZE + STATUS_HEIGHT;
pub const BAR_HEIGHT: i32 = 56;
pub const PORTRAIT_ROW: i32 = 150;

pub const MENU_TOP: i32 = 96;
pub const MENU_ROW: i32 = 34;
pub const PREVIEW: Rect = Rect::new(BOARD_SIZE - 232, MENU_TOP - 4, 214, 214);
/// Fits `PREVIEW`'s width at font scale 2.
pub const DESCRIPTION_CHARS: usize = 17;
pub const DESCRIPTION_ROW: i32 = 22;

/// Canvas size and touch targets for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub name: &'static str,
    pub size: (i32, i32),
    /// Board controls.
    pub buttons: Vec<Button>,
    /// Loads the selected pattern from the picker.
    pub start: Button,
    pub label_scale: i32,
}

const BOARD_ACTIONS: [(&str, &str); 7] = [
    ("run", "RUN"),
    ("step", "STEP"),
    ("slower", "-"),
    ("faster", "+"),
    ("reset", "RESET"),
    ("clear", "CLEAR"),
    ("back", "BACK"),
];

pub fn landscape() -> Layout {
    Layout {
        name: "landscape",
        size: (BOARD_SIZE, BAR_TOP + BAR_HEIGHT),
        buttons: button_row(
            &BOARD_ACTIONS,
            8,
            BAR_TOP,
            BOARD_SIZE - 16,
            BAR_HEIGHT - 8,
            8,
        ),
        start: Button::new("start", "START", Rect::new(PREVIEW.x, 452, PREVIEW.w, 48)),
        label_scale: 2,
    }
}

/// Same board, then two rows of thumb-sized buttons under it.
pub fn portrait() -> Layout {
    let mut buttons = button_row(
        &BOARD_ACTIONS[..4],
        8,
        BAR_TOP + 8,
        BOARD_SIZE - 16,
        PORTRAIT_ROW,
        8,
    );
    buttons.extend(button_row(
        &BOARD_ACTIONS[4..],
        8,
        BAR_TOP + 16 + PORTRAIT_ROW,
        BOARD_SIZE - 16,
        PORTRAIT_ROW,
        8,
    ));
    Layout {
        name: "portrait",
        size: (BOARD_SIZE, BAR_TOP + 2 * PORTRAIT_ROW + 3 * 8),
        buttons,
        start: Button::new(
            "start",
            "START",
            Rect::new(
                8,
                BAR_TOP + 16 + PORTRAIT_ROW,
                BOARD_SIZE - 16,
                PORTRAIT_ROW,
            ),
        ),
        label_scale: 3,
    }
}

/// Keyboard input the game understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Space,
    Escape,
    Step,
    Faster,
    Slower,
    Reset,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Key(Key),
    /// A press of the main mouse button or a finger, in canvas pixels.
    Press {
        pos: (i32, i32),
        touch: bool,
    },
    /// The mouse cursor moved (touches never hover).
    Hover((i32, i32)),
}

/// What the app should do after an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Close the game (desktop only).
    Quit,
}

#[derive(Debug)]
pub struct Board {
    pub pattern: usize,
    pub cells: Cells,
    pub generation: u32,
    pub running: bool,
    pub speed: usize,
    /// How each cell looks, kept in step with `cells` (drawing only).
    pub ages: Ages,
    last_step_ms: u64,
    step_once: bool,
}

/// Generations a cell keeps an afterglow after it dies.
pub const AFTERGLOW: i8 = 2;

/// One byte per board cell (row by row) for drawing: a positive age is
/// the generations a live cell has lived (1: born this generation), a
/// negative one the afterglow left after it died, 0 a dark cell. The
/// rules stay in `life`; this only remembers what to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ages(Vec<i8>);

/// The age of a cell after a generation, from its age before and
/// whether it is alive now.
pub fn next_age(age: i8, alive: bool) -> i8 {
    match (alive, age) {
        (true, a) if a > 0 => a.saturating_add(1),
        (true, _) => 1,
        (false, a) if a > 0 => -AFTERGLOW,
        (false, a) => (a + 1).min(0),
    }
}

impl Ages {
    /// A board of cells that have lived a while (a loaded pattern).
    pub fn settled(cells: &Cells) -> Self {
        let mut ages = Self(vec![0; (AMOUNT * AMOUNT) as usize]);
        for &cell in cells {
            ages.0[Self::index(cell)] = 2;
        }
        ages
    }

    fn index((row, column): Cell) -> usize {
        (row * AMOUNT + column) as usize
    }

    #[cfg(test)]
    pub fn get(&self, cell: Cell) -> i8 {
        self.0[Self::index(cell)]
    }

    /// One generation on: `cells` is the board after it.
    pub fn advance(&mut self, cells: &Cells) {
        for (i, age) in self.0.iter_mut().enumerate() {
            let cell = (i as i32 / AMOUNT, i as i32 % AMOUNT);
            *age = next_age(*age, cells.contains(&cell));
        }
    }

    /// A cell toggled by hand: born now, or gone without a glow.
    pub fn set(&mut self, cell: Cell, alive: bool) {
        self.0[Self::index(cell)] = if alive { 1 } else { 0 };
    }

    pub fn clear(&mut self) {
        self.0.fill(0);
    }

    /// Every cell that shows (alive or glowing) with its age.
    pub fn lit(&self) -> impl Iterator<Item = (Cell, i8)> + '_ {
        self.0
            .iter()
            .enumerate()
            .filter(|&(_, &age)| age != 0)
            .map(|(i, &age)| ((i as i32 / AMOUNT, i as i32 % AMOUNT), age))
    }
}

#[derive(Debug)]
pub enum Screen {
    Picker { selected: usize },
    Board(Board),
}

pub struct Game {
    pub screen: Screen,
    /// The browser has nothing to quit to and shows touch hints.
    pub web: bool,
    /// App time of the last update, for animation.
    pub now_ms: u64,
    rng: fastrand::Rng,
}

/// Greedy word wrap to lines of at most `width` characters.
pub fn wrap(value: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in value.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if candidate.chars().count() > width && !line.is_empty() {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub fn status_text(generation: u32, population: usize, speed: u64, running: bool) -> String {
    let state = if running { "RUN" } else { "PAUSE" };
    format!("GEN {generation}  POP {population}  {speed}/S  {state}")
}

/// Handle a press on menu row `index`: (selected, start it?).
///
/// A mouse hovers before it clicks, so a click starts right away. A finger
/// cannot hover, so a tap only selects (to show the preview) and START loads
/// it; a second tap would be a double tap, which some phones turn into a zoom.
pub fn pick_tap(index: usize, touch: bool) -> (usize, bool) {
    (index, !touch)
}

pub fn menu_index_at((x, y): (i32, i32)) -> Option<usize> {
    let index = (y - MENU_TOP + 8).div_euclid(MENU_ROW);
    let in_list = x < PREVIEW.x - 8 && y >= MENU_TOP - 8;
    (in_list && (0..CATALOGUE.len() as i32).contains(&index)).then_some(index as usize)
}

impl Game {
    pub fn new(web: bool, seed: u64) -> Self {
        Self {
            screen: Screen::Picker { selected: 0 },
            web,
            now_ms: 0,
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    fn start(&mut self, pattern: usize) {
        let cells = build(CATALOGUE[pattern], AMOUNT, AMOUNT, &mut self.rng);
        self.screen = Screen::Board(Board {
            pattern,
            ages: Ages::settled(&cells),
            cells,
            generation: 0,
            running: false,
            speed: DEFAULT_SPEED,
            last_step_ms: 0,
            step_once: false,
        });
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match &mut self.screen {
            Screen::Picker { selected } => {
                let count = CATALOGUE.len();
                let mut start = None;
                match event {
                    Event::Key(Key::Up) => *selected = (*selected + count - 1) % count,
                    Event::Key(Key::Down) => *selected = (*selected + 1) % count,
                    Event::Key(Key::Enter | Key::Space) => start = Some(*selected),
                    Event::Key(Key::Escape) if !self.web => return Outcome::Quit,
                    Event::Hover(pos) => {
                        if let Some(index) = menu_index_at(pos) {
                            *selected = index;
                        }
                    }
                    Event::Press { pos, touch } => {
                        if layout.start.contains(pos) {
                            start = Some(*selected);
                        } else if let Some(index) = menu_index_at(pos) {
                            let (index, go) = pick_tap(index, touch);
                            *selected = index;
                            if go {
                                start = Some(index);
                            }
                        }
                    }
                    Event::Key(_) => {}
                }
                if let Some(pattern) = start {
                    self.start(pattern);
                }
            }
            Screen::Board(board) => {
                let action = match event {
                    Event::Key(Key::Space) => Some("run"),
                    Event::Key(Key::Step) => Some("step"),
                    Event::Key(Key::Faster) => Some("faster"),
                    Event::Key(Key::Slower) => Some("slower"),
                    Event::Key(Key::Reset) => Some("reset"),
                    Event::Key(Key::Clear) => Some("clear"),
                    Event::Key(Key::Escape) => Some("back"),
                    Event::Press { pos, .. } => {
                        let action = button_at(&layout.buttons, pos);
                        if action.is_none()
                            && !board.running
                            && let Some(cell) = cell_at(pos.0, pos.1, SIZE, GAP, AMOUNT)
                        {
                            board.cells = toggle(&board.cells, cell);
                            board.ages.set(cell, board.cells.contains(&cell));
                        }
                        action
                    }
                    _ => None,
                };
                match action {
                    Some("run") => board.running = !board.running && !board.cells.is_empty(),
                    Some("step") if !board.running => board.step_once = true,
                    Some("faster") => board.speed = (board.speed + 1).min(SPEEDS.len() - 1),
                    Some("slower") => board.speed = board.speed.saturating_sub(1),
                    Some("reset") => {
                        let pattern = board.pattern;
                        self.start(pattern);
                    }
                    Some("clear") => {
                        board.cells.clear();
                        board.ages.clear();
                        board.generation = 0;
                        board.running = false;
                    }
                    Some("back") => {
                        self.screen = Screen::Picker {
                            selected: board.pattern,
                        }
                    }
                    _ => {}
                }
            }
        }
        Outcome::Continue
    }

    /// Advance the board when a generation is due (`now_ms`: app time).
    pub fn update(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
        let Screen::Board(board) = &mut self.screen else {
            return;
        };
        let interval = 1000 / SPEEDS[board.speed];
        let due = board.running && now_ms.saturating_sub(board.last_step_ms) >= interval;
        if due || board.step_once {
            board.cells = next_generation(&board.cells, AMOUNT, AMOUNT);
            board.ages.advance(&board.cells);
            board.generation += 1;
            // Keep to the clock: a step that lands a frame late does not
            // push the next one later. Too far behind (a stalled tab, or a
            // speed above the frame rate), start counting again from now.
            board.last_step_ms += interval;
            if board.step_once || now_ms.saturating_sub(board.last_step_ms) >= interval {
                board.last_step_ms = now_ms;
            }
            board.step_once = false;
            // Everything died: go back to editing instead of running empty.
            board.running = board.running && !board.cells.is_empty();
        }
    }
}

mod draw;
#[cfg(test)]
mod tests;
