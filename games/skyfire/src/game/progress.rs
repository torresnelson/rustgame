//! What a pilot has done over all runs, saved as one line of text
//! (`runs=12;wins=1;sector=9;heat=1;medals=37;pick=1;cadet=0;normal=9`):
//! the docks and heat levels it opens, the medals earned, and how far
//! its NORMAL runs have got (the launch shield's end). Missing or unreadable
//! fields read as 0, so old saves (with none) load as a first run.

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
    /// do not count): under `LAUNCH_SHIELD_SECTOR` a NORMAL run's first
    /// ship launches shielded. A save from before round six has none and
    /// reads 0: at most one more shielded launch for a veteran.
    pub normal: u32,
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
            let field = match name.trim() {
                "runs" => &mut progress.runs,
                "wins" => &mut progress.wins,
                "sector" => &mut progress.sector,
                "heat" => &mut progress.heat,
                "medals" => &mut progress.medals,
                "pick" => &mut progress.pick,
                "normal" => &mut progress.normal,
                _ => continue,
            };
            *field = value;
        }
        progress
    }

    /// The save's text.
    pub fn to_text(self) -> String {
        format!(
            "runs={};wins={};sector={};heat={};medals={};pick={};cadet={};normal={}",
            self.runs,
            self.wins,
            self.sector,
            self.heat,
            self.medals,
            self.pick,
            u32::from(self.cadet),
            self.normal
        )
    }

    /// The docks open in the run under way (`runs` counts it).
    pub fn unlocks(&self) -> Unlocks {
        Unlocks {
            shop: self.runs >= SHOP_FROM_RUN,
            derelict: self.sector >= DERELICT_FROM_SECTOR || self.runs >= DERELICT_FROM_RUN,
        }
    }

    /// Whether first-time hints show in the run under way.
    pub fn hints(&self) -> bool {
        self.runs <= HINT_RUNS
    }
}
