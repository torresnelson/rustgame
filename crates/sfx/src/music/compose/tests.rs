use super::*;
use crate::measure::{ends_silent, largest_step};
use crate::music::render;
use crate::{SAMPLE_RATE, peak};

// ---------------------------------------------------------------------
// The fixture: a small, original cue sheet written with the kit, the
// size the plan gives an action game (an 8-bar title, a 16-bar stage, a
// hurry and four jingles).

/// A bar of driving eighths between two octaves of a root.
fn drive(low: &str, high: &str) -> String {
    format!("{low} . {high} . {low} . {high} . {low} . {high} . {low} . {high} .")
}

/// The title: C major, I vi IV V twice at 120 BPM, the lead echoed by
/// held chords.
fn title() -> Song {
    let lead = rows(&bars(&[
        "G4 . C5 . E5 . . . D5 . C5 . G4 . . .",
        "A4 . C5 . E5 . . . G5 . . . E5 . . .",
        "F5 . E5 . D5 . C5 . A4 . . . C5 . . .",
        "D5 . . . . . . . B4 . . . - - - -",
        "G4 . C5 . E5 . . . G5 . E5 . C6 . . .",
        "B5 . A5 . E5 . . . C5 . . . A4 . . .",
        "F5 . . . A5 . . . G5 . F5 . E5 . D5 .",
        "D5:2 . . . . . . . . . . . - - - -",
    ]));
    let chord = |c: &str| format!("{c} . . . . . . . {c} . . . . . . .");
    let chords: Vec<String> = ["C5:4", "A4:3", "F4:4", "G4:4"]
        .iter()
        .map(|c| chord(c))
        .collect();
    let root = |a: &str, b: &str| format!("{a} . . . . . . . {b} . . . . . . .");
    let roots = vec![
        root("C3", "G3"),
        root("A2", "E3"),
        root("F3", "C3"),
        root("G2", "D3"),
    ];
    let kit = cat(vec![
        n(7, "k . . . h . . . k . . . h . . ."),
        bars(&["k . . . h . . . k . h . s . s ."]),
    ]);
    loop_song(
        30,
        vec![
            Band::lead(lead),
            Band::echo(rows(&cat(vec![chords.clone(), chords]))),
            Band::bass(rows(&cat(vec![roots.clone(), roots]))),
            Band::drums(rows(&kit)),
        ],
    )
}

/// The stage: A dorian at 150 BPM, A A' B A', the lead echoed three
/// rows late.
fn stage_lead() -> Vec<Row> {
    let a = [
        "A4 . C5 . D5 . E5 . - . E5 . D5 . C5 .",
        "D5 . . . B4 . . . G4 . A4 . B4 . . .",
    ];
    let d = "F#5 . A5 . G5 . F#5 . E5 . D5 . B4 . . .";
    rows(&cat(vec![
        bars(&a),
        bars(&[
            "F#5 . . . E5 . D5 . A4 . . . D5 . E5 .",
            "E5 . . . . . . . - - A4:1 - C5:1 - E5:1 -",
        ]),
        bars(&a),
        bars(&[d, "A4 . . . . . . . . . . . - . . ."]),
        bars(&[
            "G5 . . . E5 . . . C5 . D5 . E5 . G5 .",
            "B5 . . . A5 . G5 . D5 . . . - . . .",
            "A5 . . . F#5 . . . D5 . E5 . F#5 . A5 .",
            "G5 . . . . . F#5 . E5 . . . B4 . . .",
        ]),
        bars(&a),
        bars(&[d, "A4 . . . . . E5 . D5 . C5 . B4 . - ."]),
    ]))
}

fn stage() -> Song {
    let lead = stage_lead();
    let turn = [drive("A2", "A3"), drive("G2", "G3"), drive("D3", "D4")];
    let a_bars = cat(vec![turn.to_vec(), vec![drive("A2", "A3")]]);
    let bass = cat(vec![
        a_bars.clone(),
        a_bars.clone(),
        vec![
            drive("C3", "C4"),
            drive("G2", "G3"),
            drive("D3", "D4"),
            drive("E3", "E4"),
        ],
        a_bars,
    ]);
    let beat = "k . h . s . h . k . k . s . h .";
    let fill = "k . h . s . h . s . s . s s s s";
    let kit = cat(vec![
        n(7, beat),
        vec![fill.to_owned()],
        bars(&["c . h . s . h . k . k . s . h ."]),
        n(6, beat),
        vec![fill.to_owned()],
    ]);
    loop_song(
        24,
        vec![
            Band::echo(delayed(&lead, 3)),
            Band::lead(lead),
            Band::bass(rows(&bass)),
            Band::drums(rows(&kit)),
        ],
    )
}

fn jingles() -> Vec<(&'static str, Song)> {
    vec![
        (
            "start",
            jingle(
                24,
                vec![
                    Band::lead(line("E5:1 - A5:1 - C#6 . . . E6:2 . . . . . . .")),
                    Band::echo(line("- - - - - - - - A4:4 . . . . . . .")),
                    Band::bass(line("A2 . . . E3 . . . A3:1 . . . . . . .")),
                    Band::drums(line("k . s . k . s . c . . . . . . .")),
                ],
            ),
        ),
        (
            "clear",
            jingle(
                24,
                vec![
                    Band::lead(line(
                        "C5:1 E5:1 G5 . D5:1 F#5:1 A5 . E5:1 G#5:1 B5 . A5:2 . . . . . . . . . . .",
                    )),
                    Band::echo(line("- - - - - - - - - - - - A4:4 . . . . . . . . . . .")),
                    Band::bass(line(
                        "C3 . . . D3 . . . E3 . . . A2:1 . . . . . . . . . . .",
                    )),
                    Band::drums(line("k . . . k . . . k . s s c . . . . . . . . . . .")),
                ],
            ),
        ),
        (
            "over",
            jingle(
                32,
                vec![
                    Band::lead(line("E5 . . D5 . . C5 . . B4 . . A4:2 . . . . .")),
                    Band::bass(line("A2 . . G2 . . F2 . . E2 . . A2:1 . . . . .")),
                ],
            ),
        ),
        (
            "best",
            jingle(
                18,
                vec![
                    Band::lead(line("C5:1 E5:1 G5:1 C6:1 E6:1 G6:2 . . . . . .")),
                    Band::bass(line("C3 . . G3 . . C4:1 . . . . .")),
                ],
            ),
        ),
    ]
}

fn sheet() -> CueSongs {
    cue_sheet(title(), stage(), 20, jingles())
}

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
    let hits = line("k s h o c . -");
    for (i, (_, note, _)) in Band::KIT.iter().enumerate() {
        assert_eq!(hits[i], parse(&format!("{note}:{i}"))[0]);
    }
    assert_eq!(&hits[5..], [Row::Hold, Row::Off]);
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
