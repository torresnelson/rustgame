use super::*;
use crate::{band_rms, db, loudness_range, peak, rms};

const PULSE: Instrument = Instrument::new(Wave::Square { duty: 0.5 });
const BASS: Instrument = Instrument::new(Wave::Triangle);
const HAT: Instrument = Instrument {
    envelope: &[1.0, 0.5, 0.2, 0.0],
    ..Instrument::new(Wave::Noise)
};

fn voice(instrument: Instrument, rows: &str, gain: f32, stem: usize) -> Voice {
    Voice {
        instruments: vec![instrument],
        rows: parse(rows),
        gain,
        stem,
    }
}

/// Two bars at `frames_per_row`: a lead and a bass in stem 0, hats in
/// stem 1, every row sounding something up to the end.
fn song(frames_per_row: u32) -> Song {
    let lead = "E5 . . . G5 . B5 . A5 . . . G5 . E5 . | D5 . . . E5 . . . G5 . . . F#5 . . .";
    let bass = "E3 . . . . . . . B2 . . . . . . . | D3 . . . . . . . A2 . . . . . . .";
    let hats = "C9 - C9 - C9 - C9 - C9 - C9 - C9 - C9 - | C9 - C9 - C9 - C9 - C9 - C9 - C9 - C9 -";
    Song {
        groove: vec![frames_per_row],
        rows_per_beat: 4,
        rows: 32,
        voices: vec![
            voice(PULSE, lead, 0.3, 0),
            voice(BASS, bass, 0.4, 0),
            voice(HAT, hats, 0.2, 1),
        ],
        seed: 0x2A2A,
    }
}

/// Sign changes in `samples`: two per cycle of a clean wave.
fn crossings(samples: &[f32]) -> usize {
    samples
        .windows(2)
        .filter(|w| (w[0] > 0.0) != (w[1] > 0.0) && w[0] != 0.0 && w[1] != 0.0)
        .count()
}

#[test]
fn a_song_lasts_exactly_its_rows() {
    // 6 frames: 2 205 samples a row (150 BPM).
    let six = song(6);
    assert_eq!(six.len(), 32 * 2205);
    assert_eq!(six.bar(), 16 * 2205);
    assert_eq!(render(&six).len(), 32 * 2205);
    // 8 frames: 2 940 samples a row (112.5 BPM).
    assert_eq!(render(&song(8)).len(), 32 * 2940);
    assert_eq!(song(8).bpm(), 112.5);
    // 5 frames: 1 837.5 samples a row; rows alternate 1 837 and 1 838
    // and every pair is exact, so a bar is a whole 29 400.
    let five = song(5);
    assert_eq!(five.bpm(), 180.0);
    assert_eq!(five.row_start(1), 1837);
    assert_eq!(five.row_start(2), 3675);
    assert_eq!(five.bar(), 29_400);
    assert_eq!(render(&five).len(), 58_800);
    let long = Song { rows: 128, ..five };
    assert_eq!(long.len(), 235_200, "128 rows at 5 frames");
}

#[test]
fn the_same_song_renders_the_same_samples() {
    assert_eq!(render_stems(&song(6)), render_stems(&song(6)));
    let other = Song {
        seed: 0x1234,
        ..song(6)
    };
    assert_ne!(render_stems(&other)[1], render_stems(&song(6))[1]);
}

#[test]
fn stems_sum_to_the_full_render_and_stay_in_headroom() {
    let s = song(6);
    let stems = render_stems(&s);
    assert_eq!(stems.len(), 2);
    assert!(stems.iter().all(|stem| stem.len() == s.len()));
    let mix = render(&s);
    for (i, &sample) in mix.iter().enumerate() {
        let sum: f32 = stems.iter().map(|stem| stem[i]).sum();
        assert!((sum - sample).abs() < 1e-6);
        assert!(sample.abs() <= 0.9 + 1e-5, "sample {i} is {sample}");
    }
    // Every voice at full scale reaches its gain, so the headroom test is
    // not empty.
    assert!(mix.iter().any(|s| s.abs() > 0.5));
}

#[test]
#[should_panic(expected = "the voice gains sum")]
fn gains_over_one_are_refused() {
    let mut s = song(6);
    s.voices[0].gain = 0.6;
    render_stems(&s);
}

#[test]
fn the_loop_seam_is_continuous() {
    for frames in [5, 6, 8] {
        let mix = render(&song(frames));
        let (first, last) = (mix[0], mix[mix.len() - 1]);
        assert!(first.abs() < 1e-6 && last.abs() < 1e-6, "{first} {last}");
        // The wrap (last -> first) steps no more than the song does
        // inside a held note's fade: at most one fade step of each voice.
        let wrap = (first - last).abs();
        assert!(wrap < 0.05, "{frames} frames: wrap {wrap}");
        // And both ends rise from zero no faster than the 2 ms fade: no
        // jump either side of the seam.
        let fade = FADE_SECONDS * SAMPLE_RATE as f32;
        for i in 0..44 {
            let bound = 0.9 * i as f32 / fade + 1e-6;
            assert!(mix[i].abs() <= bound, "start {i}: {}", mix[i]);
            let end = mix[mix.len() - 1 - i];
            assert!(end.abs() <= bound, "end {i}: {end}");
        }
    }
}

#[test]
fn a_held_note_has_no_dip_across_rows() {
    // One square note held for 8 rows: every sample between the fades
    // is at full volume, across all seven row boundaries.
    let s = Song {
        groove: vec![5],
        rows_per_beat: 4,
        rows: 8,
        voices: vec![voice(PULSE, "A4 . . . . . . .", 0.5, 0)],
        seed: 1,
    };
    let mix = render(&s);
    let fade = 45;
    let inner = &mix[fade..mix.len() - fade];
    assert!(
        inner.iter().all(|s| (s.abs() - 0.5).abs() < 1e-5),
        "min {}",
        inner.iter().fold(1.0f32, |m, s| m.min(s.abs()))
    );
    // Restarting the note every row instead does dip, which is what the
    // grid avoids for held notes.
    let restruck = Song {
        voices: vec![voice(PULSE, "A4 A4 A4 A4 A4 A4 A4 A4", 0.5, 0)],
        ..s
    };
    let mix = render(&restruck);
    assert!(mix[fade..mix.len() - fade].iter().any(|s| s.abs() < 0.1));
}

#[test]
fn a_held_note_has_its_pitch() {
    // A4 (440 Hz) for 16 rows at 6 frames: 1.6 s, 704 cycles.
    let s = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: 16,
        voices: vec![voice(BASS, "A4 . . . . . . . . . . . . . . .", 0.5, 0)],
        seed: 1,
    };
    let mix = render(&s);
    let seconds = mix.len() as f32 / SAMPLE_RATE as f32;
    let hz = crossings(&mix) as f32 / 2.0 / seconds;
    assert!((hz - 440.0).abs() < 4.4, "{hz} Hz");
    assert!((midi_hz(60.0) - 261.63).abs() < 0.01, "middle C");
}

#[test]
fn an_arpeggio_moves_once_per_frame() {
    // A4 with an octave arpeggio: even frames at 440 Hz, odd at 880.
    const OCTAVES: Instrument = Instrument {
        arpeggio: &[0, 12],
        ..Instrument::new(Wave::Square { duty: 0.5 })
    };
    let s = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: 4,
        voices: vec![voice(OCTAVES, "A4 . . .", 0.5, 0)],
        seed: 1,
    };
    let mix = render(&s);
    let frame = |f: u64| &mix[frame_start(f)..frame_start(f + 1)];
    for f in 2..20 {
        let count = crossings(frame(f)) as f32;
        // 367.5 samples a frame: 7.3 cycles at 440 Hz, 14.7 at 880.
        let expected = if f % 2 == 0 { 14.7 } else { 29.3 };
        assert!((count - expected).abs() <= 2.0, "frame {f}: {count}");
    }
}

#[test]
fn vibrato_waits_then_wobbles_and_a_slide_falls() {
    const WOBBLE: Instrument = Instrument {
        vibrato: Vibrato {
            delay: 10,
            depth: 0.5,
            period: 8,
        },
        ..Instrument::new(Wave::Triangle)
    };
    assert_eq!(WOBBLE.offset(5), 0.0);
    assert!(WOBBLE.offset(12).abs() > 0.4);
    const KICK: Instrument = Instrument {
        slide: -2.0,
        ..Instrument::new(Wave::Triangle)
    };
    assert_eq!(KICK.offset(3), -6.0);
}

#[test]
fn a_jingle_ends_in_silence_and_a_loop_does_not() {
    let jingle = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: 16,
        voices: vec![voice(PULSE, "E5 G5 B5 E6 . . . . - . . . . . . .", 0.4, 0)],
        seed: 1,
    };
    let mix = render(&jingle);
    let quiet = jingle.row_start(8);
    assert!(mix[quiet..].iter().all(|&s| s == 0.0));
    assert!(mix[..quiet].iter().any(|s| s.abs() > 0.3));
    // A loop sounds to its last row.
    let looped = render(&song(6));
    let last_row = &looped[song(6).row_start(31)..];
    assert!(last_row.iter().any(|s| s.abs() > 0.1));
}

#[test]
fn noise_drums_are_short_and_balanced() {
    let stems = render_stems(&song(6));
    let hats = &stems[1];
    let row = song(6).row_start(1);
    // The hat's envelope reaches zero after 4 frames; the off row is silent.
    assert!(hats[row..2 * row].iter().all(|&s| s == 0.0));
    let mean = hats.iter().sum::<f32>() / hats.len() as f32;
    assert!(mean.abs() < 0.01, "mean {mean}");
}

#[test]
fn rows_parse_from_text() {
    assert_eq!(
        parse("C4 . - | F#3:1 Bb5 C-1 G9"),
        [
            Row::On {
                note: 60,
                instrument: 0
            },
            Row::Hold,
            Row::Off,
            Row::On {
                note: 54,
                instrument: 1
            },
            Row::On {
                note: 82,
                instrument: 0
            },
            Row::On {
                note: 0,
                instrument: 0
            },
            Row::On {
                note: 127,
                instrument: 0
            },
        ]
    );
}

#[test]
#[should_panic(expected = "not a row")]
fn a_bad_token_is_refused() {
    parse("C4 H2");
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

/// Every per-frame effect at once over [`song`]'s hats: an enveloped
/// arpeggio and a vibrato on the lead, a falling kick on the bass.
fn effects_song(frames_per_row: u32) -> Song {
    const ARP: Instrument = Instrument {
        arpeggio: &[0, 3, 7],
        envelope: &[0.9, 0.7, 0.5, 0.4],
        ..Instrument::new(Wave::Square { duty: 0.25 })
    };
    const WOBBLE: Instrument = Instrument {
        vibrato: Vibrato {
            delay: 4,
            depth: 0.3,
            period: 6,
        },
        ..Instrument::new(Wave::Square { duty: 0.125 })
    };
    const KICK: Instrument = Instrument {
        slide: -2.0,
        envelope: &[1.0, 1.0, 0.8, 0.5, 0.2, 0.0],
        ..Instrument::new(Wave::Triangle)
    };
    let mut s = song(frames_per_row);
    s.voices[0].instruments = vec![ARP, WOBBLE];
    s.voices[0].rows = parse(
        "E5 . . . G5:1 . B5 . A5 . . . G5:1 . E5 . | D5 . . . E5:1 . . . G5 . . . F#5:1 . . .",
    );
    s.voices[1].instruments = vec![BASS, KICK];
    s.voices[1].rows =
        parse("E3:1 . . . E3 . . - E3:1 . . . B2 . . . | E3:1 . . . D3 . . - E3:1 . . . A2 . . .");
    s
}

#[test]
fn a_uniform_groove_renders_what_one_row_length_did() {
    // Checksums taken before the groove replaced `frames_per_row` (one
    // integer per song): the same songs give the same bits, plain and
    // with every per-frame effect, at 5, 6 and 8 frames a row; a groove
    // spelled out per row ([6, 6, 6, 6]) is the same as [6], and so is
    // `at_tempo` at the same frames a beat.
    let pinned = [
        (5, 0x7B9C_B6F0_13D4_54F6u64, 0x7FFF_3944_91D8_90B2u64),
        (6, 0x9C3F_1AB8_334C_81C7, 0x66D2_17F8_171C_DB85),
        (8, 0x012F_C26C_64EF_92B0, 0x3D4A_1749_7474_5A13),
    ];
    for (frames, plain, effects) in pinned {
        assert_eq!(checksum(&render_stems(&song(frames))), plain, "{frames}");
        let fx = effects_song(frames);
        assert_eq!(checksum(&render_stems(&fx)), effects, "{frames}");
        let spelled = Song {
            groove: vec![frames; 4],
            ..fx
        };
        assert_eq!(checksum(&render_stems(&spelled)), effects, "{frames}");
        let again = song(frames).at_tempo(4 * frames);
        assert_eq!(checksum(&render_stems(&again)), plain, "{frames}");
    }
}

#[test]
fn row_starts_follow_the_groove_at_every_tempo() {
    for frames_per_beat in 20..=48 {
        let s = song(6).at_tempo(frames_per_beat);
        assert_eq!(s.groove.len(), 4, "{frames_per_beat}");
        assert_eq!(s.groove.iter().sum::<u32>(), frames_per_beat);
        // Row i lasts floor((i + 1) f / 4) - floor(i f / 4) frames.
        for (i, &frames) in s.groove.iter().enumerate() {
            let i = i as u32;
            let expected = (i + 1) * frames_per_beat / 4 - i * frames_per_beat / 4;
            assert_eq!(frames, expected, "{frames_per_beat} row {i}");
        }
        assert_eq!(s.frames_per_beat(), frames_per_beat);
        assert!((s.bpm() - 3600.0 / frames_per_beat as f32).abs() < 1e-3);
        // A bar is exactly 1 470 samples per frame a beat, and every bar
        // line falls on a whole multiple of it.
        assert_eq!(s.bar(), 1470 * frames_per_beat as usize);
        for bar in 0..=2 {
            assert_eq!(s.row_start(16 * bar), bar * s.bar(), "{frames_per_beat}");
        }
        // Row starts follow the frames of the groove, row by row.
        let mut frame = 0u64;
        for row in 0..32 {
            assert_eq!(s.row_start(row), (frame * 22_050 / 60) as usize);
            frame += u64::from(s.groove[row % 4]);
        }
        assert_eq!(s.len(), 2 * s.bar());
        assert_eq!(render(&s).len(), s.len());
    }
    // 163.6 BPM is 5 and 6 frames in turn.
    assert_eq!(song(6).at_tempo(22).groove, [5, 6, 5, 6]);
}

#[test]
fn at_tempo_keeps_the_notes_and_the_first_frames() {
    let fast = effects_song(6).at_tempo(22);
    let slow = effects_song(6).at_tempo(36);
    assert_eq!(fast.voices, slow.voices);
    assert_eq!(
        (fast.rows, fast.rows_per_beat, fast.seed),
        (slow.rows, slow.rows_per_beat, slow.seed)
    );
    // Envelopes, arpeggios and slides count frames from the note on, so
    // the first frames sound the same at both tempos (up to the first row
    // line of the faster one, 5 frames).
    let (a, b) = (render(&fast), render(&slow));
    let first_row = fast.row_start(1);
    assert_eq!(first_row, 1837);
    assert_eq!(a[..first_row], b[..first_row]);
}

#[test]
#[should_panic(expected = "the groove")]
fn a_groove_that_does_not_fit_a_bar_is_refused() {
    // Three row lengths do not divide 16 rows: bars would differ.
    let s = Song {
        groove: vec![6, 6, 5],
        ..song(6)
    };
    render_stems(&s);
}

/// The rows of `text` on `instrument`, alone at full gain, 6 frames a row.
fn solo(instrument: Instrument, text: &str) -> Vec<f32> {
    let rows = parse(text);
    render(&Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: rows.len(),
        voices: vec![Voice {
            instruments: vec![instrument],
            rows,
            gain: 1.0,
            stem: 0,
        }],
        seed: 1,
    })
}

/// A note held 32 rows (3.2 s at 6 frames a row).
const HELD: &str = "E1 . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .";

#[test]
fn a_soft_square_is_a_deep_round_bass_that_small_speakers_still_hear() {
    let square = Instrument::new(Wave::Square { duty: 0.5 });
    // `soft` 0 is the plain square, sample for sample.
    let off = Instrument {
        soft: 0.0,
        ..square
    };
    assert_eq!(solo(off, HELD), solo(square, HELD));
    let soft = solo(
        Instrument {
            soft: 4.0,
            ..square
        },
        HELD,
    );
    let triangle = solo(Instrument::new(Wave::Triangle), HELD);
    // Away from the note's fades: a crest under 1.5 dB (a triangle's is
    // 4.8), so the bass gives the most loudness for its peak.
    let inner = &soft[2205..soft.len() - 2205];
    let crest = db(peak(inner) / rms(inner));
    assert!(crest < 1.5, "crest {crest:.2} dB");
    assert!(
        peak(&soft) <= 1.0,
        "a low-pass of a square never overshoots"
    );
    // At least 12 dB more above 300 Hz than the triangle (the study
    // measured 15 dB), while most of it stays under 120 Hz.
    let more = db(band_rms(&soft, 300.0) / band_rms(&triangle, 300.0));
    assert!(more >= 12.0, "{more:.1} dB over the triangle");
    let deep = (rms(&soft).powi(2) - band_rms(&soft, 120.0).powi(2)).sqrt();
    assert!(db(deep / rms(&soft)) > -1.0);
}

#[test]
fn a_slide_floor_stops_the_fall_and_holds_the_pitch() {
    // A kick from E3 that falls two semitones a frame stops two octaves
    // down, on E1, and holds there as a drone.
    const HEART: Instrument = Instrument {
        slide: -2.0,
        slide_floor: Some(-24),
        ..Instrument::new(Wave::Square { duty: 0.5 })
    };
    assert_eq!(HEART.offset(6), -12.0);
    assert_eq!(HEART.offset(12), -24.0);
    assert_eq!(HEART.offset(40), -24.0);
    const RISE: Instrument = Instrument {
        slide: 1.0,
        slide_floor: Some(7),
        ..Instrument::new(Wave::Triangle)
    };
    assert_eq!(RISE.offset(20), 7.0, "a rising slide stops at its ceiling");
    let samples = solo(HEART, &HELD.replacen("E1", "E3", 1));
    // After the fall (within two rows), 30 rows of E1: 41.2 Hz.
    let held = &samples[2 * 2205..samples.len() - 2205];
    let hz = crossings(held) as f32 / 2.0 / (held.len() as f32 / SAMPLE_RATE as f32);
    assert!((hz - 41.2).abs() < 1.0, "{hz} Hz");
}

/// `seconds` of a sine at `hz` and amplitude 0.5.
fn sine(hz: f32, seconds: f32) -> Vec<f32> {
    (0..(seconds * SAMPLE_RATE as f32) as usize)
        .map(|i| 0.5 * (std::f32::consts::TAU * hz * i as f32 / SAMPLE_RATE as f32).sin())
        .collect()
}

/// `samples` faded in and out over 50 ms (raised cosine), so an abrupt
/// start does not add its own high frequencies.
fn faded(mut samples: Vec<f32>) -> Vec<f32> {
    let fade = (0.05 * SAMPLE_RATE as f32) as usize;
    let len = samples.len();
    for i in 0..fade {
        let gain = 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / fade as f32).cos();
        samples[i] *= gain;
        samples[len - 1 - i] *= gain;
    }
    samples
}

#[test]
fn band_rms_keeps_only_what_is_above_its_cutoff() {
    // 24 dB an octave: a 50 Hz sine is more than 60 dB down above 300 Hz
    // (62 in theory), a 1 kHz sine passes within 0.5 dB.
    let low = faded(sine(50.0, 2.0));
    let low_db = db(band_rms(&low, 300.0) / rms(&low));
    assert!(low_db < -60.0, "50 Hz: {low_db:.1} dB");
    let high = sine(1000.0, 2.0);
    let high_db = db(band_rms(&high, 300.0) / rms(&high));
    assert!(high_db.abs() < 0.5, "1 kHz: {high_db:.2} dB");
    assert_eq!(band_rms(&[], 300.0), 0.0);
}

#[test]
fn loudness_range_allows_space_but_not_holes() {
    let steady = sine(220.0, 3.0);
    assert!(loudness_range(&steady) < 0.5, "{}", loudness_range(&steady));
    let mut holed = sine(220.0, 1.5);
    holed.extend(vec![0.0; SAMPLE_RATE as usize]);
    holed.extend(sine(220.0, 1.5));
    assert!(loudness_range(&holed) > 40.0, "{}", loudness_range(&holed));
    // Shorter than one window: no range.
    assert_eq!(loudness_range(&sine(220.0, 0.1)), 0.0);
}
