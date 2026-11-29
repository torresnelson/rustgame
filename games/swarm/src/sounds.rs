//! The Swarm sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// The march's four bass notes (A2, C3, G2, B2), one per beat; the loop
/// speeds up with the beat.
const MARCH: [f32; 4] = [110.0, 131.0, 98.0, 123.0];

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    // A short thump: a click, then a soft bass note that falls a little.
    let march = |hz: f32| {
        render(&[
            note(Wave::Noise, (1500.0, 800.0), 0.01, (0.2, 0.1)),
            note(Wave::Triangle, (hz, hz * 0.9), 0.07, (0.45, 0.0)),
        ])
    };
    vec![
        ("march0", march(MARCH[0])),
        ("march1", march(MARCH[1])),
        ("march2", march(MARCH[2])),
        ("march3", march(MARCH[3])),
        // A thin zap falling fast.
        (
            "shot",
            render(&[note(THIN, (1400.0, 500.0), 0.08, (0.2, 0.0))]),
        ),
        // A crunch: noise, then a low blip.
        (
            "hit",
            render(&[
                note(Wave::Noise, (2500.0, 700.0), 0.06, (0.35, 0.15)),
                note(PULSE, (300.0, 120.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // The cannon goes up: a long rumble dying away.
        (
            "boom",
            render(&[
                note(Wave::Noise, (1600.0, 200.0), 0.15, (0.45, 0.35)),
                note(Wave::Noise, (200.0, 60.0), 0.4, (0.35, 0.0)),
            ]),
        ),
        // The flyer's warble, played over and over while it crosses.
        (
            "flyer",
            render(&[
                note(SQUARE, (620.0, 880.0), 0.09, (0.12, 0.12)),
                note(SQUARE, (880.0, 620.0), 0.09, (0.12, 0.0)),
            ]),
        ),
        // A quick run up for the flyer's points.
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
        // A call to arms as a wave comes in.
        (
            "wave",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (523.0, 523.0), 0.06, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.18, (0.3, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(SQUARE, (330.0, 330.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (294.0, 294.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (247.0, 247.0), 0.15, (0.3, 0.3)),
                note(SQUARE, (165.0, 110.0), 0.4, (0.3, 0.0)),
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
