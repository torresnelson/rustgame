//! Banners on time (`plans/claude/ui/skyfire-banners.md`, decision 1 A):
//! one live banner and a waiting list. Every message has a [`Rank`]
//! (survive, act, progress, record) and an [`Expiry`] (when it stops
//! being true). The waiting message shown next is the highest rank,
//! equals first in, first out; a waiting message whose moment has passed
//! is dropped, never shown late. A live banner is replaced by a higher
//! rank only once read, and ends once read when its moment passes.
//! `WARNING` and `SHIP DOWN` interrupt any lower banner once it has
//! opened, and a banner they cut before its read comes back in full
//! after them. Among alerts, `SURGE` (what comes in a second) cuts
//! `SHIP DOWN` (what just happened, already shown on the ship and in the
//! lives) once that has opened: the warning has a short moment and must
//! never wait it out (round seventeen phase 3). In a fight the clock waits while an enemy covers the
//! words, up to `CROSSED_MAX`. Records waiting together share one plate.
//!
//! The rules see the game only through [`Now`], so they are tested
//! without a `Game`.

use skyfire_core::{Family, Item, Leg, PhaseEnd, SurgeEnd};

/// A banner shows this many steps (2 s), plus any time its words were
/// crossed.
pub const BANNER_STEPS: u64 = 120;
/// A banner's band opens out to the field's width over this many steps;
/// its words show once it is open.
pub const GROW: u64 = 8;
/// A banner is read this many steps after it has opened: 1 s for one
/// line, 1.5 s for two (about four words a second, silent reading, plus
/// a glance away from the ship; a banner is one to five words).
pub const READ_STEPS: u64 = 60;
pub const READ_STEPS_TWO: u64 = 90;
/// An alert replaces a lower banner this many steps after that one came
/// (once it has opened).
pub const ALERT_AFTER: u64 = GROW;
/// In a fight, a banner's clock waits while an enemy covers its words,
/// up to this many steps (1 s) in all.
pub const CROSSED_MAX: u64 = 60;
/// `SHIP DOWN` still waiting this many steps (1.5 s) after the crash is
/// old news: dropped.
pub const SHIP_DOWN_FRESH: u64 = 90;
/// A chain hint still waiting this long (5 s) has missed its lull.
pub const CHAIN_HINT_FRESH: u64 = 300;
/// A merged records plate's second line starts with this.
pub const MORE_MARK: &str = "+ ";

/// How much a message matters now, lowest first: record, news, a prompt
/// to act, a change of place, an alert.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Record,
    News,
    Prompt,
    Place,
    Alert,
}

/// When a message stops being true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expiry {
    /// While the boss's warning lasts.
    WarningLeg,
    /// For this many steps after it was asked.
    Steps(u64),
    /// While the route's cards are up.
    Route,
    /// While a dock or a salvage is open.
    DockOrSalvage,
    /// While a dock is open.
    Dock,
    /// While the run is on this run leg (zone 3 leg A is 9).
    RunSector(u32),
    /// While the run is in this zone.
    Lap(u32),
    /// While this item is held (a passive kept, or the active).
    Held(Item),
    /// While the gun is of this family.
    Family(Family),
    /// While the gun is of any other family.
    NotFamily(Family),
    /// Always true.
    Never,
}

/// What the rules need to know of the game this step.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub step: u64,
    pub leg: Leg,
    pub run_sector: u32,
    pub lap: u32,
    pub family: Family,
    /// The passives held, and the active.
    pub items: &'a [Item],
    pub active: Option<Item>,
    /// An enemy covers the live banner's words (in a fight).
    pub crossed: bool,
    /// The sector's tally box is up under the banner: a plate of two
    /// lines (an item, merged records) would run into it, so it waits.
    pub tally: bool,
}

impl Expiry {
    /// Whether a message with this expiry, asked at step `asked`, is
    /// still true `now`.
    pub fn holds(self, asked: u64, now: &Now) -> bool {
        match self {
            Expiry::WarningLeg => matches!(now.leg, Leg::Warning(_)),
            Expiry::Steps(steps) => now.step <= asked + steps,
            Expiry::Route => matches!(now.leg, Leg::Route(_)),
            Expiry::DockOrSalvage => matches!(now.leg, Leg::Dock(_) | Leg::Salvage),
            Expiry::Dock => matches!(now.leg, Leg::Dock(_)),
            Expiry::RunSector(sector) => now.run_sector == sector,
            Expiry::Lap(lap) => now.lap == lap,
            Expiry::Held(item) => now.items.contains(&item) || now.active == Some(item),
            Expiry::Family(family) => now.family == family,
            Expiry::NotFamily(family) => now.family != family,
            Expiry::Never => true,
        }
    }
}

/// A message for the banner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub rank: Rank,
    pub expiry: Expiry,
    /// The step it was asked.
    pub asked: u64,
    /// Its lines: 2 for a sector's name (with its station), an item
    /// (with what it does) and merged records.
    pub lines: u8,
}

impl Message {
    pub fn new(text: impl Into<String>, rank: Rank, expiry: Expiry, asked: u64) -> Self {
        Self {
            text: text.into(),
            rank,
            expiry,
            asked,
            lines: 1,
        }
    }

    /// The same, on two lines.
    pub fn two_lines(mut self) -> Self {
        self.lines = 2;
        self
    }
}

/// The banner up now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    pub message: Message,
    /// The step it came.
    pub shown: u64,
    /// Steps its clock has waited for crossed words.
    pub held: u64,
    /// The second line of merged records (`+ NEW BEST`, `+ 2 MORE`).
    pub more: Option<String>,
}

impl Live {
    /// The step it ends.
    pub fn until(&self) -> u64 {
        self.shown + BANNER_STEPS + self.held
    }

    /// Steps it has been up, its waits for crossed words left out.
    pub fn clock(&self, step: u64) -> u64 {
        step.saturating_sub(self.shown + self.held)
    }

    /// Steps it has been up, for its band's opening.
    pub fn age(&self, step: u64) -> u64 {
        step.saturating_sub(self.shown)
    }

    /// It has been up long enough to read.
    pub fn read(&self, step: u64) -> bool {
        let read = match self.message.lines.max(u8::from(self.more.is_some()) + 1) {
            1 => READ_STEPS,
            _ => READ_STEPS_TWO,
        };
        self.clock(step) >= GROW + read
    }

    /// Still true `now`. A time limit (`SHIP DOWN`, a chain hint) only
    /// bounds the wait: once up, such a banner runs its time.
    fn holds(&self, now: &Now) -> bool {
        matches!(self.message.expiry, Expiry::Steps(_))
            || self.message.expiry.holds(self.message.asked, now)
    }
}

/// What became of a message asked, for the probes.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub asked: u64,
    /// The step it first showed (on its own plate or merged).
    pub shown: Option<u64>,
    pub dropped: bool,
    /// It showed merged under another record.
    pub merged: bool,
    /// It showed as a row of the tally.
    pub tally: bool,
}

/// The live banner and the messages waiting for it.
#[derive(Clone, Debug, Default)]
pub struct Banners {
    pub live: Option<Live>,
    pub waiting: Vec<Message>,
    /// Interrupted banners that came back (for the probes).
    pub resumed: u32,
    /// Boss phases that ended with something to say (a paid NO-HIT, TIME UP),
    /// popped at the boss for [`PHASE_POP_STEPS`] (round sixteen): not
    /// banners, so they never wait or cut one.
    pub phase_pops: Vec<PhasePop>,
    /// SURGE windows that closed (`Field::take_surge_ends`), their pot
    /// popped where the surge's strip stood for [`SURGE_POP_STEPS`]
    /// (round seventeen phase 2): not banners either.
    pub surge_pops: Vec<SurgePop>,
    #[cfg(test)]
    pub log: Vec<Said>,
}

/// The SURGE warning's banner (round seventeen, 2.4), on the WARNING
/// plate: a fight's alert.
pub const SURGE_WORD: &str = "SURGE";

/// A surge's pot pop shows this many steps (1.5 s), rising.
pub const SURGE_POP_STEPS: u64 = 90;

/// A surge's pot pop: the window that closed and the step it did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurgePop {
    pub end: SurgeEnd,
    pub step: u64,
}

/// A phase callout shows this many steps (1.5 s), rising.
pub const PHASE_POP_STEPS: u64 = 90;

/// A phase callout: a phase that ended and the step it did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PhasePop {
    pub end: PhaseEnd,
    pub step: u64,
}

impl Banners {
    /// The boss phases that ended this step (`Field::take_phases`):
    /// those whose NO-HIT paid (a warden's; round seventeen pays a zone
    /// boss's once, for the fight) or that timed out pop at the boss;
    /// callouts
    /// older than [`PHASE_POP_STEPS`] go.
    pub fn phase_ended(&mut self, ends: &[PhaseEnd], step: u64) {
        self.phase_pops
            .retain(|pop| step < pop.step + PHASE_POP_STEPS);
        let said = ends
            .iter()
            .filter(|end| (end.no_hit && end.bonus > 0) || end.timed_out);
        self.phase_pops
            .extend(said.map(|&end| PhasePop { end, step }));
    }

    /// The surges that closed this step (`Field::take_surge_ends`): each
    /// pops its pot, paid or lost; pops older than [`SURGE_POP_STEPS`]
    /// go.
    pub fn surge_ended(&mut self, ends: &[SurgeEnd], step: u64) {
        self.surge_pops
            .retain(|pop| step < pop.step + SURGE_POP_STEPS);
        self.surge_pops
            .extend(ends.iter().map(|&end| SurgePop { end, step }));
    }

    /// The live banner, while it shows at `step`.
    pub fn shown(&self, step: u64) -> Option<&Live> {
        self.live.as_ref().filter(|live| step < live.until())
    }

    /// The texts waiting, next first among equal ranks.
    #[cfg(test)]
    pub fn waiting(&self) -> Vec<&str> {
        self.waiting.iter().map(|m| m.text.as_str()).collect()
    }

    /// Nothing up and nothing waiting.
    pub fn clear(&mut self) {
        self.live = None;
        self.waiting.clear();
        self.phase_pops.clear();
        self.surge_pops.clear();
    }

    /// Ask for `message`: it shows now if it may, else it waits.
    pub fn ask(&mut self, message: Message, now: &Now) {
        #[cfg(test)]
        self.log.push(Said {
            text: message.text.clone(),
            asked: message.asked,
            shown: None,
            dropped: false,
            merged: false,
            tally: false,
        });
        self.waiting.push(message);
        self.pump(now);
    }

    /// One step of play: the clock waits while the words are crossed,
    /// then the banner changes if it should.
    pub fn step(&mut self, now: &Now) {
        if let Some(live) = self.live.as_mut()
            && now.crossed
            && now.step < live.until()
            && live.age(now.step) >= GROW
            && live.held < CROSSED_MAX
        {
            live.held += 1;
        }
        self.pump(now);
    }

    /// Drop what has passed; end a banner whose time is up (or whose
    /// moment has passed, once read); show the next if it may.
    pub fn pump(&mut self, now: &Now) {
        self.drop_stale(now);
        if let Some(live) = &self.live
            && (now.step >= live.until() || (live.read(now.step) && !live.holds(now)))
        {
            self.live = None;
        }
        let Some(next) = self.next(now) else {
            return;
        };
        let rank = self.waiting[next].rank;
        let go = match &self.live {
            None => true,
            Some(live) if rank == Rank::Alert && live.message.rank < Rank::Alert => {
                live.age(now.step) >= ALERT_AFTER
            }
            Some(live) if foretells(&self.waiting[next]) && reports(&live.message) => {
                live.age(now.step) >= ALERT_AFTER
            }
            Some(live) => rank > live.message.rank && live.read(now.step),
        };
        if !go {
            return;
        }
        let message = self.waiting.remove(next);
        if let Some(cut) = self.live.take()
            && !cut.read(now.step)
            && cut.holds(now)
        {
            // Cut before it was read: it comes back in full.
            self.resumed += 1;
            self.waiting.insert(0, cut.message);
        }
        let merged = if message.rank == Rank::Record {
            self.take_records()
        } else {
            Vec::new()
        };
        let more = match merged.as_slice() {
            [] => None,
            [one] => Some(format!("{MORE_MARK}{}", short(&one.text))),
            many => Some(format!("{MORE_MARK}{} MORE", many.len())),
        };
        #[cfg(test)]
        for (m, together) in
            std::iter::once((&message, false)).chain(merged.iter().map(|m| (m, true)))
        {
            self.note(m, |said| {
                said.shown = Some(now.step);
                said.merged = together;
            });
        }
        self.live = Some(Live {
            message,
            shown: now.step,
            held: 0,
            more,
        });
    }

    /// The waiting message to show next: the highest rank, the first of
    /// equals; while the tally is up, only one that fits one line.
    fn next(&self, now: &Now) -> Option<usize> {
        let records = self
            .waiting
            .iter()
            .filter(|m| m.rank == Rank::Record)
            .count();
        let one_line = |m: &Message| m.lines == 1 && (m.rank != Rank::Record || records == 1);
        // News or a record that could not be read before the jump to the
        // next sector (or lap) waits, so that sector's title is never
        // held behind it (round eleven, F2).
        let jump_in = match now.leg {
            Leg::Clear(left) => Some(u64::from(left)),
            _ => None,
        };
        let too_late = |m: &Message| {
            let read = if one_line(m) {
                READ_STEPS
            } else {
                READ_STEPS_TWO
            };
            matches!(m.rank, Rank::News | Rank::Record)
                && jump_in.is_some_and(|left| left < GROW + read)
        };
        // A record waits out a fight for the calm (round thirteen, D2 B).
        let fight = matches!(now.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
        let held_back = |m: &Message| fight && m.rank == Rank::Record;
        let mut best: Option<usize> = None;
        for (i, message) in self.waiting.iter().enumerate() {
            if (now.tally && !one_line(message)) || too_late(message) || held_back(message) {
                continue;
            }
            if best.is_none_or(|b| message.rank > self.waiting[b].rank) {
                best = Some(i);
            }
        }
        best
    }

    /// Drop waiting messages that are no longer true.
    fn drop_stale(&mut self, now: &Now) {
        let (fresh, _stale): (Vec<Message>, Vec<Message>) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|m| m.expiry.holds(m.asked, now));
        self.waiting = fresh;
        #[cfg(test)]
        for message in &_stale {
            self.note(message, |said| said.dropped = true);
        }
    }

    /// The records waiting, taken off the list to share the shown
    /// record's plate.
    fn take_records(&mut self) -> Vec<Message> {
        let (records, rest): (Vec<Message>, Vec<Message>) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|m| m.rank == Rank::Record);
        self.waiting = rest;
        records
    }

    /// A medal shown as a row of the tally instead (decision 2 A).
    #[cfg(test)]
    pub fn log_in_tally(&mut self, name: &str, step: u64) {
        self.log.push(Said {
            text: format!("MEDAL: {name}"),
            asked: step,
            shown: Some(step),
            dropped: false,
            merged: false,
            tally: true,
        });
    }

    /// Change the log's entry for `message`, if it has not shown yet.
    #[cfg(test)]
    fn note(&mut self, message: &Message, change: impl FnOnce(&mut Said)) {
        let open = |s: &&mut Said| {
            s.text == message.text && s.asked == message.asked && s.shown.is_none() && !s.dropped
        };
        if let Some(said) = self.log.iter_mut().rev().find(open) {
            change(said);
        }
    }
}

/// An alert of what comes in a moment (the SURGE's warning), which
/// cuts an alert of what has happened rather than wait behind it.
pub fn foretells(message: &Message) -> bool {
    message.rank == Rank::Alert && message.text == SURGE_WORD
}

/// An alert of what has just happened (`SHIP DOWN`): the crash, the
/// lives box and the new ship's guard already tell it.
pub fn reports(message: &Message) -> bool {
    message.rank == Rank::Alert && message.text == SHIP_DOWN
}

/// The alert of a ship lost.
pub const SHIP_DOWN: &str = "SHIP DOWN";

/// A record's words on a merged plate's second line: a medal's name
/// without `MEDAL: `.
pub fn short(text: &str) -> &str {
    text.strip_prefix("MEDAL: ").unwrap_or(text)
}
