//! The league: 15 original teams, one per home city. Only the city or
//! region names are real; every nickname was made up for this game, and
//! so are the players' names ([`crate::roster`]); there are no logos.
//!
//! Each team has a character: a style shown on the team picker and a
//! lean in its batters' and pitchers' ratings (a sluggers' club, a
//! speed club, a staff of control pitchers...), so no two play alike.
//! Kit colours are indices into [`COLORS`], named after the master
//! palette colours the game crate draws them in.

/// The kit colours a team (built in or custom) can wear, by name; the
/// game crate maps each to its master palette colour, in this order.
pub const COLORS: [&str; 31] = [
    "GREY", "SILVER", "WHITE", "NAVY", "BLUE", "AZURE", "SKY", "ICE", "INDIGO", "LAVENDER",
    "PURPLE", "MAGENTA", "ORCHID", "MAROON", "RED", "SCARLET", "SALMON", "RUST", "COPPER", "UMBER",
    "BROWN", "GOLD", "SAND", "CREAM", "FOREST", "GREEN", "LEAF", "LIME", "SLATE", "TEAL", "MINT",
];

/// Indices into [`COLORS`], for the table below.
mod ink {
    pub const SILVER: u8 = 1;
    pub const WHITE: u8 = 2;
    pub const NAVY: u8 = 3;
    pub const BLUE: u8 = 4;
    pub const AZURE: u8 = 5;
    pub const SKY: u8 = 6;
    pub const ICE: u8 = 7;
    pub const INDIGO: u8 = 8;
    pub const PURPLE: u8 = 10;
    pub const MAROON: u8 = 13;
    pub const RED: u8 = 14;
    pub const SCARLET: u8 = 15;
    pub const SALMON: u8 = 16;
    pub const RUST: u8 = 17;
    pub const COPPER: u8 = 18;
    pub const UMBER: u8 = 19;
    pub const GOLD: u8 = 21;
    pub const SAND: u8 = 22;
    pub const CREAM: u8 = 23;
    pub const FOREST: u8 = 24;
    pub const LIME: u8 = 27;
    pub const SLATE: u8 = 28;
    pub const TEAL: u8 = 29;
    pub const MINT: u8 = 30;
}

use ink::*;

/// One team of the league.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Team {
    /// The home city or region, upper case (the font has no lower case).
    pub city: &'static str,
    /// The invented nickname.
    pub name: &'static str,
    /// Three letters for the line score.
    pub code: &'static str,
    /// The home park has artificial turf: grounders run faster there.
    pub turf: bool,
    /// Jersey and trim, indices into [`COLORS`].
    pub kit: [u8; 2],
    /// The team's style in a word or two, for the picker.
    pub style: &'static str,
    /// Added to every batter's contact, power, speed and fielding.
    pub bats: [i8; 4],
    /// Added to every pitcher's velocity, break, control and stamina.
    pub arms: [i8; 4],
}

impl Team {
    /// City and nickname, as on the team picker.
    pub fn full_name(&self) -> String {
        format!("{} {}", self.city, self.name)
    }
}

#[allow(clippy::too_many_arguments)] // a table row: one argument per column
const fn team(
    city: &'static str,
    name: &'static str,
    code: &'static str,
    turf: bool,
    kit: [u8; 2],
    style: &'static str,
    bats: [i8; 4],
    arms: [i8; 4],
) -> Team {
    Team {
        city,
        name,
        code,
        turf,
        kit,
        style,
        bats,
        arms,
    }
}

/// Every team, in the order the picker cycles through them. Columns:
/// city, nickname, code, turf, kit, style, batting lean (contact, power,
/// speed, fielding), pitching lean (velocity, break, control, stamina).
#[rustfmt::skip]
pub const TEAMS: [Team; 15] = [
    team("BALTIMORE", "BEACONS", "BAL", false, [COPPER, CREAM], "GLOVES", [0, 0, 0, 2], [0, 0, 1, 1]),
    team("BOSTON", "HARBORS", "BOS", false, [NAVY, SCARLET], "SLUGGERS", [0, 2, -1, 0], [0, 0, 0, -1]),
    team("NEW YORK", "SKYLINES", "NYC", false, [SLATE, SILVER], "ALL STARS", [1, 1, 0, 0], [1, 0, 0, 0]),
    team("TAMPA BAY", "MANGROVES", "TBY", true, [TEAL, LIME], "SPEED", [0, -1, 2, 0], [0, 1, 0, 0]),
    team("TORONTO", "RAVINES", "TOR", true, [BLUE, WHITE], "CONTACT", [2, -1, 0, 0], [0, 0, 1, 0]),
    team("CHICAGO", "RAILCARS", "CHI", false, [MAROON, SILVER], "BIG BATS", [-1, 2, 0, -1], [0, 0, 0, 0]),
    team("CLEVELAND", "FURNACES", "CLE", false, [RED, GOLD], "FIREBALLERS", [0, 0, 0, 0], [2, 0, -1, 0]),
    team("DETROIT", "SPARKPLUGS", "DET", false, [INDIGO, SAND], "HUSTLE", [1, 0, 1, 0], [0, 0, 0, 0]),
    team("KANSAS CITY", "FOUNTAINS", "KCY", false, [AZURE, ICE], "RUNNERS", [0, -1, 2, 1], [0, 0, 0, -1]),
    team("MINNESOTA", "SNOWSHOES", "MIN", true, [PURPLE, CREAM], "CONTROL", [0, 0, 0, 0], [-1, 0, 2, 1]),
    team("HOUSTON", "ORBITERS", "HOU", true, [RUST, GOLD], "CONTENDERS", [1, 1, 0, 0], [0, 1, 0, 0]),
    team("LOS ANGELES", "FREEWAYS", "LAX", false, [SKY, NAVY], "POWER ARMS", [0, 1, 0, -1], [1, 1, 0, 0]),
    team("SACRAMENTO", "GOLDPANS", "SAC", false, [GOLD, UMBER], "UNDERDOGS", [-1, -1, 0, 0], [0, 0, 0, 1]),
    team("SEATTLE", "FERRIES", "SEA", false, [FOREST, MINT], "BENDERS", [0, 0, 0, 0], [0, 2, 0, 0]),
    team("TEXAS", "WINDMILLS", "TEX", false, [SALMON, MAROON], "ALL OR NOTHING", [-2, 3, 0, 0], [0, 0, -1, 0]),
];
