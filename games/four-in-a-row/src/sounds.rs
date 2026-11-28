//! The Four in a Row sound effects, synthesised at start-up (see the `sfx`
//! crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A disc landing: a clack of noise and a short low knock.
        (
            "drop",
            render(&[
                note(Wave::Noise, (3500.0, 1500.0), 0.02, (0.35, 0.15)),
                note(PULSE, (196.0, 130.0), 0.06, (0.3, 0.0)),
            ]),
        ),
        // A major arpeggio up to the octave and a held top note.
        (
            "win",
            render(&[
                note(THIN, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(THIN, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(THIN, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(THIN, (1047.0, 1047.0), 0.08, (0.3, 0.3)),
                note(THIN, (784.0, 784.0), 0.06, (0.3, 0.3)),
                note(THIN, (1047.0, 1047.0), 0.22, (0.3, 0.0)),
            ]),
        ),
        // A slow walk down that sags at the end.
        (
            "lose",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.14, (0.45, 0.4)),
                note(Wave::Triangle, (370.0, 370.0), 0.14, (0.4, 0.4)),
                note(Wave::Triangle, (349.0, 349.0), 0.14, (0.4, 0.4)),
                note(Wave::Triangle, (330.0, 262.0), 0.3, (0.4, 0.0)),
            ]),
        ),
        // Two even notes, neither up nor down.
        (
            "draw",
            render(&[
                note(PULSE, (440.0, 440.0), 0.1, (0.25, 0.25)),
                Note::rest(0.04),
                note(PULSE, (440.0, 440.0), 0.16, (0.25, 0.0)),
            ]),
        ),
        // A quick UI blip: menu choices, new game, undo, sound on.
        (
            "select",
            render(&[
                note(THIN, (880.0, 880.0), 0.03, (0.25, 0.25)),
                note(THIN, (1320.0, 1320.0), 0.05, (0.25, 0.0)),
            ]),
        ),
    ]
}
