//! Drawing Hoops: a night arena (roof lights and a crowd that jumps when
//! a basket drops, in slow parallax), the wooden floor leaning away with
//! its lines, paint and arcs, the two hoops (pole, slanted board, rim and
//! a net that sways), the players by depth with their shadows, the ball
//! (on fire when hot), the HUD boxes, the stick and pads, banners and the
//! screens. A dunk shakes the view a pixel and flashes it. Sprites come
//! from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui::pixel`; everything on the court is clipped to the view.

use super::*;
use crate::palette;
use crate::sprites::{BALL, FLAME, KITS, MARKER, PLAYER_H, PLAYER_W, Pose, SKINS};
use hoops_core::{
    BOARD_HALF, BOARD_HIGH, BOARD_LOW, COURT_D, COURT_W, FLASH_STEPS, Player, QUARTERS, RIM_H,
    RIM_R, SHAKE_STEPS, THREE_RANGE, TURBO_MAX, board_x, hoop_at, inward,
};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Look, Sprite, banner, dither, fill, frame, hash, logo, outlined, ring,
};
use sandbox_ui::widgets::{
    DIM, GOLD, GREEN, RED, WHITE, centered, draw_box, draw_button, draw_sound_button, fill_disc,
    label, shade, title,
};
use sandbox_ui::{BLACK, Rgb};
use std::f32::consts::TAU;

/// A banner's band grows to the view's width over this many steps.
const BANNER_GROW: u64 = 8;
/// The court's painted lines: the baselines this far in from the ends,
/// the key this long from the baseline and this wide, the centre circle.
const BASELINE: f32 = 10.0;
const KEY_LEN: f32 = 100.0;
const KEY_HALF: f32 = 48.0;
const CIRCLE: f32 = 40.0;
/// Each hoop's pole stands this far behind its board.
const POLE_BACK: f32 = 16.0;
/// The net hangs this many rows under the rim.
const NET_ROWS: i32 = 12;
/// Crowd seats: across and down, in canvas px.
const SEAT_W: i32 = 7;
const SEAT_H: i32 = 9;
/// Stride length per frame of the running legs (court px).
const STRIDE: f32 = 7.0;

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        self.draw_hud(canvas, layout);
        self.draw_pads(canvas, layout);
        self.draw_court(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_stick(canvas);
        }
        self.draw_message(canvas, layout);
    }

    /// The score boxes (with the person's turbo meter), the clocks and
    /// the pause button.
    fn draw_hud(&self, canvas: &mut Canvas, layout: &Layout) {
        let court = &self.court;
        for team in 0..2 {
            let rect = layout.boxes[team];
            let name = if team == 0 {
                "YOU".to_string()
            } else {
                format!("CPU LV{}", court.level)
            };
            draw_box(canvas, rect, Some(&name));
            let kit = palette::KITS[team];
            fill(
                canvas,
                Rect::new(rect.x + 7, rect.y + 8, 5, rect.h - 16),
                rect,
                kit[1],
            );
            fill(
                canvas,
                Rect::new(rect.x + 7, rect.y + 8, 5, 1),
                rect,
                kit[2],
            );
            let (x, y) = center(rect);
            let score = court.score[team].to_string();
            if team == 0 {
                centered(canvas, &score, (x + 4, y - 4), WHITE, 2);
                let player = &court.players[court.human];
                let bar = Rect::new(rect.x + 18, rect.y + rect.h - 10, rect.w - 28, 4);
                meter(canvas, bar, player.turbo / TURBO_MAX, player.burning);
            } else {
                centered(canvas, &score, (x + 4, y + 1), WHITE, 2);
            }
        }
        let period = if court.period <= QUARTERS {
            format!("Q{}", court.period)
        } else {
            "OT".to_string()
        };
        draw_box(canvas, layout.clock, Some(&period));
        let seconds = court.clock.div_ceil(60);
        let time = format!("{}:{:02}", seconds / 60, seconds % 60);
        let (x, y) = center(layout.clock);
        centered(canvas, &time, (x, y + 2), WHITE, 2);
        draw_box(canvas, layout.shot, Some("SHOT"));
        let shot = court.shot_clock.div_ceil(60);
        let color = if shot <= 5 && self.live() { RED } else { WHITE };
        let (x, y) = center(layout.shot);
        centered(canvas, &shot.to_string(), (x, y + 2), color, 2);
        draw_box(canvas, layout.run, Some("RUN"));
        let (x, y) = center(layout.run);
        centered(canvas, &format!("+{}", self.run), (x, y + 2), GOLD, 2);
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
    }

    /// The stick hint and the three pads, lit while a finger holds them.
    fn draw_pads(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let (x, y) = center(layout.stick);
        ring(canvas, (x, y), STICK_RADIUS as i32, 1, master::NIGHT, whole);
        centered(canvas, "MOVE", (x, y), DIM, 1);
        let offense = self.on_offense();
        let color = palette::KITS[0][2];
        for pad in Pad::ALL {
            let rect = layout.pads[pad.index()];
            let down = self.touches.iter().any(|t| t.zone == Zone::Pad(pad));
            draw_box(canvas, rect, None);
            let (x, y) = center(rect);
            let text = match pad {
                Pad::Pass if offense => "PASS",
                Pad::Pass => "STEAL",
                Pad::Shoot if offense => "SHOOT",
                Pad::Shoot => "JUMP",
                Pad::Turbo => "TURBO",
            };
            if pad == Pad::Turbo {
                let player = &self.court.players[self.court.human];
                centered(canvas, text, (x, y - 8), if down { GOLD } else { WHITE }, 2);
                let bar = Rect::new(rect.x + 12, y + 6, rect.w - 24, 6);
                meter(canvas, bar, player.turbo / TURBO_MAX, down);
                continue;
            }
            let radius = (rect.w.min(rect.h) / 2 - 10) as f32;
            let disc = if down { color } else { shade(color, -0.5) };
            fill_disc(
                canvas,
                (x as f32, y as f32),
                radius + 3.0,
                shade(color, -0.75),
            );
            fill_disc(canvas, (x as f32, y as f32 - 1.0), radius, disc);
            let scale = if rect.w >= 100 { 2 } else { 1 };
            centered(canvas, text, (x, y - 1), WHITE, scale);
        }
    }

    /// The stick where its thumb landed, the knob where it points.
    fn draw_stick(&self, canvas: &mut Canvas) {
        let whole = Rect::new(0, 0, canvas.width(), canvas.height());
        let Some((origin, (tx, ty))) = stick(&self.touches) else {
            return;
        };
        ring(canvas, origin, STICK_RADIUS as i32, 1, WHITE, whole);
        let knob = (
            origin.0 as f32 + tx * STICK_RADIUS,
            origin.1 as f32 + ty * STICK_RADIUS,
        );
        let color = palette::KITS[0][2];
        fill_disc(canvas, knob, 9.0, shade(color, -0.4));
        fill_disc(canvas, knob, 7.0, color);
    }

    /// The court view: arena, floor, hoops, players and ball, the flash.
    fn draw_court(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let court = &self.court;
        // A dunk jolts the view a pixel for its first few steps.
        let jolt = if court.shake + 8 > SHAKE_STEPS {
            if self.steps.is_multiple_of(2) { 1 } else { -1 }
        } else {
            0
        };
        let view = Layout {
            field: (layout.field.0, layout.field.1 + jolt),
            ..layout.clone()
        };
        self.draw_arena(canvas, &view, area);
        self.draw_floor(canvas, &view, area);
        for hoop in 0..2 {
            self.draw_hoop_back(canvas, &view, area, hoop);
        }
        for player in &court.players {
            let (x, y) = self.project(&view, player.pos.floor());
            dither(
                canvas,
                Rect::new(x - 6, y - 1, 12, 3),
                Dither::Half,
                BLACK,
                area,
            );
        }
        let (x, y) = self.project(&view, court.ball.pos.floor());
        dither(canvas, Rect::new(x - 2, y, 5, 2), Dither::Half, BLACK, area);
        let mut order: Vec<usize> = (0..4).collect();
        order.sort_by(|&a, &b| court.players[a].pos.z.total_cmp(&court.players[b].pos.z));
        let holder = court.holder();
        for p in order {
            self.draw_player(canvas, &view, area, p);
            if holder == Some(p) {
                self.draw_ball(canvas, &view, area);
            }
        }
        if holder.is_none() {
            self.draw_ball(canvas, &view, area);
        }
        for hoop in 0..2 {
            self.draw_hoop_front(canvas, &view, area, hoop);
        }
        if self.phase == Phase::Playing || self.phase == Phase::Paused {
            let player = &court.players[court.human];
            let (x, y) = self.project(&view, player.pos);
            let bob = frame(self.steps, 10, 2) as i32;
            let at = (x - 3, y - PLAYER_H - 6 - bob);
            Sprite::new(&MARKER).draw(canvas, at, &palette::MARKER, area);
        }
        if court.flash + 2 > FLASH_STEPS {
            fill(canvas, area, area, WHITE);
        } else if court.flash + 4 > FLASH_STEPS {
            dither(canvas, area, Dither::Half, master::CREAM, area);
        }
        if !self.sound_on {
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
    }

    /// The roof and its lights, the crowd in the stands (jumping while a
    /// net still sways), the barrier round the court.
    fn draw_arena(&self, canvas: &mut Canvas, layout: &Layout, area: Rect) {
        let top = layout.field.1;
        fill(canvas, area, area, palette::ROOF);
        let lights = (self.camera * 0.3) as i32;
        for k in -1..=VIEW_W / 24 + 1 {
            let x = area.x + k * 24 - lights.rem_euclid(24);
            fill(canvas, Rect::new(x, top + 8, 3, 2), area, palette::LIGHTS);
            dither(
                canvas,
                Rect::new(x - 2, top + 10, 7, 3),
                Dither::Quarter,
                palette::LIGHTS,
                area,
            );
        }
        let floor = top + FLOOR_TOP as i32;
        let stands = Rect::new(area.x, top + 22, area.w, floor - 12 - (top + 22));
        fill(canvas, stands, area, palette::STANDS);
        let shift = (self.camera * 0.5) as i32;
        let cheer = self.court.nets.iter().any(|&n| n > 0);
        let rows = stands.h / SEAT_H;
        for row in 0..rows {
            for col in -1..=VIEW_W / SEAT_W + 1 {
                let seat = col + shift.div_euclid(SEAT_W);
                let pick = hash(i64::from(seat), i64::from(row), 3);
                if pick < 0.15 {
                    continue;
                }
                let up = cheer && (seat + row + (self.steps / 6) as i32) % 2 == 0;
                let x = area.x + col * SEAT_W - shift.rem_euclid(SEAT_W);
                let y = stands.y + 3 + row * SEAT_H - i32::from(up);
                let shirt = palette::SHIRTS[(pick * 50.0) as usize % palette::SHIRTS.len()];
                let head = palette::HEADS[(pick * 70.0) as usize % palette::HEADS.len()];
                fill(canvas, Rect::new(x + 1, y, 3, 3), stands, head);
                fill(canvas, Rect::new(x, y + 3, 5, 4), stands, shirt);
            }
        }
        let [dark, mid, lit] = palette::BARRIER;
        let bar = Rect::new(area.x, floor - 12, area.w, 12);
        fill(canvas, bar, area, mid);
        fill(canvas, Rect::new(bar.x, bar.y, bar.w, 1), area, lit);
        fill(
            canvas,
            Rect::new(bar.x, bar.y + bar.h - 2, bar.w, 2),
            area,
            dark,
        );
    }

    /// The screen column of court `x` on the row of court depth `z`.
    fn column(&self, layout: &Layout, x: f32, z: f32) -> i32 {
        self.project(layout, Vec3::new(x, z, 0.0)).0
    }

    /// The floor: planks along the court, the paint, the lines and arcs.
    fn draw_floor(&self, canvas: &mut Canvas, layout: &Layout, area: Rect) {
        let [joint, wood, lit] = palette::WOOD;
        let top = layout.field.1 + FLOOR_TOP as i32;
        let near = top + (COURT_D * DEPTH).round() as i32;
        let bottom = area.y + area.h;
        fill(
            canvas,
            Rect::new(area.x, top, area.w, bottom - top),
            area,
            wood,
        );
        for (k, y) in (top..bottom).step_by(4).enumerate() {
            dither(
                canvas,
                Rect::new(area.x, y, area.w, 1),
                Dither::Half,
                joint,
                area,
            );
            // Plank ends, staggered row by row, fixed to the court.
            let offset = (k as i32 * 37).rem_euclid(80);
            let first = ((self.camera as i32 - offset) / 80 - 1) * 80 + offset;
            for along in (first..first + VIEW_W + 160).step_by(80) {
                let x = layout.field.0 + along - self.camera as i32;
                fill(canvas, Rect::new(x, y + 1, 1, 3), area, joint);
            }
        }
        fill(canvas, Rect::new(area.x, top, area.w, 1), area, lit);
        dither(
            canvas,
            Rect::new(area.x, near + 2, area.w, bottom - near - 2),
            Dither::Half,
            joint,
            area,
        );
        let line = palette::LINE;
        for y in top..=near {
            let z = (y - top) as f32 / DEPTH;
            let next = (y + 1 - top) as f32 / DEPTH;
            let dz = z - HOOP_Z;
            for hoop in 0..2 {
                let rim = hoop_at(hoop);
                let dir = inward(hoop);
                let base = if hoop == 0 {
                    BASELINE
                } else {
                    COURT_W - BASELINE
                };
                if dz.abs() <= KEY_HALF {
                    let a = self.column(layout, base, z);
                    let b = self.column(layout, rim.x + dir * KEY_LEN, z);
                    let span = Rect::new(a.min(b), y, (a - b).abs(), 1);
                    dither(canvas, span, Dither::Half, palette::PAINT, area);
                    fill(canvas, Rect::new(b - 1, y, 2, 1), area, line);
                }
                // The arc: a span from this row's point to the next row's,
                // so the flat ends stay joined.
                let arc = |z: f32| {
                    let d = z - HOOP_Z;
                    (d.abs() < THREE_RANGE)
                        .then(|| rim.x + dir * (THREE_RANGE * THREE_RANGE - d * d).sqrt())
                };
                if let Some(x) = arc(z) {
                    let a = self.column(layout, x, z);
                    let b = arc(next).map_or(a, |x| self.column(layout, x, next));
                    fill(
                        canvas,
                        Rect::new(a.min(b) - 1, y, (a - b).abs() + 2, 1),
                        area,
                        line,
                    );
                }
                let x = self.column(layout, base, z);
                fill(canvas, Rect::new(x - 1, y, 2, 1), area, line);
            }
            let mid = self.column(layout, COURT_W / 2.0, z);
            fill(canvas, Rect::new(mid - 1, y, 2, 1), area, line);
            if dz.abs() < CIRCLE {
                let reach = (CIRCLE * CIRCLE - dz * dz).sqrt();
                for side in [-1.0, 1.0] {
                    let x = self.column(layout, COURT_W / 2.0 + side * reach, z);
                    fill(canvas, Rect::new(x - 1, y, 2, 1), area, line);
                }
            }
        }
        // The sidelines and the ends of the key, across the court.
        for z in [0.0, COURT_D, HOOP_Z - KEY_HALF, HOOP_Z + KEY_HALF] {
            let y = top + (z * DEPTH).round() as i32;
            let key = z != 0.0 && z != COURT_D;
            for hoop in 0..2 {
                let base = if hoop == 0 {
                    BASELINE
                } else {
                    COURT_W - BASELINE
                };
                let end = if key {
                    hoop_at(hoop).x + inward(hoop) * KEY_LEN
                } else {
                    COURT_W / 2.0
                };
                let a = self.column(layout, base, z);
                let b = self.column(layout, end, z);
                fill(
                    canvas,
                    Rect::new(a.min(b), y, (a - b).abs() + 1, 1),
                    area,
                    line,
                );
            }
        }
    }

    /// The pole, the board (shaking after a dunk) and the far half of the
    /// rim, drawn before the players.
    fn draw_hoop_back(&self, canvas: &mut Canvas, layout: &Layout, area: Rect, hoop: usize) {
        let dir = inward(hoop);
        let board = board_x(hoop);
        let wobble = if self.court.shake > 0 && self.court.nets[hoop] > 0 {
            frame(self.steps, 2, 2) as i32 * 2 - 1
        } else {
            0
        };
        let [dark, mid, lit] = palette::POLE;
        let pole = board - dir * POLE_BACK;
        let (px, base) = self.project(layout, Vec3::new(pole, HOOP_Z, 0.0));
        let (_, high) = self.project(layout, Vec3::new(pole, HOOP_Z, BOARD_LOW + 12.0));
        fill(canvas, Rect::new(px - 2, high, 5, base - high), area, mid);
        fill(canvas, Rect::new(px - 2, high, 1, base - high), area, lit);
        fill(canvas, Rect::new(px + 2, high, 1, base - high), area, dark);
        fill(canvas, Rect::new(px - 5, base - 14, 11, 14), area, dark);
        fill(canvas, Rect::new(px - 4, base - 13, 9, 12), area, mid);
        fill(canvas, Rect::new(px - 4, base - 13, 9, 1), area, lit);
        let (bx, _) = self.project(layout, Vec3::new(board, HOOP_Z, 0.0));
        fill(
            canvas,
            Rect::new(px.min(bx), high, (px - bx).abs(), 3),
            area,
            mid,
        );
        fill(
            canvas,
            Rect::new(px.min(bx), high, (px - bx).abs(), 1),
            area,
            lit,
        );
        // The board, edge-on but leaning with the floor: a column per row
        // of depth.
        let [frame_c, glass, white] = palette::BOARD;
        let rows = (2.0 * BOARD_HALF * DEPTH).round() as i32;
        for k in 0..=rows {
            let z = HOOP_Z - BOARD_HALF + k as f32 / DEPTH;
            let (x, y_top) = self.project(layout, Vec3::new(board, z, BOARD_HIGH));
            let (_, y_low) = self.project(layout, Vec3::new(board, z, BOARD_LOW));
            let edge = k == 0 || k == rows;
            let color = if edge { frame_c } else { glass };
            let column = Rect::new(x + wobble, y_top, 2, y_low - y_top);
            fill(canvas, column, area, color);
            fill(canvas, Rect::new(x + wobble, y_top, 2, 1), area, white);
            fill(
                canvas,
                Rect::new(x + wobble, y_low - 1, 2, 1),
                area,
                frame_c,
            );
            let square = (z - HOOP_Z).abs() <= 10.0;
            if square {
                let (_, sq_top) = self.project(layout, Vec3::new(board, z, RIM_H + 16.0));
                let (_, sq_low) = self.project(layout, Vec3::new(board, z, RIM_H + 2.0));
                let ends = (z - HOOP_Z).abs() > 8.0;
                if ends {
                    fill(
                        canvas,
                        Rect::new(x + wobble, sq_top, 2, sq_low - sq_top),
                        area,
                        palette::RIM[1],
                    );
                } else {
                    fill(
                        canvas,
                        Rect::new(x + wobble, sq_top, 2, 1),
                        area,
                        palette::RIM[1],
                    );
                    fill(
                        canvas,
                        Rect::new(x + wobble, sq_low, 2, 1),
                        area,
                        palette::RIM[1],
                    );
                }
            }
        }
        self.draw_rim(canvas, layout, area, hoop, false);
    }

    /// The near half of the rim and the net, drawn over the ball.
    fn draw_hoop_front(&self, canvas: &mut Canvas, layout: &Layout, area: Rect, hoop: usize) {
        let rim = hoop_at(hoop);
        let [_, mid, lit] = palette::NET;
        let sway = self.court.nets[hoop] as f32;
        for row in 0..NET_ROWS {
            let t = row as f32 / NET_ROWS as f32;
            let half = RIM_R * (1.0 - 0.45 * t);
            let swing = (sway * 0.7).sin() * sway / 8.0 * t;
            let (cx, y) = self.project(
                layout,
                Vec3::new(rim.x + swing, rim.z, RIM_H - 1.0 - row as f32),
            );
            let half = half.round() as i32;
            let shift = row % 2;
            for x in (-half + shift..=half).step_by(3) {
                let color = if row == 0 { lit } else { mid };
                fill(canvas, Rect::new(cx + x, y, 1, 1), area, color);
            }
        }
        self.draw_rim(canvas, layout, area, hoop, true);
    }

    /// The rim's far (`near` false) or near half: an ellipse of 2 px
    /// dots, lit along its top.
    fn draw_rim(&self, canvas: &mut Canvas, layout: &Layout, area: Rect, hoop: usize, near: bool) {
        let rim = hoop_at(hoop);
        let [dark, mid, lit] = palette::RIM;
        for k in 0..36 {
            let a = k as f32 * TAU / 36.0;
            let (sin, cos) = a.sin_cos();
            if (sin >= 0.0) != near {
                continue;
            }
            let p = Vec3::new(rim.x + cos * RIM_R, rim.z + sin * RIM_R, RIM_H);
            let (x, y) = self.project(layout, p);
            fill(
                canvas,
                Rect::new(x, y, 2, 1),
                area,
                if near { mid } else { dark },
            );
            fill(
                canvas,
                Rect::new(x, y - 1, 2, 1),
                area,
                if near { lit } else { mid },
            );
        }
    }

    /// A player in their pose, facing their way, with turbo streaks.
    fn draw_player(&self, canvas: &mut Canvas, layout: &Layout, area: Rect, p: usize) {
        let player = &self.court.players[p];
        let (x, y) = self.project(layout, player.pos);
        let pose = pose(player);
        let look = Look {
            flip_x: player.facing < 0.0,
            flip_y: false,
            scale: 1,
        };
        let at = (x - PLAYER_W / 2, y - PLAYER_H + 1);
        let kit = palette::KITS[team_of(p)];
        Sprite::new(&KITS[pose.index()]).draw_as(canvas, at, &kit, look, area);
        Sprite::new(&SKINS[pose.index()]).draw_as(canvas, at, &palette::SKINS[p % 2], look, area);
        if player.burning {
            let back = if player.facing < 0.0 { x + 7 } else { x - 13 };
            for (k, dy) in [10, 15, 19].into_iter().enumerate() {
                let length = 6 - k as i32;
                fill(
                    canvas,
                    Rect::new(back, y - dy, length, 1),
                    area,
                    master::ICE,
                );
            }
        }
    }

    /// The ball, wrapped in flames when it burns.
    fn draw_ball(&self, canvas: &mut Canvas, layout: &Layout, area: Rect) {
        let (x, y) = self.project(layout, self.court.ball.pos);
        if self.court.on_fire() {
            let flame = Sprite::new(&FLAME[frame(self.steps, 4, 2)]);
            flame.draw(canvas, (x - 5, y - 9), &palette::FLAME, area);
        }
        Sprite::new(&BALL).draw(canvas, (x - 3, y - 3), &palette::BALL, area);
    }

    fn draw_message(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("{} - {}", self.court.score[0], self.court.score[1]);
        let run = format!("RUN +{}", self.run);
        let best = format!("BEST +{}", self.best);
        let next = format!("NEXT: LEVEL {}", self.level);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, layout),
            Phase::Paused => {
                let lines = [("PAUSED", GOLD), ("TAP TO GO ON", WHITE)];
                self.draw_panel(canvas, layout, &lines, 52);
                draw_button(canvas, &layout.menu_button(), WHITE);
                return;
            }
            Phase::Won => {
                let mut lines = vec![
                    ("YOU WIN!", GOLD),
                    (score.as_str(), WHITE),
                    (run.as_str(), WHITE),
                ];
                if self.new_best {
                    lines.push(("NEW BEST!", GREEN));
                }
                lines.push((next.as_str(), WHITE));
                lines.push(("TAP TO GO ON", DIM));
                lines
            }
            Phase::Over => vec![
                ("CPU WINS", GOLD),
                (score.as_str(), WHITE),
                (run.as_str(), WHITE),
                (best.as_str(), WHITE),
                ("TAP TO GO ON", DIM),
            ],
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let (band, open) = banner::opening(area, area.y + 36, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), WHITE, 2);
                    }
                }
                return;
            }
        };
        self.draw_panel(canvas, layout, &lines, 0);
    }

    /// A box in the middle of the view with a line of text per entry,
    /// `room` pixels left free at its bottom.
    fn draw_panel(&self, canvas: &mut Canvas, layout: &Layout, lines: &[(&str, Rgb)], room: i32) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let height = 20 + lines.len() as i32 * 24 + room;
        let rect = Rect::new(
            area.x + 40,
            area.y + area.h / 2 - height / 2 + room / 2,
            area.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.iter().enumerate() {
            let y = rect.y + 22 + i as i32 * 24;
            centered(canvas, text, (middle, y), *color, 2);
        }
    }

    /// The ready screen: the logo, the tagline, a player and a burning
    /// ball, START, the best run and the controls.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 8, area.y + 8, area.w - 16, area.h - 16);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "HOOPS",
            (middle, panel.y + 16),
            5,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "2 ON 2 ARCADE BASKETBALL",
            (middle, panel.y + 66),
            master::SAND,
            1,
        );
        // A player going up with a burning ball on each side.
        for (k, side) in [(0, -1), (1, 1)] {
            let x = middle + side * 118;
            let y = panel.y + 120;
            let look = Look {
                flip_x: side > 0,
                flip_y: false,
                scale: 2,
            };
            let at = (x - PLAYER_W, y - 2 * PLAYER_H);
            Sprite::new(&KITS[Pose::Jump.index()]).draw_as(
                canvas,
                at,
                &palette::KITS[k],
                look,
                panel,
            );
            Sprite::new(&SKINS[Pose::Jump.index()]).draw_as(
                canvas,
                at,
                &palette::SKINS[k],
                look,
                panel,
            );
            let ball = (x - side * 4, y - 2 * PLAYER_H - 6);
            Sprite::new(&FLAME[frame(self.steps + k as u64 * 4, 8, 2)]).draw(
                canvas,
                (ball.0 - 5, ball.1 - 9),
                &palette::FLAME,
                panel,
            );
            Sprite::new(&BALL).draw(canvas, (ball.0 - 3, ball.1 - 3), &palette::BALL, panel);
        }
        let start = layout.start_button();
        let blink = if (self.steps / 30) % 3 == 2 {
            DIM
        } else {
            WHITE
        };
        draw_button(canvas, &start, blink);
        centered(
            canvas,
            "TAP OR PRESS SPACE",
            (middle, start.rect.y - 10),
            GOLD,
            1,
        );
        let best = format!("BEST RUN +{}", self.best);
        centered(canvas, &best, (middle, panel.y + 186), WHITE, 1);
        let help: [&str; 2] = if layout.portrait {
            [
                "STICK RUNS, PADS PASS, SHOOT, TURBO",
                "HOLD SHOOT, LET GO AT THE TOP",
            ]
        } else {
            [
                "ARROWS RUN  X SHOOT  Z PASS  SHIFT TURBO",
                "HOLD SHOOT, LET GO AT THE TOP",
            ]
        };
        for (i, text) in help.iter().enumerate() {
            let x = middle - pixelfont::text_size(text, 1).0 / 2;
            label(canvas, text, (x, panel.y + 206 + i as i32 * 12), DIM, 1);
        }
        let rule = "WIN TO BANK THE MARGIN AND FACE A BETTER TEAM";
        let x = middle - pixelfont::text_size(rule, 1).0 / 2;
        label(canvas, rule, (x, panel.y + 236), master::SAND, 1);
    }
}

/// A meter from empty to `full` (0 to 1), brighter while burning.
fn meter(canvas: &mut Canvas, rect: Rect, full: f32, burning: bool) {
    let [empty, filled, hot] = palette::TURBO;
    fill(canvas, rect, rect, empty);
    let width = (rect.w as f32 * full.clamp(0.0, 1.0)).round() as i32;
    let color = if burning { hot } else { filled };
    fill(
        canvas,
        Rect::new(rect.x, rect.y, width, rect.h),
        rect,
        color,
    );
}

/// A player's pose: up in the air, a stride while running, else
/// standing.
pub fn pose(player: &Player) -> Pose {
    if player.airborne() {
        Pose::Jump
    } else if player.vel.flat() > 0.2 {
        if (player.stride / STRIDE) as i32 % 2 == 0 {
            Pose::RunA
        } else {
            Pose::RunB
        }
    } else {
        Pose::Stand
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    vec![
        ("KIT", KITS.iter().map(|f| &f[..]).collect()),
        ("SKIN", SKINS.iter().map(|f| &f[..]).collect()),
        ("BALL", vec![&BALL[..]]),
        ("FLAME", FLAME.iter().map(|f| &f[..]).collect()),
        ("MARKER", vec![&MARKER[..]]),
    ]
}
