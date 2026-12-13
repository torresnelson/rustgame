use super::*;
use crate::measure::{ends_silent, largest_step};
use crate::music::render;
use crate::{SAMPLE_RATE, peak};

// The fixture is the demo sheet (`compose::demo`).
use demo::{jingles, sheet, stage, title};

fn seconds(samples: usize) -> f32 {
    samples as f32 / SAMPLE_RATE as f32
}

/// 2 Mi samples: the music budget of an action game (decision 3, 8 MiB
/// of f32; `sandbox_ui::music::kit::MUSIC_BUDGET`).
const BUDGET: usize = 2 * 1024 * 1024;

// ---------------------------------------------------------------------
// The band and the loops.

#[test]
fn band_gains_sum_to_the_peak() {
    let sum = Band::LEAD_GAIN + Band::ECHO_GAIN + Band::BASS_GAIN + Band::KIT_GAIN;
    assert!((sum - PEAK).abs() < 1e-6, "{sum}");
    // The echo has an instrument for each of the lead's, so delayed
    // lead rows play on it as they are.
    assert!(Band::ECHOS.len() >= Band::LEADS.len());
    // Every envelope stays within 1, so a voice peaks at its gain.
    let all = Band::LEADS
        .iter()
        .chain(&Band::ECHOS)
        .chain(&Band::BASSES)
        .copied()
        .chain(Band::kit());
    for instrument in all {
        assert!(instrument.envelope.iter().all(|v| (0.0..=1.0).contains(v)));
    }
}

#[test]
fn a_band_loop_of_16_bars_is_exactly_16_bars() {
    let song = stage();
    assert_eq!(song.rows, 16 * BAR);
    assert_eq!(song.frames_per_beat(), 24);
    assert_eq!(song.bar(), 24 * 1470);
    let samples = render(&song);
    assert_eq!(samples.len(), 16 * song.bar());
    let title = title();
    assert_eq!(render(&title).len(), 8 * title.bar());
}

#[test]
fn a_band_loop_has_a_continuous_seam_within_headroom() {
    for (name, song) in [
        ("title", title()),
        ("stage", stage()),
        ("hurry", sheet().hurry()),
    ] {
        let x = render(&song);
        assert!(x.iter().all(|s| s.is_finite()), "{name}");
        let top = peak(&x);
        assert!(top <= PEAK, "{name} peaks at {top}");
        assert!(top > 0.1, "{name} peaks at only {top}");
        let seam = (x[0] - x[x.len() - 1]).abs();
        let inside = largest_step(&x);
        assert!(seam <= inside, "{name}: seam step {seam} over {inside}");
        assert!(x[0].abs() < 1e-3 && x[x.len() - 1].abs() < 1e-3, "{name}");
    }
}

#[test]
fn a_band_loop_renders_the_same_every_time() {
    let a = render(&stage());
    let b = render(&stage());
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_jingle_ends_in_silence() {
    for (name, song) in jingles() {
        let x = render(&song);
        assert!(ends_silent(&x, 0.05, 1e-3), "{name} rings on");
        assert!(ends_silent(&x, JINGLE_TAIL_SECONDS, 1e-3), "{name}");
        assert!(peak(&x) <= PEAK, "{name} peaks at {}", peak(&x));
        assert!(ends_stopped(&song), "{name}");
        let s = seconds(x.len());
        let (low, high) = match name {
            "start" => (1.0, 2.0),
            "clear" | "over" => (2.0, 3.0),
            _ => (0.5, 1.5),
        };
        assert!((low..=high).contains(&s), "{name} lasts {s} s");
    }
}

#[test]
fn a_shorter_part_stops_at_its_own_end() {
    let song = jingle(
        24,
        vec![
            Band::lead(line("C5 . . . . . . .")),
            Band::bass(line("C3 . .")),
        ],
    );
    let bass = &song.voices[1].rows;
    assert_eq!(bass.len(), song.rows);
    assert_eq!(bass[3], Row::Off);
    assert_eq!(song.voices[0].rows[8], Row::Off);
    // 8 rows, a stop row and a tail of at least 0.1 s (one 0.1 s row).
    assert_eq!(song.rows, 10);
}

// ---------------------------------------------------------------------
// The cue sheet.

#[test]
fn cue_sheet_makes_the_four_kinds_of_track() {
    let sheet = sheet();
    // A title loop.
    assert_eq!(sheet.title.len(), 8 * sheet.title.bar());
    // A stage loop and its hurry: the same bars, faster.
    let tempos = sheet.stage_tempos();
    assert_eq!(
        tempos.iter().map(|(t, _)| *t).collect::<Vec<_>>(),
        [STAGE_TEMPO, HURRY_TEMPO]
    );
    let (stage, hurry) = (&tempos[0].1, &tempos[1].1);
    assert_eq!(stage.len() / stage.bar(), 16);
    assert_eq!(hurry.len() / hurry.bar(), 16);
    assert_eq!(hurry.len() % hurry.bar(), 0);
    assert!(hurry.bpm() > stage.bpm());
    assert_eq!(hurry.voices, stage.voices);
    // Jingles by name.
    for name in ["start", "clear", "over", "best"] {
        assert!(sheet.jingle(name).is_some(), "{name}");
    }
    assert!(sheet.jingle("title").is_none());
}

#[test]
fn the_sheet_fits_the_music_budget() {
    let sheet = sheet();
    let held = sheet.samples();
    let rendered = render(&sheet.title).len()
        + render(&sheet.stage).len()
        + render(&sheet.hurry()).len()
        + sheet
            .jingles
            .iter()
            .map(|(_, s)| render(s).len())
            .sum::<usize>();
    assert_eq!(held, rendered);
    assert!(held <= BUDGET, "{held} samples, over {BUDGET}");
}

#[test]
#[should_panic(expected = "not faster")]
fn cue_sheet_refuses_a_slow_hurry() {
    cue_sheet(title(), stage(), 24, Vec::new());
}

#[test]
#[should_panic(expected = "two jingles")]
fn cue_sheet_refuses_twin_jingles() {
    let mut j = jingles();
    j.push(j[0].clone());
    cue_sheet(title(), stage(), 20, j);
}

#[test]
#[should_panic(expected = "does not stop")]
fn cue_sheet_refuses_a_loop_as_a_jingle() {
    cue_sheet(title(), stage(), 20, vec![("over", stage())]);
}

#[test]
#[should_panic(expected = "not whole bars")]
fn loop_song_refuses_half_a_bar() {
    loop_song(24, vec![Band::lead(line("C5 . . . . . . ."))]);
}

#[test]
#[should_panic(expected = "does not fill")]
fn loop_song_refuses_parts_of_two_lengths() {
    let one = rows(&[rest()]);
    let two = rows(&n(2, &rest()));
    loop_song(24, vec![Band::lead(one), Band::bass(two)]);
}

#[test]
#[should_panic(expected = "sum to")]
fn loop_song_refuses_gains_over_one() {
    let bar = rows(&[rest()]);
    loop_song(
        24,
        vec![
            Part::new(&Band::LEADS, bar.clone(), 0.6),
            Part::new(&Band::BASSES, bar, 0.6),
        ],
    );
}

// ---------------------------------------------------------------------
// Text rows.

#[test]
#[should_panic(expected = "not a bar")]
fn rows_refuses_a_short_bar() {
    rows(&["C5 . . ."]);
}

#[test]
fn text_helpers_build_bars() {
    assert_eq!(n(2, "x"), ["x", "x"]);
    assert_eq!(cat(vec![bars(&["a"]), bars(&["b", "c"])]), ["a", "b", "c"]);
    assert_eq!(rest().split_whitespace().count(), BAR);
    assert_eq!(up("C4 . F#3:2 - h", 1), "C5 . F#4:2 - h");
    assert_eq!(up("Bb5 E2", -1), "Bb4 E1");
    // A bar line is skipped, in counting and in parsing.
    assert_eq!(rows(&["C4 . . . | . . . . | . . . . | . . . ."]).len(), BAR);
}

#[test]
fn drum_letters_are_the_kit() {
    let hits = line("k s h o c t w x p . -");
    assert_eq!(Band::KIT.len(), 9);
    for (i, (_, note, _)) in Band::KIT.iter().enumerate() {
        assert_eq!(hits[i], parse(&format!("{note}:{i}"))[0]);
    }
    assert_eq!(&hits[9..], [Row::Hold, Row::Off]);
    // The steam letters play the steam band's percussion.
    let kit = Band::kit();
    assert_eq!(
        kit[5..],
        [steam::TICK, steam::TOCK, steam::HISS, steam::CHUFF]
    );
    assert_eq!(line("t w x p"), parse("C8:5 F7:6 C9:7 C9:8"));
}

#[test]
fn delayed_wraps_round_the_loop() {
    let x = line("C4 D4 E4 F4 -");
    assert_eq!(delayed(&x, 2), line("F4 - C4 D4 E4"));
    assert_eq!(delayed(&x, 5), x);
    assert!(delayed(&[], 3).is_empty());
}

#[test]
fn on_stem_moves_a_part_to_a_layer() {
    let bar = rows(&[rest()]);
    let song = loop_song(
        24,
        vec![Band::lead(bar.clone()), Band::drums(bar).on_stem(1)],
    );
    assert_eq!(song.stems(), 2);
}

// ---------------------------------------------------------------------
// The steam band.

/// A steam loop of two bars with every voice of the layout sounding:
/// horns (tongued, slurred, fading, the whistle), the music box, gears
/// and a stab, the tuba's oom and walk, and the steam percussion.
fn steam_loop() -> Song {
    use steam::{Steam, gears, oom, pah, tines, walk};
    let lead = rows(&bars(&[
        "G4 . . B4:1 D5:1 - G5:3 . . . D5:2 . . . D5:4 .",
        "E5 . . C5:1 E5:1 - G5:3 . E5:2 . . . - - - -",
    ]));
    let works = rows(&[tines("G5", "B5", "D6"), gears("C5", "E5", "G5")]);
    assert_eq!(rows(&[pah("C5:7")]).len(), BAR);
    let tuba = rows(&[oom("G3", "D3"), walk("C3", "G3", "E3", "F#3")]);
    let kit = rows(&n(2, "k . t . w . t . s . p p x . . ."));
    loop_song(
        25,
        vec![
            Steam::lead(steam::BRASSES, lead),
            Steam::works(works),
            Steam::tuba(tuba),
            Band::drums(kit),
        ],
    )
    .swung(0.6)
}

#[test]
fn the_steam_band_plays_within_the_band_peak() {
    use steam::Steam;
    // Every steam instrument's envelope stays within 1, so a voice
    // still peaks at its gain and the band at PEAK.
    let all = steam::CORNETS
        .iter()
        .chain(&steam::BRASSES)
        .chain(&steam::TRUMPETS)
        .chain(&Steam::WORKS)
        .chain(&Steam::TUBAS)
        .copied()
        .chain(Band::kit());
    for instrument in all {
        assert!(instrument.envelope.iter().all(|v| (0.0..=1.0).contains(v)));
    }
    // The layout: the works and tuba keep the band's own first.
    assert_eq!(Steam::WORKS[..5], Band::ECHOS);
    assert_eq!(Steam::TUBAS[..3], Band::BASSES);
    assert_eq!(Steam::WORKS[9], steam::WHISTLE);
    for set in [steam::CORNETS, steam::BRASSES, steam::TRUMPETS] {
        assert_eq!(set[1], steam::tongued(set[0]));
        assert_eq!(set[3], steam::slurred(set[0]));
        assert_eq!(set[4], steam::WHISTLE);
        assert_eq!(set[0].bend, steam::SCOOP);
        assert!(set[3].bend.is_empty() && set[3].glide > 0);
    }
    assert!(steam::BRASS.filter.is_some() && steam::TRUMPET.filter.is_some());
    assert!(steam::CORNET.filter.is_none());
    let song = steam_loop();
    let gains: Vec<f32> = song.voices.iter().map(|v| v.gain).collect();
    assert_eq!(
        gains,
        [
            Band::LEAD_GAIN,
            Band::ECHO_GAIN,
            Band::BASS_GAIN,
            Band::KIT_GAIN
        ]
    );
    let x = render(&song);
    assert_eq!(x.len(), 2 * song.bar());
    let top = peak(&x);
    assert!(top <= PEAK && top > 0.05, "peaks at {top}");
    assert!(x[0].abs() < 1e-3 && x[x.len() - 1].abs() < 1e-3);
    let again = render(&steam_loop());
    assert!(
        x.iter()
            .zip(&again)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

#[test]
fn a_horn_scoops_up_from_a_tone_below_every_time() {
    // A long horn note: its first frames a tone and a semitone under,
    // then on the note for good (no wrap round, however long).
    let horn = steam::CORNET;
    assert_eq!(horn.bend, [-2.0, -1.0, 0.0]);
    let long = loop_song(
        60,
        vec![Part::new(
            &[horn],
            line("A4 . . . . . . . . . . . . . . ."),
            0.3,
        )],
    );
    let x = render(&long);
    // 4 s of A4 (440 Hz): the last second has the note's pitch.
    let tail = &x[x.len() - 22_050..x.len() - 2_000];
    let crossings = tail
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    let hz = crossings as f32 / 2.0 / seconds(tail.len());
    assert!((hz - 440.0).abs() < 3.0, "{hz} Hz");
    // A slurred note does not scoop, a tine strikes an octave up.
    assert!(steam::slurred(horn).bend.is_empty());
    assert_eq!(steam::BOX.bend, [12.0, 0.0]);
}

#[test]
fn a_swung_loop_keeps_its_swing_in_the_hurry() {
    let stage = steam_loop();
    assert_eq!(stage.groove, [7, 8, 5, 5]);
    let sheet = cue_sheet(stage.clone(), stage, 20, Vec::new());
    let hurry = sheet.hurry();
    assert_eq!(hurry.frames_per_beat(), 20);
    assert!(hurry.groove[0] + hurry.groove[1] > hurry.groove[2] + hurry.groove[3]);
    assert_eq!(hurry.len(), 2 * hurry.bar());
}

#[test]
fn fade_is_an_even_ramp() {
    const RAMP: [f32; 5] = fade(1.0, 0.0);
    assert_eq!(RAMP, [1.0, 0.75, 0.5, 0.25, 0.0]);
    let swell: [f32; 3] = fade(0.2, 0.8);
    assert!((swell[1] - 0.5).abs() < 1e-6);
}

#[test]
fn part_with_adds_a_games_own_instruments() {
    let extra = Instrument::new(crate::Wave::Triangle);
    let part = Band::echo(line("C5:5")).with(&[extra]);
    assert_eq!(part.instruments.len(), Band::ECHOS.len() + 1);
    assert_eq!(part.instruments[5], extra);
}

/// Writes the fixture sheet as WAVs (the stage twice over, to hear the
/// seam) to `$RUSTGAME_MUSIC_DIR`, and prints its numbers: run with
/// `RUSTGAME_MUSIC_DIR=dir cargo test -p sfx write_the_demo -- --ignored --nocapture`.
#[test]
#[ignore = "a probe: writes WAVs"]
fn write_the_demo() {
    use crate::measure::{phone_share, sub_share};
    use crate::{db, rms, wav_bytes};
    let dir = std::env::var("RUSTGAME_MUSIC_DIR").expect("RUSTGAME_MUSIC_DIR");
    let dir = std::path::Path::new(&dir);
    let start = std::time::Instant::now();
    let sheet = sheet();
    let mut songs = vec![
        ("title", sheet.title.clone()),
        ("stage", sheet.stage.clone()),
        ("hurry", sheet.hurry()),
    ];
    songs.extend(sheet.jingles.iter().cloned());
    let rendered: Vec<(&str, Vec<f32>)> = songs.iter().map(|(n, s)| (*n, render(s))).collect();
    let took = start.elapsed();
    println!(
        "rendered in {:.1} ms, {} samples",
        took.as_secs_f64() * 1e3,
        sheet.samples()
    );
    println!("| Cue | s | BPM | peak | RMS dBFS | phone share dB | sub share dB |");
    for (i, ((name, song), (_, x))) in songs.iter().zip(&rendered).enumerate() {
        println!(
            "| {name} | {:.2} | {:.1} | {:.3} | {:.1} | {:.1} | {:.1} |",
            seconds(x.len()),
            song.bpm(),
            peak(x),
            db(rms(x)),
            phone_share(x),
            sub_share(x),
        );
        // The three loops twice over, so the seam plays; jingles once.
        let out: Vec<f32> = match i {
            0..3 => x.iter().chain(x.iter()).copied().collect(),
            _ => x.clone(),
        };
        std::fs::write(dir.join(format!("demo-{name}.wav")), wav_bytes(&out)).unwrap();
    }
}
