//! Garden rules with no engine code: a crawler of segments winds down a
//! grid field scattered with mushrooms, sideways, a row lower and turning
//! round at each edge or mushroom, while a shooter in the patch at the
//! bottom shoots it up one segment at a time. A hit segment becomes a
//! mushroom and splits the crawler in two. A jumper bounces through the
//! patch eating mushrooms, a dropper falls planting them, and a crosser
//! poisons the ones it passes, which send a crawler diving straight down.
//! All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left; mushrooms and segments sit on cells of `CELL` pixels.

use fastrand::Rng;

/// A grid cell's side in field pixels.
pub const CELL: f32 = 12.0;
/// The grid: columns across, rows down.
pub const COLUMNS: i32 = 24;
pub const ROWS: i32 = 30;
pub const WIDTH: f32 = COLUMNS as f32 * CELL;
pub const HEIGHT: f32 = ROWS as f32 * CELL;
/// The patch at the bottom: the shooter's zone, where a crawler that gets
/// there stays, bouncing.
pub const ZONE_ROWS: i32 = 6;
pub const ZONE_TOP_ROW: i32 = ROWS - ZONE_ROWS;
pub const ZONE_TOP: f32 = ZONE_TOP_ROW as f32 * CELL;

/// Mushrooms seeded at the start of a game.
pub const START_MUSHROOMS: usize = 40;
/// Hits a mushroom takes; it shows one damage stage per hit.
pub const MUSHROOM_HP: u8 = 4;
/// Clearing a mushroom.
pub const MUSHROOM_POINTS: u32 = 1;
/// Each damaged or poisoned mushroom restored after a life lost.
pub const RESTORE_POINTS: u32 = 5;
/// One mushroom is restored every this many steps.
pub const RESTORE_EVERY: u32 = 5;

/// Segments in every wave, shared between the long crawler and the
/// single heads.
pub const SEGMENTS: usize = 12;
/// Single heads in a wave: one more each wave, up to this many.
pub const HEADS_MAX: u32 = 6;
/// Crawler speed in cells a step: 2.4 px a step in the first wave ...
pub const SPEED_START: f32 = 0.2;
/// ... this much faster each wave ...
pub const SPEED_PER_WAVE: f32 = 0.02;
/// ... up to 3.6 px a step.
pub const SPEED_MAX: f32 = 0.3;
pub const HEAD_POINTS: u32 = 100;
pub const BODY_POINTS: u32 = 10;
/// Once a head has reached the bottom row, a single head trickles in
/// every `trickle_gap` steps while there are fewer crawlers than this.
pub const CRAWLERS_MAX: usize = 8;
pub const TRICKLE_START: u32 = 360;
pub const TRICKLE_PER_WAVE: u32 = 30;
pub const TRICKLE_FLOOR: u32 = 150;

/// The shooter's hit box, a little narrower than a cell so it fits a
/// one-cell gap between mushrooms with room to spare.
pub const SHOOTER_W: f32 = 10.0;
pub const SHOOTER_H: f32 = 12.0;
/// Where a new shooter comes in: the middle of the bottom row.
pub const SHOOTER_START: (f32, f32) = ((WIDTH - SHOOTER_W) / 2.0, HEIGHT - SHOOTER_H);
/// Held keys: 150 px a second, across the patch in about 2 s.
pub const SHOOTER_SPEED: f32 = 2.5;
/// Following the mouse or a finger: at most this far on each axis a step.
pub const FOLLOW_SPEED: f32 = 6.0;
pub const SHOT_W: f32 = 2.0;
pub const SHOT_H: f32 = 8.0;
/// From the patch to the top in about 30 steps.
pub const SHOT_SPEED: f32 = 10.0;
/// Shots and the shooter move at most this far between collision checks,
/// well under the 12 px of a mushroom or segment, so nothing is skipped.
pub const MAX_SUBSTEP: f32 = 2.0;
/// Steps between a shot ending and the next one.
pub const FIRE_COOLDOWN: u32 = 3;
/// Hit boxes that hurt the shooter are this much smaller on every side,
/// so a graze is forgiven.
pub const HURT_INSET: f32 = 2.0;

/// The jumper: bounces up and down through the patch while crossing it.
pub const JUMPER_W: f32 = 16.0;
pub const JUMPER_H: f32 = 10.0;
pub const JUMPER_VX: f32 = 1.0;
/// Vertical speed, picked between these at each bounce.
pub const JUMPER_VY_MIN: f32 = 1.2;
pub const JUMPER_VY_MAX: f32 = 2.6;
/// Points for a jumper shot from within these distances (centre to
/// centre) of the shooter, and farther.
pub const JUMPER_NEAR: [f32; 2] = [24.0, 48.0];
pub const JUMPER_POINTS: [u32; 3] = [1000, 500, 250];
/// A jumper eats one in this many mushrooms it crosses.
pub const EAT_ONE_IN: u32 = 2;
/// Steps between jumpers: this many in the first wave (plus up to half
/// again at random), fewer each wave, down to the floor.
pub const JUMPER_GAP_START: u32 = 420;
pub const JUMPER_GAP_PER_WAVE: u32 = 30;
pub const JUMPER_GAP_FLOOR: u32 = 180;

/// The dropper: falls straight down, planting mushrooms.
pub const DROPPER_W: f32 = 10.0;
pub const DROPPER_H: f32 = 12.0;
pub const DROPPER_SPEED: f32 = 3.0;
pub const DROPPER_POINTS: u32 = 200;
/// It plants a mushroom in one in this many rows it enters.
pub const PLANT_ONE_IN: u32 = 3;
/// It comes from this wave on (0 is the first) ...
pub const DROPPER_FROM_WAVE: u32 = 1;
/// ... only while the patch holds fewer mushrooms than this.
pub const DROPPER_ZONE_MIN: usize = 5;
pub const DROPPER_GAP_START: u32 = 300;
pub const DROPPER_GAP_PER_WAVE: u32 = 20;
pub const DROPPER_GAP_FLOOR: u32 = 120;

/// The crosser: slides across the middle of the field, poisoning the
/// mushrooms it passes over.
pub const CROSSER_W: f32 = 16.0;
pub const CROSSER_H: f32 = 10.0;
pub const CROSSER_SPEED: f32 = 1.0;
pub const CROSSER_POINTS: u32 = 1000;
pub const CROSSER_FROM_WAVE: u32 = 2;
/// The rows it may cross.
pub const CROSS_ROWS: std::ops::Range<i32> = 4..20;
pub const CROSSER_GAP_START: u32 = 900;
pub const CROSSER_GAP_PER_WAVE: u32 = 60;
pub const CROSSER_GAP_FLOOR: u32 = 480;
/// Its sound repeats this often while it crosses.
pub const CROSSER_SOUND_EVERY: u32 = 30;

pub const START_LIVES: u32 = 3;
pub const LIVES_MAX: u32 = 6;
/// A life for every this many points.
pub const EXTRA_LIFE_EVERY: u32 = 5000;
/// After a life lost everything holds still at least this many steps
/// (longer while mushrooms are still being restored).
pub const RESPAWN_STEPS: u32 = 90;
/// A burst shows this many steps.
pub const POP_STEPS: u32 = 16;

/// A grid cell: column and row. Crawler segments may sit off the field
/// at the sides while they come in.
pub type Cell = (i32, i32);

/// Is the cell on the field?
pub fn in_field((x, y): Cell) -> bool {
    (0..COLUMNS).contains(&x) && (0..ROWS).contains(&y)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl FRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// A cell's square.
    pub fn cell((x, y): Cell) -> Self {
        Self::new(x as f32 * CELL, y as f32 * CELL, CELL, CELL)
    }

    pub fn overlaps(&self, other: &FRect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    /// The same rect, `by` smaller on every side.
    pub fn inset(&self, by: f32) -> Self {
        Self::new(
            self.x + by,
            self.y + by,
            self.w - 2.0 * by,
            self.h - 2.0 * by,
        )
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// The field cells it overlaps, row by row from the top.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        let span = |from: f32, to: f32, cells: i32| {
            let first = (from / CELL).floor().max(0.0) as i32;
            let last = ((to / CELL).ceil() as i32).min(cells);
            first..last
        };
        let columns = span(self.x, self.x + self.w, COLUMNS);
        span(self.y, self.bottom(), ROWS)
            .flat_map(move |row| columns.clone().map(move |column| (column, row)))
            .filter(|&cell| FRect::cell(cell).overlaps(self))
    }
}

/// A mushroom on a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mushroom {
    /// Hits left, `MUSHROOM_HP` when whole.
    pub hp: u8,
    pub poisoned: bool,
}

impl Mushroom {
    pub const WHOLE: Mushroom = Mushroom {
        hp: MUSHROOM_HP,
        poisoned: false,
    };

    /// Damaged or poisoned: restored after a life lost.
    pub fn spoiled(&self) -> bool {
        self.hp < MUSHROOM_HP || self.poisoned
    }
}

/// Every cell's mushroom, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mushrooms {
    cells: Vec<Option<Mushroom>>,
}

impl Default for Mushrooms {
    fn default() -> Self {
        Self {
            cells: vec![None; (COLUMNS * ROWS) as usize],
        }
    }
}

impl Mushrooms {
    fn index((x, y): Cell) -> Option<usize> {
        in_field((x, y)).then_some((y * COLUMNS + x) as usize)
    }

    pub fn get(&self, cell: Cell) -> Option<Mushroom> {
        Self::index(cell).and_then(|i| self.cells[i])
    }

    pub fn get_mut(&mut self, cell: Cell) -> Option<&mut Mushroom> {
        Self::index(cell).and_then(|i| self.cells[i].as_mut())
    }

    /// Put a mushroom on a cell (or clear it with `None`); off the field
    /// nothing happens.
    pub fn set(&mut self, cell: Cell, mushroom: Option<Mushroom>) {
        if let Some(i) = Self::index(cell) {
            self.cells[i] = mushroom;
        }
    }

    /// Every mushroom with its cell, row by row from the top.
    pub fn iter(&self) -> impl Iterator<Item = (Cell, Mushroom)> + '_ {
        self.cells.iter().enumerate().filter_map(|(i, m)| {
            let i = i as i32;
            m.map(|m| ((i % COLUMNS, i / COLUMNS), m))
        })
    }

    pub fn count(&self) -> usize {
        self.iter().count()
    }

    /// Mushrooms in the patch at the bottom.
    pub fn in_zone(&self) -> usize {
        self.iter().filter(|((_, y), _)| *y >= ZONE_TOP_ROW).count()
    }

    /// The cells of the mushrooms `rect` overlaps, row by row from the top.
    pub fn under(&self, rect: FRect) -> impl Iterator<Item = Cell> + '_ {
        let cells: Vec<Cell> = rect.cells().collect();
        cells.into_iter().filter(|&c| self.get(c).is_some())
    }
}

/// One part of a crawler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// The cell it is moving into (or sits on).
    pub cell: Cell,
    /// The cell it came from; it is drawn between the two.
    pub prev: Cell,
}

/// A chain of segments, the head first, the body following the head's
/// path one cell at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Crawler {
    pub segments: Vec<Segment>,
    /// Sideways: +1 right, -1 left.
    pub dir: i32,
    /// Rows: +1 going down, -1 coming back up in the patch.
    pub vy: i32,
    /// Poisoned: going straight down to the bottom row.
    pub diving: bool,
    /// How far into its next move, 0 to 1.
    pub progress: f32,
}

impl Crawler {
    /// A crawler of `len` segments coming in on `row` from the left (or the
    /// right), its head `delay` cells off the field (0: on the edge
    /// column) and its body trailing behind it off the field.
    pub fn entering(len: usize, from_left: bool, delay: i32, row: i32) -> Self {
        let dir = if from_left { 1 } else { -1 };
        let head = if from_left {
            -delay
        } else {
            COLUMNS - 1 + delay
        };
        let segments = (0..len as i32)
            .map(|i| {
                let cell = (head - dir * i, row);
                Segment { cell, prev: cell }
            })
            .collect();
        Self {
            segments,
            dir,
            vy: 1,
            diving: false,
            progress: 0.0,
        }
    }

    pub fn head(&self) -> Cell {
        self.segments[0].cell
    }

    /// Where segment `i` is drawn now (its top-left corner).
    pub fn segment_pos(&self, i: usize) -> (f32, f32) {
        let Segment { cell, prev } = self.segments[i];
        let t = self.progress;
        let at = |a: i32, b: i32| (a as f32 + (b - a) as f32 * t) * CELL;
        (at(prev.0, cell.0), at(prev.1, cell.1))
    }

    /// Segment `i`'s hit box, where it is drawn.
    pub fn segment_rect(&self, i: usize) -> FRect {
        let (x, y) = self.segment_pos(i);
        FRect::new(x, y, CELL, CELL)
    }

    /// The cell the head moves into next, turning, bouncing or diving as
    /// the rules say (and updating its headings).
    pub fn next_cell(&mut self, mushrooms: &Mushrooms) -> Cell {
        let (x, y) = self.head();
        // Coming in from a side: straight onto the field.
        if x < 0 {
            self.dir = 1;
            return (x + 1, y);
        }
        if x >= COLUMNS {
            self.dir = -1;
            return (x - 1, y);
        }
        if self.diving {
            if y < ROWS - 1 {
                // Landing on the bottom row ends the dive; it bounces from
                // there.
                if y + 1 == ROWS - 1 {
                    self.diving = false;
                    self.vy = -1;
                }
                return (x, y + 1);
            }
            self.diving = false;
            self.vy = -1;
        }
        let ahead = (x + self.dir, y);
        if in_field(ahead) {
            match mushrooms.get(ahead) {
                None => return ahead,
                Some(m) if m.poisoned && y < ROWS - 1 => {
                    self.diving = true;
                    self.dir = -self.dir;
                    return (x, y + 1);
                }
                Some(_) => {}
            }
        }
        // Blocked: a row down (or up, in the patch) and turn round.
        if self.vy > 0 && y >= ROWS - 1 {
            self.vy = -1;
        } else if self.vy < 0 && y <= ZONE_TOP_ROW {
            self.vy = 1;
        }
        self.dir = -self.dir;
        (x, y + self.vy)
    }

    /// Move the head to `cell` and every other segment into the cell of
    /// the one ahead of it.
    pub fn shift(&mut self, cell: Cell) {
        let mut next = cell;
        for segment in &mut self.segments {
            segment.prev = segment.cell;
            segment.cell = next;
            next = segment.prev;
        }
    }

    /// One move: the head picks its next cell and the body follows.
    pub fn advance(&mut self, mushrooms: &Mushrooms) {
        let cell = self.next_cell(mushrooms);
        self.shift(cell);
    }
}

/// Crawler speed in cells a step for a wave (0 is the first).
pub fn speed(wave: u32) -> f32 {
    (SPEED_START + SPEED_PER_WAVE * wave as f32).min(SPEED_MAX)
}

/// Single heads in a wave besides the long crawler.
pub fn heads(wave: u32) -> u32 {
    wave.min(HEADS_MAX)
}

/// A gap that shrinks each wave down to a floor.
fn gap(start: u32, per_wave: u32, floor: u32, wave: u32) -> u32 {
    start.saturating_sub(per_wave * wave).max(floor)
}

pub fn trickle_gap(wave: u32) -> u32 {
    gap(TRICKLE_START, TRICKLE_PER_WAVE, TRICKLE_FLOOR, wave)
}

pub fn jumper_gap(wave: u32) -> u32 {
    gap(
        JUMPER_GAP_START,
        JUMPER_GAP_PER_WAVE,
        JUMPER_GAP_FLOOR,
        wave,
    )
}

pub fn dropper_gap(wave: u32) -> u32 {
    gap(
        DROPPER_GAP_START,
        DROPPER_GAP_PER_WAVE,
        DROPPER_GAP_FLOOR,
        wave,
    )
}

pub fn crosser_gap(wave: u32) -> u32 {
    gap(
        CROSSER_GAP_START,
        CROSSER_GAP_PER_WAVE,
        CROSSER_GAP_FLOOR,
        wave,
    )
}

/// Points for a jumper shot `distance` px from the shooter.
pub fn jumper_points(distance: f32) -> u32 {
    if distance < JUMPER_NEAR[0] {
        JUMPER_POINTS[0]
    } else if distance < JUMPER_NEAR[1] {
        JUMPER_POINTS[1]
    } else {
        JUMPER_POINTS[2]
    }
}

/// Keep a shooter's top-left corner inside the patch.
pub fn clamp_to_zone((x, y): (f32, f32)) -> (f32, f32) {
    (
        x.clamp(0.0, WIDTH - SHOOTER_W),
        y.clamp(ZONE_TOP, HEIGHT - SHOOTER_H),
    )
}

/// Where a finger dragging the shooter takes it: the shooter where it was
/// when the finger went down (`anchor`) moved as far as the finger has
/// moved since (`start` to `pos`, field pixels), kept in the patch. The
/// shooter never jumps to the finger.
pub fn drag_target(anchor: (f32, f32), start: (i32, i32), pos: (i32, i32)) -> (f32, f32) {
    clamp_to_zone((
        anchor.0 + (pos.0 - start.0) as f32,
        anchor.1 + (pos.1 - start.1) as f32,
    ))
}

/// The anchor moved along so the finger's offset holds from the edge the
/// shooter is pressed against: turning the finger back moves the shooter
/// at once, not after undoing the motion past the edge.
pub fn drag_rebase(anchor: (f32, f32), start: (i32, i32), pos: (i32, i32)) -> (f32, f32) {
    let free = (
        anchor.0 + (pos.0 - start.0) as f32,
        anchor.1 + (pos.1 - start.1) as f32,
    );
    let kept = clamp_to_zone(free);
    (anchor.0 + kept.0 - free.0, anchor.1 + kept.1 - free.1)
}

/// The jumper, by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jumper {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// The last cell its middle was over (it eats on entering a cell).
    pub cell: Cell,
}

impl Jumper {
    pub fn rect(&self) -> FRect {
        FRect::new(self.x, self.y, JUMPER_W, JUMPER_H)
    }
}

/// The dropper, by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dropper {
    pub x: f32,
    pub y: f32,
    /// The last row its middle was in (it plants on entering a row).
    pub row: i32,
}

impl Dropper {
    pub fn rect(&self) -> FRect {
        FRect::new(self.x, self.y, DROPPER_W, DROPPER_H)
    }

    pub fn column(&self) -> i32 {
        ((self.x + DROPPER_W / 2.0) / CELL).floor() as i32
    }
}

/// The crosser, by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crosser {
    pub x: f32,
    pub row: i32,
    /// +1 going right, -1 left.
    pub dir: f32,
    /// The last column its middle was over (it poisons on entering one).
    pub column: i32,
    /// Steps since it came.
    pub age: u32,
}

impl Crosser {
    pub fn rect(&self) -> FRect {
        let y = self.row as f32 * CELL + (CELL - CROSSER_H) / 2.0;
        FRect::new(self.x, y, CROSSER_W, CROSSER_H)
    }
}

/// What a burst shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopKind {
    Segment,
    /// A creature shot: its points show.
    Creature(u32),
    Shooter,
}

/// A burst where something was hit, shown for `POP_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    /// The middle of what was hit.
    pub x: f32,
    pub y: f32,
    pub steps: u32,
    pub kind: PopKind,
}

/// Things to hear, drained by [`Field::take_sounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Shot,
    /// A mushroom took a hit and stands.
    MushroomHit,
    MushroomCleared,
    SegmentHit,
    /// A hit cut a crawler in two.
    Split,
    /// A jumper came, or bounced off the bottom.
    Jumper,
    Dropper,
    /// A crosser came, and every `CROSSER_SOUND_EVERY` steps while it
    /// crosses.
    Crosser,
    /// A crosser poisoned a mushroom.
    Poison,
    /// A creature was shot.
    CreatureHit,
    PlayerHit,
    /// One mushroom restored after a life lost.
    Restore,
    WaveClear,
    ExtraLife,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The shooter was hit; the field restores and comes in again.
    LifeLost,
    /// Every crawler is gone; the next wave comes in.
    WaveCleared,
    ExtraLife,
    /// The last shooter was hit.
    GameOver,
}

/// What is held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fire: bool,
    /// Where the mouse or a finger wants the shooter's top-left corner
    /// (used when no move key is held).
    pub target: Option<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct Field {
    rng: Rng,
    /// Waves cleared so far (the wave shown is `wave + 1`).
    pub wave: u32,
    pub score: u32,
    pub lives: u32,
    /// The score that brings the next life.
    pub next_extra: u32,
    pub mushrooms: Mushrooms,
    pub crawlers: Vec<Crawler>,
    /// A head has reached the bottom row this wave: heads trickle in.
    pub bottom_reached: bool,
    trickle_timer: u32,
    /// The shooter's top-left corner.
    pub shooter: (f32, f32),
    /// The shot in the air, by its top-left corner.
    pub shot: Option<(f32, f32)>,
    cooldown: u32,
    pub jumper: Option<Jumper>,
    pub dropper: Option<Dropper>,
    pub crosser: Option<Crosser>,
    jumper_timer: u32,
    dropper_timer: u32,
    crosser_timer: u32,
    /// Steps until the shooter comes back (0 while it is in play).
    pub respawn: u32,
    restore_timer: u32,
    pub pops: Vec<Pop>,
    sounds: Vec<Sound>,
}

impl Field {
    pub fn new(seed: u64) -> Self {
        let mut field = Self {
            rng: Rng::with_seed(seed),
            wave: 0,
            score: 0,
            lives: START_LIVES,
            next_extra: EXTRA_LIFE_EVERY,
            mushrooms: Mushrooms::default(),
            crawlers: Vec::new(),
            bottom_reached: false,
            trickle_timer: 0,
            shooter: SHOOTER_START,
            shot: None,
            cooldown: 0,
            jumper: None,
            dropper: None,
            crosser: None,
            jumper_timer: 0,
            dropper_timer: 0,
            crosser_timer: 0,
            respawn: 0,
            restore_timer: 0,
            pops: Vec::new(),
            sounds: Vec::new(),
        };
        field.seed_mushrooms();
        field.start_wave();
        field
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    pub fn shooter_rect(&self) -> FRect {
        FRect::new(self.shooter.0, self.shooter.1, SHOOTER_W, SHOOTER_H)
    }

    pub fn shot_rect(&self) -> Option<FRect> {
        self.shot.map(|(x, y)| FRect::new(x, y, SHOT_W, SHOT_H))
    }

    /// Segments left in every crawler.
    pub fn segments(&self) -> usize {
        self.crawlers.iter().map(|c| c.segments.len()).sum()
    }

    /// Scatter the first mushrooms, none in the top row or round the
    /// shooter's start.
    fn seed_mushrooms(&mut self) {
        let start = FRect::new(
            SHOOTER_START.0 - CELL,
            SHOOTER_START.1 - CELL,
            SHOOTER_W + 2.0 * CELL,
            SHOOTER_H + 2.0 * CELL,
        );
        let mut placed = 0;
        while placed < START_MUSHROOMS {
            let cell = (self.rng.i32(0..COLUMNS), self.rng.i32(1..ROWS - 1));
            if self.mushrooms.get(cell).is_none() && !FRect::cell(cell).overlaps(&start) {
                self.mushrooms.set(cell, Some(Mushroom::WHOLE));
                placed += 1;
            }
        }
    }

    /// Bring the wave's crawlers in at the top and reset the timers.
    fn start_wave(&mut self) {
        let heads = heads(self.wave) as usize;
        let mut lengths = vec![SEGMENTS - heads];
        lengths.extend(std::iter::repeat_n(1, heads));
        self.enter(&lengths);
    }

    /// Crawlers of these lengths come in on the top row: the first from
    /// one side (it swaps each wave), the rest one after another from the
    /// other.
    fn enter(&mut self, lengths: &[usize]) {
        let left = self.wave.is_multiple_of(2);
        self.crawlers = lengths
            .iter()
            .enumerate()
            .map(|(i, &len)| match i {
                0 => Crawler::entering(len, left, 0, 0),
                _ => Crawler::entering(len, !left, 2 + 4 * i as i32, 0),
            })
            .collect();
        self.bottom_reached = false;
        self.trickle_timer = trickle_gap(self.wave);
        self.jumper_timer = jumper_gap(self.wave);
        self.dropper_timer = dropper_gap(self.wave);
        self.crosser_timer = crosser_gap(self.wave);
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        for pop in &mut self.pops {
            pop.steps -= 1;
        }
        self.pops.retain(|p| p.steps > 0);
        if self.respawn > 0 {
            self.restore();
            return self.check_extra_life();
        }

        self.move_shooter(held);
        self.fire(held.fire);
        self.move_shot();
        self.move_crawlers();
        self.move_jumper();
        self.move_dropper();
        self.move_crosser();
        self.trickle();
        self.spawn_creatures();

        if self.shooter_hurt() {
            return self.lose_life();
        }
        if self.crawlers.is_empty() {
            self.wave += 1;
            self.sounds.push(Sound::WaveClear);
            self.start_wave();
            return Event::WaveCleared;
        }
        self.check_extra_life()
    }

    fn move_shooter(&mut self, held: Held) {
        let axis = |minus: bool, plus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let keys = (axis(held.left, held.right), axis(held.up, held.down));
        let (x, y) = self.shooter;
        let (dx, dy) = match held.target {
            Some((tx, ty)) if keys == (0.0, 0.0) => (
                (tx - x).clamp(-FOLLOW_SPEED, FOLLOW_SPEED),
                (ty - y).clamp(-FOLLOW_SPEED, FOLLOW_SPEED),
            ),
            _ => (keys.0 * SHOOTER_SPEED, keys.1 * SHOOTER_SPEED),
        };
        self.slide(dx, 0.0);
        self.slide(0.0, dy);
    }

    /// Move the shooter along one axis in small parts, stopping flush
    /// against a mushroom it is not already on.
    fn slide(&mut self, dx: f32, dy: f32) {
        let parts = (dx.abs().max(dy.abs()) / (MAX_SUBSTEP / 2.0)).ceil();
        for _ in 0..parts as u32 {
            let next = clamp_to_zone((self.shooter.0 + dx / parts, self.shooter.1 + dy / parts));
            let now = self.shooter_rect();
            let then = FRect::new(next.0, next.1, SHOOTER_W, SHOOTER_H);
            let blocking: Vec<FRect> = self
                .mushrooms
                .under(then)
                .map(FRect::cell)
                .filter(|cell| !cell.overlaps(&now))
                .collect();
            if blocking.is_empty() {
                self.shooter = next;
                continue;
            }
            // Up against the nearest blocking edge, never backwards.
            let (x, y) = self.shooter;
            self.shooter = match (dx.total_cmp(&0.0), dy.total_cmp(&0.0)) {
                (std::cmp::Ordering::Greater, _) => {
                    let edge = blocking.iter().map(|c| c.x).fold(f32::MAX, f32::min);
                    ((edge - SHOOTER_W).max(x), y)
                }
                (std::cmp::Ordering::Less, _) => {
                    let edge = blocking.iter().map(|c| c.x + c.w).fold(f32::MIN, f32::max);
                    (edge.min(x), y)
                }
                (_, std::cmp::Ordering::Greater) => {
                    let edge = blocking.iter().map(|c| c.y).fold(f32::MAX, f32::min);
                    (x, (edge - SHOOTER_H).max(y))
                }
                _ => {
                    let edge = blocking.iter().map(|c| c.bottom()).fold(f32::MIN, f32::max);
                    (x, edge.min(y))
                }
            };
            return;
        }
    }

    fn fire(&mut self, fire: bool) {
        if self.shot.is_some() {
            return;
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        if !fire || self.cooldown > 0 {
            return;
        }
        self.cooldown = FIRE_COOLDOWN;
        let rect = self.shooter_rect();
        self.shot = Some((rect.center().0 - SHOT_W / 2.0, rect.y - SHOT_H + 2.0));
        self.sounds.push(Sound::Shot);
    }

    /// Move the shot up in small substeps, stopping at the first thing it
    /// meets.
    fn move_shot(&mut self) {
        let Some((x, mut y)) = self.shot else {
            return;
        };
        let parts = (SHOT_SPEED / MAX_SUBSTEP).ceil();
        for part in 0..=parts as u32 {
            if part > 0 {
                y -= SHOT_SPEED / parts;
            }
            let rect = FRect::new(x, y, SHOT_W, SHOT_H);
            if rect.bottom() < 0.0 || self.shot_hits(rect) {
                self.shot = None;
                return;
            }
        }
        self.shot = Some((x, y));
    }

    /// Whatever a shot at `rect` meets takes the hit; true if it hit.
    fn shot_hits(&mut self, rect: FRect) -> bool {
        let near = self.shooter_rect().center();
        if let Some(jumper) = self.jumper.filter(|j| j.rect().overlaps(&rect)) {
            let (x, y) = jumper.rect().center();
            let points = jumper_points((x - near.0).hypot(y - near.1));
            self.jumper = None;
            self.creature_shot(jumper.rect(), points);
            return true;
        }
        if let Some(dropper) = self.dropper.filter(|d| d.rect().overlaps(&rect)) {
            self.dropper = None;
            self.creature_shot(dropper.rect(), DROPPER_POINTS);
            return true;
        }
        if let Some(crosser) = self.crosser.filter(|c| c.rect().overlaps(&rect)) {
            self.crosser = None;
            self.creature_shot(crosser.rect(), CROSSER_POINTS);
            return true;
        }
        let segment = self.crawlers.iter().enumerate().find_map(|(c, crawler)| {
            (0..crawler.segments.len())
                .find(|&s| crawler.segment_rect(s).overlaps(&rect))
                .map(|s| (c, s))
        });
        if let Some((c, s)) = segment {
            self.hit_segment(c, s);
            return true;
        }
        // The lowest mushroom it touches is the first it met.
        if let Some(cell) = self.mushrooms.under(rect).last() {
            self.hit_mushroom(cell);
            return true;
        }
        false
    }

    fn creature_shot(&mut self, rect: FRect, points: u32) {
        self.score += points;
        self.pop(rect, PopKind::Creature(points));
        self.sounds.push(Sound::CreatureHit);
    }

    /// A mushroom takes a hit: one stage of damage, or gone after the last.
    pub fn hit_mushroom(&mut self, cell: Cell) {
        let Some(mushroom) = self.mushrooms.get_mut(cell) else {
            return;
        };
        mushroom.hp -= 1;
        if mushroom.hp == 0 {
            self.mushrooms.set(cell, None);
            self.score += MUSHROOM_POINTS;
            self.sounds.push(Sound::MushroomCleared);
        } else {
            self.sounds.push(Sound::MushroomHit);
        }
    }

    /// Segment `s` of crawler `c` is shot: it becomes a mushroom on its
    /// cell, the part in front goes on, and the part behind becomes a
    /// crawler of its own, led by its first segment.
    pub fn hit_segment(&mut self, c: usize, s: usize) {
        let crawler = self.crawlers.remove(c);
        let hit = crawler.segments[s];
        self.score += if s == 0 { HEAD_POINTS } else { BODY_POINTS };
        self.pop(crawler.segment_rect(s), PopKind::Segment);
        self.sounds.push(Sound::SegmentHit);
        if self.mushrooms.get(hit.cell).is_none() {
            self.mushrooms.set(hit.cell, Some(Mushroom::WHOLE));
        }
        let front = &crawler.segments[..s];
        let rear = &crawler.segments[s + 1..];
        if !rear.is_empty() {
            // The new head carries on the way it was going.
            let way = |to: Cell, from: Cell| (to.0 - from.0).signum();
            let mut dir = way(hit.cell, rear[0].cell);
            if dir == 0 {
                dir = rear.get(1).map_or(0, |r| way(rear[0].cell, r.cell));
            }
            self.crawlers.push(Crawler {
                segments: rear.to_vec(),
                dir: if dir == 0 { crawler.dir } else { dir },
                vy: crawler.vy,
                diving: false,
                progress: crawler.progress,
            });
        }
        if !front.is_empty() {
            if !rear.is_empty() {
                self.sounds.push(Sound::Split);
            }
            self.crawlers.insert(
                c,
                Crawler {
                    segments: front.to_vec(),
                    ..crawler
                },
            );
        }
    }

    fn move_crawlers(&mut self) {
        let speed = speed(self.wave);
        for crawler in &mut self.crawlers {
            crawler.progress += speed;
            while crawler.progress >= 1.0 {
                crawler.progress -= 1.0;
                crawler.advance(&self.mushrooms);
                if crawler.head().1 >= ROWS - 1 {
                    self.bottom_reached = true;
                }
            }
        }
    }

    /// Once the bottom is reached, single heads come in at the top of the
    /// patch from either side now and then.
    fn trickle(&mut self) {
        if !self.bottom_reached {
            return;
        }
        self.trickle_timer = self.trickle_timer.saturating_sub(1);
        if self.trickle_timer > 0 {
            return;
        }
        self.trickle_timer = trickle_gap(self.wave);
        if self.crawlers.len() < CRAWLERS_MAX {
            let left = self.rng.bool();
            self.crawlers
                .push(Crawler::entering(1, left, 1, ZONE_TOP_ROW));
        }
    }

    /// Count down to each creature and bring it in when due and allowed.
    fn spawn_creatures(&mut self) {
        let wave = self.wave;
        if self.jumper.is_none() && countdown(&mut self.jumper_timer) {
            self.jumper_timer = jitter(&mut self.rng, jumper_gap(wave));
            self.spawn_jumper();
        }
        if self.dropper.is_none() && countdown(&mut self.dropper_timer) {
            self.dropper_timer = jitter(&mut self.rng, dropper_gap(wave));
            if wave >= DROPPER_FROM_WAVE && self.mushrooms.in_zone() < DROPPER_ZONE_MIN {
                self.spawn_dropper();
            }
        }
        if self.crosser.is_none() && countdown(&mut self.crosser_timer) {
            self.crosser_timer = jitter(&mut self.rng, crosser_gap(wave));
            if wave >= CROSSER_FROM_WAVE {
                self.spawn_crosser();
            }
        }
    }

    /// A jumper comes in from a random side somewhere in the patch.
    pub fn spawn_jumper(&mut self) {
        let left = self.rng.bool();
        let x = if left { -JUMPER_W } else { WIDTH };
        let y = ZONE_TOP + self.rng.f32() * (HEIGHT - ZONE_TOP - JUMPER_H);
        let vy = self.jump_speed() * if self.rng.bool() { 1.0 } else { -1.0 };
        self.jumper = Some(Jumper {
            x,
            y,
            vx: if left { JUMPER_VX } else { -JUMPER_VX },
            vy,
            cell: (-1, -1),
        });
        self.sounds.push(Sound::Jumper);
    }

    fn jump_speed(&mut self) -> f32 {
        JUMPER_VY_MIN + self.rng.f32() * (JUMPER_VY_MAX - JUMPER_VY_MIN)
    }

    /// A dropper starts above a random column.
    pub fn spawn_dropper(&mut self) {
        let column = self.rng.i32(0..COLUMNS);
        self.dropper = Some(Dropper {
            x: column as f32 * CELL + (CELL - DROPPER_W) / 2.0,
            y: -DROPPER_H,
            row: -1,
        });
        self.sounds.push(Sound::Dropper);
    }

    /// A crosser comes in on a random middle row from a random side.
    pub fn spawn_crosser(&mut self) {
        let left = self.rng.bool();
        self.crosser = Some(Crosser {
            x: if left { -CROSSER_W } else { WIDTH },
            row: self.rng.i32(CROSS_ROWS),
            dir: if left { 1.0 } else { -1.0 },
            column: -1,
            age: 0,
        });
        self.sounds.push(Sound::Crosser);
    }

    /// The jumper crosses, bouncing between the top and bottom of the
    /// patch, eating some of the mushrooms it passes.
    fn move_jumper(&mut self) {
        let Some(mut jumper) = self.jumper else {
            return;
        };
        jumper.x += jumper.vx;
        jumper.y += jumper.vy;
        if jumper.y < ZONE_TOP {
            jumper.y = ZONE_TOP;
            jumper.vy = self.jump_speed();
        } else if jumper.y > HEIGHT - JUMPER_H {
            jumper.y = HEIGHT - JUMPER_H;
            jumper.vy = -self.jump_speed();
            self.sounds.push(Sound::Jumper);
        }
        let (x, y) = jumper.rect().center();
        let cell = ((x / CELL).floor() as i32, (y / CELL).floor() as i32);
        if cell != jumper.cell {
            jumper.cell = cell;
            if self.mushrooms.get(cell).is_some() && self.rng.u32(0..EAT_ONE_IN) == 0 {
                self.mushrooms.set(cell, None);
            }
        }
        let gone =
            (jumper.vx > 0.0 && jumper.x > WIDTH) || (jumper.vx < 0.0 && jumper.x < -JUMPER_W);
        self.jumper = (!gone).then_some(jumper);
    }

    /// The dropper falls, planting a mushroom in some of the rows it
    /// enters (never on the shooter or the bottom row).
    fn move_dropper(&mut self) {
        let Some(mut dropper) = self.dropper else {
            return;
        };
        dropper.y += DROPPER_SPEED;
        let row = ((dropper.y + DROPPER_H / 2.0) / CELL).floor() as i32;
        if row != dropper.row {
            dropper.row = row;
            let cell = (dropper.column(), row);
            let free = in_field(cell)
                && row < ROWS - 1
                && self.mushrooms.get(cell).is_none()
                && !FRect::cell(cell).overlaps(&self.shooter_rect());
            if free && self.rng.u32(0..PLANT_ONE_IN) == 0 {
                self.mushrooms.set(cell, Some(Mushroom::WHOLE));
            }
        }
        self.dropper = (dropper.y < HEIGHT).then_some(dropper);
    }

    /// The crosser slides across, poisoning every mushroom it passes.
    fn move_crosser(&mut self) {
        let Some(mut crosser) = self.crosser else {
            return;
        };
        crosser.x += crosser.dir * CROSSER_SPEED;
        crosser.age += 1;
        if crosser.age.is_multiple_of(CROSSER_SOUND_EVERY) {
            self.sounds.push(Sound::Crosser);
        }
        let column = ((crosser.x + CROSSER_W / 2.0) / CELL).floor() as i32;
        if column != crosser.column {
            crosser.column = column;
            if let Some(mushroom) = self.mushrooms.get_mut((column, crosser.row))
                && !mushroom.poisoned
            {
                mushroom.poisoned = true;
                self.sounds.push(Sound::Poison);
            }
        }
        let gone = (crosser.dir > 0.0 && crosser.x > WIDTH)
            || (crosser.dir < 0.0 && crosser.x < -CROSSER_W);
        self.crosser = (!gone).then_some(crosser);
    }

    /// Does a segment, the jumper or the dropper touch the shooter?
    pub fn shooter_hurt(&self) -> bool {
        let shooter = self.shooter_rect();
        let touches = |rect: FRect| rect.inset(HURT_INSET).overlaps(&shooter);
        self.crawlers
            .iter()
            .any(|c| (0..c.segments.len()).any(|s| touches(c.segment_rect(s))))
            || self.jumper.is_some_and(|j| touches(j.rect()))
            || self.dropper.is_some_and(|d| touches(d.rect()))
    }

    fn lose_life(&mut self) -> Event {
        self.lives = self.lives.saturating_sub(1);
        self.pop(self.shooter_rect(), PopKind::Shooter);
        self.sounds.push(Sound::PlayerHit);
        self.shot = None;
        self.jumper = None;
        self.dropper = None;
        self.crosser = None;
        if self.lives == 0 {
            return Event::GameOver;
        }
        self.respawn = RESPAWN_STEPS;
        self.restore_timer = 0;
        Event::LifeLost
    }

    /// While the shooter is away: restore one spoiled mushroom every
    /// `RESTORE_EVERY` steps for a bonus, then bring the shooter back and
    /// the crawlers in again from the top at the lengths they had.
    fn restore(&mut self) {
        self.restore_timer += 1;
        if self.restore_timer >= RESTORE_EVERY {
            self.restore_timer = 0;
            let spoiled = self.mushrooms.iter().find(|(_, m)| m.spoiled());
            if let Some((cell, _)) = spoiled {
                self.mushrooms.set(cell, Some(Mushroom::WHOLE));
                self.score += RESTORE_POINTS;
                self.sounds.push(Sound::Restore);
            }
        }
        self.respawn -= 1;
        if self.respawn == 0 && self.mushrooms.iter().any(|(_, m)| m.spoiled()) {
            self.respawn = 1;
        }
        if self.respawn == 0 {
            let lengths: Vec<usize> = self.crawlers.iter().map(|c| c.segments.len()).collect();
            self.enter(&lengths);
            self.shooter = SHOOTER_START;
            self.cooldown = 0;
        }
    }

    fn check_extra_life(&mut self) -> Event {
        if self.score < self.next_extra {
            return Event::Nothing;
        }
        self.next_extra += EXTRA_LIFE_EVERY;
        self.lives = (self.lives + 1).min(LIVES_MAX);
        self.sounds.push(Sound::ExtraLife);
        Event::ExtraLife
    }

    fn pop(&mut self, rect: FRect, kind: PopKind) {
        let (x, y) = rect.center();
        self.pops.push(Pop {
            x,
            y,
            steps: POP_STEPS,
            kind,
        });
    }
}

/// Count a timer down; true when it runs out.
fn countdown(timer: &mut u32) -> bool {
    *timer = timer.saturating_sub(1);
    *timer == 0
}

/// A gap plus up to half again at random.
fn jitter(rng: &mut Rng, gap: u32) -> u32 {
    gap + rng.u32(0..=gap / 2)
}

#[cfg(test)]
mod tests;
