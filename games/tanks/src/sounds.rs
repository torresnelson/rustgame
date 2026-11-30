//! The Tanks sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A short thump of noise over a falling square: the gun goes off.
        (
            "fire",
            render(&[
                note(Wave::Noise, (1600.0, 400.0), 0.05, (0.3, 0.1)),
                note(SQUARE, (260.0, 140.0), 0.05, (0.2, 0.0)),
            ]),
        ),
        // A tiny bright ping: a shell turned off a wall (often, so soft).
        (
            "bounce",
            render(&[note(Wave::Triangle, (1760.0, 1320.0), 0.03, (0.25, 0.0))]),
        ),
        // A long crunch falling in pitch with a low rumble: a tank blew up.
        (
            "explode",
            render(&[
                note(Wave::Noise, (1400.0, 90.0), 0.4, (0.45, 0.0)),
                note(SQUARE, (110.0, 45.0), 0.25, (0.2, 0.0)),
            ]),
        ),
        // A dull double click: every shell is in the air.
        (
            "empty",
            render(&[
                note(THIN, (180.0, 180.0), 0.025, (0.25, 0.25)),
                Note::rest(0.03),
                note(THIN, (150.0, 150.0), 0.03, (0.25, 0.0)),
            ]),
        ),
        // Three notes up: a round won.
        (
            "round",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // Two flat notes, the same, then lower: nobody won it.
        (
            "draw",
            render(&[
                note(PULSE, (392.0, 392.0), 0.1, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (392.0, 392.0), 0.1, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // A bugle-like fanfare: the match is won.
        (
            "match",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (523.0, 523.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.1, (0.45, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.12, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.3, (0.45, 0.0)),
            ]),
        ),
        // Two notes up: a match begins.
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
    ]
}
