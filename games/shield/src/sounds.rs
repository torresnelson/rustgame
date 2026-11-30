//! The shield sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const HOLLOW: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    let rest = Note::rest;
    vec![
        // A quick high zap falling a little: a laser bolt leaves.
        (
            "launch",
            render(&[
                note(THIN, (2400.0, 1600.0), 0.03, (0.22, 0.15)),
                note(PULSE, (1600.0, 900.0), 0.05, (0.15, 0.0)),
            ]),
        ),
        // A rising hum with a soft hiss: a shield opens.
        (
            "burst",
            render(&[
                note(Wave::Triangle, (180.0, 420.0), 0.12, (0.35, 0.1)),
                note(Wave::Noise, (600.0, 300.0), 0.08, (0.15, 0.0)),
            ]),
        ),
        // A dry pop with a high blip: a threat broken.
        (
            "destroyed",
            render(&[
                note(Wave::Noise, (2600.0, 900.0), 0.07, (0.35, 0.05)),
                note(PULSE, (990.0, 1320.0), 0.04, (0.18, 0.0)),
            ]),
        ),
        // A deep falling rumble and a sad two-note drop: a city is gone.
        (
            "city_lost",
            render(&[
                note(Wave::Noise, (700.0, 60.0), 0.35, (0.45, 0.05)),
                note(HOLLOW, (294.0, 294.0), 0.12, (0.25, 0.2)),
                note(HOLLOW, (220.0, 147.0), 0.18, (0.25, 0.0)),
            ]),
        ),
        // A harder, shorter crunch: a battery is gone.
        (
            "battery_lost",
            render(&[
                note(Wave::Noise, (1500.0, 200.0), 0.2, (0.45, 0.0)),
                note(PULSE, (247.0, 123.0), 0.12, (0.22, 0.0)),
            ]),
        ),
        // A dull low click: no battery can fire.
        (
            "empty",
            render(&[note(THIN, (160.0, 120.0), 0.04, (0.25, 0.0))]),
        ),
        // A rising alarm, three steps: the next wave comes.
        (
            "wave",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                rest(0.03),
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                rest(0.03),
                note(PULSE, (659.0, 784.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A short bright tick per bonus item counted.
        (
            "count",
            render(&[note(THIN, (2093.0, 2093.0), 0.025, (0.22, 0.0))]),
        ),
        // A chiming arpeggio up an octave: a bonus city rebuilt.
        (
            "bonus_city",
            render(&[
                note(Wave::Triangle, (587.0, 587.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (740.0, 740.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (880.0, 880.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.2, (0.4, 0.0)),
            ]),
        ),
        // Two quick notes and a held one, rising: a game begins.
        (
            "start",
            render(&[
                note(PULSE, (330.0, 330.0), 0.07, (0.3, 0.3)),
                note(PULSE, (440.0, 440.0), 0.07, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.18, (0.3, 0.0)),
            ]),
        ),
        // A slow fall through four notes: the last city fell.
        (
            "over",
            render(&[
                note(HOLLOW, (440.0, 440.0), 0.12, (0.3, 0.3)),
                note(HOLLOW, (370.0, 370.0), 0.12, (0.3, 0.3)),
                note(HOLLOW, (311.0, 311.0), 0.12, (0.3, 0.3)),
                note(HOLLOW, (233.0, 175.0), 0.3, (0.3, 0.0)),
            ]),
        ),
        // A blip down: paused.
        (
            "pause",
            render(&[
                note(THIN, (880.0, 880.0), 0.05, (0.25, 0.25)),
                note(THIN, (587.0, 587.0), 0.07, (0.25, 0.0)),
            ]),
        ),
        // A blip up: going on (and the sound coming back on).
        (
            "resume",
            render(&[
                note(THIN, (587.0, 587.0), 0.05, (0.25, 0.25)),
                note(THIN, (880.0, 880.0), 0.07, (0.25, 0.0)),
            ]),
        ),
    ]
}
