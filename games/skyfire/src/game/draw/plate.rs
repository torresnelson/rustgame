//! The long boss on the field's top (round sixteen, 2.2,
//! `plans/claude/skyfire-round16.md`): the boss plate and the phase
//! callouts.
//!
//! - **The plate.** Row one is the boss's name (small) and its health
//!   bar, as before, with its clock at the top right (`0:12`, scale 2):
//!   a zone boss's phase clock, or a warden's (or leg boss's) time
//!   before it escapes. Row two, a zone boss's only, is `PHASE 2/3` and
//!   the attack (`STREAM`), gold through a phase break, where it names
//!   the attack that comes next. Escaping, row two says `ESCAPING`.
//! - **A warden's plate is smaller**: `WARDEN` and a short bar, one
//!   row, no phases.
//! - **Callouts.** A phase that paid a NO-HIT bonus (a warden's: from
//!   round seventeen a zone boss's NO-HIT is one prize for the fight,
//!   told by the lamp and the tally) pops `NO-HIT` and its bonus at the
//!   boss; a phase whose clock ran out pops `TIME UP`.
//!
//! - **A champion** (round sixteen phase 4, the boss challenge beacon):
//!   row one says `CHAMPION` in the zone boss's place, and row two ends,
//!   right, with the champion mark and its tint's name (`EMBER`, `QUICK`,
//!   `GILT`) in the tint's colour: the word and the mark's shape carry
//!   it, never the colour alone.
//!
//! - **Armour and the NO-HIT lamp** (round seventeen, 2.1). A zone
//!   boss's row one says its armour in the name's place, an armour pip
//!   and `ARMOUR 14S`: the word small, as a bar's name, the time at 1.5x
//!   (`text15`, round seventeen phase 3: 16 CSS px upright), a fact of
//!   the fight read at its start, so never as big as the scale-2 clock
//!   it could be taken for; the lamp
//!   stands between the bar and the clock, lit until the first hit or
//!   bomb. The row two words (`PHASE 2/3`, the champion's tint) already
//!   say which boss it is.
//!
//! Every word here is outlined (it sits on the starfield) and stays
//! above [`PLATE_FOOT`], so it never covers the boss (whose hull tops
//! out lower) or the ship's path.

use super::*;
pub use crate::game::banners::PhasePop;
use crate::palette::mark_ramps;
use crate::sprites::hibit_r17::{CROWN, armour_pips, champion_crown, no_hit_lamp};
use sandbox_ui::pixel::ramp::Inks;
use skyfire_core::{PhaseEnd, Tint};

/// The clock's right edge, this far in from the field's right edge.
pub const CLOCK_RIGHT: i32 = 8;
/// The clock's top (field y): a scale-2 value beside the bar's row.
pub const CLOCK_Y: i32 = 1;
/// The phase row's top (field y), under the health bar.
pub const PHASE_ROW_Y: i32 = 16;
/// The plate's foot (field y): nothing of it draws lower. The highest
/// boss hull top at its height is 32 (`BOSS_Y` 52 less half a LANCER).
pub const PLATE_FOOT: i32 = 31;
/// A clock under this many steps (5 s) turns red and blinks...
pub const CLOCK_LOW: u32 = 300;
/// ...on and off this many steps each: two blinks a second, under
/// WCAG 2.3.1's three flashes.
pub const CLOCK_BLINK: u64 = 15;
/// A warden's health bar is this wide: under two thirds of a zone
/// boss's, so the smaller plate says "small boss" before the name is
/// read.
pub const WARDEN_BAR_W: i32 = 72;
/// A warden's name on its plate and its warning banner.
pub const WARDEN_WORD: &str = "WARDEN";
/// A warden's warning plate is this wide (a boss's spans the field).
pub const WARDEN_BAND_W: i32 = 136;
/// The words a callout and the plate say.
pub const NO_HIT_WORD: &str = "NO-HIT";
pub const TIME_UP_WORD: &str = "TIME UP";
pub const ESCAPING_WORD: &str = "ESCAPING";
/// The small word before the phase count.
pub const PHASE_WORD: &str = "PHASE";
pub use crate::game::banners::PHASE_POP_STEPS;
/// ...this many px over its life.
pub const PHASE_POP_RISE: i32 = 10;
/// A callout's centre is never higher than this (field y): under the
/// plate's rows.
pub const PHASE_POP_TOP: i32 = PLATE_FOOT + 10;
/// A callout starts this far under the boss's centre: on the clear sky
/// under its hull (the tallest hull reaches 20 px down), not over its
/// busy plates, and far above the ship.
pub const PHASE_POP_BELOW: i32 = 34;
/// The ESCAPED banner's second line, by the share of the boss destroyed
/// in tenths (round seventeen, 2.2: an escape pays that share): `70%
/// PAID`.
pub fn escaped_line(tenths: u8) -> &'static str {
    const PERCENT: [&str; 11] = [
        "0% PAID",
        "10% PAID",
        "20% PAID",
        "30% PAID",
        "40% PAID",
        "50% PAID",
        "60% PAID",
        "70% PAID",
        "80% PAID",
        "90% PAID",
        "100% PAID",
    ];
    PERCENT[usize::from(tenths.min(10))]
}

/// A share in tenths as the tally says it: `70%`.
pub fn share_text(tenths: u8) -> String {
    format!("{}%", u32::from(tenths.min(10)) * 10)
}

/// A zone boss's escape as the gate panel says it (round seventeen
/// phase 2: the escape goes straight to the gate, where neither the
/// ESCAPED banner nor the tally box reads): `ESCAPED 70%`, then the pay
/// `+3500` in gold.
pub fn gate_escape_words(tenths: u8, points: u64) -> (String, String) {
    (
        format!("ESCAPED {}", share_text(tenths)),
        format!("+{points}"),
    )
}

/// The word before the armour time.
pub const ARMOUR_WORD: &str = "ARMOUR";

/// A zone boss's armour in words, `ARMOUR 14S`: its cap's least fight
/// time in whole seconds, rounded up (row one draws the word small and
/// [`armour_time`] at 1.5x).
#[cfg(test)]
pub fn armour_text(steps: u32) -> String {
    format!("{ARMOUR_WORD} {}", armour_time(steps))
}

/// The armour's time alone, drawn at 1.5x after the small word: `14S`.
pub fn armour_time(steps: u32) -> String {
    format!("{}S", steps.div_ceil(60))
}

/// The px between the armour's word and its time.
pub const ARMOUR_GAP: i32 = 4;

/// Art's size in logical px at the render scale (rounded up).
fn logical(art: &RampSprite<'_>) -> (i32, i32) {
    let (w, h) = art.size();
    let k = RENDER_SCALE;
    ((w + k - 1) / k, (h + k - 1) / k)
}

/// The gap between the lamp and the clock, and the bar and the lamp.
pub const LAMP_GAP: i32 = 4;
/// Row one's middle (field y): the bar's, the lamp's and the pip's.
const ROW_ONE_MID: i32 = 7;

/// Where the NO-HIT lamp stands on a zone boss's plate (field px from
/// the field's top left): just left of the clock's slot, centred on the
/// bar's row. The slot is kept while the clock is off (the boss coming
/// down, a phase break), so the lamp never moves.
pub fn lamp_rect(width: i32) -> Rect {
    let (w, h) = logical(&no_hit_lamp(true));
    let right = width - CLOCK_RIGHT - clock_width() - LAMP_GAP;
    Rect::new(right - w, (ROW_ONE_MID - h / 2).max(0), w, h)
}

/// Where row one's armour stands (field px): the pip, then the small
/// word, then the time at 1.5x, their feet on one line.
pub fn armour_span(steps: u32) -> (Rect, Rect, Rect) {
    let (pw, ph) = logical(&armour_pips());
    let pip = Rect::new(6, (ROW_ONE_MID - ph / 2).max(0), pw, ph);
    let (w, h) = pixelfont::text_size(ARMOUR_WORD, 1);
    let (tw, th) = text15::size(&armour_time(steps));
    let foot = ROW_ONE_MID + th / 2;
    let word = Rect::new(pip.x + pw + 2, foot - h, w, h);
    let time = Rect::new(word.x + w + ARMOUR_GAP, foot - th, tw, th);
    (pip, word, time)
}

/// [`armour_span`] as drawn on `canvas`: in the retro 8-bit look the
/// time is at its scale 2 stand-in (`retro8::screens::mid_scale`), its
/// top on the clock's row and the word on the bar's name row, as the
/// clock on the right and a name on the left stand.
pub fn armour_span_on(canvas: &Canvas, steps: u32) -> (Rect, Rect, Rect) {
    let (pip, word, time) = armour_span(steps);
    if !retro8::on(canvas) {
        return (pip, word, time);
    }
    let word = Rect::new(word.x, 4, word.w, word.h);
    let (tw, th) = text15::size_on(canvas, &armour_time(steps));
    let time = Rect::new(word.x + word.w + ARMOUR_GAP, CLOCK_Y, tw, th);
    (pip, word, time)
}

/// A champion zone boss's name on its plate, in the zone boss's place.
pub const CHAMPION_WORD: &str = "CHAMPION";

/// A champion's WARNING second line: its tint and the word.
pub fn champion_line(tint: Tint) -> &'static str {
    match tint {
        Tint::Ember => "EMBER CHAMPION",
        Tint::Quick => "QUICK CHAMPION",
        Tint::Gilt => "GILT CHAMPION",
    }
}

/// The champion mark's colours, dark band and light points: the tint's
/// crown inks (`mark_ramps::crown`), or orchid and magenta (the map's
/// boss colour) before a tint is known.
pub fn mark_inks(tint: Option<Tint>) -> (Rgb, Rgb) {
    tint.map_or(
        (master::MAGENTA, master::ORCHID),
        crate::palette::mark_ramps::crown,
    )
}

/// [`mark_inks`] as drawn on `canvas`: master colours by tint in the
/// retro 8-bit look (`palette::retro8::screens::tint_inks`).
pub fn mark_inks_on(canvas: &Canvas, tint: Option<Tint>) -> (Rgb, Rgb) {
    match tint {
        Some(tint) if retro8::on(canvas) => crate::palette::retro8::screens::tint_inks(tint),
        _ => mark_inks(tint),
    }
}

/// The champion mark's footprint with its black plate (logical px): the
/// hi-bit crown (`sprites::hibit_r17::CROWN`, 22 x 14 fine) keyed one
/// fine px round, 24 x 16 fine.
pub const MARK_SIZE: (i32, i32) = (
    (CROWN[0].len() as i32 + 2) / RENDER_SCALE,
    (CROWN.len() as i32 + 2) / RENDER_SCALE,
);

/// Draw the champion mark with its plate's top left at `at` (logical),
/// at `scale` (1 or 2); the rect it covers. The crown wears its tint's
/// ramp (`mark_ramps::crown_inks`), keyed on its black plate; `dim`
/// draws a slate rim (as the map rims a closed plate's icon) round a
/// dusk crown, the old dim mark's colours: a champion that may come,
/// not one that will.
pub(crate) fn draw_champion_mark(
    canvas: &mut Canvas,
    at: (i32, i32),
    (tint, scale, dim): (Option<Tint>, i32, bool),
    area: Rect,
) -> Rect {
    let rect = Rect::new(at.0, at.1, MARK_SIZE.0 * scale, MARK_SIZE.1 * scale);
    if retro8::on(canvas) {
        retro8::screens::champion_mark(canvas, rect, (tint, scale, dim), area);
        #[cfg(test)]
        log::with(|log| log.champions.push((rect, dim)));
        return rect;
    }
    fill(canvas, rect, area, master::BLACK);
    let k = canvas.scale();
    let art = champion_crown();
    let look = Look::scaled(scale);
    let fine = (at.0 * k + scale, at.1 * k + scale);
    if dim {
        art.keyline(canvas, fine, master::SLATE, look, area);
        art.draw(canvas, fine, &[[master::DUSK; 8]; 3], look, area);
    } else {
        let inks = mark_ramps::crown_inks(tint);
        art.draw_keyed(canvas, fine, &inks, look, crate::palette::KEYLINE, area);
    }
    #[cfg(test)]
    log::with(|log| log.champions.push((rect, dim)));
    rect
}

/// What row two says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// None (a warden, a one-phase boss).
    Empty,
    /// The phase in play of how many, and its attack; `breaking`: in
    /// the break before it.
    Phase {
        phase: u8,
        phases: u8,
        attack: &'static str,
        breaking: bool,
    },
    /// Climbing away.
    Escaping,
}

/// Everything the boss plate shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plate {
    pub name: &'static str,
    /// Hit points left and in all.
    pub hp: (u32, u32),
    /// Steps on its clock, if it has one now.
    pub clock: Option<u32>,
    pub warden: bool,
    pub row: Row,
    /// A champion's tint: its mark and name end row two.
    pub champion: Option<Tint>,
    /// A zone boss's armour, its cap's least fight time in steps: row
    /// one says it (`ARMOUR 14S`) in the name's place.
    pub armour: Option<u32>,
    /// A zone boss's NO-HIT lamp: lit, or out.
    pub lamp: Option<bool>,
}

/// `steps` as a clock, `M:SS`, rounded up (a phase with 1 step left
/// still says `0:01`).
pub fn clock_text(steps: u32) -> String {
    let seconds = steps.div_ceil(60);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The clock's colour at `step`, or `None` while it blinks off: white,
/// red and blinking under [`CLOCK_LOW`].
pub fn clock_color(steps: u32, step: u64) -> Option<Rgb> {
    if steps >= CLOCK_LOW {
        Some(WHITE)
    } else if (step / CLOCK_BLINK).is_multiple_of(2) {
        Some(master::SCARLET)
    } else {
        None
    }
}

/// The widest clock (`9:59` is as wide as any `M:SS`), at scale 2.
pub fn clock_width() -> i32 {
    pixelfont::text_size("0:00", 2).0
}

/// Text from its top left, outlined in black on `area`, noted.
pub(crate) fn outlined_left(
    canvas: &mut Canvas,
    text: &str,
    (x, y): (i32, i32),
    color: Rgb,
    size: impl Into<Size>,
    area: Rect,
) -> Rect {
    let size = size.into();
    let (w, h) = pixelfont::text_size(text, size.scale());
    outlined(
        canvas,
        text,
        (x + w / 2, y + h / 2),
        color,
        master::BLACK,
        size,
        area,
    )
}

/// The health bar's left and right ends (field x from the field's
/// left): after the name, to the clock (or the field's edge); a
/// warden's [`WARDEN_BAR_W`] long.
// (The hi-bit look's layout, checked by the tests; drawing goes
// through `bar_span_on`.)
#[cfg(test)]
pub fn bar_span(plate: &Plate, width: i32) -> (i32, i32) {
    bar_span_after(plate, width, armour_span)
}

/// `bar_span` as drawn on `canvas` (the armour's time is wider in the
/// retro 8-bit look: [`armour_span_on`]).
pub fn bar_span_on(canvas: &Canvas, plate: &Plate, width: i32) -> (i32, i32) {
    bar_span_after(plate, width, |steps| armour_span_on(canvas, steps))
}

/// `bar_span` with row one's armour laid out by `armour`.
fn bar_span_after(
    plate: &Plate,
    width: i32,
    armour: impl Fn(u32) -> (Rect, Rect, Rect),
) -> (i32, i32) {
    let name_right = match plate.armour {
        Some(steps) => {
            let (_, _, time) = armour(steps);
            time.x + time.w
        }
        None => 6 + pixelfont::text_size(plate.name, 1).0,
    };
    let left = (name_right + 3).max(56);
    let right = if plate.warden {
        left + WARDEN_BAR_W
    } else if plate.lamp.is_some() {
        lamp_rect(width).x - LAMP_GAP
    } else if plate.clock.is_some() {
        width - CLOCK_RIGHT - clock_width() - 6
    } else {
        width - 8
    };
    (left, right)
}

/// Draw `plate` on the field `area` at `step`.
pub fn draw_plate(canvas: &mut Canvas, area: Rect, plate: &Plate, step: u64) {
    let span = bar_span_on(canvas, plate, area.w);
    // A zone boss's row one names its armour, not the boss.
    let name = if plate.armour.is_some() {
        ""
    } else {
        plate.name
    };
    Game::draw_bar_span(
        canvas,
        area,
        name,
        plate.hp,
        (master::RED, master::SALMON),
        span,
    );
    if let Some(steps) = plate.armour {
        draw_armour(canvas, area, steps);
    }
    if let Some(lit) = plate.lamp {
        draw_lamp(canvas, area, lit);
    }
    if let Some(steps) = plate.clock
        && let Some(color) = clock_color(steps, step)
    {
        let text = clock_text(steps);
        let (w, _) = pixelfont::text_size(&text, 2);
        let x = area.x + area.w - CLOCK_RIGHT - w;
        outlined_left(canvas, &text, (x, area.y + CLOCK_Y), color, 2, area);
    }
    let y = area.y + PHASE_ROW_Y;
    match plate.row {
        Row::Empty => {}
        Row::Escaping => {
            outlined_left(
                canvas,
                ESCAPING_WORD,
                (area.x + 6, y),
                master::SCARLET,
                2,
                area,
            );
        }
        Row::Phase {
            phase,
            phases,
            attack,
            breaking,
        } => {
            // PHASE small, as the bar's name; the count and the attack
            // big. Gold through a break: the attack named comes next.
            let (count, call) = if breaking {
                (GOLD, GOLD)
            } else {
                (WHITE, master::SALMON)
            };
            let word = outlined_left(
                canvas,
                PHASE_WORD,
                (area.x + 6, y + 7),
                WHITE,
                Small::Label,
                area,
            );
            let at = (word.x + word.w + 4, y);
            let count = outlined_left(canvas, &format!("{phase}/{phases}"), at, count, 2, area);
            let at = (count.x + count.w + 10, y);
            outlined_left(canvas, attack, at, call, 2, area);
        }
    }
    if let Some(tint) = plate.champion {
        draw_tint(canvas, area, tint);
    }
}

/// Art drawn with its top left at field px `rect`'s, on a black plate
/// 1 px round (it sits on the starfield), with its keyline.
fn plated(canvas: &mut Canvas, area: Rect, art: &RampSprite<'_>, inks: &Inks, rect: Rect) -> Rect {
    if retro8::on(canvas) {
        return retro8::screens::plated(canvas, area, art.rows, rect);
    }
    let at = Rect::new(area.x + rect.x, area.y + rect.y, rect.w, rect.h);
    let back = Rect::new(at.x - 1, at.y - 1, at.w + 2, at.h + 2);
    fill(canvas, back, area, master::BLACK);
    let k = canvas.scale();
    art.draw_keyed(
        canvas,
        (at.x * k, at.y * k),
        inks,
        Look::PLAIN,
        crate::palette::KEYLINE,
        area,
    );
    at
}

/// Row one's armour: the pip and `ARMOUR 14S`.
fn draw_armour(canvas: &mut Canvas, area: Rect, steps: u32) {
    let (pip, word, time) = armour_span_on(canvas, steps);
    let _drawn = plated(canvas, area, &armour_pips(), &mark_ramps::ARMOUR_PIP, pip);
    #[cfg(test)]
    log::with(|log| log.pips.push(_drawn));
    let at = (area.x + word.x, area.y + word.y);
    outlined_left(canvas, ARMOUR_WORD, at, WHITE, Small::Label, area);
    let at = (area.x + time.x, area.y + time.y);
    text15::outlined_left(canvas, &armour_time(steps), at, WHITE, area);
}

/// The NO-HIT lamp, lit or out.
fn draw_lamp(canvas: &mut Canvas, area: Rect, lit: bool) {
    let rect = lamp_rect(area.w);
    let _drawn = plated(
        canvas,
        area,
        &no_hit_lamp(lit),
        &mark_ramps::NO_HIT_LAMP,
        rect,
    );
    #[cfg(test)]
    log::with(|log| log.lamps.push((_drawn, lit)));
}

/// Where a champion's mark and tint name stand on row two (field px
/// from the field's top left): the mark's plate, then the name, flush
/// with the clock's right edge.
pub fn tint_span(tint: Tint, width: i32) -> (Rect, Rect) {
    let (w, h) = pixelfont::text_size(tint.name(), 2);
    let right = width - CLOCK_RIGHT;
    let name = Rect::new(right - w, PHASE_ROW_Y, w, h);
    let (mw, mh) = MARK_SIZE;
    let mark = Rect::new(name.x - 4 - mw, PHASE_ROW_Y + (h - mh) / 2, mw, mh);
    (mark, name)
}

/// A champion's mark and tint name at row two's right end.
fn draw_tint(canvas: &mut Canvas, area: Rect, tint: Tint) {
    let (mark, name) = tint_span(tint, area.w);
    draw_champion_mark(
        canvas,
        (area.x + mark.x, area.y + mark.y),
        (Some(tint), 1, false),
        area,
    );
    let (_, light) = mark_inks_on(canvas, Some(tint));
    let at = (area.x + name.x, area.y + name.y);
    outlined_left(canvas, tint.name(), at, light, 2, area);
}

/// Where a phase callout's words stand at `age` (canvas px): its word,
/// then the bonus (if any) under it.
pub fn pop_at(end: &PhaseEnd, age: u64, layout: &Layout) -> (i32, i32) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas((end.x, end.y));
    let rise = PHASE_POP_RISE * age.min(PHASE_POP_STEPS) as i32 / PHASE_POP_STEPS as i32;
    (x, (y + PHASE_POP_BELOW - rise).max(area.y + PHASE_POP_TOP))
}

/// A phase callout's word and colour: `NO-HIT` gold (a phase that paid
/// for it: a warden's), `TIME UP` salmon; none for a phase that ended
/// plainly.
pub fn pop_word(end: &PhaseEnd) -> Option<(&'static str, Rgb)> {
    if end.no_hit && end.bonus > 0 {
        Some((NO_HIT_WORD, GOLD))
    } else if end.timed_out {
        Some((TIME_UP_WORD, master::SALMON))
    } else {
        None
    }
}

/// A callout's word and bonus span this far above and below their
/// centres (half a scale-2 line, and a px to spare).
const POP_HALF: i32 = 8;

/// Draw the phase callouts still up at `step`, clear of `band` (the
/// banner up, canvas px): a callout that would cross it stands under it
/// (a NO-HIT bonus can bring EXTRA SHIP at once).
pub fn draw_pops(
    canvas: &mut Canvas,
    layout: &Layout,
    pops: &[PhasePop],
    step: u64,
    band: Option<Rect>,
) {
    let area = layout.field_rect();
    for pop in pops {
        let age = step.saturating_sub(pop.step);
        let Some((word, color)) = pop_word(&pop.end).filter(|_| age < PHASE_POP_STEPS) else {
            continue;
        };
        let (x, mut y) = pop_at(&pop.end, age, layout);
        let foot = y + if pop.end.bonus > 0 { 16 } else { 0 };
        if let Some(band) = band
            && y - POP_HALF < band.y + band.h
            && foot + POP_HALF > band.y
        {
            y = band.y + band.h + POP_HALF;
        }
        let at = inside_walls(word, 2, (x, y), area);
        outlined(canvas, word, at, color, master::BLACK, 2, area);
        if pop.end.bonus > 0 {
            let bonus = format!("+{}", pop.end.bonus);
            let at = inside_walls(&bonus, 2, (x, y + 16), area);
            outlined(canvas, &bonus, at, GOLD, master::BLACK, 2, area);
        }
    }
}

impl Game {
    /// The boss plate now, if a boss is up (and the pause box is not).
    pub fn boss_plate(&self) -> Option<Plate> {
        let boss = self.field.boss.as_ref()?;
        let warden = boss.warden.is_some();
        let zone_boss = self.field.is_final() && !warden;
        let champion = boss.champion.filter(|_| zone_boss);
        let name = if warden {
            WARDEN_WORD
        } else if champion.is_some() {
            CHAMPION_WORD
        } else if zone_boss {
            "ZONE BOSS"
        } else {
            boss.label()
        };
        let clock = if boss.leaving || boss.entering() {
            None
        } else if zone_boss {
            boss.phase_left()
        } else {
            self.field.boss_steps_left()
        };
        // Round seventeen: a zone boss's armour and lamp.
        let armour = (zone_boss && boss.armour_steps() > 0).then(|| boss.armour_steps());
        let lamp = zone_boss.then(|| boss.no_hit_lit());
        let row = if boss.leaving {
            Row::Escaping
        } else if warden || boss.phases() < 2 {
            Row::Empty
        } else {
            Row::Phase {
                phase: boss.phase,
                phases: boss.phases(),
                attack: boss.phase_attack().name(),
                breaking: boss.breaking > 0,
            }
        };
        Some(Plate {
            name,
            hp: (boss.hp, boss.max_hp),
            clock,
            warden,
            row,
            champion,
            armour,
            lamp,
        })
    }

    /// A warden is coming (its warning) or up: the boss up is a warden,
    /// or, before it comes, the leg is not the zone's last (legs A to C
    /// end with a warden, round sixteen 2.2).
    pub fn warden_coming(&self) -> bool {
        match self.field.boss.as_ref() {
            Some(boss) => boss.warden.is_some(),
            None => !self.field.is_final(),
        }
    }

    /// The words a banner shows for `text`: a warden's WARNING says
    /// WARDEN.
    pub fn banner_text<'a>(&self, text: &'a str) -> &'a str {
        if text == "WARNING" && self.warden_coming() {
            WARDEN_WORD
        } else if let Some(formed) = super::synergy::from_banner(text) {
            formed.name()
        } else {
            text
        }
    }
}
