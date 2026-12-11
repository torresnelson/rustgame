//! The 8-bit look shared by the newer games (snake, minesweeper, 2048,
//! bricks, pinball, rocks, four in a row, swarm, lander, lights, runner,
//! hopper, flap, arena, blast, defend, dive, skyfire, trails, garden,
//! tanks, burrow, rally, kick, hoops, pitch): NES-style boxes and
//! buttons, bevelled tiles, discs and capsules, and checked text.
//! Tetris keeps its own copies in `games/tetris/src/draw.rs`. Sprites,
//! effects and title logos are in [`pixel`](crate::pixel). Every game with
//! sound has the same touch mute button ([`sound_button`],
//! [`draw_sound_button`]).
//!
//! The collection kit adds screens and HUD pieces ([`fit_scale`],
//! [`stat_box`], [`hud_label`], [`panel`], [`Prompt`], [`game_over`],
//! [`title_screen`], [`title_card`])
//! and checks on what a screen drew ([`check_text`],
//! [`check_decision_text`], [`check_prompts`], [`check_game_over`],
//! [`check_mute`]); `plans/claude/collection-kit.md`, section 2.2.

mod checks;
mod screens;

pub use checks::{
    KEY_WORDS, RESTART_WORDS, check_decision_text, check_game_over, check_mute, check_prompts,
    check_text, holds_word, text_contrast,
};
pub use screens::{
    BLINK_ON, BLINK_STEPS, GAME_OVER, LEGEND_MAX, LIFE_GAP, LOGO_MIN, Legend, NEW_BEST, Over,
    Prompt, Title, blink_on, fit_scale, frame, game_over, life_box, panel, stat_box, stat_box_size,
    title_card, title_screen, two_bands,
};

use pixelfont::Rect;
use touch::Button;

use crate::canvas::{BLACK, Canvas, Rgb};
use crate::pixel::palette;

// The widgets' colours, all from the master palette.
pub const WHITE: Rgb = palette::WHITE;
pub const GREY: Rgb = palette::GREY;
pub const DIM: Rgb = palette::DIM;
pub const BACKGROUND: Rgb = palette::SPACE;
pub const BOX_BLUE: Rgb = palette::BLUE;
pub const GOLD: Rgb = palette::GOLD;
pub const RED: Rgb = palette::RED;
pub const GREEN: Rgb = palette::GREEN;

/// Blend towards white (`amount` > 0) or black (`amount` < 0).
pub fn shade(color: Rgb, amount: f32) -> Rgb {
    let target = if amount > 0.0 { 255.0 } else { 0.0 };
    let blend = |c: u8| (c as f32 + (target - c as f32) * amount.abs()) as u8;
    (blend(color.0), blend(color.1), blend(color.2))
}

pub fn center(rect: Rect) -> (i32, i32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

/// Whether `pos` is inside `rect` (right and bottom edges excluded).
pub fn contains(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

/// A bevelled block: light top-left edge, dark bottom-right edge, glint.
pub fn draw_tile(canvas: &mut Canvas, rect: Rect, color: Rgb) {
    canvas.fill_rect(rect, color);
    let (light, dark) = (shade(color, 0.5), shade(color, -0.55));
    canvas.fill_rect(Rect::new(rect.x, rect.y, rect.w, 1), light);
    canvas.fill_rect(Rect::new(rect.x, rect.y, 1, rect.h), light);
    canvas.fill_rect(Rect::new(rect.x, rect.y + rect.h - 1, rect.w, 1), dark);
    canvas.fill_rect(Rect::new(rect.x + rect.w - 1, rect.y, 1, rect.h), dark);
    if rect.w >= 8 && rect.h >= 8 {
        canvas.fill_rect(Rect::new(rect.x + 2, rect.y + 2, 2, 2), shade(color, 0.85));
    }
}

/// NES-style dialog box: black fill, white outer line, blue inner line, and
/// an optional title cut into the top edge.
pub fn draw_box(canvas: &mut Canvas, rect: Rect, title: Option<&str>) {
    canvas.fill_rect(rect, BLACK);
    canvas.outline(rect, WHITE, 1);
    canvas.outline(
        Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4),
        BOX_BLUE,
        1,
    );
    if let Some(title) = title {
        let (width, height) = pixelfont::text_size(title, 1);
        canvas.fill_rect(Rect::new(rect.x + 5, rect.y - 3, width + 4, height), BLACK);
        label(canvas, title, (rect.x + 7, rect.y - 3), WHITE, 1);
    }
}

/// A boxed button with its label centred at [`BUTTON_SCALE`], whatever
/// the button's size (the kit's text is at scale 1 or 2 only,
/// [`check_text`]).
pub fn draw_button(canvas: &mut Canvas, button: &Button, color: Rgb) {
    draw_box(canvas, button.rect, None);
    centered(
        canvas,
        button.label,
        center(button.rect),
        color,
        BUTTON_SCALE,
    );
}

/// The font scale of a [`draw_button`] label: the critical scale, 2.
pub const BUTTON_SCALE: i32 = touch::phone::CRITICAL_SCALE;

/// Pixel font text with its top-left at `pos`.
pub fn label(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) -> Rect {
    let area = canvas.text(text, pos, color, scale, None, false);
    checked(canvas, text, area);
    area
}

/// A HUD label with its top-left at `pos`: [`label`], recorded as a
/// label ([`Canvas::mark_label`]), so [`check_decision_text`] does not
/// count it as decision text. For the name of a value (`SCORE` over a
/// score), never for a prompt or a choice.
pub fn hud_label(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) -> Rect {
    let area = label(canvas, text, pos, color, scale);
    canvas.mark_label();
    area
}

/// Pixel font text with its top-right at `pos`.
pub fn label_right(
    canvas: &mut Canvas,
    text: &str,
    (x, y): (i32, i32),
    color: Rgb,
    scale: i32,
) -> Rect {
    let (width, _) = pixelfont::text_size(text, scale);
    label(canvas, text, (x - width, y), color, scale)
}

/// Pixel font text centred on `pos`.
pub fn centered(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) -> Rect {
    let area = canvas.text(text, pos, color, scale, None, true);
    checked(canvas, text, area);
    area
}

/// Centred text with a hard drop shadow, for titles: the shadow is
/// [`title_shadow`] of `color`, a master colour.
pub fn title(canvas: &mut Canvas, text: &str, pos: (i32, i32), color: Rgb, scale: i32) -> Rect {
    let area = canvas.text(text, pos, color, scale, Some(title_shadow(color)), true);
    checked(canvas, text, area);
    area
}

/// The drop shadow [`title`] draws under `color`: the master colour
/// nearest its 70 % shade towards black ([`palette::nearest`]), so a
/// banner's shadow never leaves the master palette (umber under gold,
/// slate under white).
pub fn title_shadow(color: Rgb) -> Rgb {
    palette::nearest(shade(color, -0.7))
}

/// Every text must be drawable and on screen; the game tests draw every
/// screen in debug builds, so a wrong text fails them.
fn checked(canvas: &Canvas, text: &str, area: Rect) {
    debug_assert!(
        text.chars().all(|c| pixelfont::glyph_rows(c).is_some()),
        "{text:?} has a character the pixel font lacks"
    );
    debug_assert!(
        area.x >= 0
            && area.y >= 0
            && area.x + area.w <= canvas.width()
            && area.y + area.h <= canvas.height(),
        "{text:?} at {area:?} leaves the screen"
    );
}

/// The action of the shared sound (mute) button.
pub const SOUND: &str = "sound";
/// The smallest side a sound button may have and still take a thumb.
pub const SOUND_MIN: i32 = 40;

/// A speaker with two sound waves: the sound is on.
#[rustfmt::skip]
const SPEAKER_ON: [&str; 9] = [
    ".....#....#.",
    "....##.....#",
    "...###.#...#",
    "######..#..#",
    "######..#..#",
    "######..#..#",
    "...###.#...#",
    "....##.....#",
    ".....#....#.",
];

/// The speaker alone; [`MUTE_CROSS`] goes where the waves were.
#[rustfmt::skip]
const SPEAKER_OFF: [&str; 9] = [
    ".....#......",
    "....##......",
    "...###......",
    "######......",
    "######......",
    "######......",
    "...###......",
    "....##......",
    ".....#......",
];

/// The cross drawn over the waves while muted.
#[rustfmt::skip]
const MUTE_CROSS: [&str; 9] = [
    "............",
    "............",
    ".......#...#",
    "........#.#.",
    ".........#..",
    "........#.#.",
    ".......#...#",
    "............",
    "............",
];

/// The sound button on `rect`: tapping it does what the mute key does.
pub fn sound_button(rect: Rect) -> Button {
    Button::new(SOUND, "", rect)
}

/// A `size` square sound button left of `rect` (usually the pause
/// button), its top aligned with it and `gap` pixels between them.
pub fn sound_left_of(rect: Rect, size: i32, gap: i32) -> Rect {
    Rect::new(rect.x - gap - size, rect.y, size, size)
}

/// Draw a sound button: a boxed white speaker with waves while the sound
/// is on, a dim speaker with a red cross while it is off.
pub fn draw_sound_button(canvas: &mut Canvas, button: &Button, sound_on: bool) {
    let rect = button.rect;
    draw_box(canvas, rect, None);
    let (width, height) = (SPEAKER_ON[0].len() as i32, SPEAKER_ON.len() as i32);
    let scale = ((rect.w - 8) / width)
        .min((rect.h - 8) / height)
        .clamp(1, 2);
    let (x, y) = center(rect);
    let origin = (x - width * scale / 2, y - height * scale / 2);
    if sound_on {
        draw_rows(canvas, &SPEAKER_ON, origin, scale, WHITE);
    } else {
        draw_rows(canvas, &SPEAKER_OFF, origin, scale, DIM);
        draw_rows(canvas, &MUTE_CROSS, origin, scale, RED);
    }
}

/// Fill a `scale` square for every `#` in `rows`, top-left at `origin`.
fn draw_rows(canvas: &mut Canvas, rows: &[&str], (x, y): (i32, i32), scale: i32, color: Rgb) {
    for (row, line) in rows.iter().enumerate() {
        for (column, c) in line.chars().enumerate() {
            if c == '#' {
                let at = (x + column as i32 * scale, y + row as i32 * scale);
                canvas.fill_rect(Rect::new(at.0, at.1, scale, scale), color);
            }
        }
    }
}

/// A filled circle centred on `(x, y)`, one pixel row at a time.
pub fn fill_disc(canvas: &mut Canvas, (cx, cy): (f32, f32), radius: f32, color: Rgb) {
    let top = (cy - radius).floor() as i32;
    let bottom = (cy + radius).ceil() as i32;
    for y in top..bottom {
        let dy = y as f32 + 0.5 - cy;
        if dy.abs() > radius {
            continue;
        }
        let half = (radius * radius - dy * dy).sqrt();
        let (x0, x1) = ((cx - half).round() as i32, (cx + half).round() as i32);
        canvas.fill_rect(Rect::new(x0, y, x1 - x0, 1), color);
    }
}

/// A thick line with round ends: discs of `radius` from `a` to `b`.
pub fn fill_capsule(canvas: &mut Canvas, a: (f32, f32), b: (f32, f32), radius: f32, color: Rgb) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.hypot(dy).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        fill_disc(canvas, (a.0 + dx * t, a.1 + dy * t), radius, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_disc_is_round() {
        let mut canvas = Canvas::new(60, 60);
        fill_disc(&mut canvas, (30.0, 30.0), 10.0, RED);
        let lit = (0..60)
            .flat_map(|y| (0..60).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.get(x, y) == Some(RED))
            .count() as f32;
        let area = std::f32::consts::PI * 100.0;
        assert!((lit - area).abs() < area * 0.05, "{lit} pixels");
        assert_eq!(canvas.get(30, 30), Some(RED));
        assert_eq!(canvas.get(21, 30), Some(RED));
        assert_eq!(canvas.get(41, 30), Some(BLACK));
        // Corners of the bounding box stay empty.
        assert_eq!(canvas.get(21, 21), Some(BLACK));
    }

    #[test]
    fn fill_capsule_joins_the_ends_with_round_caps() {
        let mut canvas = Canvas::new(40, 20);
        fill_capsule(&mut canvas, (5.0, 10.0), (35.0, 10.0), 3.0, WHITE);
        assert_eq!(canvas.get(20, 10), Some(WHITE)); // along the line
        assert_eq!(canvas.get(3, 10), Some(WHITE)); // round cap past the end
        assert_eq!(canvas.get(20, 14), Some(BLACK)); // thickness is limited
        assert_eq!(canvas.get(2, 7), Some(BLACK)); // cap corner stays empty
    }

    #[test]
    fn shade_blends_towards_white_and_black() {
        assert_eq!(shade((100, 100, 100), 0.5), (177, 177, 177));
        assert_eq!(shade((100, 100, 100), -0.5), (50, 50, 50));
        assert_eq!(shade((10, 20, 30), 0.0), (10, 20, 30));
    }

    #[test]
    fn contains_is_half_open() {
        let rect = Rect::new(10, 20, 5, 5);
        assert!(contains(rect, (10, 20)));
        assert!(contains(rect, (14, 24)));
        assert!(!contains(rect, (15, 20)));
        assert!(!contains(rect, (10, 25)));
    }

    #[test]
    fn draw_button_frames_and_labels() {
        let mut canvas = Canvas::new(100, 40);
        let button = Button::new("go", "GO", Rect::new(10, 5, 80, 30));
        draw_button(&mut canvas, &button, GOLD);
        assert_eq!(canvas.get(10, 5), Some(WHITE));
        assert_eq!(canvas.get(12, 7), Some(BOX_BLUE));
        let lit = (0..100).any(|x| (0..40).any(|y| canvas.get(x, y) == Some(GOLD)));
        assert!(lit);
    }

    #[test]
    fn big_buttons_keep_their_labels_at_scale_two() {
        // A 60 px tall button drew its label at scale 3 once, which
        // `check_text` rejects.
        for h in [30, 59, 60, 90] {
            let mut canvas = Canvas::new(200, 100);
            canvas.record_text(true);
            let button = Button::new("go", "GO", Rect::new(10, 5, 180, h));
            draw_button(&mut canvas, &button, GOLD);
            let said = canvas.said();
            assert_eq!(said.len(), 1);
            assert_eq!(said[0].scale, BUTTON_SCALE, "{h} px tall");
            let misses = check_text(said, &canvas, touch::phone::CAP_FLOOR_CSS);
            assert!(!misses.iter().any(|m| m.contains("scale")), "{misses:#?}");
        }
    }

    #[test]
    fn titles_shadow_in_master_colours() {
        for color in palette::MASTER {
            assert!(palette::MASTER.contains(&title_shadow(color)), "{color:?}");
        }
        // Gold's 70 % shade, (74, 55, 0), failed Flap's evidence.
        let mut canvas = Canvas::new(120, 40);
        canvas.fill_rect(Rect::new(0, 0, 120, 40), palette::SPACE);
        title(&mut canvas, "GO", (60, 20), GOLD, 2);
        for y in 0..40 {
            for x in 0..120 {
                let c = canvas.get(x, y).unwrap();
                assert!(palette::MASTER.contains(&c), "{c:?} at {x},{y}");
            }
        }
    }

    #[test]
    fn draw_tile_bevels_the_edges() {
        let mut canvas = Canvas::new(10, 10);
        draw_tile(&mut canvas, Rect::new(0, 0, 10, 10), (100, 100, 100));
        assert_eq!(canvas.get(0, 5), Some(shade((100, 100, 100), 0.5)));
        assert_eq!(canvas.get(9, 5), Some(shade((100, 100, 100), -0.55)));
        assert_eq!(canvas.get(5, 5), Some((100, 100, 100)));
    }
    #[test]
    fn sound_button_shows_on_and_off() {
        let button = sound_button(Rect::new(4, 4, 44, 44));
        assert_eq!(button.action, SOUND);
        assert!(button.contains((25, 25)));
        let count = |canvas: &Canvas, color| {
            (0..52)
                .flat_map(|y| (0..52).map(move |x| (x, y)))
                .filter(|&(x, y)| canvas.get(x, y) == Some(color))
                .count()
        };
        let mut on = Canvas::new(52, 52);
        draw_sound_button(&mut on, &button, true);
        let mut off = Canvas::new(52, 52);
        draw_sound_button(&mut off, &button, false);
        assert_eq!(on.get(4, 4), Some(WHITE), "framed like every button");
        assert_eq!(count(&on, RED), 0);
        assert!(count(&off, RED) > 0, "a red cross while muted");
        assert!(count(&off, DIM) > 0, "a dim speaker while muted");
        assert_ne!(on, off);
        // The glyph stays inside the inner frame.
        let inner = Rect::new(8, 8, 36, 36);
        for canvas in [&on, &off] {
            for y in 0..52 {
                for x in 0..52 {
                    let c = canvas.get(x, y).unwrap();
                    if c == RED || c == DIM {
                        assert!(contains(inner, (x, y)), "{x},{y}");
                    }
                }
            }
        }
    }

    #[test]
    fn small_sound_buttons_draw_the_glyph_smaller() {
        let mut canvas = Canvas::new(SOUND_MIN, SOUND_MIN);
        let button = sound_button(Rect::new(0, 0, SOUND_MIN, SOUND_MIN));
        draw_sound_button(&mut canvas, &button, false);
        assert!((0..SOUND_MIN).any(|x| canvas.get(x, SOUND_MIN / 2) == Some(RED)));
        let mut tiny = Canvas::new(22, 18);
        draw_sound_button(&mut tiny, &sound_button(Rect::new(0, 0, 22, 18)), true);
    }

    #[test]
    fn sound_left_of_sits_beside_without_touching() {
        let pause = Rect::new(300, 8, 52, 44);
        let sound = sound_left_of(pause, 44, 4);
        assert_eq!(sound, Rect::new(252, 8, 44, 44));
        assert_eq!(sound.x + sound.w + 4, pause.x);
    }

    #[test]
    fn speaker_glyphs_line_up() {
        for rows in [SPEAKER_ON, SPEAKER_OFF, MUTE_CROSS] {
            assert!(rows.iter().all(|r| r.len() == SPEAKER_ON[0].len()));
        }
    }
}
