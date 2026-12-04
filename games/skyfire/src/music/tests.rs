use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::*;
use crate::game::{
    MUSIC_NAMES, STAGE_TEMPOS, TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_FINAL, TEMPO_LAP_MIN,
    TEMPO_OVERDRIVE, TEMPO_TITLE,
};
use sfx::{band_rms, db, loudness_range, peak, rms};

fn rate() -> f32 {
    sfx::SAMPLE_RATE as f32
}

// Today's (round three) stage, measured before v2 replaced it, as the
// baselines the plan compares against: notes struck per second at level
// 3 (hot core and harmony), and the phone band (`band_rms(_, 300)`) at
// level 1.
const BASELINE_STAGE3_NOTES_PER_SECOND: f32 = 21.21;
const BASELINE_STAGE1_PHONE: f32 = 0.0396;

/// One tempo step of a loop, rendered once for all the tests.
struct Variant {
    family: &'static str,
    step: u8,
    song: Song,
    samples: Vec<f32>,
}

impl Variant {
    fn name(&self) -> String {
        format!("{}@{}", self.family, self.step)
    }

    fn bar(&self) -> usize {
        self.song.bar()
    }

    fn bar_samples(&self, bar: usize) -> &[f32] {
        let bar = bar % LOOP_BARS;
        &self.samples[bar * self.bar()..(bar + 1) * self.bar()]
    }

    fn seconds(&self) -> f32 {
        self.samples.len() as f32 / rate()
    }
}

/// Every loop's variants: the stage, stage B and the boss by step, and
/// the title (step 0).
fn variants() -> &'static [Variant] {
    static ALL: OnceLock<Vec<Variant>> = OnceLock::new();
    ALL.get_or_init(|| {
        let families = [
            ("stage", stage_tempos()),
            ("stage2", stage_b_tempos()),
            ("boss", boss_tempos()),
            ("title", vec![(0, title())]),
        ];
        families
            .into_iter()
            .flat_map(|(family, songs)| {
                songs.into_iter().map(move |(step, song)| Variant {
                    family,
                    step,
                    samples: sfx::music::render(&song),
                    song,
                })
            })
            .collect()
    })
}

fn family(name: &str) -> Vec<&'static Variant> {
    variants().iter().filter(|v| v.family == name).collect()
}

/// The stage's two families, by step.
fn stages() -> [Vec<&'static Variant>; 2] {
    [family("stage"), family("stage2")]
}

fn is_noise(voice: &Voice, instrument: u8) -> bool {
    voice.instruments[usize::from(instrument)].wave == Wave::Noise
}

/// Notes struck per second: every note on of every voice, over the
/// loop's length.
fn notes_per_second(v: &Variant) -> f32 {
    let notes = v
        .song
        .voices
        .iter()
        .flat_map(|voice| &voice.rows)
        .filter(|row| matches!(row, Row::On { .. }))
        .count();
    notes as f32 / v.seconds()
}

/// The pitch classes struck (C is 0), noise left out.
fn pitch_classes(song: &Song) -> BTreeSet<u8> {
    song.voices
        .iter()
        .flat_map(|voice| {
            voice.rows.iter().filter_map(move |row| match *row {
                Row::On { note, instrument } if !is_noise(voice, instrument) => Some(note % 12),
                _ => None,
            })
        })
        .collect()
}

/// Whether `voice` sounds at each row (a note on or held, not after an
/// off).
fn sounding(voice: &Voice, rows: usize) -> Vec<bool> {
    let mut on = false;
    (0..rows)
        .map(|row| {
            match voice.rows.get(row) {
                Some(Row::On { .. }) => on = true,
                Some(Row::Off) => on = false,
                _ => {}
            }
            on
        })
        .collect()
}

/// The most voices sounding in any row.
fn most_at_once(song: &Song) -> usize {
    let each: Vec<Vec<bool>> = song.voices.iter().map(|v| sounding(v, song.rows)).collect();
    (0..song.rows)
        .map(|row| each.iter().filter(|v| v[row]).count())
        .max()
        .unwrap_or(0)
}

/// The MIDI note each note on of `voice` settles on (a slide with a
/// floor ends there).
fn settled_notes(voice: &Voice) -> Vec<(usize, u8)> {
    voice
        .rows
        .iter()
        .enumerate()
        .filter_map(|(row, cell)| match *cell {
            Row::On { note, instrument } => {
                let floor = voice.instruments[usize::from(instrument)]
                    .slide_floor
                    .unwrap_or(0);
                Some((row, (i16::from(note) + i16::from(floor)) as u8))
            }
            _ => None,
        })
        .collect()
}

/// Energy below 120 Hz against the whole, in dB (0 is all of it).
fn sub_share(samples: &[f32]) -> f32 {
    let all = rms(samples);
    let deep = (all * all - band_rms(samples, 120.0).powi(2))
        .max(0.0)
        .sqrt();
    db(deep / all)
}

/// The phone band against the whole, in dB.
fn phone_share(samples: &[f32]) -> f32 {
    db(band_rms(samples, 300.0) / rms(samples))
}

/// The cap on notes per second for a variant (the plan's "minimal").
fn notes_cap(v: &Variant) -> f32 {
    match (v.family, v.step) {
        ("title", _) => 1.5,
        ("boss", 5) => 20.0,
        ("boss", _) => 16.0,
        (_, step) => [2.0, 4.5, 9.0, 15.0, 17.0][usize::from(step)],
    }
}

#[test]
fn every_song_and_jingle_the_game_asks_for_exists() {
    let tracks = tracks();
    for name in MUSIC_NAMES {
        assert!(tracks.iter().any(|t| t.name == name), "no track {name:?}");
    }
    let loops: Vec<&str> = tracks
        .iter()
        .filter(|t| t.looping)
        .map(|t| t.name)
        .collect();
    assert_eq!(loops, ["title", "stage", "stage2", "boss"]);
    let effects = crate::sounds::sounds();
    for name in DUCK_UNDER {
        assert!(
            effects.iter().any(|(n, _)| *n == name),
            "no effect {name:?}"
        );
    }
}

#[test]
fn the_families_cover_every_step_the_cues_ask_for() {
    // The steps the cues can ask for each loop (`game::cues`): the stage
    // from the sky's moods to the overdrive, stage B from lap 2's floor
    // (it plays from lap 2), the boss from its fight to its final, the
    // title at its one label; each at its frames per beat.
    let steps = |name| family(name).iter().map(|v| v.step).collect::<Vec<_>>();
    let stage: Vec<u8> = STAGE_TEMPOS
        .into_iter()
        .chain(TEMPO_LAP_MIN)
        .chain([TEMPO_OVERDRIVE])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let stage_b: Vec<u8> = stage
        .iter()
        .copied()
        .filter(|&s| s >= TEMPO_LAP_MIN[1])
        .collect();
    assert_eq!(steps("stage"), stage);
    assert_eq!(steps("stage2"), stage_b);
    assert_eq!(steps("boss"), [TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_FINAL]);
    assert_eq!(steps("title"), [TEMPO_TITLE]);
    for v in variants() {
        let frames = if v.family == "title" {
            TITLE_FRAMES
        } else {
            TEMPO_FRAMES[usize::from(v.step)]
        };
        assert_eq!(v.song.frames_per_beat(), frames, "{}", v.name());
        assert_eq!(v.bar(), 1470 * frames as usize, "{}", v.name());
        assert_eq!(v.samples.len(), LOOP_BARS * v.bar(), "{}", v.name());
        assert_eq!(v.song.rows, LOOP_BARS * BAR, "{}", v.name());
    }
    assert_eq!(
        TEMPO_FRAMES.map(|f| (3600.0 / f as f32 * 10.0).round() / 10.0),
        [100.0, 112.5, 128.6, 150.0, 163.6, 180.0]
    );
}

#[test]
fn every_track_plays_its_family() {
    // Each loop's track holds its family's variants: the same labels,
    // bars and samples, one stem each.
    let tracks = tracks();
    for name in ["stage", "stage2", "boss", "title"] {
        let track = tracks.iter().find(|t| t.name == name).unwrap();
        let family = family(name);
        let labels: Vec<u8> = track.variants.iter().map(|v| v.tempo).collect();
        let steps: Vec<u8> = family.iter().map(|v| v.step).collect();
        assert_eq!(labels, steps, "{name}");
        for (variant, v) in track.variants.iter().zip(&family) {
            assert_eq!(variant.bar, v.bar(), "{}", v.name());
            // (Not `assert_eq!`: a failure would print every sample.)
            let one_stem = std::slice::from_ref(&v.samples);
            assert!(variant.stems == one_stem, "{} samples", v.name());
        }
    }
}

#[test]
fn every_tempo_the_cues_ask_for_is_a_variant_of_its_track() {
    // Every song and step the cues can send (every lap, sector and
    // danger; the boss's three steps; the title) is a label of that
    // song's track, so `Music::set_tempo` plays it, not a neighbour.
    use crate::game::{SONG_BOSS, SONG_TITLE, stage_song, stage_tempo};
    let tracks = tracks();
    let has = |song: &str, tempo: u8| {
        let track = tracks.iter().find(|t| t.name == song).unwrap();
        assert!(
            track.variants.iter().any(|v| v.tempo == tempo),
            "{song} has no tempo {tempo}"
        );
    };
    for lap in 1..=5 {
        for stage in 1..=8 {
            for danger in 0..=skyfire_core::DANGER_MAX {
                has(stage_song(lap, stage), stage_tempo(danger, lap));
            }
        }
    }
    for tempo in [TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_FINAL] {
        has(SONG_BOSS, tempo);
    }
    has(SONG_TITLE, TEMPO_TITLE);
}

#[test]
fn the_loops_are_minimal() {
    for v in variants() {
        let name = v.name();
        let voices = most_at_once(&v.song);
        let classes = pitch_classes(&v.song).len();
        let calm = v.family == "title" || (v.family == "stage" && v.step == 0);
        let voice_cap = match (v.family, v.step) {
            ("stage", 0) => 2,
            ("title", _) => 3,
            _ => 4,
        };
        assert!(v.song.voices.len() <= 4, "{name}");
        assert!(voices <= voice_cap, "{name}: {voices} voices at once");
        let class_cap = if calm { 3 } else { 5 };
        assert!(classes <= class_cap, "{name}: {classes} pitch classes");
        let notes = notes_per_second(v);
        assert!(notes <= notes_cap(v), "{name}: {notes:.2} notes a second");
    }
    for family in stages() {
        for pair in family.windows(2) {
            let (low, high) = (notes_per_second(pair[0]), notes_per_second(pair[1]));
            assert!(high > low, "{}: {high:.2} after {low:.2}", pair[1].name());
        }
    }
    // The run is at most three quarters as busy as round three's stage at
    // its top level.
    let run = family("stage")[3];
    let cap = 0.75 * BASELINE_STAGE3_NOTES_PER_SECOND;
    assert!(notes_per_second(run) <= cap, "{:.2}", notes_per_second(run));
}

#[test]
fn the_suspense_devices_are_in_the_data() {
    // (family, root, flat second, tritone) as pitch classes.
    let keys = [
        ("stage", 4, 5, 10),
        ("stage2", 6, 7, 0),
        ("boss", 10, 11, 4),
        ("title", 4, 5, 10),
    ];
    for v in variants() {
        let name = v.name();
        let &(_, root, second, tritone) = keys.iter().find(|k| k.0 == v.family).unwrap();
        // A pedal: the lowest voice strikes the root (or a kick that
        // settles on it) in every bar.
        let floor = settled_notes(&v.song.voices[0]);
        for bar in 0..LOOP_BARS {
            let rows = bar * BAR..(bar + 1) * BAR;
            assert!(
                floor
                    .iter()
                    .any(|(row, note)| rows.contains(row) && note % 12 == root),
                "{name}: no root in bar {}",
                bar + 1
            );
        }
        let classes = pitch_classes(&v.song);
        assert!(classes.contains(&second), "{name}: no flat second");
        let marked = !(v.family == "stage" && v.step == 2) && v.family != "title";
        if marked {
            assert!(classes.contains(&tritone), "{name}: no tritone");
        }
    }
}

#[test]
fn the_bass_is_deep() {
    for v in variants() {
        let share = sub_share(&v.samples);
        assert!(share >= -3.0, "{}: {share:.1} dB under 120 Hz", v.name());
        let lowest = settled_notes(&v.song.voices[0])
            .iter()
            .map(|&(_, n)| n)
            .min()
            .unwrap();
        // E1, F sharp 1, B flat 1.
        let deepest = match v.family {
            "stage2" => 30,
            "boss" => 34,
            _ => 28,
        };
        assert_eq!(lowest, deepest, "{}", v.name());
    }
}

#[test]
fn the_bass_reaches_a_phone_speaker() {
    for v in variants() {
        let share = phone_share(&v.samples);
        assert!(share >= -15.0, "{}: phone band {share:.1} dB", v.name());
    }
    for family in stages() {
        for pair in family.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            let up = db(band_rms(&high.samples, 300.0) / band_rms(&low.samples, 300.0));
            assert!(up >= 0.5, "{}: phone band {up:+.2} dB", high.name());
        }
    }
    let stage = family("stage");
    let top = band_rms(&stage[4].samples, 300.0);
    assert!(top >= BASELINE_STAGE1_PHONE, "top step {top:.4}");
    let calm = db(band_rms(&stage[0].samples, 300.0));
    assert!(calm >= -40.0, "step 0 phone band {calm:.1} dBFS");
}

/// `song` with only its sub and presence voices, played as they are or
/// on round three's triangle.
fn bass_alone(song: &Song, triangle: bool) -> Vec<f32> {
    let mut song = song.clone();
    song.voices
        .retain(|v| v.instruments.iter().all(|i| i.wave != Wave::Noise) && v.instruments != [TOLL]);
    song.voices
        .retain(|v| v.instruments != [STAB] && v.instruments != [PING]);
    if triangle {
        for voice in &mut song.voices {
            for instrument in &mut voice.instruments {
                *instrument = Instrument {
                    wave: Wave::Triangle,
                    soft: 0.0,
                    ..*instrument
                };
            }
        }
    }
    sfx::music::render(&song)
}

#[test]
fn the_soft_square_and_presence_beat_a_triangle_bass_on_a_phone() {
    for v in variants().iter().filter(|v| v.family != "title") {
        let ours = band_rms(&bass_alone(&v.song, false), 300.0);
        let triangle = band_rms(&bass_alone(&v.song, true), 300.0);
        let more = db(ours / triangle);
        assert!(more >= 12.0, "{}: {more:.1} dB over a triangle", v.name());
    }
}

#[test]
fn the_loudness_steps_up_evenly() {
    for family in stages() {
        for pair in family.windows(2) {
            let up = db(rms(&pair[1].samples) / rms(&pair[0].samples));
            assert!((0.5..=2.5).contains(&up), "{}: {up:+.2} dB", pair[1].name());
        }
        let (first, last) = (family[0], family[family.len() - 1]);
        let climb = db(rms(&last.samples) / rms(&first.samples));
        assert!(climb <= 6.0, "{}: {climb:+.2} dB in all", first.family);
    }
    assert!(rms(&family("stage")[0].samples) >= 0.05);
    for v in variants() {
        let range = loudness_range(&v.samples);
        assert!(range <= 12.0, "{}: range {range:.1} dB", v.name());
    }
    // Around a switch, the bar before (old step) and the bar after (new
    // step) differ by at most 2.5 dB, up or down, at every bar line.
    for family in [family("stage"), family("stage2"), family("boss")] {
        for pair in family.windows(2) {
            for (from, to) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                for bar in 0..LOOP_BARS {
                    let before = rms(from.bar_samples(bar + LOOP_BARS - 1));
                    let after = rms(to.bar_samples(bar));
                    let jump = db(after / before);
                    assert!(
                        jump.abs() <= 2.5,
                        "{} -> {} at bar {}: {jump:+.2} dB",
                        from.name(),
                        to.name(),
                        bar + 1
                    );
                }
            }
        }
    }
}

#[test]
fn every_variant_stays_under_its_peak() {
    for v in variants() {
        let level = peak(&v.samples);
        assert!(level <= PEAK, "{}: {level}", v.name());
        assert!(level > 0.1, "{}: too quiet, {level}", v.name());
        let gains: f32 = v.song.voices.iter().map(|voice| voice.gain).sum();
        assert!(gains <= PEAK + 1e-6, "{}: gains {gains}", v.name());
    }
}

#[test]
fn every_bar_line_is_a_clean_switch_point() {
    for v in variants() {
        // In the data: row 0 of every bar strikes or rests in every voice,
        // so every note ends with its fade at the bar line.
        for (i, voice) in v.song.voices.iter().enumerate() {
            for bar in 0..LOOP_BARS {
                assert_ne!(
                    voice.rows[bar * BAR],
                    Row::Hold,
                    "{} voice {i} holds over bar {}",
                    v.name(),
                    bar + 1
                );
            }
        }
        // In the samples: silence at every bar line, and at the seam.
        for bar in 0..LOOP_BARS {
            let at = v.samples[bar * v.bar()];
            assert!(at.abs() < 1e-3, "{} bar {}: {at}", v.name(), bar + 1);
        }
        let last = v.samples[v.samples.len() - 1];
        assert!(last.abs() < 1e-3, "{} ends on {last}", v.name());
    }
}

/// `family` played as the engine switches it: `(bars, step)` after
/// another, the bar count running on across switches (a switch at bar
/// line `b` enters bar `b` of the new step).
fn montage(family: &[&Variant], steps: &[(usize, u8)]) -> Vec<f32> {
    let mut out = Vec::new();
    let mut bar = 0;
    for &(bars, step) in steps {
        let v = family.iter().find(|v| v.step == step).expect("a step");
        for _ in 0..bars {
            out.extend_from_slice(v.bar_samples(bar));
            bar += 1;
        }
    }
    out
}

/// The largest step between two samples.
fn largest_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn switching_steps_on_bar_lines_adds_no_step() {
    for name in ["stage", "stage2", "boss"] {
        let family = family(name);
        let inside = family
            .iter()
            .map(|v| largest_step(&v.samples))
            .fold(0.0, f32::max);
        // Up through every step two bars at a time, then down again.
        let mut steps: Vec<(usize, u8)> = family.iter().map(|v| (2, v.step)).collect();
        steps.extend(family.iter().rev().map(|v| (1, v.step)));
        let climb = montage(&family, &steps);
        assert!(largest_step(&climb) <= inside, "{name}");
    }
}

#[test]
fn every_loop_seam_is_continuous() {
    for v in variants() {
        let (first, last) = (v.samples[0], v.samples[v.samples.len() - 1]);
        assert!(first.abs() < 1e-4 && last.abs() < 1e-4, "{}", v.name());
        assert!((first - last).abs() <= largest_step(&v.samples));
        // Something sounds in the last beat: no trailing silence.
        let beat = v.bar() / 4;
        let tail = &v.samples[v.samples.len() - beat..];
        assert!(peak(tail) > 0.05, "{} ends silent", v.name());
    }
}

#[test]
fn stage_b_is_not_stage_a() {
    // New material, not stage A moved up a whole step: fewer than half of
    // B's bass and tension notes land where A has the same note (or A's
    // note moved by the key change) at the same row.
    for step in [2, 3, 4] {
        let (a, b) = (stage(step), stage_b(step));
        for voice in [0, 2] {
            let (va, vb) = (&a.voices[voice].rows, &b.voices[voice].rows);
            let struck = vb.iter().filter(|r| matches!(r, Row::On { .. })).count();
            for shift in [0, 2] {
                let same = va
                    .iter()
                    .zip(vb)
                    .filter(|(x, y)| match (x, y) {
                        (Row::On { note: m, .. }, Row::On { note: n, .. }) => m + shift == *n,
                        _ => false,
                    })
                    .count();
                assert!(
                    2 * same < struck,
                    "step {step} voice {voice}: {same} of {struck}"
                );
            }
        }
    }
}

#[test]
fn the_tension_sits_under_the_shot() {
    // The `shot` tick sweeps 1 800 to 900 Hz; the tension, pings and
    // stabs stay under 600 Hz almost always (stage B's top F sharp at
    // most once a bar).
    for v in variants() {
        let upper = v.song.voices[1..]
            .iter()
            .filter(|voice| voice.instruments.iter().all(|i| i.wave != Wave::Noise));
        for voice in upper {
            let notes = settled_notes(voice);
            let high = notes
                .iter()
                .filter(|&&(_, n)| sfx::music::midi_hz(f32::from(n)) > 600.0)
                .count();
            assert!(high <= LOOP_BARS, "{}: {high} notes over 600 Hz", v.name());
            assert!(
                notes
                    .iter()
                    .all(|&(_, n)| sfx::music::midi_hz(f32::from(n)) < 800.0),
                "{}",
                v.name()
            );
        }
    }
}

#[test]
fn the_music_fits_in_memory() {
    // f32 samples of every variant and jingle: planned 4 082 190 (15.6
    // MiB), held to 4 500 000 so growth is a decision (and far under the
    // 24 MiB budget).
    let loops: usize = variants().iter().map(|v| v.samples.len()).sum();
    let jingles: usize = [clear(), over(), best(), victory()]
        .iter()
        .map(Song::len)
        .sum();
    assert_eq!(loops + jingles, 4_082_190);
    assert!(loops + jingles <= 4_500_000);
    assert!((loops + jingles) * std::mem::size_of::<f32>() <= 24 << 20);
}

#[test]
fn jingles_end_in_silence() {
    for track in tracks().into_iter().filter(|t| !t.looping) {
        let all = &track.variants[0].stems[0];
        let seconds = all.len() as f32 / rate();
        let tail = (0.05 * rate()) as usize;
        assert!(
            all[all.len() - tail..].iter().all(|s| s.abs() < 1e-4),
            "{} rings to its end",
            track.name
        );
        assert!((1.0..=3.0).contains(&seconds), "{} {seconds} s", track.name);
        assert!(peak(all) <= PEAK, "{}", track.name);
    }
}

/// FNV-1a over the bits of every sample of every stem: two renders with
/// the same checksum are bit-identical.
fn checksum(stems: &[Vec<f32>]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for sample in stems.iter().flatten() {
        for byte in sample.to_bits().to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }
    hash
}

#[test]
fn the_jingles_are_round_threes_bit_for_bit() {
    // Checksums pinned before v2: the jingles are kept as they were.
    let pinned = [
        (clear(), 0x2498_F85E_D5F3_C667u64),
        (over(), 0x11A3_7938_6E37_A276),
        (best(), 0x9A4D_8E82_36FC_A100),
        (victory(), 0x75BB_F605_F19C_D68B),
    ];
    for (song, expected) in pinned {
        assert_eq!(checksum(&sfx::music::render_stems(&song)), expected);
    }
}

#[test]
fn the_music_renders_the_same_every_time_and_finite() {
    let (a, b) = (tracks(), tracks());
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x == y, "{} renders differently", x.name);
        for stem in x.variants.iter().flat_map(|v| &v.stems) {
            assert!(stem.iter().all(|s| s.is_finite()), "{}", x.name);
        }
    }
    for v in variants() {
        assert!(v.samples.iter().all(|s| s.is_finite()), "{}", v.name());
    }
}

#[test]
fn the_over_jingle_fits_before_the_title_comes_back() {
    let over = tracks().into_iter().find(|t| t.name == "over").unwrap();
    let seconds = over.variants[0].stems[0].len() as f32 / rate();
    let cue = crate::game::OVER_JINGLE_STEPS as f32 / 60.0;
    assert!(
        seconds <= cue && seconds >= cue - 1.0,
        "{seconds} s for {cue} s"
    );
}

/// Prints every variant: BPM, length, RMS (and dB against stage step 0),
/// peak, notes a second, pitch classes, the share under 120 Hz, the
/// phone band (dBFS and against the RMS), the loudness range, with round
/// three's stage as the baseline: `cargo test -p skyfire --release
/// print_the_mix -- --ignored --nocapture`.
#[test]
#[ignore = "prints the mix table"]
fn print_the_mix() {
    let reference = rms(&family("stage")[0].samples);
    println!(
        "| Variant | BPM | Seconds | RMS | dB vs stage 0 | Peak | Notes/s | Classes | Under 120 Hz dB | Phone dBFS | Phone vs RMS dB | Range dB |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    for v in variants() {
        println!(
            "| `{}` | {:.1} | {:.1} | {:.3} | {:+.1} | {:.3} | {:.2} | {} | {:.1} | {:.1} | {:.1} | {:.1} |",
            v.name(),
            v.song.bpm(),
            v.seconds(),
            rms(&v.samples),
            db(rms(&v.samples) / reference),
            peak(&v.samples),
            notes_per_second(v),
            pitch_classes(&v.song).len(),
            sub_share(&v.samples),
            db(band_rms(&v.samples, 300.0)),
            phone_share(&v.samples),
            loudness_range(&v.samples),
        );
    }
    println!(
        "| round three `stage` level 3, notes/s | | | | | | {BASELINE_STAGE3_NOTES_PER_SECOND:.2} | | | | | |"
    );
    println!(
        "| round three `stage` level 1, phone | | | | | | | | | {:.1} | | |",
        db(BASELINE_STAGE1_PHONE)
    );
}

/// Renders every cue to WAV in `SKYFIRE_MUSIC_WAVS` (a folder): every
/// variant alone and twice (the seam), montages that switch steps on bar
/// lines as the engine does, the title and the jingles, and prints the
/// render time: `SKYFIRE_MUSIC_WAVS=/some/dir cargo test -p skyfire
/// --release write_the_music -- --ignored --nocapture`.
#[test]
#[ignore = "writes WAV files to listen to"]
fn write_the_music() {
    let started = std::time::Instant::now();
    let songs: Vec<Song> = stage_tempos()
        .into_iter()
        .chain(stage_b_tempos())
        .chain(boss_tempos())
        .map(|(_, song)| song)
        .chain([title(), clear(), over(), best(), victory()])
        .collect();
    let rendered: Vec<Vec<f32>> = songs.iter().map(sfx::music::render).collect();
    let elapsed = started.elapsed();
    let samples: usize = rendered.iter().map(Vec::len).sum();
    println!(
        "rendered {} songs, {samples} samples ({:.1} MB of f32) in {:.1} ms",
        rendered.len(),
        (samples * 4) as f32 / 1e6,
        elapsed.as_secs_f64() * 1000.0
    );
    let Ok(dir) = std::env::var("SKYFIRE_MUSIC_WAVS") else {
        return;
    };
    let write = |name: String, samples: &[f32]| {
        let path = std::path::Path::new(&dir).join(format!("{name}.wav"));
        std::fs::write(&path, sfx::wav_bytes(samples)).expect("write a WAV");
        println!(
            "{} {:.2} s peak {:.3}",
            path.display(),
            samples.len() as f32 / rate(),
            peak(samples)
        );
    };
    for v in variants() {
        let name = if v.family == "title" {
            "title".to_owned()
        } else {
            format!("{}-step{}", v.family, v.step)
        };
        write(name.clone(), &v.samples);
        write(format!("{name}-twice"), &v.samples.repeat(2));
    }
    let stage = family("stage");
    write(
        "stage-climb".into(),
        &montage(&stage, &[(2, 0), (2, 1), (2, 2), (2, 3), (2, 4)]),
    );
    write(
        "stage-loss".into(),
        &montage(&stage, &[(4, 2), (4, 1), (4, 2)]),
    );
    write(
        "stage2-climb".into(),
        &montage(&family("stage2"), &[(2, 2), (2, 3), (4, 4)]),
    );
    write(
        "boss-rage".into(),
        &montage(&family("boss"), &[(4, 3), (4, 4), (8, 5)]),
    );
    for (name, song) in [
        ("clear", clear()),
        ("over", over()),
        ("best", best()),
        ("victory", victory()),
    ] {
        write(name.into(), &sfx::music::render(&song));
    }
}
