//! The runner sound effects, synthesised at start-up (see the `sfx`
//! crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A quick upward chirp; the most frequent sound, so the shortest.
        (
            "jump",
            render(&[note(PULSE, (330.0, 700.0), 0.08, (0.25, 0.0))]),
        ),
        // A soft low thud of noise.
        (
            "land",
            render(&[note(Wave::Noise, (400.0, 150.0), 0.05, (0.2, 0.0))]),
        ),
        // A short downward squish.
        (
            "duck",
            render(&[note(THIN, (500.0, 250.0), 0.06, (0.2, 0.0))]),
        ),
        // A bright two-note triangle ping.
        (
            "gem",
            render(&[
                note(Wave::Triangle, (1319.0, 1319.0), 0.04, (0.4, 0.4)),
                note(Wave::Triangle, (1760.0, 1760.0), 0.08, (0.4, 0.0)),
            ]),
        ),
        // A tiny tick every 100 m.
        (
            "tick",
            render(&[note(THIN, (1568.0, 1568.0), 0.03, (0.15, 0.0))]),
        ),
        // Passing the best: a quick rising fanfare.
        (
            "best",
            render(&[
                note(PULSE, (523.0, 523.0), 0.06, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.06, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.06, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A crunch of noise under a falling square.
        (
            "hit",
            render(&[
                note(Wave::Noise, (2500.0, 300.0), 0.18, (0.45, 0.1)),
                note(SQUARE, (220.0, 80.0), 0.15, (0.3, 0.0)),
            ]),
        ),
        // A long falling whistle into the pit.
        (
            "fall",
            render(&[note(PULSE, (880.0, 110.0), 0.5, (0.3, 0.05))]),
        ),
        // A rising call to start a run.
        (
            "start",
            render(&[
                note(PULSE, (392.0, 392.0), 0.07, (0.3, 0.3)),
                note(PULSE, (587.0, 587.0), 0.07, (0.3, 0.3)),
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
                note(Wave::Triangle, (330.0, 330.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
            ]),
        ),
    ]
}
