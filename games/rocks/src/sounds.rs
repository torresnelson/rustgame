//! The rocks sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A quick zap falling in pitch: frequent, so short and soft.
        (
            "fire",
            render(&[note(THIN, (1800.0, 600.0), 0.06, (0.22, 0.0))]),
        ),
        // Breaks: noise, deeper and longer the bigger the rock.
        (
            "break_large",
            render(&[
                note(Wave::Noise, (700.0, 150.0), 0.22, (0.45, 0.0)),
                note(PULSE, (90.0, 50.0), 0.06, (0.2, 0.0)),
            ]),
        ),
        (
            "break_medium",
            render(&[note(Wave::Noise, (1400.0, 300.0), 0.15, (0.4, 0.0))]),
        ),
        (
            "break_small",
            render(&[note(Wave::Noise, (3000.0, 900.0), 0.08, (0.35, 0.0))]),
        ),
        // A low rumble, played every few steps while thrust is held.
        (
            "thrust",
            render(&[note(Wave::Noise, (220.0, 180.0), 0.12, (0.2, 0.05))]),
        ),
        // The ship breaking up: a long noise burst and a falling tone.
        (
            "explode",
            render(&[
                note(Wave::Noise, (1200.0, 100.0), 0.35, (0.45, 0.1)),
                note(SQUARE, (180.0, 60.0), 0.25, (0.25, 0.0)),
            ]),
        ),
        // A rising arpeggio: an extra ship.
        (
            "life",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (988.0, 988.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.16, (0.4, 0.0)),
            ]),
        ),
        // Two low warning notes and a higher one: the next wave.
        (
            "wave",
            render(&[
                note(PULSE, (196.0, 196.0), 0.08, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (196.0, 196.0), 0.08, (0.3, 0.3)),
                note(PULSE, (294.0, 294.0), 0.14, (0.3, 0.0)),
            ]),
        ),
        (
            "start",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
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
