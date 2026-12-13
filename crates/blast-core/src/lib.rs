//! Blast rules: miners walk a quarry grid of fixed pillars and crumbly
//! blocks and drop lantern-bombs that burst in a cross of flames.
//!
//! The grid is [`COLS`] x [`ROWS`] cells of [`TILE`] pixels with a wall
//! round the edge and a pillar on every cell whose coordinates are both
//! even. Positions are whole numbers of [`SUB`] units per pixel, so every
//! step is exact and a seed replays the same game. [`Blast::step`] is one
//! 1/60 s step; speeds are units per step.
//!
//! Two modes ([`Mode`]): alone, levels of enemies with an exit hidden under
//! a block that opens once every enemy is gone; or two miners in versus,
//! last one standing wins the round and the arena shrinks late in a round.

pub type Cell = (i32, i32);
/// A point in position units ([`SUB`] per pixel), y down.
pub type Pos = (i32, i32);

/// Columns and rows of the grid, the walls round the edge included.
pub const COLS: i32 = 15;
pub const ROWS: i32 = 13;
/// Pixels per cell.
pub const TILE: i32 = 16;
/// Position units per pixel.
pub const SUB: i32 = 16;
/// Position units per cell.
pub const CELL: i32 = TILE * SUB;
/// The grid in pixels.
pub const WIDTH: i32 = COLS * TILE;
pub const HEIGHT: i32 = ROWS * TILE;

/// A miner's walk, units per step: a cell in 16 steps.
pub const WALK_SPEED: i32 = 16;
/// Each speed pickup adds this much...
pub const SPEED_STEP: i32 = 4;
/// ...up to this many times (28 units, a cell in about 9 steps).
pub const MAX_SPEED_UPS: u32 = 3;
/// Bombs a miner may have down at once, at the start and at most.
pub const START_BOMBS: u32 = 1;
pub const MAX_BOMBS: u32 = 6;
/// Cells a flame arm reaches, at the start and at most.
pub const START_RANGE: i32 = 2;
pub const MAX_RANGE: i32 = 7;
/// Corner assist: a walker this close to the centre of the next lane
/// over is eased into it when its own lane is blocked ahead.
pub const ASSIST: i32 = 10 * SUB;
/// Half the side of a miner's or enemy's body box for flames (10 px).
pub const BODY: i32 = 5 * SUB;
/// An enemy catches a miner when their centres are closer than this on
/// both axes.
pub const TOUCH: i32 = 11 * SUB;

/// Steps from dropping a bomb to its burst (2.5 s).
pub const FUSE_STEPS: u32 = 150;
/// The fuse fizzes (a sound) when this many steps are left.
pub const HISS_STEPS: u32 = 45;
/// Steps flames burn.
pub const FLAME_STEPS: u32 = 30;
/// Steps a burst block crumbles before what it hid shows.
pub const CRUMBLE_STEPS: u32 = 30;
/// Steps a caught miner takes to fall.
pub const DYING_STEPS: u32 = 60;
/// Steps a defeated enemy takes to vanish.
pub const ENEMY_DYING_STEPS: u32 = 30;
/// Steps a respawned miner cannot be caught (it blinks).
pub const SAFE_STEPS: u32 = 120;

/// Lives at the start of a game alone.
pub const START_LIVES: u32 = 3;
/// Time for a level alone (200 s), and the hurry warning (30 s left).
pub const LEVEL_STEPS: u32 = 200 * 60;
pub const HURRY_STEPS: u32 = 30 * 60;
/// Steps the level-clear banner shows before the next level.
pub const CLEAR_STEPS: u32 = 150;
/// A bat sees a miner in a clear line up to this many cells away.
pub const BAT_SIGHT: i32 = 6;
/// Enemies start at least this many cells (Manhattan) from the miner.
pub const ENEMY_DISTANCE: i32 = 6;

/// Points alone.
pub const BLOCK_POINTS: u32 = 10;
pub const PICKUP_POINTS: u32 = 50;
/// Points per whole second left on the clock at the exit.
pub const TIME_POINTS: u32 = 10;

/// Time for a versus round (120 s).
pub const ROUND_STEPS: u32 = 120 * 60;
/// The squeeze starts with this much time left (60 s)...
pub const SQUEEZE_STEPS: u32 = 60 * 60;
/// ...and drops a stone every this many steps...
pub const SQUEEZE_EVERY: u32 = 30;
/// ...on this many rings of cells from the outside in.
pub const SQUEEZE_RINGS: i32 = 2;
/// After the first miner is caught the round waits this long (more than
/// a flame lasts) before naming the winner, so both caught in the same
/// flames is a draw.
pub const SETTLE_STEPS: u32 = 45;
/// Steps the round result shows before the next round.
pub const ROUND_OVER_STEPS: u32 = 150;
/// Round wins that take the match.
pub const WINS_NEEDED: u32 = 3;

/// Block density and hidden pickups (bombs, ranges, speeds) in versus.
pub const VERSUS_DENSITY: f32 = 0.6;
pub const VERSUS_POWERS: [u32; 3] = [5, 5, 3];
/// Hidden pickups on each level alone.
pub const SOLO_POWERS: [u32; 3] = [2, 2, 1];

/// A thumb this many pixels from where it landed walks...
pub const STICK_DEAD: i32 = 6;
/// ...and a thumbstick is drawn this big.
pub const STICK_RADIUS: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// One cell this way as (columns, rows down).
    pub fn delta(self) -> Cell {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn horizontal(self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

/// `cell` moved one cell `dir`.
pub fn next(cell: Cell, dir: Dir) -> Cell {
    let (dx, dy) = dir.delta();
    (cell.0 + dx, cell.1 + dy)
}

/// The centre of `cell` in position units.
pub fn centre(cell: Cell) -> Pos {
    (cell.0 * CELL + CELL / 2, cell.1 * CELL + CELL / 2)
}

/// The cell holding `pos`.
pub fn cell_of(pos: Pos) -> Cell {
    (pos.0.div_euclid(CELL), pos.1.div_euclid(CELL))
}

/// The ways a thumb that landed at `start` and is now `at` (pixels)
/// pushes a 4-way stick: the main way once past [`STICK_DEAD`], and the
/// other axis too when it is pushed at least half as far (a diagonal,
/// tried when the main way is blocked).
pub fn stick(start: (i32, i32), at: (i32, i32)) -> (Option<Dir>, Option<Dir>) {
    let (dx, dy) = (at.0 - start.0, at.1 - start.1);
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax.max(ay) < STICK_DEAD {
        return (None, None);
    }
    let across = if dx > 0 { Dir::Right } else { Dir::Left };
    let down = if dy > 0 { Dir::Down } else { Dir::Up };
    if ax > ay {
        (Some(across), (2 * ay >= ax).then_some(down))
    } else {
        (Some(down), (2 * ax >= ay).then_some(across))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The wall round the edge.
    Wall,
    Pillar,
    /// Crumbly sandstone: a flame breaks it.
    Block,
    Floor,
    /// A stone dropped by the versus squeeze.
    Stone,
}

impl Tile {
    /// Stops flames and every walker.
    pub fn solid(self) -> bool {
        matches!(self, Tile::Wall | Tile::Pillar | Tile::Stone)
    }
}

/// The fixed tile of `cell` before blocks: wall round the edge, pillars on
/// even cells, floor elsewhere.
pub fn fixed_tile((x, y): Cell) -> Tile {
    if x <= 0 || y <= 0 || x >= COLS - 1 || y >= ROWS - 1 {
        Tile::Wall
    } else if x % 2 == 0 && y % 2 == 0 {
        Tile::Pillar
    } else {
        Tile::Floor
    }
}

/// The four spawn corners: player 1 top-left, player 2 bottom-right, then
/// the other two.
pub const SPAWNS: [Cell; 4] = [(1, 1), (COLS - 2, ROWS - 2), (COLS - 2, 1), (1, ROWS - 2)];

/// A spawn corner and the cells beside it along each wall: the L that
/// is always kept free.
pub fn spawn_cells(corner: Cell) -> [Cell; 3] {
    let sx = if corner.0 == 1 { 1 } else { -1 };
    let sy = if corner.1 == 1 { 1 } else { -1 };
    [corner, (corner.0 + sx, corner.1), (corner.0, corner.1 + sy)]
}

/// The grid of tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    tiles: Vec<Tile>,
}

impl Board {
    /// Walls and pillars only.
    pub fn empty() -> Self {
        Self {
            tiles: cells().map(fixed_tile).collect(),
        }
    }

    /// Walls, pillars and blocks on a share `density` of the other cells,
    /// never in a spawn corner's L.
    pub fn generate(rng: &mut fastrand::Rng, density: f32) -> Self {
        let mut board = Self::empty();
        let spared: Vec<Cell> = SPAWNS.iter().flat_map(|&c| spawn_cells(c)).collect();
        for cell in cells() {
            if board.tile(cell) == Tile::Floor && !spared.contains(&cell) && rng.f32() < density {
                board.set(cell, Tile::Block);
            }
        }
        board
    }

    pub fn tile(&self, (x, y): Cell) -> Tile {
        if x < 0 || y < 0 || x >= COLS || y >= ROWS {
            return Tile::Wall;
        }
        self.tiles[(y * COLS + x) as usize]
    }

    pub fn set(&mut self, (x, y): Cell, tile: Tile) {
        if (0..COLS).contains(&x) && (0..ROWS).contains(&y) {
            self.tiles[(y * COLS + x) as usize] = tile;
        }
    }
}

/// Every cell, row by row.
pub fn cells() -> impl Iterator<Item = Cell> {
    (0..ROWS).flat_map(|y| (0..COLS).map(move |x| (x, y)))
}

/// The cells the squeeze fills, in order: a clockwise spiral from the
/// top-left over the outer [`SQUEEZE_RINGS`] rings, pillars left out.
pub fn squeeze_order() -> Vec<Cell> {
    let mut order = Vec::new();
    for ring in 0..SQUEEZE_RINGS {
        let (left, top) = (1 + ring, 1 + ring);
        let (right, bottom) = (COLS - 2 - ring, ROWS - 2 - ring);
        let mut path = Vec::new();
        path.extend((left..=right).map(|x| (x, top)));
        path.extend((top + 1..=bottom).map(|y| (right, y)));
        path.extend((left..right).rev().map(|x| (x, bottom)));
        path.extend((top + 1..bottom).rev().map(|y| (left, y)));
        order.extend(path.into_iter().filter(|&c| fixed_tile(c) == Tile::Floor));
    }
    order
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Solo,
    Versus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// One more bomb down at once.
    Bomb,
    /// Longer flames.
    Range,
    /// A faster walk.
    Speed,
}

impl Power {
    pub const ALL: [Power; 3] = [Power::Bomb, Power::Range, Power::Speed];
}

/// What a block hides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hidden {
    Exit,
    Power(Power),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pickup {
    pub cell: Cell,
    pub power: Power,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bomb {
    pub cell: Cell,
    /// The miner who dropped it.
    pub owner: usize,
    /// Steps until it bursts.
    pub fuse: u32,
    pub range: i32,
}

/// Which piece of a cross a flame cell is, for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The bomb's cell, or where arms cross.
    Centre,
    /// The middle of an arm, across (true) or up and down.
    Arm(bool),
    /// The tip of an arm going this way.
    End(Dir),
}

impl Part {
    /// Two flames on one cell: the same axis stays an arm, else a cross.
    fn merge(self, other: Part) -> Part {
        let axis = |part: Part| match part {
            Part::Centre => None,
            Part::Arm(across) => Some(across),
            Part::End(dir) => Some(dir.horizontal()),
        };
        match (axis(self), axis(other)) {
            _ if self == other => self,
            (Some(a), Some(b)) if a == b => Part::Arm(a),
            _ => Part::Centre,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flame {
    pub cell: Cell,
    pub part: Part,
    /// Steps since it lit.
    pub age: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    Alive,
    /// Caught, falling for [`DYING_STEPS`]; the steps so far.
    Dying(u32),
    /// Out of the round (versus) or the game.
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub pos: Pos,
    pub facing: Dir,
    /// It moved this step.
    pub moving: bool,
    /// Units walked, for the step animation.
    pub walked: u32,
    /// Bombs it may have down at once.
    pub capacity: u32,
    pub range: i32,
    pub speed_ups: u32,
    /// The bomb it just dropped and may still walk on.
    pub pass: Option<Cell>,
    pub life: Life,
    /// Steps it cannot be caught.
    pub safe: u32,
}

impl Player {
    pub fn new(cell: Cell) -> Self {
        Self {
            pos: centre(cell),
            facing: Dir::Down,
            moving: false,
            walked: 0,
            capacity: START_BOMBS,
            range: START_RANGE,
            speed_ups: 0,
            pass: None,
            life: Life::Alive,
            safe: 0,
        }
    }

    pub fn alive(&self) -> bool {
        self.life == Life::Alive
    }

    pub fn cell(&self) -> Cell {
        cell_of(self.pos)
    }

    /// Units per step.
    pub fn speed(&self) -> i32 {
        WALK_SPEED + SPEED_STEP * self.speed_ups as i32
    }

    /// Take a pickup, within the caps.
    pub fn power_up(&mut self, power: Power) {
        match power {
            Power::Bomb => self.capacity = (self.capacity + 1).min(MAX_BOMBS),
            Power::Range => self.range = (self.range + 1).min(MAX_RANGE),
            Power::Speed => self.speed_ups = (self.speed_ups + 1).min(MAX_SPEED_UPS),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Slow, wanders at random.
    Slime,
    /// Chases a miner it sees in a clear line.
    Bat,
    /// Drifts through blocks.
    Wisp,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Slime, Kind::Bat, Kind::Wisp];

    /// Units per step.
    pub fn speed(self) -> i32 {
        match self {
            Kind::Slime => 8,
            Kind::Bat => 12,
            Kind::Wisp => 6,
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Kind::Slime => 100,
            Kind::Bat => 200,
            Kind::Wisp => 400,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub kind: Kind,
    pub pos: Pos,
    pub dir: Dir,
    /// The cell it is walking to (its own cell when standing).
    pub to: Cell,
    /// Steps since it was defeated.
    pub dying: Option<u32>,
    pub age: u32,
}

impl Enemy {
    pub fn new(kind: Kind, cell: Cell, dir: Dir) -> Self {
        Self {
            kind,
            pos: centre(cell),
            dir,
            to: cell,
            dying: None,
            age: 0,
        }
    }

    pub fn alive(&self) -> bool {
        self.dying.is_none()
    }
}

/// Enemy counts (slimes, bats, wisps) on a level alone.
pub fn level_enemies(level: u32) -> [u32; 3] {
    let slimes = if level < 4 { 3 } else { 2 };
    let bats = level.saturating_sub(1).min(3);
    let wisps = level.saturating_sub(3).min(3);
    [slimes, bats, wisps]
}

/// Block density on a level alone.
pub fn level_density(level: u32) -> f32 {
    (0.45 + 0.03 * level.saturating_sub(1) as f32).min(0.65)
}

/// What one miner asks for in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// The way to walk...
    pub want: Option<Dir>,
    /// ...and another tried when that one does not move at all.
    pub also: Option<Dir>,
    /// Drop a bomb (pressed this step).
    pub bomb: bool,
}

/// Something worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Drop,
    /// A fuse near its end fizzes.
    Fuse,
    Boom,
    /// A block crumbles.
    Break,
    Pickup,
    EnemyDown,
    PlayerDown,
    ExitOpen,
    LevelClear,
    RoundWin,
    Draw,
    MatchWin,
    /// The clock runs low (alone) or the squeeze begins (versus).
    Hurry,
    /// A squeeze stone lands.
    Stone,
    GameOver,
}

/// The biggest thing a step did, for banners; later ones outrank earlier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Nothing,
    Hurry,
    ExitOpen,
    LifeLost,
    LevelClear,
    NextLevel,
    GameOver,
    Squeeze,
    NextRound,
    /// The round's winner, or none for a draw.
    RoundOver(Option<usize>),
    MatchOver(usize),
}

/// Where a game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Play,
    /// Alone: the exit was reached; the next level comes after `left`.
    Cleared {
        left: u32,
    },
    /// Versus: a miner was caught; the result comes after `left`.
    Settling {
        left: u32,
    },
    /// Versus: the result shows for `left` more steps.
    RoundOver {
        winner: Option<usize>,
        left: u32,
    },
    GameOver,
    MatchOver {
        winner: usize,
    },
}

/// A game of Blast.
#[derive(Debug, PartialEq, Eq)]
pub struct Blast {
    pub mode: Mode,
    pub board: Board,
    /// What the blocks hide.
    pub hidden: Vec<(Cell, Hidden)>,
    /// The exit, once its block is gone (alone).
    pub exit: Option<Cell>,
    /// Every enemy is gone: the exit works.
    pub exit_open: bool,
    pub players: Vec<Player>,
    pub enemies: Vec<Enemy>,
    pub bombs: Vec<Bomb>,
    pub flames: Vec<Flame>,
    /// Burst blocks and the steps since.
    pub crumbling: Vec<(Cell, u32)>,
    pub pickups: Vec<Pickup>,
    pub stage: Stage,
    /// The level alone, the round in versus (from 1).
    pub level: u32,
    pub time_left: u32,
    pub score: u32,
    /// The time bonus of the last level cleared.
    pub bonus: u32,
    pub lives: u32,
    /// Round wins per miner (versus).
    pub wins: [u32; 2],
    /// Squeeze stones dropped this round.
    pub stones: usize,
    /// Steps since the game began.
    pub steps: u64,
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
    event: Event,
}

impl Blast {
    /// A new game in `mode`, its first level or round laid out from `seed`.
    pub fn new(mode: Mode, seed: u64) -> Self {
        let mut blast = Self {
            mode,
            board: Board::empty(),
            hidden: Vec::new(),
            exit: None,
            exit_open: false,
            players: Vec::new(),
            enemies: Vec::new(),
            bombs: Vec::new(),
            flames: Vec::new(),
            crumbling: Vec::new(),
            pickups: Vec::new(),
            stage: Stage::Play,
            level: 1,
            time_left: 0,
            score: 0,
            bonus: 0,
            lives: START_LIVES,
            wins: [0; 2],
            stones: 0,
            steps: 0,
            rng: fastrand::Rng::with_seed(seed),
            sounds: Vec::new(),
            event: Event::Nothing,
        };
        blast.lay_out();
        blast
    }

    /// Lay out the level or round in `self.level`: blocks, hidden things,
    /// miners at their corners (keeping their pickups alone) and enemies.
    fn lay_out(&mut self) {
        let density = match self.mode {
            Mode::Solo => level_density(self.level),
            Mode::Versus => VERSUS_DENSITY,
        };
        self.board = Board::generate(&mut self.rng, density);
        let mut blocks: Vec<Cell> = cells()
            .filter(|&c| self.board.tile(c) == Tile::Block)
            .collect();
        self.rng.shuffle(&mut blocks);
        let mut hides = Vec::new();
        let powers = match self.mode {
            Mode::Solo => {
                hides.push(Hidden::Exit);
                SOLO_POWERS
            }
            Mode::Versus => VERSUS_POWERS,
        };
        for (power, count) in Power::ALL.into_iter().zip(powers) {
            hides.extend((0..count).map(|_| Hidden::Power(power)));
        }
        self.hidden = blocks.into_iter().zip(hides).collect();
        self.exit = None;
        self.exit_open = false;
        self.bombs.clear();
        self.flames.clear();
        self.crumbling.clear();
        self.pickups.clear();
        self.enemies.clear();
        self.stones = 0;
        self.stage = Stage::Play;
        match self.mode {
            Mode::Solo => {
                let kept = self.players.first().copied();
                let mut player = Player::new(SPAWNS[0]);
                if let Some(kept) = kept {
                    player.capacity = kept.capacity;
                    player.range = kept.range;
                    player.speed_ups = kept.speed_ups;
                }
                self.players = vec![player];
                self.time_left = LEVEL_STEPS;
                self.place_enemies();
            }
            Mode::Versus => {
                self.players = vec![Player::new(SPAWNS[0]), Player::new(SPAWNS[1])];
                self.time_left = ROUND_STEPS;
            }
        }
    }

    /// This level's enemies on free floor far from the miner.
    fn place_enemies(&mut self) {
        let start = SPAWNS[0];
        let mut free: Vec<Cell> = cells()
            .filter(|&c| self.board.tile(c) == Tile::Floor)
            .filter(|&(x, y)| (x - start.0).abs() + (y - start.1).abs() >= ENEMY_DISTANCE)
            .collect();
        self.rng.shuffle(&mut free);
        let counts = level_enemies(self.level);
        let kinds = Kind::ALL
            .into_iter()
            .zip(counts)
            .flat_map(|(kind, count)| (0..count).map(move |_| kind));
        for (kind, cell) in kinds.zip(free) {
            let dir = Dir::ALL[self.rng.usize(..4)];
            self.enemies.push(Enemy::new(kind, cell, dir));
        }
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Queue a sound once (several of one kind at once sound as one).
    fn sound(&mut self, sound: Sound) {
        if !self.sounds.contains(&sound) {
            self.sounds.push(sound);
        }
    }

    fn raise(&mut self, event: Event) {
        self.event = self.event.max(event);
    }

    pub fn bomb_at(&self, cell: Cell) -> Option<&Bomb> {
        self.bombs.iter().find(|bomb| bomb.cell == cell)
    }

    pub fn flame_at(&self, cell: Cell) -> bool {
        self.flames.iter().any(|flame| flame.cell == cell)
    }

    /// Enemies not yet defeated.
    pub fn enemies_left(&self) -> usize {
        self.enemies.iter().filter(|e| e.alive()).count()
    }

    /// The next squeeze stone's cell and the steps until it lands, once
    /// the squeeze has begun.
    pub fn next_stone(&self) -> Option<(Cell, u32)> {
        if self.mode != Mode::Versus || self.time_left > SQUEEZE_STEPS {
            return None;
        }
        let cell = *squeeze_order().get(self.stones)?;
        let since = SQUEEZE_STEPS - self.time_left;
        Some((cell, SQUEEZE_EVERY - since % SQUEEZE_EVERY))
    }

    /// A miner may walk into `cell`: no wall, pillar, stone, block or bomb
    /// (but the bomb it may still walk on).
    fn open_for_player(&self, pass: Option<Cell>, cell: Cell) -> bool {
        let tile = self.board.tile(cell);
        let bomb = self.bomb_at(cell).is_some() && pass != Some(cell);
        !tile.solid() && tile != Tile::Block && !bomb
    }

    /// An enemy may walk into `cell`: wisps pass blocks.
    fn open_for_enemy(&self, kind: Kind, cell: Cell) -> bool {
        let tile = self.board.tile(cell);
        let block = tile == Tile::Block && kind != Kind::Wisp;
        !tile.solid() && !block && self.bomb_at(cell).is_none()
    }

    /// One 1/60 s step with each miner's input (missing ones do nothing).
    pub fn step(&mut self, inputs: &[Input]) -> Event {
        self.event = Event::Nothing;
        self.steps += 1;
        match self.stage {
            Stage::Play | Stage::Settling { .. } => {}
            Stage::Cleared { left } => {
                self.age_flames();
                if left > 1 {
                    self.stage = Stage::Cleared { left: left - 1 };
                } else {
                    self.level += 1;
                    self.lay_out();
                    self.raise(Event::NextLevel);
                }
                return self.event;
            }
            Stage::RoundOver { winner, left } => {
                self.age_flames();
                self.age_players();
                if left > 1 {
                    self.stage = Stage::RoundOver {
                        winner,
                        left: left - 1,
                    };
                } else if let Some(w) = winner.filter(|&w| self.wins[w] >= WINS_NEEDED) {
                    self.stage = Stage::MatchOver { winner: w };
                    self.sound(Sound::MatchWin);
                    self.raise(Event::MatchOver(w));
                } else {
                    self.level += 1;
                    self.lay_out();
                    self.raise(Event::NextRound);
                }
                return self.event;
            }
            Stage::GameOver | Stage::MatchOver { .. } => return Event::Nothing,
        }
        self.tick_clock();
        for i in 0..self.players.len() {
            let input = inputs.get(i).copied().unwrap_or_default();
            self.step_player(i, input);
        }
        if matches!(self.stage, Stage::Cleared { .. } | Stage::GameOver) {
            return self.event;
        }
        for i in 0..self.enemies.len() {
            self.step_enemy(i);
        }
        self.enemies
            .retain(|e| e.dying.is_none_or(|t| t < ENEMY_DYING_STEPS));
        self.step_bombs();
        self.age_flames();
        self.squeeze();
        self.catch();
        self.settle();
        self.event
    }

    /// Count the clock down: the hurry and time up alone, the squeeze and a
    /// draw at time up in versus.
    fn tick_clock(&mut self) {
        let running = match self.mode {
            Mode::Solo => self.players[0].alive(),
            Mode::Versus => true,
        };
        if !running || self.time_left == 0 {
            return;
        }
        self.time_left -= 1;
        match (self.mode, self.time_left) {
            (Mode::Solo, HURRY_STEPS) => {
                self.sound(Sound::Hurry);
                self.raise(Event::Hurry);
            }
            (Mode::Solo, 0) => self.caught(0),
            (Mode::Versus, SQUEEZE_STEPS) => {
                self.sound(Sound::Hurry);
                self.raise(Event::Squeeze);
            }
            (Mode::Versus, 0) if self.stage == Stage::Play => self.end_round(),
            _ => {}
        }
    }

    /// Falling miners, safe time running out.
    fn age_players(&mut self) {
        for player in &mut self.players {
            player.safe = player.safe.saturating_sub(1);
            player.moving = false;
            if let Life::Dying(t) = player.life {
                player.life = if t + 1 >= DYING_STEPS {
                    Life::Out
                } else {
                    Life::Dying(t + 1)
                };
            }
        }
    }

    fn step_player(&mut self, i: usize, input: Input) {
        let mut player = self.players[i];
        player.safe = player.safe.saturating_sub(1);
        player.moving = false;
        match player.life {
            Life::Out => return,
            Life::Dying(t) if t + 1 < DYING_STEPS => {
                self.players[i].life = Life::Dying(t + 1);
                return;
            }
            Life::Dying(_) => {
                self.players[i] = player;
                self.fallen(i);
                return;
            }
            Life::Alive => {}
        }
        let cell = player.cell();
        let mine = self.bombs.iter().filter(|b| b.owner == i).count() as u32;
        let floor = self.board.tile(cell) == Tile::Floor;
        if input.bomb && floor && mine < player.capacity && self.bomb_at(cell).is_none() {
            self.bombs.push(Bomb {
                cell,
                owner: i,
                fuse: FUSE_STEPS,
                range: player.range,
            });
            player.pass = Some(cell);
            self.sound(Sound::Drop);
        }
        for dir in [input.want, input.also].into_iter().flatten() {
            let (pass, speed) = (player.pass, player.speed());
            let moved = walk(&mut player.pos, dir, speed, |c| {
                self.open_for_player(pass, c)
            });
            if moved > 0 {
                player.facing = dir;
                player.moving = true;
                player.walked += moved as u32;
                break;
            }
        }
        if input.want.is_some() && !player.moving {
            player.facing = input.want.unwrap_or(player.facing);
        }
        if let Some(pass) = player.pass {
            let (px, py) = centre(pass);
            let overlaps = (player.pos.0 - px).abs() < CELL && (player.pos.1 - py).abs() < CELL;
            if !overlaps || self.bomb_at(pass).is_none() {
                player.pass = None;
            }
        }
        self.players[i] = player;
        let cell = player.cell();
        if let Some(k) = self.pickups.iter().position(|p| p.cell == cell) {
            let pickup = self.pickups.remove(k);
            self.players[i].power_up(pickup.power);
            if self.mode == Mode::Solo {
                self.score += PICKUP_POINTS;
            }
            self.sound(Sound::Pickup);
        }
        if self.mode == Mode::Solo && self.exit_open && self.exit == Some(cell) {
            self.bonus = TIME_POINTS * (self.time_left / 60);
            self.score += self.bonus;
            self.stage = Stage::Cleared { left: CLEAR_STEPS };
            self.sound(Sound::LevelClear);
            self.raise(Event::LevelClear);
        }
    }

    /// A caught miner has finished falling: alone, the next life or the
    /// end; in versus it is out of the round.
    fn fallen(&mut self, i: usize) {
        if self.mode == Mode::Versus {
            self.players[i].life = Life::Out;
            return;
        }
        if self.lives == 0 {
            self.players[i].life = Life::Out;
            self.stage = Stage::GameOver;
            self.sound(Sound::GameOver);
            self.raise(Event::GameOver);
            return;
        }
        let kept = self.players[i];
        let mut player = Player::new(SPAWNS[0]);
        player.capacity = kept.capacity;
        player.range = kept.range;
        player.speed_ups = kept.speed_ups;
        player.safe = SAFE_STEPS;
        if self.bomb_at(SPAWNS[0]).is_some() {
            player.pass = Some(SPAWNS[0]);
        }
        self.players[i] = player;
        self.time_left = LEVEL_STEPS;
    }

    /// Miner `i` is caught (flames, an enemy, a stone or time up).
    fn caught(&mut self, i: usize) {
        if !self.players[i].alive() {
            return;
        }
        self.players[i].life = Life::Dying(0);
        self.sound(Sound::PlayerDown);
        match self.mode {
            Mode::Solo => {
                self.lives = self.lives.saturating_sub(1);
                self.raise(Event::LifeLost);
            }
            Mode::Versus => {
                if self.stage == Stage::Play {
                    self.stage = Stage::Settling { left: SETTLE_STEPS };
                }
            }
        }
    }

    fn step_enemy(&mut self, i: usize) {
        let mut enemy = self.enemies[i];
        enemy.age += 1;
        if let Some(t) = enemy.dying {
            enemy.dying = Some(t + 1);
            self.enemies[i] = enemy;
            return;
        }
        if enemy.pos == centre(enemy.to) {
            let Some(dir) = self.choose(&enemy) else {
                self.enemies[i] = enemy;
                return;
            };
            enemy.dir = dir;
            enemy.to = next(enemy.to, dir);
        } else if !self.open_for_enemy(enemy.kind, enemy.to) {
            // Something (a bomb) dropped ahead: turn back if it can.
            let back = next(enemy.to, enemy.dir.opposite());
            if !self.open_for_enemy(enemy.kind, back) {
                self.enemies[i] = enemy;
                return;
            }
            enemy.dir = enemy.dir.opposite();
            enemy.to = back;
        }
        let target = centre(enemy.to);
        let speed = enemy.kind.speed();
        enemy.pos.0 += (target.0 - enemy.pos.0).clamp(-speed, speed);
        enemy.pos.1 += (target.1 - enemy.pos.1).clamp(-speed, speed);
        self.enemies[i] = enemy;
    }

    /// An enemy at a cell centre picks its next way, or none to wait.
    fn choose(&mut self, enemy: &Enemy) -> Option<Dir> {
        let here = enemy.to;
        let open: Vec<Dir> = Dir::ALL
            .into_iter()
            .filter(|&d| self.open_for_enemy(enemy.kind, next(here, d)))
            .collect();
        if open.is_empty() {
            return None;
        }
        match enemy.kind {
            Kind::Bat => {
                if let Some(dir) = self.sighted(here).filter(|d| open.contains(d)) {
                    return Some(dir);
                }
            }
            Kind::Wisp => {
                if let Some(dir) = self.towards_miner(here).filter(|d| open.contains(d))
                    && self.rng.bool()
                {
                    return Some(dir);
                }
            }
            Kind::Slime => {}
        }
        if open.contains(&enemy.dir) && self.rng.u8(..4) != 0 {
            return Some(enemy.dir);
        }
        let ahead: Vec<Dir> = open
            .iter()
            .copied()
            .filter(|&d| d != enemy.dir.opposite())
            .collect();
        let choices = if ahead.is_empty() { &open } else { &ahead };
        Some(choices[self.rng.usize(..choices.len())])
    }

    /// The way to a living miner in a clear straight line from `from`
    /// (nothing solid, no block or bomb between), up to [`BAT_SIGHT`].
    pub fn sighted(&self, from: Cell) -> Option<Dir> {
        for player in self.players.iter().filter(|p| p.alive()) {
            let target = player.cell();
            for dir in Dir::ALL {
                let mut cell = from;
                for _ in 0..BAT_SIGHT {
                    cell = next(cell, dir);
                    if cell == target {
                        return Some(dir);
                    }
                    if !self.open_for_enemy(Kind::Bat, cell) {
                        break;
                    }
                }
            }
        }
        None
    }

    /// The way along the longer axis towards the nearest living miner.
    fn towards_miner(&self, from: Cell) -> Option<Dir> {
        let target = self
            .players
            .iter()
            .filter(|p| p.alive())
            .map(|p| p.cell())
            .min_by_key(|&(x, y)| (x - from.0).abs() + (y - from.1).abs())?;
        let (dx, dy) = (target.0 - from.0, target.1 - from.1);
        if dx == 0 && dy == 0 {
            None
        } else if dx.abs() >= dy.abs() {
            Some(if dx > 0 { Dir::Right } else { Dir::Left })
        } else {
            Some(if dy > 0 { Dir::Down } else { Dir::Up })
        }
    }

    /// Fuses burn; a bomb in flames or out of fuse bursts, setting off
    /// every bomb its flames reach in the same step.
    fn step_bombs(&mut self) {
        let mut hiss = false;
        for k in 0..self.bombs.len() {
            let bomb = &mut self.bombs[k];
            bomb.fuse = bomb.fuse.saturating_sub(1);
            hiss |= bomb.fuse == HISS_STEPS;
            let cell = bomb.cell;
            if self.flame_at(cell) {
                self.bombs[k].fuse = 0;
            }
        }
        if hiss {
            self.sound(Sound::Fuse);
        }
        while let Some(k) = self.bombs.iter().position(|b| b.fuse == 0) {
            let bomb = self.bombs.remove(k);
            self.explode(bomb);
        }
    }

    /// A bomb bursts: flames on its cell and along each way until a wall,
    /// pillar or stone (no flame), or a block, bomb or pickup (a flame on
    /// it, and it stops there).
    fn explode(&mut self, bomb: Bomb) {
        self.sound(Sound::Boom);
        self.light(bomb.cell, Part::Centre);
        for dir in Dir::ALL {
            let mut cell = bomb.cell;
            for reach in 1..=bomb.range {
                cell = next(cell, dir);
                let tile = self.board.tile(cell);
                if tile.solid() {
                    break;
                }
                if tile == Tile::Block {
                    self.light(cell, Part::End(dir));
                    self.crumble(cell);
                    break;
                }
                if let Some(k) = self.bombs.iter().position(|b| b.cell == cell) {
                    self.bombs[k].fuse = 0;
                    self.light(cell, Part::End(dir));
                    break;
                }
                if let Some(k) = self.pickups.iter().position(|p| p.cell == cell) {
                    self.pickups.remove(k);
                    self.light(cell, Part::End(dir));
                    break;
                }
                let part = if reach == bomb.range {
                    Part::End(dir)
                } else {
                    Part::Arm(dir.horizontal())
                };
                self.light(cell, part);
            }
        }
    }

    /// Light a flame on `cell`, crossing any already there.
    fn light(&mut self, cell: Cell, part: Part) {
        if let Some(flame) = self.flames.iter_mut().find(|f| f.cell == cell) {
            flame.part = flame.part.merge(part);
            flame.age = 0;
        } else {
            self.flames.push(Flame { cell, part, age: 0 });
        }
    }

    fn crumble(&mut self, cell: Cell) {
        if self.crumbling.iter().any(|&(c, _)| c == cell) {
            return;
        }
        self.crumbling.push((cell, 0));
        if self.mode == Mode::Solo {
            self.score += BLOCK_POINTS;
        }
        self.sound(Sound::Break);
    }

    /// Flames burn out; crumbled blocks become floor and show what they
    /// hid.
    fn age_flames(&mut self) {
        for flame in &mut self.flames {
            flame.age += 1;
        }
        self.flames.retain(|f| f.age < FLAME_STEPS);
        let mut done = Vec::new();
        for (cell, age) in &mut self.crumbling {
            *age += 1;
            if *age >= CRUMBLE_STEPS {
                done.push(*cell);
            }
        }
        self.crumbling.retain(|&(_, age)| age < CRUMBLE_STEPS);
        for cell in done {
            if self.board.tile(cell) == Tile::Block {
                self.board.set(cell, Tile::Floor);
            }
            let Some(k) = self.hidden.iter().position(|&(c, _)| c == cell) else {
                continue;
            };
            match self.hidden.remove(k).1 {
                Hidden::Exit => self.exit = Some(cell),
                Hidden::Power(power) => self.pickups.push(Pickup { cell, power }),
            }
        }
    }

    /// Versus, late in a round: the next stone lands on its cell, crushing
    /// whatever is there.
    fn squeeze(&mut self) {
        if self.mode != Mode::Versus || self.time_left >= SQUEEZE_STEPS {
            return;
        }
        if !(SQUEEZE_STEPS - self.time_left).is_multiple_of(SQUEEZE_EVERY) {
            return;
        }
        let Some(&cell) = squeeze_order().get(self.stones) else {
            return;
        };
        self.stones += 1;
        self.board.set(cell, Tile::Stone);
        self.bombs.retain(|b| b.cell != cell);
        self.pickups.retain(|p| p.cell != cell);
        self.crumbling.retain(|&(c, _)| c != cell);
        self.hidden.retain(|&(c, _)| c != cell);
        self.flames.retain(|f| f.cell != cell);
        self.sound(Sound::Stone);
        for i in 0..self.players.len() {
            if self.players[i].cell() == cell {
                self.caught(i);
            }
        }
    }

    /// Flames catch miners and defeat enemies; enemies catch miners.
    fn catch(&mut self) {
        let burning = |pos: Pos, flames: &[Flame]| {
            flames.iter().any(|f| {
                let (x, y) = (f.cell.0 * CELL, f.cell.1 * CELL);
                pos.0 + BODY > x
                    && pos.0 - BODY < x + CELL
                    && pos.1 + BODY > y
                    && pos.1 - BODY < y + CELL
            })
        };
        for i in 0..self.players.len() {
            let player = self.players[i];
            if player.alive() && player.safe == 0 && burning(player.pos, &self.flames) {
                self.caught(i);
            }
        }
        for k in 0..self.enemies.len() {
            let enemy = self.enemies[k];
            if enemy.alive() && burning(enemy.pos, &self.flames) {
                self.enemies[k].dying = Some(0);
                if self.mode == Mode::Solo {
                    self.score += enemy.kind.points();
                }
                self.sound(Sound::EnemyDown);
            }
        }
        for i in 0..self.players.len() {
            let player = self.players[i];
            let touched = self.enemies.iter().filter(|e| e.alive()).any(|e| {
                (e.pos.0 - player.pos.0).abs() < TOUCH && (e.pos.1 - player.pos.1).abs() < TOUCH
            });
            if player.alive() && player.safe == 0 && touched {
                self.caught(i);
            }
        }
    }

    /// The exit opens when the last enemy is gone (alone); a caught miner's
    /// round is decided after [`SETTLE_STEPS`] (versus).
    fn settle(&mut self) {
        match (self.mode, self.stage) {
            (Mode::Solo, Stage::Play) => {
                if !self.exit_open && self.enemies_left() == 0 {
                    self.exit_open = true;
                    self.sound(Sound::ExitOpen);
                    self.raise(Event::ExitOpen);
                }
            }
            (Mode::Versus, Stage::Settling { left }) => {
                if left > 1 {
                    self.stage = Stage::Settling { left: left - 1 };
                } else {
                    self.end_round();
                }
            }
            _ => {}
        }
    }

    /// The round ends: the one miner standing wins it, else a draw.
    fn end_round(&mut self) {
        let standing: Vec<usize> = (0..self.players.len())
            .filter(|&i| self.players[i].alive())
            .collect();
        let winner = match standing[..] {
            [only] => Some(only),
            _ => None,
        };
        if let Some(w) = winner {
            self.wins[w] += 1;
            self.sound(Sound::RoundWin);
        } else {
            self.sound(Sound::Draw);
        }
        self.stage = Stage::RoundOver {
            winner,
            left: ROUND_OVER_STEPS,
        };
        self.raise(Event::RoundOver(winner));
    }
}

/// Walk `pos` up to `speed` units `dir` on the grid, where `open` says
/// which cells may be entered. Off the lane's centre it first eases
/// sideways: towards its own lane, or (corner assist) the next lane over
/// when its own is blocked ahead, that one is open and its centre is
/// within [`ASSIST`]. Blocked ahead, it walks only to its cell's middle.
/// Returns the units moved.
pub fn walk(pos: &mut Pos, dir: Dir, speed: i32, open: impl Fn(Cell) -> bool) -> i32 {
    let (dx, dy) = dir.delta();
    let along = |p: Pos| if dx != 0 { p.0 } else { p.1 };
    let across = |p: Pos| if dx != 0 { p.1 } else { p.0 };
    // A cell from (lane, step along).
    let at = |lane: i32, along_cell: i32| {
        if dx != 0 {
            (along_cell, lane)
        } else {
            (lane, along_cell)
        }
    };
    let cell = cell_of(*pos);
    let (lane, here) = (across(cell), along(cell));
    let way = dx + dy;
    let mid = |lane: i32| lane * CELL + CELL / 2;
    let off = across(*pos) - mid(lane);
    let ahead_open = |lane: i32| open(at(lane, here + way));
    let side = off.signum();
    let target = if ahead_open(lane) {
        Some(lane)
    } else if side != 0
        && (mid(lane + side) - across(*pos)).abs() <= ASSIST
        && open(at(lane + side, here))
        && ahead_open(lane + side)
    {
        Some(lane + side)
    } else {
        None
    };
    let mut left = speed;
    let mut moved = 0;
    if let Some(target) = target {
        let gap = mid(target) - across(*pos);
        let shift = gap.clamp(-left, left);
        if dx != 0 {
            pos.1 += shift;
        } else {
            pos.0 += shift;
        }
        left -= shift.abs();
        moved += shift.abs();
        if across(*pos) != mid(target) {
            return moved;
        }
    } else if off != 0 {
        return 0;
    }
    let to_mid = (mid(here) - along(*pos)) * way;
    let step = if target.is_some() || to_mid < 0 {
        left
    } else {
        left.min(to_mid)
    };
    // Blocked ahead and already past the middle: stay.
    let step = if target.is_none() && to_mid <= 0 {
        0
    } else {
        step
    };
    if dx != 0 {
        pos.0 += dx * step;
    } else {
        pos.1 += dy * step;
    }
    moved + step
}

mod bot;
pub use bot::autopilot;

#[cfg(test)]
mod tests;
