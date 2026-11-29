//! The arena sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A tiny high blip: up to 15 a second, so the shortest and softest.
        (
            "shot",
            render(&[note(THIN, (1400.0, 900.0), 0.035, (0.14, 0.0))]),
        ),
        // A dull tick: an armoured enemy took a hit and lives on.
        (
            "hit",
            render(&[note(SQUARE, (300.0, 220.0), 0.04, (0.22, 0.0))]),
        ),
        // A short splat of noise falling in pitch.
        (
            "death",
            render(&[note(Wave::Noise, (2400.0, 500.0), 0.12, (0.35, 0.0))]),
        ),
        // A wet pop and two quick notes apart: one blob becomes two.
        (
            "split",
            render(&[
                note(Wave::Noise, (1800.0, 700.0), 0.06, (0.3, 0.1)),
                note(PULSE, (330.0, 330.0), 0.04, (0.25, 0.25)),
                note(PULSE, (494.0, 494.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // A low buzzy pew: a turret fired, so look out.
        (
            "enemy_shot",
            render(&[note(PULSE, (520.0, 260.0), 0.09, (0.22, 0.0))]),
        ),
        // A bright rising chirp: a power-up.
        (
            "pickup",
            render(&[
                note(Wave::Triangle, (660.0, 660.0), 0.05, (0.4, 0.4)),
                note(Wave::Triangle, (880.0, 880.0), 0.05, (0.4, 0.4)),
                note(Wave::Triangle, (1320.0, 1320.0), 0.1, (0.4, 0.0)),
            ]),
        ),
        // A longer arpeggio: an extra life.
        (
            "life",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (988.0, 988.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.16, (0.4, 0.0)),
            ]),
        ),
        // A crunch and a falling tone: the robot was hit.
        (
            "player_hit",
            render(&[
                note(Wave::Noise, (900.0, 120.0), 0.25, (0.45, 0.1)),
                note(SQUARE, (220.0, 70.0), 0.2, (0.25, 0.0)),
            ]),
        ),
        // Two low warning notes and a higher one: the gates open.
        (
            "wave",
            render(&[
                note(PULSE, (220.0, 220.0), 0.08, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (220.0, 220.0), 0.08, (0.3, 0.3)),
                note(PULSE, (330.0, 330.0), 0.14, (0.3, 0.0)),
            ]),
        ),
        // A short fanfare up: the wave is cleared.
        (
            "clear",
            render(&[
                note(PULSE, (523.0, 523.0), 0.07, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.07, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.07, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.18, (0.3, 0.0)),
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
