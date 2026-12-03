use super::*;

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
        frames_per_row,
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
        frames_per_row: 5,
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
        frames_per_row: 6,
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
        frames_per_row: 6,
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
        frames_per_row: 6,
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
