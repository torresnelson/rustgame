//! A short season: one game against each of the other 14 teams in a
//! seeded order, while the other teams' games are drawn by lot; then
//! the top [`PLAYOFF_TEAMS`] meet in one-game semifinals (first against
//! fourth, second against third), and the two winners play the Crown
//! Series, the first to [`SERIES_WINS`] games. A season saves as one
//! line of text ([`Season::save`], [`Season::load`]) so it goes on
//! between visits.

use crate::teams::TEAMS;

/// Teams in the league.
pub const TEAM_COUNT: usize = TEAMS.len();
/// Teams that reach the playoffs.
pub const PLAYOFF_TEAMS: usize = 4;
/// Wins that take the final series (best of three).
pub const SERIES_WINS: u32 = 2;
/// The final series' name.
pub const SERIES_NAME: &str = "CROWN SERIES";

/// Where the season stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The schedule: the next game is `schedule[played]`.
    Regular,
    /// A one-game semifinal against `rival`.
    Semi { rival: usize },
    /// The final series against `rival`, games won and lost so far.
    Final { rival: usize, won: u32, lost: u32 },
    /// The series is won.
    Champion,
    /// Out of the running: missed the playoffs or lost in them.
    Out,
}

/// One season for the human's team.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Season {
    /// The human's team.
    pub you: usize,
    /// The other teams in the order they are met.
    pub schedule: Vec<usize>,
    /// Regular season games played.
    pub played: usize,
    pub wins: [u32; TEAM_COUNT],
    pub losses: [u32; TEAM_COUNT],
    pub stage: Stage,
    /// Draws the other teams' results.
    pub seed: u64,
}

impl Season {
    /// A new season for team `you`, the order of rivals drawn from `seed`.
    pub fn new(you: usize, seed: u64) -> Season {
        let mut schedule: Vec<usize> = (0..TEAM_COUNT).filter(|&t| t != you).collect();
        fastrand::Rng::with_seed(seed).shuffle(&mut schedule);
        Season {
            you,
            schedule,
            played: 0,
            wins: [0; TEAM_COUNT],
            losses: [0; TEAM_COUNT],
            stage: Stage::Regular,
            seed,
        }
    }

    /// The team to play next, if the season goes on.
    pub fn rival(&self) -> Option<usize> {
        match self.stage {
            Stage::Regular => self.schedule.get(self.played).copied(),
            Stage::Semi { rival } | Stage::Final { rival, .. } => Some(rival),
            Stage::Champion | Stage::Out => None,
        }
    }

    /// Whether the season is over, won or not.
    pub fn finished(&self) -> bool {
        matches!(self.stage, Stage::Champion | Stage::Out)
    }

    /// Every team, best record first (more wins, then fewer losses; the
    /// human's team first among equals, then the table's order).
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..TEAM_COUNT).collect();
        order.sort_by_key(|&t| {
            (
                std::cmp::Reverse(self.wins[t]),
                self.losses[t],
                t != self.you,
                t,
            )
        });
        order
    }

    /// The human's place in the standings, 1 for first.
    pub fn place(&self) -> usize {
        self.standings()
            .iter()
            .position(|&t| t == self.you)
            .map_or(TEAM_COUNT, |p| p + 1)
    }

    /// A lot for game `game` of the season between two other teams:
    /// whether the first wins.
    fn lot(&self, game: u64) -> bool {
        fastrand::Rng::with_seed(self.seed ^ game.wrapping_mul(0x9E37_79B9_7F4A_7C15)).bool()
    }

    /// The human's game is over: `won` or not (a tie counts as a loss).
    /// Moves the season on: the other teams' games of the round, then
    /// the playoffs once the schedule is done.
    pub fn record(&mut self, won: bool) {
        match self.stage {
            Stage::Regular => {
                let Some(rival) = self.rival() else {
                    return;
                };
                let (w, l) = if won {
                    (self.you, rival)
                } else {
                    (rival, self.you)
                };
                self.wins[w] += 1;
                self.losses[l] += 1;
                // The other 13 teams pair off in a rotating order; one rests.
                let mut others: Vec<usize> = (0..TEAM_COUNT)
                    .filter(|&t| t != self.you && t != rival)
                    .collect();
                let turn = self.played % others.len();
                others.rotate_left(turn);
                for (k, pair) in others.as_chunks::<2>().0.iter().enumerate() {
                    let game = (self.played * TEAM_COUNT + k) as u64;
                    let (w, l) = if self.lot(game) {
                        (pair[0], pair[1])
                    } else {
                        (pair[1], pair[0])
                    };
                    self.wins[w] += 1;
                    self.losses[l] += 1;
                }
                self.played += 1;
                if self.played == self.schedule.len() {
                    self.stage = self.playoffs();
                }
            }
            Stage::Semi { .. } => {
                self.stage = if won {
                    let top = self.standings();
                    let place = self.place();
                    // The other semifinal: the two seeds not in ours.
                    let pair: Vec<usize> = top[..PLAYOFF_TEAMS]
                        .iter()
                        .copied()
                        .filter(|&t| t != self.you && Some(t) != semi_rival(&top, place))
                        .collect();
                    let first = self.lot(1_000_003);
                    let rival = if first { pair[0] } else { pair[1] };
                    Stage::Final {
                        rival,
                        won: 0,
                        lost: 0,
                    }
                } else {
                    Stage::Out
                };
            }
            Stage::Final {
                rival,
                won: w,
                lost,
            } => {
                let (w, lost) = if won { (w + 1, lost) } else { (w, lost + 1) };
                self.stage = if w >= SERIES_WINS {
                    Stage::Champion
                } else if lost >= SERIES_WINS {
                    Stage::Out
                } else {
                    Stage::Final {
                        rival,
                        won: w,
                        lost,
                    }
                };
            }
            Stage::Champion | Stage::Out => {}
        }
    }

    /// After the schedule: a semifinal for a top four team, else out.
    fn playoffs(&self) -> Stage {
        let top = self.standings();
        match semi_rival(&top, self.place()) {
            Some(rival) => Stage::Semi { rival },
            None => Stage::Out,
        }
    }

    /// The season as one line of numbers.
    pub fn save(&self) -> String {
        let (stage, rival, won, lost) = match self.stage {
            Stage::Regular => (0, 0, 0, 0),
            Stage::Semi { rival } => (1, rival, 0, 0),
            Stage::Final { rival, won, lost } => (2, rival, won, lost),
            Stage::Champion => (3, 0, 0, 0),
            Stage::Out => (4, 0, 0, 0),
        };
        let mut parts = vec![
            self.you.to_string(),
            self.seed.to_string(),
            self.played.to_string(),
            stage.to_string(),
            rival.to_string(),
            won.to_string(),
            lost.to_string(),
        ];
        for t in 0..TEAM_COUNT {
            parts.push(self.wins[t].to_string());
            parts.push(self.losses[t].to_string());
        }
        parts.join(" ")
    }

    /// A season saved by [`Season::save`]; `None` if the text is not one.
    pub fn load(text: &str) -> Option<Season> {
        let numbers: Vec<u64> = text
            .split_whitespace()
            .map(|word| word.parse().ok())
            .collect::<Option<_>>()?;
        if numbers.len() != 7 + 2 * TEAM_COUNT {
            return None;
        }
        let you = usize::try_from(numbers[0])
            .ok()
            .filter(|&t| t < TEAM_COUNT)?;
        let mut season = Season::new(you, numbers[1]);
        season.played = usize::try_from(numbers[2])
            .ok()
            .filter(|&p| p <= season.schedule.len())?;
        let rival = usize::try_from(numbers[4])
            .ok()
            .filter(|&t| t < TEAM_COUNT)?;
        let (won, lost) = (
            u32::try_from(numbers[5]).ok()?,
            u32::try_from(numbers[6]).ok()?,
        );
        season.stage = match numbers[3] {
            0 => Stage::Regular,
            1 => Stage::Semi { rival },
            2 => Stage::Final { rival, won, lost },
            3 => Stage::Champion,
            4 => Stage::Out,
            _ => return None,
        };
        for t in 0..TEAM_COUNT {
            season.wins[t] = u32::try_from(numbers[7 + 2 * t]).ok()?;
            season.losses[t] = u32::try_from(numbers[8 + 2 * t]).ok()?;
        }
        Some(season)
    }
}

/// The semifinal rival of the team in place `place` (1 based): first
/// meets fourth, second meets third; `None` outside the top four.
fn semi_rival(top: &[usize], place: usize) -> Option<usize> {
    (place <= PLAYOFF_TEAMS).then(|| top[PLAYOFF_TEAMS - place])
}
