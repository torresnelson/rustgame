//! The rally sound effects, synthesised at start-up (see the `sfx`
//! crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// The engine's hum for each speed band: a low buzz, higher the faster,
/// about as long as the gap between hums (`rally_core::ENGINE_EVERY`).
const ENGINE_HZ: [f32; 4] = [70.0, 95.0, 125.0, 160.0];

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    let engine = |band: usize| {
        let hz = ENGINE_HZ[band];
        render(&[note(SQUARE, (hz, hz * 1.08), 0.17, (0.14, 0.12))])
    };
    vec![
        ("engine0", engine(0)),
        ("engine1", engine(1)),
        ("engine2", engine(2)),
        ("engine3", engine(3)),
        // Up a gear: a quick rising rev.
        (
            "gear",
            render(&[note(PULSE, (180.0, 420.0), 0.09, (0.22, 0.0))]),
        ),
        // Tyres on oil: a long hiss sliding down.
        (
            "skid",
            render(&[note(Wave::Noise, (5000.0, 1800.0), 0.35, (0.3, 0.0))]),
        ),
        // A crunch of noise under a falling square.
        (
            "crash",
            render(&[
                note(Wave::Noise, (2500.0, 200.0), 0.3, (0.45, 0.1)),
                note(SQUARE, (180.0, 50.0), 0.25, (0.35, 0.0)),
            ]),
        ),
        // A bright gulp of fuel: two triangle notes up.
        (
            "fuel",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.05, (0.4, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.1, (0.4, 0.0)),
            ]),
        ),
        // Low fuel: two urgent thin beeps.
        (
            "lowfuel",
            render(&[
                note(THIN, (1760.0, 1760.0), 0.06, (0.25, 0.25)),
                Note::rest(0.05),
                note(THIN, (1760.0, 1760.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // Passing a car: a short whoosh up.
        (
            "overtake",
            render(&[note(PULSE, (600.0, 900.0), 0.06, (0.18, 0.0))]),
        ),
        // A checkpoint: a quick rising arpeggio.
        (
            "checkpoint",
            render(&[
                note(PULSE, (523.0, 523.0), 0.06, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.06, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.06, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.18, (0.3, 0.0)),
            ]),
        ),
        // A new stage: a horn call, low then high.
        (
            "stage",
            render(&[
                note(SQUARE, (392.0, 392.0), 0.12, (0.28, 0.28)),
                Note::rest(0.03),
                note(SQUARE, (523.0, 523.0), 0.2, (0.28, 0.0)),
            ]),
        ),
        // An extra car: a chiming triangle run.
        (
            "life",
            render(&[
                note(Wave::Triangle, (1047.0, 1047.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (2093.0, 2093.0), 0.18, (0.4, 0.0)),
            ]),
        ),
        // The tank runs dry: the engine coughs and dies.
        (
            "dry",
            render(&[
                note(SQUARE, (110.0, 90.0), 0.08, (0.3, 0.1)),
                Note::rest(0.06),
                note(SQUARE, (95.0, 60.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // Passing the best: a short fanfare.
        (
            "best",
            render(&[
                note(PULSE, (659.0, 659.0), 0.06, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.06, (0.3, 0.3)),
                note(PULSE, (1319.0, 1319.0), 0.16, (0.3, 0.0)),
            ]),
        ),
        // A rising call to start a race.
        (
            "start",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                Note::rest(0.05),
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                Note::rest(0.05),
                note(PULSE, (784.0, 784.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // Two quick thin blips stepping down.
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
                note(Wave::Triangle, (440.0, 440.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (349.0, 349.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (294.0, 294.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (220.0, 220.0), 0.35, (0.4, 0.0)),
            ]),
        ),
    ]
}
