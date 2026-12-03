//! Drawing the arena: the slab floor in brick walls seen from above and
//! in front (3/4 view), gates that glow while something is coming, the
//! pillars, the robot with its gun and muzzle flash, every kind of
//! enemy, pickups, bolts and shots, the thumbsticks, the HUD, banners
//! and the screens. Sprites come from `sprites`, colours from `palette`,
//! the shared pieces from `sandbox_ui::pixel`; everything on the floor is
//! clipped to it.

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{
    BIT, BIT_EYES, BLOB, BOLT, BRUTE, CORE, DRONE, EYES, FLOOR, ICON, LIFE, MUZZLE, PELLET, RAPID,
    ROBOT_BACK, ROBOT_FRONT, ROBOT_SIDE, SLIME, TRIPLE, TURRET, VISOR_FRONT, VISOR_SIDE,
};
use arena_core::{Block, FIRE_COOLDOWN, RAPID_COOLDOWN};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Look, Sprite, banner, dither, fill, frame, hash, logo, outlined, palette::flash,
};

/// A banner's band grows to the floor's width over this many steps.
const BANNER_GROW: u64 = 8;
/// How long the muzzle flashes after a shot.
const MUZZLE_STEPS: u32 = 3;
/// The gun reaches this far from the robot's centre.
const GUN_REACH: f32 = 8.0;
/// A pillar's top face is this tall; the rest is its brick front.
const PILLAR_TOP: i32 = 7;
/// Pickups bob up and down by a pixel this often.
const BOB_HOLD: u64 = 12;

/// The frames and colours of an enemy kind.
pub fn enemy_art(kind: Kind) -> (Vec<&'static [&'static str]>, Palette) {
    let frames = |all: &'static [&'static [&'static str]]| all.to_vec();
    match kind {
        Kind::Chaser => (frames(&[&SLIME[0], &SLIME[1]]), palette::SLIME),
        Kind::Wanderer => (frames(&[&DRONE[0], &DRONE[1]]), palette::DRONE),
        Kind::Splitter => (frames(&[&BLOB[0], &BLOB[1]]), palette::BLOB),
        Kind::Bit => (frames(&[&BIT[0], &BIT[1]]), palette::BLOB),
        Kind::Shooter => (frames(&[&TURRET[0], &TURRET[1]]), palette::TURRET),
        Kind::Brute => (frames(&[&BRUTE, &BRUTE]), palette::BRUTE),
    }
}

/// A pickup's art and colours.
pub fn pickup_art(power: Power) -> (&'static [&'static str], Palette) {
    match power {
        Power::Rapid => (&RAPID, palette::RAPID),
        Power::Triple => (&TRIPLE, palette::TRIPLE),
        Power::Life => (&LIFE, palette::LIFE),
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let arena = &self.arena;
        for &(name, rect) in &layout.stat_boxes {
            draw_box(canvas, rect, Some(name));
            let (x, y) = center(rect);
            let value = match name {
                "SCORE" => arena.score.to_string(),
                "BEST" => self.best.to_string(),
                "WAVE" => arena.wave.to_string(),
                "LIVES" => {
                    self.draw_lives(canvas, rect);
                    continue;
                }
                _ => format!("X{}", arena.multiplier()),
            };
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        for button in &layout.buttons {
            if button.action == SOUND {
                draw_sound_button(canvas, button, self.sound_on);
                continue;
            }
            let lit = self.phase == Phase::Paused;
            let text = if lit { ">" } else { button.label };
            draw_button(
                canvas,
                &Button::new(button.action, text, button.rect),
                if lit { GOLD } else { WHITE },
            );
        }
        for (name, rect) in layout.pads {
            let (x, y) = center(rect);
            ring(canvas, (x as f32, y as f32), STICK_RADIUS, master::NIGHT);
            centered(canvas, name, (x, y), DIM, 1);
        }
        self.draw_arena(canvas, layout);
        if self.phase == Phase::Playing {
            self.draw_sticks(canvas, layout);
        }
        self.draw_message(canvas, layout);
    }

    /// Lives as small robots (one and a count when they do not fit).
    fn draw_lives(&self, canvas: &mut Canvas, rect: Rect) {
        let lives = self.arena.lives as i32;
        let (x, y) = center(rect);
        let icon = Sprite::new(&ICON);
        let fit = (rect.w - 8) / 10;
        if lives <= fit {
            let width = lives * 10 - 2;
            for i in 0..lives {
                icon.draw(
                    canvas,
                    (x - width / 2 + i * 10, y - 2),
                    &palette::ROBOT,
                    rect,
                );
            }
        } else {
            icon.draw(canvas, (x - 16, y - 2), &palette::ROBOT, rect);
            label(canvas, &format!("x{lives}"), (x - 4, y), WHITE, 1);
        }
    }

    fn draw_arena(&self, canvas: &mut Canvas, layout: &Layout) {
        let arena = &self.arena;
        let area = layout.field_rect();
        draw_walls(canvas, layout);
        draw_floor(canvas, layout);
        for gate in Gate::ALL {
            let warning = arena.warnings.iter().find(|w| w.gate == gate);
            draw_gate(canvas, layout, gate, warning.map(|w| w.timer));
        }
        for warning in &arena.warnings {
            if (warning.timer / 5).is_multiple_of(2) {
                let at = layout.to_canvas_f(warning.gate.spawn_point());
                ring(canvas, at, warning.kind.radius() + 1.0, RED);
            }
        }
        for block in PILLARS {
            draw_pillar(canvas, layout, block);
        }
        for pickup in &arena.pickups {
            if pickup.life > PICKUP_BLINK || (pickup.life / 6).is_multiple_of(2) {
                self.draw_pickup(canvas, layout, pickup);
            }
        }
        for spark in &arena.sparks {
            let color = match spark.life {
                16.. => WHITE,
                8.. => GOLD,
                _ => RED,
            };
            let (x, y) = layout.to_canvas(spark.pos);
            fill(canvas, Rect::new(x, y, 1, 1), area, color);
        }
        // Enemies further up first, so lower ones stand in front.
        let mut enemies: Vec<&Enemy> = arena.enemies.iter().collect();
        enemies.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        for enemy in enemies {
            self.draw_enemy(canvas, layout, enemy, arena.player.pos);
        }
        let bolt = Sprite::new(&BOLT);
        for bullet in &arena.bullets {
            let (x, y) = layout.to_canvas(bullet.pos);
            bolt.draw(canvas, (x - 2, y - 2), &palette::BOLT, area);
        }
        let pulse = frame(self.steps, 5, 2);
        for shot in &arena.shots {
            let (x, y) = layout.to_canvas(shot.pos);
            Sprite::new(&PELLET[pulse]).draw(canvas, (x - 3, y - 3), &palette::PELLET, area);
        }
        let player = &arena.player;
        let hidden = player.invulnerable > 0 && (player.invulnerable / 6).is_multiple_of(2);
        if !hidden {
            self.draw_robot(canvas, layout);
        }
        let mut y = area.y + 6;
        for (name, left, color) in [
            ("RAPID", player.rapid, master::SKY),
            ("TRIPLE", player.triple, GOLD),
        ] {
            if left > POWER_BLINK || (left > 0 && (left / 8).is_multiple_of(2)) {
                let (w, _) = pixelfont::text_size(name, 1);
                outlined(
                    canvas,
                    name,
                    (area.x + 6 + w / 2, y + 3),
                    color,
                    BLACK,
                    1,
                    area,
                );
            }
            if left > 0 {
                y += 10;
            }
        }
        if !self.sound_on {
            outlined(
                canvas,
                "SOUND OFF",
                (area.x + 30, area.y + area.h - 8),
                DIM,
                BLACK,
                1,
                area,
            );
        }
    }

    /// The robot: a sprite for the way it faces (front, back or side),
    /// stepping, its gun pointing where it aims and a flash at the muzzle
    /// just after a shot.
    fn draw_robot(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let player = &self.arena.player;
        let (x, y) = layout.to_canvas(player.pos);
        let facing = player.facing;
        let step = frame(self.steps, 8, 2);
        let r = PLAYER_RADIUS as i32;
        let at = (x - r, y - r);
        let side = facing.x.abs() > facing.y.abs() + 0.1;
        let up = !side && facing.y < 0.0;
        let look = if side && facing.x > 0.0 {
            Look::FLIP_X
        } else {
            Look::PLAIN
        };
        // The gun goes behind the robot when it points up.
        if up {
            self.draw_gun(canvas, layout);
        }
        let shadow = sandbox_ui::pixel::palette::solid(master::BLACK);
        let (body, visor): (&[&str], Option<&[&str]>) = if side {
            (&ROBOT_SIDE[step], Some(&VISOR_SIDE))
        } else if up {
            (&ROBOT_BACK[step], None)
        } else {
            (&ROBOT_FRONT[step], Some(&VISOR_FRONT))
        };
        Sprite::new(body).draw_as(canvas, (at.0 + 1, at.1 + 2), &shadow, look, area);
        Sprite::new(body).draw_as(canvas, at, &palette::ROBOT, look, area);
        if let Some(visor) = visor {
            Sprite::new(visor).draw_as(canvas, at, &palette::VISOR, look, area);
        }
        if !up {
            self.draw_gun(canvas, layout);
        }
    }

    fn draw_gun(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let player = &self.arena.player;
        let facing = player.facing.normalized();
        let [dark, metal, shine] = palette::GUN;
        for (reach, color) in [(3.0, dark), (5.0, metal), (7.0, shine)] {
            let point = player.pos + facing * reach;
            let (x, y) = layout.to_canvas(point);
            fill(canvas, Rect::new(x - 1, y - 1, 2, 2), area, color);
        }
        let reload = if player.rapid > 0 {
            RAPID_COOLDOWN
        } else {
            FIRE_COOLDOWN
        };
        if player.cooldown + MUZZLE_STEPS > reload && player.cooldown > 0 {
            let tip = player.pos + facing * GUN_REACH;
            let (x, y) = layout.to_canvas(tip);
            let flash = Sprite::new(&MUZZLE[frame(self.steps, 2, 2)]);
            flash.draw(canvas, (x - 2, y - 2), &palette::MUZZLE, area);
        }
    }

    /// An enemy centred on its place: its own sprite and beat, white
    /// after a hit; turrets aim a barrel at the robot, brutes show their
    /// core and the armour left.
    fn draw_enemy(&self, canvas: &mut Canvas, layout: &Layout, enemy: &Enemy, target: Vec2) {
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(enemy.pos);
        let size = (2.0 * enemy.radius()) as i32;
        let at = (x - size / 2, y - size / 2);
        let look = (target - enemy.pos).normalized();
        let (frames, colors) = enemy_art(enemy.kind);
        let colors = if enemy.flash > 0 {
            flash(colors)
        } else {
            colors
        };
        let beat = frame(u64::from(enemy.age) + enemy.pos.x as u64, 10, 2);
        // A shadow on the floor, down and right.
        let shadow = sandbox_ui::pixel::palette::solid(master::BLACK);
        Sprite::new(frames[beat]).draw(canvas, (at.0 + 1, at.1 + 2), &shadow, area);
        Sprite::new(frames[beat]).draw(canvas, at, &colors, area);
        let (lx, ly) = ((look.x * 1.2).round() as i32, (look.y * 1.2).round() as i32);
        match enemy.kind {
            Kind::Chaser => {
                let eyes = (at.0 + 3 + lx, at.1 + 5 + beat as i32 + ly);
                Sprite::new(&EYES).draw(canvas, eyes, &palette::EYES, area);
            }
            Kind::Splitter => {
                let eyes = (at.0 + 5 + lx, at.1 + 6 + beat as i32 + ly);
                Sprite::new(&EYES).draw(canvas, eyes, &palette::EYES, area);
            }
            Kind::Bit => {
                let eyes = (at.0 + 2 + lx.signum(), at.1 + 3 + ly.signum());
                Sprite::new(&BIT_EYES).draw(canvas, eyes, &palette::EYES, area);
            }
            Kind::Shooter => {
                let [dark, metal, shine] = palette::GUN;
                for (reach, color) in [(3.0, dark), (5.0, metal), (7.0, shine), (9.0, dark)] {
                    let point = enemy.pos + look * reach;
                    let (px, py) = layout.to_canvas(point);
                    fill(canvas, Rect::new(px - 1, py - 1, 2, 2), area, color);
                }
            }
            Kind::Brute => {
                let pulse = frame(self.steps, 12, 2);
                let core = (x - 4 + lx * 2, y - 4 + ly * 2);
                let colors = if enemy.flash > 0 {
                    flash(palette::CORE)
                } else {
                    palette::CORE
                };
                Sprite::new(&CORE[pulse]).draw(canvas, core, &colors, area);
                // Armour left, over its head.
                let r = enemy.radius() as i32;
                let width = 2 * r;
                let left = width * enemy.hp as i32 / arena_core::BRUTE_HP as i32;
                let bar = Rect::new(x - r, y - r - 5, width, 3);
                fill(canvas, bar, area, master::BLACK);
                let inner = Rect::new(bar.x + 1, bar.y + 1, (left - 2).max(0), 1);
                fill(canvas, inner, area, RED);
            }
            Kind::Wanderer => {}
        }
    }

    /// A pickup bobbing on its spot, a shadow under it.
    fn draw_pickup(&self, canvas: &mut Canvas, layout: &Layout, pickup: &Pickup) {
        let area = layout.field_rect();
        let (x, y) = layout.to_canvas(pickup.pos);
        let bob = frame(self.steps + pickup.pos.x as u64, BOB_HOLD, 2) as i32;
        let half = arena_core::PICKUP_RADIUS as i32;
        fill(
            canvas,
            Rect::new(x - half + 2, y + half, 2 * half - 2, 2),
            area,
            master::BLACK,
        );
        let (art, colors) = pickup_art(pickup.power);
        Sprite::new(art).draw(canvas, (x - half, y - half - bob), &colors, area);
    }

    /// Each thumbstick where its thumb landed, the knob where it points.
    fn draw_sticks(&self, canvas: &mut Canvas, layout: &Layout) {
        let sticks = sticks(&self.fingers(), layout.split_x());
        for (stick, color) in [(sticks.left, master::SKY), (sticks.right, GOLD)] {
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
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let score = format!("SCORE {}", self.arena.score);
        let lines: Vec<(&str, Rgb)> = match self.phase {
            Phase::Ready => return self.draw_title(canvas, area),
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
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let (band, open) = banner::opening(area, area.y + 26, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        title(canvas, text, (middle, band.y + 13), GOLD, 2);
                    }
                }
                return;
            }
        };
        let height = 20 + lines.len() as i32 * 26;
        let rect = Rect::new(
            area.x + 40,
            area.y + area.h / 2 - height / 2,
            area.w - 80,
            height,
        );
        draw_box(canvas, rect, None);
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let y = rect.y + 23 + i as i32 * 26;
            centered(canvas, text, (middle, y), color, 2);
        }
    }

    /// The ready screen: the logo, how to start, the best score and who
    /// is coming, in a panel on the floor.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let middle = area.x + area.w / 2;
        let panel = Rect::new(area.x + 28, area.y + 16, area.w - 56, area.h - 32);
        draw_box(canvas, panel, None);
        logo(
            canvas,
            "ARENA",
            (middle, panel.y + 14),
            5,
            &palette::LOGO,
            panel,
        );
        centered(
            canvas,
            "MOVE ONE WAY, FIRE ANOTHER",
            (middle, panel.y + 62),
            master::SALMON,
            1,
        );
        if (self.steps / 30) % 3 != 2 {
            centered(
                canvas,
                "TAP OR PRESS ENTER",
                (middle, panel.y + 80),
                WHITE,
                1,
            );
        }
        let best = format!("BEST {}", self.best);
        centered(canvas, &best, (middle, panel.y + 96), DIM, 1);
        let x = panel.x + 26;
        let mut y = panel.y + 116;
        let beat = frame(self.steps, 10, 2);
        let rows = [
            (&SLIME[beat][..], palette::SLIME, "SLIMES AND BLOBS CHASE"),
            (&TURRET[beat][..], palette::TURRET, "TURRETS SHOOT BACK"),
            (&RAPID[..], palette::RAPID, "R: RAPID FIRE"),
            (&TRIPLE[..], palette::TRIPLE, "3: TRIPLE SHOT"),
        ];
        for (art, colors, text) in rows {
            Sprite::new(art).draw(canvas, (x, y - 3), &colors, panel);
            label(canvas, text, (x + 22, y), WHITE, 1);
            y += 18;
        }
    }
}

/// The floor: slabs, a few worn pale spots placed by `hash` so the
/// grid does not look stamped, and the top wall's shadow along its top
/// edge.
fn draw_floor(canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    let slab = Sprite::new(&FLOOR);
    for row in 0..(area.h + 15) / 16 {
        for column in 0..(area.w + 15) / 16 {
            let at = (area.x + column * 16, area.y + row * 16);
            slab.draw(canvas, at, &palette::FLOOR, area);
            let wear = hash(column as i64, row as i64, 61);
            if wear < 0.35 {
                let (dx, dy) = (2 + (wear * 30.0) as i32 % 10, 3 + (wear * 70.0) as i32 % 9);
                let spot = Rect::new(at.0 + dx, at.1 + dy, 2, 1);
                fill(canvas, spot, area, palette::FLOOR[2]);
                fill(
                    canvas,
                    Rect::new(spot.x + 1, spot.y + 1, 2, 1),
                    area,
                    palette::FLOOR[0],
                );
            }
        }
    }
    dither(
        canvas,
        Rect::new(area.x, area.y, area.w, 2),
        Dither::ThreeQuarters,
        master::BLACK,
        area,
    );
    dither(
        canvas,
        Rect::new(area.x, area.y + 2, area.w, 2),
        Dither::Quarter,
        master::BLACK,
        area,
    );
}

/// The walls in 3/4 view: the top wall shows its brick face, the side
/// and bottom walls their capped tops.
fn draw_walls(canvas: &mut Canvas, layout: &Layout) {
    let frame = layout.frame();
    let field = layout.field_rect();
    let [mortar, brick, lit] = palette::BRICK;
    let [edge, cap, shine] = palette::CAP;
    // Caps all round, then the top wall's face over its part.
    canvas.fill_rect(frame, cap);
    let mut x = frame.x + 3;
    while x < frame.x + frame.w {
        canvas.fill_rect(Rect::new(x, frame.y, 1, frame.h), edge);
        x += 12;
    }
    canvas.fill_rect(Rect::new(frame.x, frame.y, frame.w, 1), shine);
    canvas.fill_rect(Rect::new(frame.x, frame.y, 1, frame.h), shine);
    canvas.fill_rect(
        Rect::new(frame.x, frame.y + frame.h - 1, frame.w, 1),
        mortar,
    );
    canvas.fill_rect(
        Rect::new(frame.x + frame.w - 1, frame.y, 1, frame.h),
        mortar,
    );
    let face = Rect::new(frame.x + 1, frame.y + 2, frame.w - 2, field.y - frame.y - 2);
    canvas.fill_rect(face, brick);
    for course in 0..face.h / 3 {
        let y = face.y + course * 3;
        canvas.fill_rect(Rect::new(face.x, y + 2, face.w, 1), mortar);
        canvas.fill_rect(Rect::new(face.x, y, face.w, 1), lit);
        let shift = if course % 2 == 0 { 0 } else { 4 };
        let mut jx = face.x + shift;
        while jx < face.x + face.w {
            canvas.fill_rect(Rect::new(jx, y, 1, 2), mortar);
            jx += 8;
        }
    }
    // The inner edge of the side and bottom walls drops to the floor.
    canvas.fill_rect(Rect::new(field.x - 1, field.y, 1, field.h), mortar);
    canvas.fill_rect(Rect::new(field.x + field.w, field.y, 1, field.h), lit);
    canvas.fill_rect(
        Rect::new(field.x - 1, field.y + field.h, field.w + 2, 1),
        lit,
    );
}

/// A gate: a dark doorway in a steel frame; while something is coming
/// it glows red and gold in turns.
fn draw_gate(canvas: &mut Canvas, layout: &Layout, gate: Gate, warning: Option<u32>) {
    let rect = gate_rect(layout, gate);
    let [dark, frame_color, shine] = palette::GATE;
    canvas.fill_rect(rect, dark);
    let Some(timer) = warning else {
        // Frame posts either side of the doorway.
        let (a, b) = match gate {
            Gate::Top | Gate::Bottom => (
                Rect::new(rect.x - 2, rect.y, 2, rect.h),
                Rect::new(rect.x + rect.w, rect.y, 2, rect.h),
            ),
            Gate::Left | Gate::Right => (
                Rect::new(rect.x, rect.y - 2, rect.w, 2),
                Rect::new(rect.x, rect.y + rect.h, rect.w, 2),
            ),
        };
        canvas.fill_rect(a, shine);
        canvas.fill_rect(b, frame_color);
        return;
    };
    let lit = (timer / 5).is_multiple_of(2);
    let [deep, hot, bright] = palette::GLOW;
    canvas.fill_rect(rect, if lit { hot } else { bright });
    let edge = if lit { deep } else { hot };
    canvas.fill_rect(Rect::new(rect.x, rect.y, rect.w, 1), edge);
    canvas.fill_rect(Rect::new(rect.x, rect.y + rect.h - 1, rect.w, 1), edge);
    canvas.fill_rect(Rect::new(rect.x, rect.y, 1, rect.h), edge);
    canvas.fill_rect(Rect::new(rect.x + rect.w - 1, rect.y, 1, rect.h), edge);
}

/// A pillar in 3/4 view: a capped top over a brick front, its shadow on
/// the floor down and right.
fn draw_pillar(canvas: &mut Canvas, layout: &Layout, block: Block) {
    let area = layout.field_rect();
    let rect = Rect::new(
        layout.field.0 + block.x as i32,
        layout.field.1 + block.y as i32,
        block.w as i32,
        block.h as i32,
    );
    let shadow = Rect::new(rect.x + 3, rect.y + rect.h, rect.w, 3);
    dither(canvas, shadow, Dither::ThreeQuarters, master::BLACK, area);
    let side = Rect::new(rect.x + rect.w, rect.y + 3, 3, rect.h);
    dither(canvas, side, Dither::ThreeQuarters, master::BLACK, area);
    let [edge, cap, shine] = palette::CAP;
    let [mortar, brick, lit] = palette::BRICK;
    let top = Rect::new(rect.x, rect.y, rect.w, PILLAR_TOP);
    fill(canvas, top, area, cap);
    fill(canvas, Rect::new(rect.x, rect.y, rect.w, 1), area, shine);
    fill(
        canvas,
        Rect::new(rect.x, rect.y, 1, PILLAR_TOP),
        area,
        shine,
    );
    fill(
        canvas,
        Rect::new(rect.x + rect.w - 1, rect.y, 1, PILLAR_TOP),
        area,
        edge,
    );
    let face = Rect::new(rect.x, rect.y + PILLAR_TOP, rect.w, rect.h - PILLAR_TOP);
    fill(canvas, face, area, brick);
    for course in 0..(face.h + 3) / 4 {
        let y = face.y + course * 4;
        fill(canvas, Rect::new(face.x, y, face.w, 1), area, mortar);
        fill(canvas, Rect::new(face.x, y + 1, face.w, 1), area, lit);
        let shift = if course % 2 == 0 { 3 } else { 7 };
        let mut jx = face.x + shift;
        while jx < face.x + face.w {
            fill(canvas, Rect::new(jx, y + 1, 1, 3), area, mortar);
            jx += 8;
        }
    }
    fill(
        canvas,
        Rect::new(face.x, face.y + face.h - 1, face.w, 1),
        area,
        mortar,
    );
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

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    let mut all: Vec<(&'static str, Vec<&'static [&'static str]>)> = vec![
        ("ROBOT_FRONT", ROBOT_FRONT.iter().map(|f| &f[..]).collect()),
        ("ROBOT_BACK", ROBOT_BACK.iter().map(|f| &f[..]).collect()),
        ("ROBOT_SIDE", ROBOT_SIDE.iter().map(|f| &f[..]).collect()),
        ("VISOR", vec![&VISOR_FRONT[..], &VISOR_SIDE[..]]),
        ("MUZZLE", MUZZLE.iter().map(|f| &f[..]).collect()),
        ("BOLT", vec![&BOLT[..]]),
        ("PELLET", PELLET.iter().map(|f| &f[..]).collect()),
        ("EYES", vec![&EYES[..]]),
        ("BIT_EYES", vec![&BIT_EYES[..]]),
        ("CORE", CORE.iter().map(|f| &f[..]).collect()),
        ("PICKUPS", vec![&RAPID[..], &TRIPLE[..], &LIFE[..]]),
        ("FLOOR", vec![&FLOOR[..]]),
        ("ICON", vec![&ICON[..]]),
    ];
    for kind in [
        Kind::Chaser,
        Kind::Wanderer,
        Kind::Splitter,
        Kind::Bit,
        Kind::Shooter,
        Kind::Brute,
    ] {
        all.push(("enemy", enemy_art(kind).0));
    }
    all
}
