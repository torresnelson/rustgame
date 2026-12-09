//! What a pilot has done over all runs, saved as one line of text
//! (`runs=12;wins=1;sector=9;heat=1;medals=37;pick=1;cadet=0;normal=9;rules=10;help=0;depth=9;seen=5;near=2;mark=41;bare=48200;speed=80;extra=1`):
//! the docks and heat levels it opens, the medals earned, how far
//! its NORMAL runs have got, the help level, the assist picked, what the hangar
//! has shown lit, the medal the last run came nearest to and the best
//! run without rookie shields. Missing or unreadable fields read as 0,
//! so old saves (with none) load as a first run; a save with no `seen`
//! is from before the hangar (see [`Progress::seen`]), one with no
//! `bare` from before round thirteen (see [`Progress::bare`]), one with
//! no `help` or `depth` from before round sixteen (see
//! [`Progress::help`] and [`Progress::depth`]).

use skyfire_core::{ASSIST_SPEEDS, Assist, HELP_START, Unlocks, ZONE_LEGS};

/// The old rookie runs' end (round thirteen's `ROOKIE_GRADUATE`): a save
/// whose NORMAL runs reached this run leg is a veteran's, for the bare
/// best's and the help level's load rules.
pub const VETERAN_SECTOR: u32 = skyfire_core::ROOKIE_GRADUATE;

/// Where the progress is saved.
pub const PROGRESS_KEY: &str = "skyfire.progress";
/// The shop opens from this run on: the first has only free choices,
/// the economy comes once the basics are known.
pub const SHOP_FROM_RUN: u32 = 2;
/// The derelict (cursed items) opens once a run has reached this
/// sector, or from this run on, so nobody is locked out for ever.
pub const DERELICT_FROM_SECTOR: u32 = 5;
pub const DERELICT_FROM_RUN: u32 = 6;
/// The rules round this build flies: a pilot whose last run was under
/// older rules (a save without `rules`, read 0) is told `NEW RULES`.
pub const RULES: u32 = 10;
/// First-time hints show in this many first runs.
pub const HINT_RUNS: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Runs started, this one included.
    pub runs: u32,
    /// Runs won (the lap 1 final down).
    pub wins: u32,
    /// The furthest run sector reached (lap 2 sector 1 is 9).
    pub sector: u32,
    /// The highest heat open (a win at a heat opens the next).
    pub heat: u32,
    /// Medals earned, a bit each.
    pub medals: u32,
    /// The heat picked last.
    pub pick: u32,
    /// CADET was picked last.
    pub cadet: bool,
    /// The furthest run sector reached at the normal pace (CADET and
    /// assisted runs do not count). Before round sixteen a NORMAL run
    /// under `VETERAN_SECTOR` came with rookie shields; now it only
    /// sets the help level a save without one loads with.
    pub normal: u32,
    /// The rules round of the last run started (`RULES`; 0 before round
    /// eight).
    pub rules: u32,
    /// What the hangar has shown lit, a bit per part
    /// (`hangar::Part::bit`): a part lit but not seen lights up on the
    /// next visit and wears a NEW tag. `None` for a save from before the
    /// hangar: `Game::load` marks everything it
    /// already earns as seen, so a veteran sees no light-up.
    pub seen: Option<u32>,
    /// What has lit up in the hangar, a bit per part: a part plays its
    /// light-up once ever, recorded the moment it plays (or is skipped).
    /// `None` for a save without it: `Game::load` counts what is seen
    /// as lit (for a save from before the hangar, everything earned).
    pub lit: Option<u32>,
    /// The medal the last run came nearest to, its index plus 1 (0 for
    /// none), and the pilot's number for it (0 for none): the hangar's
    /// pinned goal.
    pub near: u32,
    pub mark: u32,
    /// The bare best: the best NORMAL score (heat 0, not DAILY) of a run
    /// without rookie shields, the mark a graduate's runs are judged
    /// against while it is under the NORMAL best (round thirteen,
    /// decision 2 C). `None` until the first such run starts; a save
    /// without it from a pilot past the rookie runs reads the NORMAL
    /// best ([`Progress::settle_bare`]).
    pub bare: Option<u64>,
    /// Scanlines over the screen (SETUP; round fifteen): off unless set.
    pub scanlines: bool,
    /// The help level: ships launched shielded in zone 1 (0 to
    /// `HELP_MAX`; round sixteen, 2.3). A save without it loads with
    /// `HELP_START`, or 0 from a pilot past the old rookie runs
    /// (`normal` at least `VETERAN_SECTOR`).
    pub help: u32,
    /// The deepest NORMAL run leg reached, `(zone - 1) x 4 + leg` (zone 1
    /// leg A is 1): [`depth_text`] shows it as `7-3`. A save without it
    /// reads `normal`, which already counts run legs (zone =
    /// `ceil(sector / 4)`).
    pub depth: u32,
    /// The assist options picked in SETUP (round sixteen, 2.8), kept
    /// like the scanlines: `speed` (GAME SPEED, percent) and `extra`
    /// (EXTRA SHIELD), written only when on.
    pub assist: Assist,
}

impl Default for Progress {
    /// A new pilot: nothing done, full help (`HELP_START`).
    fn default() -> Self {
        Progress {
            runs: 0,
            wins: 0,
            sector: 0,
            heat: 0,
            medals: 0,
            pick: 0,
            cadet: false,
            normal: 0,
            rules: 0,
            seen: None,
            lit: None,
            near: 0,
            mark: 0,
            bare: None,
            scanlines: false,
            help: HELP_START,
            depth: 0,
            assist: Assist::OFF,
        }
    }
}

/// A depth (run leg) as `zone-leg`: 27 is `7-3`.
pub fn depth_text(depth: u32) -> String {
    let leg = depth.max(1) - 1;
    format!("{}-{}", leg / ZONE_LEGS + 1, leg % ZONE_LEGS + 1)
}

/// Read [`depth_text`]'s `zone-leg` back as a run leg.
pub fn parse_depth(text: &str) -> Option<u32> {
    let (zone, leg) = text.trim().split_once('-')?;
    let (zone, leg): (u32, u32) = (zone.parse().ok()?, leg.parse().ok()?);
    if zone == 0 || !(1..=ZONE_LEGS).contains(&leg) {
        return None;
    }
    zone.checked_sub(1)?
        .checked_mul(ZONE_LEGS)?
        .checked_add(leg)
}

impl Progress {
    /// Read a save; missing or bad fields are 0.
    pub fn parse(text: &str) -> Progress {
        let mut progress = Progress::default();
        let (mut help, mut depth) = (None, None);
        for part in text.split(';') {
            let Some((name, value)) = part.split_once('=') else {
                continue;
            };
            if name.trim() == "bare" {
                // Scores are 64-bit (round sixteen, decision 7).
                if let Ok(bare) = value.trim().parse::<u64>() {
                    progress.bare = Some(bare);
                }
                continue;
            }
            let Ok(value) = value.trim().parse::<u32>() else {
                continue;
            };
            if name.trim() == "cadet" {
                progress.cadet = value != 0;
                continue;
            }
            if name.trim() == "scan" {
                progress.scanlines = value != 0;
                continue;
            }
            if name.trim() == "seen" {
                progress.seen = Some(value);
                continue;
            }
            if name.trim() == "lit" {
                progress.lit = Some(value);
                continue;
            }
            if name.trim() == "help" {
                help = Some(value.min(skyfire_core::HELP_MAX));
                continue;
            }
            if name.trim() == "depth" {
                depth = Some(value);
                continue;
            }
            if name.trim() == "speed" {
                if let Some(&speed) = ASSIST_SPEEDS.iter().find(|&&s| u32::from(s) == value) {
                    progress.assist.speed = speed;
                }
                continue;
            }
            if name.trim() == "extra" {
                progress.assist.shield = value != 0;
                continue;
            }
            let field = match name.trim() {
                "runs" => &mut progress.runs,
                "wins" => &mut progress.wins,
                "sector" => &mut progress.sector,
                "heat" => &mut progress.heat,
                "medals" => &mut progress.medals,
                "pick" => &mut progress.pick,
                "normal" => &mut progress.normal,
                "rules" => &mut progress.rules,
                "near" => &mut progress.near,
                "mark" => &mut progress.mark,
                _ => continue,
            };
            *field = value;
        }
        // Round sixteen's migration (rules round 10): a pilot past the
        // old rookie runs flies bare, any other starts with full help;
        // the depth is the furthest NORMAL run leg.
        let veteran = progress.normal >= VETERAN_SECTOR;
        progress.help = help.unwrap_or(if veteran { 0 } else { HELP_START });
        progress.depth = depth.unwrap_or(progress.normal);
        progress
    }

    /// The save's text (`seen`, `lit` and `bare` only once set, `scan`
    /// only when on).
    pub fn to_text(self) -> String {
        let seen = self
            .seen
            .map_or(String::new(), |seen| format!(";seen={seen}"));
        let lit = self.lit.map_or(String::new(), |lit| format!(";lit={lit}"));
        // A graduate before its first bare run writes `bare=-` (read as
        // `None`), so the load rule tells it from a save before the field.
        let bare = match self.bare {
            Some(bare) => format!(";bare={bare}"),
            None if self.normal >= VETERAN_SECTOR => ";bare=-".to_string(),
            None => String::new(),
        };
        let scan = if self.scanlines { ";scan=1" } else { "" };
        let speed = match self.assist.speed {
            100 => String::new(),
            speed => format!(";speed={speed}"),
        };
        let extra = if self.assist.shield { ";extra=1" } else { "" };
        format!(
            "runs={};wins={};sector={};heat={};medals={};pick={};cadet={};normal={};rules={};help={};depth={}{seen}{lit};near={};mark={}{bare}{scan}{speed}{extra}",
            self.runs,
            self.wins,
            self.sector,
            self.heat,
            self.medals,
            self.pick,
            u32::from(self.cadet),
            self.normal,
            self.rules,
            self.help,
            self.depth,
            self.near,
            self.mark
        )
    }

    /// The docks open in the run under way (`runs` counts it).
    pub fn unlocks(&self) -> Unlocks {
        Unlocks {
            shop: self.runs >= SHOP_FROM_RUN,
            derelict: self.sector >= DERELICT_FROM_SECTOR || self.runs >= DERELICT_FROM_RUN,
        }
    }

    /// The load rule for [`Progress::bare`]: a save (`saved`, the text
    /// this was parsed from) with no `bare` field at all, from a pilot
    /// past the rookie runs (`normal` at least `VETERAN_SECTOR`),
    /// is from before round thirteen and reads `best`, its NORMAL best,
    /// so a veteran is never told `BARE BEST SET`. A rookie's stays
    /// unset, and so does a graduate's `bare=-`.
    pub fn settle_bare(&mut self, saved: &str, best: u64) {
        let has_bare = saved.split(';').any(|part| {
            part.split_once('=')
                .is_some_and(|(n, _)| n.trim() == "bare")
        });
        if self.bare.is_none() && !has_bare && self.normal >= VETERAN_SECTOR {
            self.bare = Some(best);
        }
    }

    /// Whether first-time hints show in the run under way.
    pub fn hints(&self) -> bool {
        self.runs <= HINT_RUNS
    }
}
