//! Skyfire rules with no engine code: a small jet flies up over ground
//! that scrolls down beneath it (islands, farmland, a fortress), shooting
//! the enemy waves each stage's script sends in, picking up the items
//! marked enemies drop, and meeting a boss at the end of every stage.
//! Stages loop after the last script, harder each time up to fixed caps.
//! All speeds are per 1/60 s step; positions are field pixels with the
//! origin top-left, and things are placed by their centre.

use fastrand::Rng;
use std::f32::consts::{PI, TAU};

pub mod stages;

pub use stages::{Cue, STAGES, Wave, script};

pub const WIDTH: f32 = 240.0;
pub const HEIGHT: f32 = 320.0;
/// Sprites are made of square pixels this big.
pub const PX: f32 = 2.0;
/// Everything moves in this many equal parts per step, with collisions
/// checked after each part, so nothing passes through anything.
pub const SUBSTEPS: u32 = 4;

/// The ground scrolls down this fast (30 px a second).
pub const SCROLL_SPEED: f32 = 0.5;
/// Ground tiles are this many pixels square.
pub const TILE: f32 = 8.0;

/// The ship's sprite.
pub const SHIP_W: f32 = 16.0;
pub const SHIP_H: f32 = 16.0;
/// The ship's hit core: a circle this big round its centre.
pub const SHIP_HIT: f32 = 3.0;
/// Held keys move the ship this far on each axis (the field's width in
/// 1.6 s).
pub const SHIP_SPEED: f32 = 2.5;
/// A dragging finger moves the ship towards its target at most this far
/// on each axis.
pub const DRAG_SPEED: f32 = 4.0;
/// The ship's centre stays inside these bounds: the lower part of the
/// field.
pub const SHIP_LEFT: f32 = 8.0;
pub const SHIP_RIGHT: f32 = WIDTH - 8.0;
pub const PLAYER_TOP: f32 = 140.0;
pub const SHIP_BOTTOM: f32 = HEIGHT - 10.0;
/// Where a new ship comes in.
pub const SHIP_START: (f32, f32) = (WIDTH / 2.0, 280.0);

pub const SHOT_W: f32 = 2.0;
pub const SHOT_H: f32 = 8.0;
/// Shots cross the field in 40 steps.
pub const SHOT_SPEED: f32 = 8.0;
/// Steps between volleys while fire is held (ten a second).
pub const FIRE_COOLDOWN: u32 = 6;
/// The spread level's cap; level `n` fires `1 + 2n` shots.
pub const MAX_LEVEL: u32 = 3;
/// Sideways speed between neighbouring shots of a spread.
pub const SPREAD_DX: f32 = 0.9;

/// Enemy bullets are circles this big.
pub const BULLET_R: f32 = 2.0;
/// Bullet speed on the first stage, the rise per stage and the cap (just
/// over the ship's own speed).
pub const BULLET_SPEED_START: f32 = 1.6;
pub const BULLET_SPEED_STEP: f32 = 0.2;
pub const BULLET_SPEED_MAX: f32 = 2.8;
/// Steps between a turret's or a gunship's volleys on the first stage,
/// fewer each stage, down to the floor.
pub const FIRE_GAP_START: u32 = 100;
pub const FIRE_GAP_STEP: u32 = 10;
pub const FIRE_GAP_FLOOR: u32 = 50;
/// Nothing fires from closer than this to the ship: the fastest bullet
/// needs 23 steps to cover it.
pub const SAFE_FIRE_DISTANCE: f32 = 64.0;
/// Turrets only fire while this far above the ship's zone.
pub const TURRET_FIRE_LINE: f32 = PLAYER_TOP - 20.0;

/// Enemy speeds grow this much per stage (a multiplier) up to the cap.
pub const ENEMY_SPEED_STEP: f32 = 0.05;
pub const ENEMY_SPEED_MAX: f32 = 1.3;
/// Waves get one more enemy every second stage, up to this many more.
pub const EXTRA_MAX: u32 = 2;
/// Stage 7 and later all play like stage 7.
pub const MAX_DIFFICULTY: u32 = 6;

/// Darts fly straight down this fast (times the stage's speed).
pub const DART_SPEED: f32 = 2.0;
/// Steps between darts of a column.
pub const COLUMN_DELAY: u32 = 11;
/// From this difficulty on, each dart fires one aimed bullet at this age.
pub const DART_FIRE_FROM: u32 = 2;
pub const DART_FIRE_AGE: u32 = 30;
/// A V's darts trail the leader by this much on each axis.
pub const VEE_DX: f32 = 16.0;
pub const VEE_DY: f32 = 14.0;
/// Sweepers cross this fast, dipping this far down and back.
pub const SWEEP_SPEED: f32 = 1.8;
pub const SWEEP_DIP: f32 = 60.0;
/// Steps between sweepers of a wave.
pub const SWEEP_DELAY: u32 = 12;
/// From this difficulty on, a sweeper fires one aimed bullet half way.
pub const SWEEP_FIRE_FROM: u32 = 1;
/// A gunship comes down this fast to this height, hovers this many steps
/// and goes back up.
pub const GUNSHIP_SPEED: f32 = 1.0;
pub const GUNSHIP_STOP: f32 = 56.0;
pub const GUNSHIP_WAIT: f32 = 240.0;
/// A gunship's volley: three aimed bullets this far apart (radians).
pub const GUNSHIP_SPREAD: f32 = 0.3;
/// Enemies start this far above the top edge.
pub const ENTRY: f32 = 12.0;

/// A boss: hit points on the first stage, more each stage, the cap.
pub const BOSS_HP_START: u32 = 80;
pub const BOSS_HP_STEP: u32 = 20;
pub const BOSS_HP_MAX: u32 = 200;
pub const BOSS_W: f32 = 64.0;
pub const BOSS_H: f32 = 32.0;
/// The boss comes down to this height this fast, then sways from side to
/// side this far, once every `BOSS_SWAY_STEPS`.
pub const BOSS_Y: f32 = 52.0;
pub const BOSS_ENTER_SPEED: f32 = 0.6;
pub const BOSS_SWAY: f32 = 64.0;
pub const BOSS_SWAY_STEPS: f32 = 420.0;
/// Each attack lasts this many steps, then the other one starts.
pub const ATTACK_STEPS: u32 = 300;
/// The fan: this many bullets (odd) on the first stage, two more every
/// third stage up to the cap, spread evenly over `FAN_ANGLE` radians.
pub const FAN_START: u32 = 5;
pub const FAN_MAX: u32 = 7;
pub const FAN_ANGLE: f32 = 1.2;
/// Steps between fans, fewer each stage down to the floor.
pub const FAN_GAP_START: u32 = 72;
pub const FAN_GAP_STEP: u32 = 4;
pub const FAN_GAP_FLOOR: u32 = 48;
/// The stream: this many aimed bullets, each aimed afresh, this many
/// steps apart; streams start every `stream_gap` steps.
pub const STREAM_SHOTS: u32 = 4;
pub const STREAM_SPACING: u32 = 8;
pub const STREAM_GAP_START: u32 = 90;
pub const STREAM_GAP_STEP: u32 = 6;
pub const STREAM_GAP_FLOOR: u32 = 60;
/// A boss is worth this much, and this much more each stage.
pub const BOSS_POINTS: u32 = 5000;
pub const BOSS_POINTS_STEP: u32 = 1000;

/// Each stage's waves take this many steps (40 s) ...
pub const STAGE_STEPS: u32 = 2400;
/// ... then the boss comes once the field is clear, or after this long.
pub const LINGER_STEPS: u32 = 600;
/// The warning before a boss, and the pause after it falls.
pub const WARNING_STEPS: u32 = 150;
pub const CLEAR_STEPS: u32 = 180;

/// Items fall this fast and are picked up this close to the ship.
pub const ITEM_SIZE: f32 = 12.0;
pub const ITEM_SPEED: f32 = 0.8;
pub const PICKUP_DISTANCE: f32 = 12.0;
/// An item that cannot raise anything any more scores this.
pub const ITEM_POINTS: u32 = 500;
pub const START_LIVES: u32 = 3;
pub const MAX_LIVES: u32 = 9;
/// Every this many points gives a ship.
pub const EXTRA_LIFE_EVERY: u32 = 25_000;
pub const START_BOMBS: u32 = 3;
pub const MAX_BOMBS: u32 = 5;
/// A bomb's damage to every enemy on screen, and to a boss.
pub const BOMB_DAMAGE: u32 = 4;
pub const BOMB_BOSS_DAMAGE: u32 = 10;
/// A bomb keeps clearing bullets (and the ship cannot be hit) this long.
pub const BOMB_STEPS: u32 = 40;
/// An enemy that rams the ship takes this much damage.
pub const RAM_DAMAGE: u32 = 4;
/// After a hit the next ship comes in after this many steps, then blinks
/// (and cannot be hit) this many.
pub const RESPAWN_STEPS: u32 = 60;
pub const INVULNERABLE_STEPS: u32 = 120;
/// After the shield takes a hit the ship blinks this many steps.
pub const SHIELD_GRACE: u32 = 60;
/// A burst shows this many steps; a hit enemy flashes this many.
pub const POP_STEPS: u32 = 18;
pub const FLASH_STEPS: u32 = 4;

/// The stage's difficulty: 0 on stage 1, up to `MAX_DIFFICULTY`.
pub fn difficulty(stage: u32) -> u32 {
    stage.saturating_sub(1).min(MAX_DIFFICULTY)
}

pub fn bullet_speed(d: u32) -> f32 {
    (BULLET_SPEED_START + BULLET_SPEED_STEP * d.min(MAX_DIFFICULTY) as f32).min(BULLET_SPEED_MAX)
}

/// Steps between a turret's or a gunship's volleys.
pub fn fire_gap(d: u32) -> u32 {
    FIRE_GAP_START
        .saturating_sub(FIRE_GAP_STEP * d.min(MAX_DIFFICULTY))
        .max(FIRE_GAP_FLOOR)
}

/// The multiplier on every enemy's speed.
pub fn enemy_speed(d: u32) -> f32 {
    (1.0 + ENEMY_SPEED_STEP * d.min(MAX_DIFFICULTY) as f32).min(ENEMY_SPEED_MAX)
}

/// Enemies added to each column, sweep and V arm.
pub fn extra_enemies(d: u32) -> u32 {
    (d.min(MAX_DIFFICULTY) / 2).min(EXTRA_MAX)
}

pub fn boss_hp(d: u32) -> u32 {
    (BOSS_HP_START + BOSS_HP_STEP * d.min(MAX_DIFFICULTY)).min(BOSS_HP_MAX)
}

/// Bullets in a boss's fan (always odd, so one goes straight down).
pub fn fan_count(d: u32) -> u32 {
    (FAN_START + 2 * (d.min(MAX_DIFFICULTY) / 3)).min(FAN_MAX)
}

pub fn fan_gap(d: u32) -> u32 {
    FAN_GAP_START
        .saturating_sub(FAN_GAP_STEP * d.min(MAX_DIFFICULTY))
        .max(FAN_GAP_FLOOR)
}

pub fn stream_gap(d: u32) -> u32 {
    STREAM_GAP_START
        .saturating_sub(STREAM_GAP_STEP * d.min(MAX_DIFFICULTY))
        .max(STREAM_GAP_FLOOR)
}

pub fn boss_points(d: u32) -> u32 {
    BOSS_POINTS + BOSS_POINTS_STEP * d.min(MAX_DIFFICULTY)
}

/// A rectangle by its top-left corner.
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

    /// A `w` x `h` rectangle centred on `(x, y)`.
    pub fn centred((x, y): (f32, f32), w: f32, h: f32) -> Self {
        Self::new(x - w / 2.0, y - h / 2.0, w, h)
    }

    pub fn overlaps(&self, other: &FRect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    /// Whether a circle of radius `r` round `(x, y)` touches it.
    pub fn touches_circle(&self, (x, y): (f32, f32), r: f32) -> bool {
        let nx = x.clamp(self.x, self.x + self.w);
        let ny = y.clamp(self.y, self.y + self.h);
        (x - nx).powi(2) + (y - ny).powi(2) < r * r
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// What a marked enemy drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// One more spread level, up to `MAX_LEVEL`.
    Spread,
    /// Absorbs one hit.
    Shield,
    /// One more bomb, up to `MAX_BOMBS`.
    Bomb,
}

/// The kinds of enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A small fighter flying in straight lines.
    Dart,
    /// A fighter crossing from a side with a dip.
    Sweeper,
    /// A heavy plane that hovers and fires volleys.
    Gunship,
    /// A gun on the ground, carried down by the scroll.
    Turret,
}

impl Kind {
    /// The hit box (and sprite) size.
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Dart | Kind::Sweeper => (14.0, 12.0),
            Kind::Gunship => (28.0, 20.0),
            Kind::Turret => (16.0, 16.0),
        }
    }

    pub fn hp(self) -> u32 {
        match self {
            Kind::Dart | Kind::Sweeper => 1,
            Kind::Gunship => 8,
            Kind::Turret => 3,
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Kind::Dart => 100,
            Kind::Sweeper => 150,
            Kind::Gunship => 600,
            Kind::Turret => 300,
        }
    }

    /// Ground targets cannot run into the ship.
    pub fn on_ground(self) -> bool {
        self == Kind::Turret
    }
}

/// How an enemy moves, from where it came in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Path {
    /// Straight on.
    Line { vx: f32, vy: f32 },
    /// Across the field at `vx`, dipping `dip` px down and back up.
    Sweep { vx: f32, dip: f32 },
    /// Down at `vy` to `stop`, still for `wait` steps, then back up.
    Hover { vy: f32, stop: f32, wait: f32 },
}

/// Steps a sweep takes to cross the field from `ENTRY` off one side to
/// `ENTRY` off the other.
fn sweep_span(vx: f32) -> f32 {
    (WIDTH + 2.0 * ENTRY) / vx.abs()
}

impl Path {
    /// Where it is `t` steps after leaving `origin`.
    pub fn at(self, (x, y): (f32, f32), t: f32) -> (f32, f32) {
        match self {
            Path::Line { vx, vy } => (x + vx * t, y + vy * t),
            Path::Sweep { vx, dip } => {
                let progress = (t / sweep_span(vx)).min(1.0);
                (x + vx * t, y + dip * (PI * progress).sin())
            }
            Path::Hover { vy, stop, wait } => {
                let down = (stop - y) / vy;
                if t <= down {
                    (x, y + vy * t)
                } else if t <= down + wait {
                    (x, stop)
                } else {
                    (x, stop - vy * (t - down - wait))
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    /// Steps since it came in.
    pub age: u32,
    origin: (f32, f32),
    path: Path,
    /// Marked: drops this when shot down.
    pub carries: Option<Item>,
    fire_timer: u32,
    /// Steps it still flashes after a hit.
    pub flash: u32,
}

impl Enemy {
    fn new(kind: Kind, origin: (f32, f32), path: Path) -> Self {
        Self {
            kind,
            x: origin.0,
            y: origin.1,
            hp: kind.hp(),
            age: 0,
            origin,
            path,
            carries: None,
            fire_timer: 0,
            flash: 0,
        }
    }

    pub fn rect(&self) -> FRect {
        let (w, h) = self.kind.size();
        FRect::centred((self.x, self.y), w, h)
    }

    /// Whether any of it is on the field.
    pub fn on_screen(&self) -> bool {
        self.rect().overlaps(&FRect::new(0.0, 0.0, WIDTH, HEIGHT))
    }

    /// Stopped at its height, between coming down and going back up.
    fn hovering(&self) -> bool {
        match self.path {
            Path::Hover { vy, stop, wait } => {
                let down = (stop - self.origin.1) / vy;
                let t = self.age as f32;
                t > down && t <= down + wait
            }
            _ => false,
        }
    }

    /// Off the field and never coming back.
    fn gone(&self) -> bool {
        let margin = 40.0;
        self.y > HEIGHT + margin
            || self.y < -margin - ENTRY
            || self.x < -margin
            || self.x > WIDTH + margin
    }
}

/// A shot from the ship, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    /// Sideways speed (spread shots fan out).
    pub vx: f32,
}

impl Shot {
    pub fn rect(&self) -> FRect {
        FRect::centred((self.x, self.y), SHOT_W, SHOT_H)
    }
}

/// An enemy bullet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

/// A falling item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub item: Item,
    pub x: f32,
    pub y: f32,
}

/// A burst where something blew up, shown for `POP_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub steps: u32,
    /// A gunship, a boss or the ship.
    pub big: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub x: f32,
    pub y: f32,
    /// Spread level, 0 (one shot) to `MAX_LEVEL`.
    pub level: u32,
    pub shield: bool,
    /// Steps it still blinks and cannot be hit.
    pub invulnerable: u32,
    /// Steps until the next ship comes in (0 while in play).
    pub respawn: u32,
}

impl Ship {
    pub fn pos(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    pub fn in_play(&self) -> bool {
        self.respawn == 0
    }
}

/// A boss's attacks, taken in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attack {
    /// Fans of bullets with even gaps.
    Fan,
    /// Streams of bullets aimed at the ship.
    Stream,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boss {
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: Attack,
    /// Steps since it reached its height (0 while coming down).
    pub sway: u32,
    attack_left: u32,
    volley_timer: u32,
    volleys: u32,
    stream_left: u32,
    stream_timer: u32,
    /// Steps it still flashes after a hit.
    pub flash: u32,
}

impl Boss {
    fn new(d: u32) -> Self {
        let hp = boss_hp(d);
        Self {
            x: WIDTH / 2.0,
            y: -BOSS_H,
            hp,
            max_hp: hp,
            attack: Attack::Fan,
            sway: 0,
            attack_left: ATTACK_STEPS,
            volley_timer: 30,
            volleys: 0,
            stream_left: 0,
            stream_timer: 0,
            flash: 0,
        }
    }

    pub fn rect(&self) -> FRect {
        FRect::centred((self.x, self.y), BOSS_W, BOSS_H)
    }

    /// Still coming down: it cannot be hit and does not fire.
    pub fn entering(&self) -> bool {
        self.y < BOSS_Y
    }

    /// Where its bullets come from.
    fn muzzle(&self) -> (f32, f32) {
        (self.x, self.y + BOSS_H / 2.0)
    }
}

/// Where a stage is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// The script's waves.
    Waves,
    /// The warning before the boss, with the steps left.
    Warning(u32),
    Boss,
    /// The pause after the boss falls, with the steps left.
    Clear(u32),
}

/// What the ground is made of, for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Sea,
    Shore,
    Grass,
    Field,
    Wall,
    Plate,
}

/// Things to hear, drained by [`Field::take_sounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Shot,
    /// An enemy was hit but holds on.
    Hit,
    /// An enemy blew up.
    Explosion,
    PowerUp,
    /// The shield took a hit.
    ShieldHit,
    Bomb,
    BossWarning,
    BossDown,
    /// The ship was lost.
    PlayerHit,
    ExtraLife,
}

/// What a step brought, the most important first: a step that brings two
/// reports the later one in this list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Nothing,
    ExtraLife,
    /// A new stage begins (the stage number is [`Field::stage`]).
    StageStart,
    BossWarning,
    /// The boss fell.
    StageClear,
    /// The ship was lost; the next comes after `RESPAWN_STEPS`.
    ShipLost,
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
    /// Where a dragging finger wants the ship (keys take precedence).
    pub target: Option<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct Field {
    rng: Rng,
    /// The stage in play, 1 first.
    pub stage: u32,
    pub leg: Leg,
    /// Steps into the stage's waves.
    pub clock: u32,
    /// The next cue of the script to come in.
    pub next_cue: usize,
    pub score: u32,
    pub lives: u32,
    pub bombs: u32,
    next_extra: u32,
    pub ship: Ship,
    pub shots: Vec<Shot>,
    pub bullets: Vec<Bullet>,
    pub enemies: Vec<Enemy>,
    /// Enemies waiting to come in, with the steps left.
    pending: Vec<(u32, Enemy)>,
    pub drops: Vec<Drop>,
    pub boss: Option<Boss>,
    pub pops: Vec<Pop>,
    /// Steps a bomb still clears bullets.
    pub bomb_steps: u32,
    /// How far the ground has scrolled.
    pub scroll: f32,
    /// The ground's look: this stage's theme from `theme_from` (in scroll
    /// units) up, the last stage's below.
    theme: u32,
    last_theme: u32,
    theme_from: f32,
    cooldown: u32,
    /// Hits the ship has taken, shielded or not (for tests and records).
    pub hits: u32,
    /// What a bomb between steps brought, reported by the next step.
    queued: Event,
    sounds: Vec<Sound>,
}

impl Field {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::with_seed(seed),
            stage: 1,
            leg: Leg::Waves,
            clock: 0,
            next_cue: 0,
            score: 0,
            lives: START_LIVES,
            bombs: START_BOMBS,
            next_extra: EXTRA_LIFE_EVERY,
            ship: Ship {
                x: SHIP_START.0,
                y: SHIP_START.1,
                level: 0,
                shield: false,
                invulnerable: 0,
                respawn: 0,
            },
            shots: Vec::new(),
            bullets: Vec::new(),
            enemies: Vec::new(),
            pending: Vec::new(),
            drops: Vec::new(),
            boss: None,
            pops: Vec::new(),
            bomb_steps: 0,
            scroll: HEIGHT,
            theme: 0,
            last_theme: 0,
            theme_from: 0.0,
            cooldown: 0,
            hits: 0,
            queued: Event::Nothing,
            sounds: Vec::new(),
        }
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Queue a sound, once per kind per step (`from` is where this step's
    /// sounds start).
    fn sound(&mut self, sound: Sound, from: usize) {
        if !self.sounds[from.min(self.sounds.len())..].contains(&sound) {
            self.sounds.push(sound);
        }
    }

    pub fn difficulty(&self) -> u32 {
        difficulty(self.stage)
    }

    /// Whether the ship can be hit now.
    pub fn vulnerable(&self) -> bool {
        self.ship.in_play() && self.ship.invulnerable == 0 && self.bomb_steps == 0
    }

    /// The ground at tile `column`, world tile `row` (rows count up the
    /// course; screen `y` shows world `scroll - y`).
    pub fn ground_at(&self, column: i32, row: i64) -> Ground {
        let theme = if row as f32 * TILE >= self.theme_from {
            self.theme
        } else {
            self.last_theme
        };
        ground(theme, column, row)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        let from = self.sounds.len();
        self.scroll += SCROLL_SPEED;
        self.tick();
        let mut event = std::mem::replace(&mut self.queued, Event::Nothing);
        event = event.max(self.advance_stage(from));
        self.cooldown = self.cooldown.saturating_sub(1);
        if held.fire {
            self.fire(from);
        }
        self.enemies_fire();
        self.boss_act();
        let (dx, dy) = self.ship_motion(&held);
        let part = 1.0 / SUBSTEPS as f32;
        for k in 1..=SUBSTEPS {
            self.ship.x += dx * part;
            self.ship.y += dy * part;
            for shot in &mut self.shots {
                shot.x += shot.vx * part;
                shot.y -= SHOT_SPEED * part;
            }
            for bullet in &mut self.bullets {
                bullet.x += bullet.vx * part;
                bullet.y += bullet.vy * part;
            }
            let t = k as f32 * part;
            for enemy in &mut self.enemies {
                (enemy.x, enemy.y) = enemy.path.at(enemy.origin, enemy.age as f32 + t);
            }
            for drop in &mut self.drops {
                drop.y += ITEM_SPEED * part;
            }
            event = event.max(self.collide(from));
        }
        for enemy in &mut self.enemies {
            enemy.age += 1;
        }
        self.clean_up();
        if self.bomb_steps > 0 {
            self.bullets.clear();
        }
        event.max(self.check_extra_life(from))
    }

    /// Count down timers; bring in a new ship and waiting enemies.
    fn tick(&mut self) {
        for pop in &mut self.pops {
            pop.steps -= 1;
        }
        self.pops.retain(|p| p.steps > 0);
        for enemy in &mut self.enemies {
            enemy.flash = enemy.flash.saturating_sub(1);
        }
        if let Some(boss) = &mut self.boss {
            boss.flash = boss.flash.saturating_sub(1);
        }
        self.bomb_steps = self.bomb_steps.saturating_sub(1);
        let ship = &mut self.ship;
        ship.invulnerable = ship.invulnerable.saturating_sub(1);
        if ship.respawn > 0 && self.lives > 0 {
            ship.respawn -= 1;
            if ship.respawn == 0 {
                (ship.x, ship.y) = SHIP_START;
                ship.invulnerable = INVULNERABLE_STEPS;
                self.bombs = self.bombs.max(START_BOMBS);
            }
        }
        let mut waiting = std::mem::take(&mut self.pending);
        for (steps, enemy) in &mut waiting {
            *steps = steps.saturating_sub(1);
            if *steps == 0 {
                self.enemies.push(*enemy);
            }
        }
        waiting.retain(|(steps, _)| *steps > 0);
        self.pending = waiting;
    }

    /// Run the stage's script, the warning, the boss and the pause after.
    fn advance_stage(&mut self, from: usize) -> Event {
        match self.leg {
            Leg::Waves => {
                self.clock += 1;
                let script = script(self.stage);
                while let Some(cue) = script.get(self.next_cue).filter(|c| c.at <= self.clock) {
                    self.spawn(cue.wave, cue.drop);
                    self.next_cue += 1;
                }
                let clear = self.enemies.is_empty() && self.pending.is_empty();
                if self.clock >= STAGE_STEPS && (clear || self.clock >= STAGE_STEPS + LINGER_STEPS)
                {
                    self.leg = Leg::Warning(WARNING_STEPS);
                    self.sound(Sound::BossWarning, from);
                    return Event::BossWarning;
                }
            }
            Leg::Warning(steps) if steps > 1 => self.leg = Leg::Warning(steps - 1),
            Leg::Warning(_) => self.start_boss(),
            Leg::Boss => {}
            Leg::Clear(steps) if steps > 1 => self.leg = Leg::Clear(steps - 1),
            Leg::Clear(_) => {
                self.next_stage();
                return Event::StageStart;
            }
        }
        Event::Nothing
    }

    /// Bring the stage's boss in now.
    pub fn start_boss(&mut self) {
        self.boss = Some(Boss::new(self.difficulty()));
        self.leg = Leg::Boss;
    }

    fn next_stage(&mut self) {
        self.stage += 1;
        self.leg = Leg::Waves;
        self.clock = 0;
        self.next_cue = 0;
        self.last_theme = self.theme;
        self.theme = (self.stage - 1) % STAGES.len() as u32;
        self.theme_from = self.scroll;
    }

    /// Bring in a wave; its last enemy carries `drop`.
    pub fn spawn(&mut self, wave: Wave, drop: Option<Item>) {
        let d = self.difficulty();
        let speed = enemy_speed(d);
        let extra = extra_enemies(d);
        let mut group: Vec<(u32, Enemy)> = Vec::new();
        match wave {
            Wave::Column { x, count } => {
                let path = Path::Line {
                    vx: 0.0,
                    vy: DART_SPEED * speed,
                };
                for i in 0..count + extra {
                    group.push((i * COLUMN_DELAY, Enemy::new(Kind::Dart, (x, -ENTRY), path)));
                }
            }
            Wave::Vee { x, arm } => {
                let arm = arm + extra;
                let half = arm as f32 * VEE_DX + 8.0;
                let x = x.clamp(half.min(WIDTH / 2.0), (WIDTH - half).max(WIDTH / 2.0));
                let path = Path::Line {
                    vx: 0.0,
                    vy: DART_SPEED * speed,
                };
                group.push((0, Enemy::new(Kind::Dart, (x, -ENTRY), path)));
                for i in 1..=arm {
                    let (dx, y) = (i as f32 * VEE_DX, -ENTRY - i as f32 * VEE_DY);
                    group.push((0, Enemy::new(Kind::Dart, (x - dx, y), path)));
                    group.push((0, Enemy::new(Kind::Dart, (x + dx, y), path)));
                }
            }
            Wave::Sweep { left, y, count } => {
                let vx = SWEEP_SPEED * speed * if left { 1.0 } else { -1.0 };
                let x = if left { -ENTRY } else { WIDTH + ENTRY };
                let path = Path::Sweep { vx, dip: SWEEP_DIP };
                for i in 0..count + extra {
                    group.push((i * SWEEP_DELAY, Enemy::new(Kind::Sweeper, (x, y), path)));
                }
            }
            Wave::Turrets(xs) => {
                let path = Path::Line {
                    vx: 0.0,
                    vy: SCROLL_SPEED,
                };
                for &x in xs {
                    let mut turret = Enemy::new(Kind::Turret, (x, -ENTRY), path);
                    turret.fire_timer = fire_gap(d) / 2 + self.rng.u32(0..=fire_gap(d) / 2);
                    group.push((0, turret));
                }
            }
            Wave::Gunship { x } => {
                let path = Path::Hover {
                    vy: GUNSHIP_SPEED * speed,
                    stop: GUNSHIP_STOP,
                    wait: GUNSHIP_WAIT,
                };
                let mut gunship = Enemy::new(Kind::Gunship, (x, -ENTRY - 4.0), path);
                gunship.fire_timer = fire_gap(d) / 2;
                group.push((0, gunship));
            }
        }
        if let Some((_, last)) = group.last_mut() {
            last.carries = drop;
        }
        for (delay, enemy) in group {
            if delay == 0 {
                self.enemies.push(enemy);
            } else {
                self.pending.push((delay, enemy));
            }
        }
    }

    /// The ship's move this step, kept inside its bounds.
    fn ship_motion(&self, held: &Held) -> (f32, f32) {
        if !self.ship.in_play() {
            return (0.0, 0.0);
        }
        let axis = |minus: bool, plus: bool| match (minus, plus) {
            (true, false) => -1.0,
            (false, true) => 1.0,
            _ => 0.0,
        };
        let keys = (axis(held.left, held.right), axis(held.up, held.down));
        let (x, y) = self.ship.pos();
        let (dx, dy) = match held.target {
            Some((tx, ty)) if keys == (0.0, 0.0) => (
                (tx - x).clamp(-DRAG_SPEED, DRAG_SPEED),
                (ty - y).clamp(-DRAG_SPEED, DRAG_SPEED),
            ),
            _ => (keys.0 * SHIP_SPEED, keys.1 * SHIP_SPEED),
        };
        (
            (x + dx).clamp(SHIP_LEFT, SHIP_RIGHT) - x,
            (y + dy).clamp(PLAYER_TOP, SHIP_BOTTOM) - y,
        )
    }

    /// A volley when the gun is ready: `1 + 2 * level` shots fanned out.
    fn fire(&mut self, from: usize) {
        if self.cooldown > 0 || !self.ship.in_play() {
            return;
        }
        self.cooldown = FIRE_COOLDOWN;
        let level = self.ship.level as i32;
        for k in -level..=level {
            self.shots.push(Shot {
                x: self.ship.x + k as f32 * 3.0,
                y: self.ship.y - SHIP_H / 2.0,
                vx: k as f32 * SPREAD_DX,
            });
        }
        self.sound(Sound::Shot, from);
    }

    /// Whether a gun at `from` may fire: the ship is in play and not too
    /// close, no bomb is going off, and the gun is on the field.
    fn may_fire(&self, from: (f32, f32)) -> bool {
        self.ship.in_play()
            && self.bomb_steps == 0
            && (0.0..=WIDTH).contains(&from.0)
            && (0.0..=HEIGHT).contains(&from.1)
            && distance(from, self.ship.pos()) >= SAFE_FIRE_DISTANCE
    }

    /// A bullet from `from` at the stage's speed, `turn` radians off the
    /// line to the ship.
    fn aimed(&mut self, from: (f32, f32), turn: f32) {
        let (dx, dy) = (self.ship.x - from.0, self.ship.y - from.1);
        let angle = dx.atan2(dy) + turn;
        self.shoot(from, angle);
    }

    /// A bullet from `from` at the stage's speed, `angle` radians from
    /// straight down (positive to the right).
    fn shoot(&mut self, from: (f32, f32), angle: f32) {
        let speed = bullet_speed(self.difficulty());
        self.bullets.push(Bullet {
            x: from.0,
            y: from.1,
            vx: speed * angle.sin(),
            vy: speed * angle.cos(),
        });
    }

    /// Every enemy whose gun is due fires.
    fn enemies_fire(&mut self) {
        let d = self.difficulty();
        for i in 0..self.enemies.len() {
            let enemy = self.enemies[i];
            let from = (enemy.x, enemy.y);
            match enemy.kind {
                Kind::Dart => {
                    if d >= DART_FIRE_FROM && enemy.age == DART_FIRE_AGE && self.may_fire(from) {
                        self.aimed(from, 0.0);
                    }
                }
                Kind::Sweeper => {
                    let Path::Sweep { vx, .. } = enemy.path else {
                        continue;
                    };
                    let half = (sweep_span(vx) / 2.0) as u32;
                    if d >= SWEEP_FIRE_FROM && enemy.age == half && self.may_fire(from) {
                        self.aimed(from, 0.0);
                    }
                }
                Kind::Gunship | Kind::Turret => {
                    let ready = match enemy.kind {
                        Kind::Gunship => enemy.hovering(),
                        _ => enemy.y < TURRET_FIRE_LINE,
                    };
                    if !ready || !self.may_fire(from) {
                        continue;
                    }
                    let timer = &mut self.enemies[i].fire_timer;
                    *timer = timer.saturating_sub(1);
                    if *timer > 0 {
                        continue;
                    }
                    *timer = fire_gap(d);
                    if enemy.kind == Kind::Gunship {
                        for turn in [-GUNSHIP_SPREAD, 0.0, GUNSHIP_SPREAD] {
                            self.aimed(from, turn);
                        }
                    } else {
                        self.aimed(from, 0.0);
                    }
                }
            }
        }
    }

    /// Move the boss and fire its attack.
    fn boss_act(&mut self) {
        let d = self.difficulty();
        let Some(mut boss) = self.boss else {
            return;
        };
        if boss.entering() {
            boss.y = (boss.y + BOSS_ENTER_SPEED).min(BOSS_Y);
            self.boss = Some(boss);
            return;
        }
        boss.sway += 1;
        boss.x = WIDTH / 2.0 + BOSS_SWAY * (TAU * boss.sway as f32 / BOSS_SWAY_STEPS).sin();
        boss.attack_left = boss.attack_left.saturating_sub(1);
        if boss.attack_left == 0 {
            boss.attack = match boss.attack {
                Attack::Fan => Attack::Stream,
                Attack::Stream => Attack::Fan,
            };
            boss.attack_left = ATTACK_STEPS;
            boss.volley_timer = 30;
            boss.stream_left = 0;
        }
        boss.volley_timer = boss.volley_timer.saturating_sub(1);
        let muzzle = boss.muzzle();
        if boss.volley_timer == 0 {
            boss.volleys += 1;
            match boss.attack {
                Attack::Fan => {
                    boss.volley_timer = fan_gap(d);
                    if self.may_fire(muzzle) {
                        let turn = if boss.volleys.is_multiple_of(2) {
                            0.5
                        } else {
                            0.0
                        };
                        for angle in fan_angles(fan_count(d), turn) {
                            self.shoot(muzzle, angle);
                        }
                    }
                }
                Attack::Stream => {
                    boss.volley_timer = stream_gap(d);
                    boss.stream_left = STREAM_SHOTS;
                    boss.stream_timer = 0;
                }
            }
        }
        if boss.stream_left > 0 {
            boss.stream_timer = boss.stream_timer.saturating_sub(1);
            if boss.stream_timer == 0 {
                boss.stream_left -= 1;
                boss.stream_timer = STREAM_SPACING;
                if self.may_fire(muzzle) {
                    self.aimed(muzzle, 0.0);
                }
            }
        }
        self.boss = Some(boss);
    }

    /// Drop a bomb: clear the bullets, hurt everything on the field. False
    /// (and nothing happens) without bombs or a ship.
    pub fn bomb(&mut self) -> bool {
        if self.bombs == 0 || !self.ship.in_play() || self.lives == 0 {
            return false;
        }
        let from = self.sounds.len();
        self.bombs -= 1;
        self.bomb_steps = BOMB_STEPS;
        self.bullets.clear();
        self.sound(Sound::Bomb, from);
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].on_screen() && self.damage(i, BOMB_DAMAGE, from) {
                continue;
            }
            i += 1;
        }
        if self.boss.is_some_and(|b| !b.entering()) {
            let event = self.hurt_boss(BOMB_BOSS_DAMAGE, from);
            self.queued = self.queued.max(event);
        }
        true
    }

    /// Hit enemy `index` for `amount`; true if it blew up (and is gone).
    fn damage(&mut self, index: usize, amount: u32, from: usize) -> bool {
        let enemy = &mut self.enemies[index];
        enemy.hp = enemy.hp.saturating_sub(amount);
        enemy.flash = FLASH_STEPS;
        if enemy.hp > 0 {
            self.sound(Sound::Hit, from);
            return false;
        }
        let enemy = self.enemies.remove(index);
        self.score += enemy.kind.points();
        self.pops.push(Pop {
            x: enemy.x,
            y: enemy.y,
            steps: POP_STEPS,
            big: enemy.kind == Kind::Gunship,
        });
        if let Some(item) = enemy.carries {
            self.drops.push(Drop {
                item,
                x: enemy.x.clamp(ITEM_SIZE, WIDTH - ITEM_SIZE),
                y: enemy.y,
            });
        }
        self.sound(Sound::Explosion, from);
        true
    }

    /// Hit the boss for `amount`; when it falls the stage is clear.
    fn hurt_boss(&mut self, amount: u32, from: usize) -> Event {
        let Some(boss) = &mut self.boss else {
            return Event::Nothing;
        };
        boss.hp = boss.hp.saturating_sub(amount);
        boss.flash = FLASH_STEPS;
        if boss.hp > 0 {
            self.sound(Sound::Hit, from);
            return Event::Nothing;
        }
        let boss = *boss;
        self.boss = None;
        self.score += boss_points(self.difficulty());
        self.bullets.clear();
        for (dx, dy) in [
            (0.0, 0.0),
            (-20.0, -6.0),
            (20.0, 4.0),
            (-8.0, 10.0),
            (12.0, -10.0),
        ] {
            self.pops.push(Pop {
                x: boss.x + dx,
                y: boss.y + dy,
                steps: POP_STEPS * 2,
                big: true,
            });
        }
        self.drops.push(Drop {
            item: Item::Spread,
            x: boss.x,
            y: boss.y,
        });
        self.leg = Leg::Clear(CLEAR_STEPS);
        self.sound(Sound::BossDown, from);
        Event::StageClear
    }

    /// Everything that meets after a part of a step.
    fn collide(&mut self, from: usize) -> Event {
        let mut event = Event::Nothing;
        let mut i = 0;
        while i < self.shots.len() {
            let rect = self.shots[i].rect();
            if let Some(j) = self.enemies.iter().position(|e| e.rect().overlaps(&rect)) {
                self.shots.remove(i);
                self.damage(j, 1, from);
                continue;
            }
            if self
                .boss
                .is_some_and(|b| !b.entering() && b.rect().overlaps(&rect))
            {
                self.shots.remove(i);
                event = event.max(self.hurt_boss(1, from));
                continue;
            }
            i += 1;
        }
        if !self.ship.in_play() {
            return event;
        }
        let ship = self.ship.pos();
        if let Some(i) = self
            .drops
            .iter()
            .position(|d| distance((d.x, d.y), ship) < PICKUP_DISTANCE)
        {
            let drop = self.drops.remove(i);
            self.collect(drop.item, from);
        }
        if !self.vulnerable() {
            return event;
        }
        let reach = SHIP_HIT + BULLET_R;
        if let Some(i) = self
            .bullets
            .iter()
            .position(|b| distance((b.x, b.y), ship) < reach)
        {
            self.bullets.remove(i);
            return event.max(self.hit_ship(from));
        }
        if let Some(i) = self
            .enemies
            .iter()
            .position(|e| !e.kind.on_ground() && e.rect().touches_circle(ship, SHIP_HIT))
        {
            self.damage(i, RAM_DAMAGE, from);
            return event.max(self.hit_ship(from));
        }
        if self
            .boss
            .is_some_and(|b| b.rect().touches_circle(ship, SHIP_HIT))
        {
            return event.max(self.hit_ship(from));
        }
        event
    }

    /// Take an item.
    fn collect(&mut self, item: Item, from: usize) {
        let ship = &mut self.ship;
        let raised = match item {
            Item::Spread if ship.level < MAX_LEVEL => {
                ship.level += 1;
                true
            }
            Item::Shield if !ship.shield => {
                ship.shield = true;
                true
            }
            Item::Bomb if self.bombs < MAX_BOMBS => {
                self.bombs += 1;
                true
            }
            _ => false,
        };
        if !raised {
            self.score += ITEM_POINTS;
        }
        self.sound(Sound::PowerUp, from);
    }

    /// The ship is hit: the shield takes it, or a life is lost.
    fn hit_ship(&mut self, from: usize) -> Event {
        self.hits += 1;
        let ship = &mut self.ship;
        if ship.shield {
            ship.shield = false;
            ship.invulnerable = SHIELD_GRACE;
            self.sound(Sound::ShieldHit, from);
            return Event::Nothing;
        }
        self.lives = self.lives.saturating_sub(1);
        ship.level = ship.level.saturating_sub(1);
        ship.respawn = RESPAWN_STEPS;
        self.pops.push(Pop {
            x: ship.x,
            y: ship.y,
            steps: POP_STEPS * 2,
            big: true,
        });
        self.bullets.clear();
        self.sound(Sound::PlayerHit, from);
        if self.lives == 0 {
            Event::GameOver
        } else {
            Event::ShipLost
        }
    }

    /// Drop what has left the field.
    fn clean_up(&mut self) {
        let inside = |x: f32, y: f32, margin: f32| {
            (-margin..=WIDTH + margin).contains(&x) && (-margin..=HEIGHT + margin).contains(&y)
        };
        self.shots.retain(|s| inside(s.x, s.y, SHOT_H));
        self.bullets.retain(|b| inside(b.x, b.y, BULLET_R));
        self.drops.retain(|d| d.y < HEIGHT + ITEM_SIZE);
        self.enemies.retain(|e| !e.gone());
    }

    fn check_extra_life(&mut self, from: usize) -> Event {
        if self.score < self.next_extra {
            return Event::Nothing;
        }
        self.next_extra += EXTRA_LIFE_EVERY;
        self.lives = (self.lives + 1).min(MAX_LIVES);
        self.sound(Sound::ExtraLife, from);
        Event::ExtraLife
    }
}

/// The angles of a fan of `count` bullets spread evenly over `FAN_ANGLE`
/// round straight down, turned by `turn` gaps.
pub fn fan_angles(count: u32, turn: f32) -> Vec<f32> {
    let gap = FAN_ANGLE / (count - 1) as f32;
    (0..count)
        .map(|i| -FAN_ANGLE / 2.0 + (i as f32 + turn) * gap)
        .collect()
}

/// A number in 0..1 from a grid point and a salt, the same every time.
fn hash(x: i64, y: i64, salt: u64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth value noise in 0..1 over cells of `CELL` tiles.
fn noise(column: i32, row: i64, salt: u64) -> f32 {
    const CELL: i64 = 6;
    let (cx, cy) = ((column as i64).div_euclid(CELL), row.div_euclid(CELL));
    let fx = (column as i64).rem_euclid(CELL) as f32 / CELL as f32;
    let fy = row.rem_euclid(CELL) as f32 / CELL as f32;
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (ease(fx), ease(fy));
    let corner = |dx: i64, dy: i64| hash(cx + dx, cy + dy, salt);
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * sx;
    let bottom = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// The ground of a stage's theme (0 islands, 1 farmland, 2 fortress) at a
/// tile; the same every time.
pub fn ground(theme: u32, column: i32, row: i64) -> Ground {
    let n = noise(column, row, (theme % 3) as u64 + 1);
    match theme % 3 {
        0 => match n {
            n if n > 0.66 => Ground::Grass,
            n if n > 0.6 => Ground::Shore,
            _ => Ground::Sea,
        },
        1 => match n {
            n if n < 0.28 => Ground::Sea,
            n if n < 0.34 => Ground::Shore,
            n if n < 0.62 => Ground::Grass,
            _ => Ground::Field,
        },
        _ => match n {
            n if n < 0.32 => Ground::Sea,
            n if n < 0.4 => Ground::Wall,
            _ => Ground::Plate,
        },
    }
}

#[cfg(test)]
mod tests;
