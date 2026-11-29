//! The 8-bit drawing of the game: bevelled blocks in each piece's own
//! three colours, the well's stone frame, the quilted backdrop, NES-style
//! boxes and the title logo, on any [`Paint`] surface. Colours come from
//! the master palette (`sandbox_ui::pixel::palette`) through
//! [`crate::palette`].

use pixelfont::Rect;
use sandbox_ui::pixel::palette as master;
use sandbox_ui::pixel::{Sprite, fill, logo};
use sandbox_ui::{Canvas, Rgb};

use crate::palette::{self, Palette};
use crate::sprites;

pub const BLACK: Rgb = master::BLACK;
pub const WHITE: Rgb = master::WHITE;
pub const GREY: Rgb = master::GREY;
pub const DIM: Rgb = master::DIM;
pub const BOARD_BG: Rgb = palette::WELL[1];
pub const GRID_DOT: Rgb = palette::WELL[2];
pub const BOX_BLUE: Rgb = master::BLUE;
pub const GOLD: Rgb = master::GOLD;
pub const SILVER: Rgb = master::SILVER;
pub const BRONZE: Rgb = master::COPPER;
pub const RANK_COLORS: [Rgb; 3] = [GOLD, SILVER, BRONZE];
/// The well's stone frame is this thick.
pub const FRAME: i32 = 5;

/// Something to draw on: the canvas, or a view of it shifted down (the
/// centred menu area in portrait).
pub trait Paint {
    fn fill_rect(&mut self, rect: Rect, color: Rgb);
    fn outline(&mut self, rect: Rect, color: Rgb, width: i32);
    fn text(
        &mut self,
        text: &str,
        pos: (i32, i32),
        color: Rgb,
        scale: i32,
        shadow: Option<Rgb>,
        center: bool,
    ) -> Rect;
}

impl Paint for Canvas {
    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        Canvas::fill_rect(self, rect, color);
    }

    fn outline(&mut self, rect: Rect, color: Rgb, width: i32) {
        Canvas::outline(self, rect, color, width);
    }

    fn text(
        &mut self,
        text: &str,
        pos: (i32, i32),
        color: Rgb,
        scale: i32,
        shadow: Option<Rgb>,
        center: bool,
    ) -> Rect {
        Canvas::text(self, text, pos, color, scale, shadow, center)
    }
}

/// The canvas seen `dy` pixels lower: drawing at (x, y) lands at (x, y + dy).
pub struct View<'a> {
    pub canvas: &'a mut Canvas,
    pub dy: i32,
}

impl Paint for View<'_> {
    fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        self.canvas
            .fill_rect(Rect::new(rect.x, rect.y + self.dy, rect.w, rect.h), color);
    }

    fn outline(&mut self, rect: Rect, color: Rgb, width: i32) {
        self.canvas.outline(
            Rect::new(rect.x, rect.y + self.dy, rect.w, rect.h),
            color,
            width,
        );
    }

    fn text(
        &mut self,
        text: &str,
        pos: (i32, i32),
        color: Rgb,
        scale: i32,
        shadow: Option<Rgb>,
        center: bool,
    ) -> Rect {
        let area = self
            .canvas
            .text(text, (pos.0, pos.1 + self.dy), color, scale, shadow, center);
        Rect::new(area.x, area.y - self.dy, area.w, area.h)
    }
}

/// A bevelled block in `colors`: lit top and left, shaded bottom and
/// right, a sunken square in the middle on bigger blocks and a white
/// glint in the top-left corner.
pub fn block(surface: &mut impl Paint, colors: &Palette, x: i32, y: i32, size: i32) {
    let [dark, mid, light] = *colors;
    let k = (size / 7).max(1);
    surface.fill_rect(Rect::new(x, y, size, size), mid);
    surface.fill_rect(Rect::new(x, y, size, k), light);
    surface.fill_rect(Rect::new(x, y, k, size), light);
    surface.fill_rect(Rect::new(x, y + size - k, size, k), dark);
    surface.fill_rect(Rect::new(x + size - k, y + k, k, size - k), dark);
    if size >= 12 {
        // A sunken square: shaded top and left, lit bottom and right.
        let inset = size / 4 + 1;
        let w = size - 2 * inset;
        let (ix, iy) = (x + inset, y + inset);
        surface.fill_rect(Rect::new(ix, iy, w, 1), dark);
        surface.fill_rect(Rect::new(ix, iy, 1, w), dark);
        surface.fill_rect(Rect::new(ix + 1, iy + w - 1, w - 1, 1), light);
        surface.fill_rect(Rect::new(ix + w - 1, iy + 1, 1, w - 1), light);
    }
    if size >= 8 {
        surface.fill_rect(Rect::new(x + k, y + k, k, k), WHITE);
    }
}

/// A block of the piece whose rules colour is `color` (see
/// [`palette::piece`]).
pub fn draw_tile(surface: &mut impl Paint, color: Rgb, x: i32, y: i32, size: i32) {
    block(surface, &palette::piece(color), x, y, size);
}

/// The quilted backdrop, tiled over `area` from its top-left.
pub fn backdrop(canvas: &mut Canvas, area: Rect) {
    let art = Sprite::new(&sprites::BACKDROP);
    let (w, h) = art.size();
    for y in (area.y..area.y + area.h).step_by(h as usize) {
        for x in (area.x..area.x + area.w).step_by(w as usize) {
            art.draw(canvas, (x, y), &palette::BACKDROP, area);
        }
    }
}

/// The stone frame, [`FRAME`] pixels thick, round the well `board`:
/// bricks laid along each side with mortar between, lit on top.
pub fn brick_frame(canvas: &mut Canvas, board: Rect) {
    let [mortar, stone, lit] = palette::BRICK;
    let outer = Rect::new(
        board.x - FRAME,
        board.y - FRAME,
        board.w + 2 * FRAME,
        board.h + 2 * FRAME,
    );
    fill(canvas, outer, outer, mortar);
    let long = 2 * FRAME;
    // Top and bottom: bricks lying down.
    for y in [outer.y, board.y + board.h] {
        let offset = if y == outer.y { 0 } else { FRAME };
        let mut x = outer.x - offset;
        while x < outer.x + outer.w {
            fill(canvas, Rect::new(x, y, long - 1, FRAME - 1), outer, stone);
            fill(canvas, Rect::new(x, y, long - 1, 1), outer, lit);
            x += long;
        }
    }
    // Sides: bricks standing up.
    for x in [outer.x, board.x + board.w] {
        let mut y = board.y;
        while y < board.y + board.h {
            fill(
                canvas,
                Rect::new(x, y, FRAME - 1, long - 1),
                board_sides(board),
                stone,
            );
            fill(
                canvas,
                Rect::new(x, y, FRAME - 1, 1),
                board_sides(board),
                lit,
            );
            y += long;
        }
    }
}

/// The band the side bricks may fill: the frame's height minus its top
/// and bottom.
fn board_sides(board: Rect) -> Rect {
    Rect::new(board.x - FRAME, board.y, board.w + 2 * FRAME, board.h)
}

/// The title logo centred on `cx` with its letters' middle at `cy`.
pub fn draw_title(canvas: &mut Canvas, (cx, cy): (i32, i32), scale: i32) {
    let area = Rect::new(0, 0, canvas.width(), canvas.height());
    let top = cy - pixelfont::GLYPH_HEIGHT * scale / 2;
    logo(canvas, "TETRIS", (cx, top), scale, &palette::LOGO, area);
}

pub fn center(rect: Rect) -> (i32, i32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

/// NES-style dialog box: black fill, white outer line, blue inner line, and
/// an optional title cut into the top edge.
pub fn draw_box(surface: &mut impl Paint, rect: Rect, title: Option<&str>) {
    surface.fill_rect(rect, BLACK);
    surface.outline(rect, WHITE, 1);
    surface.outline(
        Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4),
        BOX_BLUE,
        1,
    );
    if let Some(title) = title {
        let (width, height) = pixelfont::text_size(title, 1);
        surface.fill_rect(Rect::new(rect.x + 5, rect.y - 3, width + 4, height), BLACK);
        surface.text(title, (rect.x + 7, rect.y - 3), WHITE, 1, None, false);
    }
}

/// A boxed button; big buttons get bigger labels.
pub fn draw_button(surface: &mut impl Paint, rect: Rect, label: &str, color: Rgb) {
    draw_box(surface, rect, None);
    let scale = if rect.h >= 60 { 3 } else { 2 };
    surface.text(label, center(rect), color, scale, None, true);
}
