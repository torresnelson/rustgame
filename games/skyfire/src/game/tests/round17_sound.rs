//! Round seventeen's sound and music
//! (`plans/claude/skyfire-round17.md`, 2.5): the new effects on a
//! phone, the stage songs by zone, the boss's step and the music's
//! memory. Phase 1: the NO-HIT lamp going out and the tally's time
//! bonus.

use super::*;
use crate::game::cues::{TIME_BONUS_AGE, tally_sound};
use crate::sounds::NO_HIT_LOST_DELAY;
use sfx::{SAMPLE_RATE, band_rms, crossings_per_second, db, peak, rms};

/// A sound's samples by name.
fn get(name: &str) -> Vec<f32> {
    crate::sounds::sounds()
        .into_iter()
        .find(|&(n, _)| n == name)
        .map(|(_, samples)| samples)
        .unwrap_or_else(|| panic!("no sound {name}"))
}

/// The share of `samples`' energy above `hz` (through `sfx::band_rms`'s
/// high-pass).
fn share_above(samples: &[f32], hz: f32) -> f32 {
    (band_rms(samples, hz) / rms(samples)).powi(2)
}

/// Seconds of `samples`.
fn seconds(samples: &[f32]) -> f32 {
    samples.len() as f32 / SAMPLE_RATE as f32
}

/// `samples` from the first sample that sounds: a sound's notes
/// without any rest before them.
fn sounding(samples: &[f32]) -> &[f32] {
    let first = samples.iter().position(|s| s.abs() > 1e-4).unwrap_or(0);
    &samples[first..]
}

/// Pitch movement: zero crossings per second of the second half over
/// the first's (over 1 rises, under 1 falls).
fn glide(samples: &[f32]) -> f32 {
    let (first, second) = samples.split_at(samples.len() / 2);
    crossings_per_second(second) / crossings_per_second(first)
}

/// Round seventeen's phase 1 effects.
const NEW: [&str; 2] = ["nohitlost", "timebonus"];

#[test]
fn the_new_sounds_have_their_own_names() {
    assert_eq!(sound_name(Sound::NoHitLost), Some("nohitlost"));
    assert_eq!(sound_name(Sound::TimeBonus), Some("timebonus"));
    let names: Vec<&str> = crate::sounds::sounds().iter().map(|(n, _)| *n).collect();
    for name in NEW {
        assert!(names.contains(&name), "no sound called {name}");
    }
}

#[test]
fn the_new_sounds_carry_on_a_phone_speaker() {
    // Round sixteen's G17, kept for every new effect: at least 60 % of
    // the energy above 500 Hz, at most 5 % below 120 Hz (the part a
    // phone speaker drops).
    for name in NEW {
        let x = get(name);
        let above = share_above(&x, 500.0);
        let deep = 1.0 - share_above(&x, 120.0);
        assert!(above >= 0.6, "{name}: {:.0} % above 500 Hz", 100.0 * above);
        assert!(deep <= 0.05, "{name}: {:.1} % below 120 Hz", 100.0 * deep);
    }
}

#[test]
fn the_lamp_goes_out_quietly_and_falls() {
    // Two falling notes over 0.12 s at 0.15, after the hit's crash: a
    // lamp going out, not an alarm. Quieter than every sound of the
    // fight that can come with it, and falling where NO-HIT rises.
    let x = get("nohitlost");
    let notes = sounding(&x);
    let lead = seconds(&x) - seconds(notes);
    assert!(
        (lead - NO_HIT_LOST_DELAY).abs() < 0.005,
        "waits {lead:.3} s"
    );
    assert!(
        (seconds(notes) - 0.12).abs() < 0.01,
        "notes last {:.3} s",
        seconds(notes)
    );
    assert!(x[x.len() - 1].abs() < 1e-3, "ends at rest");
    assert!(peak(&x) <= 0.16, "peak {:.3}", peak(&x));
    assert!(glide(notes) < 0.9, "falls: {:.2}", glide(notes));
    for loud in ["playerhit", "shield", "bomb", "nohit", "warning"] {
        assert!(peak(&x) < peak(&get(loud)), "nohitlost not under {loud}");
    }
    // Apart from the chain's drop, the other soft fall: higher.
    let drop = crossings_per_second(&get("chaindrop"));
    assert!(
        crossings_per_second(notes) > 1.5 * drop,
        "nohitlost not over chaindrop"
    );
}

#[test]
fn the_lamp_is_heard_after_the_hit_that_put_it_out() {
    // In the window of its notes, above 800 Hz (its notes are 880 Hz
    // and over; the crash's whine falls under 400 Hz), the lamp stands
    // at least 3 dB over what is left of each sound of a hit: the
    // crash's noise and the shield's clang are past their heads.
    let x = get("nohitlost");
    let start = (NO_HIT_LOST_DELAY * SAMPLE_RATE as f32) as usize;
    let own = db(band_rms(&x[start..], 800.0));
    for hit in ["playerhit", "shield"] {
        let other = get(hit);
        let end = x.len().min(other.len());
        let tail = db(band_rms(&other[start..end], 800.0));
        assert!(
            own - tail >= 3.0,
            "nohitlost {own:.1} dB against {hit}'s tail {tail:.1}"
        );
    }
}

#[test]
fn the_new_sounds_are_heard_over_the_boss_and_the_stage() {
    // On a phone (above 300 Hz), each over its own notes stands at
    // least 6 dB over every boss loop and stage@3 at full volume (no
    // ducking): quiet, but the lamp is heard in the fight.
    let loops: Vec<(String, Vec<f32>)> = crate::music::BOSS_STEPS
        .into_iter()
        .map(|step| (format!("boss@{step}"), crate::music::boss(step)))
        .chain([("stage@3".to_string(), crate::music::stage(3))])
        .map(|(name, (song, mix))| (name, sfx::music::render_mixed(&song, &mix)))
        .collect();
    for name in NEW {
        let x = get(name);
        let own = db(band_rms(sounding(&x), 300.0));
        for (loop_name, music) in &loops {
            let band = db(band_rms(music, 300.0));
            assert!(
                own - band >= 6.0,
                "{name} {:+.1} dB over {loop_name}",
                own - band
            );
        }
    }
}

#[test]
fn the_time_bonus_runs_up_once_in_the_tally() {
    // A rising triangle run of 0.3 s, ending at rest, under the bomb's
    // peak and over the tally's own tick, which it plays among.
    let x = get("timebonus");
    assert!(
        (seconds(&x) - 0.3).abs() < 0.01,
        "lasts {:.3} s",
        seconds(&x)
    );
    assert!(x[x.len() - 1].abs() < 1e-3, "ends at rest");
    assert!(peak(&x) <= 0.45, "peak {:.3}", peak(&x));
    assert!(glide(&x) > 1.2, "rises: {:.2}", glide(&x));
    let tick = get("tally");
    assert!(
        crossings_per_second(&x) > crossings_per_second(&tick),
        "brighter than the tick"
    );
    // The tally's cue: once over the whole count, at its age, and only
    // when a time bonus was paid (not a warden's tally or an escape's).
    let paid = Tally {
        time_bonus: 2_500,
        ..Tally::default()
    };
    let ages: Vec<u64> = (0..TALLY_SHOW)
        .filter(|&age| tally_sound(&paid, age).is_some())
        .collect();
    assert_eq!(ages, [TIME_BONUS_AGE]);
    assert_eq!(tally_sound(&paid, TIME_BONUS_AGE), Some("timebonus"));
    let none = Tally {
        escaped: Some(7),
        ..Tally::default()
    };
    assert!((0..TALLY_SHOW).all(|age| tally_sound(&none, age).is_none()));
}

#[test]
fn the_tally_cue_reads_the_game_s_tally() {
    // The game's tally, at its age: the run once, at TIME_BONUS_AGE.
    let mut game = Game::new(false, 1, 0);
    let paid = Tally {
        time_bonus: 1_000,
        ..Tally::default()
    };
    game.field.leg = Leg::Salvage;
    game.tally = Some((paid, game.steps, None));
    assert_eq!(game.tally_cue(), None, "not at age 0");
    game.steps += TIME_BONUS_AGE;
    assert_eq!(game.tally_cue(), Some("timebonus"));
    game.steps += 1;
    assert_eq!(game.tally_cue(), None, "once");
}

#[test]
fn the_new_sounds_leave_the_music_be() {
    // Neither ducks: the lamp comes with the hit that put it out, whose
    // own sound ducks when it is loud, and the run plays over the
    // clear jingle, which ducking would cut into.
    for name in NEW {
        assert!(!crate::music::ducks(name), "{name} ducks the music");
    }
}

/// Every sound name `game` plays over the next `steps` steps, with
/// those already queued.
fn heard(game: &mut Game, steps: u64) -> Vec<&'static str> {
    let mut heard = game.take_sounds();
    for _ in 0..steps {
        game.step(NOTHING);
        heard.extend(game.take_sounds());
    }
    heard
}

#[test]
fn a_real_fall_runs_the_time_bonus_once_and_an_escape_never() {
    // A zone boss downed fast (under par) through the real step: the
    // run plays once over the whole tally, among the count's ticks.
    let mut game = super::round16_ui::deep(3, 4);
    game.field.ship.invulnerable = u32::MAX;
    game.field.start_boss();
    game.field.boss.as_mut().unwrap().y = skyfire_core::BOSS_Y;
    let fire = Held {
        fire: true,
        ..NOTHING
    };
    for _ in 0..3_000 {
        let Some(boss) = game.field.boss.as_mut() else {
            break;
        };
        // One hit point a phase: it falls in about a second, far under
        // par (the armour cap only slows damage, which this skips).
        boss.hp = boss.hp.min(1);
        game.field.ship.x = boss.x;
        game.step(fire);
    }
    assert!(game.field.boss.is_none() && game.field.cleared(), "it fell");
    let (tally, _, _) = game.tally.expect("a fall's tally");
    assert_eq!(tally.escaped, None);
    assert!(tally.time_bonus > 0, "{tally:?}");
    let sounds = heard(&mut game, TALLY_SHOW);
    assert_eq!(game.tally_age(), None, "the tally is gone");
    let runs = sounds.iter().filter(|&&s| s == "timebonus").count();
    assert_eq!(runs, 1, "{sounds:?}");
    assert!(sounds.contains(&"tally"), "the count still ticks");
    // A boss that got away paid no time bonus: no run.
    let mut game = escaping();
    assert!(game.tally.is_some_and(|(t, _, _)| t.escaped.is_some()));
    let sounds = heard(&mut game, TALLY_SHOW);
    assert!(!sounds.contains(&"timebonus"), "{sounds:?}");
}

/// Prints the new sounds' measurements: length, peak, RMS, phone band
/// (above 300 Hz) against `stage@3` and the boss loops, and the shares
/// above 500 Hz and below 120 Hz:
/// `cargo test -p skyfire --release round17_sound_probe -- --ignored --nocapture`.
#[test]
#[ignore = "prints measurements"]
fn round17_sound_probe() {
    let loops: Vec<(String, Vec<f32>)> = [("stage", 3u8)]
        .into_iter()
        .chain(crate::music::BOSS_STEPS.map(|s| ("boss", s)))
        .map(|(name, step)| {
            let (song, mix) = if name == "stage" {
                crate::music::stage(step)
            } else {
                crate::music::boss(step)
            };
            (
                format!("{name}@{step}"),
                sfx::music::render_mixed(&song, &mix),
            )
        })
        .collect();
    for (name, x) in &loops {
        println!("{name}: phone {:.1} dBFS", db(band_rms(x, 300.0)));
    }
    // What is left of a hit's sound above 800 Hz in 0.12 s windows, by
    // the window's start: where the lamp can land clear of it.
    let window = (0.12 * SAMPLE_RATE as f32) as usize;
    for hit in ["playerhit", "shield", "bomb"] {
        let x = get(hit);
        let cells: Vec<String> = [0.0f32, 0.1, 0.15, 0.2, 0.25, 0.3]
            .iter()
            .map(|&at| {
                let start = (at * SAMPLE_RATE as f32) as usize;
                let end = x.len().min(start + window);
                let level = if start < end {
                    db(band_rms(&x[start..end], 800.0))
                } else {
                    f32::NEG_INFINITY
                };
                format!("{at:.2} s {level:.1}")
            })
            .collect();
        println!("{hit} above 800 Hz: {}", cells.join(", "));
    }
    println!("| Sound | s | peak | RMS dBFS | phone dBFS | >500 Hz | <120 Hz |");
    for name in NEW.into_iter().chain(["nohit", "tally", "chaindrop"]) {
        let x = get(name);
        let notes = sounding(&x);
        println!(
            "| {name} | {:.3} | {:.3} | {:.1} | {:.1} | {:.0} % | {:.1} % |",
            seconds(&x),
            peak(&x),
            db(rms(notes)),
            db(band_rms(notes, 300.0)),
            100.0 * share_above(&x, 500.0),
            100.0 * (1.0 - share_above(&x, 120.0)),
        );
    }
}
