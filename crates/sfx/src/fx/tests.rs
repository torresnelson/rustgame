use super::*;
use crate::{SAMPLE_RATE, peak};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Skyfire's `centred`, `chord` and `up`, copied verbatim from
/// `games/skyfire/src/sounds.rs` as it stood when the kit moved them:
/// the reference the moved helpers must match bit for bit.
mod skyfire {
    use crate::{Note, Wave, render};

    pub fn centred(notes: &[Note]) -> Vec<f32> {
        let level: Vec<Note> = notes
            .iter()
            .map(|n| match n.wave {
                Wave::Square { duty } => {
                    let mean = 2.0 * duty - 1.0;
                    Note::new(
                        Wave::Square { duty: 1.0 },
                        n.hz,
                        n.seconds,
                        (n.volume.0 * mean, n.volume.1 * mean),
                    )
                }
                _ => Note::rest(n.seconds),
            })
            .collect();
        render(notes)
            .into_iter()
            .zip(render(&level))
            .map(|(x, dc)| x - dc)
            .collect()
    }

    pub fn chord(parts: &[&[Note]]) -> Vec<f32> {
        let parts: Vec<Vec<f32>> = parts.iter().map(|notes| centred(notes)).collect();
        let len = parts.iter().map(Vec::len).max().unwrap_or(0);
        (0..len)
            .map(|i| parts.iter().filter_map(|p| p.get(i)).sum::<f32>())
            .collect()
    }

    pub fn up(hz: f32, semitones: u32) -> f32 {
        hz * 2f32.powf(semitones as f32 / 12.0)
    }
}

/// Notes of every wave, with sweeps and fades: a fair sample of what
/// the effects use.
fn mixed_notes() -> Vec<Note> {
    vec![
        Note::new(PULSE, (440.0, 880.0), 0.07, (0.3, 0.1)),
        Note::new(
            Wave::Square { duty: 0.125 },
            (1200.0, 900.0),
            0.05,
            (0.2, 0.2),
        ),
        Note::rest(0.02),
        Note::new(SQUARE, (330.0, 330.0), 0.06, (0.25, 0.0)),
        Note::new(Wave::Triangle, (220.0, 110.0), 0.08, (0.4, 0.0)),
        Note::new(Wave::Noise, (3000.0, 800.0), 0.05, (0.3, 0.0)),
        Note::new(Wave::Saw, (150.0, 150.0), 0.04, (0.2, 0.1)),
    ]
}

fn same_bits(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

#[test]
fn centred_matches_skyfire_bit_for_bit() {
    let notes = mixed_notes();
    assert!(same_bits(&centred(&notes), &skyfire::centred(&notes)));
}

#[test]
fn chord_matches_skyfire_bit_for_bit() {
    // Skyfire's gate stinger at gate 5 (four semitones up).
    let [low, mid, top] = [659.3, 987.8, 1318.5].map(|hz| skyfire::up(hz, 4));
    let lead = [
        Note::new(SQUARE, (low, low), 0.08, (0.3, 0.3)),
        Note::new(SQUARE, (mid, mid), 0.08, (0.3, 0.3)),
        Note::new(SQUARE, (top, top), 0.29, (0.32, 0.0)),
    ];
    let shine = [
        Note::rest(0.16),
        Note::new(PULSE, (2.0 * top, 2.0 * top), 0.2, (0.08, 0.0)),
    ];
    let notes = mixed_notes();
    let parts: [&[Note]; 3] = [&lead, &shine, &notes];
    assert!(same_bits(&chord(&parts), &skyfire::chord(&parts)));
}

#[test]
fn semitones_matches_skyfire_up_and_goes_down_too() {
    for hz in [55.0, 440.0, 659.3, 1318.5] {
        for n in 0..=24u32 {
            let ours = semitones(hz, n as i32);
            assert_eq!(ours.to_bits(), skyfire::up(hz, n).to_bits(), "{hz} +{n}");
        }
    }
    assert!((semitones(440.0, 12) - 880.0).abs() < 1e-3);
    assert!((semitones(440.0, -12) - 220.0).abs() < 1e-3);
    assert!((semitones(440.0, 7) - 659.255).abs() < 1e-2);
}

#[test]
fn a_centred_pulse_has_no_dc() {
    // A plain 25 % pulse averages half its volume; centred, about none.
    for duty in [0.125, 0.25, 0.5] {
        let note = [Note::new(
            Wave::Square { duty },
            (440.0, 440.0),
            0.25,
            (0.3, 0.3),
        )];
        let mean = |x: &[f32]| x.iter().sum::<f32>() / x.len() as f32;
        let plain = mean(&render(&note));
        let ours = mean(&centred(&note));
        assert!(ours.abs() < 0.005, "duty {duty}: mean {ours}");
        if duty < 0.5 {
            assert!(plain.abs() > 0.1, "duty {duty}: plain mean {plain}");
        }
        // The 25 % pulse's peak: 1.5 times the volume.
        if duty == 0.25 {
            let top = peak(&centred(&note));
            assert!((top - 0.45).abs() < 1e-3, "peak {top}");
        }
    }
}

#[test]
fn centred_keeps_the_length_and_the_quiet_ends() {
    let notes = mixed_notes();
    let x = centred(&notes);
    assert_eq!(x.len(), render(&notes).len());
    assert_eq!(x[0], 0.0);
    assert_eq!(x[x.len() - 1], 0.0);
}

#[test]
fn chord_is_as_long_as_its_longest_voice() {
    let short = [Note::new(SQUARE, (440.0, 440.0), 0.1, (0.2, 0.0))];
    let long = [Note::new(PULSE, (660.0, 660.0), 0.3, (0.2, 0.0))];
    let x = chord(&[&short, &long]);
    assert_eq!(x.len(), (0.3 * SAMPLE_RATE as f32).round() as usize);
    assert!(chord(&[]).is_empty());
}
