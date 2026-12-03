//! Drawing Kick: the score boxes and clock, the thumb pads, and the view
//! on the pitch that scrolls with the ball: a dark stand of crowd, blue
//! boards, the mown grass with its lines, the goals with their nets, then
//! shadows, players (kit and head for the way they face, legs in stride,
//! flat out when sliding, diving or down) and the ball in depth order,
//! the marker over the human's player with the shot's power, a flash and
//! a banner at a goal, and the screens. Sprites come from `sprites`,
//! colours from `palette`, the shared pieces from `sandbox_ui::pixel`;
//! everything on the pitch is clipped to the view.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    BALL, BALL_SHADOW, BODY_FRONT, BODY_SIDE, HEAD_BACK, HEAD_FRONT, HEAD_SIDE, LYING, LYING_UP,
    MARKER, SHADOW,
};
use kick_core::{
    AREA_RADIUS, Action, CENTER_RADIUS, CHARGE_STEPS, GOAL_BOTTOM, GOAL_DEPTH, GOAL_TOP, PLAYERS,
    Player, STICK_RADIUS, TEAM_SIZE, is_keeper, team_of,
};
use sandbox_ui::pixel::paint::clip;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{
    Dither, Look, Sprite, banner, dither, fill, frame, hash, logo, outlined, ring,
};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, centered, draw_box, draw_button, draw_sound_button, fill_disc, label,
    shade, title,
};
use sandbox_ui::{BLACK, Rgb};

/// A banner's band grows to the view's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The mown stripes across the pitch, this wide.
const STRIPE: f32 = 40.0;
/// The boards round the pitch, this thick.
const BOARD: f32 = 4.0;
/// The board panels change colour this often.
const PANEL: f32 = 48.0;
/// The lines are painted this far inside the boards.
const TOUCHLINE: f32 = 3.0;
/// One head in the crowd per cell this big.
const SEAT: i32 = 6;

/// Where the pitch is on the canvas this frame.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The view's box on the canvas, which everything is clipped to.
    pub area: Rect,
    /// The pitch point at the view's top-left.
    pub origin: Vec2,
}

impl View {
    pub fn new(layout: &Layout, camera: Vec2) -> Self {
        Self {
            area: layout.view,
            origin: layout.origin(camera),
        }
    }

    /// A pitch point in whole canvas pixels.
    pub fn at(&self, p: Vec2) -> (i32, i32) {
        (
            self.area.x + (p.x - self.origin.x).floor() as i32,
            self.area.y + (p.y - self.origin.y).floor() as i32,
        )
    }

    /// A pitch box on the canvas.
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let (cx, cy) = self.at(Vec2::new(x, y));
        Rect::new(cx, cy, w.round() as i32, h.round() as i32)
    }
}

/// `m:ss` of a number of steps, rounded up to the second.
pub fn clock_text(steps: u32) -> String {
    let seconds = steps.div_ceil(60);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// A goal difference with its sign.
pub fn signed(diff: i32) -> String {
    format!("{diff:+}")
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        self.draw_hud(canvas, layout);
        draw_sound_button(canvas, &layout.sound, self.sound_on);
        let lit = self.phase == Phase::Paused;
        let button = &layout.pause;
        draw_button(
            canvas,
            &Button::new(
                button.action,
                if lit { ">" } else { button.label },
                button.rect,
            ),
            if lit { GOLD } else { WHITE },
        );
        self.draw_pads(canvas, layout);
        let view = View::new(layout, self.camera);
        self.draw_pitch(canvas, &view);
        self.draw_play(canvas, &view);
        if self.phase == Phase::Playing {
            self.draw_flash(canvas, &view);
            self.draw_banner(canvas, &view);
            self.draw_stick(canvas);
        }
        if !self.sound_on {
            let area = view.area;
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 34, area.y + area.h - 10),
                DIM,
                BLACK,
                1,
                area,
            );
        }
        self.draw_message(canvas, layout);
    }

    /// The two sides' boxes with their kits and goals, and the clock.
    fn draw_hud(&self, canvas: &mut Canvas, layout: &Layout) {
        let level = format!("LEVEL {}", self.play.level);
        for (team, rect, name) in [
            (0, layout.hud[0], "YOU"),
            (1, layout.hud[2], level.as_str()),
        ] {
            draw_box(canvas, rect, Some(name));
            let (x, y) = sandbox_ui::widgets::center(rect);
            draw_figure(canvas, (rect.x + 14, y + 4), team, TEAM_SIZE - 1, rect);
            let goals = self.play.score[team].to_string();
            centered(canvas, &goals, (x + 8, y + 2), WHITE, 2);
        }
        let rect = layout.hud[1];
        let heading = match self.play.phase {
            MatchPhase::HalfTime { .. } => "HALF TIME",
            MatchPhase::FullTime => "FULL TIME",
            _ if self.play.half == 1 => "1ST HALF",
            _ => "2ND HALF",
        };
        draw_box(canvas, rect, Some(heading));
        let (x, y) = sandbox_ui::widgets::center(rect);
        let time = clock_text(self.play.time_left());
        let color = if self.play.time_left() <= 600 && self.in_play() {
            GOLD
        } else {
            WHITE
        };
        centered(canvas, &time, (x, y + 2), color, 2);
    }

    /// The stick hint, and the PASS (TACKLE without the ball) and SHOOT
    /// pads with the shot's power.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = layout.stick;
        let (x, y) = sandbox_ui::widgets::center(rect);
        ring(canvas, (x, y), STICK_RADIUS as i32, 1, master::NIGHT, rect);
        centered(canvas, "MOVE", (x, y), DIM, 1);
        let held = |zone: Zone| self.touches.iter().any(|t| t.zone == zone);
        let defending = self.phase == Phase::Playing && self.in_play() && !self.attacking();
        let pass = if defending { "TACKLE" } else { "PASS" };
        for (rect, zone, text, colors) in [
            (layout.pass, Zone::Pass, pass, palette::PASS_PAD),
            (layout.shoot, Zone::Shoot, "SHOOT", palette::SHOOT_PAD),
        ] {
            draw_box(canvas, rect, None);
            let (x, y) = sandbox_ui::widgets::center(rect);
            let radius = (rect.h / 2 - 14).min(30);
            let half = (rect.w / 2 - 14 - radius).clamp(0, 24);
            let cy = y - 4;
            let [dark, mid, light] = colors;
            pill(canvas, (x, cy + 2), half, radius, dark);
            let face = if held(zone) { light } else { mid };
            pill(canvas, (x, cy), half, radius - 2, face);
            centered(canvas, text, (x, cy), WHITE, 2);
            if zone == Zone::Shoot {
                let bar = Rect::new(rect.x + 16, rect.y + rect.h - 10, rect.w - 32, 4);
                let [empty, filling, full] = palette::POWER;
                fill(canvas, bar, rect, empty);
                let part = self.play.charge as f32 / CHARGE_STEPS as f32;
                let w = (bar.w as f32 * part).round() as i32;
                let color = if self.play.charge >= CHARGE_STEPS {
                    full
                } else {
                    filling
                };
                fill(canvas, Rect::new(bar.x, bar.y, w, bar.h), rect, color);
            }
        }
    }

    /// The stand, boards, grass, lines and goals.
    fn draw_pitch(&self, canvas: &mut Canvas, view: &View) {
        let area = view.area;
        fill(canvas, area, area, palette::STAND);
        draw_crowd(canvas, view);
        let [shadow, board, rail] = palette::BOARDS;
        let outer = view.rect(-BOARD, -BOARD, LENGTH + 2.0 * BOARD, WIDTH + 2.0 * BOARD);
        fill(canvas, outer, area, shadow);
        // Panels along the long sides and the ends.
        let mut x = -BOARD;
        let mut k = 0;
        while x < LENGTH + BOARD {
            let color = if k % 2 == 0 { board } else { palette::PANEL };
            let w = PANEL.min(LENGTH + BOARD - x);
            for y in [-BOARD + 1.0, WIDTH] {
                fill(canvas, view.rect(x, y, w, BOARD - 1.0), area, color);
            }
            x += PANEL;
            k += 1;
        }
        for x in [-BOARD + 1.0, LENGTH] {
            fill(canvas, view.rect(x, 0.0, BOARD - 1.0, WIDTH), area, board);
        }
        // The grass in mown stripes: the light ones dithered, the pattern
        // pinned to the pitch so it does not shimmer as the view scrolls.
        let [dark, light, line] = palette::GRASS;
        let pitch = view.rect(0.0, 0.0, LENGTH, WIDTH);
        fill(canvas, pitch, area, dark);
        let anchor = Rect::new(
            area.x - (area.x - pitch.x).rem_euclid(2),
            area.y - (area.y - pitch.y).rem_euclid(2),
            area.w + 2,
            area.h + 2,
        );
        let stripes = (LENGTH / STRIPE).ceil() as i32;
        for k in (1..stripes).step_by(2) {
            let x = k as f32 * STRIPE;
            let w = STRIPE.min(LENGTH - x);
            if let Some(stripe) = clip(view.rect(x, 0.0, w, WIDTH), area) {
                dither(canvas, stripe, Dither::Half, light, anchor);
            }
        }
        // The rail on top of the boards, next to the grass.
        let rim = Rect::new(pitch.x - 1, pitch.y - 1, pitch.w + 2, pitch.h + 2);
        outline(canvas, rim, rail, area);
        // The lines.
        let inner = view.rect(
            TOUCHLINE,
            TOUCHLINE,
            LENGTH - 2.0 * TOUCHLINE,
            WIDTH - 2.0 * TOUCHLINE,
        );
        outline(canvas, inner, line, area);
        let (mx, my) = view.at(Vec2::new(LENGTH / 2.0, WIDTH / 2.0));
        fill(canvas, Rect::new(mx, inner.y, 1, inner.h), area, line);
        ring(canvas, (mx, my), CENTER_RADIUS as i32, 1, line, area);
        fill(canvas, Rect::new(mx - 1, my - 1, 3, 3), area, line);
        let on_grass = clip(inner, area);
        for x in [0.0, LENGTH] {
            let (gx, gy) = view.at(Vec2::new(x, WIDTH / 2.0));
            if let Some(grass) = on_grass {
                ring(canvas, (gx, gy), AREA_RADIUS as i32, 1, line, grass);
            }
            let spot = if x > 0.0 { gx - 44 } else { gx + 43 };
            fill(canvas, Rect::new(spot, gy, 2, 2), area, line);
        }
        for x in [-GOAL_DEPTH, LENGTH] {
            draw_goal(canvas, view, x);
        }
    }

    /// Shadows, then players and the ball from the back of the pitch to
    /// the front, then the marker over the human's player.
    fn draw_play(&self, canvas: &mut Canvas, view: &View) {
        let area = view.area;
        let m = &self.play;
        let shadow = Sprite::new(&SHADOW);
        for p in &m.players {
            let (x, y) = view.at(p.pos);
            shadow.draw(canvas, (x - 4, y + 1), &solid(master::BLACK), area);
        }
        let (bx, by) = view.at(m.ball.pos);
        if m.ball.z > 1.0 {
            Sprite::new(&BALL_SHADOW).draw(canvas, (bx - 2, by + 1), &solid(master::BLACK), area);
        }
        // Back to front: each player at their feet, the ball at the
        // grass under it.
        let mut order: Vec<Option<usize>> = (0..PLAYERS).map(Some).collect();
        order.push(None);
        let depth = |item: &Option<usize>| match item {
            Some(i) => m.players[*i].pos.y,
            None => m.ball.pos.y + 0.5,
        };
        order.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
        for item in order {
            match item {
                Some(i) => draw_player(canvas, view, &m.players[i], i),
                None => {
                    let rolling = m.ball.speed() > 0.3;
                    let art = if rolling { frame(self.steps, 4, 2) } else { 0 };
                    let lift = m.ball.z.round() as i32;
                    Sprite::new(&BALL[art]).draw(
                        canvas,
                        (bx - 2, by - 2 - lift),
                        &palette::BALL,
                        area,
                    );
                }
            }
        }
        if self.phase == Phase::Playing && !matches!(m.phase, MatchPhase::FullTime) {
            let p = m.players[m.controlled];
            let (x, y) = view.at(p.pos);
            let bob = frame(self.steps, 10, 2) as i32;
            Sprite::new(&MARKER).draw(canvas, (x - 3, y - 19 - bob), &palette::MARKER, area);
            if m.charge > 0 {
                let [empty, filling, full] = palette::POWER;
                let bar = Rect::new(x - 7, y + 5, 14, 3);
                fill(canvas, bar, area, empty);
                let w = 1 + (12 * m.charge / CHARGE_STEPS) as i32;
                let color = if m.charge >= CHARGE_STEPS {
                    full
                } else {
                    filling
                };
                fill(canvas, Rect::new(x - 6, y + 6, w, 1), area, color);
            }
        }
    }

    /// A goal: the view flashes light for two steps, then a dither of
    /// gold for two more.
    fn draw_flash(&self, canvas: &mut Canvas, view: &View) {
        let Some(at) = self.flash else {
            return;
        };
        let area = view.area;
        match self.steps.saturating_sub(at) {
            0..2 => fill(canvas, area, area, palette::FLASH[0]),
            2..4 => dither(canvas, area, Dither::Half, palette::FLASH[1], area),
            _ => {}
        }
    }

    fn draw_banner(&self, canvas: &mut Canvas, view: &View) {
        let Some(shown) = self.banner_now() else {
            return;
        };
        let area = view.area;
        let middle = area.x + area.w / 2;
        let age = (self.steps + BANNER_STEPS).saturating_sub(shown.until);
        let height = if shown.sub.is_some() { 38 } else { 26 };
        let (band, open) = banner::opening(area, area.y + 36, height, age, BANNER_GROW);
        let plate = if shown.goal {
            palette::GOAL_PLATE
        } else {
            palette::PLATE
        };
        banner::plate(canvas, band, plate, None, area);
        if open {
            title(canvas, &shown.text, (middle, band.y + 13), WHITE, 2);
            if let Some(sub) = &shown.sub {
                let color = if shown.goal { BLACK } else { WHITE };
                centered(canvas, sub, (middle, band.y + 28), color, 1);
            }
        }
    }

    /// The thumbstick where its thumb landed, the knob where it points.
    fn draw_stick(&self, canvas: &mut Canvas) {
        let whole = Rect::new(0, 0, canvas.width(), canvas.height());
        let Some((origin, tilt)) = stick(&self.touches) else {
            return;
        };
        let at = (origin.x as i32, origin.y as i32);
        ring(canvas, at, STICK_RADIUS as i32, 1, WHITE, whole);
        let knob = origin + tilt * STICK_RADIUS;
        let color = palette::KITS[0][2];
        fill_disc(canvas, (knob.x, knob.y), 9.0, shade(color, -0.4));
        fill_disc(canvas, (knob.x, knob.y), 7.0, color);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let score = format!("{} - {}", self.play.score[0], self.play.score[1]);
        let run = format!("GOAL DIFF {}", signed(self.run_diff));
        let best = format!("BEST {}", self.best);
        let next = format!("NEXT: LEVEL {}", self.level);
        let again = format!("REPLAY LEVEL {}", self.level);
        let tap = if (self.steps / 30) % 3 == 2 {
            DIM
        } else {
            WHITE
        };
        let mut lines: Vec<(&str, Rgb)> = match (self.phase, self.result) {
            (Phase::Ready, _) => return self.draw_title(canvas, layout),
            (Phase::Paused, _) => {
                let lines = [("PAUSED", GOLD), ("TAP TO GO ON", WHITE)];
                self.draw_panel(canvas, layout, &lines, 52);
                draw_button(canvas, &layout.menu_button(), WHITE);
                return;
            }
            (Phase::Playing, _) => return,
            (Phase::Result, Some(MatchResult::Win)) => {
                vec![("YOU WIN!", GOLD), (&score, WHITE), (&next, WHITE)]
            }
            (Phase::Result, _) => vec![("DRAW", GOLD), (&score, WHITE), (&again, WHITE)],
            (Phase::Over, _) => vec![("YOU LOSE", GOLD), (&score, WHITE), ("RUN OVER", DIM)],
        };
        lines.push((&run, WHITE));
        if self.new_best {
            lines.push(("NEW BEST!", GREEN));
        } else {
            lines.push((&best, DIM));
        }
        lines.push(("TAP TO GO ON", tap));
        self.draw_panel(canvas, layout, &lines, 0);
    }

    /// A box in the middle of the view with a line of text per entry,
    /// `room` pixels left free at its bottom.
    fn draw_panel(&self, canvas: &mut Canvas, layout: &Layout, lines: &[(&str, Rgb)], room: i32) {
        let area = layout.view;
        let middle = area.x + area.w / 2;
        let height = 20 + lines.len() as i32 * 24 + room;
        let rect = Rect::new(
            area.x + 30,
            area.y + area.h / 2 - height / 2 + room / 2,
            area.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.iter().enumerate() {
            let y = rect.y + 22 + i as i32 * 24;
            centered(canvas, text, (middle, y), *color, 2);
        }
    }

    /// The ready screen: the logo, a tagline, what the pads do, START and
    /// the best run, in a panel on the view.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.view;
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 8, area.y + 8, area.w - 16, area.h - 16);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "KICK",
            (middle, panel.y + 14),
            6,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "5-A-SIDE ARCADE SOCCER",
            (middle, panel.y + 66),
            master::LIME,
            1,
        );
        let legend = [
            ("PASS", "PASS, OR SLIDE IN TO TACKLE"),
            ("SHOOT", "HOLD FOR POWER, STEER TO CURL"),
            ("WIN", "TO FACE THE NEXT LEVEL"),
        ];
        for (k, (key, text)) in legend.iter().enumerate() {
            let y = panel.y + 88 + k as i32 * 16;
            label(canvas, key, (panel.x + 16, y), GOLD, 1);
            label(canvas, text, (panel.x + 64, y), WHITE, 1);
        }
        let best = format!("BEST GOAL DIFF {}", self.best);
        centered(canvas, &best, (middle, panel.y + 150), DIM, 1);
        let button = layout.go_button();
        self.draw_scene(canvas, (middle, (panel.y + 162 + button.rect.y) / 2), panel);
        let blink = if (self.steps / 30) % 3 == 2 {
            DIM
        } else {
            WHITE
        };
        draw_button(canvas, &button, blink);
        let help = if layout.portrait {
            "STICK MOVES, PADS PASS AND SHOOT"
        } else {
            "ARROWS MOVE  Z: PASS  X: SHOOT"
        };
        centered(canvas, help, (middle, panel.y + panel.h - 14), DIM, 1);
    }
}

impl Game {
    /// The ready screen's picture: a blue player dribbling at a red one,
    /// as big as the room between the legend and START allows.
    fn draw_scene(&self, canvas: &mut Canvas, (x, y): (i32, i32), area: Rect) {
        let scale = if area.h > 300 { 3 } else { 2 };
        let look = |flip_x: bool| Look {
            flip_x,
            flip_y: false,
            scale,
        };
        let stride = frame(self.steps, 8, 2);
        let s = scale;
        for (team, at, flip) in [(0, x - 24 * s, false), (1, x + 24 * s, true)] {
            let (kit, head) = looks(team * TEAM_SIZE + 2 + team);
            let shadow = Sprite::new(&SHADOW);
            shadow.draw_as(
                canvas,
                (at - 4 * s, y + s),
                &solid(master::BLACK),
                look(false),
                area,
            );
            let body = Sprite::new(&BODY_SIDE[if team == 0 { stride } else { 0 }]);
            body.draw_as(canvas, (at - 5 * s, y - 7 * s), &kit, look(flip), area);
            let hx = if flip { at - 4 * s } else { at - 2 * s };
            Sprite::new(&HEAD_SIDE).draw_as(canvas, (hx, y - 12 * s), &head, look(flip), area);
        }
        let ball = Sprite::new(&BALL[frame(self.steps, 6, 2)]);
        ball.draw_as(
            canvas,
            (x - 14 * s, y - s),
            &palette::BALL,
            look(false),
            area,
        );
    }
}

/// A pad's face: a pill `2 * half` wide between the centres of its round
/// ends, centred on `(x, y)`.
fn pill(canvas: &mut Canvas, (x, y): (i32, i32), half: i32, radius: i32, color: Rgb) {
    for end in [x - half, x + half] {
        fill_disc(canvas, (end as f32, y as f32), radius as f32, color);
    }
    canvas.fill_rect(Rect::new(x - half, y - radius, 2 * half, 2 * radius), color);
}

/// A one-pixel frame round `rect`, clipped to `area`.
fn outline(canvas: &mut Canvas, rect: Rect, color: Rgb, area: Rect) {
    for edge in [
        Rect::new(rect.x, rect.y, rect.w, 1),
        Rect::new(rect.x, rect.y + rect.h - 1, rect.w, 1),
        Rect::new(rect.x, rect.y, 1, rect.h),
        Rect::new(rect.x + rect.w - 1, rect.y, 1, rect.h),
    ] {
        fill(canvas, edge, area, color);
    }
}

/// Heads in the stand round the boards: one per seat, coloured by
/// `hash` of the seat so the crowd stays put as the view scrolls.
fn draw_crowd(canvas: &mut Canvas, view: &View) {
    let area = view.area;
    let (x0, y0) = (view.origin.x as i32, view.origin.y as i32);
    let first = |v: i32| v.div_euclid(SEAT) * SEAT;
    let boards = (-BOARD - 2.0, LENGTH + BOARD + 2.0, WIDTH + BOARD + 2.0);
    let mut sy = first(y0);
    while sy < y0 + area.h {
        let mut sx = first(x0);
        while sx < x0 + area.w {
            let (fx, fy) = (sx as f32, sy as f32);
            let on_pitch = fx + SEAT as f32 > boards.0
                && fx < boards.1
                && fy + SEAT as f32 > boards.0
                && fy < boards.2;
            if !on_pitch {
                let pick = hash(i64::from(sx / SEAT), i64::from(sy / SEAT), 11);
                let color = palette::CROWD[(pick * palette::CROWD.len() as f32) as usize % 5];
                let (cx, cy) = view.at(Vec2::new(fx, fy));
                let nod = i32::from(pick > 0.9);
                fill(canvas, Rect::new(cx + 2, cy + 1 + nod, 2, 2), area, color);
                fill(
                    canvas,
                    Rect::new(cx + 1, cy + 3 + nod, 4, 2),
                    area,
                    master::NIGHT,
                );
            }
            sx += SEAT;
        }
        sy += SEAT;
    }
}

/// A goal whose net starts at `x`: the dark inside, the mesh, the frame,
/// and the posts and bar along the goal line.
fn draw_goal(canvas: &mut Canvas, view: &View, x: f32) {
    let area = view.area;
    let [inside, mesh, frame_color] = palette::NET;
    let net = view.rect(x, GOAL_TOP, GOAL_DEPTH, GOAL_BOTTOM - GOAL_TOP);
    fill(canvas, net, area, inside);
    let mut k = 2;
    while k < net.w {
        fill(canvas, Rect::new(net.x + k, net.y, 1, net.h), area, mesh);
        k += 3;
    }
    let mut k = 2;
    while k < net.h {
        fill(canvas, Rect::new(net.x, net.y + k, net.w, 1), area, mesh);
        k += 3;
    }
    outline(canvas, net, mesh, area);
    let line = if x < 0.0 { 0.0 } else { LENGTH };
    let (lx, top) = view.at(Vec2::new(line, GOAL_TOP));
    let (_, bottom) = view.at(Vec2::new(line, GOAL_BOTTOM));
    let bar_x = if x < 0.0 { lx - 2 } else { lx };
    fill(
        canvas,
        Rect::new(bar_x, top, 2, bottom - top + 1),
        area,
        frame_color,
    );
    for y in [top, bottom] {
        fill(canvas, Rect::new(bar_x - 1, y - 1, 4, 3), area, frame_color);
    }
}

/// The kit and head palettes of player `i`.
fn looks(i: usize) -> (Palette, Palette) {
    let team = team_of(i);
    let kit = if is_keeper(i) {
        palette::KEEPERS[team]
    } else {
        palette::KITS[team]
    };
    (kit, palette::HEADS[i % TEAM_SIZE])
}

/// A standing player of `team` in slot `slot`, facing the viewer, feet at
/// `(x, y)`: the HUD's badge.
fn draw_figure(canvas: &mut Canvas, (x, y): (i32, i32), team: usize, slot: usize, area: Rect) {
    let (kit, head) = looks(team * TEAM_SIZE + slot);
    Sprite::new(&BODY_FRONT[0]).draw(canvas, (x - 5, y - 7), &kit, area);
    Sprite::new(&HEAD_FRONT).draw(canvas, (x - 3, y - 12), &head, area);
}

/// A player at their feet: the kit for the way they face with the legs
/// in stride as they run and the head on top, or flat out.
fn draw_player(canvas: &mut Canvas, view: &View, p: &Player, i: usize) {
    let area = view.area;
    let (x, y) = view.at(p.pos);
    let (kit, head) = looks(i);
    let flat = match p.action {
        Action::Run => None,
        // Feet first along the slide.
        Action::Slide { dir, .. } => Some(-dir),
        // Head first along the dive.
        Action::Dive { vel, .. } => Some(vel),
        Action::Down { .. } => Some(p.facing),
    };
    if let Some(head_way) = flat {
        if head_way.x.abs() >= head_way.y.abs() {
            let right = head_way.x >= 0.0;
            let look = Look {
                flip_x: !right,
                flip_y: false,
                scale: 1,
            };
            Sprite::new(&LYING).draw_as(canvas, (x - 6, y - 4), &kit, look, area);
            let hx = if right { x + 5 } else { x - 11 };
            Sprite::new(&HEAD_SIDE).draw_as(canvas, (hx, y - 4), &head, look, area);
        } else {
            let down = head_way.y >= 0.0;
            let look = Look {
                flip_x: false,
                flip_y: !down,
                scale: 1,
            };
            Sprite::new(&LYING_UP).draw_as(canvas, (x - 3, y - 6), &kit, look, area);
            let hy = if down { y + 5 } else { y - 10 };
            Sprite::new(&HEAD_BACK).draw_as(canvas, (x - 3, hy), &head, look, area);
        }
        return;
    }
    let f = p.facing;
    let stride = if p.vel.length() > 0.3 {
        (p.run / 6.0) as usize % 2
    } else {
        0
    };
    if f.x.abs() > f.y.abs() * 1.2 {
        let look = Look {
            flip_x: f.x < 0.0,
            flip_y: false,
            scale: 1,
        };
        Sprite::new(&BODY_SIDE[stride]).draw_as(canvas, (x - 5, y - 7), &kit, look, area);
        let hx = if f.x < 0.0 { x - 4 } else { x - 2 };
        Sprite::new(&HEAD_SIDE).draw_as(canvas, (hx, y - 12), &head, look, area);
    } else {
        Sprite::new(&BODY_FRONT[stride]).draw(canvas, (x - 5, y - 7), &kit, area);
        let face = if f.y > 0.0 { &HEAD_FRONT } else { &HEAD_BACK };
        Sprite::new(face).draw(canvas, (x - 3, y - 12), &head, area);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("BODY_FRONT", BODY_FRONT.iter().map(|f| &f[..]).collect()),
        ("BODY_SIDE", BODY_SIDE.iter().map(|f| &f[..]).collect()),
        ("HEAD_FRONT", vec![&HEAD_FRONT[..]]),
        ("HEAD_BACK", vec![&HEAD_BACK[..]]),
        ("HEAD_SIDE", vec![&HEAD_SIDE[..]]),
        ("LYING", vec![&LYING[..]]),
        ("LYING_UP", vec![&LYING_UP[..]]),
        ("BALL", BALL.iter().map(|f| &f[..]).collect()),
        ("SHADOW", vec![&SHADOW[..]]),
        ("BALL_SHADOW", vec![&BALL_SHADOW[..]]),
        ("MARKER", vec![&MARKER[..]]),
    ]
}
