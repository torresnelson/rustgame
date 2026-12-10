//! Round seventeen's sound and music
//! (`plans/claude/skyfire-round17.md`, 2.5): the new effects on a
//! phone, the stage songs by zone, the boss's step and the music's
//! memory. Phase 1: the NO-HIT lamp going out and the tally's time
//! bonus.

use super::*;
use crate::game::cues::{SONG_CROSSWIND, SONG_ION_STORM, STAGE_SONGS, TIME_BONUS_AGE, tally_sound};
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

// ---------------------------------------------------------------------
// Phase 2: the SURGE's sounds, the stage songs by zone, the boss's step
// and the music's memory.

/// The SURGE's effects (phase 2).
const SURGE: [&str; 2] = ["surge", "surgeend"];

#[test]
fn the_surge_sounds_have_their_names_and_carry_on_a_phone() {
    assert_eq!(sound_name(Sound::Surge), Some("surge"));
    assert_eq!(sound_name(Sound::SurgeEnd), Some("surgeend"));
    // Round sixteen's G17, as for every new effect: at least 60 % of
    // the energy above 500 Hz, at most 5 % below 120 Hz.
    for name in SURGE {
        let x = get(name);
        let above = share_above(&x, 500.0);
        let deep = 1.0 - share_above(&x, 120.0);
        assert!(above >= 0.6, "{name}: {:.0} % above 500 Hz", 100.0 * above);
        assert!(deep <= 0.05, "{name}: {:.1} % below 120 Hz", 100.0 * deep);
        assert!(x[x.len() - 1].abs() < 1e-3, "{name} ends at rest");
        assert!(peak(&x) <= 0.45, "{name}: peak {:.3}", peak(&x));
    }
}

#[test]
fn the_surge_siren_rises_and_is_not_the_boss_s() {
    // A rising two-tone siren of 0.5 s: its pitch climbs, where the
    // boss's `warning` holds its two tones, and it is shorter and
    // brighter; on a phone it stands 6 dB over every stage loop the
    // surge can come in (zone 4 on) and every boss loop.
    let x = get("surge");
    assert!(
        (seconds(&x) - 0.5).abs() < 0.01,
        "lasts {:.3} s",
        seconds(&x)
    );
    assert!(glide(&x) > 1.2, "rises: {:.2}", glide(&x));
    let warning = get("warning");
    assert!((0.9..1.1).contains(&glide(&warning)), "the warning holds");
    assert!(seconds(&x) < seconds(&warning) - 0.2);
    assert!(crossings_per_second(&x) > 1.2 * crossings_per_second(&warning));
    // It ducks the music, as the boss's warning does; the pot's paying
    // does not (it comes mid-fight and is short).
    assert!(crate::music::ducks("surge"));
    assert!(!crate::music::ducks("surgeend"));
    let own = db(band_rms(&x, 300.0));
    let loops = crate::music::crosswind_tempos()
        .into_iter()
        .chain(crate::music::ion_storm_tempos())
        .chain(crate::music::far_signal_tempos())
        .chain(crate::music::boss_tempos());
    for (step, song, mix) in loops {
        let band = db(band_rms(&sfx::music::render_mixed(&song, &mix), 300.0));
        assert!(
            own - band >= 6.0,
            "surge {:+.1} dB at step {step}",
            own - band
        );
    }
}

#[test]
fn the_surge_pot_plays_the_bank_s_first_three_notes() {
    // `bank`'s run, E5 G#5 B5, without its bell: the same first two
    // notes sample for sample, the third rung on B5, 0.25 s in all.
    let x = get("surgeend");
    assert!(
        (seconds(&x) - 0.25).abs() < 0.01,
        "lasts {:.3} s",
        seconds(&x)
    );
    let bank = get("bank");
    let two = (0.14 * SAMPLE_RATE as f32) as usize;
    let same = x[..two].iter().zip(&bank[..two]);
    assert!(same.clone().all(|(a, b)| (a - b).abs() < 1e-5));
    let third = &x[two + 50..(0.21 * SAMPLE_RATE as f32) as usize];
    let hz = crossings_per_second(third) / 2.0;
    assert!((hz - 987.8).abs() < 40.0, "the third note at {hz:.0} Hz");
    assert!(seconds(&x) < seconds(&bank));
}

#[test]
fn a_diving_run_hears_three_new_songs_by_zone_9() {
    // G12: "Acid Drive" in zones 1 and 2, then a song for each band of
    // zones, each a track of its own; a dive to zone 9 hears four.
    use crate::game::cues::{DEEP_SONGS, SONG_FAR_SIGNAL};
    let songs: Vec<&str> = (1..=9).map(stage_song).collect();
    let mut heard = songs.clone();
    heard.dedup();
    assert_eq!(
        heard,
        [SONG_STAGE, SONG_CROSSWIND, SONG_ION_STORM, SONG_FAR_SIGNAL]
    );
    assert!(heard.len() > 3, "three new songs after Acid Drive");
    for zone in 9..=40 {
        assert_eq!(stage_song(zone), SONG_FAR_SIGNAL, "zone {zone}");
    }
    let names: Vec<&str> = crate::music::tracks().iter().map(|t| t.name).collect();
    for song in DEEP_SONGS {
        assert!(names.contains(&song), "no track {song}");
    }
    // A sector's waves play their zone's song.
    for (lap, stage) in [(1, 1), (2, 1), (2, 5), (3, 1), (4, 8), (5, 1), (6, 3)] {
        let game = in_lap_waves(lap, stage);
        let zone = game.field.zone();
        assert_eq!(game.music().song, Some(stage_song(zone)), "zone {zone}");
    }
}

#[test]
fn the_boss_opens_a_step_under_its_rage_after_a_deep_stage() {
    // G12, decision 3: after a 180 BPM stage the calm boss opens on
    // 163.6 (one step under the final); rage or a low clock lifts it to
    // 180. Before round seventeen it opened on 180 and had nothing left
    // to climb.
    for lap in 3..=5 {
        let mut game = in_boss_fight(lap, 3);
        game.stage_asked = Some((game.field.run_sector(), TEMPO_DEEP));
        assert!(!game.field.boss.unwrap().raging());
        assert_eq!(game.music().tempo, TEMPO_FINAL - 1, "lap {lap} calm");
        let boss = game.field.boss.as_mut().unwrap();
        boss.hp = boss.max_hp / 3 - 1;
        assert!(boss.raging());
        assert_eq!(game.music().tempo, TEMPO_FINAL, "lap {lap} raging");
    }
    // The clock running low lifts it too.
    let mut game = in_boss_fight(3, 3);
    game.stage_asked = Some((game.field.run_sector(), TEMPO_DEEP));
    while game
        .field
        .boss_steps_left()
        .is_some_and(|s| s >= draw::plate::CLOCK_LOW)
    {
        game.stage_asked = Some((game.field.run_sector(), TEMPO_DEEP));
        assert_eq!(game.music().tempo, TEMPO_FINAL - 1);
        game.step(NOTHING);
    }
    assert!(!game.field.boss.unwrap().raging());
    assert_eq!(game.music().tempo, TEMPO_FINAL);
}

#[test]
fn the_boss_always_has_a_step_to_climb() {
    // Every stage step its waves can ask for, at every boss mood: the
    // raging boss is at least one step over the calm one, and the calm
    // one is never under the stage but for the final step.
    for lap in 1..=5 {
        for floor in 0..=TEMPO_DEEP {
            let mut game = in_boss_fight(lap, 3);
            game.stage_asked = Some((game.field.run_sector(), floor));
            let calm = game.music().tempo;
            assert!(calm >= floor.min(TEMPO_FINAL - 1), "lap {lap} {floor}");
            let boss = game.field.boss.as_mut().unwrap();
            boss.hp = boss.max_hp / 3 - 1;
            let raging = game.music().tempo;
            assert!(raging > calm, "lap {lap} floor {floor}: {calm} -> {raging}");
            assert_eq!(raging, TEMPO_FINAL);
        }
    }
}

/// `music` after one frame of `game`: its cues, a slice of render and
/// the frame's time.
fn frame(game: &mut Game, music: &mut Music) {
    game.cue_music(music, &[]);
    music.render(200_000);
    music.advance(1.0 / 60.0);
}

/// Every variant that renders after start-up, as (song, step, samples
/// with its stems).
fn variant_sizes() -> &'static [(&'static str, u8, usize)] {
    use crate::music::{
        boss_tempos, crosswind_tempos, far_signal_tempos, ion_storm_tempos, stage_tempos,
    };
    static SIZES: std::sync::OnceLock<Vec<(&'static str, u8, usize)>> = std::sync::OnceLock::new();
    SIZES.get_or_init(|| {
        let songs = [
            ("stage", stage_tempos()),
            ("boss", boss_tempos()),
            ("crosswind", crosswind_tempos()),
            ("ionstorm", ion_storm_tempos()),
            ("farsignal", far_signal_tempos()),
        ];
        (songs.into_iter())
            .flat_map(|(name, tempos)| {
                (tempos.into_iter())
                    .map(move |(step, song, _)| (name, step, song.len() * song.stems()))
            })
            .collect()
    })
}

/// The music's peak memory over `frames` frames of `game` on its leg:
/// held in its steady state (`Music::held`), and with what is in flight
/// too, as a browser holds it: the render's working buffers and, in the
/// frame a variant is finished, its copy in an `AudioBuffer` before the
/// one here is freed (the browser takes the finished ones each frame).
fn hold(game: &mut Game, music: &mut Music, frames: usize) -> (usize, usize) {
    let (mut steady, mut flight) = (0, 0);
    let ready = |music: &Music| -> Vec<bool> {
        let steps = variant_sizes().iter();
        steps
            .map(|&(name, step, _)| music.ready(name, step))
            .collect()
    };
    for _ in 0..frames {
        game.cue_music(music, &[]);
        let before = ready(music);
        music.render(200_000);
        let copied = (variant_sizes().iter().zip(before).zip(ready(music)))
            .filter(|&((_, was), is)| is && !was)
            .map(|((&(_, _, samples), _), _)| samples)
            .max()
            .unwrap_or(0);
        flight = flight.max(music.held() + music.in_flight() + copied);
        music.advance(1.0 / 60.0);
        steady = steady.max(music.held());
    }
    (steady, flight.max(steady))
}

/// Puts `game` in zone `zone` on `leg` (Waves, the boss or the gate
/// after it), playing.
fn at(game: &mut Game, zone: u32, leg: Leg) {
    game.phase = Phase::Playing;
    game.field.set_zone(zone);
    game.field.leg = leg;
}

#[test]
fn the_music_fits_a_phone_through_a_deep_run() {
    // G14: f32 samples held at once, music and jingles, renders in flight
    // included, through the title, two diving runs to zone 12 and back
    // to the title: each zone's waves, its boss, its gate, then the game
    // over. One stage song at most is held (Acid Drive in zones 1 and 2
    // and on the title, each deep song from the gate before its band),
    // and the next renders only once the one behind is freed. The boss,
    // the title and the jingles stay (2 106 510).
    const BUDGET: usize = 25 << 20;
    let mut music = Music::new(crate::music::tracks());
    let mut game = Game::new(false, 1, 0);
    let mut peak = (0, 0);
    // The title: Acid Drive renders ahead of the boss.
    track(&mut peak, hold(&mut game, &mut music, 240));
    assert!(music.ready(SONG_STAGE, 0), "Acid Drive on the title");
    for run in 0..2 {
        for zone in 1..=12 {
            at(&mut game, zone, Leg::Waves);
            track(&mut peak, hold(&mut game, &mut music, 240));
            assert_eq!(
                music.playing().map(|(song, _)| song),
                Some(stage_song(zone)),
                "run {run} zone {zone}"
            );
            at(&mut game, zone, Leg::Boss);
            track(&mut peak, hold(&mut game, &mut music, 120));
            at(&mut game, zone, Leg::Gate);
            track(&mut peak, hold(&mut game, &mut music, 240));
            // At the gate: the next zone's song is ready, and it is the
            // only stage song held.
            let next = stage_song(zone + 1);
            assert!(music.ready(next, TEMPO_DEEP), "gate {zone}: {next}");
            let held: Vec<&str> = (STAGE_SONGS.into_iter())
                .filter(|&s| music.holds(s))
                .collect();
            assert_eq!(held, [next], "run {run} gate {zone}");
        }
        // Lost in zone 12's waves: the game over, then the title, where
        // the deep song goes and Acid Drive comes back.
        at(&mut game, 12, Leg::Waves);
        track(&mut peak, hold(&mut game, &mut music, 60));
        game.phase = Phase::Over;
        track(&mut peak, hold(&mut game, &mut music, 120));
        game.phase = Phase::Ready;
        track(&mut peak, hold(&mut game, &mut music, 240));
        let held: Vec<&str> = (STAGE_SONGS.into_iter())
            .filter(|&s| music.holds(s))
            .collect();
        assert_eq!(held, [SONG_STAGE], "run {run}: back on the title");
        assert!(music.ready(SONG_STAGE, TEMPO_DEEP));
    }
    let (steady, flight) = peak;
    let mib = |samples: usize| (4 * samples) as f32 / (1 << 20) as f32;
    eprintln!(
        "steady {steady} ({:.2} MiB), in flight {flight} ({:.2} MiB)",
        mib(steady),
        mib(flight)
    );
    // Steady: the boss, the title and the jingles with Acid Drive,
    // 2 106 510 + 2 540 160.
    assert_eq!(steady, 4_646_670, "{steady} samples");
    // In flight: Acid Drive's slowest step rendering, all its steps'
    // stems held and its echo voice working in two buffers of that
    // step's length, 2 x 705 600 (on the title, as at start-up).
    assert_eq!(flight, 6_057_870, "{:.2} MiB", mib(flight));
    assert!(4 * flight <= BUDGET, "{:.2} MiB", mib(flight));
}

/// Keeps the highest of each of `(steady, in flight)`.
fn track(peak: &mut (usize, usize), (steady, flight): (usize, usize)) {
    peak.0 = peak.0.max(steady);
    peak.1 = peak.1.max(flight);
}

/// Samples of render work a frame on a slow phone: the music plugin's
/// first pace, 25 million samples a second for its 4 ms a frame.
const SLOW_PHONE_SLICE: usize = 100_000;

#[test]
fn a_run_started_before_acid_drive_is_ready_waits_and_comes_in() {
    // The pilot starts at once, on the first frame of the title: Acid
    // Drive is not rendered yet. The loop waits silent, never playing
    // what is not there, and comes in at its first sample (a bar line)
    // once its first step is, at a slow phone's pace.
    let mut music = Music::new(crate::music::tracks());
    let mut game = Game::new(false, 1, 0);
    game.cue_music(&mut music, &[]);
    music.render(SLOW_PHONE_SLICE);
    music.advance(1.0 / 60.0);
    at(&mut game, 1, Leg::Waves);
    let mut frames = 0;
    loop {
        game.cue_music(&mut music, &[]);
        music.render(SLOW_PHONE_SLICE);
        music.advance(1.0 / 60.0);
        frames += 1;
        if music.playing().is_some() {
            break;
        }
        assert!(!music.ready(SONG_STAGE, 0), "frame {frames}");
        assert!(frames < 600, "Acid Drive never came");
    }
    eprintln!("Acid Drive came in after {frames} frames");
    assert_eq!(music.playing(), Some((SONG_STAGE, 1)));
    assert_eq!(music.position(), Some(0.0), "at its first sample");
    // It goes on from there, and the rest renders behind it.
    for _ in 0..1_200 {
        frame(&mut game, &mut music);
    }
    assert_eq!(music.playing(), Some((SONG_STAGE, 1)));
    assert!(music.position().is_some_and(|p| p > 0.0));
}

#[test]
fn a_run_resumed_at_a_gate_prepares_the_zone_past_it() {
    // A run saved at gate 2 and resumed from the title: the gate frees
    // Acid Drive and prepares Crosswind. One saved at gate 6: Ion Storm
    // (Acid Drive released at once, half rendered or not); and zone 9's
    // waves wait for theirs only if no gate came before (they prepare it
    // themselves).
    for (gate, next) in [(2, SONG_CROSSWIND), (6, SONG_ION_STORM)] {
        let mut music = Music::new(crate::music::tracks());
        let mut game = Game::new(false, 1, 0);
        hold(&mut game, &mut music, 20);
        assert!(music.holds(SONG_STAGE), "the title's Acid Drive");
        at(&mut game, gate, Leg::Gate);
        assert_eq!(game.music_prepare(), Some(next));
        hold(&mut game, &mut music, 240);
        assert!(music.ready(next, TEMPO_DEEP), "gate {gate}");
        assert!(!music.holds(SONG_STAGE), "gate {gate}: released");
    }
    let mut music = Music::new(crate::music::tracks());
    let mut game = Game::new(false, 1, 0);
    at(&mut game, 6, Leg::Gate);
    hold(&mut game, &mut music, 240);
    assert!(music.ready("ionstorm", TEMPO_DEEP));
    at(&mut game, 9, Leg::Waves);
    assert_eq!(game.music_prepare(), Some("farsignal"));
    let mut frames = 0;
    while music.playing().is_none() {
        frame(&mut game, &mut music);
        frames += 1;
        assert!(frames < 600, "Far Signal never came");
    }
    assert_eq!(music.playing(), Some(("farsignal", 1)));
    assert!(!music.holds("ionstorm"), "released");
    // On the title and after the game over, Acid Drive for the next run.
    game.phase = Phase::Ready;
    assert_eq!(game.music_prepare(), Some(SONG_STAGE));
    game.phase = Phase::Over;
    assert_eq!(game.music_prepare(), Some(SONG_STAGE));
}
