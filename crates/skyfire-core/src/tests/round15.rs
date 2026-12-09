//! Round fifteen: zones, gates and the lane map
//! (`plans/claude/skyfire-endless-design.md`, phases 0 and 1).

use super::*;
use bots::{BossFight, Bot, RunStats, median};

/// The probes' pilots: name, bot and lapse.
const PILOTS: [(&str, Bot, f32); 4] = [
    ("Lapsing", Bot::Greedy, bots::LAPSING),
    ("Safe", Bot::Safe, bots::LAPSE),
    ("Greedy", Bot::Greedy, bots::LAPSE),
    ("Aiming", Bot::Aiming, bots::LAPSE),
];

/// Runs of every pilot on seeds 1 to `SKYFIRE_PROBE_SEEDS` (20 unset).
fn probe_runs() -> Vec<Vec<RunStats>> {
    let count = std::env::var("SKYFIRE_PROBE_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20u64);
    println!("seeds {count}");
    std::thread::scope(|scope| {
        let handles: Vec<Vec<_>> = PILOTS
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
fn percentile(values: &mut [u32], p: usize) -> u32 {
    values.sort_unstable();
    if values.is_empty() {
        return 0;
    }
    values[(values.len() * p / 100).min(values.len() - 1)]
}

fn minutes(steps: u32) -> f32 {
    steps as f32 / bots::MINUTE
}

/// Sectors in a zone's worth of today's run (half a lap).
const ZONE_SECTORS: usize = 4;

/// Phase 0: how long four sectors (a zone's worth) and a lap take, the
/// time to the lap 1 win, and where runs end, in zones of four sectors.
/// Run by hand:
/// `cargo test -p skyfire-core --release probe_zones -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_zones() {
    let all = probe_runs();
    println!("gate policy {:?}", bots::gate_policy());
    for ((name, _, _), runs) in PILOTS.iter().zip(&all) {
        let n = runs.len();
        // Zone lengths, by zone (1 is sectors 1 to 4).
        for zone in 1..=6usize {
            let mut lengths: Vec<u32> = runs
                .iter()
                .filter_map(|r| {
                    let from = *r.sector_starts.get((zone - 1) * ZONE_SECTORS)?;
                    let to = *r.sector_starts.get(zone * ZONE_SECTORS)?;
                    Some(to - from)
                })
                .collect();
            if lengths.is_empty() {
                continue;
            }
            let med = median(&mut lengths);
            let p90 = percentile(&mut lengths, 90);
            println!(
                "{name} zone {zone}: flown by {}, length median {:.2} min, p90 {:.2}",
                lengths.len(),
                minutes(med),
                minutes(p90)
            );
        }
        let mut laps: Vec<u32> = runs
            .iter()
            .flat_map(|r| r.lap_starts.windows(2).map(|w| w[1] - w[0]))
            .collect();
        let mut wins: Vec<u32> = runs.iter().filter_map(|r| r.win_steps).collect();
        let banks: Vec<u64> = runs.iter().filter_map(|r| r.banked).collect();
        let mean = |v: &[u64]| v.iter().map(|&s| s as f64).sum::<f64>() / v.len().max(1) as f64;
        let all: Vec<u64> = runs.iter().map(|r| r.score).collect();
        let banked: Vec<u64> = runs
            .iter()
            .filter(|r| r.banked.is_some())
            .map(|r| r.score)
            .collect();
        println!(
            "{name} laps (two zones): {} flown, median {:.2} min; FIRST LIGHT reached {} of {n}, median time {:.2} min; banked {} (mean bonus {:.0}, mean banked score {:.0}); mean score {:.0}",
            laps.len(),
            minutes(median(&mut laps)),
            wins.len(),
            minutes(median(&mut wins)),
            banks.len(),
            mean(&banks),
            mean(&banked),
            mean(&all),
        );
        // Where runs end, in zones of four sectors.
        let mut depth: Vec<u32> = runs
            .iter()
            .map(|r| r.sector.div_ceil(ZONE_SECTORS as u32))
            .collect();
        let past10 = depth.iter().filter(|&&z| z > 10).count();
        let mut ends = [0u32; 12];
        for &z in &depth {
            ends[(z as usize).min(11)] += 1;
        }
        let mut steps: Vec<u32> = runs.iter().map(|r| r.steps).collect();
        let mut scores: Vec<u64> = runs.iter().map(|r| r.score).collect();
        println!(
            "{name} death depth: zone median {}, p10 {}, p90 {}, past zone 10 {past10}; ends by zone 1.. {:?}; run median {:.2} min, score median {}",
            median(&mut depth),
            percentile(&mut depth, 10),
            percentile(&mut depth, 90),
            &ends[1..],
            minutes(median(&mut steps)),
            median(&mut scores),
        );
        // Survival from one zone to the next.
        let reach: Vec<usize> = (1..=8u32)
            .map(|z| {
                runs.iter()
                    .filter(|r| r.sector > (z - 1) * ZONE_SECTORS as u32)
                    .count()
            })
            .collect();
        println!("{name} runs reaching zone 1..8: {reach:?}");
    }
}

/// One row of [`probe_bosses`]: its name and which bosses it counts.
type BossRow = (String, Box<dyn Fn(&BossFight) -> bool>);

/// Phase 0: every boss's time to kill, its hit points, timeouts and the
/// effective damage per second, by lap and by zone of four sectors. Run
/// by hand:
/// `cargo test -p skyfire-core --release probe_bosses -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_bosses() {
    let all = probe_runs();
    let rows: Vec<BossRow> = (1..=4u32)
        .map(|lap| -> BossRow { (format!("lap {lap}"), Box::new(move |b| b.lap == lap)) })
        .chain((1..=8u32).map(|zone| -> BossRow {
            (
                format!("zone {zone}"),
                Box::new(move |b| b.sector.div_ceil(ZONE_SECTORS as u32) == zone),
            )
        }))
        .collect();
    for ((name, _, _), runs) in PILOTS.iter().zip(&all) {
        let fights: Vec<BossFight> = runs.iter().flat_map(|r| r.bosses.iter().copied()).collect();
        for (row, keep) in &rows {
            let met: Vec<&BossFight> = fights.iter().filter(|b| keep(b)).collect();
            if met.is_empty() {
                continue;
            }
            let ended = met.iter().filter(|b| b.fell || b.escaped).count();
            let fell: Vec<_> = met.iter().filter(|b| b.fell).collect();
            let escaped = met.iter().filter(|b| b.escaped).count();
            let mut kill: Vec<u32> = fell.iter().map(|b| b.steps).collect();
            let mut hp: Vec<u32> = met.iter().map(|b| b.max_hp / HP_UNIT).collect();
            // Hits a second, in tenths for a median of whole numbers.
            let mut dps: Vec<u32> = fell
                .iter()
                .map(|b| (b.max_hp as f32 / HP_UNIT as f32 / (b.steps as f32 / 60.0) * 10.0) as u32)
                .collect();
            let mut power: Vec<u32> = met.iter().map(|b| b.power).collect();
            let finals = met.iter().filter(|b| b.last).count();
            println!(
                "{name} {row}: bosses {} (finals {finals}), fell {}, escaped {escaped} ({:.0} % of ended), time to kill median {:.1} s p90 {:.1} s, hp median {}, dps median {:.1} hits/s, power median {}",
                met.len(),
                fell.len(),
                100.0 * escaped as f32 / ended.max(1) as f32,
                median(&mut kill) as f32 / 60.0,
                percentile(&mut kill, 90) as f32 / 60.0,
                median(&mut hp),
                median(&mut dps) as f32 / 10.0,
                median(&mut power),
            );
        }
    }
}
