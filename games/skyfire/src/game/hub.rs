//! The hangar's screen state and input (`plans/claude/ui/skyfire-hangar.md`):
//! where the wall's bays, chip and launch rail sit in each layout, the
//! keyboard focus, the panel open, the light-up of what is new, and how
//! taps and keys act on the wall, in a panel and on the game over plates.
//! The rules of what is lit are `hangar`'s; the drawing is
//! `draw::hangar`'s.

use super::entry::{self, Entry, Status};
use super::hangar::{self, Daily, Light, Mode, Part, Station};
use super::*;

/// One bay's light-up: the shutter rises, the sign blinks on (0.5 s).
pub const LIGHT_STEPS: u64 = 30;
/// All light-ups of one visit together (1.5 s): at most three play,
/// anything more lights at once with its NEW tag.
pub const LIGHT_MAX_STEPS: u64 = 90;
/// The light-up starts this long after entering the hangar, so the
/// wall is seen shut first.
pub const LIGHT_DELAY: u64 = 10;
/// At this step of a light-up the sign comes on, with the `lit` chime.
pub const LIGHT_SIGN_ON: u64 = 15;
/// A tap on a shut bay rattles its shutter this long.
pub const RATTLE_STEPS: u64 = 8;
/// After a tap on a shut bay, the goal's two lines say how it opens,
/// big, for this long (2 s) or until the next tap (round eleven, D3 A).
pub const CAPTION_STEPS: u64 = 120;
/// Under the chip on a heat not yet open: the condition is the pinned
/// goal's, said once (round twelve, F1).
pub const LOCKED_LINE: &str = "NOT OPEN YET";
/// A NEW tag blinks on two thirds of this period (1.5 Hz).
pub const NEW_PERIOD: u64 = 40;
/// Round the game over's HANGAR plate, this far on every side, a tap
/// does nothing but a nudge, as round the mode chip.
pub const HANGAR_MOAT: i32 = CHIP_MOAT;
/// A seed wheel upright (canvas px): 52 x 96, each half a 79 x 73 CSS
/// px target on a 390 px wide phone; sideways 58 wide (67 x 56 CSS px).
pub const WHEEL_W: i32 = 52;
pub const WHEEL_H: i32 = 96;
/// The wheels' top under the panel content's top, below the line that
/// says what a code is.
pub const WHEELS_Y: i32 = 20;
/// The keyboard help on SETUP (and beside the field when sideways).
pub const KEY_HELP: [&str; 7] = [
    "ARROWS, WASD: MOVE",
    "SPACE, J: FIRE",
    "B, K: BOMB  P: PAUSE",
    "L, E: ACTIVE",
    "M: SOUND  N: MUSIC",
    "TOUCH: DRAG TO FLY,",
    "FIRES WHILE HELD",
];

/// Where the hangar's pieces sit in one layout (canvas px): the wall
/// owns the whole canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HangarLayout {
    pub portrait: bool,
    /// The launch door's star window (the logo over it).
    pub door: Rect,
    /// The pinned goal's first line's top.
    pub goal_y: i32,
    /// The six bays, in `Station::ALL` order.
    pub bays: [Rect; 6],
    /// The first launch's BRIEFING board, where the bays will be.
    pub board: Rect,
    pub chip: Rect,
    /// The mode's best (or a locked heat's condition), centred here.
    pub best_at: (i32, i32),
    /// The launch target: the rail band.
    pub band: Rect,
    pub fighter: (i32, i32),
    pub deck: Rect,
    pub launch: Rect,
    /// With a run saved (round sixteen, 2.5): RESUME in LAUNCH's place
    /// under the thumb, wider for its zone, and NEW RUN above it where
    /// the fighter idles.
    pub resume: Rect,
    pub fresh: Rect,
    /// The call to start, centred here.
    pub call: (i32, i32),
    pub sound: Rect,
    pub full: Rect,
    /// Text scale inside a bay and for its condition (1 upright).
    pub small: i32,
    pub panel: PanelLayout,
}

/// Where a station panel's pieces sit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelLayout {
    pub head: Rect,
    pub content: Rect,
    /// BACK: the same place in every panel.
    pub back: Rect,
    pub action: Rect,
    pub pips_y: i32,
}

/// Upright, on the 256 x 504 canvas (round sixteen phase 2: the canvas
/// grew 44 px for the DEPTH strip, and the wall grows with it rather
/// than leave its foot empty): taller bays, the rail band down to the
/// canvas's foot, a LAUNCH plate 46 px tall (70 CSS px on a 390 px
/// phone) and the panels' BACK in the thumb's reach.
pub fn portrait_hangar() -> HangarLayout {
    let (w, h) = (76, 72);
    let bay = |i: i32| Rect::new(8 + (i % 3) * (w + 6), 118 + (i / 3) * (h + 6), w, h);
    HangarLayout {
        portrait: true,
        door: Rect::new(52, 10, 152, 58),
        goal_y: 78,
        bays: [bay(0), bay(1), bay(2), bay(3), bay(4), bay(5)],
        board: Rect::new(8, 118, 240, 150),
        chip: Rect::new(62, 284, 132, 32),
        // Clear of the rail's hazard edge (row 344) under it.
        best_at: (128, 326),
        band: Rect::new(0, 344, 256, 160),
        fighter: (128, 372),
        deck: Rect::new(64, 398, 128, 8),
        // The plate's ring ends on row 462, the call's outline spans
        // 466 to 481: clear rows above it, the canvas's foot well clear
        // under it (round twelve, F2).
        launch: Rect::new(40, 414, 176, 46),
        // 317 x 70 and 195 x 61 CSS px on a 390 px phone, 22 px (33 CSS)
        // apart.
        resume: Rect::new(24, 414, 208, 46),
        fresh: Rect::new(64, 352, 128, 40),
        call: (128, 474),
        sound: Rect::new(214, 2, 40, 40),
        full: Rect::new(2, 2, 40, 40),
        small: 1,
        panel: PanelLayout {
            head: Rect::new(10, 10, 236, 30),
            content: Rect::new(12, 50, 232, 374),
            back: Rect::new(8, 446, 116, 48),
            action: Rect::new(132, 446, 116, 48),
            pips_y: 436,
        },
    }
}

/// Sideways, on the 560 x 336 canvas: the same three by two bays as
/// upright, spread across (layout decision 1 C), the rail along the foot
/// with the chip at its left and LAUNCH under the right thumb.
pub fn landscape_hangar() -> HangarLayout {
    let (w, h) = (176, 66);
    let bay = |i: i32| Rect::new(8 + (i % 3) * (w + 8), 90 + (i / 3) * (h + 8), w, h);
    HangarLayout {
        portrait: false,
        door: Rect::new(196, 6, 168, 40),
        goal_y: 52,
        bays: [bay(0), bay(1), bay(2), bay(3), bay(4), bay(5)],
        board: Rect::new(8, 90, 544, 142),
        chip: Rect::new(24, 254, 132, 32),
        best_at: (90, 302),
        band: Rect::new(184, 240, 376, 96),
        fighter: (280, 264),
        deck: Rect::new(232, 290, 96, 8),
        launch: Rect::new(384, 250, 160, 48),
        // 213 x 56 and 181 x 56 CSS px on an 844 px wide phone, 16 px
        // (19 CSS) apart; RESUME under the right thumb.
        resume: Rect::new(368, 250, 184, 48),
        fresh: Rect::new(196, 250, 156, 48),
        call: (370, 318),
        sound: Rect::new(512, 4, 44, 44),
        full: Rect::new(4, 4, 44, 44),
        small: 2,
        panel: PanelLayout {
            head: Rect::new(10, 10, 540, 30),
            content: Rect::new(14, 50, 532, 222),
            back: Rect::new(8, 280, 144, 48),
            action: Rect::new(408, 280, 144, 48),
            pips_y: 288,
        },
    }
}

/// Where the keyboard focus is on the wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Focus {
    #[default]
    Launch,
    /// A bay, by its place (`Station::ALL`).
    Bay(usize),
    /// NEW RUN, above RESUME while a run is saved (LAUNCH is RESUME then).
    Fresh,
}

/// What would start a new run while one is saved: each asks
/// `DROP SAVED RUN?` first, SURE? on a second press (round sixteen, 2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fresh {
    /// NEW RUN on the rail.
    Launch,
    /// DAILY's FLY TODAY.
    Daily,
    /// The seed entry's FLY CODE.
    Code,
}

/// A stand-in for the core's run save in tests: the stubs keep none
/// (`Game::resume_offer` is `None` until track A fills it in).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FakeSave {
    pub offer: Option<(u32, bool)>,
    pub resumed: bool,
    pub dropped: bool,
}

/// What lights up: a bay, or a heat's beacon over the door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lamp {
    Bay(usize),
    Beacon(u32),
}

impl Lamp {
    fn of(part: Part) -> Lamp {
        match (part, part.station()) {
            (Part::Heat(heat), _) => Lamp::Beacon(heat),
            (_, Some(station)) => Lamp::Bay(station.index()),
            (_, None) => Lamp::Bay(Station::Setup.index()),
        }
    }
}

/// A panel's targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Back,
    /// The action plate at the foot right (ARMORY's page, FLY TODAY).
    Action,
    /// A row: a LOG mode, a SETUP control (of the page shown).
    Row(usize),
}

/// A SETUP row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Sound,
    Music,
    /// Scanlines over the screen, on or off (round fifteen).
    Scanlines,
    Full,
    /// The seed entry: a run from a typed code (round fourteen).
    Seed,
    /// ASSIST's GAME SPEED, one of `ASSIST_SPEEDS` (round sixteen, 2.8).
    Speed,
    /// ASSIST's EXTRA SHIELD, on or off.
    Shield,
}

/// SETUP's second page, ASSIST (round sixteen, 2.8).
pub const ASSIST_PAGE: usize = 1;
/// An ASSIST row's height, both layouts: 67 CSS px upright, 51 sideways.
pub const ASSIST_ROW_H: i32 = 44;

/// The panel open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Open {
    pub station: Station,
    /// ARMORY's page (0 the pods, 1 the chain); SETUP's (0 its rows,
    /// 1 ASSIST).
    pub page: usize,
    /// The focus, an index into the panel's targets.
    pub focus: usize,
    /// LOG: the splits of this row's mode, shown instead of the table.
    pub splits: Option<usize>,
    /// The parts that were new when it opened: their tags stay up
    /// while it is open.
    pub fresh: u32,
    /// Where the keyboard focus was when it opened, and goes back to
    /// when it closes: its bay when a key opened it, wherever the keys
    /// left it (LAUNCH, mostly) when a tap did (round twelve, D1 A).
    pub back_to: Focus,
}

/// The hangar's screen state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hub {
    pub focus: Focus,
    /// The column of the lower row Up goes to from LAUNCH (DAILY's at
    /// first, then the one last left).
    pub column: usize,
    pub open: Option<Open>,
    /// The step the hangar was entered on.
    pub entered: u64,
    /// The lamps lighting up on this visit, in order (at most three).
    pub queue: Vec<Lamp>,
    /// A key or tap skipped the light-up.
    pub skipped: bool,
    /// A shut bay tapped and the step, for its rattle.
    pub rattle: Option<(usize, u64)>,
    /// The chip shows the next heat, not yet open (design rule 3).
    pub locked: bool,
    /// SETUP's seed entry, open over its rows.
    pub entry: Option<Entry>,
    /// A new run asked while a run is saved, and the step: SURE? for
    /// `END_RUN_STEPS`, as END RUN.
    pub drop_armed: Option<(Fresh, u64)>,
    /// While an input is handled: what was armed before it (any key or
    /// press disarms; the same start again confirms).
    confirming: Option<Fresh>,
    #[cfg(test)]
    pub fake_save: Option<FakeSave>,
}

/// A LOG row: a mode open (its record slot) or the next locked heat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRow {
    pub name: String,
    pub slot: Option<usize>,
    pub best: u64,
    /// Sectors its best run cleared.
    pub cleared: usize,
    /// Its best under the rules before (round nine's), kept apart (0
    /// for none): shown marked `R9` (round fourteen, decision 6; round
    /// sixteen moved it on a round).
    pub old: u64,
}

impl Game {
    /// The mode on the chip, as the hangar's rules name it.
    pub fn mode(&self) -> Mode {
        match (self.hub.locked, self.cadet) {
            (true, _) => Mode::Heat(self.progress.heat + 1),
            (false, true) => Mode::Cadet,
            (false, false) => Mode::Heat(self.heat),
        }
    }

    /// A pilot's first launch (no run flown): the BRIEFING board, and
    /// any tap but the chip's starts.
    pub fn first_launch(&self) -> bool {
        self.progress.runs == 0
    }

    /// The goal pinned over the rail now.
    pub fn pinned_goal(&self) -> Option<hangar::Goal> {
        hangar::pinned_goal(&self.progress, self.mode(), self.best)
    }

    /// Enter the hangar: focus on LAUNCH, no panel, and what is lit but
    /// not yet shown queued to light up (three at most animate).
    pub fn enter_hangar(&mut self) {
        // A part lights up once ever: recorded as lit (and saved) as its
        // light-up starts, so a skip or a reload never replays it; its
        // NEW tag (`seen`) stays until its panel opens.
        let mut lit = self.progress.lit.or(self.progress.seen).unwrap_or(0);
        let new: Vec<Part> = hangar::unseen(&self.progress)
            .into_iter()
            .filter(|part| lit & part.bit() == 0)
            .collect();
        let mut queue = Vec::new();
        for &part in &new {
            let lamp = Lamp::of(part);
            if !queue.contains(&lamp) {
                queue.push(lamp);
            }
            lit |= part.bit();
        }
        if !new.is_empty() {
            self.progress.lit = Some(lit);
            self.saving = true;
        }
        queue.truncate((LIGHT_MAX_STEPS / LIGHT_STEPS) as usize);
        self.hub = Hub {
            focus: Focus::Launch,
            column: 1,
            entered: self.steps,
            queue,
            locked: false,
            ..Hub::default()
        };
    }

    /// The lamp lighting up now and its age in steps, while the light-up
    /// plays (from `LIGHT_DELAY` after entering, `LIGHT_STEPS` each).
    pub fn lighting(&self) -> Option<(Lamp, u64)> {
        if self.hub.skipped || self.phase != Phase::Ready {
            return None;
        }
        let since = self.steps.saturating_sub(self.hub.entered);
        let t = since.saturating_sub(LIGHT_DELAY);
        let lamp = *self.hub.queue.get((t / LIGHT_STEPS) as usize)?;
        Some((
            lamp,
            if since < LIGHT_DELAY {
                0
            } else {
                t % LIGHT_STEPS
            },
        ))
    }

    /// Whether `lamp` waits its turn in the light-up (still shut).
    pub fn lamp_waiting(&self, lamp: Lamp) -> bool {
        let Some((now, _)) = self.lighting() else {
            return false;
        };
        let at = |l: Lamp| self.hub.queue.iter().position(|&q| q == l);
        matches!((at(lamp), at(now)), (Some(a), Some(b)) if a > b)
    }

    /// A step on the hangar: the light-up's chime as each sign comes on.
    pub(super) fn hangar_step(&mut self) {
        if let Some((_, age)) = self.lighting()
            && age == LIGHT_SIGN_ON
        {
            self.sounds.push("lit");
        }
    }

    /// The shut bay whose caption shows now (in the goal's place), with
    /// its condition.
    pub fn caption(&self) -> Option<(Station, [&'static str; 2])> {
        let (bay, at) = self.hub.rattle?;
        if self.steps >= at + CAPTION_STEPS || self.hub.open.is_some() {
            return None;
        }
        let station = Station::ALL[bay];
        match hangar::bay(&self.progress, station) {
            Light::Shut { why, .. } => Some((station, why)),
            _ => None,
        }
    }

    /// The rect the FULL button takes taps on now.
    pub fn full_rect(&self, layout: &Layout) -> Rect {
        match self.phase {
            Phase::Ready => layout.hangar.full,
            _ => layout.full,
        }
    }

    /// The mode chip's moat on the hangar: `CHIP_MOAT` round its target,
    /// on the canvas.
    fn hangar_moat(&self, layout: &Layout) -> Rect {
        self.heat_moat_at(layout)
    }

    /// The bay at `pos`, if any.
    fn bay_at(layout: &Layout, pos: (i32, i32)) -> Option<usize> {
        layout.hangar.bays.iter().position(|&r| full_hit(r, pos))
    }

    /// Input on the hangar, if it is the hangar's: `None` lets the
    /// common keys (sound, music, full screen, quit) act as anywhere.
    pub(super) fn hangar_event(&mut self, event: Event, layout: &Layout) -> Option<Outcome> {
        // Any key or press disarms a DROP SAVED RUN? asked before it;
        // only the same start, pressed again in time, confirms it.
        if matches!(event, Event::Key(_) | Event::Press { .. }) {
            self.hub.confirming = self.drop_asked();
            self.hub.drop_armed = None;
        }
        let outcome = self.hangar_input(event, layout);
        self.hub.confirming = None;
        outcome
    }

    /// [`Game::hangar_event`] once a drop asked is taken in hand.
    fn hangar_input(&mut self, event: Event, layout: &Layout) -> Option<Outcome> {
        if !(matches!(event, Event::Key(_) | Event::Press { .. }) && self.lighting().is_some()) {
            return self.hangar_act(event, layout);
        }
        // Any key or tap skips to the end. A key then acts as usual; a
        // tap off the rail only skips, so a "tap anywhere" learnt on the
        // first launch never opens a bay still lighting (round eleven,
        // D1).
        self.hub.skipped = true;
        let heard = self.sounds.len();
        let outcome = if let Event::Press { pos, .. } = event
            && self.hub.open.is_none()
        {
            // The rail can only mean "launch": a tap there launches at
            // once, as a key does (round twelve, D2 A).
            let wall = &layout.hangar;
            let saved = self.saved_run().is_some();
            if !saved && full_hit(wall.band, pos) && !full_hit(chip_target(wall.chip), pos) {
                self.launch();
            }
            Some(self.outcome())
        } else {
            self.hangar_act(event, layout)
        };
        // Every sign still waiting comes on at once: one chime, unless
        // the input was answered by a sound of its own (round twelve, F3).
        if outcome.is_some() && self.phase == Phase::Ready && self.sounds.len() == heard {
            self.sounds.push("lit");
        }
        outcome
    }

    /// Input on the hangar once no light-up is playing.
    fn hangar_act(&mut self, event: Event, layout: &Layout) -> Option<Outcome> {
        match event {
            Event::Key(key) if self.hub.open.is_some() => self.panel_key(key, layout),
            Event::Key(key) => self.wall_key(key),
            Event::Press {
                id: PointerId::MouseRight,
                ..
            } => Some(Outcome::Continue),
            Event::Press { pos, id } if self.hub.entry.is_some() => {
                self.entry_press(id, pos, layout);
                Some(self.outcome())
            }
            Event::Press { pos, .. } => {
                self.hangar_press(pos, layout);
                Some(self.outcome())
            }
            Event::Move { id, pos } => {
                let step = self.steps;
                let entry = self.hub.entry.as_mut()?;
                entry.follow(id, pos.1, step);
                Some(Outcome::Continue)
            }
            Event::Release { id } => {
                let entry = self.hub.entry.as_mut()?;
                if entry.drag.is_some_and(|(finger, ..)| finger == id) {
                    entry.drag = None;
                }
                Some(Outcome::Continue)
            }
        }
    }

    /// A key on the wall.
    fn wall_key(&mut self, key: Key) -> Option<Outcome> {
        let first = self.first_launch();
        let saved = self.saved_run().is_some();
        match (key, self.hub.focus) {
            // A run saved: LAUNCH is RESUME, NEW RUN sits above it.
            (Key::Pause, _) | (Key::Fire | Key::Start, Focus::Launch) if saved => {
                self.resume_saved();
            }
            (Key::Fire | Key::Start, Focus::Fresh) => self.launch(),
            (Key::Up, Focus::Launch) if saved => self.hub.focus = Focus::Fresh,
            (Key::Up, Focus::Fresh) if !first => {
                self.hub.focus = Focus::Bay(3 + self.hub.column);
            }
            (Key::Down, Focus::Fresh) | (Key::Escape | Key::Back, Focus::Fresh) => {
                self.hub.focus = Focus::Launch;
            }
            (Key::Left, Focus::Fresh) => self.next_heat(-1),
            (Key::Right, Focus::Fresh) => self.next_heat(1),
            (Key::Down, Focus::Bay(i)) if i >= 3 && saved => {
                self.hub.column = i - 3;
                self.hub.focus = Focus::Fresh;
            }
            (Key::Pause, _) | (Key::Fire | Key::Start, Focus::Launch) => self.launch(),
            (Key::Fire | Key::Start, Focus::Bay(i)) => self.open_bay(i),
            (Key::Left, Focus::Launch) => self.next_heat(-1),
            (Key::Right, Focus::Launch) => self.next_heat(1),
            (Key::Left, Focus::Bay(i)) if i % 3 > 0 => self.hub.focus = Focus::Bay(i - 1),
            (Key::Right, Focus::Bay(i)) if i % 3 < 2 => self.hub.focus = Focus::Bay(i + 1),
            (Key::Up, Focus::Launch) if !first => {
                self.hub.focus = Focus::Bay(3 + self.hub.column);
            }
            (Key::Up, Focus::Bay(i)) if i >= 3 => self.hub.focus = Focus::Bay(i - 3),
            (Key::Down, Focus::Bay(i)) if i < 3 => self.hub.focus = Focus::Bay(i + 3),
            (Key::Down, Focus::Bay(i)) => {
                self.hub.column = i - 3;
                self.hub.focus = Focus::Launch;
            }
            (Key::Escape | Key::Back, Focus::Bay(_)) => self.hub.focus = Focus::Launch,
            // Esc on LAUNCH: the desktop quits, the browser stays.
            (Key::Escape, Focus::Launch) => return None,
            (Key::Left | Key::Right | Key::Up | Key::Down, _) => {}
            (Key::Back | Key::Bomb | Key::Active | Key::Hangar, _) => {}
            _ => return None,
        }
        Some(self.outcome())
    }

    /// A tap on the wall (no panel open).
    fn hangar_press(&mut self, pos: (i32, i32), layout: &Layout) {
        let wall = &layout.hangar;
        if self.hub.open.is_some() {
            return self.panel_press(pos, layout);
        }
        // A new tap ends a shut bay's caption (a tap on one starts its own).
        self.hub.rattle = None;
        if self.fullscreen && full_hit(wall.full, pos) {
            self.full_asked = true;
            return;
        }
        if full_hit(wall.sound, pos) {
            return self.toggle_sound();
        }
        if full_hit(chip_target(wall.chip), pos) {
            let (middle, _) = center(wall.chip);
            let left = pos.0 < middle;
            self.next_heat(if left { -1 } else { 1 });
            self.chip_tap = Some((left, self.steps));
            return;
        }
        if self.saved_run().is_some() {
            // Only the plates act on the rail: a stray tap there never
            // starts, nor drops, the run saved.
            if full_hit(wall.resume, pos) {
                return self.resume_saved();
            }
            if full_hit(wall.fresh, pos) {
                return self.launch();
            }
            if full_hit(wall.band, pos) || self.first_launch() {
                return self.nudge_launch();
            }
        }
        if self.first_launch() {
            // Today's rule: any tap but a near miss on the chip starts.
            if full_hit(self.hangar_moat(layout), pos) {
                return self.nudge_launch();
            }
            self.launch();
            return;
        }
        if let Some(bay) = Self::bay_at(layout, pos) {
            // A tap acts on the bay without taking the keyboard focus,
            // so Space still does what the call says (round twelve, D1 A).
            self.open_bay(bay);
            return;
        }
        if full_hit(wall.band, pos) {
            self.launch();
            return;
        }
        self.nudge_launch();
    }

    /// A tap that starts nothing: the LAUNCH plate and the call light
    /// gold, with the `nudge` blip.
    fn nudge_launch(&mut self) {
        self.nudge = Some(self.steps);
        self.sounds.push("nudge");
    }

    /// LAUNCH: a run at the mode picked; on a heat not yet open, only a
    /// nudge (its condition turns gold).
    fn launch(&mut self) {
        if self.hub.locked {
            return self.nudge_launch();
        }
        if !self.fresh_start(Fresh::Launch) {
            return;
        }
        self.daily_run = false;
        self.begin();
    }

    /// Ships the next launch starts shielded (round sixteen, 2.3): the
    /// help level, on NORMAL and its heats; CADET flies without it.
    pub fn shielded_start(&self) -> u32 {
        if self.cadet { 0 } else { self.help_level() }
    }

    /// The run saved, as the hangar offers it: its zone, and whether
    /// resuming costs a ship.
    pub fn saved_run(&self) -> Option<(u32, bool)> {
        #[cfg(test)]
        if let Some(fake) = self.hub.fake_save {
            return fake.offer;
        }
        self.resume_offer()
    }

    /// RESUME: the saved run flies on from its gate.
    fn resume_saved(&mut self) {
        self.hub.open = None;
        self.hub.entry = None;
        #[cfg(test)]
        if let Some(fake) = self.hub.fake_save.as_mut() {
            fake.offer = None;
            fake.resumed = true;
        }
        self.resume_run();
    }

    /// The new run asked while a run is saved, if SURE? still shows.
    pub fn drop_asked(&self) -> Option<Fresh> {
        let (fresh, at) = self.hub.drop_armed?;
        (self.steps < at + END_RUN_STEPS).then_some(fresh)
    }

    /// Whether `fresh` may start a new run now: always with no run saved;
    /// with one, a first press asks (`DROP SAVED RUN?`, the `nudge`
    /// blip) and a second in time drops the save and goes on.
    fn fresh_start(&mut self, fresh: Fresh) -> bool {
        if self.saved_run().is_none() {
            return true;
        }
        if self.hub.confirming == Some(fresh) {
            self.hub.confirming = None;
            #[cfg(test)]
            if let Some(fake) = self.hub.fake_save.as_mut() {
                fake.offer = None;
                fake.dropped = true;
            }
            self.drop_save();
            return true;
        }
        self.hub.drop_armed = Some((fresh, self.steps));
        self.sounds.push("nudge");
        false
    }

    /// Open bay `index`'s panel; a shut one rattles and nudges.
    fn open_bay(&mut self, index: usize) {
        let station = Station::ALL[index];
        if matches!(hangar::bay(&self.progress, station), Light::Shut { .. }) {
            // The bay answers (it rattles, its condition turns gold);
            // LAUNCH is not lit, the answer is on the bay.
            self.hub.rattle = Some((index, self.steps));
            self.sounds.push("nudge");
            return;
        }
        let fresh = hangar::parts(station)
            .iter()
            .filter(|&&p| hangar::light(&self.progress, p) == Light::New)
            .fold(0, |mask, p| mask | p.bit());
        hangar::see(&mut self.progress, hangar::parts(station));
        if fresh != 0 {
            self.saving = true;
        }
        let back_to = self.hub.focus;
        self.hub.focus = Focus::Bay(index);
        self.hub.open = Some(Open {
            station,
            page: 0,
            focus: 0,
            splits: None,
            fresh,
            back_to,
        });
        let start = self.panel_start();
        if let Some(open) = self.hub.open.as_mut() {
            open.focus = start;
        }
        self.sounds.push("open");
    }

    /// Where a panel's focus starts: LOG on the mode picked, SETUP on
    /// SOUND, DAILY on FLY TODAY, the others on BACK.
    fn panel_start(&self) -> usize {
        let Some(open) = self.hub.open else { return 0 };
        let targets = self.panel_targets_for(open, true);
        let want = match open.station {
            Station::Log => {
                let rows = self.log_rows();
                let slot = self.slot();
                let row = rows.iter().position(|r| r.slot == Some(slot));
                row.map_or(Target::Back, Target::Row)
            }
            Station::Setup => Target::Row(0),
            Station::Daily => Target::Action,
            _ => Target::Back,
        };
        targets.iter().position(|&t| t == want).unwrap_or(0)
    }

    /// Close the panel open: the focus back where it was when it opened
    /// (LOG's splits go back to its table first).
    fn close_panel(&mut self) {
        if self.hub.entry.take().is_some() {
            // Back to SETUP's rows, on SEED.
            let rows = self.setup_rows();
            let at = rows.iter().position(|&c| c == Control::Seed).unwrap_or(0);
            if let Some(open) = self.hub.open.as_mut() {
                open.focus = at;
            }
            self.sounds.push("close");
            return;
        }
        let Some(open) = self.hub.open.as_mut() else {
            return;
        };
        if open.station == Station::Setup && open.page == ASSIST_PAGE {
            // ASSIST goes back to SETUP's rows, on its ASSIST plate.
            self.flip_setup();
            self.sounds.push("close");
            return;
        }
        if let Some(row) = open.splits.take() {
            let targets = self.panel_targets_for(self.hub.open.unwrap(), true);
            let at = targets.iter().position(|&t| t == Target::Row(row));
            if let Some(open) = self.hub.open.as_mut() {
                open.focus = at.unwrap_or(0);
            }
        } else {
            self.hub.focus = open.back_to;
            self.hub.open = None;
        }
        self.sounds.push("close");
    }

    /// The LOG's rows: CADET, NORMAL, each heat open, then the next heat
    /// not yet open (no record, not a target).
    pub fn log_rows(&self) -> Vec<LogRow> {
        let row = |name: String, slot: usize| {
            let (best, splits) = &self.records[slot];
            // The live best of the mode picked (the hangar holds it).
            let (best, cleared) = if slot == self.slot() {
                (self.best, self.best_splits.len())
            } else {
                (*best, splits.len())
            };
            LogRow {
                name,
                slot: Some(slot),
                best,
                cleared,
                old: if slot == self.slot() {
                    self.r9_best().unwrap_or(0)
                } else {
                    self.r9_bests.get(slot).copied().unwrap_or(0)
                },
            }
        };
        let mut rows = vec![row("CADET".to_string(), CADET_SLOT)];
        rows.push(row("NORMAL".to_string(), 0));
        for heat in 1..=self.progress.heat {
            rows.push(row(format!("HEAT {heat}"), heat as usize));
        }
        if self.progress.heat < HEAT_LEVELS {
            rows.push(LogRow {
                name: format!("HEAT {}", self.progress.heat + 1),
                slot: None,
                best: 0,
                cleared: 0,
                old: 0,
            });
        }
        rows
    }

    /// The SETUP rows: SOUND, MUSIC, and FULL SCREEN where offered.
    pub fn setup_rows(&self) -> Vec<Control> {
        let mut rows = vec![Control::Sound, Control::Music, Control::Scanlines];
        if self.fullscreen {
            rows.push(Control::Full);
        }
        rows.push(Control::Seed);
        rows
    }

    /// The rows of SETUP's page `page`: its own, or ASSIST's two.
    pub fn setup_page_rows(&self, page: usize) -> Vec<Control> {
        if page == ASSIST_PAGE {
            vec![Control::Speed, Control::Shield]
        } else {
            self.setup_rows()
        }
    }

    /// The rect of ASSIST row `i`: stacked upright, side by side
    /// sideways, both `ASSIST_ROW_H` tall.
    pub fn assist_row_rect(layout: &Layout, i: usize) -> Rect {
        let content = layout.hangar.panel.content;
        let i = i as i32;
        if layout.hangar.portrait {
            Rect::new(content.x, content.y + i * 52, content.w, ASSIST_ROW_H)
        } else {
            let w = content.w / 2 - 4;
            Rect::new(content.x + i * (w + 8), content.y, w, ASSIST_ROW_H)
        }
    }

    /// Turn SETUP's page: to ASSIST on its first row, back on the
    /// ASSIST plate.
    fn flip_setup(&mut self) {
        let Some(open) = self.hub.open.as_mut() else {
            return;
        };
        open.page = if open.page == ASSIST_PAGE {
            0
        } else {
            ASSIST_PAGE
        };
        let open = *open;
        let targets = self.panel_targets_for(open, true);
        let want = if open.page == ASSIST_PAGE {
            Target::Row(0)
        } else {
            Target::Action
        };
        let at = targets.iter().position(|&t| t == want).unwrap_or(0);
        if let Some(open) = self.hub.open.as_mut() {
            open.focus = at;
        }
    }

    /// GAME SPEED `by` steps along `ASSIST_SPEEDS` (slower each), from
    /// the speed set now: a tap wraps round, keys stop at the ends.
    fn step_speed(&mut self, by: i32, wrap: bool) {
        let speeds = skyfire_core::ASSIST_SPEEDS;
        let n = speeds.len() as i32;
        let at = speeds
            .iter()
            .position(|&s| s == self.assist.speed)
            .unwrap_or(0) as i32;
        let to = if wrap {
            (at + by).rem_euclid(n)
        } else {
            (at + by).clamp(0, n - 1)
        };
        if to == at {
            return;
        }
        let assist = Assist {
            speed: speeds[to as usize],
            ..self.assist
        };
        self.set_assist(assist);
        self.sounds.push("tick");
    }

    /// EXTRA SHIELD on or off.
    fn toggle_extra_shield(&mut self) {
        let assist = Assist {
            shield: !self.assist.shield,
            ..self.assist
        };
        self.set_assist(assist);
        self.sounds.push("tick");
    }

    /// The rect of LOG row `i` (open rows and the locked one alike).
    pub fn log_row_rect(layout: &Layout, i: usize) -> Rect {
        let content = layout.hangar.panel.content;
        let i = i as i32;
        if layout.hangar.portrait {
            Rect::new(content.x, content.y + 16 + i * 44, content.w, 38)
        } else {
            let w = content.w / 2 - 4;
            let (col, row) = (i / 3, i % 3);
            Rect::new(content.x + col * (w + 8), content.y + 16 + row * 52, w, 44)
        }
    }

    /// The rect of SETUP row `i` of `rows`. Upright, five rows (FULL
    /// SCREEN offered) are 36 tall, 8 apart (55 CSS px, 12 between), so
    /// the keys still fit under them; four keep 44 and 8.
    pub fn setup_row_rect(layout: &Layout, i: usize, rows: usize) -> Rect {
        let content = layout.hangar.panel.content;
        let i = i as i32;
        if layout.hangar.portrait {
            let (h, pitch) = if rows > 4 { (36, 44) } else { (44, 52) };
            Rect::new(content.x, content.y + i * pitch, content.w, h)
        } else {
            // Two columns of three, so the keys still fit under them.
            let w = content.w / 2 - 4;
            let (col, row) = (i / 3, i % 3);
            Rect::new(content.x + col * (w + 8), content.y + row * 52, w, 44)
        }
    }

    /// The open panel's targets and their rects, in focus order: its
    /// rows, BACK, then its action.
    pub fn panel_targets(&self, layout: &Layout) -> Vec<(Target, Rect)> {
        let Some(open) = self.hub.open else {
            return Vec::new();
        };
        let panel = &layout.hangar.panel;
        self.panel_targets_for(open, layout.hangar.portrait)
            .into_iter()
            .map(|target| {
                let rect = match target {
                    Target::Back => panel.back,
                    Target::Action => panel.action,
                    Target::Row(i) if open.station == Station::Log => Self::log_row_rect(layout, i),
                    Target::Row(i) if open.page == ASSIST_PAGE => Self::assist_row_rect(layout, i),
                    Target::Row(i) => Self::setup_row_rect(layout, i, self.setup_rows().len()),
                };
                (target, rect)
            })
            .collect()
    }

    /// `open`'s targets in focus order (the same in both layouts).
    fn panel_targets_for(&self, open: Open, _portrait: bool) -> Vec<Target> {
        let mut targets: Vec<Target> = match (open.station, open.splits) {
            (Station::Log, None) => self
                .log_rows()
                .iter()
                .enumerate()
                .filter(|(_, row)| row.slot.is_some())
                .map(|(i, _)| Target::Row(i))
                .collect(),
            (Station::Setup, _) if self.hub.entry.is_some() => Vec::new(),
            (Station::Setup, _) => (0..self.setup_page_rows(open.page).len())
                .map(Target::Row)
                .collect(),
            _ => Vec::new(),
        };
        targets.push(Target::Back);
        // SETUP's action: FLY CODE on the seed entry, else its page turn
        // (ASSIST >, < SETUP).
        if matches!(
            open.station,
            Station::Armory | Station::Daily | Station::Setup
        ) {
            targets.push(Target::Action);
        }
        targets
    }

    /// A key in a panel.
    fn panel_key(&mut self, key: Key, layout: &Layout) -> Option<Outcome> {
        let open = self.hub.open?;
        if self.hub.entry.is_some() {
            return self.entry_key(key);
        }
        let targets = self.panel_targets(layout);
        let last = targets.len().saturating_sub(1);
        let focused = targets.get(open.focus).map(|&(t, _)| t);
        let set = |game: &mut Game, focus: usize| {
            if let Some(open) = game.hub.open.as_mut() {
                open.focus = focus;
            }
        };
        match key {
            Key::Up => set(self, open.focus.saturating_sub(1)),
            Key::Down => set(self, (open.focus + 1).min(last)),
            Key::Left | Key::Right if open.station == Station::Armory => self.flip_page(),
            Key::Left | Key::Right
                if open.station == Station::Setup
                    && focused == Some(Target::Row(0))
                    && open.page == ASSIST_PAGE =>
            {
                self.step_speed(if key == Key::Right { 1 } else { -1 }, false);
            }
            Key::Left | Key::Right => {
                let other = match focused {
                    Some(Target::Back) => Target::Action,
                    Some(Target::Action) => Target::Back,
                    _ => return Some(Outcome::Continue),
                };
                if let Some(at) = targets.iter().position(|&(t, _)| t == other) {
                    set(self, at);
                }
            }
            Key::Fire | Key::Start => {
                if let Some(target) = focused {
                    self.panel_act(target);
                }
            }
            Key::Escape | Key::Back => self.close_panel(),
            Key::Sound | Key::Music | Key::Full | Key::End => return None,
            _ => {}
        }
        Some(self.outcome())
    }

    /// A tap in a panel: on a target it acts (and takes the focus);
    /// anywhere else nothing at all, reading is not an error.
    fn panel_press(&mut self, pos: (i32, i32), layout: &Layout) {
        let targets = self.panel_targets(layout);
        if let Some(at) = targets.iter().position(|&(_, r)| full_hit(r, pos)) {
            if let Some(open) = self.hub.open.as_mut() {
                open.focus = at;
            }
            self.panel_act(targets[at].0);
        }
    }

    /// ARMORY's page turns.
    fn flip_page(&mut self) {
        if let Some(open) = self.hub.open.as_mut() {
            open.page = 1 - open.page;
            self.sounds.push("open");
        }
    }

    /// Act on a panel's target.
    fn panel_act(&mut self, target: Target) {
        let Some(open) = self.hub.open else { return };
        match (target, open.station) {
            (Target::Back, _) => self.close_panel(),
            (Target::Action, Station::Armory) => self.flip_page(),
            (Target::Action, Station::Daily) => {
                if self.fresh_start(Fresh::Daily) {
                    self.fly_daily();
                }
            }
            (Target::Action, Station::Setup) if self.hub.entry.is_some() => self.fly_code(),
            (Target::Action, Station::Setup) => {
                self.flip_setup();
                self.sounds.push("open");
            }
            (Target::Row(i), Station::Log) => {
                if let Some(open) = self.hub.open.as_mut() {
                    open.splits = Some(i);
                    open.focus = 0;
                }
                self.sounds.push("open");
            }
            (Target::Row(i), Station::Setup) => match self.setup_page_rows(open.page).get(i) {
                Some(Control::Speed) => self.step_speed(1, true),
                Some(Control::Shield) => self.toggle_extra_shield(),
                Some(Control::Sound) => self.toggle_sound(),
                Some(Control::Music) => self.step_music(),
                Some(Control::Scanlines) => self.toggle_scanlines(),
                Some(Control::Full) => self.full_asked = true,
                Some(Control::Seed) => {
                    let last = self.typed_code.map(|code| code.text());
                    self.hub.entry = Some(Entry::with(&last.unwrap_or_default()));
                    self.sounds.push("open");
                }
                None => {}
            },
            _ => {}
        }
    }

    /// The seed entry is open: letters and digits type symbols (`main`
    /// sends them as [`Key::Type`]).
    pub fn typing(&self) -> bool {
        self.phase == Phase::Ready && self.hub.entry.is_some()
    }

    /// The seed entry's wheels now, read by the core's code rules.
    pub fn entry_status(&self) -> Option<Status> {
        Some(self.hub.entry.as_ref()?.status())
    }

    /// The rect of seed wheel `i`: two rows of four upright, one row of
    /// eight sideways, a gap between the code's two groups.
    pub fn wheel_rect(layout: &Layout, i: usize) -> Rect {
        let content = layout.hangar.panel.content;
        let i = i as i32;
        if layout.hangar.portrait {
            let (w, h, gap) = (WHEEL_W, WHEEL_H, 8);
            let (col, row) = (i % 4, i / 4);
            Rect::new(
                content.x + col * (w + gap),
                content.y + WHEELS_Y + row * (h + 12),
                w,
                h,
            )
        } else {
            let (w, h, gap) = (58, WHEEL_H, 8);
            let group = if i >= 4 { 12 } else { 0 };
            Rect::new(
                content.x + i * (w + gap) + group,
                content.y + WHEELS_Y,
                w,
                h,
            )
        }
    }

    /// Where the seed entry's status line is centred.
    pub fn entry_status_at(layout: &Layout) -> (i32, i32) {
        let last = Self::wheel_rect(layout, entry::CODE_LEN - 1);
        let content = layout.hangar.panel.content;
        (content.x + content.w / 2, last.y + last.h + 14)
    }

    /// A tap on the seed entry: on a wheel's upper half it turns back
    /// (the symbol shown above comes in), on its lower half on; a finger
    /// held on it then turns it by dragging. BACK and FLY as panels do.
    fn entry_press(&mut self, id: PointerId, pos: (i32, i32), layout: &Layout) {
        let step = self.steps;
        let wheel = (0..entry::CODE_LEN).find(|&i| full_hit(Self::wheel_rect(layout, i), pos));
        if let (Some(i), Some(entry)) = (wheel, self.hub.entry.as_mut()) {
            let rect = Self::wheel_rect(layout, i);
            let by = if pos.1 < rect.y + rect.h / 2 { -1 } else { 1 };
            entry.spin(i, by, step);
            entry.drag = Some((id, i, pos.1, entry.slots[i]));
            self.sounds.push("tick");
            return;
        }
        self.panel_press(pos, layout);
    }

    /// A key on the seed entry: a symbol typed, the arrows (left and
    /// right pick a wheel, up and down turn it), Backspace erases, Space
    /// or Enter flies, Esc goes back to SETUP's rows.
    fn entry_key(&mut self, key: Key) -> Option<Outcome> {
        let step = self.steps;
        let entry = self.hub.entry.as_mut()?;
        match key {
            Key::Type(c) => match entry::typed(c) {
                Some(typed) => {
                    entry.type_key(typed, step);
                    let sound = if typed == entry::Typed::Unused {
                        "nudge"
                    } else {
                        "tick"
                    };
                    self.sounds.push(sound);
                }
                None => return Some(Outcome::Continue),
            },
            Key::Left => entry.step_cursor(-1),
            Key::Right => entry.step_cursor(1),
            Key::Up => {
                let at = entry.cursor;
                entry.spin(at, -1, step);
                self.sounds.push("tick");
            }
            Key::Down => {
                let at = entry.cursor;
                entry.spin(at, 1, step);
                self.sounds.push("tick");
            }
            Key::Back => {
                entry.erase();
                self.sounds.push("tick");
            }
            Key::Fire | Key::Start => self.fly_code(),
            Key::Escape => self.close_panel(),
            Key::Sound | Key::Music | Key::Full | Key::End => return None,
            _ => {}
        }
        Some(self.outcome())
    }

    /// FLY on the seed entry: a code that reads flies its run (nothing
    /// saved); one short or refused only lights the status line.
    fn fly_code(&mut self) {
        let step = self.steps;
        let Some(status) = self.hub.entry.as_ref().map(Entry::status) else {
            return;
        };
        match status {
            Status::Ready(_) if !self.fresh_start(Fresh::Code) => {}
            Status::Ready(code) => {
                self.hub.entry = None;
                self.hub.open = None;
                self.launch_seeded(code);
            }
            _ => {
                if let Some(entry) = self.hub.entry.as_mut() {
                    entry.nudge = Some((step, false));
                }
                self.sounds.push("nudge");
            }
        }
    }

    /// Today's day number, by the clock `main` sets.
    pub fn today(&self) -> u64 {
        hangar::day_of(self.clock_ms)
    }

    /// DAILY's record for today.
    pub fn daily_today(&self) -> Daily {
        self.daily.on(self.today())
    }

    /// FLY TODAY: the day's seeded run (NORMAL pace, heat 0, no rookie
    /// shields), its best kept apart.
    pub(super) fn fly_daily(&mut self) {
        let today = self.daily_today();
        self.daily = Daily {
            tries: today.tries.saturating_add(1),
            ..today
        };
        self.daily_run = true;
        self.hub.open = None;
        // The day's best is the one to beat; no splits to race.
        self.best = self.daily.best;
        self.old_best = self.best;
        self.best_splits.clear();
        self.rival.clear();
        self.begin();
    }

    /// The mode a seeded run flies at: the one picked on the chip (a
    /// heat not yet open shows on it but never flies).
    pub fn seeded_mode(&self) -> Mode {
        if self.cadet {
            Mode::Cadet
        } else {
            Mode::Heat(self.heat)
        }
    }

    /// The game over's HANGAR plate (where ACTIVE is in play) and FLY
    /// AGAIN (where BOMB is): taking taps once the game over does.
    pub fn over_plates(&self, layout: &Layout) -> Option<(Rect, Rect)> {
        if self.phase != Phase::Over || !self.restart_open() {
            return None;
        }
        let rect = |action: &str| {
            layout
                .buttons
                .iter()
                .find(|b| b.action == action)
                .map(|b| b.rect)
        };
        Some((rect("active")?, rect("bomb")?))
    }

    /// Input on the game over screen that is the plates': `None` lets
    /// the rest of the screen act as before (a tap anywhere flies again).
    pub(super) fn over_event(&mut self, event: Event, layout: &Layout) -> Option<Outcome> {
        let (hangar, again) = self.over_plates(layout)?;
        match event {
            Event::Key(Key::Hangar | Key::Escape | Key::Back) => self.back_to_hangar(),
            Event::Press { pos, id } if id != PointerId::MouseRight => {
                if full_hit(again, pos) {
                    self.go();
                } else if full_hit(hangar, pos) {
                    self.back_to_hangar();
                } else if full_hit(grow(hangar, HANGAR_MOAT, layout), pos) {
                    self.nudge_launch();
                } else {
                    return None;
                }
            }
            _ => return None,
        }
        Some(self.outcome())
    }

    /// Back to the hangar from the game over: the run's numbers put away
    /// as a new run would, the wall entered afresh.
    pub(super) fn back_to_hangar(&mut self) {
        self.put_run_away();
        self.phase = Phase::Ready;
        self.field = self.new_field();
        self.sounds.push("close");
        self.enter_hangar();
    }

    /// Whether the game over's HANGAR plate says NEW INSIDE: something
    /// lit that the hangar has not shown.
    pub fn new_inside(&self) -> bool {
        !hangar::unseen(&self.progress).is_empty()
    }
}

/// `rect` grown by `by` on every side, clipped to the canvas.
pub(super) fn grow(rect: Rect, by: i32, layout: &Layout) -> Rect {
    let left = (rect.x - by).max(0);
    let top = (rect.y - by).max(0);
    let right = (rect.x + rect.w + by).min(layout.size.0);
    let bottom = (rect.y + rect.h + by).min(layout.size.1);
    Rect::new(left, top, right - left, bottom - top)
}
