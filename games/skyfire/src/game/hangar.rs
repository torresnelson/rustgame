//! The hangar hub's rules, apart from drawing and input
//! (`plans/claude/skyfire-hangar.md`): the six bays and the parts inside
//! them, which of them the pilot's progress has lit (the unlock ladder),
//! which are lit but not yet shown (the light-up and NEW tags), and the
//! goal pinned over the launch rail. Everything here reads a
//! [`Progress`]; nothing changes a run's rules.

use super::lanes::run_leg;
use super::medals::{self, MEDALS};
use super::progress::{DERELICT_FROM_RUN, DERELICT_FROM_SECTOR, Progress, SHOP_FROM_RUN};
use skyfire_core::{HEAT_LEVELS, HELP_TAPER_LEG, RUN_STAGES};

/// A bay on the hangar wall, in reading order (two rows of three).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Station {
    Medals,
    Log,
    Armory,
    Chart,
    Daily,
    Setup,
}

/// A sign's text is at most this many characters (scale 2 in a bay).
#[cfg(test)]
pub const SIGN_MAX: usize = 6;
/// A shut bay's condition: two lines of at most this many characters.
#[cfg(test)]
pub const WHY_MAX: usize = 11;
/// A goal line: at most this many characters (scale 2 across the field).
#[cfg(test)]
pub const GOAL_MAX: usize = 18;
/// DAILY opens once a NORMAL run has reached this sector: the rookie
/// days are over.
pub const DAILY_FROM_NORMAL: u32 = 4;
/// The armory's RAY and HOUND racks open once a run has reached this
/// sector (where all three families are offered).
pub const GUNS_FROM_SECTOR: u32 = 3;
/// The chart opens once a run has seen a route card (sector 2).
pub const CHART_FROM_SECTOR: u32 = 2;
/// The log opens from this many runs flown.
pub const LOG_FROM_RUNS: u32 = 2;

impl Station {
    pub const ALL: [Station; 6] = [
        Station::Medals,
        Station::Log,
        Station::Armory,
        Station::Chart,
        Station::Daily,
        Station::Setup,
    ];

    /// The bay's sign.
    pub fn sign(self) -> &'static str {
        match self {
            Station::Medals => "MEDALS",
            Station::Log => "LOG",
            Station::Armory => "ARMORY",
            Station::Chart => "CHART",
            Station::Daily => "DAILY",
            Station::Setup => "SETUP",
        }
    }

    /// Its place on the wall (0 to 5, row by row).
    pub fn index(self) -> usize {
        Station::ALL.iter().position(|&s| s == self).unwrap_or(0)
    }
}

/// Everything that can light: a bay, or a part inside one (a gun rack,
/// a dock on the chart, a heat on the chip, the full medal rack).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Station(Station),
    Ray,
    Hound,
    Shop,
    Derelict,
    /// Heat 1 to `HEAT_LEVELS`.
    Heat(u32),
    /// All eight medals earned.
    Rack,
}

/// What a part looks like now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Lit,
    /// Lit, not yet shown: the light-up on entry, then a NEW tag until
    /// its panel is opened.
    New,
    /// Shut: why, in two lines of at most `WHY_MAX` characters, and the
    /// pilot's number against the target, where there is one.
    Shut {
        why: [&'static str; 2],
        mark: Option<(u32, u32)>,
    },
}

impl Part {
    /// Every part that can light, in ladder order: the order the light-up
    /// plays them. SETUP is always lit and never new, so it is not here.
    pub const LADDER: [Part; 13] = [
        Part::Station(Station::Medals),
        Part::Station(Station::Armory),
        Part::Station(Station::Chart),
        Part::Shop,
        Part::Station(Station::Log),
        Part::Ray,
        Part::Hound,
        Part::Station(Station::Daily),
        Part::Derelict,
        Part::Heat(1),
        Part::Heat(2),
        Part::Heat(3),
        Part::Rack,
    ];

    /// Its bit in `Progress::seen` (0 for SETUP, which is never new).
    pub fn bit(self) -> u32 {
        Part::LADDER
            .iter()
            .position(|&p| p == self)
            .map_or(0, |i| 1 << i)
    }

    /// The bay that shows it: a heat shows on the chip and the lintel's
    /// beacons, outside any bay.
    pub fn station(self) -> Option<Station> {
        match self {
            Part::Station(station) => Some(station),
            Part::Ray | Part::Hound => Some(Station::Armory),
            Part::Shop | Part::Derelict => Some(Station::Chart),
            Part::Rack => Some(Station::Medals),
            Part::Heat(_) => None,
        }
    }
}

/// Whether `progress` has lit `part` for the next run. The shop and the
/// derelict count the run under way in `runs`, so the next run is
/// `runs + 1`.
pub fn earned(progress: &Progress, part: Part) -> bool {
    let next = progress.runs.saturating_add(1);
    match part {
        Part::Station(Station::Setup) => true,
        Part::Station(Station::Medals | Station::Armory) => progress.runs >= 1,
        Part::Station(Station::Chart) => progress.sector >= CHART_FROM_SECTOR,
        Part::Station(Station::Log) => progress.runs >= LOG_FROM_RUNS,
        Part::Station(Station::Daily) => progress.normal >= DAILY_FROM_NORMAL,
        Part::Shop => next >= SHOP_FROM_RUN,
        Part::Ray | Part::Hound => progress.sector >= GUNS_FROM_SECTOR,
        Part::Derelict => progress.sector >= DERELICT_FROM_SECTOR || next >= DERELICT_FROM_RUN,
        Part::Heat(heat) => progress.heat >= heat,
        Part::Rack => progress.medals.count_ones() as usize >= MEDALS.len(),
    }
}

/// A shut part's condition and the pilot's number for it.
fn why(progress: &Progress, part: Part) -> ([&'static str; 2], Option<(u32, u32)>) {
    let toward = |have: u32, need: u32| Some((have.min(need), need));
    match part {
        Part::Station(Station::Medals | Station::Armory | Station::Setup) => {
            (["FLY", "ONCE"], None)
        }
        Part::Station(Station::Chart) => (["CLEAR", "ZONE 1-A"], None),
        Part::Station(Station::Log) => (["FLY", "2 RUNS"], toward(progress.runs, LOG_FROM_RUNS)),
        Part::Station(Station::Daily) => (
            ["ZONE 1-D", "AT NORMAL"],
            toward(progress.normal, DAILY_FROM_NORMAL),
        ),
        Part::Shop => (["OPENS", "NEXT RUN"], None),
        Part::Ray | Part::Hound => (
            ["REACH", "ZONE 1-C"],
            toward(progress.sector, GUNS_FROM_SECTOR),
        ),
        Part::Derelict => (
            ["REACH", "ZONE 2-A"],
            toward(progress.sector, DERELICT_FROM_SECTOR),
        ),
        Part::Heat(heat) => (["WIN AT", heat_before(heat)], None),
        Part::Rack => (["ALL EIGHT", "MEDALS"], None),
    }
}

/// The mode a win at which opens heat `heat`.
fn heat_before(heat: u32) -> &'static str {
    match heat {
        0 | 1 => "NORMAL",
        2 => "HEAT 1",
        _ => "HEAT 2",
    }
}

/// Every part `progress` has lit, a bit each.
pub fn lit_mask(progress: &Progress) -> u32 {
    Part::LADDER
        .iter()
        .filter(|&&part| earned(progress, part))
        .fold(0, |mask, part| mask | part.bit())
}

/// What the hangar has shown: a save from before the hangar has seen
/// everything it has earned.
fn seen_mask(progress: &Progress) -> u32 {
    progress.seen.unwrap_or_else(|| lit_mask(progress))
}

/// How `part` looks now.
pub fn light(progress: &Progress, part: Part) -> Light {
    if !earned(progress, part) {
        let (why, mark) = why(progress, part);
        return Light::Shut { why, mark };
    }
    if seen_mask(progress) & part.bit() == 0 && part.bit() != 0 {
        Light::New
    } else {
        Light::Lit
    }
}

/// How a bay looks: shut while its station is, NEW while any part in it
/// is, else lit.
pub fn bay(progress: &Progress, station: Station) -> Light {
    match light(progress, Part::Station(station)) {
        Light::Lit
            if parts(station)
                .iter()
                .any(|&p| light(progress, p) == Light::New) =>
        {
            Light::New
        }
        other => other,
    }
}

/// The parts lit and not yet shown, in ladder order: the light-up's
/// queue. A part inside a shut bay waits for its bay.
pub fn unseen(progress: &Progress) -> Vec<Part> {
    let bay_lit = |part: Part| {
        part.station()
            .is_none_or(|station| earned(progress, Part::Station(station)))
    };
    Part::LADDER
        .into_iter()
        .filter(|&part| bay_lit(part) && light(progress, part) == Light::New)
        .collect()
}

/// The parts a bay's panel shows: opening it marks them seen.
pub fn parts(station: Station) -> &'static [Part] {
    match station {
        Station::Medals => &[Part::Station(Station::Medals), Part::Rack],
        Station::Log => &[Part::Station(Station::Log)],
        Station::Armory => &[Part::Station(Station::Armory), Part::Ray, Part::Hound],
        Station::Chart => &[Part::Station(Station::Chart), Part::Shop, Part::Derelict],
        Station::Daily => &[Part::Station(Station::Daily)],
        Station::Setup => &[],
    }
}

/// Mark `parts` as shown (only those lit: a shut one lights up later).
pub fn see(progress: &mut Progress, parts: &[Part]) {
    let mut seen = seen_mask(progress);
    for &part in parts {
        if earned(progress, part) {
            seen |= part.bit();
        }
    }
    progress.seen = Some(seen);
}

/// The mode on the chip: CADET, or NORMAL (heat 0) and the heats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Cadet,
    Heat(u32),
}

impl Mode {
    /// Its name on the goal line: `CADET`, `NORMAL`, `HEAT 2`.
    pub fn name(self) -> String {
        match self {
            Mode::Cadet => "CADET".to_string(),
            Mode::Heat(0) => "NORMAL".to_string(),
            Mode::Heat(heat) => format!("HEAT {heat}"),
        }
    }
}

/// A goal: two lines of at most `GOAL_MAX` characters.
pub type Goal = [String; 2];

fn goal(a: impl Into<String>, b: impl Into<String>) -> Goal {
    [a.into(), b.into()]
}

/// The pilot's number against a target: `YOU 2 OF 3`.
fn you(have: u32, need: u32) -> String {
    format!("YOU {} OF {need}", have.min(need))
}

/// The wings with `help` levels of help left: `WINGS IN 2 RUNS`,
/// `EACH TO ZONE 1-D` (a run that falls short adds one back).
fn wings_goal(help: u32) -> Goal {
    let leg = run_leg(HELP_TAPER_LEG);
    if help == 1 {
        goal("WINGS IN 1 RUN", format!("REACH ZONE {leg}"))
    } else {
        goal(
            format!("WINGS IN {help} RUNS"),
            format!("EACH TO ZONE {leg}"),
        )
    }
}

/// What a heat not yet open asks: `WIN AT NORMAL`, and how far the
/// pilot's best run has got on lap 1 for the first.
fn heat_goal(progress: &Progress, heat: u32) -> Goal {
    let line = if heat == 1 {
        you(progress.sector, RUN_STAGES)
    } else {
        format!("OPENS HEAT {heat}")
    };
    goal(format!("WIN AT {}", heat_before(heat)), line)
}

/// The goals that may be pinned at `mode`, in the design's order from
/// its rule 3 (rules 1 and 2 are `pinned_goal`'s): the wings (the help
/// level tapered to 0), a dock opening next run whatever happens, the medal the last run
/// came nearest to, the next rungs by sector, and beating `best` (the
/// mode's best). The last always applies.
fn goals(progress: &Progress, mode: Mode, best: u64) -> Vec<Goal> {
    let mut list = Vec::new();
    if mode == Mode::Heat(0) && progress.help > 0 {
        // A promotion to chase, not a prize (round thirteen, 2 C): each
        // run to `HELP_TAPER_LEG` takes a level of help off (round
        // sixteen, 2.3), so the wings are that many such runs away.
        list.push(wings_goal(progress.help));
    }
    let next = progress.runs.saturating_add(1);
    if next == SHOP_FROM_RUN {
        list.push(goal("SHOP OPENS", "NEXT RUN"));
    }
    if next == DERELICT_FROM_RUN && progress.sector < DERELICT_FROM_SECTOR {
        list.push(goal("DERELICT OPENS", "NEXT RUN"));
    }
    let near = progress.near as usize;
    if (1..=MEDALS.len()).contains(&near) && progress.medals & (1 << (near - 1)) == 0 {
        let medal = &MEDALS[near - 1];
        let line = match medals::target(near - 1) {
            Some((need, unit)) if progress.mark > 0 => {
                format!("YOU {}{unit} OF {need}{unit}", progress.mark)
            }
            _ => medal.hint.to_string(),
        };
        list.push(goal(medal.name, line));
    }
    if progress.sector < GUNS_FROM_SECTOR {
        list.push(goal(
            format!("REACH ZONE {}", run_leg(GUNS_FROM_SECTOR)),
            you(progress.sector, GUNS_FROM_SECTOR),
        ));
    }
    if progress.normal < DAILY_FROM_NORMAL {
        list.push(goal(
            format!("NORMAL: ZONE {}", run_leg(DAILY_FROM_NORMAL)),
            you(progress.normal, DAILY_FROM_NORMAL),
        ));
    }
    if !earned(progress, Part::Derelict) {
        list.push(goal(
            format!("REACH ZONE {}", run_leg(DERELICT_FROM_SECTOR)),
            you(progress.sector, DERELICT_FROM_SECTOR),
        ));
    }
    if progress.heat < HEAT_LEVELS {
        list.push(heat_goal(progress, progress.heat + 1));
    }
    let trails = mode == Mode::Heat(0) && progress.bare.is_some_and(|bare| bare < best);
    let first = match best {
        0 => "SET A BEST",
        _ if trails => super::BARE_GOAL,
        _ => "BEAT YOUR BEST",
    };
    list.push(goal(first, format!("AT {}", mode.name())));
    list
}

/// The goal pinned over the launch rail for `mode` (whose best is
/// `best`): none on a first launch (the call to start is the only
/// text); CADET's clear; a heat not yet open, its condition; else the
/// first of [`goals`].
pub fn pinned_goal(progress: &Progress, mode: Mode, best: u64) -> Option<Goal> {
    if progress.runs == 0 {
        return None;
    }
    Some(match mode {
        Mode::Cadet => goal(
            "CLEAR CADET",
            format!("{} LOSS MAX", super::CADET_GRADUATE_LOSSES),
        ),
        Mode::Heat(heat) if heat > progress.heat => heat_goal(progress, heat),
        _ => goals(progress, mode, best).swap_remove(0),
    })
}

/// The next two goals after the pinned one, a line each: what else the
/// pilot can do (MEDALS' ALSO lines).
pub fn also_goals(progress: &Progress, mode: Mode, best: u64) -> Vec<String> {
    let pinned = pinned_goal(progress, mode, best);
    goals(progress, mode, best)
        .into_iter()
        .filter(|goal| Some(goal) != pinned.as_ref())
        .map(|[first, _]| first)
        .take(2)
        .collect()
}

/// Where DAILY's record is saved: `day,best,tries` (the day number, that
/// day's best score and how many times it was flown). Another day's
/// record reads as none: yesterday's best is dropped.
pub const DAILY_KEY: &str = "skyfire.daily.r11";
/// Mixed with the day number for DAILY's seed, so the day's route is
/// none of the seeds a clock gives an ordinary run.
pub const DAILY_SALT: u64 = 0xD417_5EED_0F5C_F1E5;
/// A day in milliseconds: a day number is the UTC days since the epoch.
pub const DAY_MS: u64 = 86_400_000;

/// The day number (UTC days since the epoch) at `unix_millis`.
pub fn day_of(unix_millis: u64) -> u64 {
    unix_millis / DAY_MS
}

/// Whole hours (rounded up) from `unix_millis` to the next UTC midnight,
/// when the next DAILY route comes.
pub fn hours_left(unix_millis: u64) -> u64 {
    (DAY_MS - unix_millis % DAY_MS).div_ceil(3_600_000)
}

/// The seed of day `day`'s DAILY run: the day number and `DAILY_SALT`,
/// mixed (splitmix64), so neighbouring days differ in every bit.
pub fn daily_seed(day: u64) -> u64 {
    let mut z = (day ^ DAILY_SALT).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    // Its low bits only, so the day has a seed code.
    skyfire_core::run_seed(z ^ (z >> 31))
}

/// What the seed alone fixes of a DAILY run with `unlocks` open: its
/// route (the two cards before each of sectors 2 to 7, and the final's
/// boss kind). The waves of each sector come from the seed and the
/// node picked; the loot and the ship's luck depend on play.
pub fn daily_route(day: u64, unlocks: skyfire_core::Unlocks) -> skyfire_core::Map {
    skyfire_core::Map::with(daily_seed(day), 1, unlocks)
}

/// DAILY's record of one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Daily {
    pub day: u64,
    pub best: u64,
    pub tries: u32,
}

impl Daily {
    /// The record saved as `text`, if it is day `today`'s; else a fresh
    /// one for today.
    pub fn parse(text: &str, today: u64) -> Daily {
        let fresh = Daily {
            day: today,
            ..Daily::default()
        };
        let numbers: Vec<u64> = text
            .split(',')
            .map_while(|part| part.trim().parse().ok())
            .collect();
        match numbers[..] {
            [day, best, tries] if day == today => Daily {
                day,
                best,
                tries: u32::try_from(tries).unwrap_or(u32::MAX),
            },
            _ => fresh,
        }
    }

    /// The save's text.
    pub fn to_text(self) -> String {
        format!("{},{},{}", self.day, self.best, self.tries)
    }

    /// This record if it is day `today`'s, else today's fresh one.
    pub fn on(self, today: u64) -> Daily {
        if self.day == today {
            self
        } else {
            Daily {
                day: today,
                ..Daily::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_ui::pixel::text::drawable;

    #[test]
    fn a_day_has_its_own_seed_route_and_record() {
        // 2026-12-07 at 18:00 UTC.
        let evening = 20_794 * DAY_MS + 18 * 3_600_000;
        let day = day_of(evening);
        assert_eq!(day, 20_794);
        assert_eq!(sandbox_ui::clock::iso_date(day), "2026-12-07");
        assert_eq!(hours_left(evening), 6);
        assert_eq!(hours_left(day * DAY_MS), 24);
        assert_eq!(hours_left(day * DAY_MS + 1), 24);
        // The same day, the same seed and route; the next, another.
        assert_eq!(daily_seed(day), daily_seed(day_of(evening + 3_600_000)));
        assert_ne!(daily_seed(day), daily_seed(day + 1));
        assert_ne!(daily_seed(day), day);
        let open = skyfire_core::Unlocks::ALL;
        assert_eq!(daily_route(day, open), daily_route(day, open));
        let week: std::collections::HashSet<_> =
            (day..day + 7).map(|d| daily_route(d, open).nodes).collect();
        assert!(week.len() >= 6, "a week of routes: {}", week.len());
        // The record round-trips on its day and is dropped the next.
        let record = Daily {
            day,
            best: 8400,
            tries: 3,
        };
        assert_eq!(Daily::parse(&record.to_text(), day), record);
        assert_eq!(
            Daily::parse(&record.to_text(), day + 1),
            Daily {
                day: day + 1,
                ..Daily::default()
            }
        );
        assert_eq!(record.on(day + 1).best, 0);
        assert_eq!(Daily::parse("junk", day).day, day);
        assert_eq!(Daily::parse("", day).best, 0);
    }

    /// A pilot who has flown `runs` runs, the furthest to `sector`
    /// (all at NORMAL), with the hangar having shown `seen`.
    /// A pilot `runs` runs in, its best `sector`, its help as a save of
    /// that depth loads (none past the old rookie runs).
    fn pilot(runs: u32, sector: u32, seen: u32) -> Progress {
        let veteran = sector >= super::super::progress::VETERAN_SECTOR;
        Progress {
            runs,
            sector,
            normal: sector,
            seen: Some(seen),
            help: if veteran { 0 } else { skyfire_core::HELP_START },
            ..Progress::default()
        }
    }

    fn shut(progress: &Progress, part: Part) -> bool {
        matches!(light(progress, part), Light::Shut { .. })
    }

    #[test]
    fn a_new_pilot_has_only_setup_lit_and_no_goal() {
        let new = pilot(0, 0, 0);
        for station in Station::ALL {
            let lit = station == Station::Setup;
            assert_eq!(!shut(&new, Part::Station(station)), lit, "{station:?}");
        }
        assert!(unseen(&new).is_empty());
        assert_eq!(pinned_goal(&new, Mode::Heat(0), 0), None);
        assert_eq!(bay(&new, Station::Setup), Light::Lit);
    }

    #[test]
    fn the_ladder_lights_in_order_and_waits_for_its_bay() {
        // A first run lost in sector 1: MEDALS and ARMORY light; the
        // shop is open for the next run but the chart is still shut, so
        // it waits.
        let one = pilot(1, 1, 0);
        assert_eq!(
            unseen(&one),
            [
                Part::Station(Station::Medals),
                Part::Station(Station::Armory)
            ]
        );
        assert_eq!(
            light(&one, Part::Station(Station::Chart)),
            Light::Shut {
                why: ["CLEAR", "ZONE 1-A"],
                mark: None
            }
        );
        // A second run to sector 3: CHART with its shop, LOG, the RAY
        // and the HOUND; DAILY wants sector 4 at NORMAL.
        let seen = Part::Station(Station::Medals).bit() | Part::Station(Station::Armory).bit();
        let two = pilot(2, 3, seen);
        assert_eq!(
            unseen(&two),
            [
                Part::Station(Station::Chart),
                Part::Shop,
                Part::Station(Station::Log),
                Part::Ray,
                Part::Hound
            ]
        );
        assert_eq!(
            light(&two, Part::Station(Station::Daily)),
            Light::Shut {
                why: ["ZONE 1-D", "AT NORMAL"],
                mark: Some((3, 4))
            }
        );
        // ARMORY's bay is NEW while its racks are, until its panel opens.
        assert_eq!(bay(&two, Station::Armory), Light::New);
        let mut opened = two;
        see(&mut opened, parts(Station::Armory));
        assert_eq!(bay(&opened, Station::Armory), Light::Lit);
        assert!(!unseen(&opened).contains(&Part::Ray));
        // The derelict comes by sector 5 or by run 6, the heats by wins.
        assert!(earned(&pilot(5, 2, 0), Part::Derelict));
        assert!(!earned(&pilot(4, 4, 0), Part::Derelict));
        let won = Progress {
            heat: 2,
            ..pilot(9, 9, 0)
        };
        assert!(earned(&won, Part::Heat(2)) && !earned(&won, Part::Heat(3)));
        assert_eq!(
            light(&won, Part::Heat(3)),
            Light::Shut {
                why: ["WIN AT", "HEAT 2"],
                mark: None
            }
        );
    }

    #[test]
    fn a_save_from_before_the_hangar_has_seen_all_it_earned() {
        let veteran = Progress {
            heat: 1,
            medals: 0xFF,
            seen: None,
            ..pilot(40, 9, 0)
        };
        assert!(unseen(&veteran).is_empty());
        for station in Station::ALL {
            assert_eq!(bay(&veteran, station), Light::Lit, "{station:?}");
        }
        // Once marked, a heat won later is new.
        let mut later = veteran;
        later.seen = Some(lit_mask(&veteran));
        later.heat = 2;
        assert_eq!(unseen(&later), [Part::Heat(2)]);
    }

    #[test]
    fn seeing_a_shut_part_does_not_spend_its_light_up() {
        let mut one = pilot(1, 1, 0);
        see(&mut one, parts(Station::Chart));
        let later = Progress { sector: 2, ..one };
        assert!(unseen(&later).contains(&Part::Station(Station::Chart)));
    }

    #[test]
    fn every_sign_condition_and_goal_fits_and_can_be_written() {
        for station in Station::ALL {
            let sign = station.sign();
            assert!(sign.len() <= SIGN_MAX && drawable(sign), "{sign}");
        }
        let pilots = [
            pilot(0, 0, 0),
            pilot(1, 1, 0),
            pilot(2, 3, 0),
            pilot(5, 4, 0),
            Progress {
                heat: 3,
                medals: 0x7F,
                near: 4,
                mark: 22,
                ..pilot(99, 16, 0)
            },
        ];
        for progress in &pilots {
            for part in Part::LADDER {
                if let Light::Shut { why, .. } = light(progress, part) {
                    for line in why {
                        assert!(line.len() <= WHY_MAX && drawable(line), "{line}");
                    }
                }
            }
            for mode in [Mode::Cadet, Mode::Heat(0), Mode::Heat(1), Mode::Heat(3)] {
                let mut all = goals(progress, mode, 100);
                all.extend(pinned_goal(progress, mode, 0));
                for line in all.iter().flatten() {
                    assert!(line.len() <= GOAL_MAX && drawable(line), "{line}");
                }
            }
        }
        // Every medal's goal fits, its number with its unit too.
        for near in 1..=MEDALS.len() as u32 {
            let progress = Progress {
                near,
                mark: 1234,
                ..pilot(9, 9, 0)
            };
            for line in goals(&progress, Mode::Heat(0), 1).iter().flatten() {
                assert!(line.len() <= GOAL_MAX && drawable(line), "{line}");
            }
        }
    }

    #[test]
    fn shut_parts_name_the_zone_and_leg_their_rules_ask() {
        // The conditions are written out (`why` lends `&'static str`):
        // they must say the legs the rules count, as `zone-leg`.
        let fresh = Progress::default();
        let words = |part| why(&fresh, part).0[1];
        let zone = |leg: u32| format!("ZONE {}", run_leg(leg));
        // CHART opens on reaching leg 2, so on clearing leg 1.
        assert_eq!(
            words(Part::Station(Station::Chart)),
            zone(CHART_FROM_SECTOR - 1)
        );
        assert_eq!(
            why(&fresh, Part::Station(Station::Daily)).0[0],
            zone(DAILY_FROM_NORMAL)
        );
        assert_eq!(words(Part::Ray), zone(GUNS_FROM_SECTOR));
        assert_eq!(words(Part::Hound), zone(GUNS_FROM_SECTOR));
        assert_eq!(words(Part::Derelict), zone(DERELICT_FROM_SECTOR));
        // No shut part or goal says the old sector and lap words.
        for part in [
            Part::Station(Station::Chart),
            Part::Station(Station::Daily),
            Part::Ray,
            Part::Derelict,
        ] {
            for line in why(&fresh, part).0 {
                assert!(!line.contains("SECTOR") && !line.contains("LAP"), "{line}");
            }
        }
        for goal in goals(&fresh, Mode::Heat(0), 0) {
            for line in goal {
                assert!(!line.contains("SECTOR") && !line.contains("LAP"), "{line}");
            }
        }
    }

    #[test]
    fn the_pinned_goal_takes_the_first_rule_that_applies() {
        let goal =
            |p: &Progress, mode| pinned_goal(p, mode, 5000).map(|[a, b]| format!("{a} / {b}"));
        let rookie = pilot(1, 1, 0);
        assert_eq!(
            goal(&rookie, Mode::Cadet).unwrap(),
            "CLEAR CADET / 2 LOSS MAX"
        );
        assert_eq!(
            goal(&rookie, Mode::Heat(0)).unwrap(),
            "WINGS IN 3 RUNS / EACH TO ZONE 1-D"
        );
        // Past the rookie shields, the shop opening next run.
        let one = pilot(1, 3, 0);
        assert_eq!(goal(&one, Mode::Heat(0)).unwrap(), "SHOP OPENS / NEXT RUN");
        // The medal the last run came nearest to, with the number.
        let chain = Progress {
            near: 2,
            mark: 41,
            ..pilot(3, 3, 0)
        };
        assert_eq!(
            goal(&chain, Mode::Heat(0)).unwrap(),
            "CHAIN 60 / YOU 41 OF 60"
        );
        // Without a number, its hint.
        let nest = Progress { near: 6, ..chain };
        assert_eq!(
            goal(&nest, Mode::Heat(0)).unwrap(),
            "NEST RAIDER / CLEAR A NEST"
        );
        // Earned since: the next rung by sector.
        let earned = Progress {
            medals: 1 << 5,
            ..nest
        };
        assert_eq!(
            goal(&earned, Mode::Heat(0)).unwrap(),
            "NORMAL: ZONE 1-D / YOU 3 OF 4"
        );
        // A heat not open yet, on the chip: its condition.
        assert_eq!(
            goal(&earned, Mode::Heat(1)).unwrap(),
            "WIN AT NORMAL / YOU 3 OF 8"
        );
        // Everything done: beat the mode's best.
        let done = Progress {
            heat: 3,
            medals: 0xFF,
            ..pilot(60, 16, 0)
        };
        assert_eq!(
            goal(&done, Mode::Heat(3)).unwrap(),
            "BEAT YOUR BEST / AT HEAT 3"
        );
        assert_eq!(
            pinned_goal(&done, Mode::Heat(2), 0).unwrap(),
            ["SET A BEST".to_string(), "AT HEAT 2".to_string()]
        );
    }

    #[test]
    fn also_goals_are_the_next_two_after_the_pinned_one() {
        let chain = Progress {
            near: 2,
            mark: 41,
            ..pilot(3, 3, 0)
        };
        assert_eq!(
            also_goals(&chain, Mode::Heat(0), 100),
            ["NORMAL: ZONE 1-D", "REACH ZONE 2-A"]
        );
        let done = Progress {
            heat: 3,
            medals: 0xFF,
            ..pilot(60, 16, 0)
        };
        assert!(also_goals(&done, Mode::Heat(3), 100).is_empty());
    }

    /// The design's pace (unknown 1), on a scripted slow learner's first
    /// ten runs (the furthest sector of each, all at NORMAL): a new light
    /// every 1 to 3 runs. Medals are left out (they come by play, not by
    /// runs), so this is the ladder's floor. A bot career probe is still
    /// to do: the core's bots are test-only inside its crate.
    #[test]
    fn a_slow_learner_sees_a_new_light_every_one_to_three_runs() {
        let reached = [1, 1, 2, 2, 3, 3, 3, 4, 4, 5];
        let mut progress = pilot(0, 0, 0);
        let mut last = 0;
        for (run, &sector) in reached.iter().enumerate() {
            progress.runs += 1;
            progress.sector = progress.sector.max(sector);
            progress.normal = progress.normal.max(sector);
            let new = unseen(&progress);
            if !new.is_empty() {
                let gap = run + 1 - last;
                assert!(
                    (1..=3).contains(&gap),
                    "run {} after {gap}: {new:?}",
                    run + 1
                );
                last = run + 1;
                see(&mut progress, &new);
            }
        }
        assert!(reached.len() - last <= 3, "lights stop at run {last}");
    }
}
