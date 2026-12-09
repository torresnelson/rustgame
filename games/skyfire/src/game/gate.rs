//! The gate after a zone's boss, as the pilot works it: the boon rows,
//! then BANK and DIVE once armed, by key or tap; from
//! [`FRACTURE_GATE`](skyfire_core::FRACTURE_GATE) on, DIVE opens a third
//! step, the fracture cards and BACK (round sixteen, decision 2: to
//! DIVE is to take a card, BANK stays the way out). The cursor and the
//! boon's step live on [`Game`] (`gate_cursor`, `boon_at`); the rules
//! are the core's ([`skyfire_core::zone::Gate`]).

use super::*;
use skyfire_core::Fracture;

/// After the gate's boon is taken, BANK and DIVE are dim and take
/// nothing this long (0.75 s): a key mashed or held through the boon
/// never falls through to BANK, which ends the run (round fifteen).
pub const GATE_ARM_STEPS: u64 = 45;
/// The gate's cursor after the boon: DIVE, so Fire mashed past the arm
/// time flies on rather than ending the run.
pub const GATE_START: usize = 1;
/// The gate's cursor at and past this is on the fracture step: card
/// `gate_cursor - FRACTURE_STEP`, or BACK one past the last card. (The
/// step has no field of its own on `Game`, which track A owns: the
/// cursor carries it.)
pub const FRACTURE_STEP: usize = 2;

impl Game {
    /// The gate the ship waits at, while its choice is open (not banked).
    pub fn at_gate(&self) -> Option<&skyfire_core::zone::Gate> {
        let here = self.phase == Phase::Playing && self.field.leg == Leg::Gate;
        // A gate that banks itself (CADET, DAILY at FIRST LIGHT) offers
        // no choice: it is never shown as one.
        let own = |gate: &&skyfire_core::zone::Gate| self.field.bank_at == Some(gate.number);
        self.field
            .gate
            .as_ref()
            .filter(|gate| here && self.field.banked.is_none() && !own(gate))
    }

    /// BANK and DIVE take presses: the boon is taken and
    /// `GATE_ARM_STEPS` have passed since.
    pub fn gate_armed(&self) -> bool {
        self.at_gate().is_some_and(|gate| gate.open())
            && self
                .boon_at
                .is_none_or(|at| self.steps >= at + GATE_ARM_STEPS)
    }

    /// Take boon `index`: the cursor moves to DIVE, and BANK and DIVE
    /// arm after `GATE_ARM_STEPS`.
    fn take_boon(&mut self, index: usize) {
        if self.field.pick_boon(index) {
            self.boon_at = Some(self.steps);
            self.gate_cursor = GATE_START;
        }
    }

    /// The fracture cards this gate offers DIVE (none before
    /// [`FRACTURE_GATE`](skyfire_core::FRACTURE_GATE)).
    pub fn fracture_offer(&self) -> Vec<Fracture> {
        #[cfg(test)]
        if let Some(cards) = stand_in::CARDS.with(|c| c.borrow().clone()) {
            return cards;
        }
        self.field.fracture_cards()
    }

    /// The fractures the run holds and their ranks, in
    /// [`Fracture::ALL`]'s order.
    pub fn fractures_held(&self) -> Vec<(Fracture, u8)> {
        #[cfg(test)]
        if let Some(held) = stand_in::HELD.with(|h| h.borrow().clone()) {
            return held;
        }
        let held = &self.field.fractures;
        Fracture::ALL
            .into_iter()
            .map(|f| (f, held.rank(f)))
            .filter(|&(_, rank)| rank > 0)
            .collect()
    }

    /// The rank `fracture` comes at if taken now.
    pub fn fracture_rank_next(&self, fracture: Fracture) -> u8 {
        let held = self.fractures_held();
        let rank = held
            .iter()
            .find(|&&(f, _)| f == fracture)
            .map_or(0, |h| h.1);
        (rank + 1).min(fracture.max_rank())
    }

    /// The fracture step is open: DIVE was chosen and the cards wait.
    pub fn fracture_step(&self) -> bool {
        self.at_gate().is_some_and(|gate| gate.open()) && self.gate_cursor >= FRACTURE_STEP
    }

    /// The fracture step's row under the cursor: a card, or BACK at
    /// `cards`.
    pub fn fracture_row(&self) -> usize {
        self.gate_cursor.saturating_sub(FRACTURE_STEP)
    }

    /// BANK (0) or DIVE (1), once armed. DIVE with cards on offer opens
    /// the fracture step (armed again after `GATE_ARM_STEPS`, so a
    /// mashed Fire never takes a card); with none it dives.
    fn gate_choose(&mut self, index: usize) {
        if !self.gate_armed() {
            return;
        }
        if index == 1 && !self.fracture_offer().is_empty() {
            self.gate_cursor = FRACTURE_STEP;
            self.boon_at = Some(self.steps);
            return;
        }
        let done = if index == 0 {
            self.field.bank()
        } else {
            self.field.dive_with(None)
        };
        if done {
            self.gate_cursor = 0;
            self.boon_at = None;
        }
    }

    /// Fracture step row `row`, once armed: a card dives with it, BACK
    /// returns to BANK and DIVE (the cursor on DIVE, armed again).
    fn fracture_choose(&mut self, row: usize) {
        if !self.gate_armed() {
            return;
        }
        let cards = self.fracture_offer().len();
        if row >= cards {
            self.gate_cursor = GATE_START;
            self.boon_at = Some(self.steps);
            return;
        }
        if self.dive_card(row) {
            self.gate_cursor = 0;
            self.boon_at = None;
        }
    }

    /// DIVE with card `card`.
    fn dive_card(&mut self, card: usize) -> bool {
        #[cfg(test)]
        if stand_in::CARDS.with(|c| c.borrow().is_some()) {
            // The stub core takes no card: note it, and dive as before.
            stand_in::TAKEN.with(|t| t.borrow_mut().push(card));
            return self.field.dive();
        }
        self.field.dive_with(Some(card))
    }

    /// A key on the fracture step: Up and Down walk the cards and BACK,
    /// Left and Right the two cards, Fire or Start takes.
    fn fracture_key(&mut self, key: Key) -> bool {
        let rows = self.fracture_offer().len() + 1;
        let row = self.fracture_row().min(rows - 1);
        let to = match key {
            Key::Up => (row + rows - 1) % rows,
            Key::Down => (row + 1) % rows,
            Key::Left => 0,
            Key::Right => (rows - 2).min(1),
            Key::Fire | Key::Start => {
                self.fracture_choose(row);
                return true;
            }
            _ => return false,
        };
        self.gate_cursor = FRACTURE_STEP + to;
        true
    }

    /// A key at the gate: Up and Down walk the boons, Left and Right
    /// BANK and DIVE, Fire or Start takes. Whether it was the gate's.
    pub(super) fn gate_key(&mut self, key: Key) -> bool {
        let Some(gate) = self.at_gate() else {
            return false;
        };
        let open = gate.open();
        let boons = gate.boons.len();
        if self.fracture_step() {
            return self.fracture_key(key);
        }
        match key {
            Key::Up | Key::Down if !open => {
                let by = if key == Key::Up { boons - 1 } else { 1 };
                self.gate_cursor = (self.gate_cursor + by) % boons.max(1);
            }
            Key::Left if open => self.gate_cursor = 0,
            Key::Right if open => self.gate_cursor = 1,
            Key::Fire | Key::Start if !open => self.take_boon(self.gate_cursor),
            Key::Fire | Key::Start => self.gate_choose(self.gate_cursor),
            _ => return false,
        }
        true
    }

    /// A tap at the gate: a boon row takes it, BANK or DIVE (once armed)
    /// chooses. Whether it landed on one of them.
    pub(super) fn gate_tap(&mut self, pos: (i32, i32), layout: &Layout) -> bool {
        let Some(gate) = self.at_gate() else {
            return false;
        };
        if self.fracture_step() {
            let cards = self.fracture_offer().len();
            let hit = (0..=cards).find(|&i| {
                let rect = if i < cards {
                    lanes::fracture_card(i)
                } else {
                    lanes::back_row()
                };
                full_hit(lanes::on_canvas(rect, layout), pos)
            });
            let Some(row) = hit else {
                return false;
            };
            if self.gate_armed() {
                self.gate_cursor = FRACTURE_STEP + row;
            }
            self.fracture_choose(row);
            return true;
        }
        if !gate.open() {
            let hit = (0..gate.boons.len())
                .find(|&i| full_hit(lanes::on_canvas(lanes::boon_row(i), layout), pos));
            if let Some(i) = hit {
                self.gate_cursor = i;
                self.take_boon(i);
                return true;
            }
            return false;
        }
        let hit = (0..2).find(|&i| full_hit(lanes::on_canvas(lanes::choice_card(i), layout), pos));
        if let Some(i) = hit {
            if self.gate_armed() {
                self.gate_cursor = i;
            }
            self.gate_choose(i);
            return true;
        }
        false
    }
}

/// Stand-ins for the core's fracture state in tests, until the rules
/// track deals cards and ranks (phase 0 stubs offer none and give
/// `Fractures` no setter): the cards on offer, the fractures held, and
/// the cards a DIVE took.
#[cfg(test)]
pub mod stand_in {
    use skyfire_core::Fracture;
    use std::cell::RefCell;

    thread_local! {
        pub static CARDS: RefCell<Option<Vec<Fracture>>> = const { RefCell::new(None) };
        pub static HELD: RefCell<Option<Vec<(Fracture, u8)>>> = const { RefCell::new(None) };
        pub static TAKEN: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    }

    /// Offer `cards` and hold `held` on this thread from now on.
    pub fn set(cards: &[Fracture], held: &[(Fracture, u8)]) {
        CARDS.with(|c| *c.borrow_mut() = Some(cards.to_vec()));
        HELD.with(|h| *h.borrow_mut() = Some(held.to_vec()));
        TAKEN.with(|t| t.borrow_mut().clear());
    }

    /// The cards taken since [`set`].
    pub fn taken() -> Vec<usize> {
        TAKEN.with(|t| t.borrow().clone())
    }
}
