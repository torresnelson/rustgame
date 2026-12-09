//! The way back in (round sixteen, `plans/claude/skyfire-round16.md`,
//! 2.3, 2.5 and 2.8): the ASSIST tag and its badge, the SETUP page
//! that sets the assist, the hangar's RESUME and NEW RUN plates, and
//! the shielded start.
//!
//! - **The badge.** An assisted run carries the ASSIST tag with its
//!   game speed (`X0.8`, the font has no per cent sign) and, for EXTRA
//!   SHIELD, the shield icon: on the HUD's SCORE box edge, the pause and
//!   game over boxes' edges, and by the hangar's best. It is a record
//!   mark (the lowest rank), so it stays small and at the edges; the
//!   tag's shape and the words carry it, never its colour alone. Where
//!   there is room (pause, game over, the hangar) the word `ASSIST`
//!   comes too.
//! - **The tag** is track D's `sprites::hibit_marks::assist_tag()`
//!   (12 x 8 logical px at scale 1); until it lands,
//!   [`draw_assist_tag_scaled`] draws a stand-in plate of the same
//!   footprint, so the swap is one line.

use super::*;
use skyfire_core::Assist;

/// The tag's footprint at scale 1 (logical px): track D's `TAG_FINE`
/// (24 x 16) at render scale 2.
pub const TAG: (i32, i32) = (12, 8);
/// The badge's parts this far apart (logical px).
pub const BADGE_GAP: i32 = 3;
/// The badge's word, where there is room.
pub const ASSIST_WORD: &str = "ASSIST";
/// SETUP's page turns: to ASSIST, and back.
pub const ASSIST_PLATE: &str = "ASSIST >";
pub const SETUP_PLATE: &str = "< SETUP";
/// The ASSIST page's head note.
pub const ASSIST_NOTE: &str = "ASSIST";
/// The rows' names.
pub const SPEED_ROW: &str = "GAME SPEED";
pub const SHIELD_ROW: &str = "EXTRA SHIELD";
/// What the ASSIST page says under its rows, upright (232 px wide at
/// scale 2) and sideways: what each row does, then the records line
/// (decision 6), led by the tag.
pub const ASSIST_LINES_UPRIGHT: [&str; 4] = [
    "GAME SPEED SLOWS",
    "ENEMIES, NOT YOU",
    "EXTRA SHIELD: ONE",
    "FREE SHIELD A ZONE",
];
pub const ASSIST_LINES_SIDEWAYS: [&str; 2] = [
    "SPEED SLOWS THE ENEMIES, NOT YOUR SHIP",
    "EXTRA SHIELD: ONE FREE SHIELD EACH ZONE",
];
/// The records line, after the tag: upright on three lines.
pub const RECORDS_UPRIGHT: [&str; 3] = ["ASSISTED RUNS", "KEEP THEIR OWN", "BEST, NO MEDALS"];
pub const RECORDS_SIDEWAYS: [&str; 2] = ["ASSISTED RUNS KEEP THEIR OWN BEST,", "NO MEDALS"];

/// RESUME's words: the plate, the cost under it (gold), and the ask
/// before a new run drops the save (red, as END RUN's SURE?).
pub const RESUME_WORD: &str = "RESUME";
pub const RESUME_COST: &str = "COSTS A SHIP";
pub const RESUME_CALL: &str = "TAP RESUME OR SPACE";
pub const NEW_RUN: &str = "NEW RUN";
pub const SURE: &str = "SURE?";
pub const DROP_ASK: &str = "DROP SAVED RUN?";

/// The help level's words: `SHIELDED START 3` in the hangar, and under
/// the launch banner.
pub const SHIELDED_START: &str = "SHIELDED START";

/// The launch banner's second line at each help level (0: none), up
/// to `HELP_MAX`; static, as a banner's lines are.
pub const SHIELDED_LINES: [&str; skyfire_core::HELP_MAX as usize + 1] = [
    "",
    "SHIELDED START 1",
    "SHIELDED START 2",
    "SHIELDED START 3",
];

/// `SHIELDED START n`.
pub fn shielded_line(ships: u32) -> String {
    format!("{SHIELDED_START} {ships}")
}

/// `RESUME ZONE n`.
pub fn resume_line(zone: u32) -> String {
    format!("{RESUME_WORD} ZONE {zone}")
}

/// GAME SPEED as shown, a share of full speed: `X1.0`, `X0.8`.
pub fn speed_text(speed: u8) -> String {
    format!("X{}.{}", speed / 100, (speed % 100) / 10)
}

/// The badge's speed: none at full speed.
pub fn badge_speed(assist: Assist) -> Option<String> {
    (assist.speed < 100).then(|| speed_text(assist.speed))
}

/// The ASSIST tag at scale 1, its top left at `at` (logical); the rect
/// it covers.
pub(crate) fn draw_assist_tag(canvas: &mut Canvas, at: (i32, i32), area: Rect) -> Rect {
    draw_assist_tag_scaled(canvas, at, 1, area)
}

/// The ASSIST tag at `scale` (2 beside a scale-2 line). A stand-in for
/// track D's `sprites::hibit_marks::assist_tag().draw(canvas, at, scale,
/// area)`, the same footprint: a navy plate keyed in black, its top lit
/// sky, an `A` in white.
pub(crate) fn draw_assist_tag_scaled(
    canvas: &mut Canvas,
    at: (i32, i32),
    scale: i32,
    area: Rect,
) -> Rect {
    let rect = Rect::new(at.0, at.1, TAG.0 * scale, TAG.1 * scale);
    stand_in_tag(canvas, rect, scale, area);
    #[cfg(test)]
    log::with(|log| log.tags.push(rect));
    rect
}

/// The stand-in tag's plate at `rect`.
fn stand_in_tag(canvas: &mut Canvas, rect: Rect, scale: i32, area: Rect) {
    fill(canvas, rect, area, master::BLACK);
    let inner = Rect::new(rect.x + 1, rect.y + 1, rect.w - 2, rect.h - 2);
    fill(canvas, inner, area, master::NAVY);
    let top = Rect::new(inner.x, inner.y, inner.w, scale);
    fill(canvas, top, area, master::SKY);
    let (w, h) = pixelfont::text_size("A", scale);
    let at = (rect.x + (rect.w - w) / 2, rect.y + rect.h - h);
    widgets::label(canvas, "A", at, WHITE, scale);
}

/// The badge's size for `assist`: the tag, `ASSIST` if `word`, the speed
/// below full and the shield icon for EXTRA SHIELD, `BADGE_GAP` apart,
/// on a plate 1 px wider each side and 2 px taller than the tag.
pub fn badge_size(assist: Assist, word: bool) -> (i32, i32) {
    let mut w = TAG.0;
    let text = badge_text(assist, word);
    if !text.is_empty() {
        w += BADGE_GAP + pixelfont::text_size(&text, 1).0;
    }
    if assist.shield {
        w += BADGE_GAP + SHIELD_ICON_PX;
    }
    (w + 2, TAG.1.max(SHIELD_ICON_PX) + 2)
}

/// The badge's words: `ASSIST X0.8`, `X0.8`, `ASSIST` or none.
pub fn badge_text(assist: Assist, word: bool) -> String {
    let speed = badge_speed(assist);
    match (word, speed) {
        (true, Some(speed)) => format!("{ASSIST_WORD} {speed}"),
        (true, None) => ASSIST_WORD.to_string(),
        (false, Some(speed)) => speed,
        (false, None) => String::new(),
    }
}

/// The HUD shield icon's size (logical px).
const SHIELD_ICON_PX: i32 = 7;

/// The ASSIST badge for `assist` on a black plate, the plate's top left
/// at `at`, with `ASSIST` if `word`; the plate's rect.
pub(crate) fn draw_assist_badge(
    canvas: &mut Canvas,
    assist: Assist,
    word: bool,
    at: (i32, i32),
    area: Rect,
) -> Rect {
    let (w, h) = badge_size(assist, word);
    let plate = Rect::new(at.0, at.1, w, h);
    fill(canvas, plate, area, master::BLACK);
    #[cfg(test)]
    log::with(|log| {
        log.boxes.push(plate);
        log.cuts.push(plate);
    });
    let tag = draw_assist_tag(canvas, (at.0 + 1, at.1 + (h - TAG.1) / 2), area);
    let mut x = tag.x + tag.w + BADGE_GAP;
    let text = badge_text(assist, word);
    if !text.is_empty() {
        let y = at.1 + (h - pixelfont::GLYPH_HEIGHT) / 2;
        let rect = label(canvas, &text, (x, y), master::SKY, Small::Assist);
        x = rect.x + rect.w + BADGE_GAP;
    }
    if assist.shield {
        let icon = &crate::sprites::hibit_cast::SHIELD_ICON[0];
        let y = at.1 + (h - SHIELD_ICON_PX) / 2;
        draw_hud_icon(canvas, icon, (x, y), &cast_ramps::POD_SHIELD, area);
    }
    plate
}
