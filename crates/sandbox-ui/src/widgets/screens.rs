//! The kit's HUD pieces and screens (`plans/claude/collection-kit.md`,
//! section 2.2): text that fits at scale 2 or falls to 1
//! ([`fit_scale`]), a stat box with its value at the critical scale,
//! Skyfire's retro panel, frame and two-band fill, the start, restart
//! and pause words for the input in use ([`Prompt`]), a game over panel
//! and a title screen template. A game may draw its own screens
//! instead; the checks in [`super`] still apply.

use pixelfont::Rect;
use touch::phone::{CRITICAL_SCALE, floor_scale};

use super::{BOX_BLUE, GOLD, GREEN, WHITE, centered, draw_box, hud_label, label};
use crate::canvas::{BLACK, Canvas, Rgb};
use crate::pixel::paint::fill;
use crate::pixel::palette::SILVER;
use crate::pixel::sprite::{Layers, Look};
use crate::pixel::text::{Logo, logo};
use crate::pointer::InputKind;

/// The font's capital height at scale 1.
const CAP: i32 = pixelfont::GLYPH_HEIGHT;

/// The scale `text` takes in `max_w` px: 2 where it fits, else 1
/// (Skyfire's `mid_scale` with its width as an argument).
pub fn fit_scale(text: &str, max_w: i32) -> i32 {
    if pixelfont::text_size(text, 2).0 <= max_w {
        2
    } else {
        1
    }
}

/// A blink's period in steps: on for [`BLINK_ON`] of them (two thirds),
/// so it changes under 3 times a second (WCAG 2.3.1) and reads as on.
pub const BLINK_STEPS: u64 = 48;

/// The steps of each [`BLINK_STEPS`] a blinking line shows.
pub const BLINK_ON: u64 = 32;

/// Whether a blinking line shows at `step`.
pub fn blink_on(step: u64) -> bool {
    step % BLINK_STEPS < BLINK_ON
}

/// The size a [`stat_box`] needs for `label` and `value` on a canvas of
/// `canvas_size`.
pub fn stat_box_size(label: &str, value: &str, canvas_size: (i32, i32)) -> (i32, i32) {
    let scale = floor_scale(canvas_size);
    let label_w = pixelfont::text_size(label, scale).0;
    let value_w = pixelfont::text_size(value, CRITICAL_SCALE).0;
    let w = (label_w + 14).max(value_w + 12);
    let h = label_inside(scale) + 3 + CAP * CRITICAL_SCALE + 5;
    (w, h)
}

/// The rows of a label cut into a box's top edge that fall inside it.
fn label_inside(scale: i32) -> i32 {
    CAP * scale - CAP * scale / 2
}

/// A stat on the HUD: a [`draw_box`] with `label` cut into its top
/// edge and `value` in `WHITE` at [`CRITICAL_SCALE`], centred under it.
/// The label is at scale 1 where its capitals reach the phone floor and
/// at scale 2 where they would not ([`floor_scale`]); at scale 1 the
/// box is exactly `draw_box(canvas, rect, Some(label))`. Size the box
/// with [`stat_box_size`]. The label is a [`hud_label`]: it names the
/// value and decides nothing, so [`check_decision_text`](super::check_decision_text)
/// passes it at scale 1 even when `SCORE` or `BEST` is a decision word
/// elsewhere (the game over panel). Returns the value's rect.
pub fn stat_box(canvas: &mut Canvas, rect: Rect, label_text: &str, value: &str) -> Rect {
    let at = stat_frame(canvas, rect, label_text);
    centered(canvas, value, at, WHITE, CRITICAL_SCALE)
}

/// A [`stat_box`] without its value: the box and its label. Returns
/// where the value's centre goes.
fn stat_frame(canvas: &mut Canvas, rect: Rect, label_text: &str) -> (i32, i32) {
    let scale = floor_scale(canvas.size());
    draw_box(canvas, rect, None);
    let (width, height) = pixelfont::text_size(label_text, scale);
    let top = rect.y - CAP * scale / 2;
    canvas.fill_rect(Rect::new(rect.x + 5, top, width + 4, height), BLACK);
    hud_label(canvas, label_text, (rect.x + 7, top), WHITE, scale);
    let inside = rect.y + label_inside(scale) + 1;
    let bottom = rect.y + rect.h - 3;
    (rect.x + rect.w / 2, (inside + bottom) / 2)
}

/// The px between two icons of a [`life_box`].
pub const LIFE_GAP: i32 = 2;

/// A [`stat_box`] whose value is a row of lives: `lives` copies of
/// `icon` centred where the value goes, [`LIFE_GAP`] px apart, or, when
/// they do not fit inside the box, one icon and the count (`X5`) at
/// [`CRITICAL_SCALE`]. Icons are clipped to `rect`. Returns the rect
/// the row covers (empty for no lives).
pub fn life_box(
    canvas: &mut Canvas,
    rect: Rect,
    label_text: &str,
    lives: u32,
    icon: Layers,
) -> Rect {
    let (cx, cy) = stat_frame(canvas, rect, label_text);
    let (w, h) = icon.size();
    let top = cy - h / 2;
    let lives = lives.min(i32::MAX as u32) as i32;
    let fits = (rect.w - 8 + LIFE_GAP) / (w + LIFE_GAP);
    if lives <= fits {
        let width = (lives * (w + LIFE_GAP) - LIFE_GAP).max(0);
        let left = cx - width / 2;
        for i in 0..lives {
            let at = (left + i * (w + LIFE_GAP), top);
            icon.draw(canvas, at, Look::PLAIN, rect);
        }
        return Rect::new(left, top, width, if lives > 0 { h } else { 0 });
    }
    let count = format!("X{lives}");
    let (tw, th) = pixelfont::text_size(&count, CRITICAL_SCALE);
    let width = w + LIFE_GAP * 2 + tw;
    let left = cx - width / 2;
    icon.draw(canvas, (left, top), Look::PLAIN, rect);
    let text = label(
        canvas,
        &count,
        (left + w + LIFE_GAP * 2, cy - th / 2),
        WHITE,
        CRITICAL_SCALE,
    );
    Rect::new(left, top.min(text.y), width, h.max(text.h))
}

/// A retro panel: black with a [`frame`] (Skyfire's `panel`).
pub fn panel(canvas: &mut Canvas, rect: Rect) {
    canvas.fill_rect(rect, BLACK);
    frame(canvas, rect);
}

/// A panel's frame: white outside, blue two px in (Skyfire's `frame`).
pub fn frame(canvas: &mut Canvas, rect: Rect) {
    canvas.outline(rect, WHITE, 1);
    let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
    canvas.outline(inner, BOX_BLUE, 1);
}

/// `rect` in two flat bands, `top` over `bottom`, the seam a row of
/// `top` on every other px (a 2 x 2 dither anchored to the canvas),
/// clipped to `area` (Skyfire's `two_bands`).
pub fn two_bands(canvas: &mut Canvas, rect: Rect, (top, bottom): (Rgb, Rgb), area: Rect) {
    let seam = rect.y + rect.h / 2;
    fill(
        canvas,
        Rect::new(rect.x, rect.y, rect.w, seam - rect.y),
        area,
        top,
    );
    fill(
        canvas,
        Rect::new(rect.x, seam, rect.w, rect.y + rect.h - seam),
        area,
        bottom,
    );
    let mut x = rect.x + (rect.x + seam).rem_euclid(2);
    while x < rect.x + rect.w {
        fill(canvas, Rect::new(x, seam, 1, 1), area, top);
        x += 2;
    }
}

/// The start, restart and pause lines in the words of the input in use:
/// touch words for a finger, click for a mouse, keys for a keyboard.
/// Every line fits 240 px at scale 2. A game whose keys differ (pause on
/// Escape, start on Enter) writes its own keyboard line.
pub struct Prompt;

impl Prompt {
    /// How to start: `TAP TO START`, `CLICK TO START`, `PRESS SPACE`.
    pub fn start(input: InputKind) -> &'static str {
        match input {
            InputKind::Touch => "TAP TO START",
            InputKind::Mouse => "CLICK TO START",
            InputKind::Keys => "PRESS SPACE",
        }
    }

    /// How to play again after a game over: `TAP TO PLAY AGAIN`,
    /// `CLICK TO PLAY AGAIN`, `SPACE TO PLAY AGAIN`.
    pub fn restart(input: InputKind) -> &'static str {
        match input {
            InputKind::Touch => "TAP TO PLAY AGAIN",
            InputKind::Mouse => "CLICK TO PLAY AGAIN",
            InputKind::Keys => "SPACE TO PLAY AGAIN",
        }
    }

    /// How to go on from the pause screen: `TAP TO GO ON` (the
    /// collection's words), `CLICK TO GO ON`, `PRESS P TO GO ON`.
    pub fn pause(input: InputKind) -> &'static str {
        match input {
            InputKind::Touch => "TAP TO GO ON",
            InputKind::Mouse => "CLICK TO GO ON",
            InputKind::Keys => "PRESS P TO GO ON",
        }
    }
}

/// The game over panel's heading.
pub const GAME_OVER: &str = "GAME OVER";

/// The words a new best shows (blinking) on the game over panel.
pub const NEW_BEST: &str = "NEW BEST";

/// What the game over panel shows: the run's score, the best (already
/// including this run), whether this run set it, the restart line
/// ([`Prompt::restart`]) and the step for the blink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Over<'a> {
    pub score: u64,
    pub best: u64,
    pub new_best: bool,
    pub prompt: &'a str,
    pub step: u64,
}

/// Padding inside the game over panel, and the gap between its lines.
const PAD: i32 = 10;
const GAP: i32 = 8;

impl Over<'_> {
    /// Its lines, top to bottom: text, colour, blinking.
    fn lines(&self) -> Vec<(String, Rgb, bool)> {
        let mut lines = vec![
            (GAME_OVER.to_owned(), GOLD, false),
            (format!("SCORE {}", self.score), WHITE, false),
            (format!("BEST {}", self.best), WHITE, false),
        ];
        if self.new_best {
            lines.push((NEW_BEST.to_owned(), GREEN, true));
        }
        lines.push((self.prompt.to_owned(), WHITE, false));
        lines
    }

    /// The size its panel needs for every line at scale 2.
    pub fn size(&self) -> (i32, i32) {
        let lines = self.lines();
        let w = lines
            .iter()
            .map(|(text, ..)| pixelfont::text_size(text, CRITICAL_SCALE).0)
            .max()
            .unwrap_or(0);
        let n = lines.len() as i32;
        let h = n * CAP * CRITICAL_SCALE + (n - 1) * GAP;
        (w + 2 * PAD, h + 2 * PAD)
    }
}

/// The game over panel on `rect`: a [`draw_box`] with a GOLD
/// `GAME OVER`, the score and the best, `NEW BEST` blinking ([`blink_on`])
/// when this run set it, and the restart line, centred. Every line is
/// at scale 2 where it fits the panel ([`fit_scale`]); size the panel
/// with [`Over::size`].
pub fn game_over(canvas: &mut Canvas, rect: Rect, over: &Over) {
    draw_box(canvas, rect, None);
    let inner = rect.w - 2 * PAD;
    let lines: Vec<_> = over
        .lines()
        .into_iter()
        .map(|(text, color, blinks)| {
            let scale = fit_scale(&text, inner);
            (text, color, blinks, scale)
        })
        .collect();
    let n = lines.len() as i32;
    let height: i32 = lines.iter().map(|l| CAP * l.3).sum::<i32>() + (n - 1) * GAP;
    let mut y = rect.y + (rect.h - height) / 2;
    let cx = rect.x + rect.w / 2;
    for (text, color, blinks, scale) in lines {
        let h = CAP * scale;
        if !blinks || blink_on(over.step) {
            centered(canvas, &text, (cx, y + h / 2), color, scale);
        }
        y += h + GAP;
    }
}

/// A legend line on a title screen: a sprite and what it is.
#[derive(Clone, Copy, Debug)]
pub struct Legend<'a> {
    pub art: Layers<'a>,
    pub text: &'a str,
}

/// What a title screen shows: the logo's text and colours, a one-line
/// tagline, the start prompt ([`Prompt::start`], blinking), the best
/// if there is one, up to [`LEGEND_MAX`] legend lines, and the step.
#[derive(Clone, Copy, Debug)]
pub struct Title<'a> {
    pub logo: &'a str,
    pub look: Logo,
    pub tagline: &'a str,
    pub prompt: &'a str,
    pub best: Option<u64>,
    pub legend: &'a [Legend<'a>],
    pub step: u64,
}

/// The most legend lines a title screen shows.
pub const LEGEND_MAX: usize = 4;

/// The margin a title screen keeps inside its area.
const MARGIN: i32 = 8;

/// The largest logo scale.
const LOGO_MAX: i32 = 6;

/// The smallest logo scale a title keeps a legend line for: the logo
/// shrinks to this before a line is dropped (Flap's gap: a line went
/// while the logo was still at half its widest).
pub const LOGO_MIN: i32 = 2;

/// The space between a [`title_card`]'s frame and what it holds.
const CARD_PAD: i32 = 6;

/// The gap between a legend line's sprite and its words, and between
/// legend lines.
const LEGEND_GAP: i32 = 6;

/// Laid-out title: the logo's scale and the legend lines that fit.
struct TitlePlan {
    logo_scale: i32,
    legend: usize,
    heights: Vec<i32>,
}

/// A title screen's sections' heights for a logo scale and a number of
/// legend lines: logo, tagline, legend, prompt, best.
fn title_heights(title: &Title, width: i32, logo_scale: i32, legend: usize) -> Vec<i32> {
    let mut heights = vec![CAP * logo_scale + logo_scale / 2 + 2];
    heights.push(CAP * fit_scale(title.tagline, width));
    if legend > 0 {
        let text_w = width - legend_art_w(title, legend) - LEGEND_GAP;
        let rows: i32 = title.legend[..legend]
            .iter()
            .map(|l| l.art.size().1.max(CAP * fit_scale(l.text, text_w)))
            .sum();
        heights.push(rows + (legend as i32 - 1) * LEGEND_GAP);
    }
    heights.push(CAP * fit_scale(title.prompt, width));
    if let Some(best) = title.best {
        heights.push(CAP * fit_scale(&best_line(best), width));
    }
    heights
}

/// The widths of a legend's art column and of the whole block (art, gap
/// and the widest words) for its first `legend` lines in `width`.
fn legend_block(title: &Title, legend: usize, width: i32) -> (i32, i32) {
    let art_w = legend_art_w(title, legend);
    let text_w = width - art_w - LEGEND_GAP;
    let words = title.legend[..legend]
        .iter()
        .map(|l| pixelfont::text_size(l.text, fit_scale(l.text, text_w)).0)
        .max()
        .unwrap_or(0);
    (art_w, words + art_w + LEGEND_GAP)
}

/// The width of a title's widest section with this plan: the logo with
/// its outline and shadow, a line of text, or the legend block.
fn title_width(title: &Title, plan: &TitlePlan, width: i32) -> i32 {
    let text = |t: &str| pixelfont::text_size(t, fit_scale(t, width)).0;
    let s = plan.logo_scale;
    let mut widest = pixelfont::text_size(title.logo, s).0 + s / 2 + 3;
    widest = widest.max(text(title.tagline)).max(text(title.prompt));
    if let Some(best) = title.best {
        widest = widest.max(text(&best_line(best)));
    }
    if plan.legend > 0 {
        widest = widest.max(legend_block(title, plan.legend, width).1);
    }
    widest
}

fn legend_art_w(title: &Title, legend: usize) -> i32 {
    title.legend[..legend]
        .iter()
        .map(|l| l.art.size().0)
        .max()
        .unwrap_or(0)
}

fn best_line(best: u64) -> String {
    format!("BEST {best}")
}

/// The most legend lines, then the largest logo, that fit `area`: the
/// logo shrinks down to [`LOGO_MIN`] before a legend line is dropped.
fn plan_title(title: &Title, area: Rect) -> TitlePlan {
    let width = area.w - 2 * MARGIN;
    let room = area.h - 2 * MARGIN;
    let widest = (1..=LOGO_MAX)
        .rev()
        .find(|&s| pixelfont::text_size(title.logo, s).0 + s / 2 + 3 <= width)
        .unwrap_or(1);
    let fits = |heights: &[i32]| {
        let gaps = (heights.len() as i32 - 1) * 4;
        heights.iter().sum::<i32>() + gaps <= room
    };
    let most = title.legend.len().min(LEGEND_MAX);
    for legend in (0..=most).rev() {
        for logo_scale in (1..=widest).rev() {
            let heights = title_heights(title, width, logo_scale, legend);
            // A legend line is worth a smaller logo, down to LOGO_MIN.
            if fits(&heights) && (legend == 0 || logo_scale >= LOGO_MIN.min(widest)) {
                return TitlePlan {
                    logo_scale,
                    legend,
                    heights,
                };
            }
        }
    }
    TitlePlan {
        logo_scale: 1,
        legend: 0,
        heights: title_heights(title, width, 1, 0),
    }
}

/// A title screen in `area` (either layout), drawn over the game's own
/// backdrop: the logo (the largest scale that fits), the tagline, the
/// legend (sprite and words, left aligned as a block), the start prompt
/// blinking ([`blink_on`]) and the best, stacked down the middle with
/// even gaps. Text is at scale 2 where it fits, else 1. Where it is
/// cramped the logo shrinks first (down to [`LOGO_MIN`]), then legend
/// lines are left out from the end. Over a busy backdrop (a star
/// behind a letter fails text contrast) use [`title_card`].
pub fn title_screen(canvas: &mut Canvas, area: Rect, title: &Title) {
    draw_title(canvas, area, title, false);
}

/// A [`title_screen`] on a card: a [`panel`] fitted round its sections
/// (with `CARD_PAD` px inside the frame), so the backdrop shows
/// around the card and never under a letter. The same layout as
/// [`title_screen`] in the same `area`; the card stays inside it.
/// Returns the card's rect.
pub fn title_card(canvas: &mut Canvas, area: Rect, title: &Title) -> Rect {
    draw_title(canvas, area, title, true)
}

/// [`title_screen`], on a card when `card`; the rect the sections (and
/// the card) cover.
fn draw_title(canvas: &mut Canvas, area: Rect, title: &Title, card: bool) -> Rect {
    let width = area.w - 2 * MARGIN;
    let plan = plan_title(title, area);
    let content: i32 = plan.heights.iter().sum();
    let sections = plan.heights.len() as i32;
    let free = (area.h - 2 * MARGIN - content).max(0);
    let gap = (free / (sections + 1)).clamp(4, 32);
    let used = content + gap * (sections - 1);
    let mut y = area.y + MARGIN + (area.h - 2 * MARGIN - used).max(0) / 2;
    let cx = area.x + area.w / 2;
    let wide = title_width(title, &plan, width);
    let mut covers = Rect::new(cx - wide / 2, y, wide, used);
    if card {
        // Padded, and kept inside the area should nothing fit.
        let left = (covers.x - CARD_PAD).max(area.x);
        let top = (covers.y - CARD_PAD).max(area.y);
        let right = (covers.x + covers.w + CARD_PAD).min(area.x + area.w);
        let bottom = (covers.y + covers.h + CARD_PAD).min(area.y + area.h);
        covers = Rect::new(left, top, right - left, bottom - top);
        panel(canvas, covers);
    }
    let mut heights = plan.heights.iter().copied();
    let mut next = |y: &mut i32| {
        let h = heights.next().unwrap_or(0);
        let top = *y;
        *y += h + gap;
        (top, h)
    };

    let (top, _) = next(&mut y);
    logo(
        canvas,
        title.logo,
        (cx, top),
        plan.logo_scale,
        &title.look,
        area,
    );

    let (top, h) = next(&mut y);
    let scale = fit_scale(title.tagline, width);
    centered(canvas, title.tagline, (cx, top + h / 2), SILVER, scale);

    if plan.legend > 0 {
        let (mut row_y, _) = next(&mut y);
        let legend = &title.legend[..plan.legend];
        let (art_w, block) = legend_block(title, plan.legend, width);
        let text_w = width - art_w - LEGEND_GAP;
        let left = cx - block / 2;
        for line in legend {
            let scale = fit_scale(line.text, text_w);
            let (aw, ah) = line.art.size();
            let row = ah.max(CAP * scale);
            let art_at = (left + (art_w - aw) / 2, row_y + (row - ah) / 2);
            line.art.draw(canvas, art_at, Look::PLAIN, area);
            let text_at = (left + art_w + LEGEND_GAP, row_y + (row - CAP * scale) / 2);
            label(canvas, line.text, text_at, WHITE, scale);
            row_y += row + LEGEND_GAP;
        }
    }

    let (top, h) = next(&mut y);
    if blink_on(title.step) {
        let scale = fit_scale(title.prompt, width);
        centered(canvas, title.prompt, (cx, top + h / 2), WHITE, scale);
    }

    if let Some(best) = title.best {
        let (top, h) = next(&mut y);
        let text = best_line(best);
        let scale = fit_scale(&text, width);
        centered(canvas, &text, (cx, top + h / 2), GOLD, scale);
    }
    covers
}

#[cfg(test)]
mod tests;
