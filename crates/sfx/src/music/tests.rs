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

// ---------------------------------------------------------------------
// The techno desk: saw, pulse-width modulation, the resonant filter,
// glides, filter sweeps, the wrapped echo and the pump.

const SAW: Instrument = Instrument::new(Wave::Saw);

/// `filter` on a saw.
const fn sawf(filter: Filter) -> Instrument {
    Instrument {
        filter: Some(filter),
        ..SAW
    }
}

/// How bright `samples` are: the share above `hz`, in dB.
fn share(samples: &[f32], hz: f32) -> f32 {
    db(band_rms(samples, hz) / rms(samples))
}

/// The samples of frames `from..to`.
fn frames(samples: &[f32], from: u64, to: u64) -> &[f32] {
    &samples[frame_start(from)..frame_start(to)]
}

/// The smallest absolute sample.
fn min_abs(samples: &[f32]) -> f32 {
    samples.iter().fold(f32::MAX, |m, s| m.min(s.abs()))
}

#[test]
fn an_empty_desk_renders_what_render_stems_did() {
    // The new instrument fields default to off, and a desk with only
    // default voices takes the old path: the same bits.
    let fx = effects_song(6);
    let plain = render_stems(&fx);
    assert_eq!(render_mix(&fx, &Mix::default()), plain);
    let desk = Mix {
        voices: vec![VoiceMix::default(); 3],
        pump: None,
    };
    assert_eq!(render_mix(&fx, &desk), plain);
    let new = Instrument::new(Wave::Triangle);
    assert_eq!((new.filter, new.glide, new.pwm.depth), (None, 0, 0.0));
}

#[test]
fn pulse_width_modulation_moves_the_duty() {
    // Duty 0.5 +- 0.35 every 60 frames: 0.85 a quarter of the way in,
    // 0.15 at three quarters; the share of high samples follows.
    let pwm = Instrument {
        pwm: Vibrato {
            delay: 0,
            depth: 0.35,
            period: 60,
        },
        ..Instrument::new(Wave::Square { duty: 0.5 })
    };
    let held = solo(pwm, HELD);
    let high = |from, to| {
        let part = frames(&held, from, to);
        part.iter().filter(|&&s| s > 0.0).count() as f32 / part.len() as f32
    };
    let (wide, thin) = (high(12, 18), high(42, 48));
    assert!(wide > 0.75 && thin < 0.25, "{wide} {thin}");
    // A thin duty is quieter, as on the chips; it never goes silent.
    assert!(rms(frames(&held, 42, 48)) > 0.1);
}

#[test]
fn a_low_pass_darkens_and_its_envelope_opens_then_closes() {
    const WOW: [f32; 4] = [4_000.0, 2_000.0, 900.0, 300.0];
    let open = solo(SAW, HELD);
    let closed = solo(sawf(Filter::low(&[300.0])), HELD);
    let wow = solo(sawf(Filter::low(&WOW)), HELD);
    let (o, c) = (share(&open, 1_500.0), share(&closed, 1_500.0));
    assert!(o - c > 20.0, "open {o:.1} dB, closed {c:.1} dB");
    // The first frames are bright, the rest as dark as the closed one.
    let (start, rest) = (frames(&wow, 0, 2), frames(&wow, 20, 120));
    let (s, r) = (share(start, 1_500.0), share(rest, 1_500.0));
    assert!(s - r > 12.0, "start {s:.1} dB, rest {r:.1} dB");
    assert!((r - share(frames(&closed, 20, 120), 1_500.0)).abs() < 1.0);
}

#[test]
fn resonance_rings_at_the_cutoff_and_never_passes_one() {
    let flat = Filter::low(&[800.0]);
    let ringing = Filter {
        resonance: 0.9,
        ..flat
    };
    let a = solo(sawf(flat), HELD);
    let b = solo(sawf(ringing), HELD);
    // More energy around and above the cutoff.
    let more = db(band_rms(&b, 600.0) / band_rms(&a, 600.0));
    assert!(more > 6.0, "{more:.1} dB");
    for resonance in [0.9, 0.98, 1.5] {
        let f = Filter {
            resonance,
            ..Filter::low(&[150.0, 3_000.0, 200.0])
        };
        let x = solo(sawf(f), HELD);
        assert!(peak(&x) < 1.0, "resonance {resonance}: {}", peak(&x));
    }
}

#[test]
fn key_tracking_moves_the_cutoff_with_the_pitch() {
    // The share above the 4th harmonic: alike two octaves apart with
    // full tracking, far apart without.
    let brightness = |track: f32, note: &str, hz: f32| {
        let f = Filter {
            track,
            ..Filter::low(&[600.0])
        };
        let text = format!("{note} . . . . . . . . . . . . . . .");
        share(&solo(sawf(f), &text), 4.0 * hz)
    };
    let (c3, c5) = (midi_hz(48.0), midi_hz(72.0));
    let tracked = brightness(1.0, "C3", c3) - brightness(1.0, "C5", c5);
    let fixed = brightness(0.0, "C3", c3) - brightness(0.0, "C5", c5);
    assert!(tracked.abs() < 2.0, "tracked {tracked:.1} dB");
    assert!(fixed > 10.0, "fixed {fixed:.1} dB");
}

#[test]
fn band_and_high_pass_keep_their_bands() {
    let with = |pass, hz: &'static [f32]| {
        let f = Filter {
            pass,
            ..Filter::low(hz)
        };
        solo(sawf(f), "A2 . . . . . . . . . . . . . . .")
    };
    let high = with(Pass::High, &[2_000.0]);
    let band = with(Pass::Band, &[1_000.0]);
    let low = with(Pass::Low, &[300.0]);
    assert!(share(&high, 1_000.0) > -1.0, "{}", share(&high, 1_000.0));
    assert!(share(&low, 1_000.0) < -20.0, "{}", share(&low, 1_000.0));
    // Band: little of the 110 Hz fundamental, little far above.
    assert!(share(&band, 300.0) > -2.0, "{}", share(&band, 300.0));
    assert!(share(&band, 4_000.0) < -10.0, "{}", share(&band, 4_000.0));
}

#[test]
fn a_glide_ties_two_notes_and_slides_between_them() {
    const FALL: [f32; 3] = [1.0, 0.6, 0.4];
    let plain = Instrument {
        envelope: &FALL,
        ..Instrument::new(Wave::Square { duty: 0.5 })
    };
    let tie = Instrument { glide: 12, ..plain };
    let rows = |text: &str| {
        let rows = parse(text);
        render(&Song {
            groove: vec![6],
            rows_per_beat: 4,
            rows: rows.len(),
            voices: vec![Voice {
                instruments: vec![plain, tie],
                rows,
                gain: 1.0,
                stem: 0,
            }],
            seed: 1,
        })
    };
    let tied = rows("A3 . . . A4:1 . . . . . . . . . . .");
    let struck = rows("A3 . . . A4 . . . . . . . . . . .");
    // Row 4 starts at frame 24. Restruck, the notes fade out and in and
    // the envelope restarts at 1; tied, neither.
    let at = frame_start(24);
    let dip = |x: &[f32]| {
        let part = &x[at - 300..at + 300];
        peak(part) - min_abs(part)
    };
    assert!(dip(&tied) < 0.01, "{}", dip(&tied));
    assert!(dip(&struck) > 0.3, "{}", dip(&struck));
    assert!(peak(frames(&tied, 26, 30)) < 0.45);
    assert!(peak(frames(&struck, 24, 26)) > 0.95);
    // The pitch moves from 220 towards 440 Hz over 12 frames, then holds.
    let hz = |x: &[f32]| crossings(x) as f32 / 2.0 / (x.len() as f32 / SAMPLE_RATE as f32);
    let early = hz(frames(&tied, 24, 27));
    let late = hz(frames(&tied, 40, 90));
    assert!(early < 300.0, "early {early}");
    assert!((late - 440.0).abs() < 8.0, "late {late}");
    // After an `Off` there is nothing to tie: it strikes.
    let fresh = rows("A3 . . - A4:1 . . . . . . . . . . .");
    assert!(peak(frames(&fresh, 24, 26)) > 0.95);
}

/// One voice at `gain` through `desk`, 6 frames a row.
fn desk_solo(instrument: Instrument, text: &str, gain: f32, desk: VoiceMix) -> Vec<f32> {
    let rows = parse(text);
    let song = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: rows.len(),
        voices: vec![Voice {
            instruments: vec![instrument],
            rows,
            gain,
            stem: 0,
        }],
        seed: 1,
    };
    let mix = Mix {
        voices: vec![desk],
        pump: None,
    };
    render_mixed(&song, &mix)
}

#[test]
fn a_sweep_opens_the_filter_over_the_song() {
    let opening = VoiceMix {
        sweep: vec![(0, 1.0), (32, 8.0)],
        ..VoiceMix::default()
    };
    let swept = desk_solo(sawf(Filter::low(&[400.0])), HELD, 1.0, opening.clone());
    let quarter = swept.len() / 4;
    let (first, last) = (&swept[..quarter], &swept[3 * quarter..]);
    let opened = share(last, 1_500.0) - share(first, 1_500.0);
    assert!(opened > 10.0, "{opened:.1} dB");
    // A sweep moves filters only.
    assert_eq!(desk_solo(SAW, HELD, 1.0, opening), solo(SAW, HELD));
}

/// Deterministic noise in -0.5 to 0.5.
fn noise_buffer(len: usize) -> Vec<f32> {
    let mut lfsr = Lfsr(0x1234);
    (0..len)
        .map(|_| {
            for _ in 0..7 {
                lfsr.step();
            }
            f32::from(lfsr.0 & 0xFF) / 255.0 - 0.5
        })
        .collect()
}

#[test]
fn an_echo_repeats_at_its_delay_and_fades_by_its_feedback() {
    // One click, then silence: repeats at 1 000, 2 000 and 3 000 samples.
    let mut x = vec![0.0f32; 40_000];
    x[0] = 1.0;
    let e = Echo {
        beats: 1.0,
        feedback: 0.5,
        mix: 0.4,
    };
    echo(&mut x, 1_000, e);
    // The 40th repeat wraps round onto the click, far too quiet to count.
    assert!((x[0] - 1.0).abs() < 1e-6, "{}", x[0]);
    for (k, level) in [(1, 0.4), (2, 0.2), (3, 0.1)] {
        assert!((x[k * 1_000] - level).abs() < 1e-6, "{k}: {}", x[k * 1_000]);
    }
    assert!((e.headroom() - 1.8).abs() < 1e-6);
}

#[test]
fn the_echo_wraps_so_the_loop_is_already_steady() {
    // The echo of a loop equals the middle lap of the same loop echoed
    // three times over: the seam is continuous and bar 1 hears the tail
    // of the last bar.
    let dry = noise_buffer(9_000);
    let e = Echo {
        beats: 0.75,
        feedback: 0.6,
        mix: 0.5,
    };
    let mut once = dry.clone();
    echo(&mut once, 2_500, e);
    let mut thrice: Vec<f32> = dry.iter().chain(&dry).chain(&dry).copied().collect();
    echo(&mut thrice, 2_500, e);
    let worst = once
        .iter()
        .zip(&thrice[9_000..18_000])
        .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(worst < 1e-5, "{worst}");
    // In a song: a note in the last beat echoes over the first.
    let echoed = VoiceMix {
        echo: Some(Echo {
            beats: 1.0,
            feedback: 0.3,
            mix: 0.5,
        }),
        ..VoiceMix::default()
    };
    let bar = "- - - - - - - - - - - - E5 . - -";
    let x = desk_solo(PULSE, bar, 0.5, echoed);
    assert!(peak(frames(&x, 0, 12)) > 0.1, "{}", peak(frames(&x, 0, 12)));
    assert_eq!(peak(frames(&solo(PULSE, bar), 0, 12)), 0.0);
}

#[test]
#[should_panic(expected = "the voice gains sum to")]
fn an_echo_counts_in_the_headroom() {
    // 0.6 with an echo that can double it is 1.2: refused.
    let loud = VoiceMix {
        echo: Some(Echo {
            beats: 0.75,
            feedback: 0.5,
            mix: 0.5,
        }),
        ..VoiceMix::default()
    };
    desk_solo(PULSE, HELD, 0.6, loud);
}

#[test]
fn the_pump_dips_the_pumped_voices_at_every_kick() {
    // Voice 0: kicks (instrument 0) on the beats and a bass (1) on the
    // off-beats; voice 1: a held pad, pumped, in its own stem.
    let kick = Instrument {
        envelope: &[1.0, 0.5, 0.0],
        ..Instrument::new(Wave::Triangle)
    };
    let song = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: 16,
        voices: vec![
            Voice {
                instruments: vec![kick, BASS],
                rows: parse("E2 - E3:1 - E2 - E3:1 - E2 - E3:1 - E2 - E3:1 -"),
                gain: 0.5,
                stem: 0,
            },
            voice(PULSE, "A4 . . . . . . . . . . . . . . .", 0.5, 1),
        ],
        seed: 1,
    };
    let mix = Mix {
        voices: vec![
            VoiceMix::default(),
            VoiceMix {
                pump: 0.8,
                ..VoiceMix::default()
            },
        ],
        pump: Some(Pump {
            voice: 0,
            instrument: 0,
            frames: 10,
        }),
    };
    let stems = render_mix(&song, &mix);
    let plain = render_stems(&song);
    assert_eq!(stems[0], plain[0], "the key voice itself is not pumped");
    let pad = &stems[1];
    // Rows are 6 frames: beat 2 is frame 24, its kick at row 4. Dipped
    // right after the kick, back by frame 34.
    let dip = rms(frames(pad, 24, 25));
    let back = rms(frames(pad, 35, 47));
    assert!(db(back / dip) > 9.0, "{:.1} dB", db(back / dip));
    assert_eq!(frames(pad, 35, 47), frames(&plain[1], 35, 47));
    // The bass on the off-beat (row 2, frame 12, instrument 1) does not
    // pump.
    assert!(peak(frames(pad, 12, 15)) > 0.49);
}

#[test]
fn a_swept_cutoff_is_held_under_nyquist() {
    // A high accent cutoff, full key tracking up an octave and more, and
    // a sweep of 3.2 times 1.9 multiply far past Nyquist: the filter is
    // tuned at `MAX_CUTOFF_HZ`, exactly as if asked for that.
    const HIGH: [f32; 2] = [3_000.0, 9_000.0];
    let f = |cutoff: &'static [f32], track: f32| Filter {
        pass: Pass::Low,
        cutoff,
        track,
        resonance: 0.9,
    };
    let flung = VoiceMix {
        sweep: vec![(0, 3.2 * 1.9)],
        ..VoiceMix::default()
    };
    let text = "C7 . . . . . . . . . . . . . . .";
    let over = desk_solo(sawf(f(&HIGH, 1.0)), text, 0.5, flung);
    let at = desk_solo(
        sawf(f(&[MAX_CUTOFF_HZ], 0.0)),
        text,
        0.5,
        VoiceMix::default(),
    );
    assert!(over.iter().all(|s| s.is_finite()));
    assert!(peak(&over) < 0.5, "{}", peak(&over));
    // Frame 0 already asks 3 kHz times 4 times 6.08: over the clamp.
    assert_eq!(over, at);
    assert!(MAX_CUTOFF_HZ < SAMPLE_RATE as f32 / 2.0);
}

#[test]
fn songs_and_desks_cross_threads() {
    // A game can render its music on another thread or keep it in a
    // shared resource.
    fn shareable<T: Send + Sync + Clone + std::fmt::Debug + PartialEq>() {}
    shareable::<Song>();
    shareable::<Mix>();
    shareable::<VoiceMix>();
    shareable::<Echo>();
    shareable::<Pump>();
    shareable::<Filter>();
    shareable::<Pass>();
}

#[test]
fn a_scaled_song_peaks_where_its_measured_level_puts_it() {
    // Echo and resonance make the gain sum a loose bound; the level is
    // set from the measured peak instead, and the render follows it.
    let mut fx = effects_song(6);
    fx.voices[0].instruments[0].filter = Some(Filter {
        resonance: 0.9,
        ..Filter::low(&[2_000.0, 900.0])
    });
    let mix = Mix {
        voices: vec![VoiceMix {
            echo: Some(Echo {
                beats: 0.75,
                feedback: 0.5,
                mix: 0.4,
            }),
            pump: 0.0,
            sweep: vec![(0, 1.0), (31, 2.0)],
        }],
        pump: None,
    };
    let fx = fx.scaled(0.5);
    let raw = render_mixed(&fx, &mix);
    let level = crate::peak_level(&raw, 0.35);
    let leveled = render_mixed(&fx.clone().scaled(level), &mix);
    assert!((peak(&leveled) - 0.35).abs() < 1e-4, "{}", peak(&leveled));
    assert_eq!(crate::peak_level(&[0.0; 4], 0.35), 1.0);
}

/// [`effects_song`] with everything on the desk: a glide and a resonant
/// swept filter on the lead with an echo and the pump, the kick (bass
/// voice, instrument 1) as the key, the hats pumped in their own stem.
fn desk_song() -> (Song, Mix) {
    let mut fx = effects_song(6);
    let acid = Instrument {
        filter: Some(Filter {
            pass: Pass::Low,
            cutoff: &[2_500.0, 1_200.0, 700.0],
            track: 0.5,
            resonance: 0.85,
        }),
        ..Instrument::new(Wave::Saw)
    };
    fx.voices[0].instruments = vec![acid, Instrument { glide: 3, ..acid }];
    fx.voices[0].rows = parse(
        "E3 . B3:1 . D4:1 . - E3 E4:1 . . - B3 D4:1 E4:1 . | E3 . . B3:1 D4 . E4:1 . - E3 . . B3:1 . . -",
    );
    for voice in &mut fx.voices {
        voice.gain *= 0.5;
    }
    let mix = Mix {
        voices: vec![
            VoiceMix {
                echo: Some(Echo {
                    beats: 0.75,
                    feedback: 0.5,
                    mix: 0.4,
                }),
                pump: 0.3,
                sweep: vec![(0, 0.8), (16, 2.0), (31, 0.5)],
            },
            VoiceMix::default(),
            VoiceMix {
                pump: 0.6,
                ..VoiceMix::default()
            },
        ],
        pump: Some(Pump {
            voice: 1,
            instrument: 1,
            frames: 9,
        }),
    };
    (fx, mix)
}

/// [`desk_song`]'s render before [`MixRender`] (taken on the commit
/// that added the desk).
const DESK_SONG_CHECKSUM: u64 = 0x1AAF_F738_62FE_029E;

#[test]
fn a_render_in_slices_is_render_mix_bit_for_bit() {
    let (song, mix) = desk_song();
    let whole = render_mix(&song, &mix);
    // Pinned on the desk before the render was made resumable.
    assert_eq!(checksum(&whole), DESK_SONG_CHECKSUM);
    let one_row = song.row_start(1);
    for slice in [1, 97, one_row, 4_096, 10_000, usize::MAX] {
        let mut render = MixRender::new(song.clone(), mix.clone());
        let mut left = render.left();
        let mut calls = 0;
        while !render.work(slice) {
            calls += 1;
            assert!(render.left() < left, "slice {slice} made no progress");
            left = render.left();
        }
        assert_eq!(render.left(), 0);
        assert!(render.done());
        if slice <= one_row {
            assert!(calls > 20, "{calls} calls");
        }
        assert!(render.finish() == whole, "slice {slice}");
    }
    // Finishing early does the rest.
    let mut early = MixRender::new(song.clone(), mix.clone());
    early.work(500);
    assert!(early.finish() == whole);
}

#[test]
fn a_slice_does_about_the_work_asked() {
    // At most a row (a few frames of samples) over the slice, so a game
    // can budget its frames by it; the work left counts every pass.
    let (song, mix) = desk_song();
    let render = MixRender::new(song.clone(), mix);
    let total = render.left();
    let passes = 3 * song.len() + 2 * song.len() + 3 * song.len();
    assert!(total > passes, "{total} for {passes}");
    let row = song.row_start(1);
    for slice in [1_000, 4_096] {
        let mut render = render.clone();
        let mut calls = 0;
        while !render.done() {
            let before = render.left();
            render.work(slice);
            calls += 1;
            let did = before - render.left();
            assert!(did <= slice + row, "{did} for {slice}");
        }
        assert!(calls >= total / (slice + row), "{calls} calls");
    }
    // A render in progress compares as data: two copies stay equal.
    let mut a = render.clone();
    a.work(5_000);
    let mut b = render;
    b.work(5_000);
    assert_eq!(a, b);
}

#[test]
#[should_panic(expected = "the voice gains sum to")]
fn a_bad_song_is_refused_before_any_work() {
    let (mut song, mix) = desk_song();
    song.voices[1].gain = 0.9;
    let _ = MixRender::new(song, mix);
}

#[test]
fn scratch_counts_the_working_buffers_and_ends_at_none() {
    // A voice on the desk works in its own buffer and its echo's: at
    // most two song lengths at once, none before or after.
    let (song, mix) = desk_song();
    let n = song.len();
    let mut render = MixRender::new(song, mix);
    assert_eq!(render.scratch(), 0);
    let mut most = 0;
    while !render.done() {
        render.work(1_000);
        assert!(render.scratch() <= 2 * n + n / 100, "{}", render.scratch());
        most = most.max(render.scratch());
    }
    assert!(most >= 2 * n, "the echo's {most} of {n}");
    assert_eq!(render.scratch(), 0);
}

#[test]
#[should_panic(expected = "the voice gains sum to")]
fn check_refuses_a_bad_song_as_the_render_does() {
    let (mut song, mix) = desk_song();
    check(&song, &mix);
    song.voices[1].gain = 0.9;
    check(&song, &mix);
}

#[test]
#[should_panic(expected = "an echo of")]
fn check_refuses_a_bad_desk_as_the_render_does() {
    let (song, mut mix) = desk_song();
    let echo = mix.voices.iter_mut().find_map(|v| v.echo.as_mut());
    echo.expect("the desk song has an echo").beats = 0.0;
    check(&song, &mix);
}

/// Prints ns a sample of the render with each feature of the desk added
/// in turn, native: `cargo test -p sfx --release render_cost -- --ignored
/// --nocapture`.
#[test]
#[ignore = "prints render times"]
fn render_cost() {
    let bars = |text: &str| text.repeat(16);
    let line = "E2 E3:1 B2 D3:2 E2 - B2:1 D3 E2 E3:1 B2 D3:2 E2 - B2:1 D3 ";
    let base = Song {
        groove: vec![6],
        rows_per_beat: 4,
        rows: 256,
        voices: vec![Voice {
            instruments: vec![SAW, SAW, Instrument { glide: 3, ..SAW }],
            rows: parse(&bars(line)),
            gain: 0.5,
            stem: 0,
        }],
        seed: 1,
    };
    let filtered = {
        let mut s = base.clone();
        for i in &mut s.voices[0].instruments {
            i.filter = Some(Filter {
                resonance: 0.85,
                track: 0.5,
                ..Filter::low(&[1_500.0, 900.0, 500.0])
            });
        }
        s
    };
    let echo = VoiceMix {
        echo: Some(Echo {
            beats: 0.75,
            feedback: 0.5,
            mix: 0.4,
        }),
        ..VoiceMix::default()
    };
    let swept = VoiceMix {
        sweep: vec![(0, 0.5), (255, 3.0)],
        ..echo.clone()
    };
    let cases = [
        ("saw, plain", base.clone(), Mix::default()),
        ("+ filter", filtered.clone(), Mix::default()),
        (
            "+ echo",
            filtered.clone(),
            Mix {
                voices: vec![echo],
                pump: None,
            },
        ),
        (
            "+ sweep",
            filtered.clone(),
            Mix {
                voices: vec![swept.clone()],
                pump: None,
            },
        ),
        (
            "+ pump",
            filtered,
            Mix {
                voices: vec![VoiceMix { pump: 0.5, ..swept }],
                pump: Some(Pump {
                    voice: 0,
                    instrument: 1,
                    frames: 12,
                }),
            },
        ),
    ];
    for (name, song, mix) in cases {
        let started = std::time::Instant::now();
        let runs = 20;
        for _ in 0..runs {
            std::hint::black_box(render_mix(&song, &mix));
        }
        let ns = started.elapsed().as_secs_f64() * 1e9 / (runs * song.len()) as f64;
        println!("{name:<12} {ns:5.1} ns a sample");
    }
}

#[test]
fn the_filter_stays_stable_at_its_limits() {
    // QA music v3: every pass at the highest resonance (asked over 0.98,
    // held there), its cutoff jumping every frame between 20 Hz and the
    // clamp under Nyquist, full key tracking over the whole keyboard and
    // a sweep flinging it further, on the richest waves at full gain:
    // always finite and under 1.
    const JUMPS: [f32; 8] = [20.0, 1e6, 20.0, 15_000.0, 40.0, 9_000.0, 1e5, 20.0];
    let text = "C1 . . . C9 . . . E4 . G#7 . A0 . . . C1 . . . C9 . . . E4 . G#7 . A0 . . .";
    for pass in [Pass::Low, Pass::Band, Pass::High] {
        for wave in [Wave::Saw, Wave::Square { duty: 0.125 }, Wave::Noise] {
            for cutoff in [&JUMPS[..], &[MAX_CUTOFF_HZ][..], &[20.0][..]] {
                let filter = Filter {
                    pass,
                    cutoff,
                    track: 1.0,
                    resonance: 1.5,
                };
                let instrument = Instrument {
                    filter: Some(filter),
                    ..Instrument::new(wave)
                };
                let flung = VoiceMix {
                    sweep: vec![(0, 0.05), (8, 6.0), (16, 0.05), (24, 6.0)],
                    ..VoiceMix::default()
                };
                let x = desk_solo(instrument, text, 1.0, flung);
                let what = format!("{pass:?} {wave:?} {cutoff:?}");
                assert!(x.iter().all(|s| s.is_finite()), "{what}");
                assert!(peak(&x) < 1.0, "{what}: {}", peak(&x));
            }
        }
    }
}

// ---------------------------------------------------------------------
// The steam band's engine: the bend (a scoop) and swing.

/// The old workaround for a scoop: an arpeggio long enough never to
/// cycle within a note.
static LONG_SCOOP: [i8; 240] = {
    let mut out = [0; 240];
    out[0] = -2;
    out[1] = -1;
    out
};

#[test]
fn a_bend_scoops_up_and_holds_the_note() {
    let scoop = Instrument {
        bend: &[-2.0, -1.0, 0.0],
        ..PULSE
    };
    assert_eq!(scoop.offset(0), -2.0);
    assert_eq!(scoop.offset(1), -1.0);
    // The last value holds for good: no note ever scoops again, however
    // long (the arpeggio workaround wrapped round after 240 frames).
    for age in [2, 239, 240, 241, 10_000] {
        assert_eq!(scoop.offset(age), 0.0, "{age}");
    }
    let workaround = Instrument {
        arpeggio: &LONG_SCOOP,
        ..PULSE
    };
    assert_eq!(workaround.offset(240), -2.0);
    // Under 240 frames the two render the same bits.
    let text = "A4 . . . . . . . C5 . - E5 . . . . . . . . . . . . . . . . . . . . . -";
    assert_eq!(solo(scoop, text), solo(workaround, text));
    // A bend adds to an arpeggio and a slide: a struck chord.
    let struck = Instrument {
        bend: &[12.0, 0.0],
        arpeggio: &[0, 4, 7],
        ..PULSE
    };
    assert_eq!(struck.offset(0), 12.0);
    assert_eq!(struck.offset(1), 4.0);
    assert_eq!(struck.offset(5), 7.0);
}

#[test]
fn a_swung_song_keeps_its_bars_and_its_hurry_keeps_the_swing() {
    let s = song(6).at_tempo(30).swung(2.0 / 3.0);
    assert_eq!(s.groove, [10, 10, 5, 5]);
    assert_eq!(s.frames_per_beat(), 30);
    assert_eq!(s.bar(), 1470 * 30);
    assert_eq!(render(&s).len(), 2 * s.bar());
    // The hurry is the same swing, faster: every row line in proportion.
    assert_eq!(s.at_tempo(24).groove, [8, 8, 4, 4]);
    assert_eq!(s.at_tempo(21).groove, [7, 7, 3, 4]);
    for f in 16..=48 {
        let fast = s.at_tempo(f);
        assert_eq!(fast.frames_per_beat(), f);
        assert_eq!(fast.bar(), 1470 * f as usize, "{f}");
        // The long eighth stays long.
        assert!(fast.groove[0] + fast.groove[1] > fast.groove[2] + fast.groove[3]);
    }
    // A light lilt, and straight (0.5) is the even spread.
    assert_eq!(song(6).at_tempo(25).swung(0.6).groove, [7, 8, 5, 5]);
    assert_eq!(song(6).at_tempo(24).swung(0.5).groove, [6, 6, 6, 6]);
    // A straight song's tempo change is unchanged: still the even spread.
    assert_eq!(song(6).at_tempo(30).at_tempo(22).groove, [5, 6, 5, 6]);
    assert_eq!(song(6).at_tempo(22).at_tempo(20).groove, [5, 5, 5, 5]);
}

#[test]
#[should_panic(expected = "too short")]
fn a_swing_that_leaves_no_short_eighth_is_refused() {
    let _ = song(6).at_tempo(8).swung(0.95);
}

#[test]
fn a_centred_pulse_leaves_nothing_under_the_note() {
    use crate::measure::sub_share;
    static BELL: [f32; 6] = [500.0, 800.0, 1200.0, 1700.0, 2300.0, 2800.0];
    static SWELL: [f32; 10] = [0.7, 0.88, 0.95, 0.9, 0.86, 0.83, 0.8, 0.78, 0.76, 0.75];
    // A horn: a lopsided 25 % pulse through a resonant low-pass, whose
    // soft clip squeezes one side and leaves an offset under each note.
    let horn = Instrument {
        envelope: &SWELL,
        filter: Some(Filter {
            pass: Pass::Low,
            cutoff: &BELL,
            track: 1.0,
            resonance: 0.3,
        }),
        ..Instrument::new(Wave::Square { duty: 0.25 })
    };
    let centred = Instrument {
        centred: true,
        ..horn
    };
    let tune = "G4 . . - B4 . - D5 . . . - G4 . . - E4 . . . . . . - C5 . - - A4 . . -";
    let (lopsided, even) = (solo(horn, tune), solo(centred, tune));
    let (before, after) = (sub_share(&lopsided), sub_share(&even));
    assert!(before > -24.0, "{before:.1} dB under 120 Hz");
    assert!(after < before - 10.0, "{before:.1} -> {after:.1} dB");
    // The note itself is barely touched: within 1.5 dB.
    let lost = db(rms(&even) / rms(&lopsided));
    assert!(lost.abs() < 1.5, "{lost:.2} dB");
    // A plain pulse with no filter already has no offset: centring it
    // changes little under 120 Hz.
    let plain = Instrument::new(Wave::Square { duty: 0.125 });
    let plain_sub = sub_share(&solo(plain, tune));
    assert!(plain_sub < -30.0, "{plain_sub:.1}");
}
