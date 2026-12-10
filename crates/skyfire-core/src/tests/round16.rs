//! Round sixteen's balance probes (`plans/claude/skyfire-round16.md`,
//! section 6), all ignored, run by hand:
//! `cargo test -p skyfire-core --release <probe> -- --ignored --nocapture`.
//!
//! - [`probe_wall`]: where long runs end, danger by depth, scores, the
//!   fractures taken and the late kinds met (goals G1 to G4, G9 to G11,
//!   G15).
//! - [`probe_bosses_r16`]: zone bosses and wardens apart, their phases,
//!   the cap's share and NO-HIT (G5 to G8, G14, decision 4).
//! - [`probe_careers_r16`]: a learning pilot's first runs under today's
//!   rookie shields and under the help level (G12, G13).
//!
//! Environment: `SKYFIRE_PROBE_SEEDS` (20 unset), `SKYFIRE_PROBE_PILOT`
//! (`lapsing`, `safe`, `greedy` or `aiming`; all unset),
//! `SKYFIRE_PROBE_GATE` (`dive`, `rung`, `first`: [`bots::gate_policy`])
//! `SKYFIRE_PROBE_FRACTURE` (`first`, `avoid`, `alternate`, `clean`:
//! [`bots::fracture_policy`]), `SKYFIRE_PROBE_BEACON` (`left`,
//! `take`, `avoid`: [`bots::beacon_policy`]) and `SKYFIRE_PROBE_CSV`
//! (a file `probe_wall` writes one line a run to: pilot, seed, score,
//! bank bonus or 0, last gate reached, reached FIRST LIGHT, legs flown;
//! phase 6 pairs two gate policies seed by seed for G11).

use super::*;
use bots::{BossFight, Bot, RunStats, median};

/// The probes' pilots: name, bot and lapse.
const PILOTS: [(&str, Bot, f32); 4] = [
    ("Lapsing", Bot::Greedy, bots::LAPSING),
    ("Safe", Bot::Safe, bots::LAPSE),
    ("Greedy", Bot::Greedy, bots::LAPSE),
    ("Aiming", Bot::Aiming, bots::LAPSE),
];

/// Zones the probes print, 1 first.
const ZONES: u32 = 16;

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Seeds (or pilots) per probe: `SKYFIRE_PROBE_SEEDS`, 20 unset.
fn seed_count() -> u64 {
    env("SKYFIRE_PROBE_SEEDS")
        .and_then(|n| n.parse().ok())
        .unwrap_or(20)
}

/// The pilots `SKYFIRE_PROBE_PILOT` names (all unset).
fn pilots() -> Vec<(&'static str, Bot, f32)> {
    let pick = env("SKYFIRE_PROBE_PILOT").map(|p| p.to_lowercase());
    PILOTS
        .into_iter()
        .filter(|(name, _, _)| pick.as_ref().is_none_or(|p| *p == name.to_lowercase()))
        .collect()
}

/// Whole runs of each pilot on seeds 1 to [`seed_count`], at full pace,
/// to the hour cap.
fn probe_runs(pilots: &[(&'static str, Bot, f32)]) -> Vec<Vec<RunStats>> {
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

fn mean(values: &[u64]) -> f64 {
    let sum = values.iter().fold(0.0, |sum, &v| sum + v as f64);
    sum / values.len().max(1) as f64
}

/// The zone a run leg is in.
fn zone_at(sector: u32) -> u32 {
    sector.div_ceil(ZONE_LEGS)
}

/// The run reached zone `zone` (its leg A started).
fn reached(run: &RunStats, zone: u32) -> bool {
    run.sector > (zone - 1) * ZONE_LEGS
}

/// Steps the run spent in zone `zone` (to its end, for the zone it
/// ended in), if it reached it.
fn zone_steps(run: &RunStats, zone: u32) -> Option<u32> {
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
fn zone_length(run: &RunStats, zone: u32) -> Option<u32> {
    let first = ((zone - 1) * ZONE_LEGS) as usize;
    let from = *run.sector_starts.get(first)?;
    let to = *run.sector_starts.get(first + ZONE_LEGS as usize)?;
    Some(to - from)
}

/// Hits taken and ships lost in zone `zone` of `run`.
fn zone_hurt(run: &RunStats, zone: u32) -> (u32, u32) {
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
fn at_cap(run: &RunStats) -> bool {
    run.steps >= bots::RUN_CAP
}

/// Phase 0 on: where runs end, how fast danger rises with depth, the
/// scores, the fractures taken and the late kinds met. Run by hand:
/// `cargo test -p skyfire-core --release probe_wall -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_wall() {
    let pilots = pilots();
    let all = probe_runs(&pilots);
    if let Some(path) = env("SKYFIRE_PROBE_CSV") {
        let mut csv = String::from("pilot,seed,score,bonus,gate,won,legs\n");
        for ((name, _, _), runs) in pilots.iter().zip(&all) {
            for (seed, run) in (1..).zip(runs) {
                csv += &format!(
                    "{name},{seed},{},{},{},{},{}\n",
                    run.score,
                    run.banked.unwrap_or(0),
                    run.gates.last().map_or(0, |g| g.0),
                    u8::from(run.won),
                    run.sector
                );
            }
        }
        std::fs::write(path, csv).unwrap();
    }
    for ((name, _, _), runs) in pilots.iter().zip(&all) {
        let n = runs.len();
        // G9: zone lengths.
        let lengths: Vec<String> = (1..=ZONES)
            .filter_map(|zone| {
                let mut l: Vec<u32> = runs.iter().filter_map(|r| zone_length(r, zone)).collect();
                (!l.is_empty()).then(|| {
                    let med = minutes(median(&mut l));
                    let p90 = minutes(percentile(&mut l, 90));
                    format!("z{zone} {med:.2}/{p90:.2} ({})", l.len())
                })
            })
            .collect();
        println!(
            "{name} zone length median/p90 min (flown): {}",
            lengths.join(", ")
        );
        // G1, G3: reach and ends.
        let reach: Vec<usize> = (1..=ZONES)
            .map(|zone| runs.iter().filter(|r| reached(r, zone)).count())
            .collect();
        let past = |zone: u32| runs.iter().filter(|r| zone_at(r.sector) > zone).count();
        let capped = runs.iter().filter(|r| at_cap(r)).count();
        println!(
            "{name} runs reaching zone 1..{ZONES}: {reach:?}; past zone 10 {}, past zone 14 {}, at the hour cap {capped} (of {n})",
            past(10),
            past(14),
        );
        // G4: hits and ships lost a minute, by zone.
        let mut rates = Vec::new();
        for zone in 1..=ZONES {
            let (mut hits, mut lost, mut steps) = (0, 0, 0);
            for run in runs {
                if let Some(s) = zone_steps(run, zone) {
                    let (h, l) = zone_hurt(run, zone);
                    hits += h;
                    lost += l;
                    steps += s;
                }
            }
            if steps == 0 {
                continue;
            }
            let per = |count: u32| count as f32 / minutes(steps);
            rates.push(format!("z{zone} {:.2}/{:.2}", per(hits), per(lost)));
        }
        println!("{name} hits/ships lost a minute: {}", rates.join(", "));
        let span = |from: u32, to: u32| {
            let (mut lost, mut steps) = (0, 0);
            for run in runs {
                for zone in from..=to {
                    if let Some(s) = zone_steps(run, zone) {
                        lost += zone_hurt(run, zone).1;
                        steps += s;
                    }
                }
            }
            lost as f32 / minutes(steps).max(f32::EPSILON)
        };
        let (deep, mid) = (span(9, 12), span(4, 6));
        println!(
            "{name} ships lost a minute, zones 9-12 / zones 4-6: {deep:.2} / {mid:.2} = {:.1}",
            deep / mid.max(f32::EPSILON)
        );
        // G10, G11: scores; banked runs against those that reached
        // FIRST LIGHT (the first bank) and flew on.
        let mut scores: Vec<u64> = runs.iter().map(|r| r.score).collect();
        let mut banked: Vec<u64> = runs
            .iter()
            .filter(|r| r.banked.is_some())
            .map(|r| r.score)
            .collect();
        let mut diving: Vec<u64> = runs
            .iter()
            .filter(|r| r.banked.is_none() && r.won)
            .map(|r| r.score)
            .collect();
        let (bm, dm) = (mean(&banked), mean(&diving));
        let (bmed, dmed) = (median(&mut banked), median(&mut diving));
        println!(
            "{name} score mean {:.0}, median {}, largest {} ({:.1} % of u32::MAX); banked {} mean {bm:.0} median {bmed}, dived on from FIRST LIGHT {} mean {dm:.0} median {dmed}; banked over dived on: mean {:.2}, median {:.2}",
            mean(&scores),
            median(&mut scores),
            scores.iter().max().copied().unwrap_or(0),
            100.0 * scores.iter().max().copied().unwrap_or(0) as f64 / f64::from(u32::MAX),
            banked.len(),
            diving.len(),
            bm / dm.max(1.0),
            bmed as f64 / dmed.max(1) as f64,
        );
        // Fractures taken, by kind.
        let taken: Vec<String> = Fracture::ALL
            .iter()
            .map(|f| {
                let ranks: u32 = runs.iter().map(|r| u32::from(r.fractures[f.index()])).sum();
                let runs = runs.iter().filter(|r| r.fractures[f.index()] > 0).count();
                format!("{} {ranks} ranks in {runs} runs", f.name())
            })
            .collect();
        println!("{name} fractures: {}", taken.join(", "));
        // G15: the late kinds met.
        let deep: Vec<&RunStats> = runs.iter().filter(|r| reached(r, 6)).collect();
        let both = deep.iter().filter(|r| r.met[0] && r.met[1]).count();
        let stackers = runs.iter().filter(|r| r.met[0]).count();
        let wallers = runs.iter().filter(|r| r.met[1]).count();
        println!(
            "{name} late kinds: runs reaching zone 6 {}, met a STACKER and a WALLER {both}; met a STACKER {stackers}, a WALLER {wallers}",
            deep.len()
        );
        // Phase 5: the synergies formed, runs and median zone formed in.
        let formed: Vec<String> = Synergy::ALL
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let mut zones: Vec<u32> = runs
                    .iter()
                    .map(|r| r.synergies[k])
                    .filter(|&z| z > 0)
                    .collect();
                zones.sort();
                let mid = zones.get(zones.len() / 2).copied().unwrap_or(0);
                format!("{} {} (zone {mid})", s.name(), zones.len())
            })
            .collect();
        let any = runs
            .iter()
            .filter(|r| r.synergies.iter().any(|&z| z > 0))
            .count();
        let deep_any = deep
            .iter()
            .filter(|r| r.synergies.iter().any(|&z| z > 0))
            .count();
        println!(
            "{name} synergies: any {any} of {} runs ({deep_any} of {} reaching zone 6); {}",
            runs.len(),
            deep.len(),
            formed.join(", ")
        );
    }
}

/// One class of boss for [`probe_bosses_r16`]: its name and which fights
/// it counts.
type BossClass = (&'static str, fn(&BossFight) -> bool);

const BOSS_CLASSES: [BossClass; 5] = [
    ("zone boss", |b| b.zone_boss),
    ("plain zone boss", |b| b.zone_boss && !b.champion),
    ("champion", |b| b.champion),
    ("warden", |b| b.warden),
    ("leg boss", |b| !b.zone_boss && !b.warden),
];

/// Phase 0 on: zone bosses, wardens and other leg bosses apart, by zone:
/// time to kill, escapes, phases timed out and cleared with NO-HIT, the
/// cap's share of the damage and champions; full bosses a zone. Run by
/// hand:
/// `cargo test -p skyfire-core --release probe_bosses_r16 -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_bosses_r16() {
    let pilots = pilots();
    let all = probe_runs(&pilots);
    for ((name, _, _), runs) in pilots.iter().zip(&all) {
        let fights: Vec<BossFight> = runs.iter().flat_map(|r| r.bosses.iter().copied()).collect();
        for (class, keep) in BOSS_CLASSES {
            for zone in 1..=10u32 {
                let met: Vec<&BossFight> = fights
                    .iter()
                    .filter(|b| keep(b) && zone_at(b.sector) == zone)
                    .collect();
                if met.is_empty() {
                    continue;
                }
                let fell: Vec<_> = met.iter().filter(|b| b.fell).collect();
                let escaped = met.iter().filter(|b| b.escaped).count();
                let ended = fell.len() + escaped;
                let mut kill: Vec<u32> = fell.iter().map(|b| b.steps).collect();
                let phases: u32 = met.iter().map(|b| b.phases).sum();
                let timeouts: u32 = met.iter().map(|b| b.timeouts).sum();
                let no_hits: u32 = met.iter().map(|b| b.no_hits).sum();
                let dealt: u64 = met.iter().map(|b| u64::from(b.dealt)).sum();
                let capped: u64 = met.iter().map(|b| u64::from(b.capped)).sum();
                let champions = met.iter().filter(|b| b.champion).count();
                let share = |part: u32, whole: u32| 100.0 * part as f32 / whole.max(1) as f32;
                println!(
                    "{name} {class} zone {zone}: met {}, fell {}, escaped {escaped} ({:.1} % of ended), time to kill median {:.1} s p90 {:.1} s; phases {phases}, timed out {:.1} %, NO-HIT {:.1} %; capped {:.1} % of damage; champions {champions}",
                    met.len(),
                    fell.len(),
                    share(escaped as u32, ended as u32),
                    median(&mut kill) as f32 / 60.0,
                    percentile(&mut kill, 90) as f32 / 60.0,
                    share(timeouts, phases),
                    share(no_hits, phases),
                    100.0 * capped as f64 / (dealt + capped).max(1) as f64,
                );
            }
        }
        // G14: full bosses (wardens apart) a zone entered.
        let zones: u32 = runs.iter().map(|r| zone_at(r.sector)).sum();
        let full = fights.iter().filter(|b| !b.warden).count();
        let zone_bosses: Vec<_> = fights.iter().filter(|b| b.zone_boss).collect();
        let escaped = zone_bosses.iter().filter(|b| b.escaped).count();
        println!(
            "{name} full bosses a zone: {full} in {zones} zones = {:.2}; zone bosses escaped {escaped} of {} ({:.1} %)",
            full as f32 / zones.max(1) as f32,
            zone_bosses.len(),
            100.0 * escaped as f32 / zone_bosses.len().max(1) as f32,
        );
        // Phase 4: the beacon taken, and each tint's fights (zones 3 to
        // 10) against the plain zone bosses of the same zones.
        let (offered, taken) = runs
            .iter()
            .fold((0, 0), |(o, t), r| (o + r.beacons.0, t + r.beacons.1));
        println!(
            "{name} beacon: offered on {offered} route picks, taken {taken} ({:.1} %)",
            100.0 * taken as f32 / offered.max(1) as f32
        );
        let tints: [BossClass; 4] = [
            ("plain", |b| !b.champion),
            ("EMBER", |b| b.tint == Some(Tint::Ember)),
            ("QUICK", |b| b.tint == Some(Tint::Quick)),
            ("GILT", |b| b.tint == Some(Tint::Gilt)),
        ];
        for (tint, keep) in tints {
            let met: Vec<&BossFight> = fights
                .iter()
                .filter(|b| b.zone_boss && (3..=10).contains(&zone_at(b.sector)) && keep(b))
                .collect();
            let mut kill: Vec<u32> = met.iter().filter(|b| b.fell).map(|b| b.steps).collect();
            let escaped = met.iter().filter(|b| b.escaped).count();
            let phases: u32 = met.iter().map(|b| b.phases).sum();
            let timeouts: u32 = met.iter().map(|b| b.timeouts).sum();
            println!(
                "{name} {tint} zone bosses, zones 3-10: met {}, fell {}, escaped {escaped}, time to kill median {:.1} s p90 {:.1} s, phases timed out {:.1} %",
                met.len(),
                kill.len(),
                median(&mut kill) as f32 / 60.0,
                percentile(&mut kill, 90) as f32 / 60.0,
                100.0 * timeouts as f32 / phases.max(1) as f32,
            );
        }
    }
}

/// How a learning pilot's runs are helped in [`probe_careers_r16`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HelpRule {
    /// Today's rookie shields: every ship in leg A until a run reaches
    /// leg [`TODAY_GRADUATE`].
    Rookie,
    /// The help level from [`HELP_START`], moved by [`next_help`].
    Level,
}

/// The rookie shields stop once a NORMAL run reaches this leg
/// (`ROOKIE_GRADUATE` as of round fifteen).
const TODAY_GRADUATE: u32 = 3;
/// Runs in a career.
const CAREER_RUNS: u32 = 8;

/// Phase 0 on: 200 learning pilots (or `SKYFIRE_PROBE_SEEDS`), the
/// greedy bot with its lapse falling from 0.6 to 0.3 over 8 NORMAL runs
/// to FIRST LIGHT on fresh seeds (`1000 + 37c + i`), under today's
/// rookie shields and under the help level: run 1's median score, runs
/// 2 to 4 against it, runs ending in leg 1, and pilots still helped at
/// run 8. Run by hand:
/// `cargo test -p skyfire-core --release probe_careers_r16 -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_careers_r16() {
    let pilots = seed_count();
    let lapse_at = |i: u32| 0.6 + (0.3 - 0.6) * i as f32 / (CAREER_RUNS - 1) as f32;
    for rule in [HelpRule::Rookie, HelpRule::Level] {
        // Each pilot's runs, with whether each was helped.
        let careers: Vec<Vec<(RunStats, bool)>> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..pilots)
                .map(|c| {
                    scope.spawn(move || {
                        let (mut furthest, mut help) = (0, HELP_START);
                        (0..CAREER_RUNS)
                            .map(|i| {
                                let seed = 1000 + 37 * c + u64::from(i);
                                let mut field = Field::new(seed);
                                let helped = match rule {
                                    HelpRule::Rookie => furthest < TODAY_GRADUATE,
                                    HelpRule::Level => help > 0,
                                };
                                match rule {
                                    HelpRule::Rookie if helped => field.launch_shield(),
                                    HelpRule::Level => field.set_help(help),
                                    HelpRule::Rookie => {}
                                }
                                let run = bots::bot_run_field(
                                    field,
                                    seed,
                                    Bot::Greedy,
                                    lapse_at(i),
                                    bots::Steering::Keys,
                                    RUN_STAGES,
                                    bots::RUN_CAP,
                                );
                                furthest = furthest.max(run.sector);
                                help = next_help(help, run.sector, true);
                                (run, helped)
                            })
                            .collect()
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let run = |i: usize| careers.iter().map(move |c| &c[i]);
        let med = |i: usize| median(&mut run(i).map(|(r, _)| r.lap1_score).collect::<Vec<_>>());
        let first = med(0).max(1);
        let later: Vec<String> = (1..4)
            .map(|i| format!("{:.0} %", 100.0 * med(i) as f32 / first as f32))
            .collect();
        let leg1: Vec<usize> = (0..4)
            .map(|i| run(i).filter(|(r, _)| r.sector == 1 && !r.won).count())
            .collect();
        let helped: Vec<usize> = (0..CAREER_RUNS as usize)
            .map(|i| run(i).filter(|(_, h)| *h).count())
            .collect();
        println!(
            "{rule:?}: {pilots} pilots, run 1 median {first}, runs 2/3/4 of run 1 {}; leg-1 ends runs 1-4 {leg1:?}; helped by run {helped:?}; still helped at run 8 {}",
            later.join(" / "),
            helped[CAREER_RUNS as usize - 1],
        );
    }
}
