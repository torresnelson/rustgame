//! The Swarm sound effects, synthesised at start-up (see the `sfx` crate):
//! the sprayer's jets, squashes, the queen moth. The march has no beat
//! of its own: the stage music carries it (and its hurry), so the old
//! four-note bass heartbeat is gone.

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A thin squirt falling fast.
        (
            "shot",
            render(&[note(THIN, (1400.0, 500.0), 0.08, (0.2, 0.0))]),
        ),
        // A squash: a wet crunch, then a low blip.
        (
            "hit",
            render(&[
                note(Wave::Noise, (2500.0, 700.0), 0.06, (0.35, 0.15)),
                note(PULSE, (300.0, 120.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // The sprayer bursts: a long hiss and rumble dying away.
        (
            "boom",
            render(&[
                note(Wave::Noise, (1600.0, 200.0), 0.15, (0.45, 0.35)),
                note(Wave::Noise, (200.0, 60.0), 0.4, (0.35, 0.0)),
            ]),
        ),
        // The queen's fluttering warble, played over and over while she
        // crosses.
        (
            "queen",
            render(&[
                note(SQUARE, (620.0, 880.0), 0.09, (0.12, 0.12)),
                note(SQUARE, (880.0, 620.0), 0.09, (0.12, 0.0)),
            ]),
        ),
        // A quick run up for the queen's points.
        (
            "bonus",
            render(&[
                note(PULSE, (659.0, 659.0), 0.05, (0.3, 0.3)),
                note(PULSE, (880.0, 880.0), 0.05, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.05, (0.3, 0.3)),
                note(PULSE, (1319.0, 1319.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // Bright chimes climbing to the octave.
        (
            "life",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (988.0, 988.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.2, (0.4, 0.0)),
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
