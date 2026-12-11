use super::*;
use crate::pixel::palette::{BLUE, GOLD, GUNMETAL, NAVY, NIGHT, RED, SKY, SPACE, WHITE};
use crate::pixel::registry::Budget;
use crate::pixel::sprite::{Layers, SpriteLayer};

const HULL: [Rgb; 3] = [NAVY, BLUE, SKY];
const LAMP: [Rgb; 3] = [RED, GOLD, WHITE];
const SHIP_A: [&str; 3] = [".a.", "abc", "a.a"];
const SHIP_B: [&str; 3] = [".a.", "acb", ".a."];
const DOT: [&str; 1] = ["c"];
const WIDE: [&str; 2] = ["abcabc", "cbacba"];
const SHIP: &[&[SpriteLayer]] = &[
    &[
        SpriteLayer::new(&SHIP_A, HULL, (0, 0)),
        SpriteLayer::new(&DOT, LAMP, (1, 1)),
    ],
    &[SpriteLayer::new(&SHIP_B, HULL, (0, 0))],
];

const GROUNDS: [Rgb; 3] = [SPACE, NIGHT, GUNMETAL];

fn fixture() -> Vec<Art<'static>> {
    vec![
        Art::new("ship", Budget::LARGE, SHIP),
        Art::plain("dot", &[&DOT], LAMP),
        Art::plain("wide", &[&WIDE, &WIDE, &WIDE], HULL),
    ]
}

/// Skyfire's `sheet` (`games/skyfire/src/game/tests/retro8.rs`) as it
/// is, over frames of layers and the grounds it computes: the reference
/// the kit's sheet must equal pixel for pixel.
fn skyfire_sheet(all: &[&[&[SpriteLayer]]], grounds: &[Rgb]) -> Canvas {
    fn layers<'a>(e: &[&'a [SpriteLayer<'a>]], f: usize) -> Layers<'a> {
        Layers::new(e[f % e.len().max(1)])
    }
    let size = |e: &[&[SpriteLayer]]| layers(e, 0).size();
    let row_h = |e: &[&[SpriteLayer]]| size(e).1 * 4 + 6;
    let width = all
        .iter()
        .map(|e| {
            let (w, _) = size(e);
            let n = e.len() as i32;
            n * (w + 2) + n * (4 * w + 4) + grounds.len() as i32 * (w + 4) + 8
        })
        .max()
        .unwrap_or(16)
        .max(16);
    let height = all.iter().map(|e| row_h(e)).sum::<i32>().max(16) + 4;
    let mut canvas = Canvas::new(width, height);
    canvas.fill(crate::pixel::palette::DIM);
    let mut y = 2;
    for e in all {
        let (w, h) = size(e);
        let area = Rect::new(0, 0, width, height);
        let mut x = 2;
        for f in 0..e.len() {
            layers(e, f).draw(&mut canvas, (x, y), Look::PLAIN, area);
            x += w + 2;
        }
        for f in 0..e.len() {
            layers(e, f).draw(&mut canvas, (x, y), Look::scaled(4), area);
            x += 4 * w + 4;
        }
        for &ground in grounds {
            canvas.fill_rect(Rect::new(x - 1, y - 1, w + 2, h + 2), ground);
            layers(e, 0).draw_keyed(&mut canvas, (x, y), Look::PLAIN, BLACK, area);
            x += w + 4;
        }
        y += row_h(e);
    }
    canvas
}

#[test]
fn the_sheet_is_skyfires_pixel_for_pixel() {
    let ship: &[&[SpriteLayer]] = SHIP;
    let dot: &[&[SpriteLayer]] = &[&[SpriteLayer::new(&DOT, LAMP, (0, 0))]];
    let wide_frame: &[SpriteLayer] = &[SpriteLayer::new(&WIDE, HULL, (0, 0))];
    let wide: &[&[SpriteLayer]] = &[wide_frame, wide_frame, wide_frame];
    for grounds in [&GROUNDS[..], &[], &GROUNDS[..1]] {
        let ours = sheet(&fixture(), grounds);
        let theirs = skyfire_sheet(&[ship, dot, wide], grounds);
        assert!(ours == theirs, "{} grounds", grounds.len());
    }
}

#[test]
fn a_sheets_size_is_the_arithmetic_of_its_entries() {
    let art = fixture();
    let canvas = sheet(&art, &GROUNDS);
    // ship: 2 frames 3 x 3; dot: 1 frame 1 x 1; wide: 3 frames 6 x 2.
    let g = GROUNDS.len() as i32;
    let ship = 2 * (3 + 2) + 2 * (4 * 3 + 4) + g * (3 + 4) + 8;
    let dot = (1 + 2) + (4 + 4) + g * (1 + 4) + 8;
    let wide = 3 * (6 + 2) + 3 * (4 * 6 + 4) + g * (6 + 4) + 8;
    assert_eq!(canvas.width(), ship.max(dot).max(wide));
    let rows = (3 * 4 + 6) + (4 + 6) + (2 * 4 + 6);
    assert_eq!(canvas.height(), rows + 4);
    assert_eq!(canvas.scale(), 1);
    // Nothing at all still makes a small, plain sheet.
    let empty = sheet(&[], &GROUNDS);
    assert_eq!(empty.size(), (16, 20));
    assert_eq!(empty.get(8, 8), Some(BACKING));
}

#[test]
fn every_entry_draws_on_the_sheet() {
    let art = fixture();
    let canvas = sheet(&art, &GROUNDS);
    let mut y = 2;
    for a in &art {
        let (w, h) = a.size();
        // Its 1x frames, then its 4x copies, each show its colours.
        let mut x = 2;
        for f in 0..a.frames.len() {
            let colours = a.layers(f).colors();
            let shown = (0..h)
                .flat_map(|dy| (0..w).map(move |dx| (dx, dy)))
                .filter_map(|(dx, dy)| canvas.get(x + dx, y + dy))
                .filter(|c| colours.contains(c))
                .count();
            assert!(shown > 0, "{} frame {f} at 1x", a.name);
            x += w + 2;
        }
        let zoomed = (0..ZOOM * h)
            .flat_map(|dy| (0..ZOOM * w).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| canvas.get(x + dx, y + dy) != Some(BACKING))
            .count();
        assert!(zoomed >= (ZOOM * ZOOM) as usize, "{} at 4x", a.name);
        x += a.frames.len() as i32 * (ZOOM * w + 4);
        // Each ground's swatch frames the keyed first frame.
        for &ground in &GROUNDS {
            assert_eq!(canvas.get(x - 1, y - 1), Some(ground), "{}", a.name);
            x += w + 4;
        }
        y += a.size().1 * ZOOM + 6;
    }
}

#[test]
fn a_strip_lays_out_cells_from_one_area() {
    let frames: Vec<Canvas> = (0..5)
        .map(|i| {
            let mut c = Canvas::new(20, 20);
            c.fill_rect(Rect::new(4 + i, 6, 1, 1), WHITE);
            c
        })
        .collect();
    let rect = Rect::new(4, 5, 8, 3);
    let out = strip(&frames, rect, 2);
    assert_eq!(out.size(), (16, 9));
    for (i, _) in frames.iter().enumerate() {
        let i = i as i32;
        let (ox, oy) = ((i % 2) * 8, (i / 2) * 3);
        assert_eq!(out.get(ox + i, oy + 1), Some(WHITE), "frame {i}");
        assert_eq!(out.get(ox + i, oy), Some(BLACK), "frame {i}");
    }
    // The empty sixth cell stays black.
    assert_eq!(out.get(8 + 1, 6 + 1), Some(BLACK));
    // A rect reaching off the frames leaves those pixels black, and
    // zero columns mean one.
    let edge = strip(&frames, Rect::new(16, 0, 8, 8), 0);
    assert_eq!(edge.size(), (8, 40));
    assert_eq!(edge.get(6, 2), Some(BLACK));
}

#[test]
fn a_strip_is_skyfires_boss_strip() {
    // Skyfire's loop (retro8_goals.rs `retro8_boss_strip`), on frames
    // of a stand-in field: same size, same pixels.
    let area = Rect::new(8, 16, 24, 30);
    let (cols, n) = (4, 7);
    let (cw, ch) = (area.w, 12);
    let frames: Vec<Canvas> = (0..n)
        .map(|i| {
            let mut c = Canvas::new(40, 60);
            c.fill_rect(
                Rect::new(area.x + i, area.y + i, 5, 3),
                LAMP[i as usize % 3],
            );
            c
        })
        .collect();
    let mut theirs = Canvas::new(cw * cols, ch * (n + cols - 1) / cols);
    for (frame, canvas) in (0..).zip(&frames) {
        let (ox, oy) = ((frame % cols) * cw, (frame / cols) * ch);
        for y in 0..ch {
            for x in 0..cw {
                if let Some(c) = canvas.get(area.x + x, area.y + y) {
                    theirs.set(ox + x, oy + y, c);
                }
            }
        }
    }
    let ours = strip(&frames, Rect::new(area.x, area.y, cw, ch), cols as usize);
    assert!(ours == theirs);
}
