//! The hopper sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A hop: a tiny upward chirp, short because it is the most frequent.
        (
            "hop",
            render(&[note(PULSE, (440.0, 880.0), 0.05, (0.25, 0.0))]),
        ),
        // Into the water: a hiss of noise falling away.
        (
            "splash",
            render(&[
                note(Wave::Noise, (5000.0, 1200.0), 0.12, (0.4, 0.25)),
                note(Wave::Noise, (1500.0, 300.0), 0.25, (0.25, 0.0)),
            ]),
        ),
        // Under a wheel: a hard thump and a falling buzz.
        (
            "squash",
            render(&[
                note(Wave::Noise, (800.0, 200.0), 0.06, (0.45, 0.2)),
                note(SQUARE, (220.0, 55.0), 0.22, (0.3, 0.0)),
            ]),
        ),
        // A slot filled: a bright triangle chime going up.
        (
            "goal",
            render(&[
                note(Wave::Triangle, (659.0, 659.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (880.0, 880.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.16, (0.4, 0.0)),
            ]),
        ),
        // Every slot filled: a longer fanfare climbing an octave and more.
        (
            "level",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.08, (0.3, 0.3)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.25, (0.45, 0.0)),
            ]),
        ),
        // A new game, or the sound back on.
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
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
