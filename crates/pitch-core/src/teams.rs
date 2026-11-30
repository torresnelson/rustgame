//! The league: 15 original teams, one per home city. Only the city or
//! region names are real; every nickname was made up for this game and
//! there are no players' names or logos. The team's colours live with
//! the drawing (the game crate's palette), indexed like [`TEAMS`].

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
}

impl Team {
    /// City and nickname, as on the team picker.
    pub fn full_name(&self) -> String {
        format!("{} {}", self.city, self.name)
    }
}

const fn team(city: &'static str, name: &'static str, code: &'static str, turf: bool) -> Team {
    Team {
        city,
        name,
        code,
        turf,
    }
}

/// Every team, in the order the picker cycles through them.
pub const TEAMS: [Team; 15] = [
    team("BALTIMORE", "BEACONS", "BAL", false),
    team("BOSTON", "HARBORS", "BOS", false),
    team("NEW YORK", "SKYLINES", "NYC", false),
    team("TAMPA BAY", "MANGROVES", "TBY", true),
    team("TORONTO", "RAVINES", "TOR", true),
    team("CHICAGO", "RAILCARS", "CHI", false),
    team("CLEVELAND", "FURNACES", "CLE", false),
    team("DETROIT", "SPARKPLUGS", "DET", false),
    team("KANSAS CITY", "FOUNTAINS", "KCY", false),
    team("MINNESOTA", "SNOWSHOES", "MIN", true),
    team("HOUSTON", "ORBITERS", "HOU", true),
    team("LOS ANGELES", "FREEWAYS", "LAX", false),
    team("SACRAMENTO", "GOLDPANS", "SAC", false),
    team("SEATTLE", "FERRIES", "SEA", false),
    team("TEXAS", "WINDMILLS", "TEX", false),
];
