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
//! - **Callouts.** A phase cleared with no hit pops `NO-HIT` and its
//!   bonus at the boss; a phase whose clock ran out pops `TIME UP`.
//!
//! Every word here is outlined (it sits on the starfield) and stays
//! above [`PLATE_FOOT`], so it never covers the boss (whose hull tops
//! out lower) or the ship's path.

use super::*;
pub use crate::game::banners::PhasePop;
use skyfire_core::PhaseEnd;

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
/// The second line under an ESCAPED banner: a zone boss leaves nothing
/// (decision 4), a warden only its pod.
pub const ESCAPED_ZONE_BOSS: &str = "NO REWARD";
pub const ESCAPED_WARDEN: &str = "NO POINTS";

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
fn outlined_left(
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
pub fn bar_span(plate: &Plate, width: i32) -> (i32, i32) {
    let (name_w, _) = pixelfont::text_size(plate.name, 1);
    let left = (6 + name_w + 3).max(56);
    let right = if plate.warden {
        left + WARDEN_BAR_W
    } else if plate.clock.is_some() {
        width - CLOCK_RIGHT - clock_width() - 6
    } else {
        width - 8
    };
    (left, right)
}

/// Draw `plate` on the field `area` at `step`.
pub fn draw_plate(canvas: &mut Canvas, area: Rect, plate: &Plate, step: u64) {
    let span = bar_span(plate, area.w);
    Game::draw_bar_span(
        canvas,
        area,
        plate.name,
        plate.hp,
        (master::RED, master::SALMON),
        span,
    );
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
}

/// Where a phase callout's words stand at `age` (canvas px): its word,
/// then the bonus (if any) under it.
pub fn pop_at(end: &PhaseEnd, age: u64, layout: &Layout) -> (i32, i32) {
    let area = layout.field_rect();
    let (x, y) = layout.to_canvas((end.x, end.y));
    let rise = PHASE_POP_RISE * age.min(PHASE_POP_STEPS) as i32 / PHASE_POP_STEPS as i32;
    (x, (y + PHASE_POP_BELOW - rise).max(area.y + PHASE_POP_TOP))
}

/// A phase callout's word and colour: `NO-HIT` gold, `TIME UP` salmon;
/// none for a phase that ended plainly.
pub fn pop_word(end: &PhaseEnd) -> Option<(&'static str, Rgb)> {
    if end.no_hit {
        Some((NO_HIT_WORD, GOLD))
    } else if end.timed_out {
        Some((TIME_UP_WORD, master::SALMON))
    } else {
        None
    }
}

/// Draw the phase callouts still up at `step`.
pub fn draw_pops(canvas: &mut Canvas, layout: &Layout, pops: &[PhasePop], step: u64) {
    let area = layout.field_rect();
    for pop in pops {
        let age = step.saturating_sub(pop.step);
        let Some((word, color)) = pop_word(&pop.end).filter(|_| age < PHASE_POP_STEPS) else {
            continue;
        };
        let (x, y) = pop_at(&pop.end, age, layout);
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
        #[cfg(test)]
        if let Some(plate) = shown::get() {
            return Some(plate);
        }
        let warden = boss.warden.is_some();
        let zone_boss = self.field.is_final() && !warden;
        let name = if warden {
            WARDEN_WORD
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
        } else {
            text
        }
    }
}

/// A plate the tests show in place of the boss's: the phase 0 core has
/// one phase and no phase clock, so screenshots of a three-phase fight
/// set it here ([`shown::with`]).
#[cfg(test)]
pub mod shown {
    use super::Plate;
    use std::cell::Cell;

    thread_local! {
        static PLATE: Cell<Option<Plate>> = const { Cell::new(None) };
    }

    pub fn get() -> Option<Plate> {
        PLATE.with(Cell::get)
    }

    /// Run `draw` with `plate` shown for any boss up.
    pub fn with<T>(plate: Plate, draw: impl FnOnce() -> T) -> T {
        PLATE.with(|p| p.set(Some(plate)));
        let out = draw();
        PLATE.with(|p| p.set(None));
        out
    }
}
