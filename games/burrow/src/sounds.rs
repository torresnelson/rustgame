//! The Burrow sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A soft low scrape of noise: plays often, so short and quiet.
        (
            "dig",
            render(&[note(Wave::Noise, (500.0, 250.0), 0.04, (0.12, 0.0))]),
        ),
        // A bright two-note chime: a crystal.
        (
            "crystal",
            render(&[
                note(Wave::Triangle, (1319.0, 1319.0), 0.04, (0.35, 0.3)),
                note(Wave::Triangle, (1760.0, 1760.0), 0.07, (0.3, 0.0)),
            ]),
        ),
        // The chime run up an arpeggio: a streak of crystals.
        (
            "streak",
            render(&[
                note(Wave::Triangle, (1047.0, 1047.0), 0.05, (0.4, 0.35)),
                note(Wave::Triangle, (1319.0, 1319.0), 0.05, (0.35, 0.35)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.05, (0.35, 0.35)),
                note(Wave::Triangle, (2093.0, 2093.0), 0.12, (0.35, 0.0)),
            ]),
        ),
        // A low rattle shaking back and forth: a boulder is about to go.
        (
            "wobble",
            render(&[
                note(SQUARE, (110.0, 110.0), 0.05, (0.25, 0.2)),
                note(SQUARE, (98.0, 98.0), 0.05, (0.2, 0.2)),
                note(SQUARE, (110.0, 110.0), 0.05, (0.2, 0.2)),
                note(SQUARE, (98.0, 98.0), 0.06, (0.2, 0.0)),
            ]),
        ),
        // A falling whistle: the boulder drops.
        (
            "fall",
            render(&[note(PULSE, (700.0, 200.0), 0.18, (0.22, 0.05))]),
        ),
        // A heavy thud of noise: the boulder lands.
        (
            "land",
            render(&[
                note(Wave::Noise, (300.0, 60.0), 0.14, (0.45, 0.0)),
                note(SQUARE, (80.0, 50.0), 0.08, (0.25, 0.0)),
            ]),
        ),
        // Coins jingling up: a gold pile.
        (
            "gold",
            render(&[
                note(PULSE, (988.0, 988.0), 0.04, (0.3, 0.3)),
                note(PULSE, (1319.0, 1319.0), 0.04, (0.3, 0.3)),
                note(PULSE, (988.0, 988.0), 0.04, (0.3, 0.3)),
                note(PULSE, (1976.0, 1976.0), 0.12, (0.3, 0.0)),
            ]),
        ),
        // A grinding scrape: a boulder pushed along.
        (
            "push",
            render(&[note(Wave::Noise, (180.0, 120.0), 0.12, (0.3, 0.05))]),
        ),
        // A rising zap: the lamp fires.
        (
            "shot",
            render(&[note(THIN, (600.0, 1800.0), 0.1, (0.25, 0.0))]),
        ),
        // A crunchy pop: a beetle defeated.
        (
            "enemy_down",
            render(&[
                note(Wave::Noise, (2000.0, 400.0), 0.1, (0.4, 0.1)),
                note(PULSE, (660.0, 880.0), 0.06, (0.25, 0.0)),
            ]),
        ),
        // A buzzing warning: a beetle starts tunnelling.
        (
            "digger",
            render(&[
                note(PULSE, (180.0, 260.0), 0.08, (0.3, 0.3)),
                note(PULSE, (180.0, 260.0), 0.08, (0.3, 0.0)),
            ]),
        ),
        // A crunch and a falling tone: the mole is caught.
        (
            "player_down",
            render(&[
                note(Wave::Noise, (900.0, 120.0), 0.2, (0.45, 0.1)),
                note(SQUARE, (440.0, 110.0), 0.3, (0.3, 0.0)),
            ]),
        ),
        // A short fanfare up: the level is clear.
        (
            "clear",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.22, (0.3, 0.0)),
            ]),
        ),
        // A longer bright arpeggio: an extra life.
        (
            "life",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.07, (0.45, 0.4)),
                note(Wave::Triangle, (988.0, 988.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1175.0, 1175.0), 0.07, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.16, (0.4, 0.0)),
            ]),
        ),
        // Two notes up: a game begins.
        (
            "start",
            render(&[
                note(PULSE, (392.0, 392.0), 0.08, (0.3, 0.3)),
                note(PULSE, (587.0, 587.0), 0.12, (0.3, 0.0)),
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
                note(Wave::Triangle, (330.0, 330.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (277.0, 277.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (220.0, 220.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (165.0, 165.0), 0.4, (0.4, 0.0)),
            ]),
        ),
    ]
}
