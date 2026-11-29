//! Skyfire screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses, drags and
//! releases act through [`Game::handle`]; frames come out on a [`Canvas`].

use crate::sprites::{BOMB_ICON, BOSS_HALF, BURST, DART, GUNSHIP, SHIP, SWEEPER, TURRET};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, label, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use skyfire_core::{
    BOMB_STEPS, BULLET_R, Enemy, Event as FieldEvent, FRect, Field, Ground, HEIGHT as FIELD_H,
    Held, ITEM_SIZE, Item, Kind, PLAYER_TOP, PX, SHIP_BOTTOM, SHIP_LEFT, SHIP_RIGHT, SHIP_START,
    Sound, TILE, WIDTH as FIELD_W,
};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "skyfire.best";
/// Banners ("STAGE 2", "WARNING") show this many steps.
pub const BANNER_STEPS: u64 = 120;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

const SHIP_COLOR: Rgb = WHITE;
const SHIP_ACCENT: Rgb = (60, 188, 252);
const DART_COLOR: Rgb = RED;
const SWEEPER_COLOR: Rgb = (216, 0, 204);
const GUNSHIP_COLOR: Rgb = (188, 188, 188);
const TURRET_COLOR: Rgb = (248, 120, 88);
const TURRET_PAD: Rgb = (40, 40, 48);
const BOSS_COLOR: Rgb = (152, 120, 248);
/// Marked enemies, which drop an item.
const MARKED_COLOR: Rgb = GOLD;
const ACCENT: Rgb = (252, 252, 160);
const SHOT_COLOR: Rgb = (252, 236, 120);
const BULLET_COLOR: Rgb = (252, 116, 180);
const SHIELD_COLOR: Rgb = (60, 188, 252);

/// The ground's colours, dark so everything flying shows up on it.
fn ground_color(ground: Ground) -> Rgb {
    match ground {
        Ground::Sea => (16, 40, 116),
        Ground::Shore => (160, 124, 64),
        Ground::Grass => (20, 96, 36),
        Ground::Field => (104, 76, 24),
        Ground::Wall => (56, 56, 72),
        Ground::Plate => (84, 88, 104),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Fire (also starts a game).
    Fire,
    Bomb,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Shot => "shot",
        Sound::Hit => "hit",
        Sound::Explosion => "explosion",
        Sound::PowerUp => "powerup",
        Sound::ShieldHit => "shield",
        Sound::Bomb => "bomb",
        Sound::BossWarning => "warning",
        Sound::BossDown => "bossdown",
        Sound::PlayerHit => "playerhit",
        Sound::ExtraLife => "life",
    }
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
    /// Where a finger or mouse button held down is now.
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
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST (if shown), STAGE and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE and BOMB.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }

    fn rect(&self, r: FRect) -> Rect {
        let (x, y) = self.to_canvas((r.x, r.y));
        Rect::new(x, y, r.w.round() as i32, r.h.round() as i32)
    }
}

/// Sideways: scores and help left of the field, PAUSE and a big BOMB
/// button right of it for the right thumb.
pub fn landscape() -> Layout {
    Layout {
        size: (560, 336),
        field: (160, 8),
        title_pos: Some((484, 22)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 12, 144, 44)),
            ("BEST", Rect::new(4, 64, 144, 44)),
            ("STAGE", Rect::new(4, 116, 70, 44)),
            ("LIVES", Rect::new(78, 116, 70, 44)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(412, 64, 144, 44)),
            Button::new("bomb", "BOMB", Rect::new(412, 120, 144, 208)),
        ],
        help: &[
            "ARROWS, WASD: MOVE",
            "SPACE, J: FIRE",
            "B, K: BOMB",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "ENTER: START",
            "",
            "TOUCH: DRAG TO FLY,",
            "FIRES WHILE HELD",
        ],
        help_pos: (8, 176),
    }
}

/// Upright: scores on top, the field, a wide BOMB button under it.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 460),
        field: (8, 60),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 6, 100, 44)),
            ("STAGE", Rect::new(108, 6, 48, 44)),
            ("LIVES", Rect::new(160, 6, 40, 44)),
        ],
        buttons: vec![
            Button::new("pause", "II", Rect::new(204, 6, 48, 44)),
            Button::new("bomb", "BOMB", Rect::new(8, 392, 240, 60)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// A finger (or mouse button) flying the ship: the ship follows the
/// finger's motion from where both were when it went down.
#[derive(Clone, Copy, Debug)]
struct Drag {
    id: PointerId,
    /// Where the finger went down (moved along when the ship meets an
    /// edge, so turning back moves it at once).
    start: (i32, i32),
    pos: (i32, i32),
    /// Where the ship was then.
    ship: (f32, f32),
}

impl Drag {
    fn target(&self) -> (f32, f32) {
        (
            self.ship.0 + (self.pos.0 - self.start.0) as f32,
            self.ship.1 + (self.pos.1 - self.start.1) as f32,
        )
    }
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// A bomb press waiting for the next step.
    bomb_queued: bool,
    over_step: u64,
    drags: Vec<Drag>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            seed,
            sounds: Vec::new(),
            bomb_queued: false,
            over_step: 0,
            drags: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus the latest finger flying the ship
    /// (which also fires).
    pub fn held(&self, keys: Held) -> Held {
        Held {
            fire: keys.fire || !self.drags.is_empty(),
            target: self.drags.last().map(Drag::target),
            ..keys
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        if std::mem::take(&mut self.bomb_queued) {
            self.field.bomb();
        }
        let event = self.field.step(self.held(keys));
        if !self.field.ship.in_play() {
            // The next ship comes in at the start: fingers fly it from there.
            for drag in &mut self.drags {
                drag.start = drag.pos;
                drag.ship = SHIP_START;
            }
        }
        let over = event == FieldEvent::GameOver;
        let sounds = self.field.take_sounds();
        // The game over tune stands in for the last ship's crash.
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::PlayerHit));
        self.sounds.extend(sounds.map(sound_name));
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::ExtraLife => self.show("EXTRA SHIP".to_string()),
            FieldEvent::StageStart => self.show(format!("STAGE {}", self.field.stage)),
            FieldEvent::BossWarning => self.show("WARNING".to_string()),
            FieldEvent::StageClear => self.show("STAGE CLEAR".to_string()),
            FieldEvent::ShipLost => self.show("SHIP DOWN".to_string()),
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        match event {
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => {
                self.sound_on = !self.sound_on;
                if self.sound_on {
                    self.sounds.push("start"); // a chime to show it is on
                }
            }
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Bomb) => self.bomb_queued = self.phase == Phase::Playing,
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.drags.retain(|d| d.id != id);
                match button_at(&layout.buttons, pos) {
                    Some("pause") => self.toggle_pause(),
                    Some("bomb") if self.phase == Phase::Playing => self.bomb_queued = true,
                    _ if self.phase != Phase::Playing => self.go(),
                    _ => self.drags.push(Drag {
                        id,
                        start: pos,
                        pos,
                        ship: self.field.ship.pos(),
                    }),
                }
            }
            Event::Move { id, pos } => {
                if let Some(drag) = self.drags.iter_mut().find(|d| d.id == id) {
                    drag.pos = pos;
                    // Past an edge the ship waits there; keep the finger's
                    // offset from that edge so turning back works at once.
                    let (x, y) = drag.target();
                    drag.ship.0 += x.clamp(SHIP_LEFT, SHIP_RIGHT) - x;
                    drag.ship.1 += y.clamp(PLAYER_TOP, SHIP_BOTTOM) - y;
                }
            }
            Event::Release { id } => self.drags.retain(|d| d.id != id),
        }
        Outcome::Continue
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.field = Field::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.show("STAGE 1".to_string());
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.drags.clear();
            self.bomb_queued = false;
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.drags.clear();
        self.sounds.push("over");
        if self.field.score > self.best {
            self.best = self.field.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        if let Some(pos) = layout.title_pos {
            title(canvas, "SKYFIRE", pos, GOLD, 3);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score,
                "BEST" => self.best,
                "STAGE" => self.field.stage,
                _ => self.field.lives,
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value.to_string(), (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            self.draw_button(canvas, button);
        }
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// PAUSE, or BOMB with the bombs left under its name.
    fn draw_button(&self, canvas: &mut Canvas, button: &Button) {
        let rect = button.rect;
        draw_box(canvas, rect, None);
        let (x, y) = center(rect);
        if button.action != "bomb" {
            let text = match (button.action, self.phase) {
                ("pause", Phase::Paused) if button.label == "II" => ">",
                ("pause", Phase::Paused) => "GO ON",
                _ => button.label,
            };
            centered(canvas, text, (x, y), WHITE, 2);
            return;
        }
        let bombs = self.field.bombs as i32;
        let color = if bombs > 0 { WHITE } else { DIM };
        centered(canvas, button.label, (x, y - 9), color, 2);
        let width = bombs * 12 - 4;
        let px = PX as i32;
        for i in 0..bombs {
            let at = (x - width / 2 + i * 12, y + 4);
            sprite(canvas, &BOMB_ICON, at, (GOLD, RED), px, rect);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(area.x - 4, area.y - 4, area.w + 8, area.h + 8),
            None,
        );
        canvas.fill_rect(area, BACKGROUND);
        self.draw_ground(canvas, layout);
        let field = &self.field;
        let px = PX as i32;
        let ground = field.enemies.iter().filter(|e| e.kind.on_ground());
        for enemy in ground {
            self.draw_enemy(canvas, layout, enemy);
        }
        for drop in &field.drops {
            draw_item(canvas, area, drop.item, layout.to_canvas((drop.x, drop.y)));
        }
        for enemy in field.enemies.iter().filter(|e| !e.kind.on_ground()) {
            self.draw_enemy(canvas, layout, enemy);
        }
        if let Some(boss) = &field.boss {
            let color = if boss.flash > 0 { WHITE } else { BOSS_COLOR };
            let at = layout.to_canvas((boss.rect().x, boss.rect().y));
            mirrored(canvas, &BOSS_HALF, at, (color, RED), px, area);
        }
        for shot in &field.shots {
            fill_clipped(canvas, layout.rect(shot.rect()), area, SHOT_COLOR);
        }
        self.draw_ship(canvas, layout);
        for bullet in &field.bullets {
            let (x, y) = layout.to_canvas((bullet.x, bullet.y));
            let r = BULLET_R as i32;
            let outer = Rect::new(x - r, y - r, 2 * r, 2 * r);
            fill_clipped(canvas, outer, area, BULLET_COLOR);
            fill_clipped(canvas, Rect::new(x - 1, y - 1, 2, 2), area, WHITE);
        }
        for pop in &field.pops {
            let scale = if pop.big { 2 * px } else { px };
            let half = 4 * scale;
            let at = layout.to_canvas((pop.x, pop.y));
            let colors = if (pop.steps / 3).is_multiple_of(2) {
                (GOLD, WHITE)
            } else {
                (RED, GOLD)
            };
            sprite(
                canvas,
                &BURST,
                (at.0 - half, at.1 - half),
                colors,
                scale,
                area,
            );
        }
        if field.bomb_steps > 0 {
            // A ring of fire spreading out from the ship.
            let radius = ((BOMB_STEPS - field.bomb_steps) * 8) as i32;
            let (x, y) = layout.to_canvas(field.ship.pos());
            let ring = Rect::new(x - radius, y - radius, 2 * radius, 2 * radius);
            outline_clipped(canvas, ring, area, GOLD, 3);
        }
        self.draw_status(canvas, layout);
    }

    /// The ground scrolling down: one tile at a time, with a little detail.
    fn draw_ground(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let tile = TILE as i64;
        let scroll = self.field.scroll.floor() as i64;
        let first = (scroll - FIELD_H as i64).div_euclid(tile);
        let last = scroll.div_euclid(tile);
        let t = tile as i32;
        for row in first..=last {
            let y = area.y + (scroll - (row + 1) * tile) as i32;
            for column in 0..(FIELD_W / TILE) as i32 {
                let ground = self.field.ground_at(column, row);
                let rect = Rect::new(area.x + column * t, y, t, t);
                fill_clipped(canvas, rect, area, ground_color(ground));
                let speck = (column as i64 * 7 + row * 13).rem_euclid(11);
                let detail = match ground {
                    // A glint on the water.
                    Ground::Sea if speck == 0 => Some(Rect::new(rect.x + 1, rect.y + 3, 4, 1)),
                    // Rows of crops.
                    Ground::Field => {
                        Some(Rect::new(rect.x, rect.y + 2 + (row & 1) as i32 * 3, t, 1))
                    }
                    // Rivets on the plates.
                    Ground::Plate if speck % 3 == 0 => {
                        Some(Rect::new(rect.x + 1, rect.y + 1, 1, 1))
                    }
                    Ground::Grass if speck == 3 => Some(Rect::new(rect.x + 3, rect.y + 2, 2, 2)),
                    _ => None,
                };
                if let Some(detail) = detail {
                    let color = sandbox_ui::widgets::shade(ground_color(ground), 0.25);
                    fill_clipped(canvas, detail, area, color);
                }
            }
        }
    }

    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy) {
        let area = layout.field_rect();
        let px = PX as i32;
        let rect = enemy.rect();
        let at = layout.to_canvas((rect.x, rect.y));
        let body = match (enemy.kind, enemy.carries) {
            _ if enemy.flash > 0 => WHITE,
            (_, Some(_)) => MARKED_COLOR,
            (Kind::Dart, None) => DART_COLOR,
            (Kind::Sweeper, None) => SWEEPER_COLOR,
            (Kind::Gunship, None) => GUNSHIP_COLOR,
            (Kind::Turret, None) => TURRET_COLOR,
        };
        let rows: &[&str] = match enemy.kind {
            Kind::Dart => &DART,
            Kind::Sweeper => &SWEEPER,
            Kind::Gunship => &GUNSHIP,
            Kind::Turret => &TURRET,
        };
        if enemy.kind == Kind::Turret {
            // A concrete pad, then the barrel pointing at the ship.
            let pad = Rect::new(at.0 - 2, at.1 - 2, rect.w as i32 + 4, rect.h as i32 + 4);
            fill_clipped(canvas, pad, area, TURRET_PAD);
            sprite(canvas, rows, at, (body, ACCENT), px, area);
            let ship = self.field.ship.pos();
            let (dx, dy) = (ship.0 - enemy.x, ship.1 - enemy.y);
            let length = dx.hypot(dy).max(1.0);
            for reach in [5.0, 7.0, 9.0] {
                let point = (enemy.x + dx / length * reach, enemy.y + dy / length * reach);
                let (x, y) = layout.to_canvas(point);
                fill_clipped(canvas, Rect::new(x - 1, y - 1, 2, 2), area, ACCENT);
            }
            return;
        }
        sprite(canvas, rows, at, (body, ACCENT), px, area);
    }

    fn draw_ship(&self, canvas: &mut Canvas, layout: &Layout) {
        let ship = &self.field.ship;
        let blinking = ship.invulnerable > 0 && (self.steps / 4).is_multiple_of(2);
        if !ship.in_play() || blinking || self.phase == Phase::Over {
            return;
        }
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(ship.pos());
        let px = PX as i32;
        sprite(
            canvas,
            &SHIP,
            (x - 8, y - 8),
            (SHIP_COLOR, SHIP_ACCENT),
            px,
            area,
        );
        // The engine's flame flickers.
        let flame = if (self.steps / 3).is_multiple_of(2) {
            GOLD
        } else {
            RED
        };
        fill_clipped(canvas, Rect::new(x - 1, y + 8, 2, 3), area, flame);
        if ship.shield {
            let ring = Rect::new(x - 12, y - 12, 24, 24);
            let color = if (self.steps / 8).is_multiple_of(2) {
                SHIELD_COLOR
            } else {
                WHITE
            };
            outline_clipped(canvas, ring, area, color, 1);
        }
    }

    /// The boss's health bar on top, the spread level at the bottom.
    fn draw_status(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        if let Some(boss) = &self.field.boss {
            let bar = Rect::new(area.x + 40, area.y + 4, area.w - 48, 6);
            label(canvas, "BOSS", (area.x + 6, area.y + 3), WHITE, 1);
            canvas.fill_rect(bar, BLACK);
            canvas.outline(bar, WHITE, 1);
            let inner = bar.w - 2;
            let filled = (inner as u64 * boss.hp as u64 / boss.max_hp.max(1) as u64) as i32;
            canvas.fill_rect(Rect::new(bar.x + 1, bar.y + 1, filled, 4), RED);
        }
        let bottom = area.y + area.h - 10;
        label(canvas, "PWR", (area.x + 4, bottom), WHITE, 1);
        for level in 0..skyfire_core::MAX_LEVEL {
            let lit = level < self.field.ship.level;
            let pip = Rect::new(area.x + 24 + level as i32 * 7, bottom, 5, 7);
            canvas.fill_rect(pip, if lit { GOLD } else { DIM });
        }
        if self.field.ship.shield {
            label(canvas, "SHIELD", (area.x + 50, bottom), SHIELD_COLOR, 1);
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", (area.x + area.w - 58, bottom), DIM, 1);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => {
                self.draw_legend(canvas, layout);
                vec![
                    ("SKYFIRE", GOLD),
                    ("TAP OR SPACE", WHITE),
                    (best.as_str(), DIM),
                ]
            }
            Phase::Paused => vec![("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
            Phase::Over => {
                let mut lines = vec![("GAME OVER", GOLD), (score.as_str(), WHITE)];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push(("TAP TO PLAY", DIM));
                lines
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, _)) = banner {
                    let warning = text == "WARNING";
                    if !warning || (self.steps / 10).is_multiple_of(2) {
                        let color = if warning { RED } else { GOLD };
                        centered(canvas, text, (middle, area.y + 110), color, 2);
                    }
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(area.x + 16, area.y + 100 - height / 2, area.w - 32, height);
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// What the items do, under the ready box.
    fn draw_legend(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let x = area.x + area.w / 2 - 56;
        let mut y = area.y + 176;
        let px = PX as i32;
        sprite(canvas, &DART, (x - 2, y), (MARKED_COLOR, ACCENT), px, area);
        label(canvas, "GOLD ONES DROP", (x + 22, y + 3), WHITE, 1);
        y += 24;
        for (item, text) in [
            (Item::Spread, "WIDER SHOT"),
            (Item::Shield, "TAKES A HIT"),
            (Item::Bomb, "ONE MORE BOMB"),
        ] {
            let half = ITEM_SIZE as i32 / 2;
            draw_item(canvas, area, item, (x + half, y + half));
            label(canvas, text, (x + 22, y + 3), WHITE, 1);
            y += 20;
        }
    }
}

/// An item centred on `(cx, cy)`: a lit box with its letter.
fn draw_item(canvas: &mut Canvas, area: Rect, item: Item, (cx, cy): (i32, i32)) {
    let (letter, color) = item_look(item);
    let size = ITEM_SIZE as i32;
    let rect = Rect::new(cx - size / 2, cy - size / 2, size, size);
    if !overlaps(rect, area) {
        return;
    }
    fill_clipped(canvas, rect, area, color);
    outline_clipped(canvas, rect, area, WHITE, 1);
    centered(canvas, letter, (cx, cy), BLACK, 1);
}

/// An item's letter and colour.
pub fn item_look(item: Item) -> (&'static str, Rgb) {
    match item {
        Item::Spread => ("P", RED),
        Item::Shield => ("S", SHIELD_COLOR),
        Item::Bomb => ("B", GOLD),
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// Fill the part of `rect` inside `area`.
fn fill_clipped(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb) {
    let x0 = rect.x.max(area.x);
    let y0 = rect.y.max(area.y);
    let x1 = (rect.x + rect.w).min(area.x + area.w);
    let y1 = (rect.y + rect.h).min(area.y + area.h);
    if x0 < x1 && y0 < y1 {
        canvas.fill_rect(Rect::new(x0, y0, x1 - x0, y1 - y0), color);
    }
}

/// A `width`-pixel border inside `rect`, clipped to `area`.
fn outline_clipped(canvas: &mut Canvas, rect: Rect, area: Rect, color: Rgb, width: i32) {
    let w = width;
    fill_clipped(canvas, Rect::new(rect.x, rect.y, rect.w, w), area, color);
    fill_clipped(
        canvas,
        Rect::new(rect.x, rect.y + rect.h - w, rect.w, w),
        area,
        color,
    );
    fill_clipped(canvas, Rect::new(rect.x, rect.y, w, rect.h), area, color);
    fill_clipped(
        canvas,
        Rect::new(rect.x + rect.w - w, rect.y, w, rect.h),
        area,
        color,
    );
}

/// Draw `rows` with its top-left at `(x, y)`, each cell `scale` pixels,
/// `#` in the body colour and `o` in the accent, clipped to `area`.
fn sprite(
    canvas: &mut Canvas,
    rows: &[&str],
    (x, y): (i32, i32),
    (body, accent): (Rgb, Rgb),
    scale: i32,
    area: Rect,
) {
    for (r, line) in rows.iter().enumerate() {
        for (c, cell) in line.bytes().enumerate() {
            let color = match cell {
                b'#' => body,
                b'o' => accent,
                _ => continue,
            };
            let rect = Rect::new(x + c as i32 * scale, y + r as i32 * scale, scale, scale);
            fill_clipped(canvas, rect, area, color);
        }
    }
}

/// Draw a sprite from its left half, the right half mirrored.
fn mirrored(
    canvas: &mut Canvas,
    half: &[&str],
    at: (i32, i32),
    colors: (Rgb, Rgb),
    scale: i32,
    area: Rect,
) {
    let rows: Vec<String> = half
        .iter()
        .map(|row| row.chars().chain(row.chars().rev()).collect())
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    sprite(canvas, &rows, at, colors, scale, area);
}

#[cfg(test)]
mod tests;
