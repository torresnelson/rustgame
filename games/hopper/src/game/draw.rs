//! Drawing Hopper: the yard (the warehouse wall and its girder, the
//! canal with its stone copings, the rail beds with sleepers and rails,
//! the paved platforms), the lifts with their nests, the carts, engines,
//! barges and crates, the clockwork frog and how it is lost, the juice,
//! the HUD with the mainspring gauge, banners and the screens. Sprites
//! come from `sprites`, colours from `palette`, the shared pieces from
//! `sandbox_ui`; everything on the field is clipped to it, and a shake
//! moves the field's contents, never the HUD.

use super::*;
use crate::palette;
use crate::sprites::{
    self, ARROW_LEFT, ARROW_UP, BARGE, CART, CRATE, ENGINE, FROG, LAMP, LIFE, LIFT, NESTLED, PUFF,
    SPLASH, WRECK,
};
use hopper_core::{Ground, HOP_STEPS, Hopper, Kind, LIFT_ROW, Lane, NESTS, ROWS, ground};
use sandbox_ui::BLACK;
use sandbox_ui::juice::{Sparks, screen_flash_in};
use sandbox_ui::pixel::{
    Dither, Layers, Look, Sprite, banner, beat, dither_at, fill, frame, hash, outlined,
};
use sandbox_ui::widgets::{
    DIM, GOLD, Legend, Over, Prompt, Title, WHITE, blink_on, center, centered, draw_box,
    draw_button, draw_sound_button, fit_scale, game_over, life_box, stat_box, title_card,
};

/// A banner's band grows to the field's width over this many steps.
const BANNER_GROW: u64 = 8;
/// A splash shows each frame this many steps.
const SPLASH_HOLD: u32 = 6;
/// Carts' and engines' wheels turn a frame every this many steps.
const WHEEL_HOLD: u64 = 6;
/// Crates bob a pixel every this many steps, each out of step.
const BOB_HOLD: u64 = 20;
/// Water drifts one pixel every this many steps, the way its lane flows.
const WATER_DRIFT: u64 = 5;
/// An engine puffs every this many steps; a puff lives this long.
const PUFF_EVERY: u64 = 30;
const PUFF_LIFE: u64 = 24;
/// Sparks where a nest fills, and off a hit frog.
const NEST_SPARKS: Sparks = Sparks {
    count: 6,
    steps: 18,
    palette: palette::SPARK,
};
const HIT_SPARKS: Sparks = Sparks {
    count: 5,
    steps: 14,
    palette: palette::SPARK,
};

/// Where the field's things land on the canvas: the field's top-left
/// (moved by a shake) and the field itself, which clips them.
#[derive(Clone, Copy)]
struct View {
    origin: (i32, i32),
    area: Rect,
}

impl View {
    /// The canvas point of field `(x, y)`.
    fn at(&self, x: f32, y: f32) -> (i32, i32) {
        (
            self.origin.0 + x.round() as i32,
            self.origin.1 + y.round() as i32,
        )
    }

    /// The top of `row` on the canvas.
    fn row_y(&self, row: i32) -> i32 {
        self.origin.1 + row * CELL as i32
    }
}

/// The frog's pose index and look for facing `dir`, sat or mid-hop.
pub fn pose(dir: Dir, hop: bool) -> (usize, Look) {
    let hop = usize::from(hop);
    match dir {
        Dir::Up => (hop, Look::PLAIN),
        Dir::Down => (2 + hop, Look::PLAIN),
        Dir::Left => (4 + hop, Look::PLAIN),
        Dir::Right => (4 + hop, Look::FLIP_X),
    }
}

pub(super) fn draw(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    canvas.fill(BLACK);
    for &(name, rect) in &layout.stat_boxes {
        let value = match name {
            "SCORE" => game.field.score,
            "BEST" => game.best,
            "LEVEL" => game.field.level,
            _ => {
                life_box(canvas, rect, name, game.field.lives, Layers::new(&LIFE));
                continue;
            }
        };
        stat_box(canvas, rect, name, &value.to_string());
    }
    for button in &layout.buttons {
        draw_hud_button(game, canvas, button);
    }
    draw_gauge(game, canvas, layout.timer);
    draw_field(game, canvas, layout);
    draw_message(game, canvas, layout);
}

/// Sound and pause, and the hop buttons with their drawn arrows.
fn draw_hud_button(game: &Game, canvas: &mut Canvas, button: &Button) {
    let (rows, look): (&[&str], Look) = match button.action {
        SOUND => return draw_sound_button(canvas, button, game.sound_on),
        "up" => (&ARROW_UP, Look::PLAIN),
        "down" => (
            &ARROW_UP,
            Look {
                flip_y: true,
                ..Look::PLAIN
            },
        ),
        "left" => (&ARROW_LEFT, Look::PLAIN),
        "right" => (&ARROW_LEFT, Look::FLIP_X),
        _ => {
            let label = if game.phase == Phase::Paused {
                ">"
            } else {
                button.label
            };
            let shown = Button::new(button.action, label, button.rect);
            return draw_button(canvas, &shown, WHITE);
        }
    };
    draw_box(canvas, button.rect, None);
    let sprite = Sprite::new(rows);
    let (w, h) = sprite.size();
    let (cx, cy) = center(button.rect);
    let at = (cx - w / 2, cy - h / 2);
    sprite.draw_keyed_as(canvas, at, &palette::ARROW, look, BLACK, button.rect);
}

/// The mainspring gauge: a bar that runs down (upright in landscape,
/// from the top; across in portrait, from the right), leaf while well
/// wound, gold under half, red under a quarter, blinking in the hurry.
fn draw_gauge(game: &Game, canvas: &mut Canvas, rect: Rect) {
    use sandbox_ui::pixel::palette::{CREAM, GOLD as BRASS, LEAF, LIME, RED, SALMON, SILVER};
    canvas.fill_rect(rect, BLACK);
    canvas.outline(rect, SILVER, 1);
    let left = wound(&game.field);
    let (color, light) = match left {
        _ if game.hurry() && !blink_on(game.steps) => (SALMON, CREAM),
        l if l < 0.25 => (RED, SALMON),
        l if l < 0.5 => (BRASS, CREAM),
        _ => (LEAF, LIME),
    };
    let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
    if inner.h > inner.w {
        let h = (inner.h as f32 * left).round() as i32;
        let bar = Rect::new(inner.x, inner.y + inner.h - h, inner.w, h);
        canvas.fill_rect(bar, color);
        canvas.fill_rect(Rect::new(bar.x, bar.y, 1, h), light);
    } else {
        let w = (inner.w as f32 * left).round() as i32;
        let bar = Rect::new(inner.x, inner.y, w, inner.h);
        canvas.fill_rect(bar, color);
        canvas.fill_rect(Rect::new(bar.x, bar.y, w, 1), light);
    }
}

fn draw_field(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    draw_box(canvas, layout.frame(), None);
    let area = layout.field_rect();
    let (dx, dy) = game.shake.offset(game.steps, game.motion);
    let view = View {
        origin: (area.x + dx, area.y + dy),
        area,
    };
    // One cell more round the yard, so a shaken field shows no gap.
    canvas.fill_rect(area, BLACK);
    for row in 0..ROWS {
        draw_ground(game, canvas, view, row);
    }
    for lane in &game.field.lanes {
        if lane.kind == Kind::Train {
            draw_steam(game, canvas, view, lane);
        }
    }
    for lane in &game.field.lanes {
        draw_lane(game, canvas, view, lane);
    }
    draw_lifts(game, canvas, view);
    match lost_for(&game.field) {
        Some((cause, age)) => draw_loss(game, canvas, view, cause, age),
        None if game.field.state == State::Alive => draw_frog(game, canvas, view),
        None => {}
    }
    if let Some((x, at)) = game.nested {
        let age = game.steps.saturating_sub(at);
        let spot = (x, CELL as i32 / 2);
        NEST_SPARKS.draw_offset(canvas, view.origin, spot, age, area, game.motion);
    }
    if game.phase == Phase::Playing || game.demo() {
        game.popups
            .draw_offset(canvas, view.origin, area, game.steps, game.motion);
    }
    if let Some(age) = game.flash.age(game.steps) {
        screen_flash_in(canvas, area, age, palette::FLASH, game.motion);
    }
    if !game.sound_on {
        let at = (area.x + area.w / 2, area.y + 150);
        outlined(canvas, "SOUND OFF", at, DIM, BLACK, 2, area);
    }
}

/// The ground of `row`: the wall, canal, rail bed or paving.
fn draw_ground(game: &Game, canvas: &mut Canvas, view: View, row: i32) {
    // Each strip reaches a few px past the field's sides, so a shake
    // never shows a gap.
    let strip = Rect::new(
        view.origin.0 - 4,
        view.row_y(row),
        FIELD_W as i32 + 8,
        CELL as i32,
    );
    match ground(row) {
        Ground::Lifts => draw_wall(canvas, view, strip),
        Ground::Canal => draw_canal(game, canvas, view, strip, row),
        Ground::Rail => draw_rails(canvas, view, strip),
        Ground::Platform => draw_paving(canvas, view, strip, row),
    }
}

/// The warehouse wall behind the lifts: brick courses, each lit along
/// its top, the joints offset course to course, and the girder the
/// lifts run on.
fn draw_wall(canvas: &mut Canvas, view: View, strip: Rect) {
    let area = view.area;
    let [mortar, brick, girder] = palette::WALL;
    fill(canvas, strip, area, brick);
    for course in 0..3 {
        let y = strip.y + 7 + course * 5;
        fill(canvas, Rect::new(strip.x, y, strip.w, 1), area, mortar);
        let offset = if course % 2 == 0 { 0 } else { 6 };
        let mut x = view.origin.0 + offset;
        while x < strip.x + strip.w {
            fill(canvas, Rect::new(x, y + 1, 1, 4), area, mortar);
            x += 12;
        }
    }
    fill(
        canvas,
        Rect::new(strip.x, strip.y + 2, strip.w, 3),
        area,
        girder,
    );
    fill(
        canvas,
        Rect::new(strip.x, strip.y + 5, strip.w, 1),
        area,
        BLACK,
    );
    let mut x = view.origin.0 + 3;
    while x < strip.x + strip.w {
        fill(canvas, Rect::new(x, strip.y + 3, 1, 1), area, mortar);
        x += 8;
    }
}

/// A canal lane: the water with troughs and glints drifting the way
/// the lane flows, and a stone coping where it meets land.
fn draw_canal(game: &Game, canvas: &mut Canvas, view: View, strip: Rect, row: i32) {
    let area = view.area;
    let [trough, water, glint] = palette::WATER;
    fill(canvas, strip, area, water);
    let flow = game.field.lane(row).map_or(1.0, |l| l.speed.signum()) as i64;
    let drift = (game.steps / WATER_DRIFT) as i64 * flow;
    for k in -2..16_i64 {
        let x0 = (k * 20 + drift).rem_euclid(300) - 20;
        let jitter = (hash(k, i64::from(row), 5) * 8.0) as i32;
        let x = view.origin.0 + x0 as i32;
        let y = strip.y + 5 + jitter;
        fill(canvas, Rect::new(x, y, 6, 1), area, trough);
        fill(canvas, Rect::new(x + 2, y + 1, 5, 1), area, trough);
        if hash(k, i64::from(row), 9) < 0.4 {
            fill(
                canvas,
                Rect::new(x + 9, y + 6 - jitter / 2, 2, 1),
                area,
                glint,
            );
        }
    }
    let [joint, _, stone] = palette::PAVING;
    if ground(row - 1) != Ground::Canal {
        fill(canvas, Rect::new(strip.x, strip.y, strip.w, 2), area, stone);
        fill(
            canvas,
            Rect::new(strip.x, strip.y + 2, strip.w, 1),
            area,
            joint,
        );
    }
    if ground(row + 1) != Ground::Canal {
        let y = strip.y + strip.h - 2;
        fill(canvas, Rect::new(strip.x, y, strip.w, 2), area, stone);
        fill(canvas, Rect::new(strip.x, y - 1, strip.w, 1), area, trough);
    }
}

/// A rail bed: ballast stones (dithered, fixed to the field so they
/// shake with it), sleepers, and two rails, the near one lit.
fn draw_rails(canvas: &mut Canvas, view: View, strip: Rect) {
    let area = view.area;
    let [shade, ballast, sleeper] = palette::BALLAST;
    fill(canvas, strip, area, ballast);
    let stones = Rect::new(strip.x, strip.y + 2, strip.w, strip.h - 3);
    dither_at(canvas, stones, Dither::Quarter, shade, view.origin, area);
    let mut x = view.origin.0 + 2;
    while x < strip.x + strip.w {
        fill(canvas, Rect::new(x, strip.y + 10, 3, 9), area, sleeper);
        x += 10;
    }
    let [under, iron, top] = palette::RAIL;
    for (y, lit) in [(strip.y + 11, false), (strip.y + 17, true)] {
        fill(
            canvas,
            Rect::new(strip.x, y, strip.w, 1),
            area,
            if lit { top } else { iron },
        );
        fill(canvas, Rect::new(strip.x, y + 1, strip.w, 1), area, under);
    }
}

/// A paved platform: slabs with offset joints, lit along the top edge,
/// shaded along the bottom; bollards on the start dock.
fn draw_paving(canvas: &mut Canvas, view: View, strip: Rect, row: i32) {
    let area = view.area;
    let [joint, slab, edge] = palette::PAVING;
    fill(canvas, strip, area, slab);
    fill(canvas, Rect::new(strip.x, strip.y, strip.w, 1), area, edge);
    fill(
        canvas,
        Rect::new(strip.x, strip.y + 10, strip.w, 1),
        area,
        joint,
    );
    fill(
        canvas,
        Rect::new(strip.x, strip.y + 19, strip.w, 1),
        area,
        joint,
    );
    for half in 0..2 {
        let mut x = view.origin.0 + 9 + half * 10;
        while x < strip.x + strip.w {
            let y = strip.y + 1 + half * 10;
            fill(canvas, Rect::new(x, y, 1, 9), area, joint);
            x += 20;
        }
    }
    if row == PLATFORM_ROW_DRAWN {
        // The signal platform's lamp posts at either end.
        for x in [view.origin.0 + 4, view.origin.0 + FIELD_W as i32 - 7] {
            fill(canvas, Rect::new(x, strip.y + 4, 3, 13), area, joint);
            fill(canvas, Rect::new(x + 1, strip.y + 5, 1, 11), area, edge);
            fill(
                canvas,
                Rect::new(x, strip.y + 3, 3, 2),
                area,
                palette::BRASS[1],
            );
        }
    }
}

/// The signal platform's row, for its lamp posts.
const PLATFORM_ROW_DRAWN: i32 = hopper_core::PLATFORM_ROW;

/// Steam over each engine's chimney: a puff every [`PUFF_EVERY`] steps
/// rising and drifting back, drawn under every vehicle.
fn draw_steam(game: &Game, canvas: &mut Canvas, view: View, lane: &Lane) {
    let y = view.row_y(lane.row);
    let right = lane.speed > 0.0;
    for (i, (left, _)) in lane.spans().enumerate() {
        let age = (game.steps + i as u64 * 13) % PUFF_EVERY;
        if age >= PUFF_LIFE {
            continue;
        }
        let chimney = if right { 31.0 } else { 7.0 };
        let back = (age / 4) as i32 * if right { -1 } else { 1 };
        let (x, _) = view.at(left + chimney, 0.0);
        let puff = Sprite::new(&PUFF[(age * 3 / PUFF_LIFE) as usize]);
        let at = (x - 4 + back, y - 6 - (age / 6) as i32);
        puff.draw(canvas, at, &palette::STEAM, view.area);
    }
}

/// Every item of a lane: carts and engines on their rails, barges and
/// crates on the water, keyed in black.
fn draw_lane(game: &Game, canvas: &mut Canvas, view: View, lane: &Lane) {
    let area = view.area;
    let y = view.row_y(lane.row);
    let right = lane.speed > 0.0;
    let flip = if right { Look::PLAIN } else { Look::FLIP_X };
    let cell = CELL as i32;
    for (left, _) in lane.spans() {
        let (x, _) = view.at(left, 0.0);
        match lane.kind {
            Kind::Cart => {
                let turn = beat(game.steps, x, WHEEL_HOLD, 2);
                Layers::new(CART[turn]).draw_keyed(canvas, (x, y), flip, BLACK, area);
            }
            Kind::Train => {
                let turn = beat(game.steps, x, WHEEL_HOLD, 2);
                Layers::new(ENGINE[turn]).draw_keyed(canvas, (x, y), flip, BLACK, area);
            }
            Kind::Barge => {
                let pieces = (lane.len / CELL) as i32;
                for k in 0..pieces {
                    // Stern, middles, bow, the bow the way it goes.
                    let piece = match (k, right) {
                        (0, true) => 0,
                        (0, false) => 2,
                        (k, true) if k == pieces - 1 => 2,
                        (k, false) if k == pieces - 1 => 0,
                        _ => 1,
                    };
                    let at = (x + k * cell, y);
                    Layers::new(BARGE[piece]).draw_keyed(canvas, at, flip, BLACK, area);
                }
            }
            Kind::Crates => {
                for k in 0..(lane.len / CELL) as i32 {
                    let at = (x + k * cell, y);
                    let bob = beat(game.steps, at.0 + k * 7, BOB_HOLD, 2);
                    Layers::new(CRATE[bob]).draw_keyed(canvas, at, Look::PLAIN, BLACK, area);
                }
            }
            Kind::Lift => {}
        }
    }
}

/// The lifts on the girder: each a trolley, cable and basket with its
/// nest, a lit lamp over an empty nest, a frog in a filled one.
fn draw_lifts(game: &Game, canvas: &mut Canvas, view: View) {
    let area = view.area;
    let y = view.row_y(LIFT_ROW);
    for i in 0..NESTS {
        let (x, _) = view.at(game.field.lift_x(i) - CELL / 2.0, 0.0);
        Layers::new(&LIFT).draw_keyed(canvas, (x, y), Look::PLAIN, BLACK, area);
        let filled = game.field.nests[i];
        if filled {
            Layers::new(&NESTLED).draw_keyed(canvas, (x + 4, y + 6), Look::PLAIN, BLACK, area);
        }
        let lamp = if !filled && blink_on(game.steps + i as u64 * 12) {
            palette::LAMP_ON
        } else {
            palette::LAMP_OFF
        };
        Sprite::new(&LAMP).draw(canvas, (x + 9, y + 1), &lamp, area);
    }
}

/// The frog, sat or mid-hop (lifted, over a dithered shadow fixed to
/// the field), facing its last hop.
fn draw_frog(game: &Game, canvas: &mut Canvas, view: View) {
    let hopper = game.field.hopper;
    let airborne = game.field.cooldown > HOP_STEPS / 2;
    draw_critter(canvas, view, hopper, airborne, None);
}

/// A frog at `hopper`, mid-hop or sat, in its colours or `colors`
/// (shell, trim).
fn draw_critter(
    canvas: &mut Canvas,
    view: View,
    hopper: Hopper,
    airborne: bool,
    colors: Option<(palette::Palette, palette::Palette)>,
) {
    let area = view.area;
    let (cx, cy) = view.at(hopper.x, hopper.row as f32 * CELL + CELL / 2.0);
    let (index, look) = pose(hopper.facing, airborne);
    let lift = if airborne {
        let shadow = Rect::new(cx - 5, cy + 4, 10, 3);
        dither_at(canvas, shadow, Dither::Half, BLACK, view.origin, area);
        2
    } else {
        0
    };
    let at = (cx - 8, cy - 8 - lift);
    match colors {
        None => Layers::new(FROG[index]).draw_keyed(canvas, at, look, BLACK, area),
        Some((shell, trim)) => {
            let layers = sprites::frog(index, shell, trim);
            Layers::new(&layers).draw_keyed(canvas, at, look, BLACK, area);
        }
    }
}

/// How the frog was lost, `age` steps on: knocked flat with sparks,
/// a splash in the canal, a fall through the lift row with a puff, or
/// wound down, grey and still.
fn draw_loss(game: &Game, canvas: &mut Canvas, view: View, cause: Cause, age: u32) {
    let area = view.area;
    let hopper = game.field.hopper;
    let x = hopper.x.clamp(6.0, FIELD_W - 6.0);
    let (cx, cy) = view.at(x, hopper.row as f32 * CELL + CELL / 2.0);
    match cause {
        Cause::Hit => {
            let spot = (
                (x).round() as i32,
                hopper.row * CELL as i32 + CELL as i32 / 2,
            );
            HIT_SPARKS.draw_offset(canvas, view.origin, spot, u64::from(age), area, game.motion);
            if age < 40 || blink_on(game.steps * 4) {
                let wreck = Layers::new(&WRECK);
                wreck.draw_keyed(canvas, (cx - 8, cy - 8), Look::PLAIN, BLACK, area);
            }
        }
        Cause::Sank | Cause::Swept => {
            if let Some(rows) = SPLASH.get((age / SPLASH_HOLD) as usize) {
                let at = (cx - 8, cy - 8);
                Sprite::new(rows).draw_keyed(canvas, at, &palette::SPLASH, BLACK, area);
            }
        }
        Cause::Missed => {
            if age < 12 {
                let fallen = Hopper {
                    x,
                    row: hopper.row,
                    facing: Dir::Down,
                };
                let view = View {
                    origin: (view.origin.0, view.origin.1 + age as i32 / 2),
                    ..view
                };
                draw_critter(canvas, view, fallen, true, None);
            } else if let Some(rows) = PUFF.get(((age - 12) / 6) as usize) {
                let at = (cx - 4, cy - 2);
                Sprite::new(rows).draw(canvas, at, &palette::STEAM, area);
            }
        }
        Cause::WoundDown => {
            let still = Hopper { x, ..hopper };
            let colors = (palette::STOPPED, palette::STOPPED_TRIM);
            draw_critter(canvas, view, still, false, Some(colors));
        }
    }
}

fn draw_message(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let area = layout.field_rect();
    match game.phase {
        Phase::Ready if game.demo() => {
            sandbox_ui::attract::overlay(canvas, area, game.steps, Prompt::start(game.input));
        }
        Phase::Ready => draw_title(game, canvas, area),
        Phase::Paused => draw_pause(game, canvas, layout),
        Phase::Over => {
            let ready = game.steps >= game.over_step + RESTART_STEPS;
            let over = Over {
                score: u64::from(game.field.score),
                best: u64::from(game.best),
                new_best: game.new_best,
                prompt: if ready {
                    Prompt::restart(game.input)
                } else {
                    ""
                },
                step: game.steps,
            };
            let (w, h) = over.size();
            let w = w.min(area.w - 8);
            let rect = Rect::new(area.x + (area.w - w) / 2, area.y + 130 - h / 2, w, h);
            game_over(canvas, rect, &over);
        }
        Phase::Playing => {
            let banner = game
                .banner
                .as_ref()
                .filter(|(_, until)| game.steps < *until);
            if let Some((text, until)) = banner {
                let age = game.steps + BANNER_STEPS - until;
                draw_banner(game, canvas, layout, text, age);
            }
        }
    }
}

/// A banner on a band opening across the half of the yard away from the
/// frog (never over it, or over how it was lost): bronze for a level,
/// red with stripes for a lost frog.
fn draw_banner(game: &Game, canvas: &mut Canvas, layout: &Layout, text: &str, age: u64) {
    let area = layout.field_rect();
    let row = if game.field.hopper.row <= hopper_core::PLATFORM_ROW {
        9
    } else {
        3
    };
    let y = layout.row_y(row) + 7;
    let (band, open) = banner::opening(area, y, 26, age, BANNER_GROW);
    let lost = !text.starts_with("LEVEL");
    let (colors, stripes) = if lost {
        (palette::PLATE_LOST, Some((BLACK, game.steps as i32 / 2)))
    } else {
        (palette::PLATE, None)
    };
    banner::plate(canvas, band, colors, stripes, area);
    if open {
        let middle = area.x + area.w / 2;
        outlined(canvas, text, (middle, band.y + 13), GOLD, BLACK, 2, area);
    }
}

/// The ready screen on a card over the yard: the logo, a tagline, how
/// to start, the best, and a legend of who is who.
fn draw_title(game: &Game, canvas: &mut Canvas, area: Rect) {
    let wheels = frame(game.steps, WHEEL_HOLD, 2);
    let hop = frame(game.steps, 24, 2);
    let legend = [
        Legend {
            art: Layers::new(FROG[hop]),
            text: "HOP TO THE NESTS",
        },
        Legend {
            art: Layers::new(&LIFT),
            text: "A FILL TURNS LIFTS",
        },
        Legend {
            art: Layers::new(CART[wheels]),
            text: "CARTS KNOCK YOU",
        },
        Legend {
            art: Layers::new(CRATE[frame(game.steps, BOB_HOLD, 2)]),
            text: "RIDE THE CRATES",
        },
    ];
    let title = Title {
        logo: "HOPPER",
        look: palette::LOGO,
        tagline: "CROSS THE STEAM YARD",
        prompt: Prompt::start(game.input),
        best: Some(u64::from(game.best)),
        legend: &legend,
        step: game.steps,
    };
    let inside = Rect::new(area.x + 6, area.y + 6, area.w - 12, area.h - 12);
    title_card(canvas, inside, &title);
}

/// The pause box: PAUSED, how to go on, the reduced-motion switch and
/// the way to end the game.
fn draw_pause(game: &Game, canvas: &mut Canvas, layout: &Layout) {
    let (rect, motion, end) = layout.pause_box();
    draw_box(canvas, rect, None);
    let middle = rect.x + rect.w / 2;
    centered(canvas, "PAUSED", (middle, rect.y + 20), GOLD, 2);
    let prompt = Prompt::pause(game.input);
    let scale = fit_scale(prompt, rect.w - 8);
    centered(canvas, prompt, (middle, rect.y + 46), WHITE, scale);
    let label = match game.input {
        InputKind::Keys => format!("R {}", game.motion.label()),
        _ => game.motion.label().to_string(),
    };
    draw_box(canvas, motion, None);
    centered(canvas, &label, center(motion), WHITE, 2);
    draw_button(canvas, &Button::new("end", "END GAME", end), WHITE);
}
