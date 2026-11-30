//! The Trails sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A tiny thin tick: turns come often, so it stays short and soft.
        (
            "turn",
            render(&[note(THIN, (880.0, 1175.0), 0.03, (0.18, 0.0))]),
        ),
        // A whoosh: noise rising under a pulse sliding up.
        (
            "boost",
            render(&[
                note(Wave::Noise, (800.0, 3200.0), 0.12, (0.15, 0.3)),
                note(PULSE, (330.0, 660.0), 0.1, (0.2, 0.0)),
            ]),
        ),
        // A crash: a hard burst of noise falling away, a low thud under it.
        (
            "crash",
            render(&[
                note(Wave::Noise, (3000.0, 600.0), 0.08, (0.45, 0.35)),
                note(Wave::Noise, (600.0, 150.0), 0.25, (0.35, 0.0)),
            ]),
        ),
        // A round won: three notes up.
        (
            "round",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A draw: the same note twice, flat and unresolved.
        (
            "draw",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.1, (0.4, 0.4)),
                Note::rest(0.05),
                note(Wave::Triangle, (370.0, 370.0), 0.18, (0.4, 0.0)),
            ]),
        ),
        // The match won: a fanfare up to the octave and a held top.
        (
            "match",
            render(&[
                note(SQUARE, (523.0, 523.0), 0.09, (0.25, 0.25)),
                note(SQUARE, (659.0, 659.0), 0.09, (0.25, 0.25)),
                note(SQUARE, (784.0, 784.0), 0.09, (0.25, 0.25)),
                note(SQUARE, (1047.0, 1047.0), 0.12, (0.25, 0.2)),
                note(SQUARE, (784.0, 784.0), 0.08, (0.2, 0.2)),
                note(SQUARE, (1047.0, 1047.0), 0.3, (0.25, 0.0)),
            ]),
        ),
        // The match lost to the computer: a slow walk down.
        (
            "over",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (330.0, 330.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
            ]),
        ),
        // Engines on: a low pulse revving up, then a bright blip.
        (
            "start",
            render(&[
                note(PULSE, (110.0, 440.0), 0.18, (0.25, 0.3)),
                note(PULSE, (880.0, 880.0), 0.1, (0.3, 0.0)),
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
    ]
}
