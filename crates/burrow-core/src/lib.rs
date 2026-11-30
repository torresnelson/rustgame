//! Burrow rules: a mole in a miner's helmet digs through a grid of
//! layered soil, collects crystals and drops boulders on the beetles that
//! come for it out of a den.
//!
//! The field is [`COLS`] x [`ROWS`] cells of [`CELL`] pixels. Each cell is
//! dirt or tunnel and may hold a crystal or a gold pile. Everything moves
//! from cell to cell smoothly (a [`Mover`]); [`World::step`] advances one
//! 1/60 s step, so every speed is in steps per cell (or pixels per step).
//!
//! - The player digs any dirt it moves into (slower than walking), turns
//!   back at once, and can push a boulder sideways into an empty tunnel.
//! - Boulders rest on dirt, another boulder, gold or the bottom edge, or
//!   on the player standing under them. With nothing under them they
//!   wobble for [`WOBBLE_STEPS`], then fall until they land; whatever they
//!   fall on dies, and one that fell more than a cell breaks into gold.
//! - Enemies come out of the den at intervals: walkers follow open
//!   tunnels toward the player (breadth-first search), and after a while
//!   some turn digger and tunnel straight at it for [`DIGGER_STEPS`].
//! - A charged shot travels along open tunnel and kills the first enemy.
//! - A level clears when its crystals are gone or all its enemies are
//!   defeated; levels come from a seed (see [`level`]).
//!
//! The touch mapping (a 4-way thumbstick and a fire area) is in
//! [`thumbs`].

pub mod level;
pub mod thumbs;

use level::{Rules, generate, index, inside, rules};
use std::collections::VecDeque;

/// Field width in cells.
pub const COLS: i32 = 24;
/// Field height in cells.
pub const ROWS: i32 = 14;
/// A cell's side in pixels.
pub const CELL: i32 = 16;

/// Steps to walk across a tunnel cell (2 px a step).
pub const WALK_STEPS: u32 = 8;
/// Steps to dig across a dirt cell.
pub const DIG_STEPS: u32 = 12;
/// The dig sound plays at most once every this many steps.
pub const DIG_SOUND_GAP: u32 = 10;
/// A boulder with nothing under it wobbles this long before it falls
/// (stepping out from under it takes [`WALK_STEPS`]).
pub const WOBBLE_STEPS: u32 = 36;
/// Steps a falling boulder takes per cell (4 px a step).
pub const FALL_STEPS: u32 = 4;
/// Steps for the shot to recharge.
pub const CHARGE_STEPS: u32 = 150;
/// How fast the shot flies, px per step.
pub const SHOT_SPEED: i32 = 4;
/// An enemy this close to the player (px between centres on both axes)
/// touches it; a shot this close hits.
pub const CONTACT: i32 = 10;
/// A falling boulder this close (px between centres on both axes) crushes.
pub const CRUSH: i32 = 12;
/// Steps a digger digs before it walks again.
pub const DIGGER_STEPS: u32 = 240;
/// A walker that may not dig yet (too many diggers) tries again this soon.
pub const DIG_RETRY: u32 = 60;
/// A walker with nowhere to go turns digger at most this soon.
pub const STUCK_DIG: u32 = 30;
/// A walker that cannot reach the player by tunnel turns digger at most
/// this soon (diggers stay capped), so cut-off beetles do not dawdle.
pub const CUT_OFF_DIG: u32 = 180;
/// Steps before the first enemy of a level (or after a lost life).
pub const FIRST_SPAWN: u32 = 120;
/// The pause after a lost life.
pub const DEATH_STEPS: u32 = 90;
/// The pause after a cleared level, before the next.
pub const CLEAR_STEPS: u32 = 120;
/// Crystals no more than this many steps apart make a streak.
pub const STREAK_STEPS: u32 = 45;
/// Crystals in a streak.
pub const STREAK_LEN: u32 = 4;
/// Puffs (bursts and score labels) last this many steps.
pub const PUFF_STEPS: u32 = 30;

/// Lives at the start.
pub const LIVES: u32 = 3;
/// One more life every this many points.
pub const EXTRA_LIFE: u32 = 10_000;
pub const CRYSTAL_POINTS: u32 = 25;
pub const STREAK_BONUS: u32 = 200;
pub const GOLD_POINTS: u32 = 500;
pub const WALKER_POINTS: u32 = 200;
pub const DIGGER_POINTS: u32 = 300;
pub const CRUSH_POINTS: u32 = 500;

/// A cell as (column, row).
pub type Pos = (i32, i32);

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
    pub fn delta(self) -> Pos {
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

    pub fn across(self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

/// `pos` moved one cell `dir`.
pub fn next(pos: Pos, dir: Dir) -> Pos {
    let (dx, dy) = dir.delta();
    (pos.0 + dx, pos.1 + dy)
}

/// What is on a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Dirt (else tunnel).
    pub dirt: bool,
    pub crystal: bool,
    pub gold: bool,
}

/// Something moving from cell to cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mover {
    /// The cell it is on, or leaving.
    pub cell: Pos,
    /// The way it is going, if moving.
    pub dir: Option<Dir>,
    /// Steps into the move...
    pub progress: u32,
    /// ...out of this many.
    pub total: u32,
}

impl Mover {
    pub fn at(cell: Pos) -> Self {
        Self {
            cell,
            dir: None,
            progress: 0,
            total: 1,
        }
    }

    /// The cell it is going to (its own cell when still).
    pub fn target(&self) -> Pos {
        self.dir.map_or(self.cell, |dir| next(self.cell, dir))
    }

    /// The cell it is mostly in.
    pub fn near(&self) -> Pos {
        if self.dir.is_some() && self.progress * 2 >= self.total {
            self.target()
        } else {
            self.cell
        }
    }

    /// On `pos` or moving into it.
    pub fn occupies(&self, pos: Pos) -> bool {
        self.cell == pos || self.target() == pos
    }

    /// Its centre in field pixels.
    pub fn center(&self) -> (i32, i32) {
        let (dx, dy) = self.dir.map_or((0, 0), Dir::delta);
        let along = (self.progress * CELL as u32 / self.total.max(1)) as i32;
        (
            self.cell.0 * CELL + CELL / 2 + dx * along,
            self.cell.1 * CELL + CELL / 2 + dy * along,
        )
    }

    fn start(&mut self, dir: Dir, total: u32) {
        self.dir = Some(dir);
        self.progress = 0;
        self.total = total.max(1);
    }

    /// Turn round mid-move: the same spot, going back.
    fn reverse(&mut self) {
        if let Some(dir) = self.dir {
            self.cell = self.target();
            self.dir = Some(dir.opposite());
            self.progress = self.total - self.progress;
        }
    }

    /// One step along; true when it just reached its target.
    fn advance(&mut self) -> bool {
        if self.dir.is_none() {
            return false;
        }
        self.progress += 1;
        if self.progress >= self.total {
            self.cell = self.target();
            self.dir = None;
            self.progress = 0;
            return true;
        }
        false
    }
}

fn close(a: (i32, i32), b: (i32, i32), reach: i32) -> bool {
    (a.0 - b.0).abs() < reach && (a.1 - b.1).abs() < reach
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall {
    /// Held up by something.
    Resting,
    /// Nothing under it: falls when this reaches 0.
    Wobbling(u32),
    /// Falling; cells fallen so far.
    Falling(u32),
    /// Pushed sideways.
    Sliding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boulder {
    pub mover: Mover,
    pub fall: Fall,
}

/// What holds a boulder up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Support {
    Solid,
    Player,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub mover: Mover,
    /// Steps of digging left; 0 for a walker.
    pub digging: u32,
    /// Steps until a walker may turn digger.
    pub until_dig: u32,
    /// Steps since it came out (for animation).
    pub age: u32,
}

impl Enemy {
    pub fn digger(&self) -> bool {
        self.digging > 0
    }
}

/// The player's shot in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    /// Centre in field pixels.
    pub pos: (i32, i32),
    pub dir: Dir,
    /// The cell it is in.
    pub cell: Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub mover: Mover,
    /// The way it last moved or tried to (the shot goes this way).
    pub facing: Dir,
    /// The last way across it faced (the sprite turns this way).
    pub side: Dir,
    /// Steps of charge; it can fire at [`CHARGE_STEPS`].
    pub charge: u32,
}

/// What a puff shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuffKind {
    Enemy,
    Player,
    /// A boulder broke into gold.
    Rubble,
    /// Points scored, no burst.
    Points,
}

/// A short effect on the field: a burst and the points scored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Puff {
    /// Centre in field pixels.
    pub center: (i32, i32),
    pub age: u32,
    pub kind: PuffKind,
    pub points: u32,
}

/// Something worth a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Dig,
    Crystal,
    Streak,
    Wobble,
    Fall,
    Land,
    Gold,
    Push,
    Shot,
    EnemyDown,
    Digger,
    PlayerDown,
    Clear,
    ExtraLife,
    GameOver,
}

/// The biggest thing that happened in a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    ExtraLife,
    /// A new level started.
    Level,
    Clear,
    /// The player lost a life.
    Died,
    GameOver,
}

/// What the player asks for in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub dir: Option<Dir>,
    pub fire: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Play,
    /// A life was lost; steps left before going on.
    Dying(u32),
    /// The level is clear; steps left before the next.
    Clear(u32),
    Over,
}

/// A game in progress.
#[derive(Clone, Debug)]
pub struct World {
    /// 1 is the first.
    pub level: u32,
    pub rules: Rules,
    /// Row by row, [`COLS`] a row.
    pub cells: Vec<Cell>,
    pub spawn: Pos,
    pub den: Pos,
    pub player: Player,
    pub boulders: Vec<Boulder>,
    pub enemies: Vec<Enemy>,
    pub shot: Option<Shot>,
    pub puffs: Vec<Puff>,
    pub score: u32,
    pub lives: u32,
    /// The score that gives the next life.
    pub next_life: u32,
    /// Enemies still to come out this level.
    pub to_come: u32,
    /// Enemies of this level defeated.
    pub defeated: u32,
    /// Steps until the next enemy may come out.
    pub spawn_timer: u32,
    pub state: State,
    /// Crystals in the current streak.
    pub streak: u32,
    /// Steps since the last crystal.
    pub since_crystal: u32,
    /// Steps until the dig sound may play again.
    dig_quiet: u32,
    seed: u64,
    rng: fastrand::Rng,
    sounds: Vec<Sound>,
}

impl World {
    /// A new game on level 1.
    pub fn new(seed: u64) -> Self {
        let mut world = Self {
            level: 1,
            rules: rules(1),
            cells: Vec::new(),
            spawn: (0, 0),
            den: (0, 0),
            player: Player {
                mover: Mover::at((0, 0)),
                facing: Dir::Right,
                side: Dir::Right,
                charge: CHARGE_STEPS,
            },
            boulders: Vec::new(),
            enemies: Vec::new(),
            shot: None,
            puffs: Vec::new(),
            score: 0,
            lives: LIVES,
            next_life: EXTRA_LIFE,
            to_come: 0,
            defeated: 0,
            spawn_timer: 0,
            state: State::Play,
            streak: 0,
            since_crystal: STREAK_STEPS,
            dig_quiet: 0,
            seed,
            rng: fastrand::Rng::with_seed(seed),
            sounds: Vec::new(),
        };
        world.start_level(1);
        world
    }

    /// Set up level `level` from the seed.
    pub fn start_level(&mut self, level: u32) {
        let map = generate(level, self.seed);
        self.level = level;
        self.rules = rules(level);
        self.cells = map.cells;
        self.spawn = map.spawn;
        self.den = map.den;
        self.boulders = map
            .boulders
            .into_iter()
            .map(|cell| Boulder {
                mover: Mover::at(cell),
                fall: Fall::Resting,
            })
            .collect();
        self.enemies.clear();
        self.shot = None;
        self.puffs.clear();
        self.to_come = self.rules.enemies;
        self.defeated = 0;
        self.spawn_timer = FIRST_SPAWN;
        self.streak = 0;
        self.since_crystal = STREAK_STEPS;
        self.state = State::Play;
        self.player.mover = Mover::at(self.spawn);
        self.player.charge = CHARGE_STEPS;
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// The cell at `pos`; outside the field there is none.
    pub fn cell(&self, pos: Pos) -> Option<Cell> {
        inside(pos).then(|| self.cells[index(pos)])
    }

    fn cell_mut(&mut self, pos: Pos) -> Option<&mut Cell> {
        if inside(pos) {
            Some(&mut self.cells[index(pos)])
        } else {
            None
        }
    }

    pub fn dirt(&self, pos: Pos) -> bool {
        self.cell(pos).is_some_and(|cell| cell.dirt)
    }

    /// Crystals left on the field.
    pub fn crystals_left(&self) -> usize {
        self.cells.iter().filter(|cell| cell.crystal).count()
    }

    /// The boulder on `pos` or moving into it.
    pub fn boulder_at(&self, pos: Pos) -> Option<usize> {
        self.boulders.iter().position(|b| b.mover.occupies(pos))
    }

    /// Inside, dug and with no boulder: where walkers and shots go.
    pub fn open(&self, pos: Pos) -> bool {
        self.cell(pos).is_some_and(|cell| !cell.dirt) && self.boulder_at(pos).is_none()
    }

    /// A boulder can be pushed into `pos`: open and empty.
    fn room_for_boulder(&self, pos: Pos) -> bool {
        self.open(pos)
            && self
                .cell(pos)
                .is_some_and(|cell| !cell.crystal && !cell.gold)
            && pos != self.den
            && !self.enemies.iter().any(|e| e.mover.occupies(pos))
    }

    /// A falling boulder carries on into `pos` (players and enemies there
    /// are crushed).
    fn can_fall(&self, pos: Pos) -> bool {
        self.cell(pos).is_some_and(|cell| !cell.dirt && !cell.gold)
            && self.boulder_at(pos).is_none()
    }

    fn support(&self, i: usize) -> Support {
        let below = next(self.boulders[i].mover.cell, Dir::Down);
        let held = match self.cell(below) {
            None => true,
            Some(cell) => cell.dirt || cell.gold,
        };
        let other = self
            .boulders
            .iter()
            .enumerate()
            .any(|(j, b)| j != i && b.mover.occupies(below));
        if held || other {
            Support::Solid
        } else if self.state == State::Play && self.player.mover.occupies(below) {
            Support::Player
        } else {
            Support::Nothing
        }
    }

    fn add_score(&mut self, points: u32) {
        self.score += points;
        while self.score >= self.next_life {
            self.next_life += EXTRA_LIFE;
            self.lives += 1;
            self.sounds.push(Sound::ExtraLife);
        }
    }

    fn puff(&mut self, center: (i32, i32), kind: PuffKind, points: u32) {
        self.puffs.push(Puff {
            center,
            age: 0,
            kind,
            points,
        });
    }

    /// One 1/60 s step.
    pub fn step(&mut self, input: Input) -> Event {
        for puff in &mut self.puffs {
            puff.age += 1;
        }
        self.puffs.retain(|puff| puff.age < PUFF_STEPS);
        match self.state {
            State::Over => Event::Nothing,
            State::Dying(left) => {
                self.update_boulders();
                self.crush();
                if left > 1 {
                    self.state = State::Dying(left - 1);
                    Event::Nothing
                } else if self.lives == 0 {
                    self.state = State::Over;
                    self.sounds.push(Sound::GameOver);
                    Event::GameOver
                } else {
                    self.respawn();
                    Event::Nothing
                }
            }
            State::Clear(left) => {
                if left > 1 {
                    self.state = State::Clear(left - 1);
                    Event::Nothing
                } else {
                    self.start_level(self.level + 1);
                    Event::Level
                }
            }
            State::Play => self.play(input),
        }
    }

    fn play(&mut self, input: Input) -> Event {
        let lives = self.lives;
        self.dig_quiet = self.dig_quiet.saturating_sub(1);
        self.since_crystal = self.since_crystal.saturating_add(1);
        self.player.charge = (self.player.charge + 1).min(CHARGE_STEPS);
        self.move_player(input.dir);
        if input.fire {
            self.fire();
        }
        self.update_boulders();
        self.spawn_enemies();
        self.update_enemies();
        self.update_shot();
        self.crush();
        let touched = self
            .enemies
            .iter()
            .any(|enemy| close(enemy.mover.center(), self.player.mover.center(), CONTACT));
        if touched {
            self.lose_life();
        }
        if self.state != State::Play {
            return Event::Died;
        }
        let all_defeated = self.to_come == 0 && self.enemies.is_empty();
        if self.crystals_left() == 0 || all_defeated {
            self.state = State::Clear(CLEAR_STEPS);
            self.shot = None;
            self.sounds.push(Sound::Clear);
            return Event::Clear;
        }
        if self.lives > lives {
            Event::ExtraLife
        } else {
            Event::Nothing
        }
    }

    /// Start, carry on, turn back or stop the player.
    fn move_player(&mut self, want: Option<Dir>) {
        if let Some(dir) = want {
            self.player.facing = dir;
            if dir.across() {
                self.player.side = dir;
            }
        }
        let mover = &mut self.player.mover;
        if let (Some(going), Some(dir)) = (mover.dir, want)
            && dir == going.opposite()
            && self.boulders.iter().all(|b| b.fall != Fall::Sliding)
        {
            mover.reverse();
        }
        self.player.mover.advance();
        if self.player.mover.dir.is_none()
            && let Some(dir) = want
        {
            self.try_move(dir);
        }
        self.collect(self.player.mover.near());
    }

    fn try_move(&mut self, dir: Dir) {
        let to = next(self.player.mover.cell, dir);
        let Some(cell) = self.cell(to) else {
            return;
        };
        if let Some(i) = self.boulder_at(to) {
            let boulder = self.boulders[i];
            let still = boulder.mover.dir.is_none()
                && matches!(boulder.fall, Fall::Resting | Fall::Wobbling(_));
            if dir.across() && still && self.room_for_boulder(next(to, dir)) {
                self.boulders[i].mover.start(dir, WALK_STEPS);
                self.boulders[i].fall = Fall::Sliding;
                self.player.mover.start(dir, WALK_STEPS);
                self.sounds.push(Sound::Push);
            }
            return;
        }
        let total = if cell.dirt {
            if let Some(cell) = self.cell_mut(to) {
                cell.dirt = false;
            }
            if self.dig_quiet == 0 {
                self.sounds.push(Sound::Dig);
                self.dig_quiet = DIG_SOUND_GAP;
            }
            DIG_STEPS
        } else {
            WALK_STEPS
        };
        self.player.mover.start(dir, total);
    }

    /// Pick up a crystal or gold on `pos`.
    fn collect(&mut self, pos: Pos) {
        let Some(cell) = self.cell(pos) else {
            return;
        };
        let center = (pos.0 * CELL + CELL / 2, pos.1 * CELL + CELL / 2);
        if cell.crystal {
            if let Some(cell) = self.cell_mut(pos) {
                cell.crystal = false;
            }
            self.streak = if self.since_crystal <= STREAK_STEPS {
                self.streak + 1
            } else {
                1
            };
            self.since_crystal = 0;
            let mut points = CRYSTAL_POINTS;
            if self.streak >= STREAK_LEN {
                self.streak = 0;
                points += STREAK_BONUS;
                self.sounds.push(Sound::Streak);
                self.puff(center, PuffKind::Points, points);
            } else {
                self.sounds.push(Sound::Crystal);
            }
            self.add_score(points);
        }
        if cell.gold {
            if let Some(cell) = self.cell_mut(pos) {
                cell.gold = false;
            }
            self.sounds.push(Sound::Gold);
            self.puff(center, PuffKind::Points, GOLD_POINTS);
            self.add_score(GOLD_POINTS);
        }
    }

    fn fire(&mut self) {
        if self.player.charge < CHARGE_STEPS || self.shot.is_some() {
            return;
        }
        self.player.charge = 0;
        self.shot = Some(Shot {
            pos: self.player.mover.center(),
            dir: self.player.facing,
            cell: self.player.mover.near(),
        });
        self.sounds.push(Sound::Shot);
        self.shot_hits();
    }

    /// Move the shot; it stops where the next cell is not open.
    fn update_shot(&mut self) {
        let Some(mut shot) = self.shot else {
            return;
        };
        let (dx, dy) = shot.dir.delta();
        shot.pos = (shot.pos.0 + dx * SHOT_SPEED, shot.pos.1 + dy * SHOT_SPEED);
        let cell = (shot.pos.0.div_euclid(CELL), shot.pos.1.div_euclid(CELL));
        if cell != shot.cell {
            if !self.open(cell) {
                self.shot = None;
                return;
            }
            shot.cell = cell;
        }
        self.shot = Some(shot);
        self.shot_hits();
    }

    /// The shot kills the first enemy it touches and stops.
    fn shot_hits(&mut self) {
        let Some(shot) = self.shot else {
            return;
        };
        let hit = self
            .enemies
            .iter()
            .position(|enemy| close(enemy.mover.center(), shot.pos, CONTACT));
        if let Some(i) = hit {
            let enemy = self.enemies.remove(i);
            let points = if enemy.digger() {
                DIGGER_POINTS
            } else {
                WALKER_POINTS
            };
            self.defeat(enemy, points);
            self.shot = None;
        }
    }

    fn defeat(&mut self, enemy: Enemy, points: u32) {
        self.defeated += 1;
        self.sounds.push(Sound::EnemyDown);
        self.puff(enemy.mover.center(), PuffKind::Enemy, points);
        self.add_score(points);
    }

    fn update_boulders(&mut self) {
        for i in 0..self.boulders.len() {
            self.update_boulder(i);
        }
        // Boulders that broke into gold leave the list last, so indexes
        // hold during the loop.
        self.boulders.retain(|b| b.fall != Fall::Falling(u32::MAX));
    }

    fn update_boulder(&mut self, i: usize) {
        let boulder = self.boulders[i];
        match boulder.fall {
            Fall::Resting => {
                if self.support(i) == Support::Nothing {
                    self.boulders[i].fall = Fall::Wobbling(WOBBLE_STEPS);
                    self.sounds.push(Sound::Wobble);
                }
            }
            Fall::Wobbling(left) => {
                if self.support(i) == Support::Solid {
                    self.boulders[i].fall = Fall::Resting;
                } else if left > 1 {
                    self.boulders[i].fall = Fall::Wobbling(left - 1);
                } else if self.can_fall(next(boulder.mover.cell, Dir::Down)) {
                    self.boulders[i].mover.start(Dir::Down, FALL_STEPS);
                    self.boulders[i].fall = Fall::Falling(0);
                    self.sounds.push(Sound::Fall);
                } else {
                    self.boulders[i].fall = Fall::Resting;
                }
            }
            Fall::Falling(fallen) => {
                if !self.boulders[i].mover.advance() {
                    return;
                }
                let fallen = fallen + 1;
                let cell = self.boulders[i].mover.cell;
                if let Some(cell) = self.cell_mut(cell) {
                    cell.crystal = false;
                }
                if self.can_fall(next(cell, Dir::Down)) {
                    self.boulders[i].mover.start(Dir::Down, FALL_STEPS);
                    self.boulders[i].fall = Fall::Falling(fallen);
                    return;
                }
                self.sounds.push(Sound::Land);
                if fallen > 1 {
                    if let Some(cell) = self.cell_mut(cell) {
                        cell.gold = true;
                    }
                    let center = self.boulders[i].mover.center();
                    self.puff(center, PuffKind::Rubble, 0);
                    self.boulders[i].fall = Fall::Falling(u32::MAX);
                } else {
                    self.boulders[i].fall = Fall::Resting;
                }
            }
            Fall::Sliding => {
                if self.boulders[i].mover.advance() {
                    self.boulders[i].fall = Fall::Resting;
                }
            }
        }
    }

    /// Falling boulders crush the player and enemies under them.
    fn crush(&mut self) {
        let falling: Vec<(i32, i32)> = self
            .boulders
            .iter()
            .filter(|b| matches!(b.fall, Fall::Falling(_)))
            .map(|b| b.mover.center())
            .collect();
        for center in &falling {
            while let Some(i) = self
                .enemies
                .iter()
                .position(|enemy| close(enemy.mover.center(), *center, CRUSH))
            {
                let enemy = self.enemies.remove(i);
                self.defeat(enemy, CRUSH_POINTS);
            }
        }
        let player = self.player.mover.center();
        if self.state == State::Play && falling.iter().any(|&c| close(c, player, CRUSH)) {
            self.lose_life();
        }
    }

    fn lose_life(&mut self) {
        if self.state != State::Play {
            return;
        }
        self.lives = self.lives.saturating_sub(1);
        self.state = State::Dying(DEATH_STEPS);
        self.shot = None;
        self.sounds.push(Sound::PlayerDown);
        self.puff(self.player.mover.center(), PuffKind::Player, 0);
    }

    /// Back at the spawn (or the nearest cell free of boulders) after a
    /// lost life; the enemies out go back into the den.
    fn respawn(&mut self) {
        self.to_come += self.enemies.len() as u32;
        self.enemies.clear();
        self.shot = None;
        self.spawn_timer = FIRST_SPAWN;
        let free = |pos: &Pos| inside(*pos) && self.boulder_at(*pos).is_none();
        let spawn = self.spawn;
        let at = (0..COLS.max(ROWS))
            .flat_map(|r| {
                (-r..=r).flat_map(move |dx| {
                    let dy = r - dx.abs();
                    [(spawn.0 + dx, spawn.1 + dy), (spawn.0 + dx, spawn.1 - dy)]
                })
            })
            .find(free)
            .unwrap_or(spawn);
        if let Some(cell) = self.cell_mut(at) {
            cell.dirt = false;
        }
        self.player.mover = Mover::at(at);
        self.player.charge = CHARGE_STEPS;
        self.state = State::Play;
    }

    fn spawn_enemies(&mut self) {
        if self.spawn_timer > 0 {
            self.spawn_timer -= 1;
            return;
        }
        let den = self.den;
        let busy =
            self.enemies.iter().any(|e| e.mover.occupies(den)) || self.boulder_at(den).is_some();
        if self.to_come == 0 || self.enemies.len() >= self.rules.alive || busy {
            return;
        }
        if let Some(cell) = self.cell_mut(den) {
            cell.dirt = false;
        }
        let jitter = self.rng.u32(0..=self.rules.dig_after / 2);
        self.enemies.push(Enemy {
            mover: Mover::at(den),
            digging: 0,
            until_dig: self.rules.dig_after + jitter,
            age: 0,
        });
        self.to_come -= 1;
        self.spawn_timer = self.rules.spawn_every;
    }

    /// Steps from every open cell to the player's, along open cells
    /// (`u32::MAX` where it cannot be reached).
    pub fn distances(&self) -> Vec<u32> {
        let mut dist = vec![u32::MAX; (COLS * ROWS) as usize];
        let start = self.player.mover.near();
        if !inside(start) {
            return dist;
        }
        dist[index(start)] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(pos) = queue.pop_front() {
            let d = dist[index(pos)];
            for dir in Dir::ALL {
                let to = next(pos, dir);
                if self.open(to) && dist[index(to)] == u32::MAX {
                    dist[index(to)] = d + 1;
                    queue.push_back(to);
                }
            }
        }
        dist
    }

    /// The way a walker on `pos` steps: down the distances toward the
    /// player, else (cut off) a random open way, not back unless it must.
    pub fn walker_way(&mut self, pos: Pos, came: Option<Dir>, dist: &[u32]) -> Option<Dir> {
        let here = dist[index(pos)];
        let open: Vec<Dir> = Dir::ALL
            .into_iter()
            .filter(|&dir| self.open(next(pos, dir)))
            .collect();
        let best = open
            .iter()
            .copied()
            .min_by_key(|&dir| dist[index(next(pos, dir))])
            .filter(|&dir| dist[index(next(pos, dir))] < here);
        if best.is_some() {
            return best;
        }
        let ahead: Vec<Dir> = open
            .iter()
            .copied()
            .filter(|&dir| Some(dir.opposite()) != came)
            .collect();
        let pick = if ahead.is_empty() { &open } else { &ahead };
        (!pick.is_empty()).then(|| pick[self.rng.usize(0..pick.len())])
    }

    /// The way a digger on `pos` tunnels: straight at the player along
    /// the longer axis, else the other one; never into a boulder.
    pub fn digger_way(&self, pos: Pos) -> Option<Dir> {
        let target = self.player.mover.near();
        let (dx, dy) = (target.0 - pos.0, target.1 - pos.1);
        let across = (dx != 0).then_some(if dx > 0 { Dir::Right } else { Dir::Left });
        let down = (dy != 0).then_some(if dy > 0 { Dir::Down } else { Dir::Up });
        let ways = if dx.abs() >= dy.abs() {
            [across, down]
        } else {
            [down, across]
        };
        ways.into_iter().flatten().find(|&dir| {
            let to = next(pos, dir);
            inside(to) && self.boulder_at(to).is_none()
        })
    }

    fn update_enemies(&mut self) {
        let dist = self.distances();
        let rules = self.rules;
        for i in 0..self.enemies.len() {
            let mut enemy = self.enemies[i];
            enemy.age += 1;
            if enemy.digging > 0 {
                enemy.digging -= 1;
            } else if enemy.until_dig > 0 {
                enemy.until_dig -= 1;
            } else {
                let diggers = self.enemies.iter().filter(|e| e.digger()).count();
                if diggers < rules.diggers {
                    enemy.digging = DIGGER_STEPS;
                    enemy.until_dig = rules.dig_after + self.rng.u32(0..=rules.dig_after / 2);
                    self.sounds.push(Sound::Digger);
                } else {
                    enemy.until_dig = DIG_RETRY;
                }
            }
            let came = enemy.mover.dir;
            if enemy.mover.advance() || enemy.mover.dir.is_none() {
                let pos = enemy.mover.cell;
                if enemy.digger() {
                    if let Some(dir) = self.digger_way(pos) {
                        let to = next(pos, dir);
                        if let Some(cell) = self.cell_mut(to) {
                            cell.dirt = false;
                        }
                        enemy.mover.start(dir, rules.digger_steps);
                    }
                } else if let Some(dir) = self.walker_way(pos, came, &dist) {
                    if dist[index(pos)] == u32::MAX {
                        enemy.until_dig = enemy.until_dig.min(CUT_OFF_DIG);
                    }
                    enemy.mover.start(dir, rules.walker_steps);
                } else {
                    enemy.until_dig = enemy.until_dig.min(STUCK_DIG);
                }
            }
            self.enemies[i] = enemy;
        }
    }
}

#[cfg(test)]
mod tests;
