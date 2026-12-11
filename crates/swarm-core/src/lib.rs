//! Swarm rules with no engine code: a swarm of bugs descends on a garden,
//! marching sideways, stepping down at the walls and speeding up as it
//! thins out, while a sprayer along the bottom shoots it down from behind
//! four living hedges that the bugs' drops and the sprayer's own shots
//! chew away cell by cell. Bugs drop acid, a queen moth crosses the top
//! now and then for bonus points, and clearing the swarm brings a lower,
//! faster wave. All speeds are per 1/60 s step; positions are field pixels, origin
//! top-left.

use fastrand::Rng;

mod autopilot;
pub use autopilot::{AIM_TOLERANCE, DANGER_ABOVE, DANGER_SIDE, autopilot};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 400.0;
/// Sprites and hedges are made of square pixels this big.
pub const PX: f32 = 2.0;
/// The formation and the sprayer stay this far from the side walls.
pub const MARGIN: f32 = 6.0;

/// Creatures per row, and rows in a formation.
pub const COLUMNS: usize = 9;
pub const ROWS: usize = 5;
/// A creature's hit box (10 x 8 sprite pixels).
pub const CREATURE_W: f32 = 20.0;
pub const CREATURE_H: f32 = 16.0;
/// Left edge to left edge of neighbouring columns, top to top of rows.
pub const COLUMN_GAP: f32 = 28.0;
pub const ROW_GAP: f32 = 22.0;
/// The kind of bug in each row, top first.
pub const ROW_KINDS: [Kind; ROWS] = [
    Kind::Wasp,
    Kind::Beetle,
    Kind::Beetle,
    Kind::Mite,
    Kind::Mite,
];
/// The first wave's top row starts here.
pub const FORMATION_TOP: f32 = 48.0;
/// Each wave starts this much lower than the one before ...
pub const WAVE_LOWER: f32 = 12.0;
/// ... for this many waves; later waves start as low as that.
pub const LOWER_WAVES: u32 = 5;
/// The formation moves this far sideways on each beat ...
pub const MARCH_DX: f32 = 4.0;
/// ... or this far down, turning round, when the next beat would cross
/// a margin.
pub const DROP_DY: f32 = 10.0;
/// Steps between beats with a full formation in the first wave ...
pub const BEAT_START: u32 = 28;
/// ... this many fewer each wave ...
pub const BEAT_PER_WAVE: u32 = 3;
/// ... but never fewer than this with a full formation.
pub const BEAT_FLOOR: u32 = 16;
/// Steps between beats with one creature left (4 px every 2 steps).
pub const BEAT_LAST: u32 = 2;
/// A new wave holds still (no march, no bombs) this many steps.
pub const WAVE_HOLD: u32 = 60;

pub const SPRAYER_W: f32 = 20.0;
pub const SPRAYER_H: f32 = 12.0;
/// The sprayer's top edge; a creature reaching it has landed.
pub const SPRAYER_Y: f32 = 366.0;
/// Bombs burst on the ground line.
pub const GROUND_Y: f32 = 384.0;
/// Held left or right: 150 px a second, the field in about 2 s.
pub const SPRAYER_SPEED: f32 = 2.5;
pub const SHOT_W: f32 = 2.0;
pub const SHOT_H: f32 = 10.0;
/// From the sprayer to the top row in about 45 steps.
pub const SHOT_SPEED: f32 = 7.0;
/// Shots in the air at once.
pub const MAX_SHOTS: usize = 2;
/// Steps between two shots.
pub const FIRE_COOLDOWN: u32 = 16;
pub const BOMB_W: f32 = 4.0;
pub const BOMB_H: f32 = 8.0;
/// Bomb fall speed in the first wave, the rise per wave and the cap.
pub const BOMB_SPEED_START: f32 = 2.5;
pub const BOMB_SPEED_PER_WAVE: f32 = 0.25;
pub const BOMB_SPEED_MAX: f32 = 4.0;
/// Steps between bombs in the first wave (plus up to half again at
/// random), fewer each wave, down to the floor.
pub const BOMB_GAP_START: u32 = 48;
pub const BOMB_GAP_PER_WAVE: u32 = 5;
pub const BOMB_GAP_FLOOR: u32 = 16;
/// Bombs in the air at once: this many in the first wave, one more each
/// wave, up to the cap.
pub const BOMBS_START: usize = 2;
pub const BOMBS_MAX: usize = 5;
/// One bomb in this many comes from the column over the sprayer.
pub const AIM_ONE_IN: u32 = 3;
/// After a hit everything holds still this many steps, then a new sprayer
/// comes in.
pub const RESPAWN_STEPS: u32 = 90;
pub const START_LIVES: u32 = 3;
/// Scoring this many points once gives a life.
pub const EXTRA_LIFE_SCORE: u32 = 1500;

pub const QUEEN_W: f32 = 28.0;
pub const QUEEN_H: f32 = 12.0;
pub const QUEEN_Y: f32 = 22.0;
/// Across the field in about 4 s.
pub const QUEEN_SPEED: f32 = 1.5;
/// Steps between queens, plus up to `QUEEN_JITTER` at random.
pub const QUEEN_GAP: u32 = 1200;
pub const QUEEN_JITTER: u32 = 600;
/// No queen comes once fewer creatures than this are left.
pub const QUEEN_MIN_LEFT: usize = 6;
/// What a queen is worth, picked at random when it appears.
pub const QUEEN_POINTS: [u32; 4] = [50, 100, 150, 300];
/// The queen's warble sounds this often.
pub const QUEEN_SOUND_EVERY: u32 = 12;

pub const HEDGES: usize = 4;
/// A hedge is a grid of `PX` pixels, 44 x 32 field pixels.
pub const HEDGE_COLUMNS: usize = 22;
pub const HEDGE_ROWS: usize = 16;
pub const HEDGE_Y: f32 = 312.0;
/// Hedges are centred in four equal slots across the field.
pub const HEDGE_SLOT: f32 = WIDTH / HEDGES as f32;

/// A burst shows where something was hit this many steps.
pub const POP_STEPS: u32 = 16;
/// Shots and bombs move at most this far between collision checks, half a
/// hedge pixel, so nothing passes through anything.
pub const MAX_SUBSTEP: f32 = 1.0;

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

    pub fn overlaps(&self, other: &FRect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn middle(&self) -> f32 {
        self.x + self.w / 2.0
    }
}

/// The three kinds of bug, by how much they are worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The top row.
    Wasp,
    Beetle,
    /// The two bottom rows.
    Mite,
}

impl Kind {
    pub fn points(self) -> u32 {
        match self {
            Kind::Wasp => 30,
            Kind::Beetle => 20,
            Kind::Mite => 10,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creature {
    pub column: usize,
    pub row: usize,
    pub kind: Kind,
    pub alive: bool,
}

/// A shot or a bomb, by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Missile {
    pub x: f32,
    pub y: f32,
}

/// The queen moth crossing the top of the field, worth bonus points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Queen {
    pub x: f32,
    /// +1 going right, -1 going left.
    pub dir: f32,
    pub points: u32,
    /// Steps since it appeared.
    pub age: u32,
}

impl Queen {
    pub fn rect(&self) -> FRect {
        FRect::new(self.x, QUEEN_Y, QUEEN_W, QUEEN_H)
    }
}

/// A burst where something was hit, shown for `POP_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    /// The middle of what was hit.
    pub x: f32,
    pub y: f32,
    pub steps: u32,
    /// A queen's burst shows its points.
    pub points: Option<u32>,
}

/// A hedge: a grid of leafy cells that get chewed away.
#[derive(Clone, Debug, PartialEq)]
pub struct Hedge {
    /// Top-left corner.
    pub x: f32,
    pub y: f32,
    /// Row by row, true where a pixel stands.
    pub cells: Vec<bool>,
}

impl Hedge {
    /// The `index`th hedge from the left, whole.
    pub fn new(index: usize) -> Self {
        let width = HEDGE_COLUMNS as f32 * PX;
        let cells = (0..HEDGE_ROWS)
            .flat_map(|row| (0..HEDGE_COLUMNS).map(move |column| shape(column, row)))
            .collect();
        Self {
            x: HEDGE_SLOT * index as f32 + (HEDGE_SLOT - width) / 2.0,
            y: HEDGE_Y,
            cells,
        }
    }

    pub fn solid(&self, column: usize, row: usize) -> bool {
        self.cells[row * HEDGE_COLUMNS + column]
    }

    /// Pixels still standing.
    pub fn count(&self) -> usize {
        self.cells.iter().filter(|&&c| c).count()
    }

    pub fn cell_rect(&self, column: usize, row: usize) -> FRect {
        FRect::new(
            self.x + column as f32 * PX,
            self.y + row as f32 * PX,
            PX,
            PX,
        )
    }

    /// Standing pixels that `rect` overlaps, row by row from the top.
    pub fn cells_under(&self, rect: FRect) -> Vec<(usize, usize)> {
        let span = |from: f32, to: f32, cells: usize| {
            let first = (from / PX).floor().max(0.0) as usize;
            let last = ((to / PX).ceil().max(0.0) as usize).min(cells);
            first..last
        };
        let columns = span(rect.x - self.x, rect.x + rect.w - self.x, HEDGE_COLUMNS);
        span(rect.y - self.y, rect.bottom() - self.y, HEDGE_ROWS)
            .flat_map(|row| columns.clone().map(move |column| (column, row)))
            .filter(|&(column, row)| {
                self.solid(column, row) && self.cell_rect(column, row).overlaps(&rect)
            })
            .collect()
    }

    fn clear(&mut self, column: usize, row: usize) {
        self.cells[row * HEDGE_COLUMNS + column] = false;
    }

    /// Knock out the pixel hit and a ragged patch around it: its four
    /// neighbours always, the next ring at random.
    fn blast(&mut self, (column, row): (usize, usize), rng: &mut Rng) {
        for dr in -2i32..=2 {
            for dc in -2i32..=2 {
                let (c, r) = (column as i32 + dc, row as i32 + dr);
                if !(0..HEDGE_COLUMNS as i32).contains(&c) || !(0..HEDGE_ROWS as i32).contains(&r) {
                    continue;
                }
                let gone = match dr.abs() + dc.abs() {
                    0 | 1 => true,
                    2 => rng.bool(),
                    3 => rng.u32(0..4) == 0,
                    _ => false,
                };
                if gone {
                    self.clear(c as usize, r as usize);
                }
            }
        }
    }
}

/// The hedge outline: a topiary arch with clipped top corners.
fn shape(column: usize, row: usize) -> bool {
    let from_right = HEDGE_COLUMNS - 1 - column;
    let corner = row + column < 4 || row + from_right < 4;
    let arch =
        (row >= 11 && (7..=14).contains(&column)) || (row == 10 && (8..=13).contains(&column));
    !corner && !arch
}

/// Steps between beats: `BEAT_START` with a full first-wave formation,
/// fewer each wave down to `BEAT_FLOOR`, then shrinking in proportion to
/// the creatures lost down to `BEAT_LAST` for the last one.
pub fn beat_interval(alive: usize, wave: u32) -> u32 {
    let full = BEAT_START
        .saturating_sub(BEAT_PER_WAVE * wave)
        .max(BEAT_FLOOR);
    let total = (COLUMNS * ROWS) as u32;
    let alive = (alive as u32).clamp(1, total);
    BEAT_LAST + (full - BEAT_LAST) * (alive - 1) / (total - 1)
}

/// Where a wave's formation starts (its top-left corner).
pub fn formation_start(wave: u32) -> (f32, f32) {
    let width = (COLUMNS - 1) as f32 * COLUMN_GAP + CREATURE_W;
    let lower = wave.min(LOWER_WAVES) as f32 * WAVE_LOWER;
    ((WIDTH - width) / 2.0, FORMATION_TOP + lower)
}

pub fn bomb_speed(wave: u32) -> f32 {
    (BOMB_SPEED_START + BOMB_SPEED_PER_WAVE * wave as f32).min(BOMB_SPEED_MAX)
}

/// Steps between bombs before the random part.
pub fn bomb_gap(wave: u32) -> u32 {
    BOMB_GAP_START
        .saturating_sub(BOMB_GAP_PER_WAVE * wave)
        .max(BOMB_GAP_FLOOR)
}

pub fn max_bombs(wave: u32) -> usize {
    (BOMBS_START + wave as usize).min(BOMBS_MAX)
}

/// Things to hear, drained by [`Field::take_sounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A beat of the march: the notes go round 0, 1, 2, 3.
    March(u8),
    Shot,
    /// A creature (or a bomb) was shot.
    Hit,
    /// The sprayer was hit.
    SprayerHit,
    /// The queen is crossing (a warble every `QUEEN_SOUND_EVERY` steps).
    Queen,
    QueenHit,
    ExtraLife,
    /// A wave comes in.
    Wave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Nothing,
    /// The sprayer was hit; a new one comes after `RESPAWN_STEPS`.
    SprayerHit,
    /// The formation is gone; the next, lower one is laid out.
    WaveCleared,
    ExtraLife,
    /// The last sprayer was hit, or the formation landed.
    GameOver,
}

/// What is held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub fire: bool,
}

#[derive(Clone, Debug)]
pub struct Field {
    rng: Rng,
    /// Waves cleared so far (the wave shown is `wave + 1`).
    pub wave: u32,
    pub score: u32,
    pub lives: u32,
    pub extra_given: bool,
    pub creatures: Vec<Creature>,
    /// The formation's top-left corner (where column 0, row 0 would be).
    pub origin: (f32, f32),
    /// +1 marching right, -1 left.
    pub dir: f32,
    /// The animation frame, flipped on every beat.
    pub frame: bool,
    /// Beats so far, for the march notes.
    pub beats: u32,
    beat_timer: u32,
    /// The sprayer's left edge.
    pub sprayer_x: f32,
    pub shots: Vec<Missile>,
    pub bombs: Vec<Missile>,
    pub hedges: Vec<Hedge>,
    pub queen: Option<Queen>,
    queen_timer: u32,
    bomb_timer: u32,
    cooldown: u32,
    /// Steps until the new sprayer comes in (0 while it is in play).
    pub respawn: u32,
    /// Steps a new wave still holds still.
    pub hold: u32,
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
            extra_given: false,
            creatures: Vec::new(),
            origin: (0.0, 0.0),
            dir: 1.0,
            frame: false,
            beats: 0,
            beat_timer: 0,
            sprayer_x: 0.0,
            shots: Vec::new(),
            bombs: Vec::new(),
            hedges: Vec::new(),
            queen: None,
            queen_timer: 0,
            bomb_timer: 0,
            cooldown: 0,
            respawn: 0,
            hold: 0,
            pops: Vec::new(),
            sounds: Vec::new(),
        };
        field.lay_out();
        field
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    pub fn creature_rect(&self, creature: &Creature) -> FRect {
        FRect::new(
            self.origin.0 + creature.column as f32 * COLUMN_GAP,
            self.origin.1 + creature.row as f32 * ROW_GAP,
            CREATURE_W,
            CREATURE_H,
        )
    }

    pub fn sprayer(&self) -> FRect {
        FRect::new(self.sprayer_x, SPRAYER_Y, SPRAYER_W, SPRAYER_H)
    }

    pub fn alive(&self) -> usize {
        self.creatures.iter().filter(|c| c.alive).count()
    }

    /// Rectangles of the creatures still alive.
    pub fn alive_rects(&self) -> impl Iterator<Item = FRect> + '_ {
        self.creatures
            .iter()
            .filter(|c| c.alive)
            .map(|c| self.creature_rect(c))
    }

    /// Steps between beats now.
    pub fn beat_interval(&self) -> u32 {
        beat_interval(self.alive(), self.wave)
    }

    /// A fresh formation and hedges for the current wave.
    fn lay_out(&mut self) {
        self.creatures = (0..ROWS)
            .flat_map(|row| {
                (0..COLUMNS).map(move |column| Creature {
                    column,
                    row,
                    kind: ROW_KINDS[row],
                    alive: true,
                })
            })
            .collect();
        self.origin = formation_start(self.wave);
        self.dir = 1.0;
        self.beat_timer = 0;
        self.hedges = (0..HEDGES).map(Hedge::new).collect();
        self.shots.clear();
        self.bombs.clear();
        self.queen = None;
        self.queen_timer = QUEEN_GAP + self.rng.u32(0..=QUEEN_JITTER);
        self.bomb_timer = bomb_gap(self.wave);
        self.hold = WAVE_HOLD;
        self.center_sprayer();
    }

    fn center_sprayer(&mut self) {
        self.sprayer_x = (WIDTH - SPRAYER_W) / 2.0;
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        for pop in &mut self.pops {
            pop.steps -= 1;
        }
        self.pops.retain(|p| p.steps > 0);
        if self.respawn > 0 {
            self.respawn -= 1;
            if self.respawn == 0 {
                self.center_sprayer();
            }
            return Event::Nothing;
        }

        self.move_sprayer(held);
        self.fire(held.fire);
        self.move_shots();
        let hit = self.move_bombs();
        if self.hold > 0 {
            self.hold -= 1;
        } else {
            self.march();
            self.bombard();
            self.fly();
        }
        let extra = self.check_extra_life();

        if self.landed() {
            self.lives = 0;
            return Event::GameOver;
        }
        if hit {
            return self.lose_sprayer();
        }
        if self.alive() == 0 {
            self.wave += 1;
            self.lay_out();
            self.sounds.push(Sound::Wave);
            return Event::WaveCleared;
        }
        if extra {
            return Event::ExtraLife;
        }
        Event::Nothing
    }

    fn move_sprayer(&mut self, held: Held) {
        let dx = match (held.left, held.right) {
            (true, false) => -SPRAYER_SPEED,
            (false, true) => SPRAYER_SPEED,
            _ => return,
        };
        self.sprayer_x = (self.sprayer_x + dx).clamp(MARGIN, WIDTH - MARGIN - SPRAYER_W);
    }

    fn fire(&mut self, fire: bool) {
        self.cooldown = self.cooldown.saturating_sub(1);
        if !fire || self.cooldown > 0 || self.shots.len() >= MAX_SHOTS {
            return;
        }
        self.cooldown = FIRE_COOLDOWN;
        let sprayer = self.sprayer();
        self.shots.push(Missile {
            x: sprayer.middle() - SHOT_W / 2.0,
            y: SPRAYER_Y - SHOT_H,
        });
        self.sounds.push(Sound::Shot);
    }

    /// Move every shot up in small substeps, stopping at the first thing
    /// it meets.
    fn move_shots(&mut self) {
        let parts = (SHOT_SPEED / MAX_SUBSTEP).ceil();
        let shots = std::mem::take(&mut self.shots);
        for mut shot in shots {
            let mut flying = true;
            for _ in 0..parts as u32 {
                shot.y -= SHOT_SPEED / parts;
                let rect = FRect::new(shot.x, shot.y, SHOT_W, SHOT_H);
                if rect.bottom() < 0.0 || self.shot_hits(rect) {
                    flying = false;
                    break;
                }
            }
            if flying {
                self.shots.push(shot);
            }
        }
    }

    /// Whatever a shot at `rect` hits takes the hit; true if it hit.
    fn shot_hits(&mut self, rect: FRect) -> bool {
        if let Some(index) = self
            .creatures
            .iter()
            .position(|c| c.alive && self.creature_rect(c).overlaps(&rect))
        {
            let creature = &mut self.creatures[index];
            creature.alive = false;
            self.score += creature.kind.points();
            let hit = self.creature_rect(&self.creatures[index]);
            self.pop(hit, None);
            self.sounds.push(Sound::Hit);
            return true;
        }
        if let Some(queen) = self.queen.filter(|f| f.rect().overlaps(&rect)) {
            self.queen = None;
            self.score += queen.points;
            self.pop(queen.rect(), Some(queen.points));
            self.sounds.push(Sound::QueenHit);
            return true;
        }
        if let Some(index) = self.bombs.iter().position(|b| bomb_rect(b).overlaps(&rect)) {
            let bomb = self.bombs.remove(index);
            self.pop(bomb_rect(&bomb), None);
            self.sounds.push(Sound::Hit);
            return true;
        }
        self.erode(rect, true)
    }

    /// Move every bomb down in small substeps; true if one hit the sprayer.
    fn move_bombs(&mut self) -> bool {
        let speed = bomb_speed(self.wave);
        let parts = (speed / MAX_SUBSTEP).ceil();
        let mut sprayer_hit = false;
        let bombs = std::mem::take(&mut self.bombs);
        for mut bomb in bombs {
            let mut falling = true;
            for _ in 0..parts as u32 {
                bomb.y += speed / parts;
                let rect = bomb_rect(&bomb);
                if rect.overlaps(&self.sprayer()) {
                    sprayer_hit = true;
                    falling = false;
                } else if rect.bottom() >= GROUND_Y {
                    falling = false;
                } else if let Some(index) =
                    self.shots.iter().position(|s| shot_rect(s).overlaps(&rect))
                {
                    self.shots.remove(index);
                    self.pop(rect, None);
                    self.sounds.push(Sound::Hit);
                    falling = false;
                } else {
                    falling = !self.erode(rect, false);
                }
                if !falling {
                    break;
                }
            }
            if falling {
                self.bombs.push(bomb);
            }
        }
        sprayer_hit
    }

    /// Blast the hedge pixel a missile at `rect` meets first (the lowest
    /// for a shot coming up, the highest for a bomb coming down); true if
    /// there was one.
    fn erode(&mut self, rect: FRect, upward: bool) -> bool {
        for hedge in &mut self.hedges {
            let cells = hedge.cells_under(rect);
            let first = if upward { cells.last() } else { cells.first() };
            if let Some(&cell) = first {
                hedge.blast(cell, &mut self.rng);
                return true;
            }
        }
        false
    }

    fn pop(&mut self, rect: FRect, points: Option<u32>) {
        self.pops.push(Pop {
            x: rect.middle(),
            y: rect.y + rect.h / 2.0,
            steps: POP_STEPS,
            points,
        });
    }

    /// Count down to the next beat and take it when due.
    fn march(&mut self) {
        self.beat_timer += 1;
        if self.beat_timer < self.beat_interval() {
            return;
        }
        self.beat_timer = 0;
        self.beat();
    }

    /// One beat: sideways, or down and round at a margin; then the
    /// creatures eat any hedge they stand on.
    pub fn beat(&mut self) {
        let (left, right) = self.alive_rects().fold((f32::MAX, f32::MIN), |(l, r), c| {
            (l.min(c.x), r.max(c.x + c.w))
        });
        let dx = MARCH_DX * self.dir;
        if left + dx < MARGIN || right + dx > WIDTH - MARGIN {
            self.origin.1 += DROP_DY;
            self.dir = -self.dir;
        } else {
            self.origin.0 += dx;
        }
        self.frame = !self.frame;
        self.sounds.push(Sound::March((self.beats % 4) as u8));
        self.beats += 1;
        let rects: Vec<FRect> = self.alive_rects().collect();
        for hedge in &mut self.hedges {
            for &rect in &rects {
                for (column, row) in hedge.cells_under(rect) {
                    hedge.clear(column, row);
                }
            }
        }
    }

    /// Count down to the next bomb and drop it when due.
    fn bombard(&mut self) {
        self.bomb_timer = self.bomb_timer.saturating_sub(1);
        if self.bomb_timer > 0 || self.bombs.len() >= max_bombs(self.wave) {
            return;
        }
        let gap = bomb_gap(self.wave);
        self.bomb_timer = gap + self.rng.u32(0..=gap / 2);
        self.drop_bomb();
    }

    /// A bomb from the lowest creature of a random column, or now and then
    /// of the column nearest the sprayer.
    pub fn drop_bomb(&mut self) {
        let lowest: Vec<FRect> = (0..COLUMNS)
            .filter_map(|column| {
                self.creatures
                    .iter()
                    .filter(|c| c.alive && c.column == column)
                    .max_by_key(|c| c.row)
                    .map(|c| self.creature_rect(c))
            })
            .collect();
        if lowest.is_empty() {
            return;
        }
        let aim = self.sprayer().middle();
        let from = if self.rng.u32(0..AIM_ONE_IN) == 0 {
            *lowest
                .iter()
                .min_by(|a, b| {
                    (a.middle() - aim)
                        .abs()
                        .total_cmp(&(b.middle() - aim).abs())
                })
                .expect("not empty")
        } else {
            lowest[self.rng.usize(0..lowest.len())]
        };
        self.bombs.push(Missile {
            x: from.middle() - BOMB_W / 2.0,
            y: from.bottom(),
        });
    }

    /// Bring a queen in when due, move it, and let it go off the far side.
    fn fly(&mut self) {
        if let Some(queen) = &mut self.queen {
            queen.x += queen.dir * QUEEN_SPEED;
            queen.age += 1;
            if queen.age.is_multiple_of(QUEEN_SOUND_EVERY) {
                self.sounds.push(Sound::Queen);
            }
            if queen.x > WIDTH || queen.x + QUEEN_W < 0.0 {
                self.queen = None;
            }
            return;
        }
        self.queen_timer = self.queen_timer.saturating_sub(1);
        if self.queen_timer > 0 {
            return;
        }
        self.queen_timer = QUEEN_GAP + self.rng.u32(0..=QUEEN_JITTER);
        if self.alive() >= QUEEN_MIN_LEFT {
            self.launch_queen();
        }
    }

    /// Send a queen across from a random side.
    pub fn launch_queen(&mut self) {
        let dir = if self.rng.bool() { 1.0 } else { -1.0 };
        self.queen = Some(Queen {
            x: if dir > 0.0 { -QUEEN_W } else { WIDTH },
            dir,
            points: QUEEN_POINTS[self.rng.usize(0..QUEEN_POINTS.len())],
            age: 0,
        });
        self.sounds.push(Sound::Queen);
    }

    fn check_extra_life(&mut self) -> bool {
        if self.extra_given || self.score < EXTRA_LIFE_SCORE {
            return false;
        }
        self.extra_given = true;
        self.lives += 1;
        self.sounds.push(Sound::ExtraLife);
        true
    }

    /// A creature has come down to the sprayer's row.
    pub fn landed(&self) -> bool {
        self.alive_rects().any(|c| c.bottom() > SPRAYER_Y)
    }

    fn lose_sprayer(&mut self) -> Event {
        self.lives = self.lives.saturating_sub(1);
        self.pop(self.sprayer(), None);
        self.sounds.push(Sound::SprayerHit);
        self.bombs.clear();
        self.shots.clear();
        if self.lives == 0 {
            return Event::GameOver;
        }
        self.respawn = RESPAWN_STEPS;
        Event::SprayerHit
    }
}

pub fn shot_rect(shot: &Missile) -> FRect {
    FRect::new(shot.x, shot.y, SHOT_W, SHOT_H)
}

pub fn bomb_rect(bomb: &Missile) -> FRect {
    FRect::new(bomb.x, bomb.y, BOMB_W, BOMB_H)
}

#[cfg(test)]
mod tests;
