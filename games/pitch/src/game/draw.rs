//! Drawing Pitch: the line score, the inning and count boxes, the stick
//! and the A and B buttons, and the view: from behind the pitcher for
//! the duel at the plate (sky and stands, the outfield wall in the home
//! team's colours, mown grass, the dirt and the plate, umpire, catcher,
//! a big batter swinging a bat and the pitcher throwing, the ball
//! shrinking as it flies), or from above for a ball in play (the whole
//! park, fielders and runners in their teams' colours, the ball and its
//! shadow). Banners for calls, bigger and striped for big plays, with
//! fireworks for a home run. Sprites come from `sprites`, colours from
//! `palette`, the shared pieces from `sandbox_ui::pixel`; everything in
//! the view is clipped to it. The menu screens are drawn by `screens`.

use super::*;
use crate::palette::{self, Park, kit, park};
use crate::sprites::{
    BAG, BATTER, BATTER_FACE, CATCHER, FACE_LEFT, PITCHER, PITCHER_GLOVE, PITCHER_SHOULDER, PLAYER,
    UMPIRE,
};
use pitch_core::field::{FENCE, Holding, base_pos, base_toward};
use pitch_core::pitch::{SWING_TO_CONTACT, ZONE_HALF_W, ZONE_HIGH, ZONE_LOW};
use pitch_core::{INNINGS, Phase as GamePhase};
use sandbox_ui::pixel::blast::FIRE;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{
    Burst, Dither, Look, Sprite, banner, dither, fill, frame, hash, logo, outlined, ring,
};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, WHITE, center, centered, draw_box, draw_button, draw_sound_button,
    fill_capsule, fill_disc, label, shade, title,
};
use sandbox_ui::{BLACK, Rgb};

/// A banner's band grows to the view's width over this many steps.
const BANNER_GROW: u64 = 8;
/// Field view: pixels per foot, and home plate's place in the view.
pub const FIELD_SCALE: f32 = 0.55;
pub const HOME_AT: (i32, i32) = (176, 222);
/// Pitch view: pixels per foot at the plate and at the pitcher's hand,
/// and the plate's ground line in the view.
pub const K_FAR: f32 = 16.0;
pub const K_NEAR: f32 = 40.0;
pub const PLATE_Y: i32 = 112;
/// The ground under the pitcher's hand, below the view (the camera
/// looks down past him).
const NEAR_Y: i32 = 374;
/// The pitch view's horizon rows: the sky, the stands, the wall.
const SKY_H: i32 = 22;
const STANDS_H: i32 = 36;
const WALL_H: i32 = 6;

/// Where a point of the pitch frame (`p` of the way to the plate, `at`
/// feet across and up) lands in the view, and the pixels per foot there.
pub fn project(view: Rect, p: f32, at: V2) -> (f32, f32, f32) {
    let ratio = K_NEAR / K_FAR;
    let z = 1.0 + (ratio - 1.0) * p.clamp(0.0, 1.0);
    let w = (1.0 - 1.0 / z) / (1.0 - 1.0 / ratio);
    let k = K_NEAR / z;
    let ground = NEAR_Y as f32 + (PLATE_Y - NEAR_Y) as f32 * w;
    let cx = (view.x + view.w / 2) as f32;
    (cx + at.x * k, view.y as f32 + ground - at.y * k, k)
}

/// A field point (feet) in the field view.
pub fn field_to_view(view: Rect, at: V2) -> (i32, i32) {
    (
        view.x + HOME_AT.0 + (at.x * FIELD_SCALE).round() as i32,
        view.y + HOME_AT.1 - (at.y * FIELD_SCALE).round() as i32,
    )
}

/// The bat's angle (degrees, screen y down) and length (art pixels)
/// and the hands' place on the batter (art pixels), `age` steps into a
/// swing: back over the shoulder, round towards us, level over the
/// plate at contact, then wrapped up the other side.
pub fn bat_pose(age: Option<u32>) -> (f32, f32, (f32, f32)) {
    const KEYS: [(f32, f32, f32, (f32, f32)); 4] = [
        (0.0, -60.0, 15.0, (14.0, 11.0)),
        (4.0, 20.0, 8.0, (12.0, 14.0)),
        (SWING_TO_CONTACT as f32, 185.0, 17.0, (8.0, 15.0)),
        (16.0, 240.0, 13.0, (7.0, 12.0)),
    ];
    let Some(age) = age else {
        return (KEYS[0].1, KEYS[0].2, KEYS[0].3);
    };
    let t = age as f32;
    for pair in KEYS.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.0 {
            let f = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            let lerp = |x: f32, y: f32| x + (y - x) * f;
            return (
                lerp(a.1, b.1),
                lerp(a.2, b.2),
                (lerp(a.3.0, b.3.0), lerp(a.3.1, b.3.1)),
            );
        }
    }
    let last = KEYS[3];
    (last.1, last.2, last.3)
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        self.draw_line_score(canvas, layout.line);
        self.draw_inning(canvas, layout.inning);
        self.draw_count(canvas, layout.count);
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
        draw_sound_button(canvas, &layout.sound, self.sound_on);
        let subs = matches!(self.phase, Phase::Playing | Phase::Subs);
        draw_button(
            canvas,
            &layout.sub,
            if subs { WHITE } else { master::NIGHT },
        );
        self.draw_pads(canvas, layout);
        self.draw_view(canvas, layout);
        self.draw_status(canvas, layout.status);
        if self.phase == Phase::Playing {
            self.draw_stick(canvas);
        }
    }

    /// The club on a side of the game shown.
    fn club(&self, side: usize) -> &Club {
        &self.ballgame.clubs[side]
    }

    /// The line score: each side's runs by inning, runs and hits.
    fn draw_line_score(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, None);
        let g = &self.ballgame;
        let columns = g.inning.clamp(INNINGS, 9) as i32;
        let first = (g.inning as i32 - columns).max(0);
        let code_w = 44;
        let tail = 52;
        let col = ((rect.w - 16 - code_w - tail) / columns).min(26);
        let x0 = rect.x + 8 + code_w;
        let rows = [rect.y + 7, rect.y + 19, rect.y + 31];
        for c in 0..columns {
            let inning = (first + c + 1) as u32;
            let x = x0 + c * col + col / 2;
            let color = if inning == g.inning && self.phase != Phase::Ready {
                GOLD
            } else {
                DIM
            };
            centered(canvas, &inning.to_string(), (x, rows[0] + 3), color, 1);
        }
        let rx = rect.x + rect.w - tail - 4;
        centered(canvas, "R", (rx + 14, rows[0] + 3), DIM, 1);
        centered(canvas, "H", (rx + 38, rows[0] + 3), DIM, 1);
        for side in 0..2 {
            let y = rows[side + 1];
            let club = self.club(side);
            let (jersey, trim) = palette::kit_colors(club.kit);
            fill(canvas, Rect::new(rect.x + 8, y, 4, 7), rect, jersey);
            fill(canvas, Rect::new(rect.x + 12, y, 3, 7), rect, trim);
            let you = self.phase != Phase::Ready && side == self.side;
            let code = club.code.as_str();
            label(
                canvas,
                code,
                (rect.x + 18, y),
                if you { GOLD } else { WHITE },
                1,
            );
            for c in 0..columns {
                let inning = (first + c) as usize;
                let x = x0 + c * col + col / 2;
                let text = match g.runs[side].get(inning) {
                    Some(runs) => runs.to_string(),
                    None if side == 1
                        && g.phase == GamePhase::Over
                        && inning + 1 == g.runs[0].len() =>
                    {
                        "X".to_string()
                    }
                    None => continue,
                };
                centered(canvas, &text, (x, y + 3), WHITE, 1);
            }
            centered(
                canvas,
                &g.score(side).to_string(),
                (rx + 14, y + 3),
                GOLD,
                1,
            );
            centered(
                canvas,
                &g.hits[side].to_string(),
                (rx + 38, y + 3),
                WHITE,
                1,
            );
        }
    }

    fn draw_inning(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("INNING"));
        let g = &self.ballgame;
        let half = if g.half == 0 { "TOP" } else { "BOT" };
        let text = format!("{half} {}", g.inning);
        let scale = if pixelfont::text_size(&text, 2).0 <= rect.w - 12 {
            2
        } else {
            1
        };
        let (x, y) = center(rect);
        centered(canvas, &text, (x, y + 2), WHITE, scale);
    }

    /// Balls, strikes and outs as lamps, and the bases taken.
    fn draw_count(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("COUNT"));
        let g = &self.ballgame;
        let rows = [
            ("B", g.balls, 3, GREEN),
            ("S", g.strikes, 2, GOLD),
            ("O", g.outs, 2, master::RED),
        ];
        for (i, (name, lit, lamps, color)) in rows.into_iter().enumerate() {
            let y = rect.y + 8 + i as i32 * 11;
            label(canvas, name, (rect.x + 8, y), DIM, 1);
            for k in 0..lamps {
                let on = k < lit;
                let c = if on { color } else { master::NIGHT };
                fill_disc(
                    canvas,
                    (rect.x as f32 + 22.0 + k as f32 * 10.0, y as f32 + 3.5),
                    3.5,
                    c,
                );
            }
        }
        // The diamond, home at the bottom.
        let (dx, dy) = (rect.x + rect.w - 30, rect.y + 24);
        let spots = [(dx + 11, dy), (dx, dy - 11), (dx - 11, dy), (dx, dy + 11)];
        for (b, (x, y)) in spots.into_iter().enumerate() {
            let taken = b < 3 && g.field.standing(b as u8 + 1);
            let color = if taken { GOLD } else { master::NIGHT };
            for r in 0..4 {
                canvas.fill_rect(Rect::new(x - r, y - 3 + r, 2 * r + 1, 1), color);
                canvas.fill_rect(Rect::new(x - r, y + 3 - r, 2 * r + 1, 1), color);
            }
        }
    }

    /// What the A and B buttons do now.
    pub fn button_labels(&self) -> (&'static str, &'static str) {
        let g = &self.ballgame;
        if g.in_field {
            if g.human_fields() {
                ("THROW", "THROW")
            } else {
                ("BACK", "RUN")
            }
        } else if g.human_fields() {
            ("PITCH", "TYPE")
        } else {
            ("SWING", "STEAL")
        }
    }

    /// The stick hint and the A and B buttons.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout) {
        let (x, y) = center(layout.stick);
        ring(
            canvas,
            (x, y),
            STICK_RADIUS as i32,
            1,
            master::NIGHT,
            layout.stick,
        );
        centered(canvas, "STICK", (x, y), DIM, 1);
        let (a, b) = self.button_labels();
        let held = |zone: Zone| self.touches.iter().any(|t| t.zone == zone);
        for (rect, name, text, color, zone) in [
            (layout.a, "A", a, master::RED, Zone::A),
            (layout.b, "B", b, master::BLUE, Zone::B),
        ] {
            draw_box(canvas, rect, None);
            let (x, y) = center(rect);
            let radius = (rect.w.min(rect.h) as f32 / 2.0 - 18.0).min(34.0);
            let down = held(zone);
            fill_disc(
                canvas,
                (x as f32, y as f32 - 6.0),
                radius + 3.0,
                shade(color, -0.6),
            );
            let face = if down { shade(color, 0.3) } else { color };
            fill_disc(canvas, (x as f32, y as f32 - 7.0), radius, face);
            centered(canvas, name, (x, y - 7), WHITE, 3);
            if self.phase == Phase::Playing {
                centered(canvas, text, (x, rect.y + rect.h - 12), WHITE, 1);
            }
        }
    }

    /// The thumbstick where its thumb landed, the knob where it points.
    fn draw_stick(&self, canvas: &mut Canvas) {
        let whole = Rect::new(0, 0, canvas.width(), canvas.height());
        if let Some((origin, tilt)) = stick(&self.touches) {
            ring(canvas, origin, STICK_RADIUS as i32, 1, WHITE, whole);
            let knob = (
                origin.0 as f32 + tilt.x * STICK_RADIUS,
                origin.1 as f32 - tilt.y * STICK_RADIUS,
            );
            fill_disc(canvas, knob, 9.0, shade(GOLD, -0.4));
            fill_disc(canvas, knob, 7.0, GOLD);
        }
    }

    /// The line under the view: what to do now.
    fn draw_status(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, None);
        let text = self.status_text();
        let (x, y) = center(rect);
        centered(canvas, &text, (x, y), WHITE, 1);
    }

    /// What the status line says.
    pub fn status_text(&self) -> String {
        let g = &self.ballgame;
        match self.phase {
            Phase::Ready => match self.mode {
                Mode::Quick => "1 QUICK  2 SEASON  3 LEAGUE  T TEAMS".to_string(),
                Mode::Season => self.season_line(),
                Mode::League => self.league_line(),
            },
            Phase::Paused => "PAUSED".to_string(),
            Phase::Over if self.mode == Mode::Season => self.season_line(),
            Phase::Over => "TAP TO GO ON".to_string(),
            Phase::Subs => "BETWEEN BATTERS: A NEW ARM OR A PINCH HITTER".to_string(),
            Phase::Teams => "PICK A TEAM TO BUILD".to_string(),
            Phase::Builder => "NAME IT, DRESS IT, PICK ITS PARK".to_string(),
            Phase::Roster => "LEFT/RIGHT: PLAYER. CASH BUYS RATINGS".to_string(),
            Phase::Picker => "ARROWS AND A, OR TAP THE LETTERS".to_string(),
            Phase::Setup => "UP TO 6 CLUBS, EACH YOURS OR THE CPU'S".to_string(),
            Phase::League => "CPU GAMES PLAY THEMSELVES".to_string(),
            Phase::Playing => {
                let side = g.batting();
                let batter = format!(
                    "{} {}. {}",
                    self.club(side).code,
                    g.order[side] + 1,
                    g.at_bat().name
                );
                match (g.in_field, g.human_fields(), g.phase) {
                    (true, true, _) => "RUN TO THE BALL, AIM AND THROW".to_string(),
                    (true, false, _) => "B SENDS THE RUNNERS, A CALLS THEM BACK".to_string(),
                    (false, true, GamePhase::Windup) => {
                        let side = g.fielding();
                        let arm = ((1.0 - g.fatigue(side)) * 100.0).round() as u32;
                        format!("{}  AIM, THEN A  ARM {arm}", g.kind.name())
                    }
                    (false, true, GamePhase::Flight) => "STEER IT WITH THE STICK!".to_string(),
                    (false, false, GamePhase::Windup) if g.steal => {
                        format!("{batter}  STEAL IS ON")
                    }
                    (false, false, GamePhase::Windup) => format!("{batter}  MOVE IN THE BOX"),
                    (false, false, GamePhase::Flight) => "SWING!".to_string(),
                    _ => batter,
                }
            }
        }
    }

    fn draw_view(&self, canvas: &mut Canvas, layout: &Layout) {
        let view = layout.view;
        let g = &self.ballgame;
        let colors = park(g.night, g.field.turf);
        let in_field = g.in_field && self.phase != Phase::Ready;
        if in_field {
            self.draw_field_view(canvas, view, &colors);
        } else {
            self.draw_pitch_view(canvas, view, &colors);
        }
        canvas.outline(
            Rect::new(view.x - 1, view.y - 1, view.w + 2, view.h + 2),
            master::NIGHT,
            1,
        );
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (view.x + 34, view.y + view.h - 10),
                DIM,
                BLACK,
                1,
                view,
            );
        }
        match self.phase {
            Phase::Ready => self.draw_title(canvas, layout),
            phase if phase.menu() => self.draw_menu(canvas, view),
            Phase::Paused => {
                self.draw_panel(
                    canvas,
                    view,
                    &[("PAUSED", GOLD), ("TAP TO GO ON", WHITE)],
                    44,
                );
                draw_button(canvas, &layout.menu_button(), WHITE);
            }
            Phase::Over => self.draw_over(canvas, view),
            _ => {
                self.draw_call(canvas, view);
                self.draw_banner(canvas, view);
            }
        }
    }

    /// The sky, the stands and the wall at the top of the pitch view.
    fn draw_backdrop(&self, canvas: &mut Canvas, view: Rect, colors: &Park) {
        let band = SKY_H / 3;
        for (i, &c) in colors.sky.iter().enumerate() {
            fill(
                canvas,
                Rect::new(view.x, view.y + i as i32 * band, view.w, band + 1),
                view,
                c,
            );
        }
        for i in 1..3 {
            let edge = Rect::new(view.x, view.y + i * band - 2, view.w, 2);
            dither(canvas, edge, Dither::Half, colors.sky[i as usize - 1], view);
        }
        let stands = Rect::new(view.x, view.y + SKY_H, view.w, STANDS_H);
        self.draw_crowd(canvas, stands, view, colors, 3);
        if self.ballgame.night {
            for x in [view.x + 24, view.x + view.w - 32] {
                fill(
                    canvas,
                    Rect::new(x + 3, view.y + 4, 2, SKY_H),
                    view,
                    master::GREY,
                );
                fill(
                    canvas,
                    Rect::new(x - 2, view.y + 2, 12, 5),
                    view,
                    master::CREAM,
                );
                fill(canvas, Rect::new(x - 1, view.y + 3, 10, 3), view, WHITE);
            }
        }
        let (jersey, trim) = palette::kit_colors(self.club(1).kit);
        let wall = Rect::new(view.x, view.y + SKY_H + STANDS_H, view.w, WALL_H);
        fill(canvas, wall, view, jersey);
        fill(canvas, Rect::new(wall.x, wall.y, wall.w, 1), view, trim);
        fill(
            canvas,
            Rect::new(wall.x, wall.y + wall.h - 1, wall.w, 1),
            view,
            BLACK,
        );
    }

    /// Stands full of people: one shirt per `cell` pixels, steady from
    /// frame to frame, jumping a little after a home run.
    fn draw_crowd(&self, canvas: &mut Canvas, rect: Rect, view: Rect, colors: &Park, cell: i32) {
        fill(canvas, rect, view, colors.stands);
        let cheer = matches!(self.ballgame.call, Some(Call::HomeRun | Call::GrandSlam));
        for row in 0..rect.h / cell {
            for col in 0..rect.w / cell {
                let pick = hash(i64::from(col), i64::from(row), 31);
                if pick < 0.35 {
                    continue;
                }
                let color = colors.crowd[(pick * 40.0) as usize % 4];
                let hop = cheer && (self.steps / 6 + col as u64).is_multiple_of(2);
                let y = rect.y + row * cell - i32::from(hop);
                fill(
                    canvas,
                    Rect::new(rect.x + col * cell, y, cell - 1, cell - 1),
                    view,
                    color,
                );
            }
        }
    }

    fn draw_pitch_view(&self, canvas: &mut Canvas, view: Rect, colors: &Park) {
        let g = &self.ballgame;
        self.draw_backdrop(canvas, view, colors);
        // Mown grass in bands that widen towards us.
        let mut y = view.y + SKY_H + STANDS_H + WALL_H;
        let mut stripe = 0;
        while y < view.y + view.h {
            let h = 3 + (y - view.y - 60) / 6;
            fill(
                canvas,
                Rect::new(view.x, y, view.w, h),
                view,
                colors.grass[stripe % 2],
            );
            y += h;
            stripe += 1;
        }
        let cx = view.x + view.w / 2;
        let plate = view.y + PLATE_Y;
        // The dirt round home and the mound at the bottom.
        ellipse(canvas, (cx, plate - 2), (150, 30), colors.dirt[1], view);
        ellipse(canvas, (cx, plate - 2), (144, 26), colors.dirt[2], view);
        ellipse(canvas, (cx, plate - 2), (140, 23), colors.dirt[1], view);
        ellipse(
            canvas,
            (cx, view.y + view.h + 18),
            (110, 46),
            colors.dirt[1],
            view,
        );
        ellipse(
            canvas,
            (cx, view.y + view.h + 18),
            (104, 42),
            colors.dirt[2],
            view,
        );
        // Batter's boxes and the plate.
        for side in [-1, 1] {
            let x = if side < 0 { cx - 36 } else { cx + 12 };
            canvas.outline(Rect::new(x, plate - 8, 24, 14), palette::CHALK, 1);
        }
        for (row, half) in [(0, 7), (1, 7), (2, 6), (3, 4), (4, 2)] {
            fill(
                canvas,
                Rect::new(cx - half, plate - 3 + row, 2 * half, 1),
                view,
                palette::CHALK,
            );
        }
        // Umpire and catcher behind the plate.
        let big = Look::scaled(2);
        Sprite::new(&UMPIRE).draw_as(canvas, (cx - 14, view.y + 38), &palette::UMPIRE, big, view);
        let catcher_kit = kit(self.club(g.fielding()).kit);
        let catcher = Sprite::new(&CATCHER);
        catcher.draw_as(canvas, (cx - 16, plate - 36), &catcher_kit, big, view);
        let mitt = (cx as f32 - 2.0, (plate - 22) as f32);
        fill_disc(canvas, mitt, 6.0, palette::BAT[0]);
        fill_disc(canvas, mitt, 4.5, palette::BAT[1]);
        // The zone and the cursors for the human.
        let duel = matches!(g.phase, GamePhase::Windup | GamePhase::Flight);
        if self.phase == Phase::Playing && duel {
            self.draw_zone(canvas, view);
        }
        self.draw_batter(canvas, view);
        if matches!(g.phase, GamePhase::Called { .. }) && g.pitch.is_some() {
            draw_ball(canvas, (mitt.0, mitt.1 - 1.0), 2.5, view);
        }
        self.draw_pitcher(canvas, view);
        if let (GamePhase::Flight, Some(pitch)) = (g.phase, g.pitch) {
            let p = pitch.progress();
            let (sx, sy, k) = project(view, p, pitch.pos);
            if p > 0.35 {
                let (hx, hy, _) = project(view, p, V2::new(pitch.pos.x, 0.0));
                let shadow = Rect::new(hx as i32 - 3, hy as i32 - 1, 6, 2);
                dither(canvas, shadow, Dither::Half, BLACK, view);
            }
            draw_ball(canvas, (sx, sy), (0.17 * k).max(2.0), view);
        }
    }

    /// The strike zone, faint, with the pitcher's aim or the batter's
    /// sweet spot for the human.
    fn draw_zone(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let (x0, y0, _) = project(view, 1.0, V2::new(-ZONE_HALF_W, ZONE_HIGH));
        let (x1, y1, _) = project(view, 1.0, V2::new(ZONE_HALF_W, ZONE_LOW));
        let zone = Rect::new(x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32);
        for x in (zone.x..zone.x + zone.w).step_by(3) {
            fill(canvas, Rect::new(x, zone.y, 1, 1), view, WHITE);
            fill(canvas, Rect::new(x, zone.y + zone.h, 1, 1), view, WHITE);
        }
        for y in (zone.y..=zone.y + zone.h).step_by(3) {
            fill(canvas, Rect::new(zone.x, y, 1, 1), view, WHITE);
            fill(canvas, Rect::new(zone.x + zone.w, y, 1, 1), view, WHITE);
        }
        if g.human_fields() && g.phase == GamePhase::Windup {
            let (x, y, _) = project(view, 1.0, g.aim);
            let at = (x as i32, y as i32);
            ring(canvas, at, 6, 1, BLACK, view);
            ring(canvas, at, 5, 1, GOLD, view);
            fill(canvas, Rect::new(at.0 - 8, at.1, 4, 1), view, GOLD);
            fill(canvas, Rect::new(at.0 + 5, at.1, 4, 1), view, GOLD);
        }
        if g.human_bats() && g.batter.swing.is_none() {
            let (x, y, _) = project(view, 1.0, g.batter.at);
            ring(canvas, (x as i32, y as i32), 5, 1, master::SKY, view);
        }
    }

    /// The batter: body, face, hands and the bat at its swing.
    fn draw_batter(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let team = self.club(g.batting()).kit;
        let skin = palette::SKINS[g.order[g.batting()] as usize % palette::SKINS.len()];
        let shift = (g.batter.at.x * K_FAR * 0.6) as i32;
        let left = view.x + view.w / 2 + 20 + shift;
        let top = view.y + PLATE_Y + 6 - 72;
        let big = Look::scaled(2);
        let body = Sprite::new(&BATTER);
        body.draw_as(canvas, (left + 3, top + 3), &solid(BLACK), big, view);
        body.draw_as(canvas, (left, top), &kit(team), big, view);
        Sprite::new(&FACE_LEFT).draw_as(
            canvas,
            (left + BATTER_FACE.0 * 2, top + BATTER_FACE.1 * 2),
            &skin,
            big,
            view,
        );
        let swing = if self.phase == Phase::Ready {
            None
        } else {
            g.batter.swing
        };
        let (angle, length, hands) = bat_pose(swing);
        let grip = (left as f32 + hands.0 * 2.0, top as f32 + hands.1 * 2.0);
        let (dx, dy) = (angle.to_radians().cos(), angle.to_radians().sin());
        let tip = (grip.0 + dx * length * 2.0, grip.1 + dy * length * 2.0);
        fill_capsule(canvas, grip, tip, 3.0, palette::BAT[0]);
        fill_capsule(canvas, grip, tip, 2.0, palette::BAT[1]);
        fill_disc(canvas, grip, 3.5, skin[1]);
    }

    /// The pitcher from behind: body, glove, and the throwing arm wound
    /// up, coming over and following through.
    fn draw_pitcher(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let team = self.club(g.fielding()).kit;
        let big = Look::scaled(3);
        let left = view.x + view.w / 2 - 32;
        let top = view.y + 148;
        let body = Sprite::new(&PITCHER);
        body.draw_as(canvas, (left, top), &kit(team), big, view);
        let glove = (
            (left + PITCHER_GLOVE.0 * 3) as f32,
            (top + PITCHER_GLOVE.1 * 3) as f32,
        );
        fill_disc(canvas, glove, 8.0, palette::BAT[0]);
        fill_disc(canvas, glove, 6.5, palette::BAT[1]);
        let shoulder = (
            (left + PITCHER_SHOULDER.0 * 3) as f32,
            (top + PITCHER_SHOULDER.1 * 3) as f32,
        );
        // Arm angle (degrees, y down) and whether the ball is in hand.
        let (angle, holding) = match g.phase {
            GamePhase::Windup => {
                let lift = (g.phase_steps as f32 / 20.0).min(1.0);
                (100.0 - 70.0 * lift, true)
            }
            GamePhase::Flight => {
                let s = g.pitch.map_or(0, |p| p.steps) as f32;
                (-60.0 + (s * 22.0).min(200.0), false)
            }
            _ => (100.0, false),
        };
        let (dx, dy) = (angle.to_radians().cos(), angle.to_radians().sin());
        let hand = (shoulder.0 + dx * 26.0, shoulder.1 + dy * 26.0);
        let (jersey, _) = palette::kit_colors(team);
        fill_capsule(canvas, shoulder, hand, 6.0, BLACK);
        fill_capsule(canvas, shoulder, hand, 4.5, jersey);
        fill_disc(canvas, hand, 4.5, palette::SKINS[1][1]);
        if holding {
            draw_ball(canvas, (hand.0, hand.1 - 3.0), 3.0, view);
        }
    }

    fn draw_field_view(&self, canvas: &mut Canvas, view: Rect, colors: &Park) {
        let g = &self.ballgame;
        // The stands behind the fence, then the ground over them, a run
        // of one colour at a time.
        let top = HOME_AT.1 - (FENCE * FIELD_SCALE) as i32;
        let stands = Rect::new(view.x, view.y, view.w, view.h - top / 2);
        self.draw_crowd(canvas, stands, view, colors, 3);
        let wall = palette::kit_colors(g.clubs[1].kit).0;
        for y in 0..view.h {
            let mut run_start = 0;
            let mut run_color = field_color(colors, wall, 0, y);
            for x in 1..=view.w {
                let color = if x < view.w {
                    field_color(colors, wall, x, y)
                } else {
                    None
                };
                if color != run_color {
                    if let Some(c) = run_color {
                        canvas.fill_rect(
                            Rect::new(view.x + run_start, view.y + y, x - run_start, 1),
                            c,
                        );
                    }
                    run_start = x;
                    run_color = color;
                }
            }
        }
        for b in 1..4u8 {
            let (x, y) = field_to_view(view, base_pos(b));
            Sprite::new(&BAG).draw(
                canvas,
                (x - 2, y - 2),
                &[BLACK, master::SILVER, WHITE],
                view,
            );
        }
        let (hx, hy) = field_to_view(view, V2::ZERO);
        fill(canvas, Rect::new(hx - 2, hy - 1, 4, 3), view, WHITE);
        let field = &g.field;
        // The base a human fielder's stick points at.
        if g.human_fields()
            && let Holding::Held(_) = field.holding
            && let Some(b) = base_toward(self.last_stick())
        {
            let (x, y) = field_to_view(view, base_pos(b));
            ring(canvas, (x, y), 6, 1, GOLD, view);
        }
        let fielding = kit(self.club(g.fielding()).kit);
        let batting = kit(self.club(g.batting()).kit);
        let run = frame(self.steps, 6, 2);
        let active = field.active();
        for (i, &at) in field.fielders.iter().enumerate() {
            let (x, y) = field_to_view(view, at);
            let sprite = Sprite::new(&PLAYER[run]);
            sprite.draw(canvas, (x - 2, y - 6), &solid(master::SLATE), view);
            sprite.draw(canvas, (x - 3, y - 7), &fielding, view);
            if g.human_fields() && i == active {
                fill(canvas, Rect::new(x - 1, y - 12, 3, 1), view, GOLD);
                fill(canvas, Rect::new(x, y - 11, 1, 1), view, GOLD);
            }
        }
        for runner in &field.runners {
            let (x, y) = field_to_view(view, runner.pos());
            let legs = if runner.running() { run } else { 1 };
            let sprite = Sprite::new(&PLAYER[legs]);
            sprite.draw(canvas, (x - 2, y - 6), &solid(master::SLATE), view);
            sprite.draw(canvas, (x - 3, y - 7), &batting, view);
        }
        if field.holding != Holding::Gone {
            let ball = field.ball;
            let (x, y) = field_to_view(view, ball.pos);
            let lift = (ball.z * FIELD_SCALE * 0.8) as i32;
            dither(
                canvas,
                Rect::new(x - 2, y - 1, 4, 2),
                Dither::ThreeQuarters,
                BLACK,
                view,
            );
            let size = 1.5 + (ball.z / 40.0).min(2.0);
            draw_ball(canvas, (x as f32, (y - lift) as f32), size, view);
        }
    }

    /// The last stick the human pushed (keys or thumb).
    fn last_stick(&self) -> V2 {
        stick(&self.touches).map_or(V2::ZERO, |(_, tilt)| tilt)
    }

    /// The call banner while a call or a play's result shows: a band
    /// that opens, striped and bigger for big plays, with fireworks for
    /// a home run.
    fn draw_call(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let showing = matches!(g.phase, GamePhase::Called { .. } | GamePhase::Result { .. });
        let Some(call) = g.call.filter(|_| showing) else {
            return;
        };
        let age = u64::from(g.phase_steps);
        let big = call.big();
        if matches!(call, Call::HomeRun | Call::GrandSlam) {
            for k in 0..4u64 {
                let seed = (k * 977 + age / 24) as i64;
                let x = view.x + 30 + (hash(seed, 1, 5) * (view.w - 60) as f32) as i32;
                let y = view.y + 14 + (hash(seed, 2, 5) * 40.0) as i32;
                let burst = Burst {
                    center: (x, y),
                    age: ((age + k * 6) % 24) as u32,
                    steps: 24,
                    scale: 1,
                    speed: 1.0,
                    seed,
                };
                FIRE.draw(canvas, burst, view);
            }
        }
        let height = if big { 34 } else { 24 };
        let (band, open) = banner::opening(view, view.y + 70, height, age, BANNER_GROW);
        if big {
            let stripes = Some((palette::BIG_PLATE[1], (self.steps / 2) as i32));
            banner::plate(canvas, band, palette::BIG_PLATE, stripes, view);
        } else {
            banner::plate(canvas, band, palette::PLATE, None, view);
        }
        if open {
            let middle = view.x + view.w / 2;
            let text = call_text(call);
            if big {
                let flash = if (self.steps / 6).is_multiple_of(2) {
                    WHITE
                } else {
                    GOLD
                };
                outlined(
                    canvas,
                    text,
                    (middle, band.y + band.h / 2),
                    flash,
                    BLACK,
                    3,
                    view,
                );
            } else {
                title(canvas, text, (middle, band.y + band.h / 2), WHITE, 2);
            }
        }
    }

    /// The half-inning banner, high over the stands, out of the way of
    /// the first pitch.
    fn draw_banner(&self, canvas: &mut Canvas, view: Rect) {
        let banner = self
            .banner
            .as_ref()
            .filter(|(_, until)| self.steps < *until);
        if let Some((text, until)) = banner {
            let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
            let (band, open) = banner::opening(view, view.y + 4, 26, age, BANNER_GROW);
            banner::plate(canvas, band, palette::PLATE, None, view);
            if open {
                title(canvas, text, (view.x + view.w / 2, band.y + 13), WHITE, 2);
            }
        }
    }

    /// A box in the middle of the view with a line of text per entry,
    /// `room` pixels left free at its bottom.
    fn draw_panel(&self, canvas: &mut Canvas, view: Rect, lines: &[(&str, Rgb)], room: i32) {
        let middle = view.x + view.w / 2;
        let height = 20 + lines.len() as i32 * 22 + room;
        let rect = Rect::new(
            view.x + 30,
            view.y + view.h / 2 - height / 2 + room / 2,
            view.w - 60,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.iter().enumerate() {
            let y = rect.y + 20 + i as i32 * 22;
            let scale = if pixelfont::text_size(text, 2).0 <= rect.w - 16 {
                2
            } else {
                1
            };
            centered(canvas, text, (middle, y), *color, scale);
        }
    }

    /// The game over panel: who won, the score, the money earned, the
    /// season or the league.
    fn draw_over(&self, canvas: &mut Canvas, view: Rect) {
        let g = &self.ballgame;
        let winner = g
            .winner()
            .map(|side| format!("{} WINS!", self.club(side).code));
        let heading = match g.winner() {
            Some(_) if g.humans == [true, true] => (winner.as_deref().unwrap_or(""), GOLD),
            Some(side) if side == self.side => ("YOU WIN!", GOLD),
            Some(_) => ("YOU LOSE", master::SALMON),
            None => ("TIE GAME", WHITE),
        };
        let score = format!(
            "{} {} - {} {}",
            self.club(0).code,
            g.score(0),
            g.score(1),
            self.club(1).code
        );
        let season = self.season_line();
        let best = format!("NEW BEST: {} WINS", self.best);
        let table = self.standings_lines();
        let earned: Vec<String> = self
            .earned
            .iter()
            .map(|(code, money)| format!("{code} EARNS {money} CASH"))
            .collect();
        let mut lines = vec![heading, (score.as_str(), WHITE)];
        if self.mode == Mode::Season {
            lines.push((season.as_str(), WHITE));
            for (text, you) in &table {
                lines.push((text.as_str(), if *you { GOLD } else { DIM }));
            }
        }
        for text in &earned {
            lines.push((text.as_str(), GREEN));
        }
        if self.new_best {
            lines.push((best.as_str(), GREEN));
        }
        if self.mode != Mode::Season {
            lines.push(("TAP TO GO ON", DIM));
        }
        self.draw_panel(canvas, view, &lines, 0);
    }

    /// The top of the season's standings (place, team, record), the
    /// human's team in the last line when it is lower down; with
    /// whether the line is the human's.
    pub fn standings_lines(&self) -> Vec<(String, bool)> {
        let Some(season) = &self.season else {
            return Vec::new();
        };
        let table = season.standings();
        let place = season.place();
        let mut shown: Vec<usize> = (0..pitch_core::season::PLAYOFF_TEAMS).collect();
        if place > shown.len() {
            shown.pop();
            shown.push(place - 1);
        }
        shown
            .into_iter()
            .map(|i| {
                let team = table[i];
                let text = format!(
                    "{}. {} {}-{}",
                    i + 1,
                    TEAMS[team].code,
                    season.wins[team],
                    season.losses[team]
                );
                (text, team == season.you)
            })
            .collect()
    }

    /// The ready screen: the logo, the mode, the teams and PLAY.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let view = layout.view;
        let panel = Rect::new(view.x + 4, view.y + 4, view.w - 8, view.h - 8);
        draw_box(canvas, panel, None);
        let middle = view.x + view.w / 2;
        logo(
            canvas,
            "PITCH",
            (middle, view.y + 10),
            4,
            &palette::LOGO,
            panel,
        );
        let locked = self.mode == Mode::Season && self.season_on();
        let league = self.mode == Mode::League;
        let picked = match self.mode {
            Mode::Quick => "quick",
            Mode::Season => "season",
            Mode::League => "league",
        };
        for button in layout.menu() {
            let color = match button.action {
                action if action == picked => GOLD,
                "quick" | "season" | "league" => DIM,
                "you-" | "you+" if locked || league => master::NIGHT,
                "rival-" | "rival+" if self.mode != Mode::Quick => master::NIGHT,
                "play" if (self.steps / 30) % 3 == 2 => DIM,
                _ => WHITE,
            };
            draw_button(canvas, &button, color);
            if button.action == picked {
                let r = button.rect;
                canvas.outline(Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4), GOLD, 1);
            }
            if button.action == "innings" {
                let text = format!("{} INN", self.innings);
                centered(canvas, &text, center(button.rect), WHITE, 2);
            }
        }
        if league {
            self.draw_league_card(canvas, view);
        } else {
            let rival = self.next_rival();
            for (row, pick, tag) in [(80, self.you, "YOU"), (112, rival, "CPU")] {
                let y = view.y + row;
                let club = self.pick_club(pick);
                let tag = match pick {
                    Pick::Custom(_) => format!("{tag}  CUSTOM"),
                    Pick::Builtin(t) => format!("{tag}  {}", TEAMS[t].style),
                };
                label(canvas, &tag, (view.x + 50, y + 2), DIM, 1);
                let (jersey, trim) = palette::kit_colors(club.kit);
                fill(canvas, Rect::new(view.x + 50, y + 12, 8, 10), view, jersey);
                fill(canvas, Rect::new(view.x + 58, y + 12, 6, 10), view, trim);
                let name = club.full_name();
                let scale = if pixelfont::text_size(&name, 2).0 <= 236 {
                    2
                } else {
                    1
                };
                centered(canvas, &name, (middle + 16, y + 17), WHITE, scale);
                let park = if club.turf { "TURF" } else { "GRASS" };
                label(canvas, park, (view.x + 268, y + 2), DIM, 1);
            }
        }
        let info = match self.mode {
            Mode::Quick => "YOU BAT FIRST.".to_string(),
            Mode::Season => self.season_line(),
            Mode::League => self.league_line(),
        };
        centered(canvas, &info, (middle + 32, view.y + 153), master::SAND, 1);
        if self.mode != Mode::Quick {
            draw_button(canvas, &layout.new_season(), WHITE);
        }
        let best = format!("BEST SEASON {} WINS", self.best);
        centered(canvas, &best, (middle, view.y + 214), DIM, 1);
    }

    /// The league on the ready screen: its leader and the next game.
    fn draw_league_card(&self, canvas: &mut Canvas, view: Rect) {
        let middle = view.x + view.w / 2;
        let Some(league) = &self.league else {
            centered(
                canvas,
                "UP TO SIX CLUBS, YOURS OR CPU",
                (middle, view.y + 96),
                WHITE,
                1,
            );
            centered(canvas, "NEW SETS ONE UP", (middle, view.y + 112), DIM, 1);
            return;
        };
        if let Some(&top) = league.standings().first() {
            let e = &league.entries[top];
            let club = self.pick_club(e.pick);
            let text = format!("TOP: {} {}-{}", club.full_name(), e.wins, e.losses);
            centered(canvas, &text, (middle, view.y + 96), WHITE, 1);
        }
        if let Some((a, h)) = league.next() {
            let code = |i: usize| self.pick_club(league.entries[i].pick).code;
            let text = format!("NEXT: {} AT {}", code(a), code(h));
            centered(canvas, &text, (middle, view.y + 116), GOLD, 2);
        }
    }
}

/// The ball: a dark rim, white leather, a red seam on bigger ones.
fn draw_ball(canvas: &mut Canvas, (x, y): (f32, f32), radius: f32, view: Rect) {
    let whole = |c: &mut Canvas, r: f32, color: Rgb| {
        let rect = Rect::new(
            (x - r) as i32,
            (y - r) as i32,
            (2.0 * r) as i32 + 1,
            (2.0 * r) as i32 + 1,
        );
        if sandbox_ui::pixel::paint::overlaps(rect, view) {
            fill_disc(c, (x, y), r, color);
        }
    };
    whole(canvas, radius + 1.0, BLACK);
    whole(canvas, radius, palette::BALL[2]);
    if radius >= 3.0 {
        fill(
            canvas,
            Rect::new(x as i32 - 1, y as i32 - 1, 2, 1),
            view,
            palette::BALL[0],
        );
    }
}

/// A filled ellipse centred on `c` with half-axes `r`, clipped to `area`.
fn ellipse(canvas: &mut Canvas, c: (i32, i32), r: (i32, i32), color: Rgb, area: Rect) {
    for dy in -r.1..=r.1 {
        let f = 1.0 - (dy as f32 / r.1 as f32).powi(2);
        let half = (r.0 as f32 * f.max(0.0).sqrt()) as i32;
        fill(
            canvas,
            Rect::new(c.0 - half, c.1 + dy, 2 * half + 1, 1),
            area,
            color,
        );
    }
}

/// The colour of the ground at view pixel (x, y) in the field view, or
/// `None` above the fence (the crowd is drawn there).
fn field_color(colors: &Park, wall: Rgb, x: i32, y: i32) -> Option<Rgb> {
    let fx = (x - HOME_AT.0) as f32 / FIELD_SCALE;
    let fy = (HOME_AT.1 - y) as f32 / FIELD_SCALE;
    let r = fx.hypot(fy);
    if r > FENCE + 6.0 {
        return None;
    }
    if r > FENCE {
        return Some(wall);
    }
    let fair = fy >= fx.abs() - 0.5;
    let line = (fy - fx.abs()).abs() < 1.0 / FIELD_SCALE && fy > 0.0;
    if line {
        return Some(palette::CHALK);
    }
    if r > FENCE - 14.0 {
        return Some(colors.dirt[1]);
    }
    let mound = (fx.hypot(fy - 60.5)) < 9.0;
    let home = r < 14.0;
    let infield_dirt = fx.hypot(fy - 60.5) < 95.0 && fy > 0.0;
    let diamond = fx.abs() + (fy - 63.6).abs();
    let infield_grass = diamond < 55.0;
    if mound || home {
        return Some(colors.dirt[2]);
    }
    if !fair {
        return Some(colors.foul);
    }
    if infield_dirt && !infield_grass {
        return Some(colors.dirt[1]);
    }
    let stripe = ((fx + fy) / 24.0).floor() as i32;
    Some(colors.grass[stripe.rem_euclid(2) as usize])
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("BATTER", vec![&BATTER[..]]),
        ("FACE", vec![&FACE_LEFT[..]]),
        ("PITCHER", vec![&PITCHER[..]]),
        ("CATCHER", vec![&CATCHER[..]]),
        ("UMPIRE", vec![&UMPIRE[..]]),
        ("PLAYER", PLAYER.iter().map(|f| &f[..]).collect()),
        ("BAG", vec![&BAG[..]]),
    ]
}
