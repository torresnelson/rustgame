//! SETUP's seed entry (`plans/claude/ui/skyfire-round14.md`): eight
//! wheels of the code's 32 symbols, spun by a tap on the symbol shown
//! above or below the window, by a drag, or set by a typed key; whether
//! the code reads (its check symbol) once all eight are set. The code's
//! rules (alphabet, check, seed) are the core's; this is the screen
//! state only.

use sandbox_ui::PointerId;

/// The symbols of a run code, in wheel order: no 0, 1, I or O, which
/// read alike in the 5x7 font.
pub const ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
/// Symbols in a code: seven of the seed and a check.
pub const CODE_LEN: usize = 8;
/// A drag this many canvas px up or down turns a wheel one symbol.
pub const DRAG_PITCH: i32 = 14;
/// A refused key or FLY lights the status line gold this long.
pub const NUDGE_STEPS: u64 = 40;
/// A wheel's roll after a spin: the new symbol slides into the window
/// from this many px off, a px a step (inside the window's slack).
pub const ROLL_STEPS: u64 = 4;

/// What a typed key means on the wheels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// A code symbol: its place in `ALPHABET`.
    Symbol(u8),
    /// A letter or digit the codes leave out (0, 1, I, O).
    Unused,
}

/// The place in `ALPHABET` of `c` (either case), or `Unused` for one
/// the codes leave out; `None` for anything else.
pub fn typed(c: char) -> Option<Typed> {
    let c = c.to_ascii_uppercase();
    if let Some(at) = ALPHABET.iter().position(|&s| char::from(s) == c) {
        return Some(Typed::Symbol(at as u8));
    }
    matches!(c, '0' | '1' | 'I' | 'O').then_some(Typed::Unused)
}

/// The wheels' state now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not all eight set: how many are.
    Short(usize),
    /// All set and the check reads: the run's seed.
    Ready(u64),
    /// All set and the check fails: a symbol is wrong.
    Refused,
}

/// The seed entry open on SETUP.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// Each wheel's symbol (a place in `ALPHABET`), or none yet.
    pub slots: [Option<u8>; CODE_LEN],
    /// The wheel the keys act on.
    pub cursor: usize,
    /// The step a refused key or FLY came, and why (`true`: a symbol
    /// the codes leave out), for the status line's nudge.
    pub nudge: Option<(u64, bool)>,
    /// The last spin: the wheel, which way (-1 back, 1 on) and the
    /// step, for its roll.
    pub roll: Option<(usize, i32, u64)>,
    /// A finger turning a wheel: the pointer, the wheel, the y it was
    /// pressed at and the wheel's symbol then.
    pub drag: Option<(PointerId, usize, i32, Option<u8>)>,
}

impl Entry {
    /// An entry showing `code` (the last one flown), its cursor on the
    /// first wheel; blank wheels where `code` has no symbol.
    pub fn with(code: &str) -> Entry {
        let mut entry = Entry::default();
        let symbols = code.chars().filter(|c| !c.is_whitespace());
        for (slot, c) in entry.slots.iter_mut().zip(symbols) {
            if let Some(Typed::Symbol(at)) = typed(c) {
                *slot = Some(at);
            }
        }
        entry
    }

    /// The code as typed, blank wheels as `-`, in two groups of four:
    /// `KX7M 4QPA`.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for (i, slot) in self.slots.iter().enumerate() {
            if i == CODE_LEN / 2 {
                text.push(' ');
            }
            text.push(slot.map_or('-', |at| char::from(ALPHABET[at as usize])));
        }
        text
    }

    /// The code without its space, once all eight wheels are set.
    pub fn code(&self) -> Option<String> {
        self.slots
            .iter()
            .map(|slot| slot.map(|at| char::from(ALPHABET[at as usize])))
            .collect()
    }

    /// Where the wheels stand, reading the code with `parse`.
    pub fn status(&self, parse: impl Fn(&str) -> Option<u64>) -> Status {
        match self.code() {
            None => Status::Short(self.slots.iter().flatten().count()),
            Some(code) => parse(&code).map_or(Status::Refused, Status::Ready),
        }
    }

    /// Turn wheel `slot` by `by` symbols (a blank one starts at the
    /// first symbol going on, the last going back).
    pub fn spin(&mut self, slot: usize, by: i32, step: u64) {
        let Some(at) = self.slots.get_mut(slot) else {
            return;
        };
        let n = ALPHABET.len() as i32;
        let from = match (*at, by.signum()) {
            (Some(at), _) => i32::from(at),
            (None, 1) => -1,
            (None, _) => 0,
        };
        *at = Some((from + by).rem_euclid(n) as u8);
        self.cursor = slot;
        self.roll = Some((slot, by.signum(), step));
    }

    /// A typed key: a symbol sets the wheel under the cursor and moves
    /// it on; a left-out one nudges.
    pub fn type_key(&mut self, typed: Typed, step: u64) {
        match typed {
            Typed::Symbol(at) => {
                self.slots[self.cursor] = Some(at);
                self.roll = Some((self.cursor, 1, step));
                self.cursor = (self.cursor + 1).min(CODE_LEN - 1);
            }
            Typed::Unused => self.nudge = Some((step, true)),
        }
    }

    /// Backspace: clear the wheel under the cursor, or the one before
    /// it when that is already blank.
    pub fn erase(&mut self) {
        if self.slots[self.cursor].is_none() && self.cursor > 0 {
            self.cursor -= 1;
        }
        self.slots[self.cursor] = None;
    }

    /// Move the cursor one wheel left (-1) or right (1), staying on the
    /// wheels.
    pub fn step_cursor(&mut self, by: i32) {
        let to = (self.cursor as i32 + by).clamp(0, CODE_LEN as i32 - 1);
        self.cursor = to as usize;
    }

    /// A finger on wheel `slot` moved to `y`: the wheel follows, a
    /// symbol every `DRAG_PITCH` px (down brings the symbols above in).
    pub fn follow(&mut self, id: PointerId, y: i32, step: u64) {
        let Some((finger, slot, from_y, from)) = self.drag else {
            return;
        };
        if finger != id {
            return;
        }
        let turns = (from_y - y) / DRAG_PITCH;
        if turns == 0 && from.is_none() {
            return;
        }
        let base = match from {
            Some(at) => i32::from(at),
            None if turns > 0 => -1,
            None => 0,
        };
        let n = ALPHABET.len() as i32;
        let want = Some((base + turns).rem_euclid(n) as u8);
        if self.slots[slot] != want {
            self.slots[slot] = want;
            self.roll = Some((slot, if y < from_y { 1 } else { -1 }, step));
        }
    }

    /// The wheel's neighbours of the symbol at `at`: the one above (back)
    /// and below (on), as the drum shows them.
    pub fn neighbours(at: Option<u8>) -> (char, char) {
        let n = ALPHABET.len() as i32;
        let symbol = |i: i32| char::from(ALPHABET[i.rem_euclid(n) as usize]);
        match at {
            Some(at) => (symbol(i32::from(at) - 1), symbol(i32::from(at) + 1)),
            None => (symbol(-1), symbol(0)),
        }
    }
}

/// Stand-in for the core's code rules until `skyfire-round14-core`
/// lands: 35 bits as seven symbols, then a weighted check symbol.
pub mod stand_in {
    use super::{ALPHABET, CODE_LEN};

    /// A run seed keeps this many bits.
    pub const SEED_BITS: u32 = 35;

    /// The seed a run flies from `seed` (its low 35 bits).
    pub fn run_seed(seed: u64) -> u64 {
        seed & ((1 << SEED_BITS) - 1)
    }

    fn check(values: &[u8]) -> u8 {
        let sum: u32 = values
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as u32 + 1) * u32::from(v))
            .sum();
        (sum % 31) as u8
    }

    /// The code of `seed`: eight symbols, the last the check.
    pub fn seed_code(seed: u64) -> [u8; CODE_LEN] {
        let seed = run_seed(seed);
        let mut values = [0u8; CODE_LEN];
        for (i, v) in values.iter_mut().take(CODE_LEN - 1).enumerate() {
            *v = ((seed >> (5 * (CODE_LEN - 2 - i))) & 31) as u8;
        }
        values[CODE_LEN - 1] = check(&values[..CODE_LEN - 1]);
        values.map(|v| ALPHABET[v as usize])
    }

    /// The seed of `code`, if its check reads.
    pub fn parse_code(code: &str) -> Option<u64> {
        let values: Vec<u8> = code
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .map(|b| ALPHABET.iter().position(|&s| s == b.to_ascii_uppercase()))
            .collect::<Option<Vec<usize>>>()?
            .into_iter()
            .map(|v| v as u8)
            .collect();
        if values.len() != CODE_LEN || check(&values[..CODE_LEN - 1]) != values[CODE_LEN - 1] {
            return None;
        }
        Some(
            values[..CODE_LEN - 1]
                .iter()
                .fold(0u64, |seed, &v| (seed << 5) | u64::from(v)),
        )
    }
}

/// `code` as players read it: two groups of four (`KX7M 4QPA`).
pub fn spaced(code: &[u8; CODE_LEN]) -> String {
    let text: String = code.iter().map(|&b| char::from(b)).collect();
    format!("{} {}", &text[..CODE_LEN / 2], &text[CODE_LEN / 2..])
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_ui::pixel::text::drawable;

    fn parse_all(code: &str) -> Option<u64> {
        (code != "22222222").then_some(7)
    }

    #[test]
    fn the_alphabet_leaves_out_lookalikes_and_can_be_drawn() {
        assert_eq!(ALPHABET.len(), 32);
        let text = std::str::from_utf8(ALPHABET).unwrap();
        assert!(drawable(text));
        for c in ['0', '1', 'I', 'O'] {
            assert!(!text.contains(c));
            assert_eq!(typed(c), Some(Typed::Unused));
        }
        assert_eq!(typed('k'), Some(Typed::Symbol(17)));
        assert_eq!(typed('2'), Some(Typed::Symbol(0)));
        assert_eq!(typed('-'), None);
    }

    #[test]
    fn wheels_spin_both_ways_and_wrap() {
        let mut entry = Entry::default();
        entry.spin(0, 1, 0);
        assert_eq!(entry.text(), "2--- ----");
        entry.spin(1, -1, 0);
        assert_eq!(entry.text(), "2Z-- ----");
        entry.spin(1, 1, 0);
        assert_eq!(entry.text(), "22-- ----");
        assert_eq!(entry.cursor, 1);
        assert_eq!(Entry::neighbours(Some(0)), ('Z', '3'));
    }

    #[test]
    fn typing_fills_left_to_right_and_backspace_erases() {
        let mut entry = Entry::default();
        for c in "KX7M4QPA".chars() {
            let Some(t) = typed(c) else { panic!() };
            entry.type_key(t, 0);
        }
        assert_eq!(entry.text(), "KX7M 4QPA");
        assert_eq!(entry.code().as_deref(), Some("KX7M4QPA"));
        assert_eq!(entry.cursor, CODE_LEN - 1);
        entry.erase();
        entry.erase();
        assert_eq!(entry.text(), "KX7M 4Q--");
        assert_eq!(entry.cursor, 6);
        assert_eq!(entry.status(parse_all), Status::Short(6));
        entry.type_key(Typed::Unused, 5);
        assert_eq!(entry.nudge, Some((5, true)));
        assert_eq!(entry.text(), "KX7M 4Q--");
    }

    #[test]
    fn the_status_reads_the_check() {
        assert_eq!(Entry::with("KX7M 4QPA").status(parse_all), Status::Ready(7));
        assert_eq!(Entry::with("22222222").status(parse_all), Status::Refused);
        assert_eq!(Entry::with("").status(parse_all), Status::Short(0));
        assert_eq!(Entry::with("K0").text(), "K--- ----");
    }

    #[test]
    fn a_drag_turns_a_wheel_a_symbol_a_pitch() {
        let finger = PointerId::Touch(1);
        let mut entry = Entry::with("KX7M4QPA");
        entry.drag = Some((finger, 0, 100, entry.slots[0]));
        entry.follow(finger, 100 - DRAG_PITCH * 2, 0);
        assert_eq!(entry.text(), "MX7M 4QPA");
        entry.follow(finger, 100 + DRAG_PITCH, 0);
        assert_eq!(entry.text(), "JX7M 4QPA");
        entry.follow(PointerId::Touch(2), 0, 0);
        assert_eq!(entry.text(), "JX7M 4QPA");
    }
}
