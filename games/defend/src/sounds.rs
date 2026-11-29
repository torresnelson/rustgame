//! The defend sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A rising whoosh: an interceptor leaves its tower.
        (
            "launch",
            render(&[note(THIN, (300.0, 1400.0), 0.08, (0.2, 0.05))]),
        ),
        // A soft thump with a hiss: the blast opens.
        (
            "burst",
            render(&[
                note(Wave::Noise, (900.0, 300.0), 0.16, (0.3, 0.0)),
                note(Wave::Triangle, (140.0, 70.0), 0.1, (0.3, 0.0)),
            ]),
        ),
        // A bright crack: a threat broken by a blast.
        (
            "destroyed",
            render(&[
                note(Wave::Noise, (3000.0, 1200.0), 0.06, (0.35, 0.1)),
                note(PULSE, (880.0, 660.0), 0.06, (0.2, 0.0)),
            ]),
        ),
        // The crack with a chime on top: a chain kill, worth double.
        (
            "chain",
            render(&[
                note(Wave::Noise, (3000.0, 1500.0), 0.05, (0.3, 0.1)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.05, (0.35, 0.35)),
                note(Wave::Triangle, (1760.0, 1760.0), 0.1, (0.35, 0.0)),
            ]),
        ),
        // A long low rumble and a falling tone: a dome is gone.
        (
            "dome_lost",
            render(&[
                note(Wave::Noise, (800.0, 80.0), 0.4, (0.45, 0.05)),
                note(SQUARE, (330.0, 110.0), 0.3, (0.25, 0.0)),
            ]),
        ),
        // A shorter, harder rumble: a tower is gone.
        (
            "tower_lost",
            render(&[
                note(Wave::Noise, (1200.0, 150.0), 0.25, (0.45, 0.0)),
                note(PULSE, (196.0, 98.0), 0.15, (0.25, 0.0)),
            ]),
        ),
        // A two-tone siren: the next wave comes.
        (
            "wave",
            render(&[
                note(PULSE, (440.0, 660.0), 0.12, (0.3, 0.3)),
                note(PULSE, (660.0, 440.0), 0.12, (0.3, 0.3)),
                note(PULSE, (440.0, 660.0), 0.12, (0.3, 0.3)),
                note(PULSE, (660.0, 440.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // A short high tick per bonus item counted.
        (
            "count",
            render(&[note(Wave::Triangle, (1568.0, 1568.0), 0.03, (0.3, 0.0))]),
        ),
        // A rising arpeggio: a dome comes back.
        (
            "restore",
            render(&[
                note(Wave::Triangle, (523.0, 523.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.18, (0.4, 0.0)),
            ]),
        ),
        // A dry click: no interceptor to fire.
        (
            "empty",
            render(&[note(THIN, (180.0, 160.0), 0.03, (0.25, 0.0))]),
        ),
        (
            "start",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.14, (0.3, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(Wave::Triangle, (440.0, 440.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (349.0, 349.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (294.0, 294.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (220.0, 220.0), 0.4, (0.4, 0.0)),
            ]),
        ),
        // Two blips stepping down.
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
