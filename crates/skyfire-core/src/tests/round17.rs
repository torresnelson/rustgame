//! Round seventeen's balance probes (`plans/claude/skyfire-round17.md`,
//! section 6), all ignored, run by hand:
//! `cargo test -p skyfire-core --release <probe> -- --ignored --nocapture`.
//!
//! - [`probe_boss_build`]: plain zone bosses by zone band and by build
//!   rank, champions by tint, and the rank by zone (G1 to G8).
//!
//! Round sixteen's `probe_wall` and `probe_careers_r16` cover G9 to G11,
//! G18 and G19. The environment is [`probe_kit`](super::probe_kit)'s:
//! `SKYFIRE_PROBE_SEEDS`, `SKYFIRE_PROBE_PILOT` (`mid3` and `mid4` are
//! the stand-ins for people at the boss), `SKYFIRE_PROBE_BEACON` (`take`
//! for the champions) and the rest.

use super::probe_kit::*;
use super::*;
use bots::{BossFight, RunStats, median};

/// A zone boss met in a run: the run and the fight.
type Met<'a> = (&'a RunStats, &'a BossFight);

/// Zone bands of the plain zone bosses: label and zones.
const ZONE_BANDS: [(&str, u32, u32); 4] = [
    ("zones 1-2", 1, 2),
    ("zones 3-5", 3, 5),
    ("zones 6-10", 6, 10),
    ("zones 11+", 11, u32::MAX),
];

/// Build rank bands ([`Field::build_rank`]): label and ranks. The first
/// is [`ARMOR_RANK_FREE`]'s.
const RANK_BANDS: [(&str, u32, u32); 5] = [
    ("rank 0-6", 0, 6),
    ("rank 7-12", 7, 12),
    ("rank 13-18", 13, 18),
    ("rank 19-24", 19, 24),
    ("rank 25+", 25, u32::MAX),
];

/// One line on `set`, the zone bosses of a class: time to kill (p10,
/// median, p90), the cap's share of the damage, NO-HIT by phase, by
/// fight and over leg D, hits and ships lost a fight, escapes and their
/// share, the mean time bonus and the median rank.
fn report(name: &str, label: &str, set: &[Met]) {
    if set.is_empty() {
        println!("{name} {label}: none");
        return;
    }
    let fights = || set.iter().map(|(_, b)| *b);
    let fell: Vec<&BossFight> = fights().filter(|b| b.fell).collect();
    let escaped: Vec<&BossFight> = fights().filter(|b| b.escaped).collect();
    let ended = fell.len() + escaped.len();
    let mut kill: Vec<u32> = fell.iter().map(|b| b.steps).collect();
    let seconds = |steps: u32| steps as f32 / 60.0;
    let (p10, p90) = (percentile(&mut kill, 10), percentile(&mut kill, 90));
    let dealt: u64 = fights().map(|b| u64::from(b.dealt)).sum();
    let capped: u64 = fights().map(|b| u64::from(b.capped)).sum();
    let phases: u32 = fights().map(|b| b.phases).sum();
    let no_hits: u32 = fights().map(|b| b.no_hits).sum();
    let flawless = fell.iter().filter(|b| b.no_hits == b.phases).count();
    let any_pay = fights().filter(|b| b.no_hits > 0).count();
    let fight_pay = fell.iter().filter(|b| b.no_hit_bonus > 0).count();
    let leg_clean = set
        .iter()
        .filter(|(run, b)| {
            b.fell
                && run
                    .sector_hits
                    .get(b.sector as usize - 1)
                    .is_some_and(|h| h.0 == 0)
        })
        .count();
    let hits: u32 = fights().map(|b| b.hits).sum();
    let lost: u32 = fights().map(|b| b.lost).sum();
    let share = escaped.iter().fold(0.0, |sum, b| sum + b.share) / escaped.len().max(1) as f32;
    let time_bonus = fell.iter().map(|b| b.time_bonus).sum::<u64>() as f64;
    let mut ranks: Vec<u32> = fights().map(|b| b.rank).collect();
    let pct = |part: usize, whole: usize| 100.0 * part as f32 / whole.max(1) as f32;
    let n = set.len();
    println!(
        "{name} {label}: met {n}, fell {}, escaped {} ({:.1} % of ended, share {share:.2}); time to kill p10/median/p90 {:.1}/{:.1}/{:.1} s; capped {:.1} %; NO-HIT phases {:.1} %, flawless fights {:.1} %, any pay {:.1} %, fight prize {:.1} %, leg D clean {:.1} %; hits a fight {:.2}, ships lost {:.2}; time bonus mean {:.0}; rank median {}",
        fell.len(),
        escaped.len(),
        pct(escaped.len(), ended),
        seconds(p10),
        seconds(median(&mut kill)),
        seconds(p90),
        100.0 * capped as f64 / (dealt + capped).max(1) as f64,
        pct(no_hits as usize, phases as usize),
        pct(flawless, fell.len()),
        pct(any_pay, n),
        pct(fight_pay, fell.len()),
        pct(leg_clean, fell.len()),
        hits as f32 / n as f32,
        lost as f32 / n as f32,
        time_bonus / fell.len().max(1) as f64,
        median(&mut ranks),
    );
}

/// Phase 0 on: plain zone bosses by zone band and by build rank band,
/// each tint's champions against the plain zone bosses of zones 3-10
/// (run with `SKYFIRE_PROBE_BEACON=take`), and the median rank and
/// synergies at the zone boss by zone. Run by hand:
/// `cargo test -p skyfire-core --release probe_boss_build -- --ignored --nocapture`.
#[test]
#[ignore = "a print-only balance probe, run by hand"]
fn probe_boss_build() {
    let pilots = pilots();
    let all = probe_runs(&pilots);
    for ((name, _, _), runs) in pilots.iter().zip(&all) {
        let met: Vec<Met> = runs
            .iter()
            .flat_map(|run| run.bosses.iter().map(move |b| (run, b)))
            .filter(|(_, b)| b.zone_boss)
            .collect();
        let class = |keep: &dyn Fn(&BossFight) -> bool| -> Vec<Met> {
            met.iter().copied().filter(|(_, b)| keep(b)).collect()
        };
        for (label, from, to) in ZONE_BANDS {
            let set = class(&|b| !b.champion && (from..=to).contains(&zone_at(b.sector)));
            report(name, &format!("plain {label}"), &set);
        }
        for (label, from, to) in RANK_BANDS {
            let set = class(&|b| !b.champion && (from..=to).contains(&b.rank));
            report(name, &format!("plain {label}"), &set);
        }
        let deep = |b: &BossFight| (3..=10).contains(&zone_at(b.sector));
        for (label, tint) in [
            ("EMBER", Tint::Ember),
            ("QUICK", Tint::Quick),
            ("GILT", Tint::Gilt),
        ] {
            let set = class(&|b| b.tint == Some(tint) && deep(b));
            report(name, &format!("{label} zones 3-10"), &set);
        }
        report(
            name,
            "plain zones 3-10",
            &class(&|b| !b.champion && deep(b)),
        );
        report(name, "plain all", &class(&|b| !b.champion));
        let by_zone: Vec<String> = (1..=10)
            .map(|zone| {
                let at: Vec<&BossFight> = met
                    .iter()
                    .map(|(_, b)| *b)
                    .filter(|b| zone_at(b.sector) == zone)
                    .collect();
                let mut ranks: Vec<u32> = at.iter().map(|b| b.rank).collect();
                let mut synergies: Vec<u32> = at.iter().map(|b| b.synergies).collect();
                format!("z{zone} {}/{}", median(&mut ranks), median(&mut synergies))
            })
            .collect();
        println!(
            "{name} rank/synergies median at the zone boss: {}",
            by_zone.join(", ")
        );
    }
}
