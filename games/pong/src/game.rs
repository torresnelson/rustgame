//! The pong screens (port of `src/main.c` from torresnelson/pong), with no
//! engine code: each 1/60 s step takes the [`Event`]s since the last step
//! and what is [`Held`], frames come out on a [`Canvas`].

use pixelfont::Rect;
use pong_core::computer::{Computer, computer_update};
use pong_core::{
    Ball, FRect, Finger, MenuOption, PADDLE_SPEED, PAUSE_BUTTON, Player, SCREEN_HEIGHT,
    SCREEN_WIDTH, State, TOTAL_MATCHES, Vec2, menu_select, referee, reset_game, steer,
    touch_targets,
};
use sandbox_ui::pixel::palette;
use sandbox_ui::{Canvas, Rgb};

pub const WIDTH: i32 = SCREEN_WIDTH as i32;
pub const HEIGHT: i32 = SCREEN_HEIGHT as i32;

// Text colours, from the master palette.
pub const BLACK: Rgb = palette::BLACK;
pub const WHITE: Rgb = palette::WHITE;
pub const YELLOW: Rgb = palette::GOLD;
pub const GRAY: Rgb = palette::GREY;
pub const GREEN: Rgb = palette::GREEN;
pub const GOLD: Rgb = palette::GOLD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    W,
    S,
    Enter,
    Space,
    M,
    One,
    Two,
    Escape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key press.
    Key(Key),
    /// A finger landed, in canvas pixels.
    Tap((i32, i32)),
    /// A left mouse click, in canvas pixels.
    Click((i32, i32)),
    /// The mouse moved to here.
    Hover((i32, i32)),
}

/// Keys and fingers held down during a step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub up: bool,
    pub down: bool,
    pub w: bool,
    pub s: bool,
    /// Every finger on the screen, oldest first, in field pixels.
    pub touches: Vec<Finger>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
}

/// The touch screen button on the pause screen that goes back to the menu.
pub const MENU_BUTTON: Rect = Rect::new(WIDTH / 2 - 80, 270, 160, 40);

/// Where each main menu option is drawn (also its click and tap area).
pub fn menu_option_rect(option: MenuOption) -> Rect {
    Rect::new(WIDTH / 2 - 110, 355 + option as i32 * 30, 220, 26)
}

/// Canvas size of the portrait layout: the field turned a quarter turn
/// anticlockwise, so player 1 plays at the bottom end of an upright phone
/// and player 2 at the top end.
pub const PORTRAIT: (i32, i32) = (HEIGHT, WIDTH);

/// A point of the portrait canvas in field pixels (undoes [`turn_into`]).
pub fn portrait_to_field((x, y): (i32, i32)) -> (i32, i32) {
    (WIDTH - 1 - y, x)
}

/// Copy a frame of the field into a [`PORTRAIT`] sized canvas, turned.
pub fn turn_into(field: &Canvas, portrait: &mut Canvas) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if let Some(color) = field.get(x, y) {
                portrait.set(y, WIDTH - 1 - x, color);
            }
        }
    }
}

fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

fn point((x, y): (i32, i32)) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

fn rect(r: FRect) -> Rect {
    Rect::new(
        r.x.round() as i32,
        r.y.round() as i32,
        r.w.round() as i32,
        r.h.round() as i32,
    )
}

pub struct Game {
    pub state: State,
    pub player1: Player,
    pub player2: Player,
    pub ball: Ball,
    /// Plays player 2 in one player mode.
    pub computer: Computer,
    pub one_player: bool,
    pub menu_option: MenuOption,
    /// Steps since the start, for blinking texts.
    pub frames: u64,
    /// Touch controls and hints show once the screen has been touched.
    pub touch_seen: bool,
    /// A browser tab cannot be closed by the game: no Esc to exit.
    pub web: bool,
    /// Sparks and blasts still showing, and the step each started.
    pub effects: Vec<(Fx, u64)>,
    /// Who won the last match (1 or 2), and when, for its banner.
    pub match_winner: u8,
    pub match_step: u64,
    rng: fastrand::Rng,
}

/// Something to show for a moment: the ball off a bat (the player and
/// where), off the roof or floor (where), or past a bat (where it left).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    Hit(u8, i32, i32),
    Wall(i32, i32),
    Goal(i32, i32),
}

impl Game {
    pub fn new(web: bool, seed: u64) -> Self {
        Self {
            state: State::Menu,
            player1: Player::left(),
            player2: Player::right(),
            ball: Ball::serve(),
            computer: Computer::default(),
            one_player: true,
            menu_option: MenuOption::OnePlayer,
            frames: 0,
            touch_seen: false,
            web,
            effects: Vec::new(),
            match_winner: 0,
            match_step: 0,
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, events: &[Event], held: &Held) -> Outcome {
        self.frames += 1;
        let pressed = |key: Key| events.contains(&Event::Key(key));
        let taps: Vec<(i32, i32)> = events
            .iter()
            .filter_map(|event| match event {
                Event::Tap(pos) => Some(*pos),
                _ => None,
            })
            .collect();
        let tapped = !taps.is_empty();
        if tapped || !held.touches.is_empty() {
            self.touch_seen = true;
        }
        let tap_pause = taps.iter().any(|&pos| PAUSE_BUTTON.contains(point(pos)));
        let tap_menu = taps.iter().any(|&pos| contains(MENU_BUTTON, pos));

        if pressed(Key::Escape) && !self.web {
            return Outcome::Quit;
        }
        match self.state {
            State::Menu => self.menu(events),
            State::Playing => {
                // In the browser Esc cannot close the tab, so it pauses, as
                // in the other real-time games.
                if pressed(Key::Space) || pressed(Key::Escape) || tap_pause {
                    self.state = State::Paused;
                } else {
                    self.play(held);
                }
            }
            State::Paused => {
                if pressed(Key::M) || tap_menu {
                    self.back_to_menu();
                } else if pressed(Key::Space) || tapped {
                    self.state = State::Playing;
                }
            }
            State::MatchOver => {
                if pressed(Key::Space) || tapped {
                    self.state = State::Playing;
                }
            }
            State::GameOver => {
                if pressed(Key::Enter) {
                    reset_game(&mut self.player1, &mut self.player2);
                    self.state = State::Playing;
                } else if pressed(Key::M) || tapped {
                    self.back_to_menu();
                }
            }
        }
        Outcome::Continue
    }

    /// Choose with the arrows, W/S or the mouse; start with Enter, M or a
    /// click. 1 and 2 start that option right away; a tap on an option
    /// starts it.
    fn menu(&mut self, events: &[Event]) {
        let mut start = false;
        for &event in events {
            match event {
                Event::Key(Key::Enter | Key::M) => start = true,
                Event::Key(Key::Up | Key::W) => {
                    self.menu_option = menu_select(self.menu_option, -1);
                }
                Event::Key(Key::Down | Key::S) => {
                    self.menu_option = menu_select(self.menu_option, 1);
                }
                Event::Key(Key::One) => {
                    self.menu_option = MenuOption::OnePlayer;
                    start = true;
                }
                Event::Key(Key::Two) => {
                    self.menu_option = MenuOption::TwoPlayers;
                    start = true;
                }
                Event::Tap(pos) | Event::Click(pos) | Event::Hover(pos) => {
                    let hit = MenuOption::ALL
                        .into_iter()
                        .find(|&option| contains(menu_option_rect(option), pos));
                    if let Some(option) = hit {
                        self.menu_option = option;
                        start |= !matches!(event, Event::Hover(_));
                    }
                }
                Event::Key(_) => {}
            }
        }
        if start {
            self.one_player = self.menu_option == MenuOption::OnePlayer;
            self.state = State::Playing;
        }
    }

    fn play(&mut self, held: &Held) {
        // Alone against the computer, the arrows move player 1 too. A finger
        // steers its paddle when no key does.
        let alone = self.one_player;
        let [left_target, right_target] = touch_targets(&held.touches, !alone);
        let bar = &mut self.player1.bar;
        if held.w || (alone && held.up) {
            bar.y -= PADDLE_SPEED;
        } else if held.s || (alone && held.down) {
            bar.y += PADDLE_SPEED;
        } else if let Some(y) = left_target {
            steer(bar, y);
        }

        if alone {
            computer_update(
                &mut self.computer,
                &mut self.player2,
                &self.player1,
                &self.ball,
                &mut self.rng,
            );
        } else if held.up {
            self.player2.bar.y -= PADDLE_SPEED;
        } else if held.down {
            self.player2.bar.y += PADDLE_SPEED;
        } else if let Some(y) = right_target {
            steer(&mut self.player2.bar, y);
        }

        let before = self.ball;
        let points = |p: &Player| p.score + 100 * p.match_score;
        let won = (points(&self.player1), points(&self.player2));
        self.state = referee(
            &mut self.player1,
            &mut self.player2,
            &mut self.ball,
            &mut self.rng,
        );
        let won = (points(&self.player1) > won.0, points(&self.player2) > won.1);
        self.note_effects(before, won);
    }

    /// Note what a step did, to show it: a point (a blast where the ball
    /// left, and who took a match), a bounce off a bat or a wall. Old
    /// effects go.
    fn note_effects(&mut self, before: Ball, won: (bool, bool)) {
        let now = self.frames;
        self.effects.retain(|&(_, at)| now < at + draw::GOAL_STEPS);
        let (x, y) = (before.position.x as i32, before.position.y as i32);
        if won.0 || won.1 {
            let edge = if won.0 { WIDTH - 12 } else { 12 };
            self.effects.push((Fx::Goal(edge, y.clamp(0, HEIGHT)), now));
            if self.state != State::Playing {
                self.match_winner = if won.0 { 1 } else { 2 };
                self.match_step = now;
            }
            return;
        }
        let ball = self.ball;
        if before.speed.x.signum() != ball.speed.x.signum() {
            let (side, face) = if ball.speed.x > 0.0 {
                (1, self.player1.bar.x + self.player1.bar.w)
            } else {
                (2, self.player2.bar.x)
            };
            self.effects.push((Fx::Hit(side, face as i32, y), now));
        } else if before.speed.y.signum() != ball.speed.y.signum() {
            let wall = if ball.speed.y > 0.0 { 0 } else { HEIGHT };
            self.effects.push((Fx::Wall(x, wall), now));
        }
    }

    /// Back to the menu with a new game set up: scores at zero, paddles at
    /// their starting places and a fresh serve, so a game left while paused
    /// does not carry its rally into the next one.
    fn back_to_menu(&mut self) {
        reset_game(&mut self.player1, &mut self.player2);
        self.effects.clear();
        self.player1.bar = Player::left().bar;
        self.player2.bar = Player::right().bar;
        self.ball = Ball::serve();
        self.computer = Computer::default();
        self.state = State::Menu;
    }

    /// Blinking texts show during every other half second.
    fn blink_on(&self) -> bool {
        (self.frames / 30) % 2 == 1
    }
}

/// Pixel font text centred on `pos`.
fn centered(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) {
    let area = canvas.text(text, pos, color, scale, None, true);
    checked(canvas, text, area);
}

/// Every text must be drawable and on screen; the tests draw every screen.
fn checked(canvas: &Canvas, text: &str, area: Rect) {
    debug_assert!(
        text.chars().all(|c| pixelfont::glyph_rows(c).is_some()),
        "{text:?} has a character the pixel font lacks"
    );
    debug_assert!(
        area.x >= 0
            && area.y >= 0
            && area.x + area.w <= canvas.width()
            && area.y + area.h <= canvas.height(),
        "{text:?} at {area:?} leaves the screen"
    );
}

mod draw;

#[cfg(test)]
mod tests;
