//! The gate after a zone's boss, as the pilot works it: the boon rows,
//! then BANK and DIVE once armed, by key or tap. The cursor and the
//! boon's step live on [`Game`] (`gate_cursor`, `boon_at`); the rules
//! are the core's ([`skyfire_core::zone::Gate`]).

use super::*;

/// After the gate's boon is taken, BANK and DIVE are dim and take
/// nothing this long (0.75 s): a key mashed or held through the boon
/// never falls through to BANK, which ends the run (round fifteen).
pub const GATE_ARM_STEPS: u64 = 45;
/// The gate's cursor after the boon: DIVE, so Fire mashed past the arm
/// time flies on rather than ending the run.
pub const GATE_START: usize = 1;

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

    /// BANK (0) or DIVE (1), once armed.
    fn gate_choose(&mut self, index: usize) {
        if !self.gate_armed() {
            return;
        }
        let done = if index == 0 {
            self.field.bank()
        } else {
            self.field.dive()
        };
        if done {
            self.gate_cursor = 0;
            self.boon_at = None;
        }
    }

    /// A key at the gate: Up and Down walk the boons, Left and Right
    /// BANK and DIVE, Fire or Start takes. Whether it was the gate's.
    pub(super) fn gate_key(&mut self, key: Key) -> bool {
        let Some(gate) = self.at_gate() else {
            return false;
        };
        let open = gate.open();
        let boons = gate.boons.len();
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
