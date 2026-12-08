//! What a pilot has done over all runs, saved as one line of text
//! (`runs=12;wins=1;sector=9;heat=1;medals=37;pick=1;cadet=0;normal=9;rules=8;seen=5;near=2;mark=41;bare=48200`):
//! the docks and heat levels it opens, the medals earned, how far
//! its NORMAL runs have got (the launch shield's end), what the hangar
//! has shown lit, the medal the last run came nearest to and the best
//! run without rookie shields. Missing or unreadable fields read as 0,
//! so old saves (with none) load as a first run; a save with no `seen`
//! is from before the hangar (see [`Progress::seen`]), one with no
//! `bare` from before round thirteen (see [`Progress::bare`]).

use super::LAUNCH_SHIELD_SECTOR;
use skyfire_core::Unlocks;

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
pub const RULES: u32 = 9;
/// First-time hints show in this many first runs.
pub const HINT_RUNS: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    /// The furthest run sector reached at the normal pace (CADET runs
    /// do not count): under `LAUNCH_SHIELD_SECTOR` a NORMAL run comes
    /// with rookie shields. A save from before round six has none and
    /// reads 0: at most one more rookie run for a veteran.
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
    pub bare: Option<u32>,
    /// Scanlines over the screen (SETUP; round fifteen): off unless set.
    pub scanlines: bool,
}

impl Progress {
    /// Read a save; missing or bad fields are 0.
    pub fn parse(text: &str) -> Progress {
        let mut progress = Progress::default();
        for part in text.split(';') {
            let Some((name, value)) = part.split_once('=') else {
                continue;
            };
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
            if name.trim() == "bare" {
                progress.bare = Some(value);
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
            None if self.normal >= LAUNCH_SHIELD_SECTOR => ";bare=-".to_string(),
            None => String::new(),
        };
        let scan = if self.scanlines { ";scan=1" } else { "" };
        format!(
            "runs={};wins={};sector={};heat={};medals={};pick={};cadet={};normal={};rules={}{seen}{lit};near={};mark={}{bare}{scan}",
            self.runs,
            self.wins,
            self.sector,
            self.heat,
            self.medals,
            self.pick,
            u32::from(self.cadet),
            self.normal,
            self.rules,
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
    /// past the rookie runs (`normal` at least `LAUNCH_SHIELD_SECTOR`),
    /// is from before round thirteen and reads `best`, its NORMAL best,
    /// so a veteran is never told `BARE BEST SET`. A rookie's stays
    /// unset, and so does a graduate's `bare=-`.
    pub fn settle_bare(&mut self, saved: &str, best: u32) {
        let has_bare = saved.split(';').any(|part| {
            part.split_once('=')
                .is_some_and(|(n, _)| n.trim() == "bare")
        });
        if self.bare.is_none() && !has_bare && self.normal >= LAUNCH_SHIELD_SECTOR {
            self.bare = Some(best);
        }
    }

    /// Whether first-time hints show in the run under way.
    pub fn hints(&self) -> bool {
        self.runs <= HINT_RUNS
    }
}
