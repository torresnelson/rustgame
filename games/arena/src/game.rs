//! Arena screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] takes the [`Keys`] held; presses, slides and
//! releases of fingers and the mouse act through [`Game::handle`]; frames
//! come out on a [`Canvas`].

use arena_core::{
    Arena, Enemy, Event as ArenaEvent, Finger, GATE_WIDTH, Gate, HEIGHT as FLOOR_H, Input, Kind,
    PILLARS, PLAYER_RADIUS, Pickup, Power, STICK_RADIUS, Sound, Vec2, WIDTH as FLOOR_W, dir8,
    sticks,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BACKGROUND, DIM, GOLD, GREEN, RED, WHITE, center, centered, draw_box, draw_button, draw_tile,
    fill_disc, label, shade,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, button_at};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "arena.best";
/// Banners ("WAVE 2", "RAPID FIRE") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;
/// The walls' thickness around the floor.
pub const WALL: i32 = 8;
/// Pickups blink for this many steps before they fade.
const PICKUP_BLINK: u32 = 120;
/// Power-up labels blink for this many steps before they run out.
const POWER_BLINK: u32 = 120;

const ROBOT: Rgb = (188, 188, 188);
const VISOR: Rgb = (60, 188, 252);
const BRICK: Rgb = (88, 72, 140);
const MORTAR: Rgb = (36, 28, 64);
const PILLAR: Rgb = (124, 108, 172);
const FLOOR_DOT: Rgb = (28, 28, 56);
const SLIME: Rgb = (0, 184, 0);
const DRONE: Rgb = (0, 88, 248);
const BLOB: Rgb = (216, 0, 204);
const TURRET: Rgb = (248, 120, 88);
const ARMOUR: Rgb = (124, 124, 124);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Enter or space: start, go on, play again.
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// Keys held during a step: WASD walk, the arrows aim and fire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub aim_up: bool,
    pub aim_down: bool,
    pub aim_left: bool,
    pub aim_right: bool,
}

impl Keys {
    /// The walk and aim the keys ask for, in 8 directions.
    pub fn input(self) -> Input {
        let aim = dir8(self.aim_up, self.aim_down, self.aim_left, self.aim_right);
        Input {
            mv: dir8(self.up, self.down, self.left, self.right),
            aim: (aim != Vec2::ZERO).then_some(aim),
        }
    }
}

/// The sound (in `sounds::sounds`) for something in the arena.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Shot => "shot",
        Sound::Hit => "hit",
        Sound::Death => "death",
        Sound::Split => "split",
        Sound::EnemyShot => "enemy_shot",
        Sound::Pickup => "pickup",
        Sound::Life => "life",
        Sound::PlayerHit => "player_hit",
        Sound::Wave => "wave",
        Sound::Clear => "clear",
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
    /// Top-left of the floor.
    pub field: (i32, i32),
    /// SCORE, BEST (if shown), LIVES, WAVE and MULTI.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// Free space for the thumbs, with a hint: MOVE on the left, AIM on
    /// the right (a thumb may land anywhere in its half).
    pub pads: [(&'static str, Rect); 2],
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FLOOR_W as i32, FLOOR_H as i32)
    }

    /// The walls around the floor.
    pub fn frame(&self) -> Rect {
        let field = self.field_rect();
        Rect::new(
            field.x - WALL,
            field.y - WALL,
            field.w + 2 * WALL,
            field.h + 2 * WALL,
        )
    }

    /// A floor point in whole canvas pixels.
    pub fn to_canvas(&self, point: Vec2) -> (i32, i32) {
        (
            self.field.0 + point.x.floor() as i32,
            self.field.1 + point.y.floor() as i32,
        )
    }

    /// A floor point in canvas pixels, unrounded (for discs).
    fn to_canvas_f(&self, point: Vec2) -> (f32, f32) {
        (self.field.0 as f32 + point.x, self.field.1 as f32 + point.y)
    }

    /// A canvas pixel's centre on the floor.
    pub fn to_floor(&self, (x, y): (i32, i32)) -> Vec2 {
        Vec2::new(
            (x - self.field.0) as f32 + 0.5,
            (y - self.field.1) as f32 + 0.5,
        )
    }

    /// Fingers landing left of this move, right of it aim.
    pub fn split_x(&self) -> f32 {
        self.size.0 as f32 / 2.0
    }
}

/// Wide screens: the arena in the middle; a thumb on either side of it
/// (or anywhere in that half) works that stick.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 320),
        field: (152, 32),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 24, 132, 44)),
            ("LIVES", Rect::new(4, 76, 132, 44)),
            ("BEST", Rect::new(504, 24, 132, 44)),
            ("WAVE", Rect::new(504, 76, 80, 44)),
            ("MULTI", Rect::new(504, 128, 132, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(588, 76, 48, 44))],
        help: &[
            "WASD: MOVE",
            "ARROWS: FIRE",
            "MOUSE: AIM",
            "P: PAUSE",
            "M: SOUND",
        ],
        help_pos: (8, 132),
        pads: [
            ("MOVE", Rect::new(4, 200, 132, 112)),
            ("AIM", Rect::new(504, 184, 132, 128)),
        ],
    }
}

/// Upright phones: the stats on top, the arena under them and the lower
/// part free for the two thumbs.
pub fn portrait() -> Layout {
    Layout {
        size: (376, 640),
        field: (20, 72),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 116, 44)),
            ("WAVE", Rect::new(124, 8, 64, 44)),
            ("LIVES", Rect::new(192, 8, 60, 44)),
            ("MULTI", Rect::new(256, 8, 60, 44)),
        ],
        buttons: vec![Button::new("pause", "II", Rect::new(320, 8, 52, 44))],
        help: &[],
        help_pos: (0, 0),
        pads: [
            ("MOVE", Rect::new(4, 348, 180, 288)),
            ("AIM", Rect::new(192, 348, 180, 288)),
        ],
    }
}

/// A finger on the screen, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Touch {
    id: PointerId,
    start: (i32, i32),
    at: (i32, i32),
}

fn point((x, y): (i32, i32)) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub arena: Arena,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// A message over the floor until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    /// Fingers down, oldest first.
    touches: Vec<Touch>,
    /// Where the left mouse button is held, if it is.
    mouse: Option<(i32, i32)>,
    /// Seeds each new arena, so every game differs but tests repeat.
    seed: u64,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        Self {
            web,
            phase: Phase::Ready,
            arena: Arena::new(seed),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            sounds: Vec::new(),
            over_step: 0,
            touches: Vec::new(),
            mouse: None,
            seed,
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// The fingers as the rules see them.
    fn fingers(&self) -> Vec<Finger> {
        self.touches
            .iter()
            .map(|touch| Finger {
                start: point(touch.start),
                at: point(touch.at),
            })
            .collect()
    }

    /// What the player asks for: the keys where held, else the thumbsticks,
    /// else the mouse aiming at the cursor.
    pub fn input(&self, keys: Keys, layout: &Layout) -> Input {
        let touch = sticks(&self.fingers(), layout.split_x()).input();
        let mouse = Input {
            mv: Vec2::ZERO,
            aim: self
                .mouse
                .map(|pos| layout.to_floor(pos) - self.arena.player.pos)
                .filter(|aim| aim.length() > 1.0),
        };
        keys.input().or(touch).or(mouse)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Keys, layout: &Layout) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let until = self.steps + BANNER_STEPS;
        let event = self.arena.step(self.input(keys, layout));
        let over = event == ArenaEvent::GameOver;
        for sound in self.arena.take_sounds() {
            // The game over tune stands in for the last hit.
            if !(over && sound == Sound::PlayerHit) {
                self.sounds.push(sound_name(sound));
            }
        }
        let text = match event {
            ArenaEvent::Nothing | ArenaEvent::Hit => None,
            ArenaEvent::Power(Power::Rapid) => Some("RAPID FIRE".to_string()),
            ArenaEvent::Power(Power::Triple) => Some("TRIPLE SHOT".to_string()),
            ArenaEvent::Power(Power::Life) | ArenaEvent::ExtraLife => {
                Some("EXTRA LIFE".to_string())
            }
            ArenaEvent::Wave => Some(format!("WAVE {}", self.arena.wave)),
            ArenaEvent::Clear => Some("WAVE CLEAR".to_string()),
            ArenaEvent::GameOver => return self.finish(),
        };
        if let Some(text) = text {
            self.banner = Some((text, until));
        }
        Outcome::Continue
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
            Event::Key(Key::Start) => self.go(),
            Event::Press { id, pos } => {
                if button_at(&layout.buttons, pos) == Some("pause") {
                    self.toggle_pause();
                } else if self.phase != Phase::Playing {
                    // The tap that starts holds nothing.
                    self.go();
                } else {
                    match id {
                        PointerId::Touch(_) => {
                            self.touches.retain(|touch| touch.id != id);
                            self.touches.push(Touch {
                                id,
                                start: pos,
                                at: pos,
                            });
                        }
                        PointerId::MouseLeft => self.mouse = Some(pos),
                        PointerId::MouseRight => {}
                    }
                }
            }
            Event::Move { id, pos } => {
                if let Some(touch) = self.touches.iter_mut().find(|touch| touch.id == id) {
                    touch.at = pos;
                }
                if id == PointerId::MouseLeft && self.mouse.is_some() {
                    self.mouse = Some(pos);
                }
            }
            Event::Release { id } => {
                self.touches.retain(|touch| touch.id != id);
                if id == PointerId::MouseLeft {
                    self.mouse = None;
                }
            }
        }
        Outcome::Continue
    }

    /// Enter, space or a tap: start, go on from a pause, or play again.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.arena = Arena::new(self.seed);
                self.new_best = false;
                self.begin();
            }
            Phase::Over => {}
        }
    }

    fn begin(&mut self) {
        self.phase = Phase::Playing;
        self.banner = None;
        self.sounds.push("start");
    }

    /// P or the PAUSE button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down, and let go of everything.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.sounds.push("pause");
        }
        self.touches.clear();
        self.mouse = None;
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
        if self.arena.score > self.best {
            self.best = self.arena.score;
            self.new_best = true;
        }
        Outcome::Quit
    }

    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banner = None;
        self.touches.clear();
        self.mouse = None;
        self.sounds.push("over");
        if self.arena.score > self.best {
            self.best = self.arena.score;
            self.new_best = true;
            return Outcome::Save;
        }
        Outcome::Continue
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let arena = &self.arena;
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => arena.score.to_string(),
                "BEST" => self.best.to_string(),
                "LIVES" => arena.lives.to_string(),
                "WAVE" => arena.wave.to_string(),
                _ => format!("X{}", arena.multiplier()),
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            let lit = self.phase == Phase::Paused;
            draw_button(canvas, button, if lit { GOLD } else { WHITE });
        }
        for (name, rect) in layout.pads {
            let (x, y) = center(rect);
            ring(canvas, (x as f32, y as f32), STICK_RADIUS, FLOOR_DOT);
            centered(canvas, name, (x, y), DIM, 1);
        }
        self.draw_arena(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_sticks(canvas, layout);
        }
        self.draw_message(canvas, layout);
    }

    fn draw_arena(&self, canvas: &mut Canvas, layout: &Layout) {
        let arena = &self.arena;
        draw_walls(canvas, layout);
        for warning in &arena.warnings {
            let lit = (warning.timer / 5).is_multiple_of(2);
            let color = if lit { RED } else { GOLD };
            canvas.fill_rect(gate_rect(layout, warning.gate), color);
            if lit {
                let at = layout.to_canvas_f(warning.gate.spawn_point());
                ring(canvas, at, warning.kind.radius() + 1.0, RED);
            }
        }
        for block in PILLARS {
            let rect = Rect::new(
                layout.field.0 + block.x as i32,
                layout.field.1 + block.y as i32,
                block.w as i32,
                block.h as i32,
            );
            draw_tile(canvas, rect, PILLAR);
        }
        for pickup in &arena.pickups {
            if pickup.life > PICKUP_BLINK || (pickup.life / 6).is_multiple_of(2) {
                draw_pickup(canvas, layout, pickup);
            }
        }
        for spark in &arena.sparks {
            let color = match spark.life {
                16.. => WHITE,
                8.. => GOLD,
                _ => RED,
            };
            let (x, y) = layout.to_canvas(spark.pos);
            if arena_core::inside(spark.pos) {
                canvas.set(x, y, color);
            }
        }
        for enemy in &arena.enemies {
            draw_enemy(canvas, layout, enemy, arena.player.pos);
        }
        for bullet in &arena.bullets {
            let (x, y) = layout.to_canvas(bullet.pos);
            canvas.fill_rect(Rect::new(x - 1, y - 1, 2, 2), GOLD);
        }
        for shot in &arena.shots {
            let at = layout.to_canvas_f(shot.pos);
            fill_disc(canvas, at, 2.5, RED);
            fill_disc(canvas, at, 1.0, WHITE);
        }
        let player = &arena.player;
        let hidden = player.invulnerable > 0 && (player.invulnerable / 6).is_multiple_of(2);
        if !hidden {
            draw_robot(canvas, layout, player.pos, player.facing);
        }
        let field = layout.field_rect();
        let mut y = field.y + 4;
        for (name, left, color) in [
            ("RAPID", player.rapid, VISOR),
            ("TRIPLE", player.triple, GOLD),
        ] {
            if left > POWER_BLINK || (left > 0 && (left / 8).is_multiple_of(2)) {
                label(canvas, name, (field.x + 4, y), color, 1);
            }
            if left > 0 {
                y += 10;
            }
        }
        if !self.sound_on {
            label(
                canvas,
                "SOUND OFF",
                (field.x + 4, field.y + field.h - 11),
                DIM,
                1,
            );
        }
    }

    /// Each thumbstick where its thumb landed, the knob where it points.
    fn draw_sticks(&self, canvas: &mut Canvas, layout: &Layout) {
        let sticks = sticks(&self.fingers(), layout.split_x());
        for (stick, color) in [(sticks.left, VISOR), (sticks.right, GOLD)] {
            let Some(stick) = stick else {
                continue;
            };
            let origin = (stick.origin.x, stick.origin.y);
            ring(canvas, origin, STICK_RADIUS, WHITE);
            let knob = stick.origin + stick.tilt * STICK_RADIUS;
            fill_disc(canvas, (knob.x, knob.y), 9.0, shade(color, -0.4));
            fill_disc(canvas, (knob.x, knob.y), 7.0, color);
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.arena.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("ARENA", GOLD),
                ("TAP OR ENTER", WHITE),
                (best.as_str(), DIM),
            ],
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
                    centered(canvas, text, (middle, field.y + 40), GOLD, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 40,
            field.y + field.h / 2 - height / 2,
            field.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }
}

/// The gap a gate leaves in the wall, in canvas pixels.
pub fn gate_rect(layout: &Layout, gate: Gate) -> Rect {
    let field = layout.field_rect();
    let half = GATE_WIDTH as i32 / 2;
    let (mid_x, mid_y) = (field.x + field.w / 2, field.y + field.h / 2);
    match gate {
        Gate::Top => Rect::new(mid_x - half, field.y - WALL, 2 * half, WALL),
        Gate::Bottom => Rect::new(mid_x - half, field.y + field.h, 2 * half, WALL),
        Gate::Left => Rect::new(field.x - WALL, mid_y - half, WALL, 2 * half),
        Gate::Right => Rect::new(field.x + field.w, mid_y - half, WALL, 2 * half),
    }
}

/// Brick walls round a dotted floor, with dark gaps for the gates.
fn draw_walls(canvas: &mut Canvas, layout: &Layout) {
    let frame = layout.frame();
    canvas.fill_rect(frame, MORTAR);
    for row in 0..frame.h / 4 {
        let shift = if row % 2 == 0 { 0 } else { 4 };
        for column in -1..frame.w / 8 + 1 {
            let x0 = (frame.x + column * 8 + shift).max(frame.x);
            let x1 = (frame.x + column * 8 + shift + 7).min(frame.x + frame.w);
            if x0 < x1 {
                canvas.fill_rect(Rect::new(x0, frame.y + row * 4, x1 - x0, 3), BRICK);
            }
        }
    }
    let field = layout.field_rect();
    canvas.fill_rect(field, BACKGROUND);
    for y in (8..field.h).step_by(16) {
        for x in (8..field.w).step_by(16) {
            canvas.set(field.x + x, field.y + y, FLOOR_DOT);
        }
    }
    for gate in Gate::ALL {
        canvas.fill_rect(gate_rect(layout, gate), BLACK);
    }
}

/// A one-pixel circle outline.
fn ring(canvas: &mut Canvas, (cx, cy): (f32, f32), radius: f32, color: Rgb) {
    let points = (radius * 3.0) as i32 + 8;
    for i in 0..points {
        let angle = i as f32 / points as f32 * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        let (x, y) = (cx + cos * radius, cy + sin * radius);
        canvas.set(x.floor() as i32, y.floor() as i32, color);
    }
}

/// A line of single pixels from `a` along `dir` for `length` px.
fn line(canvas: &mut Canvas, a: (f32, f32), dir: Vec2, length: f32, color: Rgb) {
    let steps = (length * 2.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / 2.0;
        let (x, y) = (a.0 + dir.x * t, a.1 + dir.y * t);
        canvas.set(x.floor() as i32, y.floor() as i32, color);
    }
}

/// The robot: a square grey body with a visor stripe, two feet and a gun
/// pointing where it looks.
fn draw_robot(canvas: &mut Canvas, layout: &Layout, pos: Vec2, facing: Vec2) {
    let (x, y) = layout.to_canvas(pos);
    let r = PLAYER_RADIUS as i32;
    canvas.fill_rect(Rect::new(x - r, y - r + 1, 2 * r, 2 * r - 2), ROBOT);
    canvas.fill_rect(Rect::new(x - r, y + r - 2, 2 * r, 1), shade(ROBOT, -0.45));
    canvas.fill_rect(Rect::new(x - r + 2, y - r + 3, 2 * r - 4, 2), VISOR);
    canvas.fill_rect(Rect::new(x - r + 1, y + r - 1, 3, 2), shade(ROBOT, -0.6));
    canvas.fill_rect(Rect::new(x + r - 4, y + r - 1, 3, 2), shade(ROBOT, -0.6));
    canvas.set(x, y - r - 1, RED); // the antenna light
    let at = layout.to_canvas_f(pos);
    line(canvas, at, facing, PLAYER_RADIUS + 3.0, WHITE);
}

/// Two eyes looking at the robot.
fn draw_eyes(canvas: &mut Canvas, at: (f32, f32), gap: f32, look: Vec2) {
    for side in [-1.0, 1.0] {
        let eye = (at.0 + side * gap, at.1 - 1.0);
        fill_disc(canvas, eye, 1.6, WHITE);
        let pupil = (eye.0 + look.x * 0.8, eye.1 + look.y * 0.8);
        canvas.set(pupil.0.floor() as i32, pupil.1.floor() as i32, BLACK);
    }
}

fn draw_enemy(canvas: &mut Canvas, layout: &Layout, enemy: &Enemy, target: Vec2) {
    let at = layout.to_canvas_f(enemy.pos);
    let r = enemy.radius();
    let look = (target - enemy.pos).normalized();
    let flash = enemy.flash > 0;
    let paint = |color: Rgb| if flash { WHITE } else { color };
    match enemy.kind {
        Kind::Chaser | Kind::Splitter | Kind::Bit => {
            // A slime: a dome with a dark base that wobbles as it walks.
            let base = if enemy.kind == Kind::Chaser {
                SLIME
            } else {
                BLOB
            };
            let squash = if (enemy.age / 10).is_multiple_of(2) {
                0.0
            } else {
                1.0
            };
            fill_disc(
                canvas,
                (at.0, at.1 + squash * 0.5),
                r,
                paint(shade(base, -0.45)),
            );
            fill_disc(canvas, (at.0, at.1 - 0.5), r - 1.0, paint(base));
            fill_disc(
                canvas,
                (at.0 - r * 0.4, at.1 - r * 0.45),
                1.2,
                paint(shade(base, 0.6)),
            );
            if enemy.kind == Kind::Bit {
                fill_disc(canvas, (at.0 + look.x, at.1 - 1.0 + look.y), 1.2, WHITE);
            } else {
                draw_eyes(canvas, at, r * 0.35, look);
            }
        }
        Kind::Wanderer => {
            // A drone: a round blue body under a spinning rotor.
            fill_disc(canvas, at, r, paint(shade(DRONE, -0.4)));
            fill_disc(canvas, at, r - 1.5, paint(DRONE));
            fill_disc(canvas, at, 1.5, paint(GOLD));
            let spin = if (enemy.age / 3).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let top = (at.0, at.1 - r - 1.0);
            for dir in [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0)] {
                line(
                    canvas,
                    top,
                    Vec2::new(dir.x, spin * 0.25 * dir.x),
                    r + 1.0,
                    WHITE,
                );
            }
        }
        Kind::Shooter => {
            // A turret: a squat orange box with a barrel on the robot.
            let (x, y) = layout.to_canvas(enemy.pos);
            let size = r as i32;
            let body = Rect::new(x - size, y - size + 1, 2 * size, 2 * size - 1);
            canvas.fill_rect(body, paint(shade(TURRET, -0.4)));
            let inner = Rect::new(body.x + 1, body.y + 1, body.w - 2, body.h - 3);
            canvas.fill_rect(inner, paint(TURRET));
            fill_disc(canvas, at, 2.0, paint(BLACK));
            line(canvas, at, look, r + 3.0, paint(shade(TURRET, -0.6)));
        }
        Kind::Brute => {
            // A brute: grey armour plates round a red glowing core.
            fill_disc(canvas, at, r, paint(shade(ARMOUR, -0.5)));
            fill_disc(canvas, at, r - 1.5, paint(ARMOUR));
            for dir in [
                Vec2::new(1.0, 1.0),
                Vec2::new(-1.0, 1.0),
                Vec2::new(1.0, -1.0),
                Vec2::new(-1.0, -1.0),
            ] {
                let rivet = (at.0 + dir.x * r * 0.5, at.1 + dir.y * r * 0.5);
                fill_disc(canvas, rivet, 1.0, paint(shade(ARMOUR, 0.6)));
            }
            fill_disc(
                canvas,
                (at.0 + look.x * 2.0, at.1 + look.y * 2.0),
                3.5,
                paint(RED),
            );
            // Armour left, above it.
            let (x, y) = layout.to_canvas(enemy.pos);
            let width = 2 * r as i32;
            let left = width * enemy.hp as i32 / arena_core::BRUTE_HP as i32;
            canvas.fill_rect(Rect::new(x - r as i32, y - r as i32 - 4, width, 2), MORTAR);
            canvas.fill_rect(Rect::new(x - r as i32, y - r as i32 - 4, left, 2), RED);
        }
    }
}

/// A pickup: a small boxed sign (R for rapid, 3 for triple, a heart for
/// a life).
fn draw_pickup(canvas: &mut Canvas, layout: &Layout, pickup: &Pickup) {
    let (x, y) = layout.to_canvas(pickup.pos);
    let (color, text) = match pickup.power {
        Power::Rapid => (VISOR, Some("R")),
        Power::Triple => (GOLD, Some("3")),
        Power::Life => (WHITE, None),
    };
    let rect = Rect::new(x - 5, y - 5, 11, 11);
    canvas.fill_rect(rect, color);
    canvas.outline(rect, shade(color, -0.5), 1);
    match text {
        Some(text) => {
            label(canvas, text, (x - 2, y - 3), BLACK, 1);
        }
        None => {
            fill_disc(canvas, (x as f32 - 1.5, y as f32 - 1.0), 2.0, RED);
            fill_disc(canvas, (x as f32 + 2.5, y as f32 - 1.0), 2.0, RED);
            for row in 0..4 {
                canvas.fill_rect(Rect::new(x - 3 + row, y + row, 7 - 2 * row, 1), RED);
            }
        }
    }
}

#[cfg(test)]
mod tests;
