use super::*;

const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Sign changes in `samples`: two per cycle of a clean wave.
fn crossings(samples: &[f32]) -> usize {
    samples
        .windows(2)
        .filter(|w| (w[0] > 0.0) != (w[1] > 0.0) && w[0] != 0.0 && w[1] != 0.0)
        .count()
}

#[test]
fn notes_last_as_long_as_asked_one_after_another() {
    let samples = render(&[
        Note::new(SQUARE, (440.0, 440.0), 0.1, (0.5, 0.5)),
        Note::rest(0.05),
    ]);
    assert_eq!(samples.len(), 2205 + 1103);
    assert!(
        samples[2205..].iter().all(|&s| s == 0.0),
        "the rest is silent"
    );
}

#[test]
fn samples_stay_within_the_volume() {
    for wave in [SQUARE, Wave::Triangle, Wave::Noise, Wave::Saw] {
        let samples = render(&[Note::new(wave, (300.0, 900.0), 0.2, (0.6, 0.2))]);
        assert!(samples.iter().all(|s| s.abs() <= 0.6 + 1e-6), "{wave:?}");
        assert!(samples.iter().any(|s| s.abs() > 0.5), "{wave:?} is audible");
    }
}

#[test]
fn a_square_wave_has_the_asked_pitch() {
    // 441 Hz for half a second: 220.5 cycles, two crossings each.
    let samples = render(&[Note::new(SQUARE, (441.0, 441.0), 0.5, (0.5, 0.5))]);
    let count = crossings(&samples) as i32;
    assert!((count - 441).abs() <= 3, "{count} crossings");
}

#[test]
fn a_saw_wave_has_the_asked_pitch_and_no_offset() {
    // A ramp crosses zero twice a cycle too: once rising through the
    // middle, once falling at the wrap.
    let samples = render(&[Note::new(Wave::Saw, (441.0, 441.0), 0.5, (0.5, 0.5))]);
    let count = crossings(&samples) as i32;
    assert!((count - 441).abs() <= 3, "{count} crossings");
    let mean = samples.iter().sum::<f32>() / samples.len() as f32;
    assert!(mean.abs() < 0.01, "mean {mean}");
}

#[test]
fn a_rising_sweep_speeds_up() {
    let samples = render(&[Note::new(Wave::Triangle, (200.0, 800.0), 0.4, (0.5, 0.5))]);
    let (first, second) = samples.split_at(samples.len() / 2);
    assert!(crossings(second) > crossings(first) * 3 / 2);
}

#[test]
fn notes_fade_in_and_out_without_a_click() {
    let samples = render(&[Note::new(SQUARE, (300.0, 300.0), 0.1, (0.8, 0.8))]);
    assert_eq!(samples[0], 0.0);
    assert_eq!(*samples.last().unwrap(), 0.0);
    assert!(samples[1].abs() < 0.05 && samples[samples.len() - 2].abs() < 0.05);
}

#[test]
fn noise_is_repeatable_and_balanced() {
    let note = Note::new(Wave::Noise, (2000.0, 2000.0), 0.3, (0.5, 0.5));
    let samples = render(&[note]);
    assert_eq!(samples, render(&[note]), "same notes, same sound");
    let mean = samples.iter().sum::<f32>() / samples.len() as f32;
    assert!(mean.abs() < 0.1, "mean {mean}");
    assert!(crossings(&samples) > 100, "it changes");
}

#[test]
fn wav_bytes_are_a_16_bit_mono_wav() {
    let bytes = wav_bytes(&[0.0, 1.0, -1.0]);
    let u32_at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    let u16_at = |i: usize| u16::from_le_bytes(bytes[i..i + 2].try_into().unwrap());
    let i16_at = |i: usize| i16::from_le_bytes(bytes[i..i + 2].try_into().unwrap());
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(u32_at(4), bytes.len() as u32 - 8);
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!((u16_at(20), u16_at(22)), (1, 1), "PCM, mono");
    assert_eq!(u32_at(24), SAMPLE_RATE);
    assert_eq!(u16_at(34), 16);
    assert_eq!(&bytes[36..40], b"data");
    assert_eq!(u32_at(40), 6);
    assert_eq!((i16_at(44), i16_at(46), i16_at(48)), (0, 32767, -32767));
}

#[test]
fn rms_and_peak_measure_a_square_and_silence() {
    // A 50 percent square at volume 0.5 is +-0.5 everywhere but its fades.
    let samples = render(&[Note::new(SQUARE, (441.0, 441.0), 1.0, (0.5, 0.5))]);
    assert!((rms(&samples) - 0.5).abs() < 0.01, "{}", rms(&samples));
    assert!((peak(&samples) - 0.5).abs() < 1e-6);
    assert_eq!(peak(&[0.1, -0.7, 0.3]), 0.7);
    assert_eq!(rms(&[]), 0.0);
    assert_eq!(peak(&[]), 0.0);
    assert_eq!(rms(&[0.0; 100]), 0.0);
}

#[test]
fn crossings_per_second_follow_the_pitch_and_skip_silence() {
    // Two crossings per cycle.
    for hz in [220.0, 441.0, 1_000.0] {
        let samples = render(&[Note::new(SQUARE, (hz, hz), 1.0, (0.5, 0.5))]);
        let rate = crossings_per_second(&samples);
        assert!((rate - 2.0 * hz).abs() < 0.02 * hz, "{hz}: {rate}");
    }
    // A second of tone and a second of silence: the tone's crossings
    // spread over both seconds, and the silence adds none.
    let mut samples = render(&[Note::new(SQUARE, (441.0, 441.0), 1.0, (0.5, 0.5))]);
    samples.extend(std::iter::repeat_n(0.0, SAMPLE_RATE as usize));
    let rate = crossings_per_second(&samples);
    assert!((rate - 441.0).abs() < 10.0, "{rate}");
    assert_eq!(crossings_per_second(&[]), 0.0);
    // Noise clocked high is brighter than any of those tones.
    let noise = render(&[Note::new(Wave::Noise, (8_000.0, 8_000.0), 1.0, (0.5, 0.5))]);
    assert!(crossings_per_second(&noise) > 2_000.0);
}

#[test]
fn db_turns_ratios_into_decibels() {
    assert!(db(1.0).abs() < 1e-6);
    assert!((db(2.0) - 6.0206).abs() < 1e-3);
    assert!((db(0.5) + 6.0206).abs() < 1e-3);
    assert!((db(10.0) - 20.0).abs() < 1e-4);
    assert_eq!(db(0.0), f32::NEG_INFINITY);
}
