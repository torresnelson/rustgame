//! The flap sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A wing beat: a soft puff of noise under a quick thin chirp up.
        // The most frequent sound, so the shortest and softest.
        (
            "flap",
            render(&[
                note(Wave::Noise, (900.0, 500.0), 0.03, (0.18, 0.0)),
                note(THIN, (520.0, 880.0), 0.04, (0.16, 0.0)),
            ]),
        ),
        // A column passed: two bright triangle pips.
        (
            "point",
            render(&[
                note(Wave::Triangle, (988.0, 988.0), 0.05, (0.4, 0.35)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.09, (0.4, 0.0)),
            ]),
        ),
        // Wings against stone: a thump of noise and a falling square.
        (
            "hit",
            render(&[
                note(Wave::Noise, (1600.0, 200.0), 0.12, (0.45, 0.1)),
                note(SQUARE, (220.0, 70.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A new best during a run: a quick rising arpeggio with a trill.
        (
            "best",
            render(&[
                note(PULSE, (784.0, 784.0), 0.06, (0.3, 0.3)),
                note(PULSE, (988.0, 988.0), 0.06, (0.3, 0.3)),
                note(PULSE, (1175.0, 1175.0), 0.06, (0.3, 0.3)),
                note(PULSE, (1568.0, 1568.0), 0.05, (0.3, 0.3)),
                note(PULSE, (1319.0, 1319.0), 0.05, (0.3, 0.3)),
                note(PULSE, (1568.0, 1568.0), 0.14, (0.3, 0.0)),
            ]),
        ),
        // Two notes up: a game begins.
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // Two thin blips stepping down.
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
                note(Wave::Triangle, (330.0, 330.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
            ]),
        ),
    ]
}
