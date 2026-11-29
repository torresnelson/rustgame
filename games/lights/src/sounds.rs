//! The lights sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const THIN: Wave = Wave::Square { duty: 0.125 };
const PULSE: Wave = Wave::Square { duty: 0.25 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A short, soft switch click: the most frequent sound.
        (
            "press",
            render(&[note(THIN, (1400.0, 1100.0), 0.035, (0.25, 0.0))]),
        ),
        // Two quick notes: a fresh grid (or the same one again).
        (
            "deal",
            render(&[
                note(PULSE, (523.0, 523.0), 0.05, (0.25, 0.25)),
                note(PULSE, (659.0, 659.0), 0.07, (0.25, 0.0)),
            ]),
        ),
        // A rising triangle arpeggio: every light is off.
        (
            "solved",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.25, (0.4, 0.0)),
            ]),
        ),
    ]
}
