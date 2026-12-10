//! The helpers the balance probes share (round sixteen's, moved here
//! in round seventeen's phase 0 so `round17` reuses them without
//! editing `round16`): the pilots, whole probe runs, percentiles, and
//! where a run was by zone.

use super::*;
use bots::{Bot, RunStats};

/// A probe pilot: name, bot and lapse.
pub(super) type Pilot = (&'static str, Bot, f32);

/// The probes' pilots: round sixteen's four (the ones flown when
/// `SKYFIRE_PROBE_PILOT` is unset), then round seventeen's stand-ins
/// for people at the boss, the greedy bot at lapse [`MID3`] and
/// [`MID4`] (flown only when named).
pub(super) const PILOTS: [Pilot; 6] = [
    ("Lapsing", Bot::Greedy, bots::LAPSING),
    ("Safe", Bot::Safe, bots::LAPSE),
    ("Greedy", Bot::Greedy, bots::LAPSE),
    ("Aiming", Bot::Aiming, bots::LAPSE),
    ("Mid3", Bot::Greedy, MID3),
    ("Mid4", Bot::Greedy, MID4),
];

/// The pilots flown when none is named: round sixteen's.
const DEFAULT_PILOTS: usize = 4;
/// The `Mid3` and `Mid4` pilots' lapses.
pub(super) const MID3: f32 = 0.3;
pub(super) const MID4: f32 = 0.4;

/// Zones the probes print, 1 first.
pub(super) const ZONES: u32 = 16;

pub(super) fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Seeds (or pilots) per probe: `SKYFIRE_PROBE_SEEDS`, 20 unset.
pub(super) fn seed_count() -> u64 {
    env("SKYFIRE_PROBE_SEEDS")
        .and_then(|n| n.parse().ok())
        .unwrap_or(20)
}

/// The pilots `SKYFIRE_PROBE_PILOT` names, one or several joined by
/// commas, in [`PILOTS`] order (round sixteen's four unset).
pub(super) fn pilots() -> Vec<Pilot> {
    let Some(pick) = env("SKYFIRE_PROBE_PILOT").map(|p| p.to_lowercase()) else {
        return PILOTS[..DEFAULT_PILOTS].to_vec();
    };
    let named: Vec<&str> = pick.split(',').map(str::trim).collect();
    PILOTS
        .into_iter()
        .filter(|(name, _, _)| named.contains(&name.to_lowercase().as_str()))
        .collect()
}

/// Whole runs of each pilot on seeds 1 to [`seed_count`], at full pace,
/// to the hour cap.
pub(super) fn probe_runs(pilots: &[Pilot]) -> Vec<Vec<RunStats>> {
    let count = seed_count();
    println!(
        "seeds {count}, gate policy {:?}, fracture policy {:?}, beacon policy {:?}",
        bots::gate_policy(),
        bots::fracture_policy(),
        bots::beacon_policy()
    );
    std::thread::scope(|scope| {
        let handles: Vec<Vec<_>> = pilots
            .iter()
            .map(|&(_, bot, lapse)| {
                (1..=count)
                    .map(|seed| {
                        scope.spawn(move || {
                            bots::bot_run_lapsing(
                                seed,
                                bot,
                                lapse,
                                u32::MAX,
                                bots::RUN_CAP,
                                Pace::Full,
                            )
                        })
                    })
                    .collect()
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.into_iter().map(|h| h.join().unwrap()).collect())
            .collect()
    })
}

/// The `p`th percentile (0 to 100) of `values`.
pub(super) fn percentile(values: &mut [u32], p: usize) -> u32 {
    values.sort_unstable();
    if values.is_empty() {
        return 0;
    }
    values[(values.len() * p / 100).min(values.len() - 1)]
}

pub(super) fn minutes(steps: u32) -> f32 {
    steps as f32 / bots::MINUTE
}

pub(super) fn mean(values: &[u64]) -> f64 {
    let sum = values.iter().fold(0.0, |sum, &v| sum + v as f64);
    sum / values.len().max(1) as f64
}

/// The zone a run leg is in.
pub(super) fn zone_at(sector: u32) -> u32 {
    sector.div_ceil(ZONE_LEGS)
}

/// The run reached zone `zone` (its leg A started).
pub(super) fn reached(run: &RunStats, zone: u32) -> bool {
    run.sector > (zone - 1) * ZONE_LEGS
}

/// Steps the run spent in zone `zone` (to its end, for the zone it
/// ended in), if it reached it.
pub(super) fn zone_steps(run: &RunStats, zone: u32) -> Option<u32> {
    let first = ((zone - 1) * ZONE_LEGS) as usize;
    let from = *run.sector_starts.get(first)?;
    let to = run
        .sector_starts
        .get(first + ZONE_LEGS as usize)
        .copied()
        .unwrap_or(run.steps);
    Some(to - from)
}

/// The run flew zone `zone` whole (it reached the next).
pub(super) fn zone_length(run: &RunStats, zone: u32) -> Option<u32> {
    let first = ((zone - 1) * ZONE_LEGS) as usize;
    let from = *run.sector_starts.get(first)?;
    let to = *run.sector_starts.get(first + ZONE_LEGS as usize)?;
    Some(to - from)
}

/// Hits taken and ships lost in zone `zone` of `run`.
pub(super) fn zone_hurt(run: &RunStats, zone: u32) -> (u32, u32) {
    let legs = ((zone - 1) * ZONE_LEGS) as usize..(zone * ZONE_LEGS) as usize;
    let hits = legs
        .clone()
        .filter_map(|i| run.sector_hits.get(i))
        .map(|h| h.0)
        .sum();
    let lost = legs.filter_map(|i| run.sector_losses.get(i)).sum();
    (hits, lost)
}

/// The run was still flying at the hour cap.
pub(super) fn at_cap(run: &RunStats) -> bool {
    run.steps >= bots::RUN_CAP
}
