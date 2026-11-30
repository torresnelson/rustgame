//! A league of [`MIN_CLUBS`] to [`MAX_CLUBS`] clubs, built-in or custom
//! ([`Pick`]), each run by a human or the computer. Every pair meets
//! `meetings` times (a round robin, home and away in turn), the table
//! is kept from the scores ([`League::standings`]), and games between
//! two computer clubs are simulated in full by the rules
//! ([`crate::Ballgame::play_out`]) rather than played. Custom clubs
//! earn their pay from every league game. A league saves as one line of
//! text ([`League::save`], [`League::load`]): the setup and the scores,
//! from which the schedule and table are rebuilt.

use crate::roster::{CUSTOM_CLUBS, Club};
use crate::teams::TEAMS;
use crate::{Ballgame, INNING_CHOICES, INNINGS};

/// The fewest and most clubs in a league.
pub const MIN_CLUBS: usize = 2;
pub const MAX_CLUBS: usize = 6;
/// Each pair meets at most this many times.
pub const MAX_MEETINGS: u32 = 4;

/// A club in a league: built-in team `n` or custom club `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Builtin(usize),
    Custom(usize),
}

impl Pick {
    /// Every club that can be picked: the built-in ones, then the custom.
    pub const COUNT: usize = TEAMS.len() + CUSTOM_CLUBS;

    /// The `index`th club in picking order.
    pub fn nth(index: usize) -> Pick {
        let index = index % Pick::COUNT;
        if index < TEAMS.len() {
            Pick::Builtin(index)
        } else {
            Pick::Custom(index - TEAMS.len())
        }
    }

    /// Its place in picking order.
    pub fn index(self) -> usize {
        match self {
            Pick::Builtin(t) => t,
            Pick::Custom(c) => TEAMS.len() + c,
        }
    }

    /// The pick `by` places on in picking order, round and round.
    pub fn shifted(self, by: isize) -> Pick {
        let count = Pick::COUNT as isize;
        Pick::nth((self.index() as isize + by).rem_euclid(count) as usize)
    }

    /// The club itself, custom clubs taken from `customs`.
    pub fn club(self, customs: &[Club]) -> Club {
        match self {
            Pick::Builtin(t) => Club::builtin(t),
            Pick::Custom(c) => customs.get(c).cloned().unwrap_or_else(|| Club::custom(c)),
        }
    }

    fn save(self) -> String {
        match self {
            Pick::Builtin(t) => format!("B{t}"),
            Pick::Custom(c) => format!("C{c}"),
        }
    }

    fn load(text: &str) -> Option<Pick> {
        let (tag, number) = text.split_at_checked(1)?;
        let n: usize = number.parse().ok()?;
        match tag {
            "B" if n < TEAMS.len() => Some(Pick::Builtin(n)),
            "C" if n < CUSTOM_CLUBS => Some(Pick::Custom(n)),
            _ => None,
        }
    }
}

/// A club's place in the league and its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub pick: Pick,
    /// A human plays this club's games.
    pub human: bool,
    pub wins: u32,
    pub losses: u32,
    pub ties: u32,
    pub runs_for: u32,
    pub runs_against: u32,
}

impl Entry {
    fn new(pick: Pick, human: bool) -> Entry {
        Entry {
            pick,
            human,
            wins: 0,
            losses: 0,
            ties: 0,
            runs_for: 0,
            runs_against: 0,
        }
    }

    pub fn games(&self) -> u32 {
        self.wins + self.losses + self.ties
    }

    /// Runs scored less runs allowed.
    pub fn run_difference(&self) -> i64 {
        i64::from(self.runs_for) - i64::from(self.runs_against)
    }

    /// The share of games won (a tie is half), as a fraction (top,
    /// bottom); a club yet to play stands at a half.
    fn share(&self) -> (u64, u64) {
        match self.games() {
            0 => (1, 2),
            games => (u64::from(2 * self.wins + self.ties), 2 * u64::from(games)),
        }
    }
}

/// The round robin: every pair of `clubs` meets `meetings` times, home
/// and away in turn, in rounds where each club plays at most once (one
/// rests each round when the count is odd); the order of clubs is
/// shuffled by `seed`. Games are (away, home).
pub fn schedule(clubs: usize, meetings: u32, seed: u64) -> Vec<(usize, usize)> {
    let mut ring: Vec<Option<usize>> = (0..clubs).map(Some).collect();
    if clubs % 2 == 1 {
        ring.push(None);
    }
    fastrand::Rng::with_seed(seed).shuffle(&mut ring);
    let n = ring.len();
    let mut games = Vec::new();
    for meeting in 0..meetings as usize {
        let mut turn = ring.clone();
        for round in 0..n.saturating_sub(1) {
            for k in 0..n / 2 {
                if let (Some(a), Some(b)) = (turn[k], turn[n - 1 - k]) {
                    let swap = (round + k + meeting) % 2 == 1;
                    games.push(if swap { (b, a) } else { (a, b) });
                }
            }
            // The circle method: the first club stays, the rest turn.
            if let Some(last) = turn.pop() {
                turn.insert(1, last);
            }
        }
    }
    games
}

/// A league in progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct League {
    pub entries: Vec<Entry>,
    /// Times each pair meets.
    pub meetings: u32,
    /// Innings a game.
    pub innings: u32,
    /// Every game in order, (away, home) as indices into `entries`.
    pub schedule: Vec<(usize, usize)>,
    /// The scores (away, home) of the games played, in order.
    pub results: Vec<[u32; 2]>,
    pub seed: u64,
}

/// The first part of a saved league.
const LEAGUE_TAG: &str = "L1";

impl League {
    /// A new league of `clubs` (pick, human) where each pair meets
    /// `meetings` times; the order of play is drawn from `seed`. `None`
    /// for too few or too many clubs, a club twice, or no meetings.
    pub fn new(clubs: &[(Pick, bool)], meetings: u32, innings: u32, seed: u64) -> Option<League> {
        let count_ok = (MIN_CLUBS..=MAX_CLUBS).contains(&clubs.len());
        let unique = clubs
            .iter()
            .enumerate()
            .all(|(i, a)| clubs[i + 1..].iter().all(|b| b.0 != a.0));
        if !count_ok || !unique || !(1..=MAX_MEETINGS).contains(&meetings) {
            return None;
        }
        Some(League {
            entries: clubs.iter().map(|&(p, h)| Entry::new(p, h)).collect(),
            meetings,
            innings: if INNING_CHOICES.contains(&innings) {
                innings
            } else {
                INNINGS
            },
            schedule: schedule(clubs.len(), meetings, seed),
            results: Vec::new(),
            seed,
        })
    }

    /// Games played so far.
    pub fn played(&self) -> usize {
        self.results.len()
    }

    /// The next game, (away, home), if any is left.
    pub fn next(&self) -> Option<(usize, usize)> {
        self.schedule.get(self.played()).copied()
    }

    /// Whether every game has been played.
    pub fn finished(&self) -> bool {
        self.next().is_none()
    }

    /// Whether a human plays in the next game.
    pub fn next_has_human(&self) -> bool {
        self.next()
            .is_some_and(|(a, h)| self.entries[a].human || self.entries[h].human)
    }

    /// The seed for game number `game` of the league.
    pub fn game_seed(&self, game: usize) -> u64 {
        self.seed ^ (game as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }

    /// The clubs of the next game, (away, home).
    pub fn next_clubs(&self, customs: &[Club]) -> Option<[Club; 2]> {
        let (a, h) = self.next()?;
        Some([
            self.entries[a].pick.club(customs),
            self.entries[h].pick.club(customs),
        ])
    }

    /// The next game ended `runs` (away, home): the table moves on.
    pub fn record(&mut self, runs: [u32; 2]) {
        let Some((a, h)) = self.next() else {
            return;
        };
        self.results.push(runs);
        League::tally(&mut self.entries, (a, h), runs);
    }

    fn tally(entries: &mut [Entry], (a, h): (usize, usize), runs: [u32; 2]) {
        for (side, i) in [(0, a), (1, h)] {
            let e = &mut entries[i];
            let (us, them) = (runs[side], runs[1 - side]);
            e.runs_for += us;
            e.runs_against += them;
            match us.cmp(&them) {
                std::cmp::Ordering::Greater => e.wins += 1,
                std::cmp::Ordering::Less => e.losses += 1,
                std::cmp::Ordering::Equal => e.ties += 1,
            }
        }
    }

    /// The finished next game `game` counts: its score goes in the table
    /// and custom clubs in it earn their pay.
    pub fn record_game(&mut self, game: &Ballgame, customs: &mut [Club]) {
        let Some((a, h)) = self.next() else {
            return;
        };
        for (side, i) in [(0, a), (1, h)] {
            if let Pick::Custom(c) = self.entries[i].pick
                && let Some(club) = customs.get_mut(c)
            {
                club.earn(game.earnings(side));
            }
        }
        self.record([game.score(0), game.score(1)]);
    }

    /// Simulate the next game if two computer clubs play it; the game
    /// played, if it was.
    pub fn simulate_next(&mut self, customs: &mut [Club]) -> Option<Ballgame> {
        if self.finished() || self.next_has_human() {
            return None;
        }
        let clubs = self.next_clubs(customs)?;
        let mut game = Ballgame::with_clubs(
            clubs,
            [false; 2],
            self.innings,
            self.game_seed(self.played()),
        );
        game.play_out();
        self.record_game(&game, customs);
        Some(game)
    }

    /// Simulate computer games until one a human plays (or the end);
    /// how many were played.
    pub fn simulate_computer_games(&mut self, customs: &mut [Club]) -> usize {
        let mut played = 0;
        while self.simulate_next(customs).is_some() {
            played += 1;
        }
        played
    }

    /// Clubs best first: share of games won (ties half), then run
    /// difference, then wins, then the order they were entered.
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        order.sort_by(|&a, &b| {
            let (ea, eb) = (&self.entries[a], &self.entries[b]);
            let (sa, sb) = (ea.share(), eb.share());
            (sb.0 * sa.1)
                .cmp(&(sa.0 * sb.1))
                .then(eb.run_difference().cmp(&ea.run_difference()))
                .then(eb.wins.cmp(&ea.wins))
                .then(a.cmp(&b))
        });
        order
    }

    /// The club on top once every game is played.
    pub fn champion(&self) -> Option<usize> {
        self.finished()
            .then(|| self.standings().first().copied())
            .flatten()
    }

    /// The league as one line: `L1|meetings|innings|seed|clubs|scores`,
    /// clubs as `B3.1` (built-in 3, human) or `C0.0` (custom 0,
    /// computer), scores as `away-home`, both comma separated.
    pub fn save(&self) -> String {
        let clubs: Vec<String> = self
            .entries
            .iter()
            .map(|e| format!("{}.{}", e.pick.save(), u8::from(e.human)))
            .collect();
        let scores: Vec<String> = self
            .results
            .iter()
            .map(|r| format!("{}-{}", r[0], r[1]))
            .collect();
        format!(
            "{LEAGUE_TAG}|{}|{}|{}|{}|{}",
            self.meetings,
            self.innings,
            self.seed,
            clubs.join(","),
            scores.join(",")
        )
    }

    /// A league saved by [`League::save`]; `None` if the text is not one
    /// (an old or damaged save: the game starts without a league).
    pub fn load(text: &str) -> Option<League> {
        let parts: Vec<&str> = text.trim().split('|').collect();
        if parts.len() != 6 || parts[0] != LEAGUE_TAG {
            return None;
        }
        let meetings = parts[1].parse().ok()?;
        let innings = parts[2].parse().ok()?;
        let seed = parts[3].parse().ok()?;
        let mut clubs = Vec::new();
        for field in parts[4].split(',') {
            let (pick, human) = field.split_once('.')?;
            let human = match human {
                "0" => false,
                "1" => true,
                _ => return None,
            };
            clubs.push((Pick::load(pick)?, human));
        }
        let mut league = League::new(&clubs, meetings, innings, seed)?;
        if league.innings != innings {
            return None;
        }
        for field in parts[5].split(',').filter(|f| !f.is_empty()) {
            let (away, home) = field.split_once('-')?;
            if league.finished() {
                return None;
            }
            league.record([away.parse().ok()?, home.parse().ok()?]);
        }
        Some(league)
    }
}
