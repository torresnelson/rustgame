//! Drawing Crates: the warehouse (tiled floor with wear, brick walls lit
//! from the top left and casting shadows), glowing goal pads, wooden
//! crates that light up on a pad, the worker facing his way and leaning
//! into a push, the HUD, the title card, the solved banner and the level
//! select. Sprites come from `sprites`, colours from `palette`, the
//! shared pieces from `sandbox_ui::pixel`; everything on the board is
//! clipped to the board area.

use super::*;
use crate::palette;
use crate::sprites::{
    BRICKS, CRATE, FLOOR, FLOOR_CRACKED, FLOOR_WORN, LOCK, PAD, SKIN_DOWN, SKIN_PUSH, SKIN_SIDE,
    SKIN_UP, STRIPE, STRIPE_AT, WORKER_DOWN, WORKER_PUSH, WORKER_SIDE, WORKER_UP,
};
use pixelfont::Rect;
use sandbox_ui::pixel::banner::{opening, plate};
use sandbox_ui::pixel::paint::clip;
use sandbox_ui::pixel::palette::{self as master, solid};
use sandbox_ui::pixel::{Dither, Look, Palette, Sprite, dither, fill, frame, hash, logo};
use sandbox_ui::widgets::{
    DIM, GOLD, GREY, RED, WHITE, center, centered, draw_box, draw_button, label,
};
use sandbox_ui::{BLACK, Canvas};

/// Milliseconds per animation tick (about one 60 Hz frame).
const TICK_MS: u64 = 16;
/// Cell sprites are drawn this many screen pixels per art pixel.
const ART: i32 = 2;
/// Floor tiles and brick courses repeat every this many pixels.
const FLOOR_TILE: i32 = 8 * ART;
const BRICK_W: i32 = 16 * ART;
/// Drop shadows fall this far right and down.
const SHADOW: i32 = 3;
/// Shadows cast by walls onto the floor are this deep.
const WALL_SHADOW: i32 = 6;
/// The goal pads glow brighter for this many ticks of every two.
const GLOW_TICKS: u64 = 30;
/// The solved banner opens over this many ticks.
const BANNER_TICKS: u64 = 8;
const BANNER_H: i32 = 100;

/// Draws a legend icon with its top-left at the given point.
type Icon<'a> = &'a dyn Fn(&mut Canvas, (i32, i32));

/// The worker's art for the way he faces and whether he just pushed:
/// body and skin sprites, the look (flipped for left) and a lean in
/// pixels towards his way.
pub struct WorkerArt {
    pub body: &'static [&'static str],
    pub skin: &'static [&'static str],
    pub look: Look,
    pub lean: (i32, i32),
}

pub fn worker_art(facing: Dir, pushing: bool) -> WorkerArt {
    let look = Look {
        flip_x: facing == Dir::Left,
        ..Look::scaled(ART)
    };
    let (dx, dy) = facing.delta();
    let lean = if pushing { (dx * 2, dy * 2) } else { (0, 0) };
    let (body, skin): (&'static [&'static str], &'static [&'static str]) = match (facing, pushing) {
        (Dir::Up, _) => (&WORKER_UP, &SKIN_UP),
        (Dir::Down, _) => (&WORKER_DOWN, &SKIN_DOWN),
        (_, false) => (&WORKER_SIDE, &SKIN_SIDE),
        (_, true) => (&WORKER_PUSH, &SKIN_PUSH),
    };
    WorkerArt {
        body,
        skin,
        look,
        lean,
    }
}

impl Game {
    /// Animation ticks of about 1/60 s, from the clock.
    fn ticks(&self) -> u64 {
        self.now_ms / TICK_MS
    }

    /// The goal pads' colours now: they pulse.
    fn glow(&self) -> Palette {
        if frame(self.ticks(), GLOW_TICKS, 2) == 1 {
            palette::PAD_GLOW
        } else {
            palette::PAD
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout) {
        canvas.fill(BLACK);
        match self.screen {
            Screen::Play => self.draw_play(canvas, layout),
            Screen::Levels { selected } => self.draw_levels(canvas, layout, selected),
        }
        if !self.sound_on {
            centered(canvas, "SOUND OFF", layout.sound_pos, RED, 1);
        }
    }

    fn draw_play(&self, canvas: &mut Canvas, layout: &Layout) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        let (x, y) = layout.title_pos;
        let scale = layout.title_scale;
        logo(
            canvas,
            "CRATES",
            (x, y - 7 * scale / 2),
            scale,
            &palette::LOGO,
            whole,
        );
        let best = match self.bests[self.index] {
            0 => "-".to_owned(),
            moves => moves.to_string(),
        };
        let stats = [
            ("LEVEL", format!("{}/{}", self.index + 1, self.levels.len())),
            ("MOVES", self.puzzle.moves.to_string()),
            ("BEST", best),
        ];
        for (rect, (name, value)) in layout.stat_boxes.iter().zip(stats) {
            draw_box(canvas, *rect, Some(name));
            let (x, y) = center(*rect);
            centered(canvas, &value, (x, y + 2), WHITE, 2);
        }
        let level = &self.puzzle.level;
        let name = format!("{}  PAR {}", level.name, level.par);
        centered(canvas, &name, layout.name_pos, DIM, layout.name_scale);
        for button in &layout.buttons {
            draw_button(canvas, button, WHITE);
        }
        for button in &layout.dpad {
            draw_pad(canvas, button);
        }
        for (i, line) in layout.help.iter().enumerate() {
            let (x, y) = layout.help_pos;
            label(canvas, line, (x, y + i as i32 * 12), DIM, 1);
        }
        self.draw_board(canvas, layout);
        if self.intro {
            self.draw_title(canvas, layout);
        } else if self.puzzle.solved() {
            self.draw_solved(canvas, layout);
        }
    }

    /// The level: floor and walls, wall shadows, pads, crates, worker.
    fn draw_board(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_area;
        let level = &self.puzzle.level;
        let (_, origin) = board_geometry(layout, level);
        let wall = |pos: Pos| level.tile(pos) == Tile::Wall;
        for pos in level.cells() {
            let rect = cell_rect(layout, level, pos);
            match level.tile(pos) {
                Tile::Outside => {}
                Tile::Wall => draw_wall(canvas, rect, origin, area, |dir| !wall(next(pos, dir))),
                Tile::Floor | Tile::Goal => draw_floor(canvas, rect, origin, area),
            }
        }
        // Walls above and to the left shade the floor (light from the top left).
        for pos in level.cells().filter(|&pos| level.open(pos)) {
            let rect = cell_rect(layout, level, pos);
            if wall(next(pos, Dir::Up)) {
                let band = Rect::new(rect.x, rect.y, rect.w, WALL_SHADOW);
                dither(canvas, band, Dither::Half, BLACK, area);
            }
            if wall(next(pos, Dir::Left)) {
                let band = Rect::new(rect.x, rect.y, WALL_SHADOW, rect.h);
                dither(canvas, band, Dither::Half, BLACK, area);
            }
        }
        let glow = self.glow();
        for pos in level.goals() {
            let mid = center(cell_rect(layout, level, pos));
            Sprite::new(&PAD).draw_centered(canvas, mid, &glow, Look::scaled(ART), area);
        }
        let crates = self.puzzle.crates();
        for &pos in &crates {
            let (x, y) = center(cell_rect(layout, level, pos));
            let at = (x - 8 * ART + SHADOW, y - 8 * ART + SHADOW);
            Sprite::new(&CRATE).draw_as(canvas, at, &solid(BLACK), Look::scaled(ART), area);
        }
        for &pos in &crates {
            let placed = level.tile(pos) == Tile::Goal;
            draw_crate(
                canvas,
                center(cell_rect(layout, level, pos)),
                placed,
                &glow,
                area,
            );
        }
        self.draw_worker(canvas, layout);
    }

    /// The worker on his cell, facing his last move, leaning into it if
    /// it was a push.
    fn draw_worker(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_area;
        let level = &self.puzzle.level;
        let last = self.puzzle.history.last();
        let facing = last.map_or(Dir::Down, |m| m.dir);
        let art = worker_art(facing, last.is_some_and(|m| m.pushed));
        let (x, y) = center(cell_rect(layout, level, self.puzzle.worker));
        let at = (x - 8 * ART + art.lean.0, y - 8 * ART + art.lean.1);
        let body = Sprite::new(art.body);
        let shadow = (at.0 + SHADOW - 1, at.1 + SHADOW - 1);
        body.draw_as(canvas, shadow, &solid(BLACK), art.look, area);
        body.draw_as(canvas, at, &palette::WORKER, art.look, area);
        Sprite::new(art.skin).draw_as(canvas, at, &palette::SKIN, art.look, area);
    }

    /// The title card over the board until the first key or tap: the
    /// logo, how to start, levels solved, and a legend.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_area;
        let panel = Rect::new(area.x + 4, area.y + 4, area.w - 8, area.h - 8);
        draw_box(canvas, panel, None);
        let middle = panel.x + panel.w / 2;
        logo(
            canvas,
            "CRATES",
            (middle, panel.y + 22),
            5,
            &palette::LOGO,
            area,
        );
        let tagline = "PUSH EVERY CRATE HOME";
        centered(canvas, tagline, (middle, panel.y + 76), master::SAND, 1);
        if (self.ticks() / 30) % 3 != 2 {
            let start = if self.web {
                "TAP TO START"
            } else {
                "PRESS ANY KEY"
            };
            centered(canvas, start, (middle, panel.y + 100), WHITE, 2);
        }
        let solved = self.bests.iter().filter(|&&best| best > 0).count();
        let note = format!("SOLVED {solved} OF {}", self.levels.len());
        centered(canvas, &note, (middle, panel.y + 124), DIM, 1);
        // A little scene: the worker pushing a crate towards a pad.
        let scene_y = panel.y + 176;
        let two = Look::scaled(ART);
        let pad = Sprite::new(&PAD);
        pad.draw_centered(canvas, (middle + 44, scene_y), &self.glow(), two, area);
        let crate_at = (middle - 2, scene_y);
        let shadow = (crate_at.0 - 16 + SHADOW, crate_at.1 - 16 + SHADOW);
        Sprite::new(&CRATE).draw_as(canvas, shadow, &solid(BLACK), two, area);
        draw_crate(canvas, crate_at, false, &self.glow(), area);
        let art = worker_art(Dir::Right, true);
        let at = (middle - 50 + art.lean.0, scene_y - 16);
        Sprite::new(art.body).draw_as(canvas, at, &palette::WORKER, art.look, area);
        Sprite::new(art.skin).draw_as(canvas, at, &palette::SKIN, art.look, area);
        let x = middle - 82;
        let mut y = panel.y + panel.h - 98;
        let one = Look::PLAIN;
        let legend: [(&str, Icon); 4] = [
            ("WALK: ARROWS OR SWIPE", &|c, at| {
                Sprite::new(&WORKER_DOWN).draw_as(c, at, &palette::WORKER, one, area);
                Sprite::new(&SKIN_DOWN).draw_as(c, at, &palette::SKIN, one, area);
            }),
            ("PUSH CRATES, NEVER PULL", &|c, (x, y)| {
                draw_crate_small(c, (x, y), false, area);
            }),
            ("ONTO EVERY GLOWING PAD", &|c, at| {
                Sprite::new(&PAD).draw_as(c, at, &palette::PAD_GLOW, one, area);
            }),
            ("U: UNDO   R: RESTART", &|c, (x, y)| {
                draw_crate_small(c, (x, y), true, area);
            }),
        ];
        for (text, icon) in legend {
            icon(canvas, (x, y));
            label(canvas, text, (x + 24, y + 5), WHITE, 1);
            y += 22;
        }
    }

    /// The solved banner: a teal plate opening across the board, then
    /// the moves, the record and what comes next.
    fn draw_solved(&self, canvas: &mut Canvas, layout: &Layout) {
        let area = layout.board_area;
        let age = self.now_ms.saturating_sub(self.solved_ms) / TICK_MS;
        let top = area.y + area.h / 2 - BANNER_H / 2;
        let (band, open) = opening(area, top, BANNER_H, age, BANNER_TICKS);
        plate(canvas, band, palette::PAD, None, area);
        if !open {
            return;
        }
        let (x, y) = center(band);
        let last = self.index + 1 == self.levels.len();
        let heading = if last { "ALL LEVELS DONE!" } else { "SOLVED!" };
        let head = centered(canvas, heading, (x, y - 28), GOLD, 2);
        for side in [head.x - 24, head.x + head.w + 8] {
            draw_crate_small(canvas, (side, y - 36), true, area);
        }
        let moves = format!("{} MOVES", self.puzzle.moves);
        centered(canvas, &moves, (x, y - 4), WHITE, 2);
        let (note, color) = if self.new_best {
            ("NEW BEST!".to_owned(), master::LIME)
        } else {
            (format!("BEST {}", self.bests[self.index]), master::ICE)
        };
        centered(canvas, &note, (x, y + 16), color, 1);
        let hint = match (self.web, last) {
            (true, false) => "TAP FOR THE NEXT LEVEL",
            (false, false) => "N OR ENTER: NEXT LEVEL",
            (true, true) => "TAP FOR THE LEVELS",
            (false, true) => "ENTER: LEVELS",
        };
        centered(canvas, hint, (x, y + 34), WHITE, 1);
    }

    fn draw_levels(&self, canvas: &mut Canvas, layout: &Layout, selected: usize) {
        let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
        // The warehouse floor, dimmed, behind the boxes.
        let dark = [BLACK, master::SPACE, master::DUSK];
        for ty in 0..(whole.h + FLOOR_TILE - 1) / FLOOR_TILE {
            for tx in 0..(whole.w + FLOOR_TILE - 1) / FLOOR_TILE {
                let at = (tx * FLOOR_TILE, ty * FLOOR_TILE);
                Sprite::new(&FLOOR).draw_as(canvas, at, &dark, Look::scaled(ART), whole);
            }
        }
        let middle = layout.size.0 / 2;
        let top = layout.levels_title_y - 10;
        logo(canvas, "CRATES", (middle, top), 3, &palette::LOGO, whole);
        let count = self.levels.len();
        for (i, level) in self.levels.iter().enumerate() {
            let rect = level_rect(layout, count, i);
            draw_box(canvas, rect, None);
            let (x, y) = center(rect);
            let open = self.unlocked(i);
            let solved = self.bests[i] > 0;
            let color = match (i == selected, open, solved) {
                (true, _, _) => GOLD,
                (_, false, _) => GREY,
                (_, _, true) => master::LEAF,
                _ => WHITE,
            };
            centered(canvas, &(i + 1).to_string(), (x, y - 8), color, 2);
            let detail = match (open, self.bests[i]) {
                (false, _) => "LOCKED".to_owned(),
                (true, 0) => format!("PAR {}", level.par),
                (true, best) => format!("BEST {best}"),
            };
            centered(canvas, &detail, (x, y + 12), DIM, 1);
            let corner = (rect.x + rect.w - 22, rect.y + 6);
            if !open {
                let lock = Sprite::new(&LOCK);
                lock.draw(canvas, (corner.0 + 5, corner.1 + 2), &palette::LOCK, rect);
            } else if solved {
                draw_crate_small(canvas, corner, true, rect);
            }
            if i == self.index {
                canvas.outline(
                    Rect::new(rect.x + 4, rect.y + 4, rect.w - 8, rect.h - 8),
                    GOLD,
                    1,
                );
            }
        }
        let hint = if self.web {
            "TAP A LEVEL TO PLAY"
        } else {
            "ARROWS + ENTER OR CLICK"
        };
        centered(canvas, hint, (middle, layout.levels_hint_y), DIM, 2);
    }
}

/// A floor cell: tiles anchored to the board's top-left so they run on
/// across cells, a few scuffed or cracked (the same ones every frame).
fn draw_floor(canvas: &mut Canvas, rect: Rect, origin: (i32, i32), area: Rect) {
    let Some(clip_to) = clip(rect, area) else {
        return;
    };
    let look = Look::scaled(ART);
    for (tx, ty, at) in tiles(rect, origin, FLOOR_TILE, FLOOR_TILE) {
        let art: &[&str] = match hash(i64::from(tx), i64::from(ty), 7) {
            h if h < 0.08 => &FLOOR_CRACKED,
            h if h < 0.22 => &FLOOR_WORN,
            _ => &FLOOR,
        };
        Sprite::new(art).draw_as(canvas, at, &palette::FLOOR, look, clip_to);
    }
}

/// A wall cell: courses of bricks anchored to the board, then a lit top
/// and left edge and a dark bottom and right edge where `open(dir)`
/// says the wall ends that way.
fn draw_wall(
    canvas: &mut Canvas,
    rect: Rect,
    origin: (i32, i32),
    area: Rect,
    open: impl Fn(Dir) -> bool,
) {
    let Some(clip_to) = clip(rect, area) else {
        return;
    };
    let look = Look::scaled(ART);
    for (_, _, at) in tiles(rect, origin, BRICK_W, FLOOR_TILE) {
        Sprite::new(&BRICKS).draw_as(canvas, at, &palette::WALL, look, clip_to);
    }
    let [dark, _, light] = palette::WALL;
    let edge = 2;
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    if open(Dir::Up) {
        fill(canvas, Rect::new(x, y, w, edge), clip_to, light);
    }
    if open(Dir::Left) {
        fill(canvas, Rect::new(x, y, edge, h), clip_to, light);
    }
    if open(Dir::Down) {
        fill(canvas, Rect::new(x, y + h - edge, w, edge), clip_to, dark);
    }
    if open(Dir::Right) {
        fill(canvas, Rect::new(x + w - edge, y, edge, h), clip_to, dark);
    }
}

/// The tiles `w` x `h` anchored at `origin` that cover `rect`: their
/// column, row and top-left.
fn tiles(
    rect: Rect,
    origin: (i32, i32),
    w: i32,
    h: i32,
) -> impl Iterator<Item = (i32, i32, (i32, i32))> {
    let first = (
        (rect.x - origin.0).div_euclid(w),
        (rect.y - origin.1).div_euclid(h),
    );
    let last = (
        (rect.x + rect.w - 1 - origin.0).div_euclid(w),
        (rect.y + rect.h - 1 - origin.1).div_euclid(h),
    );
    (first.1..=last.1).flat_map(move |ty| {
        (first.0..=last.0).map(move |tx| (tx, ty, (origin.0 + tx * w, origin.1 + ty * h)))
    })
}

/// A crate centred on `mid`, lit with a glowing stripe when `placed`.
fn draw_crate(canvas: &mut Canvas, mid: (i32, i32), placed: bool, glow: &Palette, area: Rect) {
    let look = Look::scaled(ART);
    let at = (mid.0 - 8 * ART, mid.1 - 8 * ART);
    let wood = if placed {
        palette::WOOD_LIT
    } else {
        palette::WOOD
    };
    Sprite::new(&CRATE).draw_as(canvas, at, &wood, look, area);
    if placed {
        let (sx, sy) = STRIPE_AT;
        let stripe_at = (at.0 + sx * ART, at.1 + sy * ART);
        Sprite::new(&STRIPE).draw_as(canvas, stripe_at, glow, look, area);
    }
}

/// A crate at one pixel per art pixel (16 x 16) with its top-left at
/// `at`, for the legend, the banner and the level select.
fn draw_crate_small(canvas: &mut Canvas, at: (i32, i32), placed: bool, area: Rect) {
    let wood = if placed {
        palette::WOOD_LIT
    } else {
        palette::WOOD
    };
    Sprite::new(&CRATE).draw(canvas, at, &wood, area);
    if placed {
        let (sx, sy) = STRIPE_AT;
        Sprite::new(&STRIPE).draw(canvas, (at.0 + sx, at.1 + sy), &palette::PAD_GLOW, area);
    }
}

/// A d-pad button: a box with a pixel arrow pointing its way.
fn draw_pad(canvas: &mut Canvas, button: &Button) {
    draw_box(canvas, button.rect, None);
    let Some(dir) = dir_for(button.action) else {
        return;
    };
    let (cx, cy) = center(button.rect);
    let (dx, dy) = dir.delta();
    // Rows of a triangle, from its tip 4 px out from the centre back to a
    // base 15 px wide.
    for half in 0..8 {
        let along = 4 - half;
        let (x, y) = (cx + dx * along, cy + dy * along);
        let rect = if dx == 0 {
            Rect::new(x - half, y, 2 * half + 1, 1)
        } else {
            Rect::new(x, y - half, 1, 2 * half + 1)
        };
        canvas.fill_rect(rect, WHITE);
    }
}

/// Every sprite's frames by name, for tests.
#[cfg(test)]
pub fn all_sprites() -> Vec<(&'static str, Vec<&'static [&'static str]>)> {
    use crate::sprites::*;
    vec![
        (
            "FLOOR",
            vec![&FLOOR[..], &FLOOR_WORN[..], &FLOOR_CRACKED[..]],
        ),
        ("BRICKS", vec![&BRICKS[..]]),
        ("CRATE", vec![&CRATE[..]]),
        ("STRIPE", vec![&STRIPE[..]]),
        ("PAD", vec![&PAD[..]]),
        (
            "WORKER",
            vec![
                &WORKER_DOWN[..],
                &SKIN_DOWN[..],
                &WORKER_UP[..],
                &SKIN_UP[..],
                &WORKER_SIDE[..],
                &SKIN_SIDE[..],
                &WORKER_PUSH[..],
                &SKIN_PUSH[..],
            ],
        ),
        ("LOCK", vec![&LOCK[..]]),
    ]
}
