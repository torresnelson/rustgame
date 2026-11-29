//! Drawing the sand simulator: a framed sandbox with a dark back wall,
//! each material with its own texture (speckled sand in three tones,
//! water with moving ripples and a lit, glinting surface, stone blocks
//! with lit edges and cracks), a tool palette with icons, the title and
//! the pause box. Cells are drawn as runs of one colour per row, then a
//! few details per surface or stone cell, so a full world stays cheap.

use pixelfont::{GLYPH_HEIGHT, Rect};
use sand::{Material, World};
use sandbox_ui::pixel::paint::{Dither, hash};
use sandbox_ui::pixel::palette::{BLACK, GOLD, WHITE};
use sandbox_ui::pixel::{Look, Sprite, logo, outlined};
use sandbox_ui::widgets::{DIM, centered, draw_box, label};

use super::*;
use crate::palette::{self, Palette};
use crate::sprites::{BLOCKS, DROP, ERASER, PILE};

/// The back wall's faint seams, every this many rows of cells.
const SEAM_ROWS: i32 = 8;
/// How often the water's ripples move one cell, in milliseconds.
const RIPPLE_MS: u64 = 220;
/// How often the surface glints change, in milliseconds.
const GLINT_MS: u64 = 160;
/// Share of surface cells glinting at a time.
const GLINTS: f32 = 0.12;
/// One stone cell in this many has a crack.
const CRACK_EVERY: i32 = 4;

/// A tool's icon and its colours.
fn icon(tool: Material) -> (&'static [&'static str], Palette) {
    match tool {
        Material::Sand => (&PILE, palette::SAND),
        Material::Water => (&DROP, palette::DROP),
        Material::Stone => (&BLOCKS, palette::STONE),
        Material::Empty => (&ERASER, palette::ERASER),
    }
}

/// What the textures need to know besides the world.
struct Look2 {
    /// Water ripples' sideways shift, in cells.
    ripple: i32,
    /// Picks which surface cells glint.
    glint: u64,
}

const EMPTY: u8 = Material::Empty as u8;
const STONE: u8 = Material::Stone as u8;
const SAND: u8 = Material::Sand as u8;
const WATER: u8 = Material::Water as u8;

/// Horizontal runs of one colour along a row of cells: each run is one
/// fill, `top` pixels down the row and `height` tall.
struct Runs {
    y: i32,
    top: i32,
    height: i32,
    run: Option<(i32, Rgb)>,
}

impl Runs {
    fn new(y: i32, top: i32, height: i32) -> Self {
        Self {
            y,
            top,
            height,
            run: None,
        }
    }

    /// Cell `x` gets `color` (none: nothing drawn there).
    fn push(&mut self, canvas: &mut Canvas, x: i32, color: Option<Rgb>) {
        match (self.run, color) {
            (Some((_, c)), Some(color)) if c == color => {}
            _ => {
                self.flush(canvas, x);
                self.run = color.map(|c| (x, c));
            }
        }
    }

    /// Draw the open run, which ends before cell `x`.
    fn flush(&mut self, canvas: &mut Canvas, x: i32) {
        if let Some((start, color)) = self.run.take() {
            let rect = Rect::new(
                start * CELL_SIZE,
                self.y * CELL_SIZE + self.top,
                (x - start) * CELL_SIZE,
                self.height,
            );
            canvas.fill_rect(rect, color);
        }
    }
}

/// Every cell row by row in runs of one colour (empty ones show the
/// back wall, with a faint seam every few rows), then the
/// one-pixel lines over them (lit stone tops and water surfaces with
/// glints, stone bottoms in shadow) also in runs, then the few
/// per-cell details: stone side edges and cracks.
fn draw_cells(canvas: &mut Canvas, world: &World, look: &Look2) {
    let (w, h) = (world.width, world.height);
    let m = &world.material;
    let at = |x: i32, y: i32| -> u8 {
        if (0..w).contains(&x) && (0..h).contains(&y) {
            m[(y * w + x) as usize]
        } else {
            STONE
        }
    };
    let [sand_dark, sand, sand_light] = palette::SAND;
    let [deep, ripple, surface] = palette::WATER;
    let [shadow, rock, lit] = palette::STONE;
    let [wall, wall_seam, _] = palette::BACK;
    let s = CELL_SIZE;
    for y in 0..h {
        let mut body = Runs::new(y, 0, s);
        let mut tops = Runs::new(y, 0, 1);
        let mut bottoms = Runs::new(y, s - 1, 1);
        for x in 0..w {
            let i = (y * w + x) as usize;
            let above = if y > 0 { m[i - w as usize] } else { STONE };
            let (color, top, bottom) = match m[i] {
                SAND => {
                    let color = match world.shade[i] {
                        0 => sand_dark,
                        6.. => sand_light,
                        _ => sand,
                    };
                    (Some(color), None, None)
                }
                WATER if above == EMPTY => {
                    let glints = hash(x as i64, look.glint as i64, 7) < GLINTS;
                    let line = if glints { palette::GLINT } else { surface };
                    (Some(ripple), Some(line), None)
                }
                WATER if Dither::Quarter.covers(x + look.ripple, y) => (Some(ripple), None, None),
                WATER => (Some(deep), None, None),
                STONE => {
                    let top = (above != STONE).then_some(lit);
                    let bottom = (at(x, y + 1) != STONE).then_some(shadow);
                    (Some(rock), top, bottom)
                }
                _ => {
                    let seam = (y > 0 && y % SEAM_ROWS == 0).then_some(wall_seam);
                    (Some(wall), seam, None)
                }
            };
            body.push(canvas, x, color);
            tops.push(canvas, x, top);
            bottoms.push(canvas, x, bottom);
        }
        // The body first, so the lines go over it.
        body.flush(canvas, w);
        tops.flush(canvas, w);
        bottoms.flush(canvas, w);
        for x in 0..w {
            if m[(y * w + x) as usize] != STONE {
                continue;
            }
            let (px, py) = (x * s, y * s);
            if at(x - 1, y) != STONE {
                canvas.fill_rect(Rect::new(px, py, 1, s), lit);
            }
            if at(x + 1, y) != STONE {
                canvas.fill_rect(Rect::new(px + s - 1, py, 1, s), shadow);
            }
            if (x * 7 + y * 13).rem_euclid(CRACK_EVERY) == 0 {
                canvas.fill_rect(Rect::new(px + 1, py + 2, 2, 1), shadow);
            }
        }
    }
}

/// Speckled sand dunes along the bottom of the title, in cells.
fn draw_dunes(canvas: &mut Canvas, layout: &Layout) {
    let (width, height) = layout.size;
    let [dark, mid, light] = palette::SAND;
    let s = CELL_SIZE;
    for column in 0..width / s {
        let x = (column * s) as f32;
        let rise = 14.0 + 7.0 * (x / 53.0).sin() + 4.0 * (x / 19.0).sin();
        let top = height - rise as i32 * s / 2;
        let mut y = top - top.rem_euclid(s);
        while y < height {
            let tone = hash(i64::from(column), i64::from(y), 3);
            let color = match tone {
                t if y == top - top.rem_euclid(s) => {
                    if t < 0.5 {
                        light
                    } else {
                        mid
                    }
                }
                t if t < 0.15 => dark,
                t if t > 0.9 => light,
                _ => mid,
            };
            canvas.fill_rect(Rect::new(column * s, y, s, s), color);
            y += s;
        }
    }
}

/// The metal frame round the world, two pixels over its edge cells,
/// lit at the top left.
fn draw_frame(canvas: &mut Canvas, layout: &Layout) {
    let (w, h) = layout.world_size;
    let [dark, mid, light] = palette::FRAME;
    canvas.fill_rect(Rect::new(0, 0, w, 2), mid);
    canvas.fill_rect(Rect::new(0, 0, 2, h), mid);
    canvas.fill_rect(Rect::new(w - 2, 0, 2, h), mid);
    canvas.fill_rect(Rect::new(0, 0, w, 1), light);
    canvas.fill_rect(Rect::new(0, 0, 1, h), light);
    canvas.fill_rect(Rect::new(w - 1, 0, 1, h), dark);
    // The lip between the world and the tool palette.
    canvas.fill_rect(Rect::new(0, h, w, 3), mid);
    canvas.fill_rect(Rect::new(0, h, w, 1), light);
    canvas.fill_rect(Rect::new(0, h + 3, w, 1), dark);
}

/// Text with its top-left at `pos`, outlined in black.
fn outlined_left(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) {
    let (w, h) = pixelfont::text_size(text, scale);
    let area = Rect::new(0, 0, canvas.width(), canvas.height());
    outlined(
        canvas,
        text,
        (pos.0 + w / 2, pos.1 + h / 2),
        color,
        BLACK,
        scale,
        area,
    );
}

impl Game {
    pub fn draw(&self, canvas: &mut Canvas, layout: &Layout, now_ms: u64, fps: f32) {
        match &self.screen {
            Screen::Title => self.draw_title(canvas, layout, now_ms),
            Screen::Sandbox(sandbox) => self.draw_sandbox(canvas, layout, sandbox, now_ms, fps),
        }
    }

    /// The logo, a tagline, a blinking prompt, a legend of the tools and
    /// the credit.
    fn draw_title(&self, canvas: &mut Canvas, layout: &Layout, now_ms: u64) {
        let (width, height) = layout.size;
        let area = Rect::new(0, 0, width, height);
        let (cx, middle) = (width / 2, height / 2);
        canvas.fill(BLACK);
        logo(
            canvas,
            "SAND",
            (cx, middle - 150 - 5 * GLYPH_HEIGHT),
            10,
            &palette::LOGO,
            area,
        );
        logo(
            canvas,
            "SIMULATOR",
            (cx, middle - 60 - 3 * GLYPH_HEIGHT),
            6,
            &palette::LOGO,
            area,
        );
        centered(
            canvas,
            "POUR IT, BUILD IT, WATCH IT FLOW",
            (cx, middle),
            palette::TAGLINE,
            2,
        );
        if (now_ms / 400) % 3 != 2 {
            let prompt = if self.web {
                "TAP TO START"
            } else {
                "PRESS ANY KEY"
            };
            centered(canvas, prompt, (cx, middle + 50), WHITE, 3);
        }
        let lines = [
            (Material::Sand, "SAND PILES UP"),
            (Material::Water, "WATER FLOWS AND LEVELS"),
            (Material::Stone, "STONE STAYS PUT"),
            (Material::Empty, "ERASE CLEARS"),
        ];
        let left = cx - 120;
        for (k, (tool, text)) in lines.into_iter().enumerate() {
            let y = middle + 86 + k as i32 * 24;
            let (rows, colors) = icon(tool);
            Sprite::new(rows).draw_as(canvas, (left, y), &colors, Look::scaled(2), area);
            label(canvas, text, (left + 28, y + 2), WHITE, 2);
        }
        draw_dunes(canvas, layout);
        centered(
            canvas,
            "TITOREBOOT INC",
            (cx, middle + 200),
            palette::CREDIT,
            2,
        );
    }

    fn draw_sandbox(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        sandbox: &Sandbox,
        now_ms: u64,
        fps: f32,
    ) {
        let world = &sandbox.world;
        let look = Look2 {
            ripple: (now_ms / RIPPLE_MS) as i32,
            glint: now_ms / GLINT_MS,
        };
        draw_cells(canvas, world, &look);
        draw_frame(canvas, layout);

        let status = status_text(sandbox.tool, sandbox.brush, fps, sandbox.paused);
        outlined_left(canvas, &status, (8, 8), WHITE, layout.status_scale);
        if !self.web {
            let y = 14 + GLYPH_HEIGHT * layout.status_scale;
            // Long and drawn every frame: a drop shadow is half the fills
            // of an outline.
            canvas.text(HELP, (8, y), DIM, 1, Some(BLACK), false);
        }
        if sandbox.paused {
            self.draw_paused(canvas, layout);
        }
        self.draw_toolbar(canvas, layout, sandbox);
    }

    /// A box at the top middle of the sandbox while the physics waits.
    fn draw_paused(&self, canvas: &mut Canvas, layout: &Layout) {
        let (w, _) = layout.world_size;
        let s = layout.status_scale;
        let rect = Rect::new(w / 2 - 70 * s, 30 + 10 * s, 140 * s, 24 * s);
        draw_box(canvas, rect, None);
        let (cx, cy) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
        centered(canvas, "PAUSED", (cx, cy - 4 * s), GOLD, s + 1);
        let hint = if self.web {
            "TAP PLAY TO GO ON"
        } else {
            "SPACE TO GO ON"
        };
        centered(canvas, hint, (cx, cy + 7 * s), DIM, s - 1);
    }

    /// The tool palette: a boxed button each, tools with their icon,
    /// the chosen tool and PLAY (while paused) framed in gold.
    fn draw_toolbar(&self, canvas: &mut Canvas, layout: &Layout, sandbox: &Sandbox) {
        let (width, height) = layout.size;
        let world_height = layout.world_size.1;
        let bar = Rect::new(0, world_height + 4, width, height - world_height - 4);
        canvas.fill_rect(bar, BLACK);
        let area = Rect::new(0, 0, width, height);
        let s = layout.label_scale;
        for button in &layout.toolbar {
            let tool = tool_for(button.action);
            let active = tool == Some(sandbox.tool) || (button.action == "pause" && sandbox.paused);
            let text = if sandbox.paused && button.action == "pause" {
                "PLAY"
            } else {
                button.label
            };
            let r = button.rect;
            draw_box(canvas, r, None);
            if active {
                canvas.outline(r, GOLD, 2);
            }
            let color = if active { GOLD } else { WHITE };
            let cx = r.x + r.w / 2;
            match tool {
                Some(tool) => {
                    let (rows, colors) = icon(tool);
                    let scale = 2 * (s - 1);
                    let size = 8 * scale;
                    let gap = (r.h - size - GLYPH_HEIGHT * s) / 3;
                    let at = (cx - size / 2, r.y + gap);
                    Sprite::new(rows).draw_as(canvas, at, &colors, Look::scaled(scale), area);
                    let y = r.y + r.h - gap - GLYPH_HEIGHT * s / 2;
                    centered(canvas, text, (cx, y), color, s);
                }
                None => {
                    centered(canvas, text, (cx, r.y + r.h / 2), color, s);
                }
            }
        }
    }
}
