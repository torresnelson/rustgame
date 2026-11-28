//! The lander sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // The engine: a low rumble of noise, as long as the steps between
        // two of them (`THRUST_SOUND_STEPS`), so a long burn sounds steady.
        (
            "thrust",
            render(&[note(Wave::Noise, (260.0, 200.0), 0.13, (0.22, 0.12))]),
        ),
        // Touchdown: a soft thud, then a rising triangle chime.
        (
            "landed",
            render(&[
                note(Wave::Noise, (500.0, 200.0), 0.04, (0.3, 0.0)),
                note(Wave::Triangle, (523.0, 523.0), 0.08, (0.45, 0.4)),
                note(Wave::Triangle, (659.0, 659.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (784.0, 784.0), 0.08, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.2, (0.4, 0.0)),
            ]),
        ),
        // A burst of noise falling away, under a falling square.
        (
            "crash",
            render(&[
                note(Wave::Noise, (3000.0, 400.0), 0.25, (0.45, 0.2)),
                note(SQUARE, (180.0, 50.0), 0.3, (0.3, 0.0)),
            ]),
        ),
        // Two high beeps, like a cockpit alarm.
        (
            "lowfuel",
            render(&[
                note(THIN, (1319.0, 1319.0), 0.07, (0.3, 0.3)),
                Note::rest(0.05),
                note(THIN, (1319.0, 1319.0), 0.07, (0.3, 0.0)),
            ]),
        ),
        // A short rising call: a level, a new craft, or the sound back on.
        (
            "level",
            render(&[
                note(PULSE, (392.0, 392.0), 0.07, (0.3, 0.3)),
                note(PULSE, (587.0, 587.0), 0.07, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // A slow walk down.
        (
            "over",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (311.0, 311.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
            ]),
        ),
    ]
}
