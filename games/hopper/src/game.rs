//! Hopper screens with no engine code: ready, playing, paused and over.
//! Each 1/60 s [`Game::step`] moves the field; keys, taps and swipes act
//! through [`Game::handle`]; frames come out on a [`Canvas`].

use hopper_core::{
    CELL, CROSSING_STEPS, Cause, DEATH_STEPS, Dir, Event as FieldEvent, Field, GOALS, Ground,
    HEIGHT as FIELD_H, HOP_STEPS, Kind, Lane, Sound, State, WIDTH as FIELD_W, goal_x, ground,
};
use pixelfont::Rect;
use sandbox_ui::widgets::{
    BOX_BLUE, DIM, GOLD, GREEN, GREY, RED, WHITE, center, centered, draw_box, draw_button,
    draw_tile, fill_disc, label, shade, title,
};
use sandbox_ui::{BLACK, Canvas, PointerId, Rgb};
use touch::{Button, SWIPE_DISTANCE, Swipe, button_at, swipe};

/// Where the best score is saved.
pub const STORAGE_KEY: &str = "hopper.best";
/// Banners ("HOME +340", "LEVEL 2", "SPLASH!") show this many steps.
pub const BANNER_STEPS: u64 = 90;
/// The game over screen ignores taps this many steps.
pub const RESTART_STEPS: u64 = 45;

const HEDGE: Rgb = (0, 104, 0);
const SLOT: Rgb = (0, 40, 24);
const WATER: Rgb = (0, 56, 160);
const RIPPLE: Rgb = (60, 120, 220);
const BANK: Rgb = (96, 56, 128);
const ROAD: Rgb = (36, 36, 44);
const LOG: Rgb = (136, 80, 32);
const RING: Rgb = (200, 140, 72);
const PAD: Rgb = (40, 168, 56);
const HOPPER: Rgb = (120, 232, 64);
/// Car colours, one per road row from the top.
const CARS: [Rgb; 5] = [RED, (188, 188, 188), GOLD, (248, 120, 88), BOX_BLUE];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    Escape,
}

/// The sound (in `sounds::sounds`) for something on the field.
pub fn sound_name(sound: Sound) -> &'static str {
    match sound {
        Sound::Hop => "hop",
        Sound::Splash => "splash",
        Sound::Squash => "squash",
        Sound::Goal => "goal",
        Sound::LevelClear => "level",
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
    /// A finger or button still down, and where it is now.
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
    /// SCORE, BEST (if shown), LEVEL and LIVES.
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// The crossing timer bar.
    pub timer: Rect,
    /// The four hops and pause.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The top of a field row in canvas pixels.
    pub fn row_y(&self, row: i32) -> i32 {
        self.field.1 + row * CELL as i32
    }

    /// The middle of a field cell at `x` in `row`, in canvas pixels.
    pub fn to_canvas(&self, x: f32, row: i32) -> (f32, f32) {
        let y = self.row_y(row) as f32 + CELL / 2.0;
        (self.field.0 as f32 + x, y)
    }
}

/// Wide: scores and `<` `>` on the left, the field in the middle with the
/// timer under it, pause, help and UP DOWN on the right, so each thumb has
/// its buttons.
pub fn landscape() -> Layout {
    Layout {
        size: (640, 360),
        field: (190, 16),
        title_pos: Some((93, 24)),
        stat_boxes: vec![
            ("SCORE", Rect::new(8, 48, 170, 40)),
            ("BEST", Rect::new(8, 100, 170, 40)),
            ("LEVEL", Rect::new(8, 152, 82, 40)),
            ("LIVES", Rect::new(96, 152, 82, 40)),
        ],
        timer: Rect::new(190, 290, 260, 12),
        buttons: vec![
            Button::new("left", "<", Rect::new(8, 212, 82, 140)),
            Button::new("right", ">", Rect::new(96, 212, 82, 140)),
            Button::new("pause", "PAUSE", Rect::new(462, 8, 170, 40)),
            Button::new("up", "UP", Rect::new(462, 212, 170, 68)),
            Button::new("down", "DOWN", Rect::new(462, 284, 170, 68)),
        ],
        help: &[
            "ARROWS, WASD: HOP",
            "SWIPE, OR TAP BESIDE",
            "THE HOPPER, TO HOP",
            "P: PAUSE",
            "M: SOUND ON/OFF",
            "",
            "FILL ALL FIVE HOMES",
            "AT THE TOP.",
        ],
        help_pos: (466, 62),
    }
}

/// Upright: scores on top, the field and its timer, then a cross of big
/// hop buttons under it all.
pub fn portrait() -> Layout {
    Layout {
        size: (360, 640),
        field: (50, 68),
        title_pos: None,
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 8, 116, 44)),
            ("LEVEL", Rect::new(124, 8, 72, 44)),
            ("LIVES", Rect::new(200, 8, 72, 44)),
        ],
        timer: Rect::new(50, 340, 260, 10),
        buttons: vec![
            Button::new("pause", "II", Rect::new(276, 8, 80, 44)),
            Button::new("up", "UP", Rect::new(125, 362, 110, 84)),
            Button::new("left", "<", Rect::new(8, 452, 150, 84)),
            Button::new("right", ">", Rect::new(202, 452, 150, 84)),
            Button::new("down", "DOWN", Rect::new(125, 542, 110, 84)),
        ],
        help: &[],
        help_pos: (0, 0),
    }
}

/// The hop a button or a gesture stands for.
fn hop_dir(action: &str) -> Option<Dir> {
    match action {
        "up" => Some(Dir::Up),
        "down" => Some(Dir::Down),
        "left" => Some(Dir::Left),
        "right" => Some(Dir::Right),
        _ => None,
    }
}

fn swipe_dir(swipe: Swipe) -> Dir {
    match swipe {
        Swipe::Up => Dir::Up,
        Swipe::Down => Dir::Down,
        Swipe::Left => Dir::Left,
        Swipe::Right => Dir::Right,
    }
}

/// A finger or mouse button down away from the buttons: a swipe if it
/// moves far enough, a tap if it is let go first.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: PointerId,
    start: (i32, i32),
    swiped: bool,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    pub best: u32,
    pub new_best: bool,
    /// Steps since the start, paused ones left out, for banners and
    /// ripples.
    pub steps: u64,
    /// A message over the field until the given step.
    pub banner: Option<(String, u64)>,
    pub sound_on: bool,
    /// Seeds for new games.
    rng: fastrand::Rng,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    over_step: u64,
    presses: Vec<Press>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(rng.u64(..)),
            best,
            new_best: false,
            steps: 0,
            banner: None,
            sound_on: true,
            rng,
            sounds: Vec::new(),
            over_step: 0,
            presses: Vec::new(),
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// One 1/60 s step. Paused time does not count, so a banner keeps
    /// what it has left.
    pub fn step(&mut self) -> Outcome {
        if self.phase == Phase::Paused {
            return Outcome::Continue;
        }
        self.steps += 1;
        if self.phase != Phase::Playing {
            return Outcome::Continue;
        }
        let event = self.field.step();
        let sounds = self.field.take_sounds();
        self.sounds.extend(sounds.into_iter().map(sound_name));
        match event {
            FieldEvent::Nothing | FieldEvent::Respawn => {}
            FieldEvent::Goal { points } => self.show(format!("HOME +{points}")),
            FieldEvent::LevelClear => self.show(format!("LEVEL {}", self.field.level)),
            FieldEvent::Died(cause) => self.show(death_text(cause).to_string()),
            FieldEvent::GameOver => return self.finish(),
        }
        Outcome::Continue
    }

    fn show(&mut self, text: String) {
        self.banner = Some((text, self.steps + BANNER_STEPS));
    }

    /// Where the hopper is on the canvas.
    pub fn hopper_pos(&self, layout: &Layout) -> (i32, i32) {
        let hopper = self.field.hopper;
        let (x, y) = layout.to_canvas(hopper.x, hopper.row);
        (x.round() as i32, y.round() as i32)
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
            Event::Key(Key::Up) => self.hop(Dir::Up),
            Event::Key(Key::Down) => self.hop(Dir::Down),
            Event::Key(Key::Left) => self.hop(Dir::Left),
            Event::Key(Key::Right) => self.hop(Dir::Right),
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.presses.retain(|p| p.id != id);
                match button_at(&layout.buttons, pos) {
                    Some("pause") => self.toggle_pause(),
                    Some(action) => {
                        if let Some(dir) = hop_dir(action) {
                            self.hop(dir);
                        }
                    }
                    None if self.phase == Phase::Playing => self.presses.push(Press {
                        id,
                        start: pos,
                        swiped: false,
                    }),
                    None => self.go(),
                }
            }
            Event::Move { id, pos } => {
                let found = self.presses.iter_mut().find(|p| p.id == id && !p.swiped);
                if let Some(press) = found
                    && let Some(way) = swipe(press.start, pos, SWIPE_DISTANCE)
                {
                    press.swiped = true;
                    self.hop(swipe_dir(way));
                }
            }
            Event::Release { id } => {
                let found = self.presses.iter().position(|p| p.id == id);
                if let Some(index) = found {
                    let press = self.presses.remove(index);
                    if !press.swiped {
                        self.tap(press.start, layout);
                    }
                }
            }
        }
        Outcome::Continue
    }

    /// A tap hops towards it: up, down, left or right of the hopper,
    /// whichever way is furthest (a tap on the hopper hops up).
    fn tap(&mut self, pos: (i32, i32), layout: &Layout) {
        if let Some(way) = swipe(self.hopper_pos(layout), pos, 0) {
            self.hop(swipe_dir(way));
        }
    }

    /// A hop in play; on the ready and game over screens it starts.
    fn hop(&mut self, dir: Dir) {
        match self.phase {
            Phase::Playing => self.field.hop(dir),
            Phase::Ready | Phase::Over => self.go(),
            Phase::Paused => {}
        }
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.steps >= self.over_step + RESTART_STEPS => {
                self.field = Field::new(self.rng.u64(..));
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

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.presses.clear();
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
        self.presses.clear();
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
            title(canvas, "HOPPER", pos, HOPPER, 3);
        }
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => self.field.score.to_string(),
                "BEST" => self.best.to_string(),
                "LEVEL" => self.field.level.to_string(),
                _ => self.field.lives.to_string(),
            };
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 14), DIM, 1);
        }
        for button in &layout.buttons {
            let label = if button.action == "pause" && self.phase == Phase::Paused {
                "GO"
            } else {
                button.label
            };
            draw_button(
                canvas,
                &Button::new(button.action, label, button.rect),
                WHITE,
            );
        }
        self.draw_timer(canvas, layout);
        self.draw_field(canvas, layout);
        self.draw_message(canvas, layout);
    }

    /// The time left in this crossing: a bar that shrinks, gold under half
    /// and red under a quarter.
    fn draw_timer(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = layout.timer;
        canvas.outline(rect, GREY, 1);
        let left = self.field.time_left as f32 / CROSSING_STEPS as f32;
        let color = match left {
            l if l < 0.25 => RED,
            l if l < 0.5 => GOLD,
            _ => GREEN,
        };
        let width = ((rect.w - 4) as f32 * left).round() as i32;
        canvas.fill_rect(Rect::new(rect.x + 2, rect.y + 2, width, rect.h - 4), color);
    }

    fn draw_field(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        draw_box(
            canvas,
            Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8),
            None,
        );
        let cell = CELL as i32;
        for row in 0..hopper_core::ROWS {
            let strip = Rect::new(field.x, layout.row_y(row), field.w, cell);
            match ground(row) {
                Ground::Goal => self.draw_goals(canvas, layout, strip),
                Ground::River => {
                    canvas.fill_rect(strip, WATER);
                    // Ripples drifting slowly.
                    let drift = (self.steps / 8) as i32 + row * 7;
                    for x in (0..field.w).step_by(16) {
                        let x = (x + drift).rem_euclid(field.w);
                        let y = strip.y + 4 + (x + row * 5) % 12;
                        let ripple = Rect::new(field.x + x, y, 4, 1);
                        fill_clipped(canvas, ripple, field, RIPPLE);
                    }
                }
                Ground::Bank => {
                    canvas.fill_rect(strip, BANK);
                    for x in (2..field.w).step_by(10) {
                        canvas.set(field.x + x, strip.y + 4 + x % 12, shade(BANK, 0.3));
                    }
                }
                Ground::Road => {
                    canvas.fill_rect(strip, ROAD);
                    // Dashes between road lanes.
                    if ground(row - 1) == Ground::Road {
                        for x in (4..field.w).step_by(20) {
                            canvas.fill_rect(Rect::new(field.x + x, strip.y, 10, 1), GREY);
                        }
                    }
                }
            }
        }
        for lane in &self.field.lanes {
            self.draw_lane(canvas, layout, lane);
        }
        match self.field.state {
            State::Alive => self.draw_hopper(canvas, layout),
            State::Dead { cause, left } => {
                self.draw_death(canvas, layout, cause, DEATH_STEPS - left);
            }
            State::Over => {}
        }
        if !self.sound_on {
            label(canvas, "SOUND OFF", (field.x + 4, field.y + 6), WHITE, 1);
        }
    }

    /// The hedge with its five slots, a hopper in each filled one.
    fn draw_goals(&self, canvas: &mut Canvas, layout: &Layout, strip: Rect) {
        canvas.fill_rect(strip, HEDGE);
        for x in (0..strip.w).step_by(6) {
            canvas.set(strip.x + x + 2, strip.y + 3 + x % 5, shade(HEDGE, 0.4));
        }
        for slot in 0..GOALS {
            let middle = strip.x + goal_x(slot) as i32;
            let opening = Rect::new(middle - 9, strip.y + 2, 18, strip.h - 2);
            canvas.fill_rect(opening, SLOT);
            if self.field.slots[slot] {
                let (x, y) = layout.to_canvas(goal_x(slot), 0);
                draw_critter(canvas, (x, y), Dir::Up, 6.0);
            }
        }
    }

    fn draw_lane(&self, canvas: &mut Canvas, layout: &Layout, lane: &Lane) {
        let field = layout.field_rect();
        let y = layout.row_y(lane.row);
        let cell = CELL as i32;
        for (left, _) in lane.spans() {
            let x = field.x + left.round() as i32;
            let len = lane.len as i32;
            match lane.kind {
                Kind::Log => {
                    let body = Rect::new(x, y + 3, len, cell - 6);
                    fill_clipped(canvas, body, field, LOG);
                    let grain = Rect::new(x + 4, y + 7, len - 8, 1);
                    fill_clipped(canvas, grain, field, shade(LOG, -0.4));
                    let end = Rect::new(x + len - 4, y + 4, 3, cell - 8);
                    fill_clipped(canvas, end, field, RING);
                }
                Kind::Pads => {
                    for i in 0..(len / cell) {
                        let middle = (x as f32 + (i * cell) as f32 + CELL / 2.0, y as f32 + 10.0);
                        disc_clipped(canvas, middle, 8.5, field, PAD);
                        let notch = Rect::new(middle.0 as i32, middle.1 as i32 - 8, 2, 6);
                        fill_clipped(canvas, notch, field, WATER);
                    }
                }
                Kind::Car | Kind::Truck => {
                    let color = CARS[((lane.row - 7) as usize).min(CARS.len() - 1)];
                    self.draw_vehicle(canvas, field, Rect::new(x, y, len, cell), lane, color);
                }
            }
        }
    }

    /// A car or a truck in its cell row, facing the way it drives.
    fn draw_vehicle(&self, canvas: &mut Canvas, clip: Rect, cell: Rect, lane: &Lane, color: Rgb) {
        let Rect { x, y, w, .. } = cell;
        for wheel_x in [x + 3, x + w - 7] {
            for wheel_y in [y + 2, y + 15] {
                let wheel = Rect::new(wheel_x, wheel_y, 4, 3);
                fill_clipped(canvas, wheel, clip, BLACK);
            }
        }
        let body = Rect::new(x + 1, y + 4, w - 2, 12);
        if let Some(body) = clipped(body, clip) {
            draw_tile(canvas, body, color);
        }
        // The windscreen, or the cab of a truck, at the front.
        let front = if lane.speed > 0.0 { x + w - 8 } else { x + 3 };
        let (glass, size) = match lane.kind {
            Kind::Truck => (shade(color, -0.5), 6),
            _ => ((40, 40, 80), 4),
        };
        fill_clipped(canvas, Rect::new(front, y + 6, size, 8), clip, glass);
    }

    fn draw_hopper(&self, canvas: &mut Canvas, layout: &Layout) {
        let hopper = self.field.hopper;
        let (x, y) = layout.to_canvas(hopper.x, hopper.row);
        // Bigger while in the air, just after a hop.
        let airborne = self.field.cooldown > HOP_STEPS / 2;
        let radius = if airborne { 7.5 } else { 6.5 };
        draw_critter(canvas, (x, y), hopper.facing, radius);
    }

    /// A splash in the water, or a splat anywhere else, `age` steps on.
    fn draw_death(&self, canvas: &mut Canvas, layout: &Layout, cause: Cause, age: u32) {
        let field = layout.field_rect();
        let hopper = self.field.hopper;
        let x = hopper.x.clamp(4.0, FIELD_W - 4.0);
        let (cx, cy) = layout.to_canvas(x, hopper.row);
        let age = age as f32;
        match cause {
            Cause::Drowned | Cause::Swept => {
                for ring in 0..3 {
                    let radius = (age * 0.3 - ring as f32 * 3.0).clamp(0.0, 9.0);
                    if radius > 1.0 {
                        ring_clipped(canvas, (cx, cy), radius, field, WHITE);
                    }
                }
            }
            Cause::Hit | Cause::Blocked | Cause::TimeUp => {
                disc_clipped(canvas, (cx, cy), 7.0, field, shade(HOPPER, -0.4));
                for (dx, dy) in [(-7, -5), (6, -6), (-6, 6), (7, 5), (0, -8), (0, 8)] {
                    let blob = Rect::new(cx as i32 + dx - 1, cy as i32 + dy - 1, 3, 3);
                    fill_clipped(canvas, blob, field, HOPPER);
                }
                let cross = Rect::new(cx as i32 - 3, cy as i32 - 1, 7, 2);
                fill_clipped(canvas, cross, field, RED);
            }
        }
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let field = layout.field_rect();
        let middle = field.x + field.w / 2;
        let best = format!("BEST {}", self.best);
        let score = format!("SCORE {}", self.field.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => vec![
                ("HOPPER", HOPPER),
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
                    // Over the safe strip, between road and river.
                    let y = layout.row_y(hopper_core::SAFE_ROW) + 7;
                    let (w, h) = pixelfont::text_size(text, 2);
                    canvas.fill_rect(Rect::new(middle - w / 2 - 4, y - 4, w + 8, h + 6), BLACK);
                    centered(canvas, text, (middle, y + 3), GOLD, 2);
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            field.x + 30,
            field.y + field.h / 2 - height / 2,
            field.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }
}

/// What a lost hopper's banner says.
pub fn death_text(cause: Cause) -> &'static str {
    match cause {
        Cause::Hit => "SQUASHED",
        Cause::Drowned => "SPLASH!",
        Cause::Swept => "SWEPT AWAY",
        Cause::Blocked => "BONK!",
        Cause::TimeUp => "TIME UP",
    }
}

/// The hopper: a round green body with two eyes on the side it faces and
/// four little feet.
fn draw_critter(canvas: &mut Canvas, (x, y): (f32, f32), facing: Dir, radius: f32) {
    let (fx, fy) = match facing {
        Dir::Up => (0.0, -1.0),
        Dir::Down => (0.0, 1.0),
        Dir::Left => (-1.0, 0.0),
        Dir::Right => (1.0, 0.0),
    };
    let foot = shade(HOPPER, -0.45);
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = (x + dx * radius * 0.8, y + dy * radius * 0.8);
        fill_disc(canvas, at, 2.0, foot);
    }
    fill_disc(canvas, (x, y), radius, HOPPER);
    // Eyes sit forward, side by side across the facing.
    let (side_x, side_y) = (-fy, fx);
    for side in [-1.0, 1.0] {
        let eye = (
            x + fx * radius * 0.45 + side_x * side * 3.0,
            y + fy * radius * 0.45 + side_y * side * 3.0,
        );
        fill_disc(canvas, eye, 1.8, WHITE);
        let pupil = (eye.0 + fx, eye.1 + fy);
        canvas.set(pupil.0.round() as i32, pupil.1.round() as i32, BLACK);
    }
}

/// The part of `rect` inside `clip`, if any.
fn clipped(rect: Rect, clip: Rect) -> Option<Rect> {
    let x0 = rect.x.max(clip.x);
    let y0 = rect.y.max(clip.y);
    let x1 = (rect.x + rect.w).min(clip.x + clip.w);
    let y1 = (rect.y + rect.h).min(clip.y + clip.h);
    (x0 < x1 && y0 < y1).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

fn fill_clipped(canvas: &mut Canvas, rect: Rect, clip: Rect, color: Rgb) {
    if let Some(rect) = clipped(rect, clip) {
        canvas.fill_rect(rect, color);
    }
}

/// A filled disc, only where it is inside `clip`.
fn disc_clipped(canvas: &mut Canvas, (cx, cy): (f32, f32), radius: f32, clip: Rect, color: Rgb) {
    shape_clipped(canvas, (cx, cy), radius, clip, color, |d| d <= radius);
}

/// A one-pixel circle, only where it is inside `clip`.
fn ring_clipped(canvas: &mut Canvas, (cx, cy): (f32, f32), radius: f32, clip: Rect, color: Rgb) {
    shape_clipped(canvas, (cx, cy), radius, clip, color, |d| {
        (d - radius).abs() <= 0.6
    });
}

/// Every pixel within `radius` of the centre (and inside `clip`) whose
/// distance passes `keep`.
fn shape_clipped(
    canvas: &mut Canvas,
    (cx, cy): (f32, f32),
    radius: f32,
    clip: Rect,
    color: Rgb,
    keep: impl Fn(f32) -> bool,
) {
    let reach = radius.ceil() as i32 + 1;
    let (x0, y0) = (cx.floor() as i32, cy.floor() as i32);
    for y in y0 - reach..=y0 + reach {
        for x in x0 - reach..=x0 + reach {
            let inside = clip.x <= x && x < clip.x + clip.w && clip.y <= y && y < clip.y + clip.h;
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            if inside && keep(d) {
                canvas.set(x, y, color);
            }
        }
    }
}

#[cfg(test)]
mod tests;
