//! Players and clubs: each player's role and four ratings, a club's
//! roster (nine in the lineup, two on the bench, a starter and two
//! relievers), the money a club earns from its games and spends on
//! ratings, and the line of text a custom club is saved as.
//!
//! Ratings are levels from [`LEVEL_MIN`] to [`LEVEL_MAX`], 5 being an
//! average player. A batter's four are contact, power, speed and
//! fielding; a pitcher's are velocity, break, control and stamina. What
//! each does in play is in [`crate::pitch`] (contact, power, velocity,
//! break, control, fatigue) and [`crate::field`] (speed, fielding).
//!
//! The 15 built-in clubs are made from [`crate::teams::TEAMS`]: every
//! player starts at the average, then takes his role's strengths, his
//! team's lean and a small steady variation. Custom clubs start a little
//! below average with some money to grow.

use crate::teams::{COLORS, TEAMS};

/// The lowest, average and highest rating.
pub const LEVEL_MIN: u8 = 1;
pub const LEVEL_AVG: u8 = 5;
pub const LEVEL_MAX: u8 = 9;
/// Batters in the lineup, on the bench, and pitchers.
pub const LINEUP: usize = 9;
pub const BENCH: usize = 2;
pub const PITCHERS: usize = 3;
/// Players on a roster: lineup, bench, then pitchers.
pub const ROSTER: usize = LINEUP + BENCH + PITCHERS;
/// The roster slot of the starting pitcher; relievers follow.
pub const STARTER: usize = LINEUP + BENCH;
/// The longest player name, city and team nickname.
pub const NAME_LEN: usize = 8;
pub const CITY_LEN: usize = 12;
pub const TEAM_LEN: usize = 10;
/// The letters a name may use (the on-screen picker's keys).
pub const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -.";
/// The fielding position of each lineup slot (the last is the
/// designated hitter, who does not field).
pub const POSITIONS: [&str; LINEUP] = ["CF", "SS", "1B", "3B", "LF", "RF", "2B", "C", "DH"];

/// Money a custom club starts with.
pub const START_MONEY: u32 = 200;
/// Pay for a game: a win, a tie, a loss, then extras for good plays.
pub const WIN_PAY: u32 = 100;
pub const TIE_PAY: u32 = 60;
pub const LOSS_PAY: u32 = 40;
pub const RUN_PAY: u32 = 5;
pub const HOME_RUN_PAY: u32 = 10;
pub const STRIKEOUT_PAY: u32 = 3;
pub const DOUBLE_PLAY_PAY: u32 = 10;
/// A club holds at most this much.
pub const MONEY_MAX: u32 = 99_999;
/// Raising a rating from level 1 costs this, each level above costs
/// [`UPGRADE_STEP`] more: 40, 70, 100 ... 250 to reach the top.
pub const UPGRADE_BASE: u32 = 40;
pub const UPGRADE_STEP: u32 = 30;

/// What a player does best.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Hits it far, misses more, runs slowly.
    Slugger,
    /// Meets the ball: a wide timing window.
    Contact,
    /// Fast on the bases and in the field.
    Speedster,
    /// Pitches deep into the game.
    Starter,
    /// Throws hard and breaks sharply for a short spell.
    Reliever,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Slugger,
        Role::Contact,
        Role::Speedster,
        Role::Starter,
        Role::Reliever,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Role::Slugger => "SLUGGER",
            Role::Contact => "CONTACT",
            Role::Speedster => "SPEEDSTER",
            Role::Starter => "STARTER",
            Role::Reliever => "RELIEVER",
        }
    }

    pub fn pitcher(self) -> bool {
        matches!(self, Role::Starter | Role::Reliever)
    }

    /// Added to the role's four ratings.
    fn lean(self) -> [i8; 4] {
        match self {
            Role::Slugger => [-1, 2, -1, 0],
            Role::Contact => [2, -1, 0, 0],
            Role::Speedster => [0, -2, 3, 1],
            Role::Starter => [0, 0, 0, 3],
            Role::Reliever => [1, 1, -1, -2],
        }
    }

    fn letter(self) -> char {
        match self {
            Role::Slugger => 'S',
            Role::Contact => 'C',
            Role::Speedster => 'R',
            Role::Starter => 'P',
            Role::Reliever => 'L',
        }
    }

    fn from_letter(c: char) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.letter() == c)
    }
}

/// The roles down a roster: the lineup, the bench, the pitchers.
pub const ROLES: [Role; ROSTER] = [
    Role::Speedster,
    Role::Contact,
    Role::Slugger,
    Role::Slugger,
    Role::Contact,
    Role::Slugger,
    Role::Contact,
    Role::Contact,
    Role::Slugger,
    Role::Contact,
    Role::Speedster,
    Role::Starter,
    Role::Reliever,
    Role::Reliever,
];

/// The names of a batter's and of a pitcher's four ratings.
pub const BAT_RATINGS: [&str; 4] = ["CONTACT", "POWER", "SPEED", "FIELDING"];
pub const ARM_RATINGS: [&str; 4] = ["VELOCITY", "BREAK", "CONTROL", "STAMINA"];

/// One player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub role: Role,
    /// Batters: contact, power, speed, fielding. Pitchers: velocity,
    /// break, control, stamina.
    pub levels: [u8; 4],
}

impl Player {
    pub fn pitcher(&self) -> bool {
        self.role.pitcher()
    }

    /// The names of this player's four ratings.
    pub fn rating_names(&self) -> [&'static str; 4] {
        if self.pitcher() {
            ARM_RATINGS
        } else {
            BAT_RATINGS
        }
    }

    pub fn contact(&self) -> u8 {
        self.bat(0)
    }

    pub fn power(&self) -> u8 {
        self.bat(1)
    }

    pub fn speed(&self) -> u8 {
        self.bat(2)
    }

    /// Fielding range, arm and sure hands (pitchers field as average).
    pub fn fielding(&self) -> u8 {
        self.bat(3)
    }

    fn bat(&self, i: usize) -> u8 {
        if self.pitcher() {
            LEVEL_AVG
        } else {
            self.levels[i]
        }
    }
}

/// The cost of raising a rating from `level` to the next, or `None` at
/// the top.
pub fn upgrade_cost(level: u8) -> Option<u32> {
    (level < LEVEL_MAX).then(|| UPGRADE_BASE + UPGRADE_STEP * u32::from(level.max(1) - 1))
}

/// Why an upgrade could not be bought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeError {
    /// The rating is at [`LEVEL_MAX`].
    Top,
    /// Not enough money.
    Money,
    /// No such player or rating.
    Missing,
}

/// What a side did in a game, for the pay and the over screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub runs: u32,
    pub hits: u32,
    pub home_runs: u32,
    /// Strikeouts by this side's pitchers.
    pub strikeouts: u32,
    /// Double and triple plays turned in the field.
    pub double_plays: u32,
    pub errors: u32,
}

/// The money a game earns: a win, tie or loss, plus runs, home runs,
/// strikeouts and double plays.
pub fn pay(won: Option<bool>, stats: &Stats) -> u32 {
    let base = match won {
        Some(true) => WIN_PAY,
        Some(false) => LOSS_PAY,
        None => TIE_PAY,
    };
    base + RUN_PAY * stats.runs
        + HOME_RUN_PAY * stats.home_runs
        + STRIKEOUT_PAY * stats.strikeouts
        + DOUBLE_PLAY_PAY * stats.double_plays
}

/// A team with its players: one of the built-in 15 or a custom one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Club {
    pub city: String,
    pub name: String,
    /// Three letters for the line score.
    pub code: String,
    /// Jersey and trim, indices into [`COLORS`].
    pub kit: [u8; 2],
    pub turf: bool,
    /// [`ROSTER`] players: the lineup in batting order, the bench, the
    /// starter, the relievers.
    pub players: Vec<Player>,
    /// Money to spend on ratings (custom clubs).
    pub money: u32,
}

/// A steady small variation, -1, 0 or 1, for a team's player's rating.
fn wobble(team: usize, slot: usize, rating: usize) -> i8 {
    let mut x = (team as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (slot as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (rating as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    x = x.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x ^= x >> 29;
    (x % 3) as i8 - 1
}

/// An invented surname for player `slot` of team `team` (built-in teams
/// 0 to 14, custom ones after), at most [`NAME_LEN`] letters and
/// different for every slot of a team.
pub fn default_name(team: usize, slot: usize) -> String {
    const FIRST: [&str; 18] = [
        "AB", "BAR", "COL", "DEL", "FEN", "GAR", "HAL", "JUN", "KEL", "LAR", "MOR", "NES", "OAK",
        "PEL", "QUIN", "ROS", "TAV", "WIL",
    ];
    const LAST: [&str; 13] = [
        "BY", "DEN", "SON", "TON", "LEY", "RICK", "MAN", "WELL", "OW", "ER", "IS", "ANO", "FORD",
    ];
    let a = (team * 7 + slot * 3) % FIRST.len();
    let b = (team * 5 + slot * 5) % LAST.len();
    format!("{}{}", FIRST[a], LAST[b])
}

/// Ratings from a base level plus leans, kept in range.
fn levels(base: i8, leans: &[[i8; 4]]) -> [u8; 4] {
    let mut out = [0; 4];
    for (i, level) in out.iter_mut().enumerate() {
        let sum: i8 = base + leans.iter().map(|l| l[i]).sum::<i8>();
        *level = sum.clamp(LEVEL_MIN as i8, LEVEL_MAX as i8) as u8;
    }
    out
}

/// The three letters of a nickname for the line score: its first
/// letters and digits, padded with X.
pub fn code_for(name: &str) -> String {
    let mut code: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(3)
        .collect();
    while code.len() < 3 {
        code.push('X');
    }
    code
}

/// `text` if it is a usable name of at most `max` letters from
/// [`LETTERS`] (not blank).
pub fn clean_name(text: &str, max: usize) -> Option<String> {
    let ok = !text.trim().is_empty()
        && text.chars().count() <= max
        && text.chars().all(|c| LETTERS.contains(c));
    ok.then(|| text.to_string())
}

/// The first line of a saved club.
const CLUB_TAG: &str = "C1";

impl Club {
    /// Built-in team `team` (an index into [`TEAMS`]).
    pub fn builtin(team: usize) -> Club {
        let t = TEAMS[team % TEAMS.len()];
        let players = ROLES
            .iter()
            .enumerate()
            .map(|(slot, &role)| {
                let lean = if role.pitcher() { t.arms } else { t.bats };
                let jitter: [i8; 4] = std::array::from_fn(|r| wobble(team, slot, r));
                Player {
                    name: default_name(team, slot),
                    role,
                    levels: levels(LEVEL_AVG as i8, &[role.lean(), lean, jitter]),
                }
            })
            .collect();
        Club {
            city: t.city.to_string(),
            name: t.name.to_string(),
            code: t.code.to_string(),
            kit: t.kit,
            turf: t.turf,
            players,
            money: 0,
        }
    }

    /// A new custom club for slot `slot`: an invented name, average
    /// minus one in every rating but its roles' strengths, and
    /// [`START_MONEY`] to spend.
    pub fn custom(slot: usize) -> Club {
        const NAMES: [&str; 4] = ["ROOKIES", "BUILDERS", "DREAMERS", "UPSTARTS"];
        const KITS: [[u8; 2]; 4] = [[14, 2], [5, 21], [25, 23], [10, 27]];
        let name = NAMES[slot % NAMES.len()];
        let players = ROLES
            .iter()
            .enumerate()
            .map(|(i, &role)| Player {
                name: default_name(TEAMS.len() + slot, i),
                role,
                levels: levels(LEVEL_AVG as i8 - 1, &[role.lean()]),
            })
            .collect();
        Club {
            city: "HOMETOWN".to_string(),
            name: name.to_string(),
            code: code_for(name),
            kit: KITS[slot % KITS.len()],
            turf: false,
            players,
            money: START_MONEY,
        }
    }

    /// A club where every rating is average, for tests and tuning.
    pub fn average() -> Club {
        let mut club = Club::custom(0);
        for p in &mut club.players {
            p.levels = [LEVEL_AVG; 4];
        }
        club
    }

    /// City and nickname.
    pub fn full_name(&self) -> String {
        format!("{} {}", self.city, self.name)
    }

    /// The starting pitcher and the relievers' roster slots.
    pub fn pitcher_slots() -> std::ops::Range<usize> {
        STARTER..ROSTER
    }

    /// Raise rating `rating` of player `slot` one level, paying for it.
    pub fn upgrade(&mut self, slot: usize, rating: usize) -> Result<u32, UpgradeError> {
        let level = *self
            .players
            .get(slot)
            .and_then(|p| p.levels.get(rating))
            .ok_or(UpgradeError::Missing)?;
        let cost = upgrade_cost(level).ok_or(UpgradeError::Top)?;
        if cost > self.money {
            return Err(UpgradeError::Money);
        }
        self.money -= cost;
        self.players[slot].levels[rating] += 1;
        Ok(cost)
    }

    /// Add a game's pay, up to [`MONEY_MAX`].
    pub fn earn(&mut self, amount: u32) {
        self.money = (self.money + amount).min(MONEY_MAX);
    }

    /// Swap two players if they may trade places: batters among the
    /// lineup and bench, pitchers among the pitchers.
    pub fn swap(&mut self, a: usize, b: usize) -> bool {
        let ok = a < ROSTER && b < ROSTER && a != b && (a < STARTER) == (b < STARTER);
        if ok {
            self.players.swap(a, b);
        }
        ok
    }

    /// The club as one line of text: `C1|city|name|jersey|trim|turf|money|`
    /// then a `name/role/levels` field per player (levels as four digits).
    pub fn save(&self) -> String {
        let mut parts = vec![
            CLUB_TAG.to_string(),
            self.city.clone(),
            self.name.clone(),
            self.kit[0].to_string(),
            self.kit[1].to_string(),
            u8::from(self.turf).to_string(),
            self.money.to_string(),
        ];
        for p in &self.players {
            let levels: String = p.levels.iter().map(u8::to_string).collect();
            parts.push(format!("{}/{}/{levels}", p.name, p.role.letter()));
        }
        parts.join("|")
    }

    /// A club saved by [`Club::save`]; `None` if the text is not one (a
    /// wrong tag, a bad name, colour, role or rating, or the wrong
    /// number of players).
    pub fn load(text: &str) -> Option<Club> {
        let parts: Vec<&str> = text.trim().split('|').collect();
        if parts.len() != 7 + ROSTER || parts[0] != CLUB_TAG {
            return None;
        }
        let color = |s: &str| {
            s.parse::<u8>()
                .ok()
                .filter(|&c| (c as usize) < COLORS.len())
        };
        let name = clean_name(parts[2], TEAM_LEN)?;
        let mut players = Vec::with_capacity(ROSTER);
        for (slot, field) in parts[7..].iter().enumerate() {
            let mut bits = field.split('/');
            let (Some(player), Some(role), Some(digits), None) =
                (bits.next(), bits.next(), bits.next(), bits.next())
            else {
                return None;
            };
            let mut letters = role.chars();
            let role = Role::from_letter(letters.next()?).filter(|_| letters.next().is_none())?;
            if role.pitcher() != (slot >= STARTER) || digits.len() != 4 {
                return None;
            }
            let mut levels = [0; 4];
            for (level, c) in levels.iter_mut().zip(digits.chars()) {
                *level = c
                    .to_digit(10)
                    .map(|d| d as u8)
                    .filter(|d| (LEVEL_MIN..=LEVEL_MAX).contains(d))?;
            }
            players.push(Player {
                name: clean_name(player, NAME_LEN)?,
                role,
                levels,
            });
        }
        Some(Club {
            city: clean_name(parts[1], CITY_LEN)?,
            code: code_for(&name),
            name,
            kit: [color(parts[3])?, color(parts[4])?],
            turf: match parts[5] {
                "0" => false,
                "1" => true,
                _ => return None,
            },
            money: parts[6].parse::<u32>().ok()?.min(MONEY_MAX),
            players,
        })
    }
}

/// Custom clubs kept on the device.
pub const CUSTOM_CLUBS: usize = 4;

/// The custom clubs saved as lines by [`save_customs`]: a line that does
/// not load (an old or damaged save) gives that slot a fresh club, so a
/// bad save resets cleanly rather than failing.
pub fn load_customs(text: Option<&str>) -> Vec<Club> {
    let lines: Vec<&str> = text.unwrap_or("").lines().collect();
    (0..CUSTOM_CLUBS)
        .map(|slot| {
            lines
                .get(slot)
                .and_then(|line| Club::load(line))
                .unwrap_or_else(|| Club::custom(slot))
        })
        .collect()
}

/// The custom clubs as text, a line each.
pub fn save_customs(clubs: &[Club]) -> String {
    let lines: Vec<String> = clubs.iter().map(Club::save).collect();
    lines.join("\n")
}
