//! Drawing the arena: the slab floor in brick walls seen from above and
//! in front (3/4 view), gates that glow while something is coming, the
//! pillars, the robot walking front, back or side with its gun drawn in
//! eight headings, every kind of enemy in its own idle, pickups, bolts
//! and shots, sized blasts, sparks and pop-ups, the shake and the gated
//! flash, the thumb pads, the HUD, banners and the screens. Sprites come
//! from `sprites`, colours from `palette`, the shared pieces (layers,
//! blasts, banners, the title and game over screens, juice) from
//! `sandbox_ui`; everything on the floor is clipped to it. Nothing is
//! turned or scaled at run time.

use super::*;
use crate::palette;
use crate::sprites::{
    self, BOLT, CORE, FLOOR, GUN, LIFE_ICON, MUZZLE, PELLET, ROBOT_BACK, ROBOT_FRONT, ROBOT_SIDE,
};
use arena_core::{BRUTE_HP, Block, FIRE_COOLDOWN, POWER_STEPS, RAPID_COOLDOWN};
use sandbox_ui::juice::Sparks;
use sandbox_ui::pixel::blast::{BlastSize, BlastTones, RETRO_FIRE, draw_sized};
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{
    Dither, Layers, Look, Sprite, SpriteLayer, banner, beat, dither, fill, frame, hash, outlined,
};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, RED, Title, WHITE, centered, draw_box, draw_button,
    draw_sound_button, fill_disc, game_over, label, shade, stat_box, title, title_card,
};

/// A banner's band grows to the floor's width over this many steps.
const BANNER_GROW: u64 = 8;
/// How long the muzzle flashes after a shot.
const MUZZLE_STEPS: u32 = 3;
/// The gun's middle sits this far from the robot's, and its flash this
/// far.
const GUN_OUT: f32 = 6.0;
const MUZZLE_OUT: f32 = 11.0;
/// A turret's barrel sits this far out from its middle.
const BARREL_OUT: f32 = 7.0;
/// A pillar's top face is this tall; the rest is its brick front.
const PILLAR_TOP: i32 = 7;
/// Pickups bob up and down by a pixel this often.
const BOB_HOLD: u64 = 12;
/// Walk frames and idle beats are held this many steps.
const WALK_HOLD: u64 = 8;
const IDLE_HOLD: u64 = 8;
/// A power-up's bar is this long (px) when full.
const POWER_BAR: i32 = 40;
/// Steps the sparks off a brute's armour fly.
const DING: Sparks = Sparks::PLATED;

/// Where the floor's things land on the canvas: the floor's top-left
/// (moved by a shake) and the floor itself, which clips them.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    fn at(&self, point: Vec2) -> (i32, i32) {
        (
            self.origin.0 + point.x.floor() as i32,
            self.origin.1 + point.y.floor() as i32,
        )
    }
}

/// The eighth of a turn `dir` points to: 0 east, 2 south, 4 west, 6
/// north (y grows down).
pub fn octant(dir: Vec2) -> usize {
    let turns = dir.y.atan2(dir.x) / std::f32::consts::TAU;
    ((turns * 8.0).round() as i32).rem_euclid(8) as usize
}

/// The gun frame (east, south-east, south) and flips for an octant.
fn gun_pose(octant: usize) -> (usize, Look) {
    let look = |flip_x, flip_y| Look {
        flip_x,
        flip_y,
        scale: 1,
    };
    match octant {
        0 => (0, look(false, false)),
        1 => (1, look(false, false)),
        2 => (2, look(false, false)),
        3 => (1, look(true, false)),
        4 => (0, look(true, false)),
        5 => (1, look(true, true)),
        6 => (2, look(false, true)),
        _ => (1, look(false, true)),
    }
}

/// The size, colours and length of a blast for what went down (`None`:
/// the robot hit).
fn boom_look(kind: Option<Kind>) -> (BlastSize, &'static BlastTones, u32) {
    match kind {
        None | Some(Kind::Brute) => (BlastSize::Large, &RETRO_FIRE, 2 * BOOM_STEPS),
        Some(Kind::Chaser) => (BlastSize::Small, &palette::GOO, BOOM_STEPS - 6),
        Some(Kind::Splitter) => (BlastSize::Medium, &palette::JELLY, BOOM_STEPS - 2),
        Some(Kind::Bit) => (BlastSize::Small, &palette::JELLY, BOOM_STEPS - 8),
        Some(Kind::Wanderer) => (BlastSize::Small, &RETRO_FIRE, BOOM_STEPS - 6),
        Some(Kind::Shooter) => (BlastSize::Medium, &RETRO_FIRE, BOOM_STEPS),
    }
}

/// The frame of an enemy's art it shows now: brutes by their armour
/// left, the rest on their own idle beat (offset by where they are).
pub fn enemy_frame(enemy: &Enemy) -> usize {
    let frames = sprites::enemy_frames(enemy.kind).len();
    match enemy.kind {
        Kind::Brute => sprites::brute_frame(enemy.hp, BRUTE_HP),
        _ => beat(u64::from(enemy.age), enemy.pos.x as i32, IDLE_HOLD, frames),
    }
}

/// Draw `art` centred on `at` with a black keyline and a black drop
/// shadow down and right, white all over while `flashed`.
fn draw_actor(
    canvas: &mut Canvas,
    art: Layers,
    at: (i32, i32),
    look: Look,
    flashed: bool,
    area: Rect,
) {
    let (w, h) = art.size();
    let top_left = (at.0 - w / 2, at.1 - h / 2);
    let shadow = |_, _| [master::BLACK; 3];
    let below = (top_left.0 + 1, top_left.1 + 2);
    art.draw_swapped(canvas, below, look, None, shadow, area);
    if flashed {
        art.draw_flashed(canvas, top_left, look, Some(master::BLACK), area);
    } else {
        art.draw_keyed(canvas, top_left, look, master::BLACK, area);
    }
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        let arena = &self.arena;
        for &(name, rect) in &layout.stat_boxes {
            let value = match name {
                "SCORE" => arena.score.to_string(),
                "BEST" => self.best.to_string(),
                "WAVE" => arena.wave.to_string(),
                "LIVES" => {
                    stat_box(canvas, rect, name, "");
                    self.draw_lives(canvas, rect);
                    continue;
                }
                _ => format!("X{}", arena.multiplier()),
            };
            stat_box(canvas, rect, name, &value);
        }
        let touch = self.input == InputKind::Touch;
        if !touch {
            for (i, line) in layout.help.iter().enumerate() {
                let (x, y) = layout.help_pos;
                label(canvas, line, (x, y + i as i32 * 18), DIM, 2);
            }
        }
        if touch || layout.help.is_empty() {
            for (name, rect) in layout.pads {
                draw_pad(canvas, name, rect);
            }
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
        let icon = Layers::new(LIFE_ICON[0]);
        let y = y - 1;
        let fit = (rect.w - 8) / 10;
        if lives <= fit {
            let width = lives * 10 - 2;
            for i in 0..lives {
                icon.draw(canvas, (x - width / 2 + i * 10, y), Look::PLAIN, rect);
            }
        } else {
            icon.draw(canvas, (x - 20, y), Look::PLAIN, rect);
            label(canvas, &format!("x{lives}"), (x - 8, y - 2), WHITE, 2);
        }
    }

    fn draw_arena(&self, canvas: &mut Canvas, layout: &Layout) {
        let arena = &self.arena;
        let area = layout.field_rect();
        draw_walls(canvas, layout);
        for gate in Gate::ALL {
            let warning = arena.warnings.iter().find(|w| w.gate == gate);
            draw_gate(canvas, layout, gate, warning.map(|w| w.timer));
        }
        let (dx, dy) = self.shake.offset(self.steps, self.motion);
        let view = View {
            origin: (area.x + dx, area.y + dy),
            area,
        };
        draw_floor(canvas, view);
        for warning in &arena.warnings {
            if (warning.timer / 5).is_multiple_of(2) {
                let (x, y) = view.at(warning.gate.spawn_point());
                let reach = warning.kind.radius() as i32 + 2;
                ring(canvas, (x as f32, y as f32), reach as f32, RED);
            }
        }
        for block in PILLARS {
            draw_pillar(canvas, view, block);
        }
        for pickup in &arena.pickups {
            if pickup.life > PICKUP_BLINK || (pickup.life / 6).is_multiple_of(2) {
                self.draw_pickup(canvas, view, pickup);
            }
        }
        // Enemies further up first, so lower ones stand in front.
        let mut enemies: Vec<&Enemy> = arena.enemies.iter().collect();
        enemies.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        for enemy in enemies {
            self.draw_enemy(canvas, view, enemy, arena.player.pos);
        }
        for &(pos, step) in &self.dings {
            let age = self.steps.saturating_sub(step);
            DING.draw(canvas, view.at(pos), age, area, self.motion);
        }
        for boom in &self.booms {
            let (size, tones, steps) = boom_look(boom.kind);
            let age = self.steps.saturating_sub(boom.step) as u32;
            draw_sized(
                canvas,
                size,
                tones,
                view.at(boom.pos),
                (age, steps),
                boom.seed,
                area,
            );
        }
        for spark in &arena.sparks {
            let (color, size) = match spark.life {
                16.. => (WHITE, 2),
                8.. => (GOLD, 1),
                _ => (master::SCARLET, 1),
            };
            let (x, y) = view.at(spark.pos);
            fill(canvas, Rect::new(x, y, size, size), area, color);
        }
        let bolt = Layers::new(BOLT[0]);
        for bullet in &arena.bullets {
            draw_keyed(canvas, bolt, view.at(bullet.pos), area);
        }
        let player = &arena.player;
        let hidden = player.invulnerable > 0 && (player.invulnerable / 6).is_multiple_of(2);
        if !hidden {
            self.draw_robot(canvas, view);
        }
        // Turret shots last, over everything: they are the threat.
        let pulse = Layers::new(PELLET[frame(self.steps, 5, PELLET.len())]);
        for shot in &arena.shots {
            draw_keyed(canvas, pulse, view.at(shot.pos), area);
        }
        self.draw_powers(canvas, area);
        if self.phase == Phase::Playing {
            self.popups
                .draw_offset(canvas, view.origin, area, self.steps, self.motion);
        }
        self.flash.draw(canvas, area, self.steps, self.motion);
        if !self.sound_on {
            let at = (area.x + 60, area.y + area.h - 12);
            outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
        }
    }

    /// Rapid fire and triple shot while they last: the pickup's art and
    /// a bar running down, blinking near its end, top left of the floor.
    fn draw_powers(&self, canvas: &mut Canvas, area: Rect) {
        let player = &self.arena.player;
        let mut y = area.y + 6;
        for (left, power) in [(player.rapid, Power::Rapid), (player.triple, Power::Triple)] {
            if left == 0 {
                continue;
            }
            if left > POWER_BLINK || (left / 8).is_multiple_of(2) {
                let art = Layers::new(sprites::pickup_art(power)[0]);
                art.draw_keyed(canvas, (area.x + 6, y), Look::PLAIN, BLACK, area);
                let full = POWER_BAR * left as i32 / POWER_STEPS as i32;
                let bar = Rect::new(area.x + 24, y + 5, POWER_BAR + 2, 5);
                fill(canvas, bar, area, BLACK);
                let color = match power {
                    Power::Rapid => palette::RAPID[1],
                    _ => palette::TRIPLE[1],
                };
                fill(
                    canvas,
                    Rect::new(bar.x + 1, bar.y + 1, full.max(1), 3),
                    area,
                    color,
                );
            }
            y += 18;
        }
    }

    /// The robot: front, back or side for the way it faces (side flipped
    /// to face right), walking while it moves, its gun in the drawn
    /// heading nearest its aim (behind it when aiming up) and a flash at
    /// the muzzle just after a shot.
    fn draw_robot(&self, canvas: &mut Canvas, view: View) {
        let player = &self.arena.player;
        let facing = player.facing;
        let side = facing.x.abs() > facing.y.abs() + 0.1;
        let up = !side && facing.y < 0.0;
        let look = if side && facing.x > 0.0 {
            Look::FLIP_X
        } else {
            Look::PLAIN
        };
        let frames = if side {
            ROBOT_SIDE
        } else if up {
            ROBOT_BACK
        } else {
            ROBOT_FRONT
        };
        let step = if self.walking {
            frame(self.steps, WALK_HOLD, frames.len())
        } else {
            0
        };
        let gun_behind = octant(facing) >= 5;
        if gun_behind {
            self.draw_gun(canvas, view);
        }
        let at = view.at(player.pos);
        draw_actor(
            canvas,
            Layers::new(frames[step]),
            at,
            look,
            false,
            view.area,
        );
        if !gun_behind {
            self.draw_gun(canvas, view);
        }
    }

    fn draw_gun(&self, canvas: &mut Canvas, view: View) {
        let player = &self.arena.player;
        let facing = player.facing.normalized();
        let (pose, look) = gun_pose(octant(facing));
        let (x, y) = view.at(player.pos + facing * GUN_OUT);
        Layers::new(GUN[pose]).draw_keyed(canvas, (x - 4, y - 4), look, BLACK, view.area);
        let reload = if player.rapid > 0 {
            RAPID_COOLDOWN
        } else {
            FIRE_COOLDOWN
        };
        if player.cooldown + MUZZLE_STEPS > reload && player.cooldown > 0 {
            let tip = view.at(player.pos + facing * MUZZLE_OUT);
            let flash = Layers::new(MUZZLE[frame(self.steps, 2, MUZZLE.len())]);
            flash.draw(canvas, (tip.0 - 2, tip.1 - 2), Look::PLAIN, view.area);
        }
    }

    /// An enemy centred on its place: its own frame and beat, white
    /// after a hit; turrets aim a barrel at the robot, brutes show their
    /// core looking at it and the armour left.
    fn draw_enemy(&self, canvas: &mut Canvas, view: View, enemy: &Enemy, target: Vec2) {
        let area = view.area;
        let (x, y) = view.at(enemy.pos);
        let look = (target - enemy.pos).normalized();
        let frames = sprites::enemy_frames(enemy.kind);
        let art = Layers::new(frames[enemy_frame(enemy)]);
        let flashed = enemy.flash > 0;
        draw_actor(canvas, art, (x, y), Look::PLAIN, flashed, area);
        match enemy.kind {
            Kind::Shooter => {
                let (pose, flips) = gun_pose(octant(look));
                let (bx, by) = view.at(enemy.pos + look * BARREL_OUT);
                let barrel = Layers::new(GUN[pose]);
                barrel.draw_keyed(canvas, (bx - 4, by - 4), flips, BLACK, area);
            }
            Kind::Brute => {
                let (lx, ly) = ((look.x * 2.4).round() as i32, look.y.round() as i32);
                let core = Layers::new(CORE[frame(self.steps, 12, CORE.len())]);
                let at = (x - 4 + lx, y - 5 + ly);
                if flashed {
                    core.draw_flashed(canvas, at, Look::PLAIN, None, area);
                } else {
                    core.draw(canvas, at, Look::PLAIN, area);
                }
                // Armour left, over its head.
                let r = enemy.radius() as i32;
                let width = 2 * r;
                let left = width * enemy.hp as i32 / BRUTE_HP as i32;
                let bar = Rect::new(x - r, y - r - 7, width, 3);
                fill(canvas, bar, area, master::BLACK);
                let inner = Rect::new(bar.x + 1, bar.y + 1, (left - 2).max(0), 1);
                fill(canvas, inner, area, RED);
            }
            _ => {}
        }
    }

    /// A pickup bobbing on its spot, a shadow under it.
    fn draw_pickup(&self, canvas: &mut Canvas, view: View, pickup: &Pickup) {
        let (x, y) = view.at(pickup.pos);
        let bob = frame(self.steps + pickup.pos.x as u64, BOB_HOLD, 2) as i32;
        let half = arena_core::PICKUP_RADIUS as i32;
        let shadow = Rect::new(x - half + 2, y + half + 1, 2 * half - 2, 2);
        dither(
            canvas,
            shadow,
            Dither::ThreeQuarters,
            master::BLACK,
            view.area,
        );
        let art = Layers::new(sprites::pickup_art(pickup.power)[0]);
        draw_keyed(canvas, art, (x, y - bob), view.area);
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
        match self.phase {
            Phase::Ready => self.draw_title(canvas, area),
            Phase::Paused => self.draw_pause(canvas, layout),
            Phase::Over => {
                let ready = self.steps >= self.over_step + RESTART_STEPS;
                let over = Over {
                    score: u64::from(self.arena.score),
                    best: u64::from(self.best),
                    new_best: self.new_best,
                    prompt: if ready {
                        Prompt::restart(self.input)
                    } else {
                        ""
                    },
                    step: self.steps,
                };
                let (w, h) = over.size();
                let rect = Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h);
                game_over(canvas, rect, &over);
            }
            Phase::Playing => {
                let banner = self
                    .banner
                    .as_ref()
                    .filter(|(_, until)| self.steps < *until);
                if let Some((text, until)) = banner {
                    let age = (self.steps + BANNER_STEPS).saturating_sub(*until);
                    let (band, open) = banner::opening(area, area.y + 40, 26, age, BANNER_GROW);
                    banner::plate(canvas, band, palette::PLATE, None, area);
                    if open {
                        let middle = area.x + area.w / 2;
                        title(canvas, text, (middle, band.y + 13), GOLD, 2);
                    }
                }
            }
        }
    }

    /// The pause box: PAUSED, how to go on, and the reduced-motion switch.
    fn draw_pause(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.field_rect();
        let middle = area.x + area.w / 2;
        let rect = Rect::new(middle - 116, area.y + area.h / 2 - 58, 232, 114);
        draw_box(canvas, rect, None);
        centered(canvas, "PAUSED", (middle, rect.y + 18), GOLD, 2);
        let prompt = Prompt::pause(self.input);
        centered(canvas, prompt, (middle, rect.y + 42), WHITE, 2);
        let button = self.motion_button(layout);
        draw_box(canvas, button, None);
        let text = match self.input {
            InputKind::Keys => format!("R {}", self.motion.label()),
            _ => self.motion.label().to_string(),
        };
        centered(canvas, &text, center(button), WHITE, 2);
    }

    /// The ready screen on a card over the empty arena: the logo, a
    /// tagline, who is coming and what the pickups do (each sprite on
    /// its beat), how to start and the best.
    fn draw_title(&self, canvas: &mut Canvas, area: Rect) {
        let beat_of = |frames: &'static [&'static [SpriteLayer<'static>]], lag: u64| {
            Layers::new(frames[frame(self.steps + lag, IDLE_HOLD, frames.len())])
        };
        let legend = [
            Legend {
                art: beat_of(sprites::SLIME, 0),
                text: "SLIMES CHASE",
            },
            Legend {
                art: beat_of(sprites::TURRET, 5),
                text: "TURRETS SHOOT",
            },
            Legend {
                art: beat_of(sprites::PICKUP_RAPID, 0),
                text: "RAPID FIRE",
            },
            Legend {
                art: beat_of(sprites::PICKUP_TRIPLE, 0),
                text: "TRIPLE SHOT",
            },
        ];
        let title = Title {
            logo: "ARENA",
            look: palette::LOGO,
            tagline: "MOVE AND FIRE APART",
            prompt: Prompt::start(self.input),
            best: Some(u64::from(self.best)),
            legend: &legend,
            step: self.steps,
        };
        title_card(canvas, area, &title);
    }
}

/// `art` centred on `at`, keyed in black.
fn draw_keyed(canvas: &mut Canvas, art: Layers, at: (i32, i32), area: Rect) {
    let (w, h) = art.size();
    art.draw_keyed(
        canvas,
        (at.0 - w / 2, at.1 - h / 2),
        Look::PLAIN,
        BLACK,
        area,
    );
}

/// A thumb pad: a dim deck with a ring where the stick reaches, ticks at
/// the four ways and its name.
fn draw_pad(canvas: &mut Canvas, name: &str, rect: Rect) {
    let [_, deck, rim] = palette::DECK;
    canvas.fill_rect(rect, deck);
    canvas.outline(rect, rim, 1);
    let (x, y) = center(rect);
    let r = STICK_RADIUS;
    ring(canvas, (x as f32, y as f32), r, rim);
    ring(canvas, (x as f32, y as f32), r + 1.0, rim);
    let reach = r as i32 + 6;
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        let (tx, ty) = (x + dx * reach, y + dy * reach);
        canvas.fill_rect(Rect::new(tx - 2, ty - 2, 4, 4), master::STAR_FAR);
    }
    centered(canvas, name, (x, y), DIM, 2);
}

/// The floor: slabs from the (shaken) origin, a few worn pale spots
/// placed by `hash` so the grid does not look stamped, and the top
/// wall's shadow along its top edge.
fn draw_floor(canvas: &mut Canvas, view: View) {
    let area = view.area;
    let slab = Sprite::new(&FLOOR);
    let (ox, oy) = view.origin;
    for row in -1..(area.h + 15) / 16 + 1 {
        for column in -1..(area.w + 15) / 16 + 1 {
            let at = (ox + column * 16, oy + row * 16);
            slab.draw(canvas, at, &palette::FLOOR, area);
            let wear = hash(column as i64, row as i64, 61);
            if wear < 0.35 {
                let (dx, dy) = (2 + (wear * 30.0) as i32 % 10, 3 + (wear * 70.0) as i32 % 9);
                let spot = Rect::new(at.0 + dx, at.1 + dy, 2, 1);
                fill(canvas, spot, area, palette::FLOOR[2]);
                let under = Rect::new(spot.x + 1, spot.y + 1, 2, 1);
                fill(canvas, under, area, palette::FLOOR[0]);
            }
        }
    }
    let top = |dy, h| Rect::new(area.x, area.y + dy, area.w, h);
    dither(
        canvas,
        top(0, 2),
        Dither::ThreeQuarters,
        master::BLACK,
        area,
    );
    dither(canvas, top(2, 2), Dither::Quarter, master::BLACK, area);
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
fn draw_pillar(canvas: &mut Canvas, view: View, block: Block) {
    let area = view.area;
    let (x, y) = view.at(Vec2::new(block.x, block.y));
    let rect = Rect::new(x, y, block.w as i32, block.h as i32);
    let shadow = Rect::new(rect.x + 3, rect.y + rect.h, rect.w, 3);
    dither(canvas, shadow, Dither::ThreeQuarters, master::BLACK, area);
    let side = Rect::new(rect.x + rect.w, rect.y + 3, 3, rect.h);
    dither(canvas, side, Dither::ThreeQuarters, master::BLACK, area);
    let [edge, cap, shine] = palette::CAP;
    let [mortar, brick, lit] = palette::BRICK;
    let top = Rect::new(rect.x, rect.y, rect.w, PILLAR_TOP);
    fill(canvas, top, area, cap);
    fill(canvas, Rect::new(rect.x, rect.y, rect.w, 1), area, shine);
    let left = Rect::new(rect.x, rect.y, 1, PILLAR_TOP);
    fill(canvas, left, area, shine);
    let right = Rect::new(rect.x + rect.w - 1, rect.y, 1, PILLAR_TOP);
    fill(canvas, right, area, edge);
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
    let base = Rect::new(face.x, face.y + face.h - 1, face.w, 1);
    fill(canvas, base, area, mortar);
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
