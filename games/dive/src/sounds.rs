//! The Dive sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A short thin chirp rising: the ship fires often, so it is quiet.
        (
            "shot",
            render(&[note(THIN, (900.0, 1700.0), 0.06, (0.16, 0.0))]),
        ),
        // A soft pop: a noise burst over a falling blip.
        (
            "hit",
            render(&[
                note(Wave::Noise, (3000.0, 900.0), 0.05, (0.3, 0.1)),
                note(PULSE, (520.0, 180.0), 0.07, (0.22, 0.0)),
            ]),
        ),
        // A commander's shell rings: a hard metallic double clank.
        (
            "armor",
            render(&[
                note(SQUARE, (1320.0, 1180.0), 0.04, (0.25, 0.1)),
                Note::rest(0.02),
                note(SQUARE, (990.0, 880.0), 0.07, (0.25, 0.0)),
            ]),
        ),
        // The ship goes up: a crash, then a long rumble dying away.
        (
            "boom",
            render(&[
                note(Wave::Noise, (2200.0, 300.0), 0.18, (0.45, 0.35)),
                note(Wave::Noise, (300.0, 60.0), 0.4, (0.35, 0.0)),
            ]),
        ),
        // A falling whistle as a dive begins.
        (
            "dive",
            render(&[note(Wave::Triangle, (1500.0, 420.0), 0.32, (0.3, 0.0))]),
        ),
        // A fanfare as a stage comes in.
        (
            "stage",
            render(&[
                note(PULSE, (440.0, 440.0), 0.07, (0.28, 0.28)),
                note(PULSE, (554.0, 554.0), 0.07, (0.28, 0.28)),
                note(PULSE, (659.0, 659.0), 0.07, (0.28, 0.28)),
                Note::rest(0.03),
                note(PULSE, (880.0, 880.0), 0.2, (0.28, 0.0)),
            ]),
        ),
        // A bright run up and a held chime for the bonus stage result.
        (
            "bonus",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.06, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.06, (0.4, 0.4)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.06, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.06, (0.4, 0.4)),
                note(PULSE, (2093.0, 2093.0), 0.25, (0.25, 0.0)),
            ]),
        ),
        // Chimes climbing to the octave: an extra ship.
        (
            "life",
            render(&[
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (831.0, 831.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (988.0, 988.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.2, (0.4, 0.0)),
            ]),
        ),
        // Two notes up: a game begins.
        (
            "start",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(SQUARE, (392.0, 392.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (330.0, 330.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (262.0, 262.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (196.0, 98.0), 0.45, (0.3, 0.0)),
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
        // Two quick notes to say the sound is back on.
        (
            "chime",
            render(&[
                note(Wave::Triangle, (1047.0, 1047.0), 0.05, (0.45, 0.35)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.08, (0.4, 0.0)),
            ]),
        ),
    ]
}
