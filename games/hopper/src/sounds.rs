//! The hopper sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A hop: a tiny upward chirp with a tin tick, short because it is
        // the most frequent.
        (
            "hop",
            render(&[
                note(Wave::Noise, (6000.0, 6000.0), 0.01, (0.12, 0.0)),
                note(PULSE, (440.0, 880.0), 0.05, (0.25, 0.0)),
            ]),
        ),
        // Into the canal: a hiss of noise falling away.
        (
            "splash",
            render(&[
                note(Wave::Noise, (5000.0, 1200.0), 0.12, (0.4, 0.25)),
                note(Wave::Noise, (1500.0, 300.0), 0.25, (0.25, 0.0)),
            ]),
        ),
        // Knocked flat (or fallen, or run down): a metal clang and a
        // spring twanging down.
        (
            "clang",
            render(&[
                note(Wave::Noise, (3000.0, 900.0), 0.04, (0.4, 0.2)),
                note(SQUARE, (660.0, 640.0), 0.06, (0.3, 0.2)),
                note(PULSE, (330.0, 110.0), 0.22, (0.3, 0.0)),
            ]),
        ),
        // A nest filled: a bright triangle chime going up.
        (
            "nest",
            render(&[
                note(Wave::Triangle, (659.0, 659.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (880.0, 880.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.16, (0.4, 0.0)),
            ]),
        ),
        // The mainspring low: a steam whistle sliding up, twice.
        (
            "hurry",
            render(&[
                note(Wave::Triangle, (880.0, 1175.0), 0.12, (0.0, 0.35)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.1, (0.35, 0.0)),
                note(Wave::Triangle, (880.0, 1175.0), 0.12, (0.0, 0.35)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.16, (0.35, 0.0)),
            ]),
        ),
        // A new game.
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // The sound back on.
        (
            "chime",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.06, (0.35, 0.3)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.1, (0.3, 0.0)),
            ]),
        ),
        // Two quick thin blips stepping down.
        (
            "pause",
            render(&[
                note(THIN, (988.0, 988.0), 0.05, (0.25, 0.25)),
                note(THIN, (659.0, 659.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        // The same blips stepping up.
        (
            "resume",
            render(&[
                note(THIN, (659.0, 659.0), 0.05, (0.25, 0.25)),
                note(THIN, (988.0, 988.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (311.0, 311.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
            ]),
        ),
    ]
}
