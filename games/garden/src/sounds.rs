//! The Garden sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    // A steady note held for `seconds`.
    let tone = |wave: Wave, hz: f32, seconds: f32, volume: f32| {
        note(wave, (hz, hz), seconds, (volume, volume))
    };
    vec![
        // A short thin pip rising: a seed spat upwards (fired often).
        (
            "shot",
            render(&[note(THIN, (900.0, 1500.0), 0.04, (0.18, 0.0))]),
        ),
        // A soft clunk: water on a pot.
        (
            "pot",
            render(&[note(Wave::Triangle, (330.0, 220.0), 0.04, (0.35, 0.0))]),
        ),
        // A crack and puff: the last hit breaks a pot up.
        (
            "cleared",
            render(&[
                note(Wave::Noise, (3000.0, 1200.0), 0.05, (0.25, 0.1)),
                note(Wave::Triangle, (440.0, 660.0), 0.05, (0.3, 0.0)),
            ]),
        ),
        // A clank: a cogchain link knocked off.
        (
            "segment",
            render(&[
                note(Wave::Noise, (2200.0, 900.0), 0.03, (0.3, 0.1)),
                note(PULSE, (520.0, 260.0), 0.06, (0.28, 0.0)),
            ]),
        ),
        // Two notes stepping apart: the cogchain cut in two.
        (
            "split",
            render(&[
                tone(PULSE, 660.0, 0.04, 0.22),
                note(PULSE, (440.0, 440.0), 0.06, (0.22, 0.0)),
            ]),
        ),
        // A springy boing as the springer hops.
        (
            "jumper",
            render(&[note(SQUARE, (220.0, 520.0), 0.07, (0.18, 0.0))]),
        ),
        // A whistle falling: the sower dropping in.
        (
            "dropper",
            render(&[note(Wave::Triangle, (1400.0, 500.0), 0.22, (0.3, 0.0))]),
        ),
        // A slow wobble: the smogcrab scuttling across (repeats while it does).
        (
            "crosser",
            render(&[
                note(Wave::Triangle, (180.0, 240.0), 0.1, (0.3, 0.3)),
                note(Wave::Triangle, (240.0, 180.0), 0.1, (0.3, 0.0)),
            ]),
        ),
        // A sour bend down: a pot blighted.
        (
            "blight",
            render(&[note(SQUARE, (700.0, 420.0), 0.09, (0.16, 0.0))]),
        ),
        // A quick run up for a pest's points.
        (
            "bonus",
            render(&[
                tone(PULSE, 784.0, 0.04, 0.28),
                tone(PULSE, 1047.0, 0.04, 0.28),
                note(PULSE, (1319.0, 1319.0), 0.1, (0.28, 0.0)),
            ]),
        ),
        // The bot goes down: a crash, then a sinking buzz.
        (
            "hit",
            render(&[
                note(Wave::Noise, (1800.0, 300.0), 0.15, (0.45, 0.3)),
                note(SQUARE, (300.0, 60.0), 0.35, (0.25, 0.0)),
            ]),
        ),
        // A bright tick for each pot put right.
        (
            "restore",
            render(&[note(Wave::Triangle, (1568.0, 1568.0), 0.04, (0.35, 0.0))]),
        ),
        // Bright chimes climbing to the octave.
        (
            "life",
            render(&[
                tone(Wave::Triangle, 784.0, 0.07, 0.42),
                tone(Wave::Triangle, 988.0, 0.07, 0.42),
                tone(Wave::Triangle, 1175.0, 0.07, 0.42),
                note(Wave::Triangle, (1568.0, 1568.0), 0.2, (0.4, 0.0)),
            ]),
        ),
        // A blip down for a pause, a blip up to go on.
        (
            "pause",
            render(&[
                tone(THIN, 880.0, 0.05, 0.25),
                note(THIN, (587.0, 587.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        (
            "resume",
            render(&[
                tone(THIN, 587.0, 0.05, 0.25),
                note(THIN, (880.0, 880.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        // Two quick notes to say the sound is back on.
        (
            "chime",
            render(&[
                tone(Wave::Triangle, 1047.0, 0.05, 0.42),
                note(Wave::Triangle, (1319.0, 1319.0), 0.08, (0.4, 0.0)),
            ]),
        ),
    ]
}
