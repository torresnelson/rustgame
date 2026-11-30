//! The Blast sound effects, synthesised at start-up (see the `sfx` crate).

use sfx::{Note, Wave, render};

const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };
const SQUARE: Wave = Wave::Square { duty: 0.5 };

/// Every sound by name, as samples.
pub fn sounds() -> Vec<(&'static str, Vec<f32>)> {
    let note = Note::new;
    vec![
        // A lantern set down: a short low clunk.
        (
            "drop",
            render(&[
                note(SQUARE, (180.0, 120.0), 0.04, (0.3, 0.1)),
                note(Wave::Noise, (900.0, 600.0), 0.03, (0.15, 0.0)),
            ]),
        ),
        // The wick fizzing just before the burst: hissing noise rising.
        (
            "fuse",
            render(&[note(Wave::Noise, (3000.0, 6000.0), 0.18, (0.12, 0.05))]),
        ),
        // The burst: a deep roar of noise falling away.
        (
            "boom",
            render(&[
                note(Wave::Noise, (1600.0, 90.0), 0.35, (0.45, 0.0)),
                note(SQUARE, (110.0, 40.0), 0.2, (0.25, 0.0)),
            ]),
        ),
        // Sandstone cracking apart: two quick gritty crunches.
        (
            "break",
            render(&[
                note(Wave::Noise, (2200.0, 900.0), 0.05, (0.3, 0.1)),
                note(Wave::Noise, (1500.0, 500.0), 0.07, (0.25, 0.0)),
            ]),
        ),
        // A pickup: a bright rising chime.
        (
            "pickup",
            render(&[
                note(Wave::Triangle, (784.0, 784.0), 0.05, (0.4, 0.4)),
                note(Wave::Triangle, (1047.0, 1047.0), 0.05, (0.4, 0.4)),
                note(Wave::Triangle, (1568.0, 1568.0), 0.1, (0.4, 0.0)),
            ]),
        ),
        // An enemy caught: a squelchy pop going up.
        (
            "enemy",
            render(&[
                note(PULSE, (300.0, 900.0), 0.08, (0.3, 0.2)),
                note(Wave::Noise, (2000.0, 1200.0), 0.05, (0.2, 0.0)),
            ]),
        ),
        // A miner caught: a falling wail.
        (
            "down",
            render(&[
                note(PULSE, (880.0, 660.0), 0.1, (0.35, 0.3)),
                note(PULSE, (660.0, 440.0), 0.1, (0.3, 0.3)),
                note(PULSE, (440.0, 110.0), 0.25, (0.3, 0.0)),
            ]),
        ),
        // The exit opens: a creak up and a ringing note.
        (
            "exit",
            render(&[
                note(THIN, (220.0, 440.0), 0.12, (0.25, 0.25)),
                note(Wave::Triangle, (880.0, 880.0), 0.2, (0.4, 0.0)),
            ]),
        ),
        // A level cleared: a fanfare up to the octave.
        (
            "clear",
            render(&[
                note(PULSE, (523.0, 523.0), 0.08, (0.3, 0.3)),
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (1047.0, 1047.0), 0.25, (0.3, 0.0)),
            ]),
        ),
        // A round won: a short bright three-note call.
        (
            "round",
            render(&[
                note(PULSE, (659.0, 659.0), 0.08, (0.3, 0.3)),
                note(PULSE, (784.0, 784.0), 0.08, (0.3, 0.3)),
                note(PULSE, (988.0, 988.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // A draw: the same note twice, flat and even.
        (
            "draw",
            render(&[
                note(THIN, (440.0, 440.0), 0.12, (0.3, 0.3)),
                Note::rest(0.05),
                note(THIN, (440.0, 440.0), 0.2, (0.3, 0.0)),
            ]),
        ),
        // The match won: a longer fanfare with a held top note.
        (
            "match",
            render(&[
                note(SQUARE, (523.0, 523.0), 0.1, (0.3, 0.3)),
                note(SQUARE, (659.0, 659.0), 0.1, (0.3, 0.3)),
                note(SQUARE, (784.0, 784.0), 0.1, (0.3, 0.3)),
                note(SQUARE, (1047.0, 1047.0), 0.1, (0.3, 0.3)),
                note(SQUARE, (1319.0, 1319.0), 0.3, (0.3, 0.0)),
            ]),
        ),
        // Time running low or the squeeze: three urgent beeps.
        (
            "hurry",
            render(&[
                note(PULSE, (988.0, 988.0), 0.06, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (988.0, 988.0), 0.06, (0.3, 0.3)),
                Note::rest(0.04),
                note(PULSE, (1319.0, 1319.0), 0.1, (0.3, 0.0)),
            ]),
        ),
        // A squeeze boulder landing: a soft heavy thud (one every half
        // second, so short and quiet).
        (
            "stone",
            render(&[note(Wave::Noise, (400.0, 80.0), 0.08, (0.22, 0.0))]),
        ),
        // Game over: a slow walk down.
        (
            "over",
            render(&[
                note(Wave::Triangle, (392.0, 392.0), 0.15, (0.45, 0.4)),
                note(Wave::Triangle, (330.0, 330.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (262.0, 262.0), 0.15, (0.4, 0.4)),
                note(Wave::Triangle, (196.0, 196.0), 0.35, (0.4, 0.0)),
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
    ]
}
