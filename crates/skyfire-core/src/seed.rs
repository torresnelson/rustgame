//! Seed codes: a run's seed as eight symbols a player can read, type and
//! share. Seven symbols carry the seed's [`SEED_BITS`] bits, five each,
//! most significant first; the eighth is a check symbol, so any one
//! symbol typed wrong is refused (and most swaps of two neighbours too).
//! The alphabet has 32 symbols and leaves out 0, 1, I and O, which read
//! alike in the 5x7 font.

use std::fmt;

/// The symbols, in value order (0 to 31).
pub const ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
/// Symbols in a code: seven of seed, one check.
pub const CODE_LEN: usize = 8;
/// Bits of seed a code carries (seven symbols of five bits).
pub const SEED_BITS: u32 = 35;
/// The bits of a run's seed that a code keeps: the game masks its seeds
/// with it ([`run_seed`]), so every run has a code.
pub const SEED_MASK: u64 = (1 << SEED_BITS) - 1;

/// A run's seed as the code a player sees: [`run_seed`] bits of it.
pub fn run_seed(seed: u64) -> u64 {
    seed & SEED_MASK
}

/// A seed code: eight symbol values (0 to 31), the last the check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeedCode([u8; CODE_LEN]);

/// Why a typed code was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeError {
    /// Not eight symbols (spaces and dashes left out): how many there were.
    Length(usize),
    /// A character outside the alphabet, at this symbol (0 first).
    Symbol(usize),
    /// Eight good symbols whose check does not match: a typo.
    Check,
}

impl SeedCode {
    /// The code of `seed`'s low [`SEED_BITS`] bits.
    pub fn from_seed(seed: u64) -> Self {
        let seed = run_seed(seed);
        let mut symbols = [0u8; CODE_LEN];
        for (k, symbol) in symbols.iter_mut().take(CODE_LEN - 1).enumerate() {
            let shift = 5 * (CODE_LEN - 2 - k);
            *symbol = ((seed >> shift) & 31) as u8;
        }
        symbols[CODE_LEN - 1] = check_of(&symbols);
        Self(symbols)
    }

    /// The seed it carries (under [`SEED_MASK`]).
    pub fn seed(self) -> u64 {
        self.0[..CODE_LEN - 1]
            .iter()
            .fold(0u64, |seed, &s| (seed << 5) | u64::from(s))
    }

    /// A code from eight symbol values (a touch wheel's slots), checked.
    pub fn from_symbols(symbols: [u8; CODE_LEN]) -> Result<Self, CodeError> {
        if let Some(at) = symbols.iter().position(|&s| s >= 32) {
            return Err(CodeError::Symbol(at));
        }
        if symbols[CODE_LEN - 1] != check_of(&symbols) {
            return Err(CodeError::Check);
        }
        Ok(Self(symbols))
    }

    /// A typed code: eight symbols, upper or lower case, spaces and
    /// dashes ignored; refused when a character is not in the alphabet
    /// or the check does not match.
    pub fn parse(text: &str) -> Result<Self, CodeError> {
        let chars: Vec<char> = text.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
        if chars.len() != CODE_LEN {
            return Err(CodeError::Length(chars.len()));
        }
        let mut symbols = [0u8; CODE_LEN];
        for (k, c) in chars.into_iter().enumerate() {
            symbols[k] = symbol_value(c).ok_or(CodeError::Symbol(k))?;
        }
        Self::from_symbols(symbols)
    }

    /// The eight symbol values, the check last.
    pub fn symbols(self) -> [u8; CODE_LEN] {
        self.0
    }

    /// The eight characters, no space (`KX7M4QPA`).
    pub fn text(self) -> String {
        self.0
            .iter()
            .map(|&s| ALPHABET[s as usize] as char)
            .collect()
    }

    /// Two groups of four (`KX7M 4QPA`), as the screens show it.
    pub fn spaced(self) -> String {
        let text = self.text();
        format!("{} {}", &text[..4], &text[4..])
    }
}

impl fmt::Display for SeedCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.spaced())
    }
}

/// The value of symbol `c` (either case), if it is in the alphabet.
pub fn symbol_value(c: char) -> Option<u8> {
    let c = c.to_ascii_uppercase();
    ALPHABET
        .iter()
        .position(|&a| a as char == c)
        .map(|v| v as u8)
}

/// The symbol of value `value` (0 to 31).
pub fn symbol(value: u8) -> char {
    ALPHABET[(value & 31) as usize] as char
}

/// The check symbol of a code's first seven symbols: their sum, each
/// times an odd weight (1, 3, ... 13), modulo 32. An odd weight times
/// any change of one symbol (1 to 31) is never a multiple of 32, so a
/// single wrong symbol always changes the check; neighbours' weights
/// differ by 2, so swapping two neighbours is caught unless their values
/// differ by 16.
pub fn check_of(symbols: &[u8; CODE_LEN]) -> u8 {
    let sum: u32 = symbols[..CODE_LEN - 1]
        .iter()
        .enumerate()
        .map(|(k, &s)| (2 * k as u32 + 1) * u32::from(s))
        .sum();
    (sum % 32) as u8
}
