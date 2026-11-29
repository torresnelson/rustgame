//! Drawing Pong: the striped court and its glowing net, the bats with
//! their lamps, the spinning ball and its trail, sparks and goal blasts,
//! the scoreboard and the screens. Sprites come from `sprites`, colours
//! from `palette`, the shared pieces from `sandbox_ui::pixel`; the whole
//! canvas is the field (`main` turns it for the portrait layout).

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{BALL as BALL_ART, BAT_BOTTOM, BAT_MID, BAT_TOP, LAMPS, NET, PIP, SPARK};
use pong_core::computer::MAX_LEVEL;
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Burst, Dither, Look, Sprite, banner, dither, fill, frame, logo, outlined};
use sandbox_ui::widgets::{draw_box, fill_disc, title};

/// The whole canvas.
pub const FIELD: Rect = Rect::new(0, 0, WIDTH, HEIGHT);
/// Width of each mown stripe of the court.
const STRIPE: i32 = 50;
/// The scoreboards either side of the pause button.
pub const SCORE_BOXES: [Rect; 2] = [Rect::new(250, 6, 100, 52), Rect::new(450, 6, 100, 52)];
/// Bats and the ball cast a shadow this far right and down.
const SHADOW: (i32, i32) = (4, 5);
/// Steps a spark, a bat's flash and a goal blast last.
pub const SPARK_STEPS: u64 = 12;
pub const BAT_FLASH: u64 = 6;
pub const GOAL_STEPS: u64 = 30;
/// A banner's band grows to the court's width over this many steps.
const BANNER_GROW: u64 = 8;

/// Draw a bat of `colors` with its top-left at `(x, y)`; the right bat
/// is mirrored so its light faces the court too.
fn draw_bat(canvas: &mut Canvas, (x, y): (i32, i32), colors: &Palette, mirror: bool) {
    let look = if mirror { Look::FLIP_X } else { Look::PLAIN };
    Sprite::new(&BAT_TOP).draw_as(canvas, (x, y), colors, look, FIELD);
    for k in 0..10 {
        Sprite::new(&BAT_MID).draw_as(canvas, (x, y + 10 + k * 8), colors, look, FIELD);
    }
    Sprite::new(&BAT_BOTTOM).draw_as(canvas, (x, y + 90), colors, look, FIELD);
}

/// The bat's shadow.
fn draw_bat_shadow(canvas: &mut Canvas, (x, y): (i32, i32)) {
    let shadow = Rect::new(x + SHADOW.0, y + SHADOW.1 + 2, 10, 96);
    fill(canvas, shadow, FIELD, master::BLACK);
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas) {
        canvas.fill(BLACK);
        self.draw_court(canvas);
        match self.state {
            State::Playing | State::Paused | State::MatchOver => self.draw_field(canvas),
            State::Menu => self.draw_menu(canvas),
            State::GameOver => self.draw_game_over(canvas),
        }
    }

    /// Mown stripes, chalk lines and a centre circle, each end tinted in
    /// its player's colour, and the glowing net with a light running down.
    fn draw_court(&self, canvas: &mut Canvas) {
        for (i, x) in (0..WIDTH).step_by(STRIPE as usize).enumerate() {
            let stripe = Rect::new(x, 0, STRIPE, HEIGHT);
            fill(canvas, stripe, FIELD, palette::COURT[i % 2]);
        }
        let chalk = palette::CHALK;
        for rect in [
            Rect::new(14, 8, WIDTH - 28, 2),
            Rect::new(14, HEIGHT - 10, WIDTH - 28, 2),
            Rect::new(14, 8, 2, HEIGHT - 16),
            Rect::new(WIDTH - 16, 8, 2, HEIGHT - 16),
            Rect::new(120, HEIGHT / 2 - 1, 240, 2),
            Rect::new(WIDTH - 360, HEIGHT / 2 - 1, 240, 2),
            Rect::new(120, 60, 2, HEIGHT - 120),
            Rect::new(WIDTH - 122, 60, 2, HEIGHT - 120),
        ] {
            fill(canvas, rect, FIELD, chalk);
        }
        let middle = (WIDTH / 2, HEIGHT / 2);
        sandbox_ui::pixel::ring(canvas, middle, 62, 2, chalk, FIELD);
        // Each end in its player's colour.
        for (x, colors) in [(0, palette::PLAYER1), (WIDTH - 4, palette::PLAYER2)] {
            fill(canvas, Rect::new(x, 0, 4, HEIGHT), FIELD, colors[0]);
        }
        // The net: a cord, posts every 16 pixels, a light running down.
        let cord = Rect::new(WIDTH / 2 - 1, 0, 2, HEIGHT);
        fill(canvas, cord, FIELD, palette::NET[0]);
        let glow = Rect::new(WIDTH / 2 - 5, 0, 10, HEIGHT);
        dither(canvas, glow, Dither::Quarter, palette::NET[0], FIELD);
        let net = Sprite::new(&NET);
        let lit = (self.frames % 40) as i32 * 16 / 40 * 2;
        for (k, y) in (2..HEIGHT).step_by(16).enumerate() {
            let at = (WIDTH / 2 - 3, y);
            let colors = if (k as i32 - lit).rem_euclid(28) < 2 {
                palette::flash(palette::NET)
            } else {
                palette::NET
            };
            net.draw(canvas, at, &colors, FIELD);
        }
    }

    fn draw_field(&self, canvas: &mut Canvas) {
        let (p1, p2) = (rect(self.player1.bar), rect(self.player2.bar));
        let ball = self.ball.position;
        let (bx, by) = (ball.x.round() as i32, ball.y.round() as i32);
        draw_bat_shadow(canvas, (p1.x, p1.y));
        draw_bat_shadow(canvas, (p2.x, p2.y));
        let playing = self.state == State::Playing;
        if playing {
            let ball_shadow = (bx - 10 + SHADOW.0, by - 10 + SHADOW.1);
            Sprite::new(&BALL_ART[0]).draw(canvas, ball_shadow, &solid(master::BLACK), FIELD);
        }
        self.draw_scoreboard(canvas);
        for (side, bar, colors) in [(1, p1, palette::PLAYER1), (2, p2, palette::PLAYER2)] {
            let flash = self.effects.iter().any(|&(fx, at)| {
                matches!(fx, Fx::Hit(s, ..) if s == side) && self.frames < at + BAT_FLASH
            });
            let colors = if flash {
                palette::flash(colors)
            } else {
                colors
            };
            // A glow off the bat's face onto the court.
            let face = if side == 1 { bar.x + bar.w } else { bar.x - 4 };
            let glow = Rect::new(face, bar.y + 4, 4, bar.h - 8);
            dither(canvas, glow, Dither::Quarter, colors[1], FIELD);
            draw_bat(canvas, (bar.x, bar.y), &colors, side == 2);
            let on = (self.frames / 15 + side as u64).is_multiple_of(2) || flash;
            let lamp = if on {
                palette::LAMP_ON
            } else {
                palette::LAMP_OFF
            };
            for (lx, ly) in LAMPS {
                let lx = if side == 2 { 10 - lx - 2 } else { lx };
                let light = Rect::new(bar.x + lx, bar.y + ly, 2, 2);
                fill(canvas, light, FIELD, lamp[1]);
                fill(canvas, Rect::new(light.x, light.y, 1, 1), FIELD, lamp[2]);
            }
        }
        if playing {
            self.draw_trail(canvas);
            let spin = frame(self.frames, 4, 2);
            let at = (bx - 10, by - 10);
            Sprite::new(&BALL_ART[spin]).draw(canvas, at, &palette::BALL, FIELD);
        } else {
            let at = (bx - 10, by - 10);
            Sprite::new(&BALL_ART[0]).draw(canvas, at, &palette::BALL, FIELD);
        }
        self.draw_effects(canvas);
        if self.touch_seen {
            draw_pause_button(canvas, self.state != State::Playing);
        }
        match self.state {
            State::Paused => self.draw_pause(canvas),
            State::MatchOver => self.draw_match_over(canvas),
            _ => {}
        }
    }

    /// Fading discs where the ball just was.
    fn draw_trail(&self, canvas: &mut Canvas) {
        let ball = self.ball;
        for (k, radius) in [(4.0, 3.0), (3.0, 4.5), (2.0, 6.0), (1.0, 7.5)] {
            let at = (
                ball.position.x - ball.speed.x * k * 1.5,
                ball.position.y - ball.speed.y * k * 1.5,
            );
            let color = palette::TRAIL[(4.0 - k) as usize % 3];
            fill_disc(canvas, at, radius, color);
        }
    }

    /// Sparks off the bats and walls, and a blast where a point was won.
    fn draw_effects(&self, canvas: &mut Canvas) {
        for &(fx, at) in &self.effects {
            let age = self.frames.saturating_sub(at);
            match fx {
                Fx::Hit(_, x, y) | Fx::Wall(x, y) if age < SPARK_STEPS => {
                    let art = &SPARK[(age * 2 / SPARK_STEPS) as usize];
                    let look = Look::scaled(if matches!(fx, Fx::Wall(..)) { 1 } else { 2 });
                    Sprite::new(art).draw_centered(canvas, (x, y), &palette::SPARK, look, FIELD);
                }
                Fx::Goal(x, y) => {
                    let burst = Burst {
                        center: (x, y),
                        age: age as u32,
                        steps: GOAL_STEPS as u32,
                        scale: 2,
                        speed: 2.0,
                        seed: i64::from(y),
                    };
                    FIRE.draw(canvas, burst, FIELD);
                }
                _ => {}
            }
        }
    }

    /// The two scores, big, in boxes either side of the pause button,
    /// with a pip under each for every match won.
    fn draw_scoreboard(&self, canvas: &mut Canvas) {
        let opponent = if self.one_player { "CPU" } else { "P2" };
        let players = [(&self.player1, "P1"), (&self.player2, opponent)];
        for (i, (box_rect, (player, name))) in SCORE_BOXES.iter().zip(players).enumerate() {
            draw_box(canvas, *box_rect, Some(name));
            let middle = box_rect.x + box_rect.w / 2;
            let color = if i == 0 {
                palette::PLAYER1[2]
            } else {
                palette::PLAYER2[2]
            };
            let score = player.score.to_string();
            centered(canvas, &score, (middle, box_rect.y + 22), color, 4);
            for m in 0..TOTAL_MATCHES as i32 {
                let won = (m as u32) < player.match_score;
                let colors = if won {
                    palette::PIP_WON
                } else {
                    palette::PIP_OPEN
                };
                let at = (middle - 23 + m * 18, box_rect.y + 41);
                Sprite::new(&PIP).draw(canvas, at, &colors, FIELD);
            }
        }
        if self.one_player {
            let level = format!("LEVEL {} / {MAX_LEVEL}", self.computer.level);
            let right = SCORE_BOXES[1];
            let at = (right.x + right.w / 2, right.y + right.h + 10);
            outlined(canvas, &level, at, master::SALMON, master::BLACK, 1, FIELD);
        }
    }

    fn draw_pause(&self, canvas: &mut Canvas) {
        let middle = WIDTH / 2;
        let height = if self.touch_seen { 96 } else { 120 };
        let rect = Rect::new(middle - 150, 112, 300, height);
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 30), GOLD, 3);
        let next = if self.touch_seen {
            "TAP TO CONTINUE."
        } else {
            "SPACE TO CONTINUE."
        };
        centered(canvas, next, (middle, rect.y + 66), WHITE, 2);
        if !self.touch_seen {
            centered(canvas, "M: MAIN MENU", (middle, rect.y + 94), GRAY, 2);
        } else {
            draw_box(canvas, MENU_BUTTON, None);
            let (x, y) = (
                MENU_BUTTON.x + MENU_BUTTON.w / 2,
                MENU_BUTTON.y + MENU_BUTTON.h / 2,
            );
            centered(canvas, "MENU", (x, y), WHITE, 2);
        }
    }

    /// A band in the winner's colours across the court, then how to go on.
    fn draw_match_over(&self, canvas: &mut Canvas) {
        let age = self.frames.saturating_sub(self.match_step);
        let (band, open) = banner::opening(FIELD, HEIGHT / 2 - 50, 40, age, BANNER_GROW);
        let (colors, name) = match self.match_winner {
            1 => (palette::PLATE1, "PLAYER 1"),
            _ if self.one_player => (palette::PLATE2, "COMPUTER"),
            _ => (palette::PLATE2, "PLAYER 2"),
        };
        banner::plate(canvas, band, colors, None, FIELD);
        if open {
            let text = format!("MATCH TO {name}");
            title(canvas, &text, (WIDTH / 2, band.y + 20), master::WHITE, 3);
        }
        if self.blink_on() {
            let next = if self.touch_seen {
                "TAP TO CONTINUE."
            } else {
                "PRESS SPACE TO CONTINUE."
            };
            let at = (WIDTH / 2, HEIGHT / 2 + 25);
            outlined(canvas, next, at, GREEN, master::BLACK, 3, FIELD);
        }
    }

    /// The title: the logo over the court, a rally playing itself, the
    /// choice of players and how to play.
    fn draw_menu(&self, canvas: &mut Canvas) {
        let middle = WIDTH / 2;
        // A rally that plays itself behind the title.
        let span = (WIDTH - 2 * 40) as u64;
        let run = self.frames * 6 % (2 * span);
        let x = 40 + if run < span { run } else { 2 * span - run } as i32;
        let y = 270 + ((self.frames as f32 * 0.07).sin() * 34.0) as i32;
        for (bar_x, colors, mirror) in [
            (0, palette::PLAYER1, false),
            (WIDTH - 10, palette::PLAYER2, true),
        ] {
            draw_bat_shadow(canvas, (bar_x, y - 50));
            draw_bat(canvas, (bar_x, y - 50), &colors, mirror);
        }
        let spin = frame(self.frames, 4, 2);
        Sprite::new(&BALL_ART[spin]).draw(canvas, (x - 10, y - 10), &palette::BALL, FIELD);
        logo(canvas, "PONG", (middle, 48), 12, &palette::LOGO, FIELD);
        let tagline = "PADDLE TENNIS FOR ONE OR TWO";
        outlined(canvas, tagline, (middle, 160), master::SKY, BLACK, 2, FIELD);
        let rules = "FIRST TO 10 TAKES A MATCH, 3 MATCHES THE GAME";
        outlined(canvas, rules, (middle, 184), WHITE, BLACK, 1, FIELD);
        outlined(
            canvas,
            "TITOREBOOT INC.",
            (middle, 3 * HEIGHT / 4 + 3),
            GRAY,
            BLACK,
            1,
            FIELD,
        );
        for option in MenuOption::ALL {
            let area = menu_option_rect(option);
            let selected = option == self.menu_option;
            let center = (area.x + area.w / 2, area.y + area.h / 2);
            if selected {
                draw_box(canvas, area, None);
                let text = if self.blink_on() {
                    format!("> {} <", option.label())
                } else {
                    format!(">  {}  <", option.label())
                };
                centered(canvas, &text, center, YELLOW, 2);
            } else {
                outlined(canvas, option.label(), center, GRAY, BLACK, 2, FIELD);
            }
        }
        let hint = if self.touch_seen {
            "TAP TO START, SLIDE A FINGER TO MOVE."
        } else {
            "UP/DOWN TO CHOOSE, ENTER TO START, SPACE TO PAUSE IN GAME."
        };
        outlined(canvas, hint, (middle, 429), WHITE, BLACK, 2, FIELD);
    }

    /// The winner in gold, the matches won, and what to do next.
    fn draw_game_over(&self, canvas: &mut Canvas) {
        let middle = WIDTH / 2;
        let rect = Rect::new(middle - 280, 70, 560, 300);
        draw_box(canvas, rect, None);
        centered(canvas, "GAME OVER", (middle, rect.y + 26), GOLD, 2);
        let winner = if self.player1.match_score >= TOTAL_MATCHES {
            "PLAYER 1 WINS"
        } else if self.one_player {
            "COMPUTER WINS"
        } else {
            "PLAYER 2 WINS"
        };
        logo(
            canvas,
            winner,
            (middle, rect.y + 52),
            5,
            &palette::WINNER,
            FIELD,
        );
        let y = rect.y + 130;
        centered(canvas, "-", (middle, y), WHITE, 4);
        let (one, two) = (self.player1.match_score, self.player2.match_score);
        centered(
            canvas,
            &one.to_string(),
            (middle - 56, y),
            palette::PLAYER1[2],
            4,
        );
        centered(
            canvas,
            &two.to_string(),
            (middle + 56, y),
            palette::PLAYER2[2],
            4,
        );
        draw_bat(
            canvas,
            (middle - 120, rect.y + 104),
            &palette::PLAYER1,
            false,
        );
        let right = (middle + 110, rect.y + 104);
        draw_bat(canvas, right, &palette::PLAYER2, true);
        let lines: &[&str] = if self.touch_seen {
            &["TAP TO GO MAIN MENU"]
        } else if self.web {
            &["PRESS ENTER FOR REMATCH", "PRESS M TO GO MAIN MENU"]
        } else {
            &[
                "PRESS ENTER FOR REMATCH",
                "PRESS M TO GO MAIN MENU",
                "PRESS ESC TO EXIT",
            ]
        };
        for (i, line) in lines.iter().enumerate() {
            let y = rect.y + 228 + i as i32 * 22;
            centered(canvas, line, (middle, y), WHITE, 2);
        }
    }
}

/// The pause button at the top centre: pause bars, or a play arrow while
/// the game is stopped.
fn draw_pause_button(canvas: &mut Canvas, paused: bool) {
    let button = rect(PAUSE_BUTTON);
    draw_box(canvas, button, None);
    let (px, py) = (button.x + button.w / 2, button.y + button.h / 2);
    if paused {
        for row in -12..12 {
            let width = (20.0 * (1.0 - (row as f32 + 0.5).abs() / 12.0)).round() as i32;
            canvas.fill_rect(Rect::new(px - 8, py + row, width, 1), WHITE);
        }
    } else {
        canvas.fill_rect(Rect::new(px - 11, py - 12, 8, 24), WHITE);
        canvas.fill_rect(Rect::new(px + 3, py - 12, 8, 24), WHITE);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        ("BAT_TOP", vec![&BAT_TOP[..]]),
        ("BAT_MID", vec![&BAT_MID[..]]),
        ("BAT_BOTTOM", vec![&BAT_BOTTOM[..]]),
        ("BALL", BALL.iter().map(|f| &f[..]).collect()),
        ("NET", vec![&NET[..]]),
        ("SPARK", SPARK.iter().map(|f| &f[..]).collect()),
        ("PIP", vec![&PIP[..]]),
    ]
}
